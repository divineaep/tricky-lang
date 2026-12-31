use crate::ast::{BinOp, Expr, Stmt};
use crate::error::TrickyError;
use crate::token::{Token, TokenKind};

pub struct Parser<'a> {
    tokens: Vec<Token>,
    pos: usize,
    file: &'a str,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: Vec<Token>, file: &'a str) -> Self {
        Self { tokens, pos: 0, file }
    }

    fn peek(&self, offset: usize) -> &Token {
        let idx = self.pos + offset;
        self.tokens.get(idx).unwrap_or_else(|| self.tokens.last().unwrap())
    }

    fn advance(&mut self) -> Token {
        let t = self.peek(0).clone();
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        t
    }

    fn is_word(&self, word: &str, offset: usize) -> bool {
        matches!(&self.peek(offset).kind, TokenKind::Ident(w) if w == word)
    }

    fn expect_word(&mut self, word: &str) -> Result<usize, TrickyError> {
        if self.is_word(word, 0) {
            return Ok(self.advance().line);
        }
        let t = self.peek(0);
        Err(TrickyError::new(
            "Syntax Error",
            format!("Expected '{}' but found {:?}.", word, t.kind),
            self.file,
            t.line,
            format!("Check your spelling around '{}'.", word),
        ))
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek(0).kind, TokenKind::Newline) {
            self.advance();
        }
    }

    pub fn parse(&mut self) -> Result<Vec<Stmt>, TrickyError> {
        let mut body = Vec::new();
        self.skip_newlines();
        while !matches!(self.peek(0).kind, TokenKind::Eof) {
            body.push(self.parse_stmt()?);
            self.skip_newlines();
        }
        Ok(body)
    }

    fn parse_block(&mut self, stop_words: &[&str]) -> Result<Vec<Stmt>, TrickyError> {
        let mut body = Vec::new();
        self.skip_newlines();
        while !matches!(self.peek(0).kind, TokenKind::Eof) {
            if stop_words.iter().any(|w| self.is_word(w, 0)) {
                break;
            }
            body.push(self.parse_stmt()?);
            self.skip_newlines();
        }
        Ok(body)
    }

    fn parse_stmt(&mut self) -> Result<Stmt, TrickyError> {
        let line = self.peek(0).line;

        if self.is_word("display", 0) {
            self.advance();
            let value = self.parse_expr()?;
            return Ok(Stmt::Display { value, line });
        }
        if self.is_word("ask", 0) {
            self.advance();
            let prompt = self.parse_expr()?;
            self.expect_word("and")?;
            self.expect_word("save")?;
            self.expect_word("answer")?;
            self.expect_word("as")?;
            let target = match self.advance().kind {
                TokenKind::Ident(s) => s,
                _ => return Err(TrickyError::new("Syntax Error", "Expected a variable name after 'as'.", self.file, line, "")),
            };
            return Ok(Stmt::Ask { prompt, target, line });
        }
        if self.is_word("if", 0) {
            self.advance();
            let condition = self.parse_expr()?;
            self.skip_newlines();
            let then_body = self.parse_block(&["otherwise", "end"])?;
            let else_body = if self.is_word("otherwise", 0) {
                self.advance();
                self.skip_newlines();
                self.parse_block(&["end"])?
            } else {
                Vec::new()
            };
            self.expect_word("end")?;
            return Ok(Stmt::If { condition, then_body, else_body, line });
        }
        if self.is_word("repeat", 0) {
            self.advance();
            if self.is_word("while", 0) {
                self.advance();
                let condition = self.parse_expr()?;
                self.skip_newlines();
                let body = self.parse_block(&["end"])?;
                self.expect_word("end")?;
                return Ok(Stmt::RepeatWhile { condition, body, line });
            } else {
                let count = self.parse_expr()?;
                self.expect_word("times")?;
                self.skip_newlines();
                let body = self.parse_block(&["end"])?;
                self.expect_word("end")?;
                return Ok(Stmt::RepeatTimes { count, body, line });
            }
        }
        if self.is_word("stop", 0) { self.advance(); return Ok(Stmt::Stop); }
        if self.is_word("skip", 0) { self.advance(); return Ok(Stmt::Skip); }
        if self.is_word("create", 0) && self.is_word("function", 1) {
            self.advance();
            self.advance();
            let mut parts = Vec::new();
            while let TokenKind::Ident(w) = self.peek(0).kind.clone() {
                parts.push(w);
                self.advance();
            }
            if parts.is_empty() {
                return Err(TrickyError::new("Syntax Error", "Expected a function name.", self.file, line, ""));
            }
            let (name, params) = if parts.len() == 1 {
                (parts[0].clone(), Vec::new())
            } else if let Some(and_pos) = parts.iter().position(|p| p == "and") {
                let param_start = and_pos.saturating_sub(1).max(1);
                let fn_name = parts[..param_start].join(" ");
                let ps = parts[param_start..].iter().filter(|p| *p != "and").cloned().collect();
                (fn_name, ps)
            } else {
                let fn_name = parts[..parts.len() - 1].join(" ");
                (fn_name, vec![parts.last().unwrap().clone()])
            };
            self.skip_newlines();
            let body = self.parse_block(&["end"])?;
            self.expect_word("end")?;
            return Ok(Stmt::FuncDecl { name, params, body, line });
        }
        if self.is_word("give", 0) && self.is_word("back", 1) {
            self.advance();
            self.advance();
            let value = self.parse_expr()?;
            return Ok(Stmt::Return { value, line });
        }

        // Explicit typed declaration: number age is 17
        let is_typed_decl = matches!(&self.peek(0).kind, TokenKind::Ident(t) if matches!(t.as_str(), "number" | "text" | "boolean" | "list"))
            && matches!(self.peek(1).kind, TokenKind::Ident(_))
            && self.is_word("is", 2);
        if is_typed_decl {
            let declared_type = match self.advance().kind { TokenKind::Ident(s) => s, _ => unreachable!() };
            let name = match self.advance().kind { TokenKind::Ident(s) => s, _ => unreachable!() };
            self.expect_word("is")?;
            let value = self.parse_expr()?;
            return Ok(Stmt::VarDecl { declared_type: Some(declared_type), name, value, line });
        }

        // Update: age updated now it is 18
        if matches!(self.peek(0).kind, TokenKind::Ident(_))
            && self.is_word("updated", 1)
            && self.is_word("now", 2)
            && self.is_word("it", 3)
            && self.is_word("is", 4)
        {
            let name = match self.advance().kind { TokenKind::Ident(s) => s, _ => unreachable!() };
            self.advance(); self.advance(); self.advance(); self.advance();
            let value = self.parse_expr()?;
            return Ok(Stmt::VarUpdate { name, value, line });
        }

        // Implicit declaration: name is "Divine"
        if matches!(self.peek(0).kind, TokenKind::Ident(_)) && self.is_word("is", 1) {
            let name = match self.advance().kind { TokenKind::Ident(s) => s, _ => unreachable!() };
            self.expect_word("is")?;
            let value = self.parse_expr()?;
            return Ok(Stmt::VarDecl { declared_type: None, name, value, line });
        }

        Ok(Stmt::ExprStmt(self.parse_expr()?))
    }

    fn parse_expr(&mut self) -> Result<Expr, TrickyError> { self.parse_or() }

    fn parse_or(&mut self) -> Result<Expr, TrickyError> {
        let mut left = self.parse_and()?;
        while self.is_word("or", 0) {
            let line = self.advance().line;
            let right = self.parse_and()?;
            left = Expr::Binary { op: BinOp::Or, left: Box::new(left), right: Box::new(right), line };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, TrickyError> {
        let mut left = self.parse_not()?;
        while self.is_word("and", 0) {
            let line = self.advance().line;
            let right = self.parse_not()?;
            left = Expr::Binary { op: BinOp::And, left: Box::new(left), right: Box::new(right), line };
        }
        Ok(left)
    }

    fn parse_not(&mut self) -> Result<Expr, TrickyError> {
        if self.is_word("not", 0) {
            self.advance();
            return Ok(Expr::Not(Box::new(self.parse_not()?)));
        }
        self.parse_comparison()
    }

    fn parse_comparison(&mut self) -> Result<Expr, TrickyError> {
        let left = self.parse_concat()?;
        if self.is_word("is", 0) {
            let line = self.peek(0).line;
            if self.is_word("greater", 1) && self.is_word("than", 2) {
                self.advance(); self.advance(); self.advance();
                return Ok(Expr::Binary { op: BinOp::Gt, left: Box::new(left), right: Box::new(self.parse_concat()?), line });
            }
            if self.is_word("less", 1) && self.is_word("than", 2) {
                self.advance(); self.advance(); self.advance();
                return Ok(Expr::Binary { op: BinOp::Lt, left: Box::new(left), right: Box::new(self.parse_concat()?), line });
            }
            if self.is_word("equal", 1) && self.is_word("to", 2) {
                self.advance(); self.advance(); self.advance();
                return Ok(Expr::Binary { op: BinOp::Eq, left: Box::new(left), right: Box::new(self.parse_concat()?), line });
            }
            if self.is_word("not", 1) && self.is_word("equal", 2) && self.is_word("to", 3) {
                self.advance(); self.advance(); self.advance(); self.advance();
                return Ok(Expr::Binary { op: BinOp::Neq, left: Box::new(left), right: Box::new(self.parse_concat()?), line });
            }
            if self.is_word("at", 1) && self.is_word("least", 2) {
                self.advance(); self.advance(); self.advance();
                return Ok(Expr::Binary { op: BinOp::Gte, left: Box::new(left), right: Box::new(self.parse_concat()?), line });
            }
            if self.is_word("at", 1) && self.is_word("most", 2) {
                self.advance(); self.advance(); self.advance();
                return Ok(Expr::Binary { op: BinOp::Lte, left: Box::new(left), right: Box::new(self.parse_concat()?), line });
            }
        }
        Ok(left)
    }

    fn parse_concat(&mut self) -> Result<Expr, TrickyError> {
        let mut left = self.parse_primary()?;
        while matches!(self.peek(0).kind, TokenKind::Plus) {
            self.advance();
            let right = self.parse_primary()?;
            left = Expr::Concat(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_primary(&mut self) -> Result<Expr, TrickyError> {
        let t = self.peek(0).clone();
        match t.kind {
            TokenKind::Number(n) => { self.advance(); Ok(Expr::Number(n)) }
            TokenKind::Text(s) => { self.advance(); Ok(Expr::Text(s)) }
            TokenKind::Boolean(b) => { self.advance(); Ok(Expr::Boolean(b)) }
            TokenKind::LParen => {
                self.advance();
                let e = self.parse_expr()?;
                if matches!(self.peek(0).kind, TokenKind::RParen) { self.advance(); }
                Ok(e)
            }
            TokenKind::LBracket => {
                self.advance();
                let mut items = Vec::new();
                while !matches!(self.peek(0).kind, TokenKind::RBracket | TokenKind::Eof) {
                    items.push(self.parse_expr()?);
                    if matches!(self.peek(0).kind, TokenKind::Comma) { self.advance(); }
                }
                if matches!(self.peek(0).kind, TokenKind::RBracket) { self.advance(); }
                Ok(Expr::List(items))
            }
            TokenKind::Ident(w) => {
                match w.as_str() {
                    "add" => {
                        let line = self.advance().line;
                        let a = self.parse_concat()?;
                        self.expect_word("and")?;
                        let b = self.parse_concat()?;
                        Ok(Expr::Binary { op: BinOp::Add, left: Box::new(a), right: Box::new(b), line })
                    }
                    "subtract" => {
                        let line = self.advance().line;
                        let a = self.parse_concat()?;
                        self.expect_word("from")?;
                        let b = self.parse_concat()?;
                        Ok(Expr::Binary { op: BinOp::Sub, left: Box::new(b), right: Box::new(a), line })
                    }
                    "multiply" => {
                        let line = self.advance().line;
                        let a = self.parse_concat()?;
                        self.expect_word("by")?;
                        let b = self.parse_concat()?;
                        Ok(Expr::Binary { op: BinOp::Mul, left: Box::new(a), right: Box::new(b), line })
                    }
                    "divide" => {
                        let line = self.advance().line;
                        let a = self.parse_concat()?;
                        self.expect_word("by")?;
                        let b = self.parse_concat()?;
                        Ok(Expr::Binary { op: BinOp::Div, left: Box::new(a), right: Box::new(b), line })
                    }
                    "run" => {
                        let line = self.advance().line;
                        let mut parts = Vec::new();
                        while let TokenKind::Ident(p) = self.peek(0).kind.clone() {
                            if p == "with" { break; }
                            parts.push(p);
                            self.advance();
                        }
                        let mut args = Vec::new();
                        if self.is_word("with", 0) {
                            self.advance();
                            args.push(self.parse_concat()?);
                            while self.is_word("and", 0) {
                                self.advance();
                                args.push(self.parse_concat()?);
                            }
                        }
                        Ok(Expr::Call { name: parts.join(" "), args, line })
                    }
                    _ => {
                        let line = self.advance().line;
                        Ok(Expr::Ident(w, line))
                    }
                }
            }
            _ => Err(TrickyError::new(
                "Syntax Error",
                format!("Unexpected token {:?}.", t.kind),
                self.file,
                t.line,
                "Check that every expression is complete.",
            )),
        }
    }
}
