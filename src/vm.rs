use std::collections::HashMap;

use crate::chunk::{Chunk, OpCode};
use crate::compiler::Compiler;
use crate::value::Value;

pub struct Vm {
    stack: Vec<Value>,
    chunk: Chunk,
    ip: usize,
    globals: HashMap<String, Value>,
}

impl Vm {
    pub fn new() -> Self {
        Self {
            stack: Vec::new(),
            chunk: Chunk::new(),
            ip: 0,
            globals: HashMap::new(),
        }
    }

    pub fn interpret(&mut self, source: &str) -> Result<(), Error> {
        let mut chunk = Chunk::new();
        let compiler = Compiler::new(source, &mut chunk);
        compiler.compile().map_err(|_| Error::Compile)?;

        self.chunk = chunk;
        self.ip = 0;

        self.run()
    }

    fn run(&mut self) -> Result<(), Error> {
        macro_rules! binary_op {
            ($value:path, $op:tt) => {{
                match (self.peek(0), self.peek(1)) {
                    (&Value::Number(b), &Value::Number(a)) => {
                        self.pop()?;
                        self.pop()?;
                        self.push($value(a $op b));
                    },
                    _ => {
                        return Err(self.runtime_error("Operands must be numbers."));
                    }
                }
            }};
        }

        loop {
            #[cfg(feature = "trace")]
            {
                print!("          ");
                for index in 0..self.stack.len() {
                    print!("[ {} ]", self.stack[index]);
                }
                println!();
                self.chunk.disassemble_instruction(self.ip);
            }

            let instruction: OpCode = self.read_byte().into();
            match instruction {
                OpCode::Constant => {
                    let value = self.read_constant().clone();
                    self.push(value);
                }
                OpCode::Nil => self.push(Value::Nil),
                OpCode::True => self.push(Value::Bool(true)),
                OpCode::False => self.push(Value::Bool(false)),
                OpCode::Pop => {
                    self.pop()?;
                }
                OpCode::GetLocal => {
                    let slot = self.read_byte() as usize;
                    self.push(self.stack[slot].clone());
                }
                OpCode::SetLocal => {
                    let slot = self.read_byte() as usize;
                    self.stack[slot] = self.peek(0).clone();
                }
                OpCode::GetGlobal => {
                    if let Value::String(name) = self.read_constant().clone() {
                        // todo: avoid cloning
                        if let Some(value) = self.globals.get(&name) {
                            self.push(value.clone());
                        } else {
                            return Err(
                                self.runtime_error(&format!("Undefined variable '{name}'."))
                            );
                        }
                    } else {
                        unreachable!("Variable identifier is not a string.")
                    }
                }
                OpCode::DefineGlobal => {
                    let name = self.read_constant().clone();
                    if let Value::String(name) = name {
                        let value = self.pop()?;
                        self.globals.insert(name, value);
                    } else {
                        unreachable!("Variable identifier is not a string.")
                    }
                }
                OpCode::SetGlobal => {
                    let name = self.read_constant().clone();
                    if let Value::String(name) = name {
                        if self.globals.contains_key(&name) {
                            self.globals.insert(name, self.peek(0).clone());
                        } else {
                            return Err(self.runtime_error(&format!("Undefined variable '{name}'")));
                        }
                    } else {
                        unreachable!("Variable identifier is not a string.")
                    }
                }
                OpCode::Equal => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    self.push(Value::Bool(Value::equals(a, b)))
                }
                OpCode::Greater => binary_op!(Value::Bool, >),
                OpCode::Less => binary_op!(Value::Bool, <),
                OpCode::Add => match (self.peek(0), self.peek(1)) {
                    (&Value::Number(b), &Value::Number(a)) => {
                        self.pop()?;
                        self.pop()?;
                        self.push(Value::Number(a + b));
                    }
                    (Value::String(a), Value::String(b)) => {
                        let mut concatenated = String::with_capacity(a.len() + b.len());
                        concatenated.push_str(b);
                        concatenated.push_str(a);

                        self.pop()?;
                        self.pop()?;
                        self.push(Value::String(concatenated))
                    }
                    _ => {
                        return Err(
                            self.runtime_error("Operands must be two numbers or two strings.")
                        );
                    }
                },
                OpCode::Subtract => binary_op!(Value::Number, -),
                OpCode::Multiply => binary_op!(Value::Number, *),
                OpCode::Divide => binary_op!(Value::Number, /),
                OpCode::Not => {
                    let v = self.pop()?;
                    self.push(Value::Bool(Value::is_falsey(v)))
                }
                OpCode::Negate => {
                    if let &Value::Number(num) = self.peek(0) {
                        self.pop()?;
                        self.push(Value::Number(-num));
                    } else {
                        return Err(self.runtime_error("Operand must be a number."));
                    }
                }
                OpCode::Print => {
                    println!("{:.6}", self.pop()?);
                }
                OpCode::Return => {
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

    fn read_constant(&mut self) -> &Value {
        let index = self.read_byte();

        &self.chunk.constants[index as usize]
    }

    fn peek(&self, distance: usize) -> &Value {
        &self.stack[self.stack.len() - 1 - distance]
    }

    fn pop(&mut self) -> Result<Value, Error> {
        self.stack
            .pop()
            .ok_or_else(|| self.runtime_error("Stack is empty!"))
    }

    fn push(&mut self, value: Value) {
        self.stack.push(value)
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
    // Compile(compiler::Error),
    Compile,
    Runtime,
}
