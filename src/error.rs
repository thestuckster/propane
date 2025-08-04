use std::fmt;

#[derive(Debug)]
pub enum PropaneError {
    LexerError(String),
    ParserError(String),
    RuntimeError(String),
    FileError(String),
}

impl fmt::Display for PropaneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PropaneError::LexerError(msg) => write!(f, "Lexer error: {}", msg),
            PropaneError::ParserError(msg) => write!(f, "Parser error: {}", msg),
            PropaneError::RuntimeError(msg) => write!(f, "Runtime error: {}", msg),
            PropaneError::FileError(msg) => write!(f, "File error: {}", msg),
        }
    }
}

impl std::error::Error for PropaneError {} 