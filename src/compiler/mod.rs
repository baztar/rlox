use crate::chunk::{Chunk, OpCode};
pub use crate::compiler::error::Error;
use crate::compiler::parser::{Parser, Precedence};
use crate::scanner::{self, Scanner, Token, TokenType};
use crate::value::Value;

mod error;
mod parser;

pub struct Compiler<'a> {
    scanner: Scanner<'a>,
    parser: Parser<'a>,
    error: Option<Error>,
    panic_mode: bool,
    compiling_chunk: &'a mut Chunk,
}

impl<'a> Compiler<'a> {
    pub fn new(source: &'a str, compiling_chunk: &'a mut Chunk) -> Self {
        let parser = Parser {
            current: Token::new(TokenType::Eof, 0, ""),
            previous: Token::new(TokenType::Eof, 0, ""),
        }; // dummy tokens during initilization
        Self {
            scanner: Scanner::new(source),
            parser,
            error: None,
            panic_mode: false,
            compiling_chunk,
        }
    }

    pub fn compile(mut self) -> Result<(), Error> {
        self.advance();
        self.expression();
        self.consume(TokenType::Eof, "Expect end of expression.");

        let result = match self.error {
            Some(err) => Err(err),
            None => Ok(()),
        };

        self.end();

        result
    }

    fn parse_precedence(&mut self, precedence: Precedence) {
        self.advance();
        let prefix_rule = self.parser.get_rule(self.parser.previous.ttype).prefix;

        if let Some(prefix_fn) = prefix_rule {
            prefix_fn(self)
        } else {
            self.error("Expect expression.");
            return;
        }

        while precedence <= self.parser.get_rule(self.parser.current.ttype).precedence {
            self.advance();
            let infix_rule = self.parser.get_rule(self.parser.previous.ttype).infix;
            if let Some(infix_fn) = infix_rule {
                infix_fn(self);
            }
        }
    }

    fn expression(&mut self) {
        self.parse_precedence(Precedence::Assignment);
    }

    fn number(&mut self) {
        let value = self
            .parser
            .previous
            .lexeme
            .parse()
            .expect("Cannot convert to f64.");

        self.emit_constant(Value::Number(value));
    }

    fn string(&mut self) {
        let lexeme = self.parser.previous.lexeme;
        let val = String::from(&lexeme[1..lexeme.len() - 1]);
        self.emit_constant(Value::String(val));
    }

    fn grouping(&mut self) {
        self.expression();
        self.consume(TokenType::RightParen, "Expect ')' after expression.");
    }

    fn unary(&mut self) {
        let operator_type = self.parser.previous.ttype;

        self.parse_precedence(Precedence::Unary);

        match operator_type {
            TokenType::Minus => self.emit_byte(OpCode::Negate as u8),
            TokenType::Bang => self.emit_byte(OpCode::Not as u8),
            _ => (),
        }
    }

    fn binary(&mut self) {
        let operatore_type = self.parser.previous.ttype;
        let rule = self.parser.get_rule(operatore_type);
        self.parse_precedence(rule.precedence.next());

        match operatore_type {
            TokenType::Plus => self.emit_byte(OpCode::Add as u8),
            TokenType::Minus => self.emit_byte(OpCode::Subtract as u8),
            TokenType::Star => self.emit_byte(OpCode::Multiply as u8),
            TokenType::Slash => self.emit_byte(OpCode::Divide as u8),
            TokenType::BangEqual => self.emit_bytes(OpCode::Equal as u8, OpCode::Not as u8),
            TokenType::EqualEqual => self.emit_byte(OpCode::Equal as u8),
            TokenType::Greater => self.emit_byte(OpCode::Greater as u8),
            TokenType::GreaterEqual => self.emit_bytes(OpCode::Less as u8, OpCode::Not as u8),
            TokenType::Less => self.emit_byte(OpCode::Less as u8),
            TokenType::LessEqual => self.emit_bytes(OpCode::Greater as u8, OpCode::Not as u8),
            _ => (),
        }
    }

    fn literal(&mut self) {
        match self.parser.previous.ttype {
            TokenType::False => self.emit_byte(OpCode::False as u8),
            TokenType::Nil => self.emit_byte(OpCode::Nil as u8),
            TokenType::True => self.emit_byte(OpCode::True as u8),
            _ => (),
        }
    }

    fn advance(&mut self) {
        self.parser.previous = self.parser.current;

        loop {
            match self.scanner.scan_token() {
                Ok(token) => {
                    self.parser.current = token;
                    break;
                }
                Err(err) => self.invalid_token(err),
            }
        }
    }

    fn consume(&mut self, ttype: TokenType, message: &str) {
        if self.parser.current.ttype == ttype {
            self.advance();
            return;
        }

        self.error_at_current(message);
    }

    fn emit_byte(&mut self, byte: u8) {
        self.compiling_chunk.write(byte, self.parser.previous.line);
    }

    fn emit_bytes(&mut self, byte1: u8, byte2: u8) {
        self.emit_byte(byte1);
        self.emit_byte(byte2);
    }

    fn emit_constant(&mut self, value: Value) {
        let constant = self.make_constant(value);
        self.emit_bytes(OpCode::Constant as u8, constant);
    }

    fn make_constant(&mut self, value: Value) -> u8 {
        let idx = self.compiling_chunk.add_constant(value);

        if idx > u8::MAX as usize {
            self.error("Too many constants in one chunk.");
            0
        } else {
            idx as u8
        }
    }

    fn end(mut self) {
        self.emit_return();

        #[cfg(feature = "dump")]
        if self.error.is_none() {
            self.compiling_chunk.disassemble("code");
        }
    }

    fn emit_return(&mut self) {
        self.emit_byte(OpCode::Return as u8);
    }

    fn error_at_current(&mut self, message: &str) {
        self.error_at(self.parser.current, message)
    }

    fn error(&mut self, message: &str) {
        self.error_at(self.parser.previous, message)
    }

    fn error_at(&mut self, token: Token<'_>, message: &str) {
        if self.panic_mode {
            return;
        }
        eprint!("[line {}] Error", token.line);
        match token.ttype {
            TokenType::Eof => eprint!(" at end"),
            _ => eprint!(" at '{}'", token.lexeme),
        }

        eprintln!(": {message}");

        self.panic_mode = true;
        self.error = Some(Error::SelfError);
    }

    fn invalid_token(&mut self, error: scanner::Error) {
        if self.panic_mode {
            return;
        }
        eprintln!(
            "[line {}] Error at '{}': {}",
            error.line, error.raw, error.message
        );

        self.panic_mode = true;
        self.error = Some(Error::Scanner(error));
    }
}
