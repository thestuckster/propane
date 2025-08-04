use crate::error::PropaneError;
use crate::parser::{Expr, Literal, Stmt};
use crate::lexer::Token;
use std::collections::HashMap;
use colored::*;

#[derive(Debug, Clone)]
pub enum Value {
    Number(f64),
    String(String),
    Boolean(bool),
    Nil,
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Number(n) => write!(f, "{}", n),
            Value::String(s) => write!(f, "{}", s),
            Value::Boolean(b) => write!(f, "{}", b),
            Value::Nil => write!(f, "nil"),
        }
    }
}

pub struct Interpreter {
    environment: Environment,
}

#[derive(Clone)]
struct Environment {
    values: HashMap<String, Value>,
    enclosing: Option<Box<Environment>>,
}

impl Environment {
    fn new() -> Self {
        Self {
            values: HashMap::new(),
            enclosing: None,
        }
    }
    
    fn new_with_enclosing(enclosing: Environment) -> Self {
        Self {
            values: HashMap::new(),
            enclosing: Some(Box::new(enclosing)),
        }
    }
    
    fn define(&mut self, name: String, value: Value) {
        self.values.insert(name, value);
    }
    
    fn get(&self, name: &str) -> Result<Value, PropaneError> {
        if let Some(value) = self.values.get(name) {
            Ok(value.clone())
        } else if let Some(ref enclosing) = self.enclosing {
            enclosing.get(name)
        } else {
            Err(PropaneError::RuntimeError(format!("Undefined variable '{}'.", name)))
        }
    }
    
    fn assign(&mut self, name: &str, value: Value) -> Result<(), PropaneError> {
        if self.values.contains_key(name) {
            self.values.insert(name.to_string(), value);
            Ok(())
        } else if let Some(ref mut enclosing) = self.enclosing {
            enclosing.assign(name, value)
        } else {
            Err(PropaneError::RuntimeError(format!("Undefined variable '{}'.", name)))
        }
    }
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            environment: Environment::new(),
        }
    }
    
    pub fn interpret(&mut self, statements: &[Stmt]) -> Result<(), PropaneError> {
        for statement in statements {
            self.execute(statement)?;
        }
        Ok(())
    }
    
    fn execute(&mut self, stmt: &Stmt) -> Result<(), PropaneError> {
        match stmt {
            Stmt::Expression(expr) => {
                self.evaluate(expr)?;
                Ok(())
            }
            Stmt::Print(expr) => {
                let value = self.evaluate(expr)?;
                self.print_value(&value);
                Ok(())
            }
            Stmt::Var(name, initializer) => {
                let value = if let Some(init) = initializer {
                    self.evaluate(init)?
                } else {
                    Value::Nil
                };
                
                self.environment.define(name.clone(), value);
                Ok(())
            }
            Stmt::Block(statements) => {
                self.execute_block(statements, Environment::new_with_enclosing(self.environment.clone()))?;
                Ok(())
            }
            Stmt::If(condition, then_branch, else_branch) => {
                let condition_value = self.evaluate(condition)?;
                if self.is_truthy(&condition_value) {
                    self.execute(then_branch)?;
                } else if let Some(else_branch) = else_branch {
                    self.execute(else_branch)?;
                }
                Ok(())
            }
            Stmt::While(condition, body) => {
                loop {
                    let condition_value = self.evaluate(condition)?;
                    if !self.is_truthy(&condition_value) {
                        break;
                    }
                    self.execute(body)?;
                }
                Ok(())
            }
            Stmt::Function(name, _params, _body) => {
                // For now, just store the function name as a variable
                self.environment.define(name.clone(), Value::String(format!("function {}", name)));
                Ok(())
            }
            Stmt::Return(value) => {
                // For now, just evaluate the value and print it
                if let Some(expr) = value {
                    let result = self.evaluate(expr)?;
                    println!("{}", "Returning: ".yellow().bold());
                    self.print_value(&result);
                }
                Ok(())
            }
            Stmt::Class(name, methods) => {
                println!("{}", format!("Class '{}' defined with {} methods", name, methods.len()).green().bold());
                Ok(())
            }
        }
    }
    
    fn execute_block(&mut self, statements: &[Stmt], environment: Environment) -> Result<(), PropaneError> {
        let previous = std::mem::replace(&mut self.environment, environment);
        
        for statement in statements {
            self.execute(statement)?;
        }
        
        self.environment = previous;
        Ok(())
    }
    
    fn evaluate(&mut self, expr: &Expr) -> Result<Value, PropaneError> {
        match expr {
            Expr::Literal(literal) => self.evaluate_literal(literal),
            Expr::Binary(binary) => self.evaluate_binary(binary),
            Expr::Unary(unary) => self.evaluate_unary(unary),
            Expr::Variable(name) => self.environment.get(name),
            Expr::Assign(name, value) => {
                let val = self.evaluate(value)?;
                self.environment.assign(name, val.clone())?;
                Ok(val)
            }
            Expr::Call(name, _arguments) => {
                // For now, just return the function name
                Ok(Value::String(format!("called {}", name)))
            }
            Expr::Get(object, name) => {
                let obj = self.evaluate(object)?;
                Ok(Value::String(format!("{}.{}", obj, name)))
            }
            Expr::Set(object, name, value) => {
                let obj = self.evaluate(object)?;
                let val = self.evaluate(value)?;
                Ok(Value::String(format!("{}.{} = {}", obj, name, val)))
            }
        }
    }
    
    fn evaluate_literal(&self, literal: &Literal) -> Result<Value, PropaneError> {
        match literal {
            Literal::Number(n) => Ok(Value::Number(*n)),
            Literal::String(s) => Ok(Value::String(s.clone())),
            Literal::Boolean(b) => Ok(Value::Boolean(*b)),
            Literal::Nil => Ok(Value::Nil),
        }
    }
    
    fn evaluate_binary(&mut self, binary: &crate::parser::BinaryExpr) -> Result<Value, PropaneError> {
        let left = self.evaluate(&binary.left)?;
        let right = self.evaluate(&binary.right)?;
        
        match binary.operator {
            Token::Plus => {
                match (left, right) {
                    (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a + b)),
                    (Value::String(a), Value::String(b)) => Ok(Value::String(a + &b)),
                    (Value::String(a), Value::Number(b)) => Ok(Value::String(a + &b.to_string())),
                    (Value::Number(a), Value::String(b)) => Ok(Value::String(a.to_string() + &b)),
                    _ => Err(PropaneError::RuntimeError("Invalid operands for +".to_string())),
                }
            }
            Token::Minus => {
                match (left, right) {
                    (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a - b)),
                    _ => Err(PropaneError::RuntimeError("Invalid operands for -".to_string())),
                }
            }
            Token::Star => {
                match (left, right) {
                    (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a * b)),
                    _ => Err(PropaneError::RuntimeError("Invalid operands for *".to_string())),
                }
            }
            Token::Slash => {
                match (left, right) {
                    (Value::Number(a), Value::Number(b)) => {
                        if b == 0.0 {
                            Err(PropaneError::RuntimeError("Division by zero".to_string()))
                        } else {
                            Ok(Value::Number(a / b))
                        }
                    }
                    _ => Err(PropaneError::RuntimeError("Invalid operands for /".to_string())),
                }
            }
            Token::Greater => {
                match (left, right) {
                    (Value::Number(a), Value::Number(b)) => Ok(Value::Boolean(a > b)),
                    _ => Err(PropaneError::RuntimeError("Invalid operands for >".to_string())),
                }
            }
            Token::GreaterEqual => {
                match (left, right) {
                    (Value::Number(a), Value::Number(b)) => Ok(Value::Boolean(a >= b)),
                    _ => Err(PropaneError::RuntimeError("Invalid operands for >=".to_string())),
                }
            }
            Token::Less => {
                match (left, right) {
                    (Value::Number(a), Value::Number(b)) => Ok(Value::Boolean(a < b)),
                    _ => Err(PropaneError::RuntimeError("Invalid operands for <".to_string())),
                }
            }
            Token::LessEqual => {
                match (left, right) {
                    (Value::Number(a), Value::Number(b)) => Ok(Value::Boolean(a <= b)),
                    _ => Err(PropaneError::RuntimeError("Invalid operands for <=".to_string())),
                }
            }
            Token::EqualEqual => Ok(Value::Boolean(self.is_equal(left, right))),
            Token::BangEqual => Ok(Value::Boolean(!self.is_equal(left, right))),
            _ => Err(PropaneError::RuntimeError("Invalid binary operator".to_string())),
        }
    }
    
    fn evaluate_unary(&mut self, unary: &crate::parser::UnaryExpr) -> Result<Value, PropaneError> {
        let right = self.evaluate(&unary.right)?;
        
        match unary.operator {
            Token::Minus => {
                match right {
                    Value::Number(n) => Ok(Value::Number(-n)),
                    _ => Err(PropaneError::RuntimeError("Invalid operand for -".to_string())),
                }
            }
            Token::Bang => Ok(Value::Boolean(!self.is_truthy(&right))),
            _ => Err(PropaneError::RuntimeError("Invalid unary operator".to_string())),
        }
    }
    
    fn is_truthy(&self, value: &Value) -> bool {
        match value {
            Value::Boolean(b) => *b,
            Value::Nil => false,
            Value::Number(n) => *n != 0.0,
            Value::String(s) => !s.is_empty(),
        }
    }
    
    fn is_equal(&self, a: Value, b: Value) -> bool {
        match (a, b) {
            (Value::Number(a), Value::Number(b)) => a == b,
            (Value::String(a), Value::String(b)) => a == b,
            (Value::Boolean(a), Value::Boolean(b)) => a == b,
            (Value::Nil, Value::Nil) => true,
            _ => false,
        }
    }
    
    fn print_value(&self, value: &Value) {
        match value {
            Value::String(s) => {
                if s.contains("yep") || s.contains("Yep") {
                    println!("{}", s.green().bold());
                } else if s.contains("nope") || s.contains("Nope") {
                    println!("{}", s.red().bold());
                } else if s.contains("dangit") || s.contains("DangIt") {
                    println!("{}", s.yellow().bold());
                } else if s.contains("propane") || s.contains("Propane") {
                    println!("{}", s.blue().bold());
                } else {
                    println!("{}", s);
                }
            }
            Value::Number(n) => println!("{}", n.to_string().cyan()),
            Value::Boolean(b) => {
                if *b {
                    println!("{}", "yep".green().bold());
                } else {
                    println!("{}", "nope".red().bold());
                }
            }
            Value::Nil => println!("{}", "nil".dimmed()),
        }
    }
} 