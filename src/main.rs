mod ast;
mod error;
mod lexer;
mod parser;
mod runtime;
mod token;

use std::env;
use std::fs;
use std::io::{self, Write};
use std::process;

use lexer::Lexer;
use parser::Parser;
use runtime::Interpreter;

const VERSION: &str = "2.0.0";

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        None | Some("interactive") => start_repl(),
        Some("version") | Some("--version") | Some("-v") => println!("Tricky v{}", VERSION),
        Some("help") | Some("--help") | Some("-h") => print_help(),
        Some("run") => {
            let Some(path) = args.get(1) else { print_help(); process::exit(1); };
            run_file(path, false);
        }
        Some("check") => {
            let Some(path) = args.get(1) else { print_help(); process::exit(1); };
            run_file(path, true);
        }
        Some(other) if other.ends_with(".trk") => run_file(other, false),
        Some(unknown) => {
            eprintln!("Unknown command: {}", unknown);
            print_help();
            process::exit(1);
        }
    }
}

fn run_file(path: &str, check_only: bool) {
    let source = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Tricky Error: Could not read '{}': {}", path, e);
            process::exit(1);
        }
    };
    let mut lexer = Lexer::new(&source, path);
    let tokens = match lexer.tokenize() {
        Ok(t) => t,
        Err(e) => { eprintln!("{}", e.format()); process::exit(1); }
    };
    let mut parser = Parser::new(tokens, path);
    let stmts = match parser.parse() {
        Ok(s) => s,
        Err(e) => { eprintln!("{}", e.format()); process::exit(1); }
    };
    if check_only {
        println!("Syntax OK: {}", path);
        return;
    }
    let mut interp = Interpreter::new(path);
    if let Err(e) = interp.run(&stmts) {
        eprintln!("{}", e.format());
        process::exit(1);
    }
}

fn start_repl() {
    println!("Tricky v{} (Rust Native Engine) — type \"exit\" to quit", VERSION);
    let mut interp = Interpreter::new("<repl>");
    loop {
        print!("tricky> ");
        let _ = io::stdout().flush();
        let mut line = String::new();
        if io::stdin().read_line(&mut line).unwrap_or(0) == 0 { break; }
        let trimmed = line.trim();
        if trimmed == "exit" || trimmed == "quit" { break; }
        if trimmed.is_empty() { continue; }
        let mut lexer = Lexer::new(trimmed, "<repl>");
        let tokens = match lexer.tokenize() {
            Ok(t) => t,
            Err(e) => { eprintln!("{}", e.format()); continue; }
        };
        let mut parser = Parser::new(tokens, "<repl>");
        let stmts = match parser.parse() {
            Ok(s) => s,
            Err(e) => { eprintln!("{}", e.format()); continue; }
        };
        if let Err(e) = interp.run(&stmts) {
            eprintln!("{}", e.format());
        }
    }
}

fn print_help() {
    println!(
        "\nTricky v{} — Fast Natural English Programming Language (Rust)\n\nUsage:\n  tricky run <file.trk>      Run a Tricky program\n  tricky check <file.trk>    Check syntax without executing\n  tricky interactive         Start the interactive REPL\n  tricky version             Show version\n  tricky help                Show this help message\n",
        VERSION
    );
}
