use crate::chunk::{Chunk, OpCode};
use crate::compiler::{self, Compiler};
use crate::value::Value;

const STACK_MAX: usize = 256;

struct Stack {
    inner: [Value; STACK_MAX],
    top: usize,
}

impl Stack {
    fn new() -> Self {
        Self {
            inner: [Value::Nil; STACK_MAX],
            top: 0,
        }
    }

    fn push(&mut self, value: Value) {
        self.inner[self.top] = value;
        self.top += 1;
    }

    fn pop(&mut self) -> Value {
        self.top -= 1;
        self.inner[self.top]
    }

    fn peek(&self, distance: usize) -> Value {
        self.inner[self.top - 1 - distance]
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
        self.ip = 0;

        self.run()
    }

    fn run(&mut self) -> Result<(), Error> {
        macro_rules! binary_op {
            ($value:path, $op:tt) => {{
                if let Value::Number(b) = self.stack.peek(0) && let Value::Number(a) = self.stack.peek(1) {
                    self.stack.pop();
                    self.stack.pop();
                    self.stack.push($value(a $op b));
                } else {
                    return Err(self.runtime_error("Operands must be numbers."));
                }
            }};
        }

        loop {
            #[cfg(feature = "trace")]
            {
                print!("          ");
                for index in 0..self.stack.top {
                    print!("[ {} ]", self.stack.inner[index]);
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
                OpCode::Nil => self.stack.push(Value::Nil),
                OpCode::True => self.stack.push(Value::Bool(true)),
                OpCode::False => self.stack.push(Value::Bool(false)),
                OpCode::Equal => {
                    let b = self.stack.pop();
                    let a = self.stack.pop();
                    self.stack.push(Value::Bool(Value::equals(a, b)))
                }
                OpCode::Greater => binary_op!(Value::Bool, >),
                OpCode::Less => binary_op!(Value::Bool, <),
                OpCode::Add => binary_op!(Value::Number, +),
                OpCode::Subtract => binary_op!(Value::Number, -),
                OpCode::Multiply => binary_op!(Value::Number, *),
                OpCode::Divide => binary_op!(Value::Number, /),
                OpCode::Not => {
                    let v = self.stack.pop();
                    self.stack.push(Value::Bool(Value::is_falsey(v)))
                }
                OpCode::Negate => {
                    if let Value::Number(num) = self.stack.peek(0) {
                        self.stack.pop();
                        self.stack.push(Value::Number(-num));
                    } else {
                        return Err(self.runtime_error("Operand must be a number."));
                    }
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

    fn runtime_error(&mut self, message: &str) -> Error {
        let line = self.chunk.lines[self.ip - 1];
        eprintln!("{message}");
        eprintln!("[line {line}] in script");

        Error::Runtime
    }
}

#[derive(Debug)]
pub enum Error {
    Compile(compiler::Error),
    Runtime,
}
