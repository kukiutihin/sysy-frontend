use ast::*;
use lexer::TokenType::*;
use lexer::{Token, TokenType};

use crate::Parser;

fn all_eq(ps: Vec<(Vec<TokenType>, File)>) {
    for (types, expected) in ps {
        let mut tokens: Vec<Token> = types
            .into_iter()
            .map(|typ| Token {
                typ,
                line: 1,
                column: 1,
                length: 1,
            })
            .collect();
        tokens.push(Token {
            typ: TokenType::Eof,
            line: 1,
            column: 1,
            length: 0,
        });

        let eof = tokens.last().unwrap().clone();
        let mut parser = Parser::new(&tokens, &eof);
        parser.parse();

        assert_eq!(*parser.get_file(), expected);
    }
}

fn idt(s: &str) -> TokenType {
    TokenType::Identifier(s.to_string())
}
fn b(e: Expr) -> Box<Expr> {
    Box::new(e)
}
fn int_e(n: i32) -> Expr {
    Expr::Literal(Literal::Integer(n))
}
fn flt_e(f: f32) -> Expr {
    Expr::Literal(Literal::Float(f))
}
fn ref_e(s: &str) -> Expr {
    Expr::Ref(s.to_string())
}
fn bin(l: Expr, op: BinOp, r: Expr) -> Expr {
    Expr::Bin(b(l), op, b(r))
}
fn un(op: UnaryOp, e: Expr) -> Expr {
    Expr::Unary(op, b(e))
}

fn in_main(body: Vec<TokenType>) -> Vec<TokenType> {
    let mut v = vec![Int, idt("main"), OpenParen, CloseParen, OpenBrace];
    v.extend(body);
    v.push(CloseBrace);
    v
}
fn main_with(items: Vec<BlockItem>) -> File {
    File {
        decls: vec![Decl::Func(FuncDecl {
            ret_ty: Type::Int,
            params: vec![],
            body: Block { statements: items },
            ident: "main".to_string(),
        })],
    }
}
fn st(s: Statement) -> BlockItem {
    BlockItem::Statement(s)
}

fn ret_case(expr_toks: Vec<TokenType>, expr: Expr) -> (Vec<TokenType>, File) {
    let mut body = vec![Return];
    body.extend(expr_toks);
    body.push(Semi);
    (
        in_main(body),
        main_with(vec![st(Statement::Return(Some(expr)))]),
    )
}

#[test]
fn parser_all_ast_test() {
    all_eq(vec![
        // int x;
        (
            vec![Int, idt("x"), Semi],
            File {
                decls: vec![Decl::Var(VarDecl {
                    is_const: false,
                    ty: Type::Int,
                    ident: "x".into(),
                    initializer: None,
                })],
            },
        ),
        // const int c = 5;
        (
            vec![Const, Int, idt("c"), Assign, IntConst(5), Semi],
            File {
                decls: vec![Decl::Var(VarDecl {
                    is_const: true,
                    ty: Type::Int,
                    ident: "c".into(),
                    initializer: Some(InitExpr::Expr(int_e(5))),
                })],
            },
        ),
        // float pi = 3.14;
        (
            vec![Float, idt("pi"), Assign, FloatConst(3.14), Semi],
            File {
                decls: vec![Decl::Var(VarDecl {
                    is_const: false,
                    ty: Type::Float,
                    ident: "pi".into(),
                    initializer: Some(InitExpr::Expr(flt_e(3.14))),
                })],
            },
        ),
        // int a[3];
        (
            vec![Int, idt("a"), OpenBrack, IntConst(3), CloseBrack, Semi],
            File {
                decls: vec![Decl::Var(VarDecl {
                    is_const: false,
                    ty: Type::Array(ArrayType {
                        elem: Box::new(Type::Int),
                        dim: Some(int_e(3)),
                    }),
                    ident: "a".into(),
                    initializer: None,
                })],
            },
        ),
        // int a[2] = {1, 2};
        (
            vec![
                Int,
                idt("a"),
                OpenBrack,
                IntConst(2),
                CloseBrack,
                Assign,
                OpenBrace,
                IntConst(1),
                Comma,
                IntConst(2),
                CloseBrace,
                Semi,
            ],
            File {
                decls: vec![Decl::Var(VarDecl {
                    is_const: false,
                    ty: Type::Array(ArrayType {
                        elem: Box::new(Type::Int),
                        dim: Some(int_e(2)),
                    }),
                    ident: "a".into(),
                    initializer: Some(InitExpr::ArrayLit {
                        elems: vec![InitExpr::Expr(int_e(1)), InitExpr::Expr(int_e(2))],
                    }),
                })],
            },
        ),
        // int a[2][2] = {{1, 2}, {3, 4}};
        (
            vec![
                Int,
                idt("a"),
                OpenBrack,
                IntConst(2),
                CloseBrack,
                OpenBrack,
                IntConst(2),
                CloseBrack,
                Assign,
                OpenBrace,
                OpenBrace,
                IntConst(1),
                Comma,
                IntConst(2),
                CloseBrace,
                Comma,
                OpenBrace,
                IntConst(3),
                Comma,
                IntConst(4),
                CloseBrace,
                CloseBrace,
                Semi,
            ],
            File {
                decls: vec![Decl::Var(VarDecl {
                    is_const: false,
                    ty: Type::Array(ArrayType {
                        elem: Box::new(Type::Array(ArrayType {
                            elem: Box::new(Type::Int),
                            dim: Some(int_e(2)),
                        })),
                        dim: Some(int_e(2)),
                    }),
                    ident: "a".into(),
                    initializer: Some(InitExpr::ArrayLit {
                        elems: vec![
                            InitExpr::ArrayLit {
                                elems: vec![InitExpr::Expr(int_e(1)), InitExpr::Expr(int_e(2))],
                            },
                            InitExpr::ArrayLit {
                                elems: vec![InitExpr::Expr(int_e(3)), InitExpr::Expr(int_e(4))],
                            },
                        ],
                    }),
                })],
            },
        ),
        // void f() {}
        (
            vec![Void, idt("f"), OpenParen, CloseParen, OpenBrace, CloseBrace],
            File {
                decls: vec![Decl::Func(FuncDecl {
                    ret_ty: Type::Void,
                    params: vec![],
                    body: Block { statements: vec![] },
                    ident: "f".into(),
                })],
            },
        ),
        // int add(int a, int b) { return a + b; }
        (
            vec![
                Int,
                idt("add"),
                OpenParen,
                Int,
                idt("a"),
                Comma,
                Int,
                idt("b"),
                CloseParen,
                OpenBrace,
                Return,
                idt("a"),
                Plus,
                idt("b"),
                Semi,
                CloseBrace,
            ],
            File {
                decls: vec![Decl::Func(FuncDecl {
                    ret_ty: Type::Int,
                    params: vec![
                        FuncParam {
                            ident: "a".into(),
                            ty: Type::Int,
                        },
                        FuncParam {
                            ident: "b".into(),
                            ty: Type::Int,
                        },
                    ],
                    body: Block {
                        statements: vec![st(Statement::Return(Some(bin(
                            ref_e("a"),
                            BinOp::Add,
                            ref_e("b"),
                        ))))],
                    },
                    ident: "add".into(),
                })],
            },
        ),
        // return;
        (
            in_main(vec![Return, Semi]),
            main_with(vec![st(Statement::Return(None))]),
        ),
        // int y = 0;             (local declaration)
        (
            in_main(vec![Int, idt("y"), Assign, IntConst(0), Semi]),
            main_with(vec![BlockItem::Decl(VarDecl {
                is_const: false,
                ty: Type::Int,
                ident: "y".into(),
                initializer: Some(InitExpr::Expr(int_e(0))),
            })]),
        ),
        // x = 5;
        (
            in_main(vec![idt("x"), Assign, IntConst(5), Semi]),
            main_with(vec![st(Statement::Assign {
                left: ref_e("x"),
                right: int_e(5),
            })]),
        ),
        // f();
        (
            in_main(vec![idt("f"), OpenParen, CloseParen, Semi]),
            main_with(vec![st(Statement::Expression(Expr::Call {
                func_name: "f".into(),
                args: vec![],
            }))]),
        ),
        // { }
        (
            in_main(vec![OpenBrace, CloseBrace]),
            main_with(vec![st(Statement::Block(Block { statements: vec![] }))]),
        ),
        // break;
        (
            in_main(vec![Break, Semi]),
            main_with(vec![st(Statement::Break)]),
        ),
        // continue;
        (
            in_main(vec![Continue, Semi]),
            main_with(vec![st(Statement::Continue)]),
        ),
        // if (x) x = 1; else x = 2;
        (
            in_main(vec![
                If,
                OpenParen,
                idt("x"),
                CloseParen,
                idt("x"),
                Assign,
                IntConst(1),
                Semi,
                Else,
                idt("x"),
                Assign,
                IntConst(2),
                Semi,
            ]),
            main_with(vec![st(Statement::If {
                cond: ref_e("x"),
                then_branch: Box::new(Statement::Assign {
                    left: ref_e("x"),
                    right: int_e(1),
                }),
                else_branch: Some(Box::new(Statement::Assign {
                    left: ref_e("x"),
                    right: int_e(2),
                })),
            })]),
        ),
        // while (x) break;
        (
            in_main(vec![While, OpenParen, idt("x"), CloseParen, Break, Semi]),
            main_with(vec![st(Statement::While {
                cond: ref_e("x"),
                body: Box::new(Statement::Break),
            })]),
        ),
        // return 1 + 2 * 3;
        ret_case(
            vec![IntConst(1), Plus, IntConst(2), Star, IntConst(3)],
            bin(int_e(1), BinOp::Add, bin(int_e(2), BinOp::Mul, int_e(3))),
        ),
        // return (1 + 2) * 3;
        ret_case(
            vec![
                OpenParen,
                IntConst(1),
                Plus,
                IntConst(2),
                CloseParen,
                Star,
                IntConst(3),
            ],
            bin(bin(int_e(1), BinOp::Add, int_e(2)), BinOp::Mul, int_e(3)),
        ),
        // return 6 / 2 - 1 % 4;
        ret_case(
            vec![
                IntConst(6),
                Slash,
                IntConst(2),
                Minus,
                IntConst(1),
                Percent,
                IntConst(4),
            ],
            bin(
                bin(int_e(6), BinOp::Div, int_e(2)),
                BinOp::Sub,
                bin(int_e(1), BinOp::Rem, int_e(4)),
            ),
        ),
        // return 1 < 2 && 3;
        ret_case(
            vec![IntConst(1), Lt, IntConst(2), And, IntConst(3)],
            bin(bin(int_e(1), BinOp::Lt, int_e(2)), BinOp::LAnd, int_e(3)),
        ),
        // return 1 <= 2 || 3 != 4;
        ret_case(
            vec![
                IntConst(1),
                Le,
                IntConst(2),
                Or,
                IntConst(3),
                Neq,
                IntConst(4),
            ],
            bin(
                bin(int_e(1), BinOp::Le, int_e(2)),
                BinOp::LOr,
                bin(int_e(3), BinOp::Neq, int_e(4)),
            ),
        ),
        // return 1 > 2 >= 3 == 4;
        ret_case(
            vec![
                IntConst(1),
                Gt,
                IntConst(2),
                Ge,
                IntConst(3),
                Eq,
                IntConst(4),
            ],
            bin(
                bin(bin(int_e(1), BinOp::Gt, int_e(2)), BinOp::Ge, int_e(3)),
                BinOp::Eq,
                int_e(4),
            ),
        ),
        // return -1; +1; !0;
        ret_case(vec![Minus, IntConst(1)], un(UnaryOp::Neg, int_e(1))),
        ret_case(vec![Plus, IntConst(1)], un(UnaryOp::Pos, int_e(1))),
        ret_case(vec![Bang, IntConst(0)], un(UnaryOp::Not, int_e(0))),
        // return -a * b;
        ret_case(
            vec![Minus, idt("a"), Star, idt("b")],
            bin(un(UnaryOp::Neg, ref_e("a")), BinOp::Mul, ref_e("b")),
        ),
        // return g(1, 2);
        ret_case(
            vec![
                idt("g"),
                OpenParen,
                IntConst(1),
                Comma,
                IntConst(2),
                CloseParen,
            ],
            Expr::Call {
                func_name: "g".into(),
                args: vec![int_e(1), int_e(2)],
            },
        ),
        // return a[1];
        ret_case(
            vec![idt("a"), OpenBrack, IntConst(1), CloseBrack],
            Expr::Subscript {
                base: b(ref_e("a")),
                index: b(int_e(1)),
            },
        ),
    ]);
}

fn all_error(ps: Vec<Vec<TokenType>>) {
    for types in ps {
        let mut tokens: Vec<Token> = types
            .into_iter()
            .map(|typ| Token {
                typ,
                line: 1,
                column: 1,
                length: 1,
            })
            .collect();
        tokens.push(Token {
            typ: TokenType::Eof,
            line: 1,
            column: 1,
            length: 0,
        });

        let eof = tokens.last().unwrap().clone();
        let mut parser = Parser::new(&tokens, &eof);
        parser.parse();

        println!("{:?}", tokens);
        assert!(parser.get_errors().len() > 0);
    }
}

#[test]
fn parser_expect_error_test() {
    all_error(vec![
        // int x = 5 (missing ';')
        vec![Int, idt("x"), Assign, IntConst(5)],
        // int = 5; (missing identifier)
        vec![Int, Assign, IntConst(5), Semi],
        // x = 5; (top-level: missing type)
        vec![idt("x"), Assign, IntConst(5), Semi],
        // int a[3; (missing ']')
        vec![Int, idt("a"), OpenBrack, IntConst(3), Semi],
        // ; (stray token, not a declaration)
        vec![Semi],
        // int f() { (missing '}')
        vec![Int, idt("f"), OpenParen, CloseParen, OpenBrace],
        // int f(int) {} (parameter with no name)
        vec![
            Int,
            idt("f"),
            OpenParen,
            Int,
            CloseParen,
            OpenBrace,
            CloseBrace,
        ],
        // int f(   {}   (missing ')' )
        vec![Int, idt("f"), OpenParen, OpenBrace, CloseBrace],
        // if (x { }   (missing ')' )
        in_main(vec![If, OpenParen, idt("x"), OpenBrace, CloseBrace]),
        // while () {} (empty condition)
        in_main(vec![While, OpenParen, CloseParen, OpenBrace, CloseBrace]),
        // 1 = 2; (assign to non-lvalue)
        in_main(vec![IntConst(1), Assign, IntConst(2), Semi]),
        // return 1 + ; (missing right operand)
        in_main(vec![Return, IntConst(1), Plus, Semi]),
        // return * 2; (leading binary operator)
        in_main(vec![Return, Star, IntConst(2), Semi]),
        // return (1 + 2;(unclosed paren)
        in_main(vec![
            Return,
            OpenParen,
            IntConst(1),
            Plus,
            IntConst(2),
            Semi,
        ]),
        // return f(1,); (missing arg)
        in_main(vec![
            Return,
            idt("f"),
            OpenParen,
            IntConst(1),
            Comma,
            CloseParen,
            Semi,
        ]),
        // return 1 + * 2; (two operators in a row)
        in_main(vec![Return, IntConst(1), Plus, Star, IntConst(2), Semi]),
    ]);
}
