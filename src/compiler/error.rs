use crate::scanner;

#[derive(Debug, Clone, Copy)]
pub enum Error {
    Scanner(scanner::Error),
    SelfError,
}
