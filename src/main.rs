use anyhow::{bail, Context, Result};
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use rusqlite::{params_from_iter, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap},
    env, fs,
    path::{Path as FsPath, PathBuf},
    sync::Arc,
    time::Duration,
};
use tokio::{net::TcpListener, signal};
use tower_http::{cors::CorsLayer, limit::RequestBodyLimitLayer, timeout::TimeoutLayer};
use tracing::{error, info, warn};

#[derive(Debug, Clone, Deserialize, Serialize)]
struct Manifest {
    package: PackageMeta,
    #[serde(default)]
    runtime: RuntimeConfig,
    #[serde(default)]
    capabilities: Capabilities,
    #[serde(default)]
    database: DatabaseConfig,
    #[serde(default)]
    bot: BotConfig,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct PackageMeta {
    name: String,
    version: String,
    #[serde(default = "default_entry")]
    entry: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct RuntimeConfig {
    #[serde(default = "default_cache_dir")]
    cache_dir: String,
    #[serde(default = "default_timeout_ms")]
    request_timeout_ms: u64,
    #[serde(default = "default_max_body")]
    max_body_bytes: usize,
    #[serde(default = "default_log_format")]
    log_format: String,
    #[serde(default = "default_host")]
    host: String,
    #[serde(default = "default_port")]
    port: u16,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct Capabilities {
    #[serde(default = "default_true")]
    allow_net: bool,
    #[serde(default = "default_true")]
    allow_fs: bool,
    #[serde(default = "default_true")]
    allow_db: bool,
    #[serde(default = "default_true")]
    allow_env: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct DatabaseConfig {
    #[serde(default = "default_driver")]
    driver: String,
    #[serde(default = "default_db_path")]
    path: String,
    #[serde(default = "default_migrations_dir")]
    migrations_dir: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
struct BotConfig {
    #[serde(default = "default_token_env")]
    token_env: String,
    #[serde(default = "default_gateway_mode")]
    gateway_mode: String,
}

fn default_entry() -> String {
    "src/main.trk".into()
}
fn default_cache_dir() -> String {
    ".tricky/cache".into()
}
fn default_timeout_ms() -> u64 {
    10_000
}
fn default_max_body() -> usize {
    1_048_576
}
fn default_log_format() -> String {
    "json".into()
}
fn default_host() -> String {
    "0.0.0.0".into()
}
fn default_port() -> u16 {
    8080
}
fn default_true() -> bool {
    true
}
fn default_driver() -> String {
    "sqlite".into()
}
fn default_db_path() -> String {
    "data/app.db".into()
}
fn default_migrations_dir() -> String {
    "migrations".into()
}
fn default_token_env() -> String {
    "DISCORD_TOKEN".into()
}
fn default_gateway_mode() -> String {
    "dispatch-webhook".into()
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            cache_dir: default_cache_dir(),
            request_timeout_ms: default_timeout_ms(),
            max_body_bytes: default_max_body(),
            log_format: default_log_format(),
            host: default_host(),
            port: default_port(),
        }
    }
}

impl Default for Capabilities {
    fn default() -> Self {
        Self {
            allow_net: true,
            allow_fs: true,
            allow_db: true,
            allow_env: true,
        }
    }
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            driver: default_driver(),
            path: default_db_path(),
            migrations_dir: default_migrations_dir(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Diagnostic {
    line: usize,
    severity: String,
    message: String,
    hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
enum Stmt {
    Set {
        name: String,
        expr: String,
        line: usize,
    },
    Say {
        expr: String,
        line: usize,
    },
    Skill {
        name: String,
        line: usize,
    },
    Route {
        method: String,
        path: String,
        line: usize,
    },
    ServeWeb {
        port: u16,
        title: String,
        line: usize,
    },
    BotCommand {
        name: String,
        line: usize,
    },
    StartBot {
        token_env: String,
        line: usize,
    },
    DbExec {
        sql: String,
        params: Vec<String>,
        line: usize,
    },
    ExportBridge {
        target: String,
        out_dir: String,
        line: usize,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CompiledProgram {
    hash: String,
    source_path: String,
    statements: Vec<Stmt>,
}

#[derive(Clone)]
struct AppState {
    program: Arc<CompiledProgram>,
    manifest: Arc<Manifest>,
    http_client: reqwest::Client,
}

#[derive(Deserialize)]
struct CommandInvokeRequest {
    command: String,
    args: Option<HashMap<String, String>>,
}

#[derive(Serialize)]
struct ApiError {
    ok: bool,
    error: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    init_logging();

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_usage();
        return Ok(());
    }

    let sandbox = args.iter().any(|a| a == "--sandbox");
    let cmd = args[1].as_str();

    let mut manifest = load_manifest("tricky.toml")?;
    if sandbox {
        manifest.capabilities.allow_net = false;
        manifest.capabilities.allow_fs = false;
        manifest.capabilities.allow_env = false;
    }

    match cmd {
        "version" => {
            println!(
                "tricky {} (production rust runtime)",
                manifest.package.version
            );
        }
        "check" => {
            let file = args
                .get(2)
                .cloned()
                .unwrap_or_else(|| manifest.package.entry.clone());
            let (prog, diags) = compile_file(&file, &manifest)?;
            print_diagnostics(&diags);
            if diags.iter().any(|d| d.severity == "error") {
                bail!("check failed with errors");
            }
            println!(
                "OK {} ({} statements, hash={})",
                file,
                prog.statements.len(),
                &prog.hash[..12]
            );
        }
        "migrate" => {
            ensure_cap(manifest.capabilities.allow_db, "database migrations")?;
            run_migrations(&manifest)?;
            println!("Migrations applied to {}", manifest.database.path);
        }
        "test" => {
            let dir = args
                .get(2)
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("tests"));
            run_tests(&dir, &manifest)?;
        }
        "start" | "run" => {
            let file = if cmd == "start" {
                manifest.package.entry.clone()
            } else {
                args.get(2)
                    .cloned()
                    .unwrap_or_else(|| manifest.package.entry.clone())
            };
            let (prog, diags) = compile_file(&file, &manifest)?;
            print_diagnostics(&diags);
            if diags.iter().any(|d| d.severity == "error") {
                bail!("compilation failed");
            }
            execute_program(prog, manifest).await?;
        }
        _ => {
            print_usage();
            bail!("unknown command: {cmd}");
        }
    }

    Ok(())
}

fn init_logging() {
    let filter = env::var("RUST_LOG").unwrap_or_else(|_| "info".into());
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .json()
        .try_init();
}

fn print_usage() {
    println!(
        "Usage:\n  tricky version\n  tricky check [file.trk]\n  tricky migrate\n  tricky test [tests_dir]\n  tricky start\n  tricky run <file.trk> [--sandbox]"
    );
}

fn load_manifest(path: &str) -> Result<Manifest> {
    if !FsPath::new(path).exists() {
        return Ok(Manifest {
            package: PackageMeta {
                name: "tricky-app".into(),
                version: "4.0.0".into(),
                entry: default_entry(),
            },
            runtime: RuntimeConfig::default(),
            capabilities: Capabilities::default(),
            database: DatabaseConfig::default(),
            bot: BotConfig::default(),
        });
    }
    let raw = fs::read_to_string(path).with_context(|| format!("failed to read {path}"))?;
    toml::from_str::<Manifest>(&raw).with_context(|| format!("invalid TOML in {path}"))
}

fn compile_file(path: &str, manifest: &Manifest) -> Result<(CompiledProgram, Vec<Diagnostic>)> {
    let source = fs::read_to_string(path).with_context(|| format!("cannot read script {path}"))?;
    let mut hasher = Sha256::new();
    hasher.update(manifest.package.version.as_bytes());
    hasher.update(source.as_bytes());
    let hash = format!("{:x}", hasher.finalize());

    let cache_path = PathBuf::from(&manifest.runtime.cache_dir).join(format!("{hash}.json"));
    if cache_path.exists() {
        if let Ok(cached) = fs::read_to_string(&cache_path) {
            if let Ok(prog) = serde_json::from_str::<CompiledProgram>(&cached) {
                return Ok((prog, Vec::new()));
            }
        }
    }

    let (statements, diags) = parse_trk(&source);
    let prog = CompiledProgram {
        hash,
        source_path: path.to_string(),
        statements,
    };

    if !diags.iter().any(|d| d.severity == "error") {
        let _ = fs::create_dir_all(&manifest.runtime.cache_dir);
        let _ = fs::write(&cache_path, serde_json::to_string(&prog)?);
    }

    Ok((prog, diags))
}

fn parse_trk(source: &str) -> (Vec<Stmt>, Vec<Diagnostic>) {
    let mut stmts = Vec::new();
    let mut diags = Vec::new();

    for (idx, raw) in source.lines().enumerate() {
        let line = idx + 1;
        let s = raw.trim();
        if s.is_empty() || s.starts_with('#') || s.starts_with("//") {
            continue;
        }
        if let Some(rest) = s.strip_prefix("set ") {
            if let Some((name, expr)) = rest.split_once(" to ") {
                stmts.push(Stmt::Set {
                    name: name.trim().into(),
                    expr: unquote(expr),
                    line,
                });
                continue;
            }
        }
        if let Some(rest) = s.strip_prefix("say ") {
            stmts.push(Stmt::Say {
                expr: unquote(rest),
                line,
            });
            continue;
        }
        if let Some(rest) = s.strip_prefix("when web ") {
            let trimmed = rest.trim_end_matches(':').trim();
            if let Some((method, path)) = trimmed.split_once(' ') {
                stmts.push(Stmt::Route {
                    method: method.trim().to_uppercase(),
                    path: path.trim().into(),
                    line,
                });
                continue;
            }
        }
        if let Some(rest) = s.strip_prefix("serve web on port ") {
            if let Some((port_s, title_part)) = rest.split_once(" title ") {
                match port_s.trim().parse::<u16>() {
                    Ok(port) => {
                        stmts.push(Stmt::ServeWeb {
                            port,
                            title: unquote(title_part),
                            line,
                        });
                        continue;
                    }
                    Err(_) => {
                        diags.push(Diagnostic {
                            line,
                            severity: "error".into(),
                            message: format!("invalid port '{}'", port_s.trim()),
                            hint: Some("Use a port between 1 and 65535, e.g., 8080".into()),
                        });
                        continue;
                    }
                }
            }
        }
        if let Some(rest) = s.strip_prefix("when bot command ") {
            stmts.push(Stmt::BotCommand {
                name: rest.trim_end_matches(':').trim().into(),
                line,
            });
            continue;
        }
        if let Some(rest) = s.strip_prefix("start discord bot with env ") {
            stmts.push(Stmt::StartBot {
                token_env: unquote(rest),
                line,
            });
            continue;
        }
        if let Some(rest) = s.strip_prefix("exec sql ") {
            if let Some((sql_part, params_part)) = rest.split_once(" with ") {
                let params: Vec<String> =
                    serde_json::from_str(params_part.trim()).unwrap_or_default();
                stmts.push(Stmt::DbExec {
                    sql: unquote(sql_part),
                    params,
                    line,
                });
            } else {
                stmts.push(Stmt::DbExec {
                    sql: unquote(rest),
                    params: Vec::new(),
                    line,
                });
            }
            continue;
        }
        if let Some(rest) = s.strip_prefix("export mobile bridge ") {
            if let Some((target, out)) = rest.split_once(" to ") {
                stmts.push(Stmt::ExportBridge {
                    target: unquote(target),
                    out_dir: unquote(out),
                    line,
                });
                continue;
            }
        }
        if let Some(rest) = s.strip_prefix("skill ") {
            stmts.push(Stmt::Skill {
                name: rest.trim_end_matches(':').trim().into(),
                line,
            });
            continue;
        }
        diags.push(Diagnostic {
            line,
            severity: "warning".into(),
            message: format!("unrecognized statement: {s}"),
            hint: Some("Supported: set, say, skill, when web, serve web on port, when bot command, start discord bot with env, exec sql, export mobile bridge".into()),
        });
    }
    (stmts, diags)
}

fn unquote(s: &str) -> String {
    s.trim().trim_matches('"').to_string()
}

fn print_diagnostics(diags: &[Diagnostic]) {
    for d in diags {
        if d.severity == "error" {
            error!(line = d.line, hint = ?d.hint, "{}", d.message);
        } else {
            warn!(line = d.line, hint = ?d.hint, "{}", d.message);
        }
    }
}

fn ensure_cap(allowed: bool, action: &str) -> Result<()> {
    if !allowed {
        bail!("capability denied by sandbox/manifest: {action}");
    }
    Ok(())
}

fn open_db(manifest: &Manifest) -> Result<Connection> {
    ensure_cap(manifest.capabilities.allow_db, "database access")?;
    let db_path = PathBuf::from(&manifest.database.path);
    if let Some(parent) = db_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let conn = Connection::open(&db_path)?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;",
    )?;
    Ok(conn)
}

fn run_migrations(manifest: &Manifest) -> Result<()> {
    let conn = open_db(manifest)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS _tricky_migrations (
            id TEXT PRIMARY KEY,
            applied_at TEXT NOT NULL DEFAULT (datetime('now'))
        );",
    )?;
    let dir = PathBuf::from(&manifest.database.migrations_dir);
    if !dir.exists() {
        return Ok(());
    }
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)?
        .filter_map(|e| e.ok().map(|entry| entry.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("sql"))
        .collect();
    files.sort();
    for file in files {
        let name = file.file_name().unwrap().to_string_lossy().to_string();
        let already: Option<String> = conn
            .query_row(
                "SELECT id FROM _tricky_migrations WHERE id = ?1",
                [&name],
                |r| r.get(0),
            )
            .optional()?;
        if already.is_some() {
            continue;
        }
        let sql = fs::read_to_string(&file)?;
        let tx = conn.unchecked_transaction()?;
        tx.execute_batch(&sql)?;
        tx.execute("INSERT INTO _tricky_migrations (id) VALUES (?1)", [&name])?;
        tx.commit()?;
        info!(migration = %name, "applied database migration");
    }
    Ok(())
}

fn run_tests(dir: &FsPath, manifest: &Manifest) -> Result<()> {
    if !dir.exists() {
        println!("No tests directory at {}", dir.display());
        return Ok(());
    }
    let mut count = 0;
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().and_then(|s| s.to_str()) == Some("trk") {
            let (prog, diags) = compile_file(&path.to_string_lossy(), manifest)?;
            if diags.iter().any(|d| d.severity == "error") {
                bail!("test failed in {}", path.display());
            }
            info!(file = %path.display(), statements = prog.statements.len(), "test passed");
            count += 1;
        }
    }
    println!("Passed {count} .trk test(s)");
    Ok(())
}

async fn execute_program(prog: CompiledProgram, manifest: Manifest) -> Result<()> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_millis(manifest.runtime.request_timeout_ms))
        .build()?;

    let mut vars = HashMap::new();
    let mut web_port: Option<u16> = None;
    let mut web_title = manifest.package.name.clone();
    let mut bot_env_key: Option<String> = None;

    for stmt in &prog.statements {
        match stmt {
            Stmt::Set { name, expr, .. } => {
                vars.insert(name.clone(), expr.clone());
            }
            Stmt::Say { expr, .. } => {
                info!(output = %expr, "say");
            }
            Stmt::DbExec { sql, params, .. } => {
                let conn = open_db(&manifest)?;
                let mut q = conn.prepare(sql)?;
                q.execute(params_from_iter(params.iter()))?;
            }
            Stmt::ServeWeb { port, title, .. } => {
                web_port = Some(*port);
                web_title = title.clone();
            }
            Stmt::StartBot { token_env, .. } => {
                bot_env_key = Some(token_env.clone());
            }
            Stmt::ExportBridge {
                target, out_dir, ..
            } => {
                ensure_cap(manifest.capabilities.allow_fs, "bridge export")?;
                fs::create_dir_all(out_dir)?;
                let header = format!(
                    "#ifndef TRICKY_BRIDGE_H\n#define TRICKY_BRIDGE_H\n/* Target: {target} */\nint tricky_dispatch(const char* cmd, const char* payload_json);\n#endif\n"
                );
                fs::write(PathBuf::from(out_dir).join("tricky_bridge.h"), header)?;
                info!(target = %target, out_dir = %out_dir, "exported C FFI bridge header");
            }
            _ => {}
        }
    }

    if let Some(env_name) = bot_env_key {
        ensure_cap(manifest.capabilities.allow_env, "bot token lookup")?;
        let token = env::var(&env_name)
            .with_context(|| format!("missing required secret env var: {env_name}"))?;
        if token.trim().is_empty() {
            bail!("secret env var {env_name} is empty");
        }
        info!(env_var = %env_name, mode = %manifest.bot.gateway_mode, "bot runtime armed");
    }

    if let Some(port) = web_port {
        let state = AppState {
            program: Arc::new(prog),
            manifest: Arc::new(manifest.clone()),
            http_client: client,
        };

        let app = Router::new()
            .route("/healthz", get(healthz))
            .route("/readyz", get(readyz))
            .route("/meta", get(meta))
            .route("/bot/dispatch", post(dispatch_bot_command))
            .route("/db/notes", get(list_notes).post(create_note))
            .route("/proxy/{*path}", get(proxy_placeholder))
            .layer(CorsLayer::permissive())
            .layer(RequestBodyLimitLayer::new(manifest.runtime.max_body_bytes))
            .layer(TimeoutLayer::with_status_code(
                StatusCode::REQUEST_TIMEOUT,
                Duration::from_millis(manifest.runtime.request_timeout_ms),
            ))
            .with_state(state);

        let addr = format!("{}:{port}", manifest.runtime.host);
        let listener = TcpListener::bind(&addr).await?;
        info!(addr = %addr, title = %web_title, "tricky axum server listening");

        axum::serve(listener, app)
            .with_graceful_shutdown(shutdown_signal())
            .await?;
    }

    Ok(())
}

async fn healthz() -> impl IntoResponse {
    (StatusCode::OK, Json(serde_json::json!({ "status": "ok" })))
}

async fn readyz(State(state): State<AppState>) -> axum::response::Response {
    match open_db(&state.manifest) {
        Ok(_) => (StatusCode::OK, Json(serde_json::json!({ "ready": true }))).into_response(),
        Err(e) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(ApiError {
                ok: false,
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

async fn meta(State(state): State<AppState>) -> impl IntoResponse {
    let commands: Vec<&str> = state
        .program
        .statements
        .iter()
        .filter_map(|s| match s {
            Stmt::BotCommand { name, .. } => Some(name.as_str()),
            _ => None,
        })
        .collect();
    Json(serde_json::json!({
        "package": state.manifest.package.name,
        "version": state.manifest.package.version,
        "hash": &state.program.hash[..12],
        "commands": commands,
    }))
}

async fn dispatch_bot_command(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CommandInvokeRequest>,
) -> impl IntoResponse {
    let req_id = headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("local");
    let exists = state
        .program
        .statements
        .iter()
        .any(|s| matches!(s, Stmt::BotCommand { name, .. } if name == &req.command));
    if !exists {
        return (
            StatusCode::NOT_FOUND,
            Json(
                serde_json::json!({ "ok": false, "request_id": req_id, "error": "unknown command" }),
            ),
        );
    }
    (
        StatusCode::OK,
        Json(
            serde_json::json!({ "ok": true, "request_id": req_id, "command": req.command, "args": req.args.unwrap_or_default() }),
        ),
    )
}

async fn list_notes(State(state): State<AppState>) -> impl IntoResponse {
    let res: Result<Vec<BTreeMap<String, String>>> = (|| {
        let conn = open_db(&state.manifest)?;
        let mut stmt = conn.prepare("SELECT id, body FROM notes ORDER BY id DESC LIMIT 100")?;
        let rows = stmt.query_map([], |r| {
            let mut row = BTreeMap::new();
            row.insert("id".to_string(), r.get::<_, i64>(0)?.to_string());
            row.insert("body".to_string(), r.get::<_, String>(1)?);
            Ok(row)
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    })();
    match res {
        Ok(notes) => (
            StatusCode::OK,
            Json(serde_json::json!({ "ok": true, "notes": notes })),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": e.to_string() })),
        ),
    }
}

#[derive(Deserialize)]
struct CreateNoteBody {
    body: String,
}

async fn create_note(
    State(state): State<AppState>,
    Json(payload): Json<CreateNoteBody>,
) -> impl IntoResponse {
    if payload.body.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": "body cannot be empty" })),
        );
    }
    let res: Result<i64> = (|| {
        let conn = open_db(&state.manifest)?;
        conn.execute("INSERT INTO notes (body) VALUES (?1)", [&payload.body])?;
        Ok(conn.last_insert_rowid())
    })();
    match res {
        Ok(id) => (
            StatusCode::CREATED,
            Json(serde_json::json!({ "ok": true, "id": id })),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": e.to_string() })),
        ),
    }
}

async fn proxy_placeholder(
    State(state): State<AppState>,
    Path(_path): Path<String>,
) -> impl IntoResponse {
    if !state.manifest.capabilities.allow_net {
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({ "ok": false, "error": "network disabled by sandbox" })),
        );
    }
    let _ = &state.http_client;
    (
        StatusCode::NOT_IMPLEMENTED,
        Json(
            serde_json::json!({ "ok": false, "error": "configure upstream allowlist in tricky.toml" }),
        ),
    )
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) = signal::unix::signal(signal::unix::SignalKind::terminate()) {
            sig.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = terminate => {}, }
    info!("shutdown signal received; draining connections");
}
