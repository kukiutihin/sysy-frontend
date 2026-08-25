use std::vec;

use super::*;
use TokenType::*;

fn all_eq(ps: Vec<(&str, TokenType)>) {
    for (raw, expected) in ps {
        let mut lex = Lexer::new(raw.as_bytes());
        lex.process();
        let tokens = lex.get_tokens();
        assert_eq!(tokens[0].clone().typ, expected)
    }
}

fn expect_error(raw: &str) {
    let mut lex = Lexer::new(raw.as_bytes());
    lex.process();
    if lex.get_errors().len() <= 0 {
        panic!("Raw string: {}, missing error", raw)
    }
}

fn expect_errors(ps: Vec<&str>) {
    for raw in ps {
        expect_error(raw);
    }
}

#[test]
fn lexer_all_tokens_test() {
    all_eq(vec![
        ("(", OpenParen),
        (")", CloseParen),
        ("{", OpenBrace),
        ("}", CloseBrace),
        ("[", OpenBrack),
        ("]", CloseBrack),
        (",", Comma),
        (";", Semi),
        ("+", Plus),
        ("-", Minus),
        ("*", Star),
        ("/", Slash),
        ("%", Percent),
        ("=", Assign),
        ("==", Eq),
        ("!=", Neq),
        ("<", Lt),
        (">", Gt),
        ("<=", Le),
        (">=", Ge),
        ("||", Or),
        ("&&", And),
        ("!", Bang),
        ("if", If),
        ("else", Else),
        ("while", While),
        ("break", Break),
        ("continue", Continue),
        ("return", Return),
        ("int", Int),
        ("float", Float),
        ("const", Const),
        ("void", Void),
        ("42", IntConst(42)),
        ("052", IntConst(42)),
        ("0x2A", IntConst(42)),
        ("3.14", FloatConst(3.14)),
        ("foo", Identifier("foo".to_string())),
    ]);
}

#[test]
fn lexer_errors_expected_test() {
    expect_errors(vec![
        "?",
        "&",
        "|",
        "&&&",
        "|||",
        "4id",
        "0x1M",
        "0987",
        "19.8skib",
        "2347923472934927348",
    ])
}

#[test]
fn lexer_positions_test() {
    let raw = b"skibobchik  +\n1987\n\n\n 19\n87";
    let mut lex = Lexer::new(raw);
    lex.process();
    assert_eq!(
        lex.get_tokens(),
        vec![
            Token {
                typ: Identifier("skibobchik".to_string()),
                line: 1,
                column: 1,
                length: 10
            },
            Token {
                typ: Plus,
                line: 1,
                column: 13,
                length: 1
            },
            Token {
                typ: IntConst(1987),
                line: 2,
                column: 1,
                length: 4
            },
            Token {
                typ: IntConst(19),
                line: 5,
                column: 2,
                length: 2
            },
            Token {
                typ: IntConst(87),
                line: 6,
                column: 1,
                length: 2
            },
            Token {
                typ: Eof,
                line: 6,
                column: 3,
                length: 0
            }
        ]
    );
}

#[test]
fn lexer_same_identifiers_test() {
    let raw = b"keks87 keks86";
    let mut lex = Lexer::new(raw);
    lex.process();
    assert_ne!(lex.get_tokens()[0].typ, lex.get_tokens()[1].typ);

    let raw = b"keks87 keks87";
    let mut lex = Lexer::new(raw);
    lex.process();
    assert_eq!(lex.get_tokens()[0].typ, lex.get_tokens()[1].typ);
}

#[test]
fn lexer_skip_whitespace_test() {
    let mut lex = Lexer::new(b"\t\r 42 \t\r");
    lex.process();
    let t = lex.get_tokens();
    assert_eq!(t.len(), 2);
    assert_eq!(t[0].typ, IntConst(42));

    let mut lex = Lexer::new(b"1\t+\r2");
    lex.process();
    let kinds: Vec<_> = lex.get_tokens().iter().map(|x| x.typ.clone()).collect();
    assert_eq!(kinds, vec![IntConst(1), Plus, IntConst(2), Eof]);

    let mut lex = Lexer::new(b"  \t\r\n  ");
    lex.process();
    assert_eq!(lex.get_tokens().len(), 1);

    let mut lex = Lexer::new(b"");
    lex.process();
    assert_eq!(lex.get_tokens().len(), 1);
}

#[test]
fn lexer_max_reach_test() {
    all_eq(vec![
        ("===", Eq),
        ("<==", Le),
        ("return1", Identifier("return1".to_string())),
        ("iff", Identifier("iff".to_string())),
    ]);
}
