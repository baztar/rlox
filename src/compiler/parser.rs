use crate::compiler::Compiler;
use crate::scanner::{Token, TokenType};

pub struct Parser<'a> {
    pub current: Token<'a>,
    pub previous: Token<'a>,
}

impl<'a> Parser<'a> {
    pub fn get_rule(&self, ttype: TokenType) -> ParseRule {
        RULES[ttype as usize]
    }
}

pub type ParseFn = fn(&mut Compiler);

#[derive(Debug, Clone, Copy)]
pub struct ParseRule {
    pub prefix: Option<ParseFn>,
    pub infix: Option<ParseFn>,
    pub precedence: Precedence,
}

impl ParseRule {
    pub const fn prefix(prefix: ParseFn, precedence: Precedence) -> Self {
        Self {
            prefix: Some(prefix),
            infix: None,
            precedence,
        }
    }

    pub const fn infix(infix: ParseFn, precedence: Precedence) -> Self {
        Self {
            prefix: None,
            infix: Some(infix),
            precedence,
        }
    }

    pub const fn both(prefix: ParseFn, infix: ParseFn, precedence: Precedence) -> Self {
        Self {
            prefix: Some(prefix),
            infix: Some(infix),
            precedence,
        }
    }

    pub const fn neither() -> Self {
        Self {
            prefix: None,
            infix: None,
            precedence: Precedence::None,
        }
    }
}

const RULES: [ParseRule; 40] = [
    ParseRule::prefix(|compiler| compiler.grouping(), Precedence::None), //left paren
    ParseRule::neither(),                                                //right paren
    ParseRule::neither(),                                                //left brace
    ParseRule::neither(),                                                //right brace
    ParseRule::neither(),                                                // comma
    ParseRule::neither(),                                                // dot
    ParseRule::both(
        |compiler| compiler.unary(),
        |compiler| compiler.binary(),
        Precedence::Term,
    ), // minus
    ParseRule::infix(|compiler| compiler.binary(), Precedence::Term),    //plus
    ParseRule::neither(),                                                //semicolon
    ParseRule::infix(|compiler| compiler.binary(), Precedence::Factor),  //slash
    ParseRule::infix(|compiler| compiler.binary(), Precedence::Factor),  //star
    ParseRule::neither(),                                                // bang
    ParseRule::neither(),                                                //bang equal
    ParseRule::neither(),                                                //equal
    ParseRule::neither(),                                                //equal equal
    ParseRule::neither(),                                                // greater
    ParseRule::neither(),                                                //greater equal
    ParseRule::neither(),                                                //less
    ParseRule::neither(),                                                //less equal
    ParseRule::neither(),                                                //identifier
    ParseRule::neither(),                                                //string
    ParseRule::prefix(|compiler| compiler.number(), Precedence::None),   // number
    ParseRule::neither(),                                                // and
    ParseRule::neither(),                                                // class
    ParseRule::neither(),                                                // else
    ParseRule::neither(),                                                // false
    ParseRule::neither(),                                                // for
    ParseRule::neither(),                                                // fun
    ParseRule::neither(),                                                // if
    ParseRule::neither(),                                                // nil
    ParseRule::neither(),                                                // or
    ParseRule::neither(),                                                // print
    ParseRule::neither(),                                                // return
    ParseRule::neither(),                                                // super
    ParseRule::neither(),                                                // this
    ParseRule::neither(),                                                // true
    ParseRule::neither(),                                                // var
    ParseRule::neither(),                                                // while
    ParseRule::neither(),                                                // error
    ParseRule::neither(),                                                // eof
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(usize)]
pub enum Precedence {
    None,
    Assignment, // =
    Or,         // or
    And,        // and
    Equality,   // == !=
    Comparison, // < > <= >=
    Term,       // + -
    Factor,     // * /
    Unary,      // ! -
    Call,       // . ()
    Primary,
}

impl Precedence {
    pub fn next(&self) -> Self {
        match self {
            Self::None => Self::Assignment,
            Self::Assignment => Self::Or,
            Self::Or => Self::And,
            Self::And => Self::Equality,
            Self::Equality => Self::Comparison,
            Self::Comparison => Self::Term,
            Self::Term => Self::Factor,
            Self::Factor => Self::Unary,
            Self::Unary => Self::Call,
            Self::Call => Self::Primary,
            Self::Primary => Self::None,
        }
    }
}
