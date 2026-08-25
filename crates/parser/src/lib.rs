#[cfg(test)]
mod tests;

use ast::*;
use lexer::{
    Token,
    TokenType::{self},
};

pub struct ExpectedBut {
    pub message: String,
    pub line: u32,
    pub column: u32,
    pub length: u32,
    pub expected: TokenType,
}

pub enum ParseError {
    ExpectedBut(ExpectedBut),
}

pub struct Parser<'a> {
    tokens: &'a [Token],
    file: File,
    errors: Vec<ParseError>,
    current: usize,
    eof: &'a Token,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a [Token], eof: &'a Token) -> Self {
        Parser {
            tokens: tokens,
            file: File { decls: Vec::new() },
            errors: Vec::new(),
            current: 0,
            eof: eof,
        }
    }

    pub fn get_file(&self) -> &File {
        &self.file
    }

    pub fn get_errors(&self) -> &[ParseError] {
        &self.errors
    }

    pub fn parse(&mut self) {
        while self.peek().typ != TokenType::Eof {
            match self.parse_decl() {
                Ok(mut decls) => self.file.decls.append(&mut decls),
                Err(e) => {
                    self.errors.push(e);
                    self.synchronize();
                }
            }
        }
    }

    fn synchronize(&mut self) {
        while ![TokenType::Semi, TokenType::CloseBrace, TokenType::Eof].contains(&self.peek().typ) {
            self.advance();
        }
        self.advance();
    }

    fn peek(&self) -> &Token {
        if self.current >= self.tokens.len() {
            self.eof
        } else {
            &self.tokens[self.current]
        }
    }

    fn advance(&mut self) -> &Token {
        if self.peek().typ != TokenType::Eof {
            self.current += 1;
            &self.tokens[self.current - 1]
        } else {
            self.eof
        }
    }

    fn expect(&mut self, tok: TokenType) -> Result<(), ParseError> {
        let cb = self.advance();
        if cb.typ != tok {
            Self::expected_but_got(tok.to_string().as_str(), &cb)
        } else {
            Ok(())
        }
    }

    fn error_from_token(token: &Token, message: String) -> ParseError {
        ParseError::ExpectedBut(ExpectedBut {
            message: message,
            line: token.line,
            column: token.column,
            length: token.length,
            expected: token.typ.clone(),
        })
    }

    fn expected_but_got<T>(expected: &str, token: &Token) -> Result<T, ParseError> {
        Err(Self::error_from_token(
            token,
            format!("Expected {expected}, but got: {}", token.typ),
        ))
    }

    fn parse_btype(&mut self) -> Result<Type, ParseError> {
        let token = self.advance();
        match token.typ {
            TokenType::Float => Ok(Type::Float),
            TokenType::Int => Ok(Type::Int),
            _ => Self::expected_but_got("a type", &token),
        }
    }

    fn parse_identifier(&mut self) -> Result<String, ParseError> {
        let token = self.advance();
        match token.typ.clone() {
            TokenType::Identifier(id) => Ok(id),
            _ => Self::expected_but_got("identifier", &token),
        }
    }

    fn parse_var_decls(&mut self) -> Result<Vec<VarDecl>, ParseError> {
        let is_const = self.peek().typ == TokenType::Const;
        if is_const {
            self.advance();
        }

        let typ = self.parse_btype()?;
        let id = self.parse_identifier()?;
        self.parse_rest_var_decls(typ, id, is_const)
    }

    fn parse_rest_var_decls(
        &mut self,
        typ: Type,
        id: String,
        is_const: bool,
    ) -> Result<Vec<VarDecl>, ParseError> {
        let mut decls = vec![self.parse_var_decl_part(typ.clone(), id, is_const)?];

        while self.peek().typ == TokenType::Comma {
            self.advance();
            let id = self.parse_identifier()?;
            decls.push(self.parse_var_decl_part(typ.clone(), id, is_const)?);
        }

        self.expect(TokenType::Semi)?;

        Ok(decls)
    }

    fn parse_var_decl_part(
        &mut self,
        typ: Type,
        ident: String,
        is_const: bool,
    ) -> Result<VarDecl, ParseError> {
        let mut ty = typ.clone();
        if self.peek().typ == TokenType::OpenBrack {
            let dims = self.parse_dimensions()?;
            ty = Self::get_array_type(typ, dims);
        }

        let init = if self.peek().typ == TokenType::Assign {
            self.advance();
            Some(self.parse_init_expr()?)
        } else {
            None
        };

        Ok(VarDecl {
            is_const,
            ty,
            ident,
            initializer: init,
        })
    }

    fn parse_dimensions(&mut self) -> Result<Vec<Option<Expr>>, ParseError> {
        let mut dims = Vec::new();
        loop {
            self.expect(TokenType::OpenBrack)?;
            let exp = self.parse_expr_if_not(TokenType::CloseBrack)?;
            self.expect(TokenType::CloseBrack)?;
            dims.push(exp);
            if self.peek().typ != TokenType::OpenBrack {
                break;
            }
        }
        Ok(dims)
    }

    fn parse_expr_if_not(&mut self, typ: TokenType) -> Result<Option<Expr>, ParseError> {
        if self.peek().typ == typ {
            Ok(None)
        } else {
            Ok(Some(self.parse_expr()?))
        }
    }

    fn get_array_type(typ: Type, dims: Vec<Option<Expr>>) -> Type {
        let mut t = typ.clone();
        for e in dims.iter().rev() {
            t = Type::Array(ArrayType {
                elem: Box::new(t),
                dim: e.clone(),
            })
        }
        t.clone()
    }

    fn parse_init_expr(&mut self) -> Result<InitExpr, ParseError> {
        if self.peek().typ == TokenType::OpenBrace {
            Ok(InitExpr::ArrayLit {
                elems: self.parse_array_lit()?,
            })
        } else {
            Ok(InitExpr::Expr(self.parse_expr()?))
        }
    }

    fn parse_array_lit(&mut self) -> Result<Vec<InitExpr>, ParseError> {
        let mut inits = Vec::new();
        self.expect(TokenType::OpenBrace)?;

        if self.peek().typ != TokenType::CloseBrace {
            let exp = self.parse_init_expr()?;
            inits.push(exp);
        } else {
            self.advance();
            return Ok(inits);
        }

        while self.peek().typ != TokenType::CloseBrace {
            self.expect(TokenType::Comma)?;
            let exp = self.parse_init_expr()?;
            inits.push(exp);
        }
        self.expect(TokenType::CloseBrace)?;
        Ok(inits)
    }

    fn parse_func_decl(&mut self) -> Result<Decl, ParseError> {
        let typ = if self.peek().typ == TokenType::Void {
            self.advance();
            Type::Void
        } else {
            self.parse_btype()?
        };
        let id = self.parse_identifier()?;
        self.parse_func_decl_part(typ, id)
    }

    fn parse_func_decl_part(&mut self, ret_ty: Type, ident: String) -> Result<Decl, ParseError> {
        let params = self.parse_func_params()?;
        let body = self.parse_block()?;
        Ok(Decl::Func(FuncDecl {
            ret_ty,
            params,
            body,
            ident,
        }))
    }

    fn parse_func_params(&mut self) -> Result<Vec<FuncParam>, ParseError> {
        self.expect(TokenType::OpenParen)?;
        let mut params = Vec::new();
        if self.peek().typ != TokenType::CloseParen {
            let mut ty = self.parse_btype()?;
            let ident = self.parse_identifier()?;
            if self.peek().typ == TokenType::OpenBrack {
                let dims = self.parse_dimensions()?;
                ty = Self::get_array_type(ty, dims)
            }
            params.push(FuncParam { ident, ty });
        }

        while self.peek().typ != TokenType::CloseParen {
            self.expect(TokenType::Comma)?;
            let mut ty = self.parse_btype()?;
            let ident = self.parse_identifier()?;
            if self.peek().typ == TokenType::OpenBrack {
                let dims = self.parse_dimensions()?;
                ty = Self::get_array_type(ty, dims)
            }
            params.push(FuncParam { ident, ty });
        }
        self.expect(TokenType::CloseParen)?;
        Ok(params)
    }

    fn parse_block(&mut self) -> Result<Block, ParseError> {
        let mut statements = Vec::new();
        self.expect(TokenType::OpenBrace)?;
        while self.peek().typ != TokenType::CloseBrace {
            let mut item = self.parse_block_item()?;
            statements.append(&mut item);
        }
        self.expect(TokenType::CloseBrace)?;
        Ok(Block { statements })
    }

    fn parse_block_item(&mut self) -> Result<Vec<BlockItem>, ParseError> {
        if [TokenType::Float, TokenType::Int, TokenType::Const].contains(&self.peek().typ) {
            Ok(self
                .parse_var_decls()?
                .into_iter()
                .map(|d| BlockItem::Decl(d))
                .collect())
        } else {
            Ok(vec![BlockItem::Statement(self.parse_statement()?)])
        }
    }

    fn parse_statement(&mut self) -> Result<Statement, ParseError> {
        let tok = self.peek();
        match tok.typ {
            TokenType::If => self.parse_if_state(),
            TokenType::While => self.parse_while_state(),
            TokenType::Break => {
                self.advance();
                self.expect(TokenType::Semi)?;
                Ok(Statement::Break)
            }
            TokenType::Continue => {
                self.advance();
                self.expect(TokenType::Semi)?;
                Ok(Statement::Continue)
            }
            TokenType::Return => {
                self.advance();
                if self.peek().typ != TokenType::Semi {
                    let res = Ok(Statement::Return(Some(self.parse_expr()?)));
                    self.expect(TokenType::Semi)?;
                    res
                } else {
                    self.expect(TokenType::Semi)?;
                    Ok(Statement::Return(None))
                }
            }
            TokenType::OpenBrace => Ok(Statement::Block(self.parse_block()?)),
            TokenType::Identifier(_) => self.parse_expr_statement_with_id(),
            TokenType::Semi => {
                self.advance();
                Ok(Statement::Empty)
            }
            _ => Self::expected_but_got("a statement", self.peek()),
        }
    }

    fn parse_if_state(&mut self) -> Result<Statement, ParseError> {
        self.expect(TokenType::If)?;
        self.expect(TokenType::OpenParen)?;
        let cond = self.parse_expr()?;
        self.expect(TokenType::CloseParen)?;
        let then_branch = Box::new(self.parse_statement()?);
        let else_branch = if self.peek().typ == TokenType::Else {
            self.advance();
            Some(Box::new(self.parse_statement()?))
        } else {
            None
        };
        Ok(Statement::If {
            cond,
            then_branch,
            else_branch,
        })
    }

    fn parse_while_state(&mut self) -> Result<Statement, ParseError> {
        self.expect(TokenType::While)?;
        self.expect(TokenType::OpenParen)?;
        let cond = self.parse_expr()?;
        self.expect(TokenType::CloseParen)?;
        let body = Box::new(self.parse_statement()?);
        Ok(Statement::While { cond, body })
    }

    fn parse_expr_statement_with_id(&mut self) -> Result<Statement, ParseError> {
        let start_token = self.peek().clone();
        let expr = self.parse_expr();
        match expr {
            Ok(left) => {
                if self.peek().typ == TokenType::Assign {
                    self.advance();
                    if !Self::is_lvalue(&left) {
                        return Self::expected_but_got("an assignable target ", &start_token);
                    }

                    let right = self.parse_expr()?;
                    self.expect(TokenType::Semi)?;
                    return Ok(Statement::Assign { left, right });
                }

                self.expect(TokenType::Semi)?;
                return Ok(Statement::Expression(left));
            }
            Err(e) => {
                if self.peek().typ == TokenType::Semi {
                    self.advance();
                    Ok(Statement::Empty)
                } else {
                    Err(e)
                }
            }
        }
    }

    fn is_lvalue(expr: &Expr) -> bool {
        match expr {
            Expr::Subscript { .. } | Expr::Ref(_) => true,
            _ => false,
        }
    }

    fn parse_dimensions_subscript(&mut self) -> Result<Vec<Expr>, ParseError> {
        let mut dims = Vec::new();
        loop {
            self.expect(TokenType::OpenBrack)?;
            let exp = self.parse_expr()?;
            self.expect(TokenType::CloseBrack)?;
            dims.push(exp);
            if self.peek().typ != TokenType::OpenBrack {
                break;
            }
        }
        Ok(dims)
    }

    fn get_subscript(ident: String, dims: Vec<Expr>) -> Expr {
        let mut base = Expr::Ref(ident);
        for index in &dims {
            base = Expr::Subscript {
                base: Box::new(base),
                index: Box::new(index.clone()),
            }
        }
        base
    }

    fn prefix_binding_power(op: &UnaryOp) -> ((), u8) {
        match op {
            UnaryOp::Pos | UnaryOp::Neg | UnaryOp::Not => ((), 13),
        }
    }

    fn infix_binding_power(op: &BinOp) -> (u8, u8) {
        match op {
            BinOp::LOr => (2, 1),
            BinOp::LAnd => (4, 3),
            BinOp::Eq | BinOp::Neq => (5, 6),
            BinOp::Lt | BinOp::Gt | BinOp::Le | BinOp::Ge => (7, 8),
            BinOp::Add | BinOp::Sub => (9, 10),
            BinOp::Mul | BinOp::Div | BinOp::Rem => (11, 12),
        }
    }

    fn parse_func_call_args(&mut self) -> Result<Vec<Expr>, ParseError> {
        self.expect(TokenType::OpenParen)?;
        let mut params = Vec::new();

        if self.peek().typ != TokenType::CloseParen {
            params.push(self.parse_expr()?);
        }

        while self.peek().typ != TokenType::CloseParen {
            self.expect(TokenType::Comma)?;
            params.push(self.parse_expr()?);
        }

        self.expect(TokenType::CloseParen)?;
        Ok(params)
    }

    fn parse_expr_with_id(&mut self) -> Result<Expr, ParseError> {
        let ident = self.parse_identifier()?;
        match self.peek().typ {
            TokenType::OpenBrack => {
                let dims = self.parse_dimensions_subscript()?;
                Ok(Self::get_subscript(ident, dims))
            }
            TokenType::OpenParen => {
                let args = self.parse_func_call_args()?;
                Ok(Expr::Call {
                    func_name: ident,
                    args,
                })
            }
            _ => Ok(Expr::Ref(ident)),
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, ParseError> {
        self.parse_expr_bp(0)
    }

    fn to_unary_op(typ: &TokenType) -> Option<UnaryOp> {
        match typ {
            TokenType::Plus => Some(UnaryOp::Pos),
            TokenType::Minus => Some(UnaryOp::Neg),
            TokenType::Bang => Some(UnaryOp::Not),
            _ => None,
        }
    }

    fn to_binary_op(typ: &TokenType) -> Option<BinOp> {
        match typ {
            TokenType::Plus => Some(BinOp::Add),
            TokenType::Minus => Some(BinOp::Sub),
            TokenType::Star => Some(BinOp::Mul),
            TokenType::Slash => Some(BinOp::Div),
            TokenType::Percent => Some(BinOp::Rem),
            TokenType::Lt => Some(BinOp::Lt),
            TokenType::Gt => Some(BinOp::Gt),
            TokenType::Le => Some(BinOp::Le),
            TokenType::Ge => Some(BinOp::Ge),
            TokenType::Eq => Some(BinOp::Eq),
            TokenType::Neq => Some(BinOp::Neq),
            TokenType::And => Some(BinOp::LAnd),
            TokenType::Or => Some(BinOp::LOr),
            _ => None,
        }
    }

    fn parse_expr_bp(&mut self, min_bp: u8) -> Result<Expr, ParseError> {
        let tok = self.peek();
        let mut lhs = match tok.typ.clone() {
            TokenType::Identifier(_) => self.parse_expr_with_id()?,
            TokenType::IntConst(x) => {
                self.advance();
                Expr::Literal(Literal::Integer(x))
            }
            TokenType::FloatConst(x) => {
                self.advance();
                Expr::Literal(Literal::Float(x))
            }
            TokenType::OpenParen => {
                self.advance();
                let res = self.parse_expr_bp(0)?;
                self.expect(TokenType::CloseParen)?;
                res
            }
            typ => {
                if let Some(op) = Self::to_unary_op(&typ) {
                    self.advance();
                    let ((), r_bp) = Self::prefix_binding_power(&op);
                    let rhs = self.parse_expr_bp(r_bp)?;
                    Expr::Unary(op, Box::new(rhs))
                } else {
                    return Self::expected_but_got("expression", tok);
                }
            }
        };

        loop {
            let op_tok = self.peek();
            if let Some(op) = Self::to_binary_op(&op_tok.typ) {
                let (l_bp, r_bp) = Self::infix_binding_power(&op);
                if l_bp < min_bp {
                    break;
                }
                self.advance();
                let rhs = self.parse_expr_bp(r_bp)?;
                lhs = Expr::Bin(Box::new(lhs), op, Box::new(rhs));
            } else {
                break;
            }
        }

        Ok(lhs)
    }

    fn parse_decl(&mut self) -> Result<Vec<Decl>, ParseError> {
        let token_typ = self.peek().typ.clone();
        match token_typ {
            TokenType::Const => Ok(self
                .parse_var_decls()?
                .into_iter()
                .map(|v| Decl::Var(v))
                .collect()),
            TokenType::Void => {
                let decl = self.parse_func_decl()?;
                Ok(vec![decl])
            }
            TokenType::Float | TokenType::Int => {
                let typ = self.parse_btype()?;
                let id = self.parse_identifier()?;
                if self.peek().typ == TokenType::OpenParen {
                    Ok(vec![self.parse_func_decl_part(typ, id)?])
                } else {
                    Ok(self
                        .parse_rest_var_decls(typ, id, false)?
                        .into_iter()
                        .map(|vd| Decl::Var(vd))
                        .collect())
                }
            }
            _ => Self::expected_but_got("a type", self.peek()),
        }
    }
}
