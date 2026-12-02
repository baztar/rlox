#[derive(Debug)]
pub struct Token<'a> {
    pub ttype: TokenType,
    pub lexeme: Option<&'a str>,
    pub line: usize,
}

impl<'a> Token<'a> {
    pub fn new(ttype: TokenType, lexeme: Option<&'a str>, line: usize) -> Self {
        Self {
            ttype,
            lexeme,
            line,
        }
    }

    pub fn error(message: &'a str, line: usize) -> Self {
        Self {
            ttype: TokenType::Error,
            lexeme: Some(message),
            line,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenType {
    // Single-character tokens.
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Dot,
    Minus,
    Plus,
    Semicolon,
    Slash,
    Star,

    // One or two character tokens.
    Bang,
    BangEqual,
    Equal,
    EqualEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,

    // Literals.
    Identifier,
    String,
    Number,

    // Keywords.
    And,
    Class,
    Else,
    False,
    For,
    Fun,
    If,
    Nil,
    Or,
    Print,
    Return,
    Super,
    This,
    True,
    Var,
    While,

    Error,
    Eof,
}
