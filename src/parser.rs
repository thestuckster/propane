use crate::error::PropaneError;
use crate::lexer::Token;

#[derive(Debug, Clone)]
pub enum Expr {
    Literal(Literal),
    Binary(Box<BinaryExpr>),
    Unary(Box<UnaryExpr>),
    Variable(String),
    Assign(String, Box<Expr>),
    Call(String, Vec<Expr>),
    Get(Box<Expr>, String),
    Set(Box<Expr>, String, Box<Expr>),
}

#[derive(Debug, Clone)]
pub enum Literal {
    Number(f64),
    String(String),
    Boolean(bool),
    Nil,
}

#[derive(Debug, Clone)]
pub struct BinaryExpr {
    pub left: Expr,
    pub operator: Token,
    pub right: Expr,
}

#[derive(Debug, Clone)]
pub struct UnaryExpr {
    pub operator: Token,
    pub right: Expr,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Expression(Expr),
    Print(Expr),
    Var(String, Option<Expr>),
    Block(Vec<Stmt>),
    If(Expr, Box<Stmt>, Option<Box<Stmt>>),
    While(Expr, Box<Stmt>),
    Function(String, Vec<String>, Vec<Stmt>),
    Return(Option<Expr>),
    Class(String, Vec<Stmt>),
}

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, current: 0 }
    }
    
    pub fn parse(&mut self) -> Result<Vec<Stmt>, PropaneError> {
        let mut statements = Vec::new();
        
        while !self.is_at_end() {
            statements.push(self.declaration()?);
        }
        
        Ok(statements)
    }
    
    fn declaration(&mut self) -> Result<Stmt, PropaneError> {
        if self.match_token(&Token::ThatBoy) {
            self.function("function")
        } else if self.match_token(&Token::Strickland) {
            self.class_declaration()
        } else if self.match_token(&Token::Accessories) {
            self.import_declaration()
        } else {
            self.statement()
        }
    }
    
    fn class_declaration(&mut self) -> Result<Stmt, PropaneError> {
        let name = self.consume_identifier("Expect class name.")?;
        
        self.consume(&Token::LeftBrace, "Expect '{' before class body.")?;
        
        let mut methods = Vec::new();
        while !self.check(&Token::RightBrace) && !self.is_at_end() {
            methods.push(self.function("method")?);
        }
        
        self.consume(&Token::RightBrace, "Expect '}' after class body.")?;
        
        Ok(Stmt::Class(name, methods))
    }
    
    fn function(&mut self, kind: &str) -> Result<Stmt, PropaneError> {
        let name = self.consume_identifier(&format!("Expect {} name.", kind))?;
        
        self.consume(&Token::LeftParen, &format!("Expect '(' after {} name.", kind))?;
        
        let mut parameters = Vec::new();
        if !self.check(&Token::RightParen) {
            loop {
                parameters.push(self.consume_identifier("Expect parameter name.")?);
                
                if !self.match_token(&Token::Comma) {
                    break;
                }
            }
        }
        
        self.consume(&Token::RightParen, "Expect ')' after parameters.")?;
        self.consume(&Token::LeftBrace, &format!("Expect '{{' before {} body.", kind))?;
        
        let body = self.block()?;
        
        Ok(Stmt::Function(name, parameters, body))
    }
    
    fn import_declaration(&mut self) -> Result<Stmt, PropaneError> {
        let name = self.consume_identifier("Expect import name.")?;
        self.consume(&Token::Semicolon, "Expect ';' after import.")?;
        
        // For now, just create a variable declaration
        Ok(Stmt::Var(name, None))
    }
    
    fn statement(&mut self) -> Result<Stmt, PropaneError> {
        if self.match_token(&Token::DangIt) {
            self.if_statement()
        } else if self.match_token(&Token::Boy) {
            self.while_statement()
        } else if self.match_token(&Token::Propane) {
            self.return_statement()
        } else if self.match_token(&Token::LeftBrace) {
            Ok(Stmt::Block(self.block()?))
        } else {
            self.expression_statement()
        }
    }
    
    fn if_statement(&mut self) -> Result<Stmt, PropaneError> {
        self.consume(&Token::LeftParen, "Expect '(' after 'dangit'.")?;
        let condition = self.expression()?;
        self.consume(&Token::RightParen, "Expect ')' after if condition.")?;
        
        let then_branch = Box::new(self.statement()?);
        let else_branch = if self.match_token(&Token::Well) {
            Some(Box::new(self.statement()?))
        } else {
            None
        };
        
        Ok(Stmt::If(condition, then_branch, else_branch))
    }
    
    fn while_statement(&mut self) -> Result<Stmt, PropaneError> {
        self.consume(&Token::LeftParen, "Expect '(' after 'boy'.")?;
        let condition = self.expression()?;
        self.consume(&Token::RightParen, "Expect ')' after condition.")?;
        
        let body = Box::new(self.statement()?);
        
        Ok(Stmt::While(condition, body))
    }
    
    fn return_statement(&mut self) -> Result<Stmt, PropaneError> {
        let _keyword = self.previous();
        let value = if !self.check(&Token::Semicolon) {
            Some(self.expression()?)
        } else {
            None
        };
        
        self.consume(&Token::Semicolon, "Expect ';' after return value.")?;
        Ok(Stmt::Return(value))
    }
    
    fn block(&mut self) -> Result<Vec<Stmt>, PropaneError> {
        let mut statements = Vec::new();
        
        while !self.check(&Token::RightBrace) && !self.is_at_end() {
            statements.push(self.declaration()?);
        }
        
        self.consume(&Token::RightBrace, "Expect '}' after block.")?;
        Ok(statements)
    }
    
    fn expression_statement(&mut self) -> Result<Stmt, PropaneError> {
        let expr = self.expression()?;
        self.consume(&Token::Semicolon, "Expect ';' after expression.")?;
        Ok(Stmt::Expression(expr))
    }
    
    fn expression(&mut self) -> Result<Expr, PropaneError> {
        self.assignment()
    }
    
    fn assignment(&mut self) -> Result<Expr, PropaneError> {
        let expr = self.or()?;
        
        if self.match_token(&Token::Equal) {
            let _equals = self.previous();
            let value = self.assignment()?;
            
            if let Expr::Variable(name) = expr {
                return Ok(Expr::Assign(name, Box::new(value)));
            } else if let Expr::Get(object, name) = expr {
                return Ok(Expr::Set(object, name, Box::new(value)));
            }
            
            return Err(PropaneError::ParserError("Invalid assignment target.".to_string()));
        }
        
        Ok(expr)
    }
    
    fn or(&mut self) -> Result<Expr, PropaneError> {
        let mut expr = self.and()?;
        
        while self.match_token(&Token::BangEqual) {
            let operator = self.previous();
            let right = self.and()?;
            expr = Expr::Binary(Box::new(BinaryExpr {
                left: expr,
                operator,
                right,
            }));
        }
        
        Ok(expr)
    }
    
    fn and(&mut self) -> Result<Expr, PropaneError> {
        let mut expr = self.equality()?;
        
        while self.match_token(&Token::EqualEqual) {
            let operator = self.previous();
            let right = self.equality()?;
            expr = Expr::Binary(Box::new(BinaryExpr {
                left: expr,
                operator,
                right,
            }));
        }
        
        Ok(expr)
    }
    
    fn equality(&mut self) -> Result<Expr, PropaneError> {
        let mut expr = self.comparison()?;
        
        while self.match_tokens(&[Token::BangEqual, Token::EqualEqual]) {
            let operator = self.previous();
            let right = self.comparison()?;
            expr = Expr::Binary(Box::new(BinaryExpr {
                left: expr,
                operator,
                right,
            }));
        }
        
        Ok(expr)
    }
    
    fn comparison(&mut self) -> Result<Expr, PropaneError> {
        let mut expr = self.term()?;
        
        while self.match_tokens(&[Token::Greater, Token::GreaterEqual, Token::Less, Token::LessEqual]) {
            let operator = self.previous();
            let right = self.term()?;
            expr = Expr::Binary(Box::new(BinaryExpr {
                left: expr,
                operator,
                right,
            }));
        }
        
        Ok(expr)
    }
    
    fn term(&mut self) -> Result<Expr, PropaneError> {
        let mut expr = self.factor()?;
        
        while self.match_tokens(&[Token::Minus, Token::Plus]) {
            let operator = self.previous();
            let right = self.factor()?;
            expr = Expr::Binary(Box::new(BinaryExpr {
                left: expr,
                operator,
                right,
            }));
        }
        
        Ok(expr)
    }
    
    fn factor(&mut self) -> Result<Expr, PropaneError> {
        let mut expr = self.unary()?;
        
        while self.match_tokens(&[Token::Slash, Token::Star]) {
            let operator = self.previous();
            let right = self.unary()?;
            expr = Expr::Binary(Box::new(BinaryExpr {
                left: expr,
                operator,
                right,
            }));
        }
        
        Ok(expr)
    }
    
    fn unary(&mut self) -> Result<Expr, PropaneError> {
        if self.match_tokens(&[Token::Bang, Token::Minus]) {
            let operator = self.previous();
            let right = self.unary()?;
            return Ok(Expr::Unary(Box::new(UnaryExpr {
                operator,
                right,
            })));
        }
        
        self.call()
    }
    
    fn call(&mut self) -> Result<Expr, PropaneError> {
        let mut expr = self.primary()?;
        
        loop {
            if self.match_token(&Token::LeftParen) {
                expr = self.finish_call(expr)?;
            } else if self.match_token(&Token::Dot) {
                let name = self.consume_identifier("Expect property name after '.'.")?;
                expr = Expr::Get(Box::new(expr), name);
            } else {
                break;
            }
        }
        
        Ok(expr)
    }
    
    fn finish_call(&mut self, callee: Expr) -> Result<Expr, PropaneError> {
        let mut arguments = Vec::new();
        
        if !self.check(&Token::RightParen) {
            loop {
                arguments.push(self.expression()?);
                
                if !self.match_token(&Token::Comma) {
                    break;
                }
            }
        }
        
        let _paren = self.consume(&Token::RightParen, "Expect ')' after arguments.")?;
        
        // For now, we'll just return the callee as a variable
        // In a real implementation, you'd want to handle function calls properly
        Ok(callee)
    }
    
    fn primary(&mut self) -> Result<Expr, PropaneError> {
        if self.match_token(&Token::Nope) {
            Ok(Expr::Literal(Literal::Boolean(false)))
        } else if self.match_token(&Token::Yep) {
            Ok(Expr::Literal(Literal::Boolean(true)))
        } else if self.match_token(&Token::LeftParen) {
            let expr = self.expression()?;
            self.consume(&Token::RightParen, "Expect ')' after expression.")?;
            Ok(Expr::Binary(Box::new(BinaryExpr {
                left: expr,
                operator: Token::LeftParen,
                right: Expr::Literal(Literal::Nil),
            })))
        } else if let Some(n) = self.match_number() {
            Ok(Expr::Literal(Literal::Number(n)))
        } else if let Some(s) = self.match_string() {
            Ok(Expr::Literal(Literal::String(s)))
        } else if let Some(name) = self.match_identifier() {
            Ok(Expr::Variable(name))
        } else {
            Err(PropaneError::ParserError("Expect expression.".to_string()))
        }
    }
    
    fn match_token(&mut self, token: &Token) -> bool {
        if self.check(token) {
            self.advance();
            true
        } else {
            false
        }
    }
    
    fn match_number(&mut self) -> Option<f64> {
        let token = self.peek();
        if let Token::Number(n) = token {
            let value = *n;
            self.advance();
            Some(value)
        } else {
            None
        }
    }
    
    fn match_string(&mut self) -> Option<String> {
        let token = self.peek();
        if let Token::String(s) = token {
            let value = s.clone();
            self.advance();
            Some(value)
        } else {
            None
        }
    }
    
    fn match_identifier(&mut self) -> Option<String> {
        let token = self.peek();
        if let Token::Identifier(name) = token {
            let value = name.clone();
            self.advance();
            Some(value)
        } else {
            None
        }
    }
    
    fn match_tokens(&mut self, tokens: &[Token]) -> bool {
        for token in tokens {
            if self.check(token) {
                self.advance();
                return true;
            }
        }
        false
    }
    
    fn consume(&mut self, token: &Token, message: &str) -> Result<Token, PropaneError> {
        if self.check(token) {
            Ok(self.advance())
        } else {
            Err(PropaneError::ParserError(message.to_string()))
        }
    }
    
    fn consume_identifier(&mut self, message: &str) -> Result<String, PropaneError> {
        if let Some(name) = self.match_identifier() {
            Ok(name)
        } else {
            Err(PropaneError::ParserError(message.to_string()))
        }
    }
    
    fn check(&self, token: &Token) -> bool {
        if self.is_at_end() {
            false
        } else {
            std::mem::discriminant(self.peek()) == std::mem::discriminant(token)
        }
    }
    
    fn advance(&mut self) -> Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }
    
    fn is_at_end(&self) -> bool {
        matches!(self.peek(), Token::Eof)
    }
    
    fn peek(&self) -> &Token {
        &self.tokens[self.current]
    }
    
    fn previous(&self) -> Token {
        self.tokens[self.current - 1].clone()
    }
} 