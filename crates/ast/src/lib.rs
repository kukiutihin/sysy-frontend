use core::fmt::{self, Display};

#[derive(Debug, PartialEq)]
pub struct File {
    pub decls: Vec<Decl>,
}

// int[n][m] -> Array(n, Array(m, Int))
// int[][m] -> Array(None, Array(m, Int)
#[derive(Clone, Debug, PartialEq)]
pub struct ArrayType {
    pub elem: Box<Type>,

    // Omitted only for array func param
    pub dim: Option<Expr>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Type {
    // Only for func ret type
    Void,
    Int,
    Float,
    Array(ArrayType),
}

impl Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Type::Void => write!(f, "void"),
            Type::Int => write!(f, "int"),
            Type::Float => write!(f, "float"),
            Type::Array(_) => {
                let mut base = self;
                let mut dims = Vec::new();

                while let Type::Array(ArrayType { elem, dim }) = base {
                    match dim {
                        Some(expr) => dims.push(format!("[{}]", expr)),
                        None => dims.push("[]".to_string()),
                    }

                    base = elem;
                }

                write!(f, "{}{}", base, dims.join(""))
            }
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct VarDecl {
    pub is_const: bool,
    pub ty: Type,
    pub ident: String,
    pub initializer: Option<InitExpr>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct FuncParam {
    pub ident: String,
    pub ty: Type,
}

#[derive(Debug, PartialEq)]
pub struct FuncDecl {
    pub ret_ty: Type,
    pub params: Vec<FuncParam>,
    pub body: Block,
    pub ident: String,
}

#[derive(Debug, PartialEq)]
pub enum Decl {
    Var(VarDecl),
    Func(FuncDecl),
}

#[derive(Debug, PartialEq, Clone)]
pub enum InitExpr {
    ArrayLit { elems: Vec<InitExpr> },
    Expr(Expr),
}

#[derive(Debug, PartialEq)]
pub struct Block {
    pub statements: Vec<BlockItem>,
}

#[derive(Debug, PartialEq)]
pub enum BlockItem {
    Decl(VarDecl),
    Statement(Statement),
}

#[derive(Debug, PartialEq)]
pub enum Statement {
    Assign {
        left: Expr,
        right: Expr,
    },
    Block(Block),
    Expression(Expr),
    If {
        cond: Expr,
        then_branch: Box<Statement>,
        else_branch: Option<Box<Statement>>,
    },
    While {
        cond: Expr,
        body: Box<Statement>,
    },
    Break,
    Continue,
    Return(Option<Expr>),
    Empty,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BinOp {
    Add,  // +
    Sub,  // -
    Mul,  // *
    Div,  // /
    Rem,  // %
    Lt,   // <
    Gt,   // >
    Le,   // <=
    Ge,   // >=
    Eq,   // ==
    Neq,  // !=
    LAnd, // &&
    LOr,  // ||
}

impl std::fmt::Display for BinOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BinOp::Add => write!(f, "+"),
            BinOp::Sub => write!(f, "-"),
            BinOp::Mul => write!(f, "*"),
            BinOp::Div => write!(f, "/"),
            BinOp::Rem => write!(f, "%"),
            BinOp::Lt => write!(f, "<"),
            BinOp::Gt => write!(f, ">"),
            BinOp::Le => write!(f, "<="),
            BinOp::Ge => write!(f, ">="),
            BinOp::Eq => write!(f, "=="),
            BinOp::Neq => write!(f, "!="),
            BinOp::LAnd => write!(f, "&&"),
            BinOp::LOr => write!(f, "||"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UnaryOp {
    Pos, // +
    Neg, // -
    Not, // !
}

impl std::fmt::Display for UnaryOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UnaryOp::Pos => write!(f, "+"),
            UnaryOp::Neg => write!(f, "-"),
            UnaryOp::Not => write!(f, "!"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Literal {
    Integer(i32),
    Float(f32),
}

impl std::fmt::Display for Literal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Literal::Integer(x) => write!(f, "{}", x),
            Literal::Float(x) => write!(f, "{}", x),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Literal(Literal),
    Ref(String),
    Bin(Box<Expr>, BinOp, Box<Expr>),
    Unary(UnaryOp, Box<Expr>),
    Subscript { base: Box<Expr>, index: Box<Expr> },
    Call { func_name: String, args: Vec<Expr> },
}

impl std::fmt::Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expr::Literal(literal) => write!(f, "{}", literal),
            Expr::Ref(ident) => write!(f, "{}", ident),
            Expr::Bin(left, bin_op, right) => write!(f, "{} {} {}", left, bin_op, right),
            Expr::Unary(unary_op, expr) => write!(f, "{}{}", unary_op, expr),
            Expr::Subscript { base, index } => write!(f, "{}[{}]", base, index),
            Expr::Call { func_name, args } => write!(
                f,
                "{}({})",
                func_name,
                args.iter()
                    .map(|arg| arg.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }
    }
}
