use std::collections::HashMap;
use std::io::{self, Write};

use crate::ast::{BinOp, Expr, Stmt};
use crate::error::TrickyError;

const MAX_LOOP_ITERATIONS: usize = 1_000_000;
const MAX_RECURSION_DEPTH: usize = 250;

#[derive(Debug, Clone)]
pub enum Value {
    Number(f64),
    Text(String),
    Boolean(bool),
    List(Vec<Value>),
    Null,
}

impl Value {
    fn type_name(&self) -> &'static str {
        match self {
            Value::Number(_) => "number",
            Value::Text(_) => "text",
            Value::Boolean(_) => "boolean",
            Value::List(_) => "list",
            Value::Null => "null",
        }
    }

    fn display(&self) -> String {
        match self {
            Value::Number(n) => {
                if n.fract() == 0.0 { format!("{}", *n as i64) } else { format!("{}", n) }
            }
            Value::Text(s) => s.clone(),
            Value::Boolean(b) => b.to_string(),
            Value::List(items) => {
                let inner: Vec<String> = items.iter().map(|v| v.display()).collect();
                format!("[{}]", inner.join(", "))
            }
            Value::Null => "null".to_string(),
        }
    }

    fn truthy(&self) -> bool {
        match self {
            Value::Boolean(b) => *b,
            Value::Number(n) => *n != 0.0,
            Value::Text(s) => !s.is_empty(),
            Value::List(l) => !l.is_empty(),
            Value::Null => false,
        }
    }
}

#[derive(Clone)]
struct FuncDef {
    params: Vec<String>,
    body: Vec<Stmt>,
}

enum Signal {
    None,
    Return(Value),
    Stop,
    Skip,
}

pub struct Interpreter {
    scopes: Vec<HashMap<String, (Value, String)>>,
    funcs: HashMap<String, FuncDef>,
    file: String,
    depth: usize,
}

impl Interpreter {
    pub fn new(file: impl Into<String>) -> Self {
        Self {
            scopes: vec![HashMap::new()],
            funcs: HashMap::new(),
            file: file.into(),
            depth: 0,
        }
    }

    pub fn run(&mut self, stmts: &[Stmt]) -> Result<(), TrickyError> {
        let _ = self.exec_block(stmts)?;
        Ok(())
    }

    fn exec_block(&mut self, stmts: &[Stmt]) -> Result<Signal, TrickyError> {
        for stmt in stmts {
            let sig = self.exec_stmt(stmt)?;
            if !matches!(sig, Signal::None) {
                return Ok(sig);
            }
        }
        Ok(Signal::None)
    }

    fn exec_stmt(&mut self, stmt: &Stmt) -> Result<Signal, TrickyError> {
        match stmt {
            Stmt::VarDecl { declared_type, name, value, line } => {
                let val = self.eval_expr(value)?;
                let actual = val.type_name().to_string();
                if let Some(dt) = declared_type {
                    if dt != &actual {
                        return Err(TrickyError::new(
                            "Type Error",
                            format!("Variable '{}' was declared as {}, but received {}.", name, dt, actual),
                            &self.file,
                            *line,
                            format!("Provide a {} value for '{}'.", dt, name),
                        ));
                    }
                }
                self.scopes.last_mut().unwrap().insert(name.clone(), (val, actual));
                Ok(Signal::None)
            }
            Stmt::VarUpdate { name, value, line } => {
                let val = self.eval_expr(value)?;
                let actual = val.type_name().to_string();
                for scope in self.scopes.iter_mut().rev() {
                    if let Some((slot, expected_type)) = scope.get_mut(name) {
                        if *expected_type != actual {
                            return Err(TrickyError::new(
                                "Type Error",
                                format!("Cannot update '{}' ({}) with a value of type {}.", name, expected_type, actual),
                                &self.file,
                                *line,
                                format!("Keep '{}' as a {}.", name, expected_type),
                            ));
                        }
                        *slot = val;
                        return Ok(Signal::None);
                    }
                }
                Err(TrickyError::new(
                    "Undefined Variable",
                    format!("You tried to update '{}', but this variable does not exist.", name),
                    &self.file,
                    *line,
                    format!("Create '{}' first using: {} is ...", name, name),
                ))
            }
            Stmt::Display { value, .. } => {
                let val = self.eval_expr(value)?;
                println!("{}", val.display());
                Ok(Signal::None)
            }
            Stmt::Ask { prompt, target, .. } => {
                let p = self.eval_expr(prompt)?;
                print!("{} ", p.display());
                let _ = io::stdout().flush();
                let mut input = String::new();
                let _ = io::stdin().read_line(&mut input);
                let trimmed = input.trim_end_matches(&['\r', '\n'][..]).to_string();
                self.scopes.last_mut().unwrap().insert(target.clone(), (Value::Text(trimmed), "text".into()));
                Ok(Signal::None)
            }
            Stmt::If { condition, then_body, else_body, .. } => {
                if self.eval_expr(condition)?.truthy() {
                    self.exec_block(then_body)
                } else {
                    self.exec_block(else_body)
                }
            }
            Stmt::RepeatTimes { count, body, line } => {
                let n = match self.eval_expr(count)? {
                    Value::Number(v) if v >= 0.0 => v as usize,
                    _ => return Err(TrickyError::new("Runtime Error", "Repeat count must be a non-negative number.", &self.file, *line, "")),
                };
                for _ in 0..n.min(MAX_LOOP_ITERATIONS) {
                    match self.exec_block(body)? {
                        Signal::Return(v) => return Ok(Signal::Return(v)),
                        Signal::Stop => return Ok(Signal::None),
                        Signal::Skip | Signal::None => {}
                    }
                }
                Ok(Signal::None)
            }
            Stmt::RepeatWhile { condition, body, line } => {
                let mut it = 0;
                while self.eval_expr(condition)?.truthy() {
                    it += 1;
                    if it > MAX_LOOP_ITERATIONS {
                        return Err(TrickyError::new("Runtime Error", "Loop stopped to prevent an infinite loop.", &self.file, *line, ""));
                    }
                    match self.exec_block(body)? {
                        Signal::Return(v) => return Ok(Signal::Return(v)),
                        Signal::Stop => return Ok(Signal::None),
                        Signal::Skip | Signal::None => {}
                    }
                }
                Ok(Signal::None)
            }
            Stmt::Stop => Ok(Signal::Stop),
            Stmt::Skip => Ok(Signal::Skip),
            Stmt::FuncDecl { name, params, body, .. } => {
                self.funcs.insert(name.clone(), FuncDef { params: params.clone(), body: body.clone() });
                Ok(Signal::None)
            }
            Stmt::Return { value, .. } => Ok(Signal::Return(self.eval_expr(value)?)),
            Stmt::ExprStmt(e) => {
                let _ = self.eval_expr(e)?;
                Ok(Signal::None)
            }
        }
    }

    fn eval_expr(&mut self, expr: &Expr) -> Result<Value, TrickyError> {
        match expr {
            Expr::Number(n) => Ok(Value::Number(*n)),
            Expr::Text(s) => Ok(Value::Text(s.clone())),
            Expr::Boolean(b) => Ok(Value::Boolean(*b)),
            Expr::List(items) => {
                let mut out = Vec::with_capacity(items.len());
                for i in items { out.push(self.eval_expr(i)?); }
                Ok(Value::List(out))
            }
            Expr::Ident(name, line) => {
                for scope in self.scopes.iter().rev() {
                    if let Some((v, _)) = scope.get(name) {
                        return Ok(v.clone());
                    }
                }
                Err(TrickyError::new(
                    "Undefined Variable",
                    format!("You tried to use '{}', but this variable does not exist.", name),
                    &self.file,
                    *line,
                    "Create the variable before using it.",
                ))
            }
            Expr::Concat(l, r) => {
                let lv = self.eval_expr(l)?;
                let rv = self.eval_expr(r)?;
                Ok(Value::Text(format!("{}{}", lv.display(), rv.display())))
            }
            Expr::Not(inner) => Ok(Value::Boolean(!self.eval_expr(inner)?.truthy())),
            Expr::Binary { op, left, right, line } => {
                let lv = self.eval_expr(left)?;
                let rv = self.eval_expr(right)?;
                match op {
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div => {
                        let (a, b) = match (&lv, &rv) {
                            (Value::Number(x), Value::Number(y)) => (*x, *y),
                            _ => return Err(TrickyError::new("Type Error", "Arithmetic requires numbers.", &self.file, *line, "")),
                        };
                        match op {
                            BinOp::Add => Ok(Value::Number(a + b)),
                            BinOp::Sub => Ok(Value::Number(a - b)),
                            BinOp::Mul => Ok(Value::Number(a * b)),
                            BinOp::Div => {
                                if b == 0.0 {
                                    return Err(TrickyError::new("Division By Zero", "You cannot divide by zero.", &self.file, *line, ""));
                                }
                                Ok(Value::Number(a / b))
                            }
                            _ => unreachable!(),
                        }
                    }
                    BinOp::Gt | BinOp::Lt | BinOp::Gte | BinOp::Lte => {
                        let (a, b) = match (&lv, &rv) {
                            (Value::Number(x), Value::Number(y)) => (*x, *y),
                            _ => return Err(TrickyError::new("Type Error", "Comparison requires numbers.", &self.file, *line, "")),
                        };
                        Ok(Value::Boolean(match op {
                            BinOp::Gt => a > b,
                            BinOp::Lt => a < b,
                            BinOp::Gte => a >= b,
                            BinOp::Lte => a <= b,
                            _ => unreachable!(),
                        }))
                    }
                    BinOp::Eq => Ok(Value::Boolean(lv.display() == rv.display())),
                    BinOp::Neq => Ok(Value::Boolean(lv.display() != rv.display())),
                    BinOp::And => Ok(Value::Boolean(lv.truthy() && rv.truthy())),
                    BinOp::Or => Ok(Value::Boolean(lv.truthy() || rv.truthy())),
                }
            }
            Expr::Call { name, args, line } => {
                self.depth += 1;
                if self.depth > MAX_RECURSION_DEPTH {
                    self.depth -= 1;
                    return Err(TrickyError::new("Runtime Error", "Maximum recursion depth exceeded.", &self.file, *line, ""));
                }
                let def = match self.funcs.get(name) {
                    Some(d) => d.clone(),
                    None => {
                        self.depth -= 1;
                        return Err(TrickyError::new(
                            "Function Error",
                            format!("Function '{}' is not defined.", name),
                            &self.file,
                            *line,
                            format!("Create it with: create function {}", name),
                        ));
                    }
                };
                let mut local = HashMap::new();
                for (i, param) in def.params.iter().enumerate() {
                    let arg_val = if i < args.len() { self.eval_expr(&args[i])? } else { Value::Null };
                    let t = arg_val.type_name().to_string();
                    local.insert(param.clone(), (arg_val, t));
                }
                self.scopes.push(local);
                let result = self.exec_block(&def.body);
                self.scopes.pop();
                self.depth -= 1;
                match result? {
                    Signal::Return(v) => Ok(v),
                    _ => Ok(Value::Null),
                }
            }
        }
    }
}
