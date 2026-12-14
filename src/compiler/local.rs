use crate::scanner::Token;

#[derive(Debug)]
pub struct Local<'a> {
    pub name: Token<'a>,
    pub depth: usize,
    pub initialized: bool,
}

impl<'a> Local<'a> {
    pub fn new(name: Token<'a>, depth: usize) -> Self {
        Self {
            name,
            depth,
            initialized: false,
        }
    }

    pub fn initialize(&mut self) {
        self.initialized = true;
    }
}
