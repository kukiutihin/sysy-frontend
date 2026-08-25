#[cfg(test)]
mod tests;

use crate::TokenType::*;

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub typ: TokenType,

    pub line: u32,
    pub column: u32,
    pub length: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    IntConst(i32),
    FloatConst(f32),
    Identifier(String),

    OpenParen,  // (
    CloseParen, // )
    OpenBrace,  // {
    CloseBrace, // }
    OpenBrack,  // [
    CloseBrack, // ]

    Comma, // ,
    Semi,  // ;

    Plus,    // +
    Minus,   // -
    Star,    // *
    Slash,   // /
    Percent, // %

    Assign, // =
    Eq,     // ==
    Neq,    // !=
    Lt,     // <
    Gt,     // >
    Le,     // <=
    Ge,     // >=

    Or,   // ||
    And,  // &&
    Bang, // !

    If,
    Else,
    While,
    Break,
    Continue,
    Return,
    Int,
    Float,
    Const,
    Void,

    Eof,
    Error(String),
}

impl std::fmt::Display for TokenType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            IntConst(_) => "int constant",
            FloatConst(_) => "float constant",
            Identifier(_) => "identifier",

            OpenParen => "(",
            CloseParen => ")",
            OpenBrace => "{",
            CloseBrace => "}",
            OpenBrack => "[",
            CloseBrack => "]",

            Comma => ",",
            Semi => ";",
            Plus => "+",
            Minus => "-",
            Star => "*",
            Slash => "/",
            Percent => "%",

            Assign => "=",
            Eq => "==",
            Neq => "!=",
            Lt => "<",
            Gt => ">",
            Le => "<=",
            Ge => ">=",

            Or => "||",
            And => "&&",
            Bang => "!",

            If => "if",
            Else => "else",
            While => "while",
            Break => "break",
            Continue => "continue",
            Return => "return",
            Int => "int",
            Float => "float",
            Const => "const",
            Void => "void",

            _ => "skib",
        };
        f.write_str(s)
    }
}

fn keyword(s: &str) -> Option<TokenType> {
    Some(match s {
        "if" => If,
        "else" => Else,
        "while" => While,
        "break" => Break,
        "continue" => Continue,
        "return" => Return,
        "int" => Int,
        "float" => Float,
        "const" => Const,
        "void" => Void,
        _ => return None,
    })
}

pub struct Lexer<'a> {
    line: u32,
    start: u32,
    current: u32,
    column: u32,

    content: &'a [u8],
    tokens: Vec<Token>,
    errors: Vec<Token>,
}

impl<'a> Lexer<'a> {
    pub fn new(raw: &'a [u8]) -> Self {
        Lexer {
            line: 1,
            start: 0,
            current: 0,
            column: 1,
            content: raw,
            tokens: Vec::new(),
            errors: Vec::new(),
        }
    }

    pub fn get_errors(&self) -> &[Token] {
        &self.errors
    }

    pub fn get_tokens(&self) -> &[Token] {
        &self.tokens
    }

    pub fn process(&mut self) {
        while !self.is_at_end() {
            self.start = self.current;
            self.scan_token();
        }
        self.tokens.push(Token {
            typ: TokenType::Eof,
            line: self.line,
            column: self.column,
            length: 0,
        });
    }

    fn scan_token(&mut self) {
        let token = self.advance();
        let start_col = self.column;
        if token == b'\n' {
            self.line += 1;
            self.column = 1;
            return;
        }
        if token == b'\t' || token == b'\r' || token == b' ' {
            return;
        }

        if token == b'/' {
            if self.peek() == b'*' {
                self.advance();
                self.skip_comment();
                return;
            }

            if self.peek() == b'/' {
                self.skip_line();
                return;
            }
        }

        let ty = self.get_type(token);
        let is_error = matches!(ty, Error(_));
        let token = Token {
            typ: ty,
            line: self.line,
            column: start_col - 1,
            length: self.current - self.start,
        };

        if is_error {
            self.errors.push(token)
        } else {
            self.tokens.push(token)
        }
    }

    fn get_type(&mut self, token: u8) -> TokenType {
        match token {
            b'(' => OpenParen,
            b')' => CloseParen,
            b'{' => OpenBrace,
            b'}' => CloseBrace,
            b'[' => OpenBrack,
            b']' => CloseBrack,

            b',' => Comma,
            b';' => Semi,

            b'+' => Plus,
            b'-' => Minus,
            b'*' => Star,
            b'/' => Slash,
            b'%' => Percent,

            b'=' => self.match_or(b'=', Eq, Assign),
            b'>' => self.match_or(b'=', Ge, Gt),
            b'<' => self.match_or(b'=', Le, Lt),

            b'&' => self.match_or_err(b'&', And, b'&'),
            b'|' => self.match_or_err(b'|', Or, b'|'),

            b'!' => self.match_or(b'=', Neq, Bang),

            _ => {
                if Self::is_digit(token) || token == b'.' {
                    return self.num_literal(token, token == b'.');
                }

                if Self::is_alpha(token) {
                    return self.identifier();
                }

                Error(Self::unexpected(token))
            }
        }
    }

    fn is_at_end(&self) -> bool {
        self.current as usize >= self.content.len()
    }

    fn advance(&mut self) -> u8 {
        if self.is_at_end() {
            return b'\0';
        }
        let b = self.content[self.current as usize];
        self.current += 1;
        self.column += 1;
        b
    }

    fn peek(&self) -> u8 {
        if self.is_at_end() {
            b'\0'
        } else {
            self.content[self.current as usize]
        }
    }

    fn next_is(&mut self, expected: u8) -> bool {
        if self.peek() != expected {
            return false;
        }
        self.current += 1;
        self.column += 1;
        true
    }

    fn skip_line(&mut self) {
        while !self.is_at_end() && self.peek() != b'\n' {
            self.advance();
        }
    }

    fn peek_next(&self) -> u8 {
        let i = self.current as usize + 1;
        if i >= self.content.len() {
            b'\0'
        } else {
            self.content[i]
        }
    }

    fn skip_comment(&mut self) {
        while !self.is_at_end() {
            if self.peek() == b'*' && self.peek_next() == b'/' {
                self.advance();
                self.advance();
                return;
            }
            if self.peek() == b'\n' {
                self.line += 1;
                self.column = 1;
            }
            self.advance();
        }
    }

    fn unexpected(token: u8) -> String {
        format!("Unexpected token: \'{}\'.", token as char)
    }

    fn match_or(&mut self, token: u8, then: TokenType, els: TokenType) -> TokenType {
        if self.next_is(token) {
            then
        } else {
            els
        }
    }

    fn match_or_err(&mut self, token: u8, then: TokenType, unexp_token: u8) -> TokenType {
        self.match_or(token, then, Error(Self::unexpected(unexp_token)))
    }

    fn is_digit(token: u8) -> bool {
        b'0' <= token && token <= b'9'
    }

    fn hex(&mut self) -> TokenType {
        let ds = self.current as usize;
        let mut is_float = false;
        while self.peek().is_ascii_hexdigit()
            || [b'.', b'p', b'P'].contains(&self.peek())
            || (is_float && [b'+', b'-'].contains(&self.peek()))
        {
            match self.peek() {
                b'.' | b'p' | b'P' => is_float = true,
                _ => (),
            }
            self.advance();
        }
        let de = self.current as usize;
        if ds == de {
            return Error("Hex literal with no digits after '0x'.".to_string());
        }
        let s = String::from_utf8_lossy(&self.content[ds..de]);
        if is_float {
            match parse_hex_float(&s) {
                Some(v) => FloatConst(v),
                None => Error(format!("Invalid float hex literal: 0x{}.", s)),
            }
        } else {
            match i32::from_str_radix(&s, 16) {
                Ok(v) => IntConst(v),
                Err(e) => Error(format!("Invalid hex literal ({}): 0x{}.", e, s)),
            }
        }
    }

    fn oct_or_float(&mut self) -> TokenType {
        let ds = self.current as usize;
        let mut is_float = false;
        while (b'0'..=b'9').contains(&self.peek()) {
            self.advance();
        }
        if self.peek() == b'.' {
            is_float = true;
            self.advance();
            while (b'0'..=b'9').contains(&self.peek()) {
                self.advance();
            }
        }
        if Self::is_digit(self.peek()) {
            let bad = self.peek() as char;
            self.advance();
            return Error(format!("Invalid octal digit: '{}'.", bad));
        }
        let s = String::from_utf8_lossy(&self.content[ds..self.current as usize]);
        if s.is_empty() {
            return IntConst(0);
        }

        match i32::from_str_radix(&s, 8)
            .map(|v| IntConst(v))
            .or_else(|e| {
                if is_float {
                    s.parse::<f32>()
                        .map(|v| FloatConst(v))
                        .map_err(|e| e.to_string())
                } else {
                    Err(e.to_string())
                }
            }) {
            Ok(tok) => tok,
            Err(e) => Error(format!("Invalid octal literal ({}): 0{}.", e, s)),
        }
    }

    fn skip_number(&mut self) {
        while Self::is_digit(self.peek()) {
            self.advance();
        }
    }

    fn skip_number_with_f(&mut self) -> bool {
        self.skip_number();
        if self.peek() == b'.' {
            self.advance();
            self.skip_number();
            if [b'e', b'E'].contains(&self.peek()) {
                self.advance();
                if [b'-', b'+'].contains(&self.peek()) {
                    self.advance();
                }
                self.skip_number();
            }
            return true;
        } else if [b'e', b'E'].contains(&self.peek()) {
            self.advance();
            if [b'-', b'+'].contains(&self.peek()) {
                self.advance();
            }
            self.skip_number();
            return true;
        }
        return false;
    }

    fn parse_float(&self, num: &str) -> TokenType {
        match num.parse::<f32>() {
            Ok(v) => {
                if v.is_infinite() {
                    Error(format!(
                        "Invalid float literal\
                        (number too large to fit into the float type): \
                        {}",
                        num
                    ))
                } else {
                    FloatConst(v)
                }
            }
            Err(e) => Error(format!(
                "Invalid float literal (parse error: {}): {}",
                e, num
            )),
        }
    }

    fn parse_int(&self, num: &str) -> TokenType {
        match num.parse::<i32>() {
            Ok(v) => IntConst(v),
            Err(e) => Error(format!("Invalid int literal ({}): {}.", e, num)),
        }
    }

    fn id_with_digit_first(&mut self) -> Option<TokenType> {
        if Self::is_alpha_numeric(self.peek()) {
            while Self::is_alpha(self.peek()) {
                self.advance();
            }

            let bad =
                String::from_utf8_lossy(&self.content[self.start as usize..self.current as usize])
                    .to_string();
            Some(Error(format!(
                "Invalid identifier (starting with digit): {}",
                bad
            )))
        } else {
            None
        }
    }

    fn from_option<T>(a: Option<T>, def: T) -> T {
        if let Some(x) = a {
            x
        } else {
            def
        }
    }

    fn num_literal(&mut self, token: u8, is_float: bool) -> TokenType {
        if token == b'0' && self.peek() != b'.' {
            let ty = match self.peek() {
                b'x' | b'X' => {
                    self.advance();
                    self.hex()
                }
                b'0'..=b'9' => self.oct_or_float(),
                _ => IntConst(0),
            };
            return Self::from_option(self.id_with_digit_first(), ty);
        }
        let is_float = self.skip_number_with_f() || is_float;
        let num =
            String::from_utf8_lossy(&self.content[self.start as usize..self.current as usize])
                .to_string();

        let typ = if is_float {
            self.parse_float(&num)
        } else {
            self.parse_int(&num)
        };

        Self::from_option(self.id_with_digit_first(), typ)
    }

    fn is_alpha(token: u8) -> bool {
        token >= b'a' && token <= b'z' || token >= b'A' && token <= b'Z' || token == b'_'
    }

    fn is_alpha_numeric(token: u8) -> bool {
        Self::is_alpha(token) || Self::is_digit(token)
    }

    fn identifier(&mut self) -> TokenType {
        while Self::is_alpha_numeric(self.peek()) {
            self.advance();
        }
        let bytes = &self.content[self.start as usize..self.current as usize];
        let s = std::str::from_utf8(bytes).unwrap();
        if let Some(kw) = keyword(s) {
            kw
        } else {
            Identifier(s.to_string())
        }
    }
}

fn parse_hex_float(mut s: &str) -> Option<f32> {
    let neg = s.starts_with('-');
    s = s
        .strip_prefix('-')
        .or_else(|| s.strip_prefix('+'))
        .unwrap_or(s);

    let (mantissa, exp) = s.split_once('p').or_else(|| s.split_once('P'))?;
    let exp = exp.parse::<i32>().ok()?;

    let (int_part, frac_part) = mantissa.split_once('.').unwrap_or((mantissa, ""));

    let mut val = if int_part.is_empty() {
        0.0
    } else {
        u64::from_str_radix(int_part, 16).ok()? as f32
    };

    let mut div = 1.0;
    for c in frac_part.chars() {
        div *= 16.0;
        val += (c.to_digit(16)? as f32) / div;
    }

    val *= 2f32.powi(exp);
    Some(if neg { -val } else { val })
}
