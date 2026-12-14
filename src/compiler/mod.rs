use crate::chunk::{Chunk, OpCode};
pub use crate::compiler::error::Error;
use crate::compiler::local::Local;
use crate::compiler::parser::{Parser, Precedence};
use crate::scanner::{self, Scanner, Token, TokenType};
use crate::value::Value;

mod error;
mod local;
mod parser;

const U8_COUNT: usize = u8::MAX as usize + 1;

pub struct Compiler<'a> {
    scanner: Scanner<'a>,
    parser: Parser<'a>,
    error: Option<Error>,
    panic_mode: bool,
    compiling_chunk: &'a mut Chunk,
    locals: Vec<Local<'a>>,
    scope_depth: usize,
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
            locals: Vec::new(),
            scope_depth: 0,
        }
    }

    pub fn compile(mut self) -> Result<(), Error> {
        self.advance();

        while !self.r#match(TokenType::Eof) {
            self.declaration();
        }

        let result = match self.error {
            Some(err) => Err(err),
            None => Ok(()),
        };

        self.end();

        result
    }

    fn parse_precedence(&mut self, precedence: Precedence) {
        self.advance();
        let can_assign = precedence <= Precedence::Assignment;

        let prefix_rule = self.parser.get_rule(self.parser.previous.ttype).prefix;

        if let Some(prefix_fn) = prefix_rule {
            prefix_fn(self, can_assign);
        } else {
            self.error("Expect expression.");
            return;
        }

        while precedence <= self.parser.get_rule(self.parser.current.ttype).precedence {
            self.advance();
            let infix_rule = self.parser.get_rule(self.parser.previous.ttype).infix;
            if let Some(infix_fn) = infix_rule {
                infix_fn(self, can_assign);
            }
        }

        if can_assign && self.r#match(TokenType::Equal) {
            self.error("Invalid assignment target.");
        }
    }

    fn expression(&mut self) {
        self.parse_precedence(Precedence::Assignment);
    }

    fn declaration(&mut self) {
        if self.r#match(TokenType::Var) {
            self.var_declaration();
        } else {
            self.statement();
        }

        if self.panic_mode {
            self.synchronize();
        }
    }

    fn var_declaration(&mut self) {
        let global = self.parse_variable("Expect variable name.");

        if self.r#match(TokenType::Equal) {
            self.expression();
        } else {
            self.emit_byte(OpCode::Nil as u8);
        }
        self.consume(
            TokenType::Semicolon,
            "Expect ';' after variable declaration.",
        );

        self.define_variable(global)
    }

    fn statement(&mut self) {
        if self.r#match(TokenType::Print) {
            self.print_statement()
        } else if self.r#match(TokenType::LeftBrace) {
            self.begin_scope();
            self.block();
            self.end_scope();
        } else {
            self.expression_statement()
        }
    }

    fn print_statement(&mut self) {
        self.expression();
        self.consume(TokenType::Semicolon, "Expect ';' after value.");
        self.emit_byte(OpCode::Print as u8);
    }

    fn block(&mut self) {
        while !self.check(TokenType::RightBrace) && !self.check(TokenType::Eof) {
            self.declaration();
        }

        self.consume(TokenType::RightBrace, "Expect '}' after block.");
    }

    fn expression_statement(&mut self) {
        self.expression();
        self.consume(TokenType::Semicolon, "Expect ';' after expression.");
        self.emit_byte(OpCode::Pop as u8);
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

    fn variable(&mut self, can_assign: bool) {
        self.named_variable(self.parser.previous, can_assign)
    }

    fn named_variable(&mut self, token: Token, can_assign: bool) {
        let (arg, get_op, set_op) = if let Some(local) = self.resolve_local(token) {
            (local, OpCode::GetLocal, OpCode::SetLocal)
        } else {
            (
                self.identifier_constant(token),
                OpCode::GetGlobal,
                OpCode::SetGlobal,
            )
        };

        if can_assign && self.r#match(TokenType::Equal) {
            self.expression();
            self.emit_bytes(set_op as u8, arg);
        } else {
            self.emit_bytes(get_op as u8, arg);
        }
    }

    fn resolve_local(&mut self, token: Token) -> Option<u8> {
        for (i, local) in self.locals.iter().enumerate().rev() {
            if token.lexeme == local.name.lexeme {
                if !local.initialized {
                    self.error("Can't read local variable in its own initializer.");
                }
                return Some(i as u8);
            }
        }

        None
    }

    fn synchronize(&mut self) {
        self.panic_mode = false;

        while self.parser.current.ttype != TokenType::Eof {
            if self.parser.previous.ttype == TokenType::Semicolon {
                return;
            }

            match self.parser.current.ttype {
                TokenType::Class
                | TokenType::Fun
                | TokenType::Var
                | TokenType::For
                | TokenType::If
                | TokenType::While
                | TokenType::Print
                | TokenType::Return => {
                    return;
                }
                _ => (),
            }

            self.advance();
        }
    }

    fn begin_scope(&mut self) {
        self.scope_depth += 1;
    }

    fn end_scope(&mut self) {
        self.scope_depth -= 1;

        while !self.locals.is_empty() && self.locals[self.locals.len() - 1].depth > self.scope_depth
        {
            self.emit_byte(OpCode::Pop as u8);
            self.locals.pop();
        }
    }

    fn parse_variable(&mut self, error: &str) -> u8 {
        self.consume(TokenType::Identifier, error);

        self.declare_variable();
        if self.scope_depth > 0 {
            return 0;
        }

        self.identifier_constant(self.parser.previous)
    }

    fn define_variable(&mut self, global: u8) {
        if self.scope_depth > 0 {
            self.locals
                .last_mut()
                .expect("Trying to initialize non-existent variable.")
                .initialize();

            return;
        }

        self.emit_bytes(OpCode::DefineGlobal as u8, global);
    }

    fn declare_variable(&mut self) {
        let mut same_variable = false;

        if self.scope_depth == 0 {
            return;
        }

        let name = self.parser.previous;

        for local in self.locals.iter().rev() {
            if local.initialized && local.depth < self.scope_depth {
                break;
            }

            if name.lexeme == local.name.lexeme {
                same_variable = true;
                break;
            }
        }

        if same_variable {
            self.error("Already a variable with this name in this scope.");
        }

        self.add_local(name);
    }

    fn add_local(&mut self, name: Token<'a>) {
        if self.locals.len() > U8_COUNT {
            self.error("Too many local variables in function.");
            return;
        }

        let local = Local::new(name, self.scope_depth);
        self.locals.push(local)
    }

    fn identifier_constant(&mut self, token: Token) -> u8 {
        self.make_constant(Value::String(token.lexeme.to_string()))
    }

    fn r#match(&mut self, ttype: TokenType) -> bool {
        if self.check(ttype) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn check(&self, ttype: TokenType) -> bool {
        self.parser.current.ttype == ttype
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
        self.error = Some(Error::Scanner);
    }
}
