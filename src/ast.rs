#[derive(Debug, Clone)]
pub enum Stmt {
    VarDecl { declared_type: Option<String>, name: String, value: Expr, line: usize },
    VarUpdate { name: String, value: Expr, line: usize },
    Display { value: Expr, line: usize },
    Ask { prompt: Expr, target: String, line: usize },
    If { condition: Expr, then_body: Vec<Stmt>, else_body: Vec<Stmt>, line: usize },
    RepeatTimes { count: Expr, body: Vec<Stmt>, line: usize },
    RepeatWhile { condition: Expr, body: Vec<Stmt>, line: usize },
    Stop,
    Skip,
    FuncDecl { name: String, params: Vec<String>, body: Vec<Stmt>, line: usize },
    Return { value: Expr, line: usize },
    ExprStmt(Expr),
}

#[derive(Debug, Clone)]
pub enum Expr {
    Number(f64),
    Text(String),
    Boolean(bool),
    Ident(String, usize),
    List(Vec<Expr>),
    Concat(Box<Expr>, Box<Expr>),
    Binary { op: BinOp, left: Box<Expr>, right: Box<Expr>, line: usize },
    Not(Box<Expr>),
    Call { name: String, args: Vec<Expr>, line: usize },
}

#[derive(Debug, Clone, Copy)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Gt,
    Lt,
    Eq,
    Neq,
    Gte,
    Lte,
    And,
    Or,
}
