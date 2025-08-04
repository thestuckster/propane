use clap::Parser;
use std::fs;

mod lexer;
mod parser;
mod interpreter;
mod error;

use lexer::Lexer;
use parser::Parser as PropaneParser;
use interpreter::Interpreter;
use error::PropaneError;

#[derive(Parser)]
#[command(name = "propane")]
#[command(about = "Propane - A programming language with King of the Hill quotes as keywords")]
struct Cli {
    /// The Propane source file to execute
    file: Option<String>,
    
    /// Execute code directly from command line
    #[arg(short, long)]
    eval: Option<String>,
    
    /// Show tokens (for debugging)
    #[arg(long)]
    tokens: bool,
    
    /// Show AST (for debugging)
    #[arg(long)]
    ast: bool,
}

fn main() -> Result<(), PropaneError> {
    let cli = Cli::parse();
    
    if let Some(code) = cli.eval {
        run_code(&code, cli.tokens, cli.ast)?;
    } else if let Some(file_path) = cli.file {
        let code = fs::read_to_string(&file_path)
            .map_err(|e| PropaneError::FileError(format!("Failed to read file: {}", e)))?;
        run_code(&code, cli.tokens, cli.ast)?;
    } else {
        println!("Propane Programming Language");
        println!("A language with King of the Hill quotes as keywords!");
        println!("\nUsage:");
        println!("  propane <file.propane>     # Execute a Propane file");
        println!("  propane -e <code>          # Execute code directly");
        println!("  propane --tokens <file>    # Show tokens");
        println!("  propane --ast <file>       # Show AST");
        println!("\nExample:");
        println!("  propane -e 'yep yep yep;'");
    }
    
    Ok(())
}

fn run_code(code: &str, show_tokens: bool, show_ast: bool) -> Result<(), PropaneError> {
    // Lexical analysis
    let mut lexer = Lexer::new(code);
    let tokens = lexer.tokenize()?;
    
    if show_tokens {
        println!("Tokens:");
        for token in &tokens {
            println!("  {:?}", token);
        }
        println!();
    }
    
    // Parsing
    let mut parser = PropaneParser::new(tokens);
    let ast = parser.parse()?;
    
    if show_ast {
        println!("AST:");
        println!("{:#?}", ast);
        println!();
    }
    
    // Interpretation
    let mut interpreter = Interpreter::new();
    interpreter.interpret(&ast)?;
    
    Ok(())
} 