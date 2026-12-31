#[derive(Debug, Clone)]
pub struct TrickyError {
    pub kind: &'static str,
    pub message: String,
    pub file: String,
    pub line: usize,
    pub suggestion: String,
}

impl TrickyError {
    pub fn new(kind: &'static str, message: impl Into<String>, file: impl Into<String>, line: usize, suggestion: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            file: file.into(),
            line,
            suggestion: suggestion.into(),
        }
    }

    pub fn format(&self) -> String {
        let mut out = format!(
            "Tricky Error ({}):\n  {}\n  File: {}\n  Line: {}",
            self.kind, self.message, self.file, self.line
        );
        if !self.suggestion.is_empty() {
            out.push_str(&format!("\n  Suggestion: {}", self.suggestion));
        }
        out
    }
}
