use crate::chunk::{Chunk, OpCode};
use crate::compiler::{self, Compiler};
use crate::value::Value;

const STACK_MAX: usize = 256;

struct Stack {
    stack: [Value; STACK_MAX],
    top: usize,
}

impl Stack {
    fn new() -> Self {
        Self {
            stack: [0.0; STACK_MAX],
            top: 0,
        }
    }

    fn push(&mut self, value: Value) {
        self.stack[self.top] = value;
        self.top += 1;
    }

    fn pop(&mut self) -> Value {
        self.top -= 1;
        self.stack[self.top]
    }
}

pub struct Vm {
    stack: Stack,
    chunk: Chunk,
    ip: usize,
}

impl Vm {
    pub fn new() -> Self {
        Self {
            stack: Stack::new(),
            chunk: Chunk::new(),
            ip: 0,
        }
    }

    pub fn interpret(&mut self, source: &str) -> Result<(), Error> {
        let mut chunk = Chunk::new();
        let compiler = Compiler::new(source, &mut chunk);
        compiler.compile().map_err(Error::Compile)?;

        self.chunk = chunk;

        self.run()
    }

    fn run(&mut self) -> Result<(), Error> {
        macro_rules! binary_op {
            ($op:tt) => {{
                let b: f64 = self.stack.pop();
                let a: f64 = self.stack.pop();
                self.stack.push(a $op b);
         } };
        }

        loop {
            #[cfg(feature = "trace")]
            {
                print!("          ");
                for index in 0..self.stack.top {
                    print!("[ {} ]", self.stack.stack[index]);
                }
                println!();
                self.chunk.disassemble_instruction(self.ip);
            }

            let instruction: OpCode = self.read_byte().into();
            match instruction {
                OpCode::Constant => {
                    let value = self.read_constant();
                    self.stack.push(value);
                }
                OpCode::Add => binary_op!(+),
                OpCode::Subtract => binary_op!(-),
                OpCode::Multiply => binary_op!(*),
                OpCode::Divide => binary_op!(/),
                OpCode::Negate => {
                    let value = self.stack.pop();
                    self.stack.push(-value);
                }
                OpCode::Return => {
                    println!("{:.6}", self.stack.pop());
                    return Ok(());
                }
            }
        }
    }

    fn read_byte(&mut self) -> u8 {
        let byte = self.chunk.code[self.ip];
        self.ip += 1;

        byte
    }

    fn read_constant(&mut self) -> Value {
        let index = self.read_byte();

        self.chunk.constants[index as usize]
    }
}

#[derive(Debug)]
pub enum Error {
    Compile(compiler::Error),
    Runtime,
}
