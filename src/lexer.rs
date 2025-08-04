use crate::error::PropaneError;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // King of the Hill Keywords
    Yep,           // true
    Nope,          // false
    DangIt,        // if
    Well,          // else
    Boy,           // while
    ITellYouWhat,  // for
    ThatBoy,       // function
    Propane,       // return
    Accessories,   // import
    Strickland,    // class
    New,           // new
    This,          // this
    
    // Literals
    Number(f64),
    String(String),
    Identifier(String),
    
    // Operators
    Plus,          // +
    Minus,         // -
    Star,          // *
    Slash,         // /
    Bang,          // !
    Equal,         // =
    EqualEqual,    // ==
    BangEqual,     // !=
    Less,          // <
    LessEqual,     // <=
    Greater,       // >
    GreaterEqual,  // >=
    
    // Delimiters
    LeftParen,     // (
    RightParen,    // )
    LeftBrace,     // {
    RightBrace,    // }
    Semicolon,     // ;
    Comma,         // ,
    Dot,           // .
    
    // Special
    Eof,
}

pub struct Lexer {
    source: Vec<char>,
    current: usize,
    start: usize,
    line: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Self {
            source: source.chars().collect(),
            current: 0,
            start: 0,
            line: 1,
        }
    }
    
    pub fn tokenize(&mut self) -> Result<Vec<Token>, PropaneError> {
        let mut tokens = Vec::new();
        
        while !self.is_at_end() {
            self.start = self.current;
            if let Some(token) = self.scan_token()? {
                tokens.push(token);
            }
        }
        
        tokens.push(Token::Eof);
        Ok(tokens)
    }
    
    fn scan_token(&mut self) -> Result<Option<Token>, PropaneError> {
        let c = self.advance();
        
        match c {
            '(' => Ok(Some(Token::LeftParen)),
            ')' => Ok(Some(Token::RightParen)),
            '{' => Ok(Some(Token::LeftBrace)),
            '}' => Ok(Some(Token::RightBrace)),
            ';' => Ok(Some(Token::Semicolon)),
            ',' => Ok(Some(Token::Comma)),
            '.' => Ok(Some(Token::Dot)),
            '-' => Ok(Some(Token::Minus)),
            '+' => Ok(Some(Token::Plus)),
            '/' => Ok(Some(Token::Slash)),
            '*' => Ok(Some(Token::Star)),
            '!' => {
                if self.match_char('=') {
                    Ok(Some(Token::BangEqual))
                } else {
                    Ok(Some(Token::Bang))
                }
            }
            '=' => {
                if self.match_char('=') {
                    Ok(Some(Token::EqualEqual))
                } else {
                    Ok(Some(Token::Equal))
                }
            }
            '<' => {
                if self.match_char('=') {
                    Ok(Some(Token::LessEqual))
                } else {
                    Ok(Some(Token::Less))
                }
            }
            '>' => {
                if self.match_char('=') {
                    Ok(Some(Token::GreaterEqual))
                } else {
                    Ok(Some(Token::Greater))
                }
            }
            '"' => self.string(),
            c if c.is_ascii_digit() => self.number(),
            c if c.is_alphabetic() || c == '_' => self.identifier(),
            c if c.is_whitespace() => {
                if c == '\n' {
                    self.line += 1;
                }
                Ok(None)
            }
            _ => Err(PropaneError::LexerError(format!(
                "Unexpected character '{}' at line {}",
                c, self.line
            ))),
        }
    }
    
    fn string(&mut self) -> Result<Option<Token>, PropaneError> {
        while self.peek() != '"' && !self.is_at_end() {
            if self.peek() == '\n' {
                self.line += 1;
            }
            self.advance();
        }
        
        if self.is_at_end() {
            return Err(PropaneError::LexerError(
                "Unterminated string".to_string()
            ));
        }
        
        // Consume the closing "
        self.advance();
        
        let value = self.source[self.start + 1..self.current - 1]
            .iter()
            .collect::<String>();
        
        Ok(Some(Token::String(value)))
    }
    
    fn number(&mut self) -> Result<Option<Token>, PropaneError> {
        while self.peek().is_ascii_digit() {
            self.advance();
        }
        
        if self.peek() == '.' && self.peek_next().is_ascii_digit() {
            self.advance(); // consume the '.'
            
            while self.peek().is_ascii_digit() {
                self.advance();
            }
        }
        
        let value = self.source[self.start..self.current]
            .iter()
            .collect::<String>()
            .parse::<f64>()
            .map_err(|_| PropaneError::LexerError("Invalid number".to_string()))?;
        
        Ok(Some(Token::Number(value)))
    }
    
    fn identifier(&mut self) -> Result<Option<Token>, PropaneError> {
        while self.peek().is_alphanumeric() || self.peek() == '_' {
            self.advance();
        }
        
        let text = self.source[self.start..self.current]
            .iter()
            .collect::<String>();
        
        let token = match text.as_str() {
            "yep" => Token::Yep,
            "nope" => Token::Nope,
            "dangit" => Token::DangIt,
            "well" => Token::Well,
            "boy" => Token::Boy,
            "itellyouwhat" => Token::ITellYouWhat,
            "thatboy" => Token::ThatBoy,
            "propane" => Token::Propane,
            "accessories" => Token::Accessories,
            "strickland" => Token::Strickland,
            "new" => Token::New,
            "this" => Token::This,
            _ => Token::Identifier(text),
        };
        
        Ok(Some(token))
    }
    
    fn advance(&mut self) -> char {
        if self.is_at_end() {
            '\0'
        } else {
            let c = self.source[self.current];
            self.current += 1;
            c
        }
    }
    
    fn match_char(&mut self, expected: char) -> bool {
        if self.is_at_end() {
            return false;
        }
        if self.source[self.current] != expected {
            return false;
        }
        
        self.current += 1;
        true
    }
    
    fn peek(&self) -> char {
        if self.is_at_end() {
            '\0'
        } else {
            self.source[self.current]
        }
    }
    
    fn peek_next(&self) -> char {
        if self.current + 1 >= self.source.len() {
            '\0'
        } else {
            self.source[self.current + 1]
        }
    }
    
    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }
} 