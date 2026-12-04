#[derive(Debug, Clone, Copy)]
pub struct Error {
    pub message: &'static str,
    pub raw: char,
    pub line: usize,
}

impl Error {
    pub fn new(message: &'static str, raw: char, line: usize) -> Self {
        Self { message, raw, line }
    }
}
