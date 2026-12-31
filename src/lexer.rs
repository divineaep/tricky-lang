use crate::error::TrickyError;
use crate::token::{Token, TokenKind};

pub struct Lexer<'a> {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
    file: &'a str,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &str, file: &'a str) -> Self {
        let normalized = source.replace("\r\n", "\n");
        Self {
            chars: normalized.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
            file,
        }
    }

    fn peek(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.chars.get(self.pos).copied()?;
        self.pos += 1;
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(ch)
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, TrickyError> {
        let mut tokens = Vec::new();
        while let Some(ch) = self.peek(0) {
            if ch == ' ' || ch == '\t' {
                self.advance();
                continue;
            }
            if ch == '#' {
                while let Some(c) = self.peek(0) {
                    if c == '\n' { break; }
                    self.advance();
                }
                continue;
            }
            if ch == '\n' {
                let (line, col) = (self.line, self.col);
                self.advance();
                if !matches!(tokens.last().map(|t: &Token| &t.kind), Some(TokenKind::Newline) | None) {
                    tokens.push(Token { kind: TokenKind::Newline, line, col });
                }
                continue;
            }
            let (line, col) = (self.line, self.col);
            match ch {
                '+' => { self.advance(); tokens.push(Token { kind: TokenKind::Plus, line, col }); }
                '(' => { self.advance(); tokens.push(Token { kind: TokenKind::LParen, line, col }); }
                ')' => { self.advance(); tokens.push(Token { kind: TokenKind::RParen, line, col }); }
                '[' => { self.advance(); tokens.push(Token { kind: TokenKind::LBracket, line, col }); }
                ']' => { self.advance(); tokens.push(Token { kind: TokenKind::RBracket, line, col }); }
                ',' => { self.advance(); tokens.push(Token { kind: TokenKind::Comma, line, col }); }
                '"' => tokens.push(self.read_string()?),
                c if c.is_ascii_digit() || (c == '-' && self.peek(1).is_some_and(|n| n.is_ascii_digit())) => {
                    tokens.push(self.read_number())
                }
                c if c.is_ascii_alphabetic() || c == '_' => tokens.push(self.read_ident()),
                _ => {
                    return Err(TrickyError::new(
                        "Syntax Error",
                        format!("Unexpected character '{}'.", ch),
                        self.file,
                        line,
                        "Remove this character or wrap it in quotes if it is text.",
                    ));
                }
            }
        }
        tokens.push(Token { kind: TokenKind::Eof, line: self.line, col: self.col });
        Ok(tokens)
    }

    fn read_string(&mut self) -> Result<Token, TrickyError> {
        let (line, col) = (self.line, self.col);
        self.advance(); // opening quote
        let mut s = String::new();
        while let Some(c) = self.peek(0) {
            if c == '"' {
                self.advance();
                return Ok(Token { kind: TokenKind::Text(s), line, col });
            }
            if c == '\\' {
                self.advance();
                match self.advance() {
                    Some('n') => s.push('\n'),
                    Some('t') => s.push('\t'),
                    Some('"') => s.push('"'),
                    Some('\\') => s.push('\\'),
                    Some(other) => s.push(other),
                    None => break,
                }
            } else {
                s.push(c);
                self.advance();
            }
        }
        Err(TrickyError::new(
            "Syntax Error",
            "Text was started with a quote (\") but never closed.",
            self.file,
            line,
            "Add a closing \" at the end of your text.",
        ))
    }

    fn read_number(&mut self) -> Token {
        let (line, col) = (self.line, self.col);
        let mut raw = String::new();
        if self.peek(0) == Some('-') {
            raw.push(self.advance().unwrap());
        }
        while let Some(c) = self.peek(0) {
            if c.is_ascii_digit() { raw.push(self.advance().unwrap()); } else { break; }
        }
        if self.peek(0) == Some('.') && self.peek(1).is_some_and(|c| c.is_ascii_digit()) {
            raw.push(self.advance().unwrap());
            while let Some(c) = self.peek(0) {
                if c.is_ascii_digit() { raw.push(self.advance().unwrap()); } else { break; }
            }
        }
        Token { kind: TokenKind::Number(raw.parse::<f64>().unwrap_or(0.0)), line, col }
    }

    fn read_ident(&mut self) -> Token {
        let (line, col) = (self.line, self.col);
        let mut raw = String::new();
        while let Some(c) = self.peek(0) {
            if c.is_ascii_alphanumeric() || c == '_' {
                raw.push(self.advance().unwrap());
            } else {
                break;
            }
        }
        let kind = match raw.as_str() {
            "true" => TokenKind::Boolean(true),
            "false" => TokenKind::Boolean(false),
            _ => TokenKind::Ident(raw),
        };
        Token { kind, line, col }
    }
}
