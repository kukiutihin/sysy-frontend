#[cfg(test)]
mod tests;

use std::collections::HashMap;

use crate::RenderError::LineNotFound;

pub type Offset = usize;
pub type LineBounds = (Offset, Offset);

pub fn compute_begins(content: &[u8]) -> HashMap<Offset, LineBounds> {
    let mut last = 0;
    let mut line = 1;
    let mut res = HashMap::new();
    for (i, b) in content.iter().enumerate() {
        if *b == b'\n' || i + 1 == content.len() {
            res.insert(line, (last, i));
            last = i + 1;
            line += 1;
        }
    }
    res
}

pub enum Severity {
    Warning,
    Error,
}

pub struct Span {
    pub line: usize,
    pub column: usize,
    pub length: usize,
}

pub struct Diagnostic {
    pub message: String,
    pub span: Span,
    pub severity: Severity,
}

#[derive(Debug)]
pub enum RenderError {
    LineNotFound(usize),
}

impl RenderError {
    pub fn to_string(&self) -> String {
        match self {
            LineNotFound(line) => format!("Received diagnostic with incorrect line: {}.", line),
        }
    }
}

pub fn render_error(
    diagnostic: &Diagnostic,
    raw: &[u8],
    lines: &HashMap<Offset, LineBounds>,
    path: &str,
) -> Result<String, RenderError> {
    let line = diagnostic.span.line;
    let column = diagnostic.span.column;
    let length = diagnostic.span.length;

    let (begin, end) = match lines.get(&line) {
        Some(x) => x,
        None => return Err(LineNotFound(line)),
    };

    let code = String::from_utf8_lossy(&raw[*begin..=*end]);

    let (sev, color) = match &diagnostic.severity {
        Severity::Warning => ("warning", "\x1b[33m"),
        Severity::Error => ("error", "\x1b[31m"),
    };
    let reset = "\x1b[0m";
    let underline = format!("{}{}", " ".repeat(column), "^".repeat(length));

    let bold = "\x1b[1m";
    let underline_offset = " ".repeat(line.to_string().len() + 2);

    let res = format!(
        "{bold}{color}{sev}{reset}: {}\n \
         {bold}{color}-->{reset} {} (line {}, {}:{}) \n\n \
        \t{} | {code}\n \
        \t{underline_offset}{bold}{color}{underline}{reset}",
        diagnostic.message,
        path,
        line,
        column,
        column + length,
        line
    );

    Ok(res)
}
