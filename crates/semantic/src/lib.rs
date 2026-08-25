use std::{collections::HashMap};

use ast::{
    ArrayType, Block, BlockItem, Decl::{self}, Expr::{self}, File, FuncDecl, FuncParam, InitExpr, Literal, Statement as ST, Type, VarDecl
};

use SemanticError::*;

mod tests;

#[derive(Debug, Clone)]
pub struct Function {
    params: Vec<Type>,
    ret_type: Type,
    // span: Span,
}

#[derive(Debug, Clone)]
pub struct Variable {
    typ: Type,
    is_const: bool,
    // span: Span,
}

#[derive(Debug, Clone)]
pub enum Ent {
    Function(Function),
    Variable(Variable),
}

#[derive(Debug, Clone)]
pub struct Span {
    pub line: u32,
    pub column: u32,
    pub length: u32,
}

#[derive(Debug, Clone)]
pub enum SemanticError {
    TypeMismatch {
        expected: Type,
        got: Type,
        // span: Span,
    },
    TypeMismatchBool {
        got: Type,
        // span: Span,
    },
    MutateConst {
        ident: String,
        // span: Span,
    },
    FuncInsteadVar {
        ident: String,
        // span: Span,
    },
    AlreadyExists {
        ident: String,
        // span: Span,
    },
    DoesntExists {
        ident: String,
        // span: Span,
    },
    NotCallable {
        ident: String,
        // span: Span,
    },
    ArgsCountMismatch {
        ident: String,
        expected: usize,
        got: usize,
        // span: Span,
    },
    ExpectedLvalue {
        got: Expr,
        // span: Span,
    },
    BreakOutsideLoop {
        // span: Span,
    },
    ContinueOutsideLoop {
        // span: Span,
    },
    RetOutsideFunc {
        // span: Span,
    },
    NonIndexable {
        expr: Expr,
        // span: Span
    },
    ExpectedConstExpr {
        got: Expr,
        // span
    },
    UnknownArraySize {
        array: String,
        // span
    },
    InvalidInitializer {
        expected: Type
        // span
    }
}

impl std::fmt::Display for SemanticError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TypeMismatch { expected, got } => 
                write!(f, "Type mismatch, expected: {}, but got: {}.", expected, got),
            TypeMismatchBool { got } =>
                write!(f, "Expected convertible to boolean type, but got: {}.", got),
            MutateConst { ident } => 
                write!(f, "Cannot modify a constant variable: {}.", ident),
            FuncInsteadVar { ident } => 
                write!(f, "Expected variable, but {} is a function.", ident),
            AlreadyExists { ident } => 
                write!(f, "Variable '{}' already exists.", ident),
            DoesntExists { ident } => 
                write!(f, "Variable {} doesnt exists.", ident),
            NotCallable { ident } => 
                write!(f, "{} is not callable.", ident),
            ArgsCountMismatch { ident, expected, got } =>
                write!(f, "Function `{}` expects {} argument(s), but got {}", ident, expected, got),
            ExpectedLvalue { got } => 
                write!(f, "Expected lvalue, but got {}", got),
            BreakOutsideLoop {  } =>
                write!(f, "\\'break\' statement not in the loop."),
            ContinueOutsideLoop {  } =>
                write!(f, "\\'continue\' statement not in the loop."),
            RetOutsideFunc {  } => 
                write!(f, "\\'return\' statement not in the function."),
            NonIndexable { expr } => 
                write!(f, "Expression ({}) is non-indexable.", expr),
            ExpectedConstExpr { got } => 
                write!(f, "Expected const evaluated expression, but got: {}", got),
            UnknownArraySize { array  } => 
                write!(f, "Array size must be known at compile time: {}", array),
            InvalidInitializer { expected } => todo!(),
        } 
    }
}

enum StackElement {
    Func(Function),
    Loop,
}

type Scope = HashMap<String, Ent>;
type Table = Vec<Scope>;

pub struct MonadState {
    errors: Vec<SemanticError>,
    table: Table,
    stack: Vec<StackElement>,
}

impl MonadState {
    pub fn new() -> Self {
        MonadState {
            errors: Vec::new(),
            table: Vec::new(),
            stack: Vec::new(),
        }
    }

    pub fn semantic_check(&mut self, file: &File) -> Result<&Table, &Vec<SemanticError>> {
        let globals = self.get_globals(file);
        self.table.push(globals);

        for decl in &file.decls {
            self.check_decl(decl);
        }

        if self.errors.len() != 0 {
            Err(&self.errors)
        } else {
            Ok(&self.table)
        }
    }

    fn doesnt_exists(&mut self, ident: &str) -> bool {
        if let Some(_) = self.table.last().unwrap().get(ident) {
            self.errors.push(AlreadyExists {
                ident: ident.to_owned(),
                // span: todo!(),
            });
            return false;
        }
        true
    }

    fn get_globals(&mut self, file: &File) -> Scope {
        let mut globals = Scope::new();

        for decl in &file.decls {
            match decl {
                Decl::Var(vd) => {
                    if !globals.contains_key(&vd.ident) {
                        globals.insert(
                            vd.ident.clone(),
                            Ent::Variable(Variable {
                                typ: vd.ty.clone(),
                                is_const: vd.is_const,
                                // span: todo!(),
                            }),
                        );
                    } else {
                        self.errors.push(AlreadyExists {
                            ident: vd.ident.clone(),
                            // span: todo!(),
                        });
                    }
                }
                Decl::Func(fd) => {
                    if !globals.contains_key(&fd.ident) {
                        let mut params = Vec::new();
                        for FuncParam { ident: _, ty: typ } in fd.params.clone() {
                            params.push(typ);
                        }
                        globals.insert(
                            fd.ident.clone(),
                            Ent::Function(Function {
                                params: params.iter().map(|p| match p {
                                    Type::Array(ArrayType { elem, .. }) => 
                                        Type::Array(ArrayType { elem: elem.clone(), dim: None }),
                                    _ => p.clone()
                                }).collect(),
                                ret_type: fd.ret_ty.clone(),
                                // span: todo!(),
                            }),
                        );
                    } else {
                        self.errors.push(AlreadyExists {
                            ident: fd.ident.clone(),
                            // span: todo!(),
                        });
                    }
                }
            }
        }
        globals
    }

    fn new_scope(&mut self) {
        self.table.push(HashMap::new());
    }

    fn exit_scope(&mut self) {
        self.table.pop();
    }

    fn check_decl(&mut self, decl: &Decl) {
        match decl {
            Decl::Var(vd) => self.check_var_decl(vd),
            Decl::Func(fd) => self.check_func_decl(fd),
        }
    }

    fn check_func_decl(&mut self, f: &FuncDecl) {
        self.new_scope();
        self.stack.push(StackElement::Func(Function {
            params: f.params.iter().map(|x| x.ty.clone()).collect(),
            ret_type: f.ret_ty.clone(),
            // span: todo!(),
        }));

        for param in &f.params {
            match param.ty.clone() {
                Type::Array(a) => {
                    self.const_eval_func_arr(&a, &param.ident);
                    self.table.last_mut().unwrap().insert(param.ident.clone(), Ent::Variable(
                        Variable { typ: Type::Array(ArrayType { elem: a.elem, dim: None }), is_const: false })
                    );
                }
                _ => {
                    self.table.last_mut().unwrap().insert(param.ident.clone(), Ent::Variable(
                        Variable { typ: param.ty.clone(), is_const: false })
                    );
                }
            };
        }

        self.new_scope();
        for stmt in &f.body.statements {
            match stmt {
                BlockItem::Decl(vd) => self.check_var_decl(vd),
                BlockItem::Statement(st) => self.check_stmt(st),
            };
        }
        self.exit_scope();
        self.exit_scope();
        self.stack.pop();
    }

    fn check_stmt(&mut self, st: &ST) {
        match st {
            ST::Assign { left, right } => {
                self.check_assign(left, right);
            }
            ST::Block(b) => {
                self.check_block(b);
            }
            ST::Expression(ex) => {
                self.check_expr(ex);
            }
            ST::If {
                cond,
                then_branch,
                else_branch,
            } => match else_branch {
                None => self.check_if(cond, then_branch, None),
                Some(els) => self.check_if(cond, then_branch, Some(els)),
            },
            ST::While { cond, body } => self.check_while(cond, body),
            ST::Return(r) => {
                self.check_return(r);
            }
            ST::Break => {
                if let None = self.loop_stack() {
                    self.errors
                        .push(BreakOutsideLoop { 
                            // span: todo!() 
                        });
                }
            }
            ST::Continue => {
                if let None = self.loop_stack() {
                    self.errors
                        .push(ContinueOutsideLoop { 
                            // span: todo!() 
                        });
                }
            }
            ST::Empty => {}
        };
    }

    fn function_stack(&self) -> Option<&Function> {
        for item in self.stack.iter().rev() {
            match item {
                StackElement::Func(f) => return Some(f),
                _ => {}
            }
        }
        None
    }

    fn loop_stack(&self) -> Option<()> {
        for item in self.stack.iter().rev() {
            match item {
                StackElement::Loop => return Some(()),
                _ => {}
            }
        }
        None
    }

    fn type_matches(&mut self, typ1: &Type, typ2: &Type) -> bool {
        if !Self::is_type_match(typ1, typ2) {
            self.errors.push(TypeMismatch {
                expected: typ1.clone(),
                got: typ2.clone(),
                // span: todo!(),
            });
            return false;
        }
        true
    }

    fn check_return(&mut self, opt_expr: &Option<Expr>) -> Option<()> {
        let expected = {
            let Some(f) = self.function_stack() else {
                self.errors
                    .push(RetOutsideFunc { 
                        // span: todo!() 
                    });
                return None;
            };
            f.ret_type.clone()
        };

        let Some(expr) = opt_expr else {
            return Some(());
        };

        let expr_type = if let Some(expr_type) = self.check_expr(expr) {
            expr_type
        } else {
            Type::Void
        };

        if self.type_matches(&expected, &expr_type) {
            Some(())
        } else {
            None
        }
    }

    fn check_assign(&mut self, left: &Expr, right: &Expr) -> Option<Type> {
        self.assignable(left);
        match (self.check_expr(left), self.check_expr(right)) {
            (Some(l), Some(r)) => {
                self.type_matches(&l, &r);
                Some(l)
            }

            (Some(l), _) => Some(l),
            (_, Some(r)) => Some(r),
            _ => None,
        }
    }

    fn assignable(&mut self, ex: &Expr) -> Option<()> {
        let ident = self.lvalue(ex)?;
        let ent = self.exists(ident.as_str())?;
        self.mutable(&ent, ident.as_str())
    }

    fn mutable(&mut self, ent: &Ent, ident: &str) -> Option<()> {
        match ent {
            Ent::Function(_) => {
                self.errors.push(FuncInsteadVar {
                    ident: ident.to_owned(),
                    // span: todo!(),
                });
                return None;
            }
            Ent::Variable(Variable { is_const, .. }) => {
                if *is_const {
                    self.errors.push(MutateConst {
                        ident: ident.to_owned(),
                        // span: todo!(),
                    });
                    return None;
                }
            }
        }
        Some(())
    }

    fn is_type_match(typ1: &Type, typ2: &Type) -> bool {
        match (typ1, typ2) {
            (Type::Int, Type::Float) => true,
            (Type::Float, Type::Int) => true,
           
            (Type::Array(ArrayType {elem: expected_elem, dim: expected_dim}),
            Type::Array(ArrayType {elem: got_elem, dim: got_dim})) => {
                let dim_matches = expected_dim.is_none() || expected_dim == got_dim;
                dim_matches && Self::is_type_match(expected_elem, got_elem)
            } 
            _ => typ1 == typ2,
        }
    }

    fn exists(&mut self, ident: &str) -> Option<Ent> {
        for scope in self.table.iter().rev() {
            for (ident2, ent) in scope {
                if ident == *ident2 {
                    return Some(ent.clone());
                }
            }
        }
        self.errors.push(DoesntExists {
            ident: ident.to_owned(),
            // span: todo!(),
        });
        None
    }

    fn variable(&mut self, ident: &str) -> Option<Type> {
        let ent = self.exists(ident)?;
        match ent {
            Ent::Function { .. } => {
                self.errors.push(FuncInsteadVar {
                    ident: ident.to_owned(),
                    // span: todo!(),
                });
                None
            }
            Ent::Variable(Variable { typ, .. }) => Some(typ),
        }
    }

    fn function(&mut self, ident: &str) -> Option<Function> {
        let ent = self.exists(ident)?;
        match ent {
            Ent::Function(f) => Some(f),
            Ent::Variable { .. } => {
                self.errors.push(NotCallable {
                    ident: ident.to_owned(),
                    // span: todo!(),
                });
                None
            }
        }
    }

    fn lvalue(&mut self, ex: &Expr) -> Option<String> {
        match ex {
            Expr::Ref(ident) => Some(ident.clone()),
            Expr::Subscript { base, .. } => self.lvalue(base),
            _ => {
                self.errors .push(ExpectedLvalue { 
                    got: ex.clone()
                    // span: todo!() 
                });
                None
            }
        }
    }

    fn check_while(&mut self, cond: &Expr, body: &ST) {
        self.new_scope();
        self.stack.push(StackElement::Loop);
        self.matches_bool(cond);
        self.check_stmt(body);
        self.stack.pop();
        self.exit_scope();
    }

    fn matches_bool(&mut self, expr: &Expr) -> Option<Type> {
        match self.check_expr(expr) {
            Some(typ) => match typ {
                Type::Int | Type::Float => Some(typ),
                _ => {
                    self.errors.push(TypeMismatchBool {
                        got: typ,
                        // span: todo!(),
                    });
                    None
                }
            },
            None => None,
        }
    }

    fn check_if(&mut self, cond: &Expr, then: &ST, else_branch: Option<&ST>) {
        self.new_scope();
        self.matches_bool(cond);
        self.check_stmt(then);

        if let Some(els) = else_branch {
            self.check_stmt(els);
        }

        self.exit_scope();
    }

    fn check_expr(&mut self, expr: &Expr) -> Option<Type> {
        match expr {
            Expr::Literal(lit) => match lit {
                Literal::Integer(_) => Some(Type::Int),
                Literal::Float(_) => Some(Type::Float),
            },
            Expr::Ref(ident) => self.variable(ident.as_str()),
            Expr::Bin(left, _, right) => self.check_binop(left, right),
            Expr::Unary(_, expr) => self.matches_bool(expr),
            Expr::Subscript { base, .. } => self.check_subscript(&base),
            Expr::Call { func_name, args } => self.check_call(func_name.as_str(), args),
        }
    }

    fn check_subscript(&mut self, base: &Expr) -> Option<Type> {
        let Type::Array(ArrayType { elem, .. }) = self.check_expr(base)? else {
            self.errors.push(NonIndexable { expr: base.clone() }); 
            return None;
        };
        Some(*elem)
    }

    fn check_binop(&mut self, left: &Expr, right: &Expr) -> Option<Type> {
        match (self.check_expr(left), self.check_expr(right)) {
            (Some(l), Some(r)) => {
                self.type_matches(&l, &r);
                Some(l)
            }
            (Some(l), _) => Some(l),
            (_, Some(r)) => Some(r),
            _ => None,
        }
    }

    fn check_call(&mut self, func_name: &str, args: &Vec<Expr>) -> Option<Type> {
        let Function {
            params, ret_type, ..
        } = self.function(func_name)?;

        let args_types: Vec<Option<Type>> = args.iter().map(|arg| self.check_expr(arg)).collect();

        if args_types.len() != params.len() {
            self.errors.push(ArgsCountMismatch {
                ident: func_name.to_owned(),
                expected: params.len(),
                got: args_types.len(),
                // span: todo!(),
            });
        }

        for (arg, param) in args_types.iter().zip(params) {
            match arg {
                None => {}
                Some(typ) => {
                    self.type_matches(&param, typ);
                }
            }
        }

        Some(ret_type.clone())
    }

    fn check_block(&mut self, block: &Block) {
        self.new_scope();
        for item in &block.statements {
            match item {
                BlockItem::Decl(vd) => self.check_var_decl(vd),
                BlockItem::Statement(st) => self.check_stmt(st),
            }
        }
        self.exit_scope();
    }

    fn is_global(&self) -> bool {
        self.table.len() == 1
    }

    fn const_eval_arr(&mut self, a: &ArrayType, ident: &str) {
        let ArrayType { elem, dim } = a;
        let Some(expr) = dim else {
            self.errors.push(UnknownArraySize { array: ident.to_owned()  });
            return;
        };
        self.const_eval_expr(&expr); 
        match *elem.clone() {
            Type::Array(a) => self.const_eval_arr(&a, ident),
            _ => {}
        } 
    }

    fn const_eval_func_arr(&mut self, a: &ArrayType, ident: &str) {
        let ArrayType { elem, .. } = a;
        match *elem.clone() {
            Type::Array(a) => self.const_eval_arr(&a, ident),
            _ => {}
        } 
    }
 
    fn const_eval_expr(&mut self, expr: &Expr) {
        match expr {
            Expr::Literal(lit) => match lit {
                Literal::Integer(_) => {}
                _ => {
                    self.errors.push(TypeMismatch { 
                        expected: Type::Int, got: Type::Float 
                    });
                }
            },
            Expr::Call{..} | Expr::Subscript{..} | Expr::Ref(_) => {
                self.errors.push(ExpectedConstExpr { got: expr.clone()  });
            },
            Expr::Bin(left, _, right) => { 
                self.const_eval_expr(left);
                self.const_eval_expr(right);
            }
            Expr::Unary(_, expr) => self.const_eval_expr(expr),
        }
    }

    
    // int[2][2] = {{1, 2}, {3, 4}} - OK
    // int[2][2] = {1, 2, {3, 4}} - OK
    // int[2][2] = {1, {3, 4}} - ERROR
    // int[2][2] = {{1}, {3, 4}} - OK ({{1, 0}, {3, 4}})
    // int[2][2] = {1, 4} - OK ({{1, 4}, {0, 0}})
    // int[2][2][2] = {1, 4} - OK ({{{1, 4}, {0, 0}}, {{0, 0}, {0, 0}}})

    fn match_array_lit_type(&mut self, expected: &ArrayType, literal: &[InitExpr], ident: &str) {
        let Some((base_ty, dims)) = self.array_shape(expected, ident) else {
            return;
        };

        let total = Self::total_elems(&dims);
        let mut cursor = 0;

        self.match_init_list(
            &base_ty,
            &dims,
            literal,
            &mut cursor,
            total,
            &Type::Array(expected.clone()),
        );
    }

    fn array_shape(&mut self, arr: &ArrayType, ident: &str) -> Option<(Type, Vec<usize>)> {
        let mut dims = Vec::new();
        let mut current = Type::Array(arr.clone());

        loop {
            match current {
                Type::Array(ArrayType { elem, dim }) => {
                    match dim {
                        Some(Expr::Literal(Literal::Integer(n))) if n > 0 => {
                            dims.push(n as usize);
                        }

                        Some(Expr::Literal(Literal::Integer(_))) => {
                            self.errors.push(SemanticError::InvalidInitializer {
                                expected: Type::Array(ArrayType { elem, dim }),
                            });
                            return None;
                        }

                        Some(expr) => {
                            self.errors.push(SemanticError::ExpectedConstExpr {got: expr});
                            return None;
                        }

                        None => {
                            self.errors.push(SemanticError::UnknownArraySize { array: ident.to_owned()});
                            return None;
                        }
                    }

                    current = *elem;
                }

                Type::Int | Type::Float => {
                    return Some((current, dims));
                }

                Type::Void => {
                    self.errors.push(SemanticError::InvalidInitializer {
                        expected: Type::Void,
                    });
                    return None;
                }
            }
        }
    }

    fn total_elems(dims: &[usize]) -> usize {
        dims.iter().product()
    }

    fn subarray_size(dims: &[usize], level: usize) -> usize {
        dims[level..].iter().product()
    } 

    fn check_var_decl(&mut self, v: &VarDecl) {
        if let Type::Array(a) = &v.ty {
            self.const_eval_arr(a, v.ident.as_str());

            if let Some(init) = &v.initializer {
                match init {
                    InitExpr::ArrayLit { elems } => {
                        self.match_array_lit_type(a, elems, &v.ident);
                    }

                    InitExpr::Expr(expr) => {
                        if let Some(expr_type) = self.check_expr(expr) {
                            self.errors.push(TypeMismatch {
                                expected: v.ty.clone(),
                                got: expr_type,
                            });
                        }
                    }
                }
            }
        } else if let Some(init) = &v.initializer {
            match init {
                InitExpr::Expr(expr) => {
                    if let Some(expr_type) = self.check_expr(expr) {
                        self.type_matches(&v.ty, &expr_type);
                    }
                }

                InitExpr::ArrayLit { .. } => {
                    self.errors.push(InvalidInitializer {
                        expected: v.ty.clone(),
                    });
                }
            }
        }

        if !self.is_global() {
            if self.doesnt_exists(v.ident.as_str()) {
                if let Some(current) = self.table.last_mut() {
                    current.insert(
                        v.ident.clone(),
                        Ent::Variable(Variable {
                            typ: v.ty.clone(),
                            is_const: v.is_const,
                        }),
                    );
                }
            }
        }
    }

    fn match_init_list(
        &mut self,
        base_ty: &Type,
        dims: &[usize],
        elems: &[InitExpr],
        cursor: &mut usize,
        limit: usize,
        expected: &Type,
    ) {
        for elem in elems {
            if *cursor >= limit {
                self.errors.push(SemanticError::InvalidInitializer {
                    expected: expected.clone(),
                });
                return;
            }

            match elem {
                InitExpr::Expr(expr) => {
                    if let Some(got) = self.check_expr(expr) {
                        self.type_matches(base_ty, &got);
                    }

                    *cursor += 1;
                }
                InitExpr::ArrayLit { elems } => {
                    let Some(sub_limit) = self.next_subarray_limit(dims, *cursor, limit) else {
                        self.errors.push(SemanticError::InvalidInitializer {
                            expected: expected.clone(),
                        });
                        return;
                    };

                    self.match_init_list(base_ty, dims, elems, cursor, sub_limit, expected);
                    *cursor = sub_limit;
                }
            }
        }
    }

    fn next_subarray_limit(&self, dims: &[usize], cursor: usize, outer_limit: usize) -> Option<usize> {
        for level in (1..dims.len()).rev() {
            let size = Self::subarray_size(dims, level);

            if size != 0 && cursor % size == 0 {
                let limit = cursor + size;

                if limit <= outer_limit {
                    return Some(limit);
                }
            }
        }
        None
    }
}
