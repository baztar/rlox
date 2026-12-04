use std::iter::Peekable;
use std::str::CharIndices;

pub use crate::scanner::error::Error;
pub use crate::scanner::token::{Token, TokenType};

mod error;
mod token;

pub struct Scanner<'a> {
    source: &'a str,
    chars: Peekable<CharIndices<'a>>,
    start: usize,
    line: usize,
}

impl<'a> Scanner<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            chars: source.char_indices().peekable(),
            start: 0,
            line: 1,
        }
    }

    pub fn scan_token(&mut self) -> Result<Token<'a>, Error> {
        self.skip_whitespace();
        self.start = self.current();

        let c = self.advance();

        if Self::is_alpha(c) {
            return Ok(self.identifier());
        }
        if Self::is_digit(c) {
            return Ok(self.number());
        }

        match c {
            None => Ok(Token::new(TokenType::Eof, self.line, "")),
            Some(c) => match c {
                '(' => Ok(self.make_token(TokenType::LeftParen)),
                ')' => Ok(self.make_token(TokenType::RightParen)),
                '{' => Ok(self.make_token(TokenType::LeftBrace)),
                '}' => Ok(self.make_token(TokenType::RightBrace)),
                ';' => Ok(self.make_token(TokenType::Semicolon)),
                ',' => Ok(self.make_token(TokenType::Comma)),
                '.' => Ok(self.make_token(TokenType::Dot)),
                '-' => Ok(self.make_token(TokenType::Minus)),
                '+' => Ok(self.make_token(TokenType::Plus)),
                '/' => Ok(self.make_token(TokenType::Slash)),
                '*' => Ok(self.make_token(TokenType::Star)),
                '!' => {
                    if self.r#match('=') {
                        Ok(self.make_token(TokenType::BangEqual))
                    } else {
                        Ok(self.make_token(TokenType::Bang))
                    }
                }
                '=' => {
                    if self.r#match('=') {
                        Ok(self.make_token(TokenType::EqualEqual))
                    } else {
                        Ok(self.make_token(TokenType::Equal))
                    }
                }
                '<' => {
                    if self.r#match('=') {
                        Ok(self.make_token(TokenType::LessEqual))
                    } else {
                        Ok(self.make_token(TokenType::Less))
                    }
                }
                '>' => {
                    if self.r#match('=') {
                        Ok(self.make_token(TokenType::GreaterEqual))
                    } else {
                        Ok(self.make_token(TokenType::Greater))
                    }
                }
                '"' => Ok(self.string()),
                _ => Err(Error::new("Unexpected character.", c, self.line)),
            },
        }
    }

    fn string(&mut self) -> Token<'a> {
        loop {
            match self.peek() {
                Some('"') => {
                    self.advance();
                    return self.make_token(TokenType::String);
                }
                Some(c) => {
                    if c == '\n' {
                        self.line += 1;
                    }
                    self.advance();
                }
                None => return Token::error("Unterminated string.", self.line),
            }
        }
    }

    fn number(&mut self) -> Token<'a> {
        while Self::is_digit(self.peek()) {
            self.advance();
        }

        if self.peek() == Some('.') {
            let pos = self.current() + 1;
            if Self::is_digit(self.peek_next(pos)) {
                self.advance();

                while Self::is_digit(self.peek()) {
                    self.advance();
                }
            }
        }

        self.make_token(TokenType::Number)
    }

    fn identifier(&mut self) -> Token<'a> {
        while Self::is_alpha(self.peek()) || Self::is_digit(self.peek()) {
            self.advance();
        }

        let ttype = self.identifier_type();
        self.make_token(ttype)
    }

    fn identifier_type(&mut self) -> TokenType {
        let identifier = self.content();

        match &identifier[..1] {
            "a" => Self::check_keyword(1, identifier, "and", TokenType::And),
            "c" => Self::check_keyword(1, identifier, "class", TokenType::Class),
            "e" => Self::check_keyword(1, identifier, "else", TokenType::Else),
            "f" => {
                if identifier.len() > 1 {
                    match &identifier[1..2] {
                        "a" => Self::check_keyword(2, identifier, "false", TokenType::False),
                        "o" => Self::check_keyword(2, identifier, "for", TokenType::For),
                        "u" => Self::check_keyword(2, identifier, "fun", TokenType::Fun),
                        _ => TokenType::Identifier,
                    }
                } else {
                    TokenType::Identifier
                }
            }
            "i" => Self::check_keyword(1, identifier, "if", TokenType::If),
            "n" => Self::check_keyword(1, identifier, "nil", TokenType::Nil),
            "o" => Self::check_keyword(1, identifier, "or", TokenType::Or),
            "p" => Self::check_keyword(1, identifier, "print", TokenType::Print),
            "r" => Self::check_keyword(1, identifier, "return", TokenType::Return),
            "s" => Self::check_keyword(1, identifier, "super", TokenType::Super),
            "t" => {
                if identifier.len() > 1 {
                    match &identifier[1..2] {
                        "h" => Self::check_keyword(2, identifier, "this", TokenType::This),
                        "r" => Self::check_keyword(2, identifier, "true", TokenType::True),
                        _ => TokenType::Identifier,
                    }
                } else {
                    TokenType::Identifier
                }
            }
            "v" => Self::check_keyword(1, identifier, "var", TokenType::Var),
            "w" => Self::check_keyword(1, identifier, "while", TokenType::While),
            _ => TokenType::Identifier,
        }
    }

    fn check_keyword(pos: usize, identifier: &str, keyword: &str, ttype: TokenType) -> TokenType {
        if identifier[pos..] == keyword[pos..] {
            ttype
        } else {
            TokenType::Identifier
        }
    }

    fn advance(&mut self) -> Option<char> {
        self.chars.next().map(|(_, c)| c)
    }

    fn peek(&mut self) -> Option<char> {
        self.chars.peek().map(|&(_, c)| c)
    }

    fn peek_next(&self, pos: usize) -> Option<char> {
        let next = pos + 1;
        self.source[next..=next].chars().next()
    }

    fn r#match(&mut self, expected: char) -> bool {
        match self.peek() {
            Some(c) if c == expected => {
                self.advance();
                true
            }
            _ => false,
        }
    }

    fn current(&mut self) -> usize {
        self.chars
            .peek()
            .map(|&(i, _)| i)
            .unwrap_or_else(|| self.source.len())
    }

    fn skip_whitespace(&mut self) {
        loop {
            match self.peek() {
                Some(' ') | Some('\r') | Some('\t') => {
                    self.advance();
                }
                Some('\n') => {
                    self.line += 1;
                    self.advance();
                }
                Some('/') => {
                    let pos = self.current();
                    if self.peek_next(pos) == Some('/') {
                        while self.peek() != Some('\n') {
                            self.advance();
                        }
                    } else {
                        return;
                    }
                }
                _ => {
                    return;
                }
            }
        }
    }

    fn content(&mut self) -> &'a str {
        &self.source[self.start..self.current()]
    }

    fn make_token(&mut self, ttype: TokenType) -> Token<'a> {
        Token::new(ttype, self.line, self.content())
    }

    fn is_digit(c: Option<char>) -> bool {
        if let Some(c) = c {
            c.is_ascii_digit()
        } else {
            false
        }
    }

    fn is_alpha(c: Option<char>) -> bool {
        if let Some(c) = c {
            c.is_ascii_alphabetic() || c == 'c'
        } else {
            false
        }
    }
}
