// GucciLang - Main Library Entry Point

pub mod ast;
pub mod interpreter;
pub mod lexer;
pub mod parser;
pub mod token;

pub use ast::*;
pub use interpreter::{Environment, GucciValue, Interpreter};
pub use lexer::Lexer;
pub use parser::Parser;
pub use token::{Token, TokenType};

/// Run GucciLang source code and return the result
pub fn run(source: &str) -> Result<GucciValue, String> {
    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize();
    let mut parser = Parser::new(tokens);
    let ast = parser.parse()?;
    let mut interpreter = Interpreter::new();
    interpreter.execute(&ast)
}

/// Parse GucciLang source code and return the AST
pub fn parse(source: &str) -> Result<Program, String> {
    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize();
    let mut parser = Parser::new(tokens);
    parser.parse()
}

/// Tokenize GucciLang source code
pub fn tokenize(source: &str) -> Vec<Token> {
    let mut lexer = Lexer::new(source);
    lexer.tokenize()
}
