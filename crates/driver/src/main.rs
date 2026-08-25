use std::{fs, process::exit, str::FromStr};

use diagnostics::{compute_begins, render_error, Diagnostic, Severity::Error, Span};
use lexer::{Lexer, Token, TokenType};
use parser::{ExpectedBut, ParseError, Parser};
use semantic::MonadState;

#[derive(PartialEq, Debug)]
enum Stage {
    Lexer,
    AST,
    Semantic,
}

impl Default for Stage {
    fn default() -> Self {
        Stage::Semantic
    }
}

impl FromStr for Stage {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "lexer" => Ok(Stage::Lexer),
            "ast" => Ok(Stage::AST),
            "semantic" => Ok(Stage::Semantic),
            _ => Err(format!("Unknown stage: {}", s)),
        }
    }
}

struct Params {
    file: String,
    stage: Stage,
    dump: bool,
}

fn parse_params() -> Params {
    let mut file = None;
    let mut dump = false;
    let mut stage = None;

    let mut args_iter = std::env::args().skip(1);
    while let Some(param) = args_iter.next() {
        if param.starts_with('-') {
            match param.as_str() {
                "--dump" => dump = true,
                _ => {
                    if let Some(value) = param.strip_prefix("--stage=") {
                        stage = Some(value.parse().unwrap());
                    } else {
                        panic!("Unknown parameter {}", param);
                    }
                }
            }
        } else {
            file = Some(param);
        }
    }

    Params {
        file: file.expect("Missing file argument"),
        stage: stage.unwrap_or_default(),
        dump,
    }
}

fn main() -> std::io::Result<std::process::ExitCode> {
    let where_am_i = file!();

    let params = parse_params();
    let raw_string = fs::read_to_string(params.file)?;
    let raw = raw_string.as_bytes();

    let mut lexer = Lexer::new(raw);
    lexer.process();
    let tokens = lexer.get_tokens();
    let errors = lexer.get_errors();
    let diagnostics = lex_errors_to_diagnostics(errors);
    let lines = compute_begins(raw);
    let msgs: Vec<String> = diagnostics
        .iter()
        .map(|d| render_error(d, raw, &lines, where_am_i).unwrap())
        .collect();

    msgs.iter().for_each(|m| println!("{}", m));

    if params.stage == Stage::Lexer {
        if params.dump {
            println!("{:?}", tokens);
        }
        return Ok(std::process::ExitCode::SUCCESS);
    }

    if !msgs.is_empty() {
        exit(1);
    }

    let eof = tokens.last().expect("Token stream is empty");
    let mut parser = Parser::new(tokens, eof);
    parser.parse();

    let parse_diagnostics = parse_errors_to_diagnostics(parser.get_errors());
    let parse_msgs: Vec<String> = parse_diagnostics
        .iter()
        .map(|d| render_error(d, raw, &lines, where_am_i).unwrap())
        .collect();

    parse_msgs.iter().for_each(|m| println!("{}", m));

    if !parse_msgs.is_empty() {
        exit(1);
    }

    let ast = parser.get_file();

    if params.stage == Stage::AST {
        if params.dump {
            println!("{:#?}", ast);
        }
        return Ok(std::process::ExitCode::SUCCESS);
    }

    let mut state = MonadState::new();
    match state.semantic_check(ast) {
        Ok(_) => {
            if params.dump {
                println!("{:#?}", ast);
            }
        }
        Err(errors) => {
            errors
                .iter()
                .for_each(|err| println!("\x1b[31m\x1b[1merror\x1b[0m: {}", err));
            return Ok(std::process::ExitCode::FAILURE);
        }
    };

    Ok(std::process::ExitCode::SUCCESS)
}

fn parse_errors_to_diagnostics(errors: &[ParseError]) -> Vec<Diagnostic> {
    let mut ds = Vec::new();
    for e in errors {
        match e {
            ParseError::ExpectedBut(ExpectedBut {
                message,
                line,
                column,
                length,
                ..
            }) => {
                ds.push(Diagnostic {
                    message: message.clone(),
                    span: Span {
                        line: *line as usize,
                        column: *column as usize,
                        length: *length as usize,
                    },
                    severity: Error,
                });
            }
        }
    }
    ds
}

fn lex_errors_to_diagnostics(errors: &[Token]) -> Vec<Diagnostic> {
    errors
        .iter()
        .map(|e| {
            let msg = match &e.typ {
                TokenType::Error(m) => m.clone(),
                _ => String::new(),
            };
            Diagnostic {
                message: msg,
                span: Span {
                    line: e.line as usize,
                    column: e.column as usize,
                    length: e.length as usize,
                },
                severity: Error,
            }
        })
        .collect()
}
