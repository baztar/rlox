use crate::scanner::{Scanner, TokenType};

pub struct Compiler {}

impl Compiler {
    pub fn new() -> Self {
        Self {}
    }
    pub fn compile(&self, source: &str) {
        let mut scanner = Scanner::new(source);
        let mut line = 0;
        loop {
            let token = scanner.scan_token();
            if token.line != line {
                print!("{:>4} ", token.line);
                line = token.line;
            } else {
                print!("   | ");
            }
            println!(
                "{:2?} '{}'",
                token.ttype,
                token.lexeme.unwrap_or_else(|| "\0")
            );

            if token.ttype == TokenType::Eof {
                break;
            }
        }
    }
}
