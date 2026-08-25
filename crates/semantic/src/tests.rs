use crate::{MonadState, SemanticError, Table};
use ast::*;

fn int_lit(n: i32) -> Expr {
    Expr::Literal(Literal::Integer(n))
}

fn float_lit(f: f32) -> Expr {
    Expr::Literal(Literal::Float(f))
}

fn ref_e(name: &str) -> Expr {
    Expr::Ref(name.into())
}

fn int_ty() -> Type {
    Type::Int
}

fn float_ty() -> Type {
    Type::Float
}

fn array_ty(elem: Type, dim: i32) -> Type {
    Type::Array(ArrayType {
        elem: Box::new(elem),
        dim: Some(int_lit(dim)),
    })
}

fn ret(expr: Expr) -> BlockItem {
    BlockItem::Statement(Statement::Return(Some(expr)))
}

fn var(name: &str, ty: Type, init: Option<InitExpr>) -> Decl {
    Decl::Var(VarDecl {
        is_const: false,
        ty,
        ident: name.into(),
        initializer: init,
    })
}

fn const_var(name: &str, ty: Type, init: Option<InitExpr>) -> Decl {
    Decl::Var(VarDecl {
        is_const: true,
        ty,
        ident: name.into(),
        initializer: init,
    })
}

fn expr_init(expr: Expr) -> InitExpr {
    InitExpr::Expr(expr)
}

fn array_init(elems: Vec<InitExpr>) -> InitExpr {
    InitExpr::ArrayLit { elems }
}

fn stmt_expr(expr: Expr) -> BlockItem {
    BlockItem::Statement(Statement::Expression(expr))
}

fn stmt_assign(left: Expr, right: Expr) -> BlockItem {
    BlockItem::Statement(Statement::Assign { left, right })
}

fn local_var(name: &str, ty: Type, init: Option<InitExpr>) -> BlockItem {
    BlockItem::Decl(VarDecl {
        is_const: false,
        ty,
        ident: name.into(),
        initializer: init,
    })
}

fn local_const(name: &str, ty: Type, init: Option<InitExpr>) -> BlockItem {
    BlockItem::Decl(VarDecl {
        is_const: true,
        ty,
        ident: name.into(),
        initializer: init,
    })
}

fn func(name: &str, ret_ty: Type, params: Vec<FuncParam>, body: Vec<BlockItem>) -> Decl {
    Decl::Func(FuncDecl {
        ret_ty,
        params,
        body: Block { statements: body },
        ident: name.into(),
    })
}

fn param(name: &str, ty: Type) -> FuncParam {
    FuncParam {
        ident: name.into(),
        ty,
    }
}

fn check(file: File) -> Result<Table, Vec<SemanticError>> {
    let mut state = MonadState::new();
    match state.semantic_check(&file) {
        Ok(table) => Ok(table.clone()),
        Err(errors) => Err(errors.clone()),
    }
}

fn assert_has_error(errors: &[SemanticError], pred: impl Fn(&SemanticError) -> bool) {
    assert!(
        errors.iter().any(pred),
        "expected error not found; got: {errors:#?}"
    );
}

#[test]
fn simple_valid_declarations_are_ok() {
    let file = File {
        decls: vec![
            var("x", int_ty(), None),
            var("y", int_ty(), Some(expr_init(int_lit(1)))),
            var("z", float_ty(), Some(expr_init(float_lit(1.5)))),
            const_var("c", int_ty(), Some(expr_init(int_lit(5)))),
            var(
                "a",
                array_ty(int_ty(), 2),
                Some(array_init(vec![
                    expr_init(int_lit(1)),
                    expr_init(int_lit(2)),
                ])),
            ),
            var(
                "m",
                array_ty(array_ty(int_ty(), 2), 2),
                Some(array_init(vec![
                    array_init(vec![expr_init(int_lit(1)), expr_init(int_lit(2))]),
                    array_init(vec![expr_init(int_lit(3)), expr_init(int_lit(4))]),
                ])),
            ),
        ],
    };

    assert!(check(file).is_ok());
}

#[test]
fn globals_can_be_used_before_their_definition_order() {
    let file = File {
        decls: vec![
            func(
                "main",
                int_ty(),
                vec![],
                vec![
                    local_var("a", int_ty(), Some(expr_init(ref_e("later")))),
                    BlockItem::Statement(Statement::Return(Some(ref_e("a")))),
                ],
            ),
            var("later", int_ty(), Some(expr_init(int_lit(10)))),
        ],
    };

    assert!(check(file).is_ok());
}

#[test]
fn function_can_call_function_declared_later() {
    let file = File {
        decls: vec![
            func(
                "main",
                int_ty(),
                vec![],
                vec![BlockItem::Statement(Statement::Return(Some(Expr::Call {
                    func_name: "id".into(),
                    args: vec![int_lit(7)],
                })))],
            ),
            func(
                "id",
                int_ty(),
                vec![param("x", int_ty())],
                vec![BlockItem::Statement(Statement::Return(Some(ref_e("x"))))],
            ),
        ],
    };

    assert!(check(file).is_ok());
}

#[test]
fn local_shadowing_global_is_ok() {
    let file = File {
        decls: vec![
            var("x", int_ty(), Some(expr_init(int_lit(1)))),
            func(
                "main",
                int_ty(),
                vec![],
                vec![
                    local_var("x", float_ty(), Some(expr_init(float_lit(2.0)))),
                    BlockItem::Statement(Statement::Return(Some(int_lit(0)))),
                ],
            ),
        ],
    };

    assert!(check(file).is_ok());
}

#[test]
fn inner_block_shadowing_outer_local_is_ok() {
    let file = File {
        decls: vec![func(
            "main",
            int_ty(),
            vec![],
            vec![
                local_var("x", int_ty(), Some(expr_init(int_lit(1)))),
                BlockItem::Statement(Statement::Block(Block {
                    statements: vec![
                        local_var("x", float_ty(), Some(expr_init(float_lit(2.0)))),
                        stmt_expr(ref_e("x")),
                    ],
                })),
                BlockItem::Statement(Statement::Return(Some(ref_e("x")))),
            ],
        )],
    };

    assert!(check(file).is_ok());
}

#[test]
fn duplicate_global_variable_is_error() {
    let errors = check(File {
        decls: vec![var("x", int_ty(), None), var("x", int_ty(), None)],
    })
    .unwrap_err();

    assert_has_error(&errors, |e| {
        matches!(
            e,
            SemanticError::AlreadyExists { ident } if ident == "x"
        )
    });
}

#[test]
fn duplicate_local_variable_in_same_scope_is_error() {
    let errors = check(File {
        decls: vec![func(
            "main",
            int_ty(),
            vec![],
            vec![
                local_var("x", int_ty(), None),
                local_var("x", int_ty(), None),
                BlockItem::Statement(Statement::Return(Some(int_lit(0)))),
            ],
        )],
    })
    .unwrap_err();

    assert_has_error(&errors, |e| {
        matches!(
            e,
            SemanticError::AlreadyExists { ident } if ident == "x"
        )
    });
}

#[test]
fn undefined_variable_is_error() {
    let errors = check(File {
        decls: vec![func(
            "main",
            int_ty(),
            vec![],
            vec![BlockItem::Statement(Statement::Return(Some(ref_e(
                "missing",
            ))))],
        )],
    })
    .unwrap_err();

    assert_has_error(&errors, |e| {
        matches!(
            e,
            SemanticError::DoesntExists { ident } if ident == "missing"
        )
    });
}

#[test]
fn cannot_assign_to_const() {
    let errors = check(File {
        decls: vec![func(
            "main",
            int_ty(),
            vec![],
            vec![
                local_const("x", int_ty(), Some(expr_init(int_lit(1)))),
                stmt_assign(ref_e("x"), int_lit(2)),
                BlockItem::Statement(Statement::Return(Some(int_lit(0)))),
            ],
        )],
    })
    .unwrap_err();

    assert_has_error(&errors, |e| {
        matches!(
            e,
            SemanticError::MutateConst { ident } if ident == "x"
        )
    });
}

#[test]
fn function_call_arg_type_mismatch_is_error() {
    let errors = check(File {
        decls: vec![
            func(
                "takes_array",
                int_ty(),
                vec![param("a", array_ty(int_ty(), 2))],
                vec![BlockItem::Statement(Statement::Return(Some(int_lit(0))))],
            ),
            func(
                "main",
                int_ty(),
                vec![],
                vec![BlockItem::Statement(Statement::Return(Some(Expr::Call {
                    func_name: "takes_array".into(),
                    args: vec![int_lit(1)],
                })))],
            ),
        ],
    })
    .unwrap_err();

    assert_has_error(&errors, |e| matches!(e, SemanticError::TypeMismatch { .. }));
}

#[test]
fn function_call_wrong_arg_count_is_error() {
    let errors = check(File {
        decls: vec![
            func(
                "f",
                int_ty(),
                vec![param("x", int_ty()), param("y", int_ty())],
                vec![BlockItem::Statement(Statement::Return(Some(ref_e("x"))))],
            ),
            func(
                "main",
                int_ty(),
                vec![],
                vec![BlockItem::Statement(Statement::Return(Some(Expr::Call {
                    func_name: "f".into(),
                    args: vec![int_lit(1)],
                })))],
            ),
        ],
    })
    .unwrap_err();

    assert_has_error(&errors, |e| {
        matches!(
            e,
            SemanticError::ArgsCountMismatch {
                ident,
                expected: 2,
                got: 1,
            } if ident == "f"
        )
    });
}

#[test]
fn calling_variable_is_error() {
    let errors = check(File {
        decls: vec![
            var("x", int_ty(), Some(expr_init(int_lit(1)))),
            func(
                "main",
                int_ty(),
                vec![],
                vec![BlockItem::Statement(Statement::Return(Some(Expr::Call {
                    func_name: "x".into(),
                    args: vec![],
                })))],
            ),
        ],
    })
    .unwrap_err();

    assert_has_error(&errors, |e| {
        matches!(
            e,
            SemanticError::NotCallable { ident } if ident == "x"
        )
    });
}

#[test]
fn using_function_as_variable_is_error() {
    let errors = check(File {
        decls: vec![
            func(
                "f",
                int_ty(),
                vec![],
                vec![BlockItem::Statement(Statement::Return(Some(int_lit(1))))],
            ),
            func(
                "main",
                int_ty(),
                vec![],
                vec![BlockItem::Statement(Statement::Return(Some(ref_e("f"))))],
            ),
        ],
    })
    .unwrap_err();

    assert_has_error(&errors, |e| {
        matches!(
            e,
            SemanticError::FuncInsteadVar { ident } if ident == "f"
        )
    });
}

#[test]
fn break_outside_loop_is_error() {
    let errors = check(File {
        decls: vec![func(
            "main",
            int_ty(),
            vec![],
            vec![BlockItem::Statement(Statement::Break)],
        )],
    })
    .unwrap_err();

    assert_has_error(&errors, |e| {
        matches!(e, SemanticError::BreakOutsideLoop { .. })
    });
}

#[test]
fn continue_outside_loop_is_error() {
    let errors = check(File {
        decls: vec![func(
            "main",
            int_ty(),
            vec![],
            vec![BlockItem::Statement(Statement::Continue)],
        )],
    })
    .unwrap_err();

    assert_has_error(&errors, |e| {
        matches!(e, SemanticError::ContinueOutsideLoop { .. })
    });
}

#[test]
fn array_dimension_literal_const_expr_is_ok() {
    let file = File {
        decls: vec![
            var("a", array_ty(int_ty(), 2), None),
            var(
                "b",
                Type::Array(ArrayType {
                    elem: Box::new(Type::Int),
                    dim: Some(Expr::Bin(
                        Box::new(int_lit(2)),
                        BinOp::Add,
                        Box::new(int_lit(3)),
                    )),
                }),
                None,
            ),
        ],
    };

    assert!(check(file).is_ok());
}

#[test]
fn array_dimension_non_const_variable_is_error() {
    let errors = check(File {
        decls: vec![
            var("n", int_ty(), Some(expr_init(int_lit(4)))),
            var(
                "a",
                Type::Array(ArrayType {
                    elem: Box::new(int_ty()),
                    dim: Some(ref_e("n")),
                }),
                None,
            ),
        ],
    })
    .unwrap_err();

    assert_has_error(&errors, |e| {
        matches!(e, SemanticError::ExpectedConstExpr { .. })
    });
}

#[test]
fn array_dimension_function_call_is_error() {
    let errors = check(File {
        decls: vec![
            func("size", int_ty(), vec![], vec![ret(int_lit(2))]),
            var(
                "a",
                Type::Array(ArrayType {
                    elem: Box::new(int_ty()),
                    dim: Some(Expr::Call {
                        func_name: "size".into(),
                        args: vec![],
                    }),
                }),
                None,
            ),
        ],
    })
    .unwrap_err();

    assert_has_error(&errors, |e| {
        matches!(e, SemanticError::ExpectedConstExpr { .. })
    });
}

#[test]
fn array_dimension_float_is_type_mismatch_error() {
    let errors = check(File {
        decls: vec![var(
            "a",
            Type::Array(ArrayType {
                elem: Box::new(int_ty()),
                dim: Some(float_lit(1.5)),
            }),
            None,
        )],
    })
    .unwrap_err();

    assert_has_error(&errors, |e| {
        matches!(
            e,
            SemanticError::TypeMismatch {
                expected: Type::Int,
                got: Type::Float,
            }
        )
    });
}

#[test]
fn sysy_flattened_array_initializer_is_ok_when_brace_starts_on_boundary() {
    let file = File {
        decls: vec![var(
            "a",
            array_ty(array_ty(int_ty(), 2), 2),
            Some(array_init(vec![
                expr_init(int_lit(1)),
                expr_init(int_lit(2)),
                array_init(vec![expr_init(int_lit(3)), expr_init(int_lit(4))]),
            ])),
        )],
    };

    assert!(check(file).is_ok());
}

#[test]
fn sysy_braced_subarray_must_start_on_boundary() {
    let errors = check(File {
        decls: vec![var(
            "a",
            array_ty(array_ty(int_ty(), 3), 2),
            Some(array_init(vec![
                expr_init(int_lit(1)),
                expr_init(int_lit(2)),
                array_init(vec![expr_init(int_lit(3)), expr_init(int_lit(4))]),
            ])),
        )],
    })
    .unwrap_err();

    assert_has_error(&errors, |e| {
        matches!(e, SemanticError::InvalidInitializer { .. })
    });
}

#[test]
fn sysy_partial_nested_initializer_zero_fills_missing_values() {
    let file = File {
        decls: vec![var(
            "a",
            array_ty(array_ty(int_ty(), 2), 2),
            Some(array_init(vec![array_init(vec![
                expr_init(int_lit(1)),
                expr_init(int_lit(2)),
            ])])),
        )],
    };

    assert!(check(file).is_ok());
}

#[test]
fn sysy_empty_braces_zero_fill_subarray() {
    let file = File {
        decls: vec![var(
            "a",
            array_ty(array_ty(int_ty(), 2), 4),
            Some(array_init(vec![
                expr_init(int_lit(1)),
                expr_init(int_lit(2)),
                array_init(vec![expr_init(int_lit(1))]),
                array_init(vec![]),
                expr_init(int_lit(3)),
                expr_init(int_lit(4)),
            ])),
        )],
    };

    assert!(check(file).is_ok());
}

fn array_param_ty(elem: Type) -> Type {
    Type::Array(ArrayType {
        elem: Box::new(elem),
        dim: None,
    })
}

#[test]
fn pass_2d_array_to_array_param_is_ok() {
    let file = File {
        decls: vec![
            func(
                "sum",
                int_ty(),
                vec![param("a", array_param_ty(array_ty(int_ty(), 2)))],
                vec![ret(Expr::Subscript {
                    base: Box::new(Expr::Subscript {
                        base: Box::new(ref_e("a")),
                        index: Box::new(int_lit(0)),
                    }),
                    index: Box::new(int_lit(1)),
                })],
            ),
            func(
                "main",
                int_ty(),
                vec![],
                vec![
                    local_var("x", array_ty(array_ty(int_ty(), 2), 3), None),
                    ret(Expr::Call {
                        func_name: "sum".into(),
                        args: vec![ref_e("x")],
                    }),
                ],
            ),
        ],
    };

    assert!(check(file).is_ok());
}

#[test]
fn pass_2d_array_with_wrong_inner_dim_is_error() {
    let errors = check(File {
        decls: vec![
            func(
                "sum",
                int_ty(),
                vec![param("a", array_param_ty(array_ty(int_ty(), 2)))],
                vec![ret(int_lit(0))],
            ),
            func(
                "main",
                int_ty(),
                vec![],
                vec![
                    local_var("x", array_ty(array_ty(int_ty(), 3), 3), None),
                    ret(Expr::Call {
                        func_name: "sum".into(),
                        args: vec![ref_e("x")],
                    }),
                ],
            ),
        ],
    })
    .unwrap_err();

    assert_has_error(&errors, |e| matches!(e, SemanticError::TypeMismatch { .. }));
}

#[test]
fn pass_scalar_to_array_param_is_error() {
    let errors = check(File {
        decls: vec![
            func(
                "sum",
                int_ty(),
                vec![param("a", array_param_ty(array_ty(int_ty(), 2)))],
                vec![ret(int_lit(0))],
            ),
            func(
                "main",
                int_ty(),
                vec![],
                vec![
                    local_var("x", int_ty(), Some(expr_init(int_lit(1)))),
                    ret(Expr::Call {
                        func_name: "sum".into(),
                        args: vec![ref_e("x")],
                    }),
                ],
            ),
        ],
    })
    .unwrap_err();

    assert_has_error(&errors, |e| matches!(e, SemanticError::TypeMismatch { .. }));
}

#[test]
fn pass_array_row_to_1d_array_param_is_ok() {
    let file = File {
        decls: vec![
            func(
                "sum",
                int_ty(),
                vec![param("a", array_param_ty(int_ty()))],
                vec![ret(Expr::Subscript {
                    base: Box::new(ref_e("a")),
                    index: Box::new(int_lit(0)),
                })],
            ),
            func(
                "main",
                int_ty(),
                vec![],
                vec![
                    local_var("x", array_ty(array_ty(int_ty(), 2), 3), None),
                    ret(Expr::Call {
                        func_name: "sum".into(),
                        args: vec![Expr::Subscript {
                            base: Box::new(ref_e("x")),
                            index: Box::new(int_lit(0)),
                        }],
                    }),
                ],
            ),
        ],
    };

    assert!(check(file).is_ok());
}
