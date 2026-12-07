use crate::value::Value;

#[derive(Debug, Clone)]
pub struct Chunk {
    pub code: Vec<u8>,
    pub lines: Vec<usize>,
    pub constants: Vec<Value>,
}

impl Chunk {
    pub fn new() -> Self {
        Self {
            code: Vec::new(),
            lines: Vec::new(),
            constants: Vec::new(),
        }
    }

    pub fn write(&mut self, byte: u8, line: usize) {
        self.code.push(byte);
        self.lines.push(line);
    }

    pub fn add_constant(&mut self, value: Value) -> usize {
        self.constants.push(value);

        self.constants.len() - 1
    }

    #[cfg(any(feature = "trace", feature = "dump"))]
    pub fn disassemble(&self, name: &str) {
        println!("== {name} ==");

        let mut offset = 0;
        while offset < self.code.len() {
            offset = self.disassemble_instruction(offset);
        }
    }

    #[cfg(any(feature = "trace", feature = "dump"))]
    pub fn disassemble_instruction(&self, offset: usize) -> usize {
        print!("{offset:04} ");
        if offset > 0 && self.lines[offset] == self.lines[offset - 1] {
            print!("   | ");
        } else {
            print!("{:4} ", self.lines[offset]);
        }

        let instruction: OpCode = self.code[offset].into();

        match instruction {
            OpCode::Constant => self.constant_instruction(instruction, offset),
            OpCode::Nil => self.simple_instruction(instruction, offset),
            OpCode::True => self.simple_instruction(instruction, offset),
            OpCode::False => self.simple_instruction(instruction, offset),
            OpCode::Equal => self.simple_instruction(instruction, offset),
            OpCode::Greater => self.simple_instruction(instruction, offset),
            OpCode::Less => self.simple_instruction(instruction, offset),
            OpCode::Add => self.simple_instruction(instruction, offset),
            OpCode::Subtract => self.simple_instruction(instruction, offset),
            OpCode::Multiply => self.simple_instruction(instruction, offset),
            OpCode::Divide => self.simple_instruction(instruction, offset),
            OpCode::Not => self.simple_instruction(instruction, offset),
            OpCode::Negate => self.simple_instruction(instruction, offset),
            OpCode::Return => self.simple_instruction(instruction, offset),
        }
    }

    #[cfg(any(feature = "trace", feature = "dump"))]
    fn constant_instruction(&self, code: OpCode, offset: usize) -> usize {
        let constant = self.code[offset + 1];
        println!(
            "{:<16} {constant:>4} '{}'",
            code.to_string(),
            self.constants[constant as usize]
        );

        offset + 2
    }

    #[cfg(any(feature = "trace", feature = "dump"))]
    fn simple_instruction(&self, instruction: OpCode, offset: usize) -> usize {
        println!("{instruction}");

        offset + 1
    }
}

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum OpCode {
    Constant,
    Nil,
    True,
    False,
    Equal,
    Greater,
    Less,
    Add,
    Subtract,
    Multiply,
    Divide,
    Not,
    Negate,
    Return,
}

impl From<u8> for OpCode {
    fn from(value: u8) -> Self {
        match value {
            0 => Self::Constant,
            1 => Self::Nil,
            2 => Self::True,
            3 => Self::False,
            4 => Self::Equal,
            5 => Self::Greater,
            6 => Self::Less,
            7 => Self::Add,
            8 => Self::Subtract,
            9 => Self::Multiply,
            10 => Self::Divide,
            11 => Self::Not,
            12 => Self::Negate,
            13 => Self::Return,
            _ => unreachable!(),
        }
    }
}

impl std::fmt::Display for OpCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Op_{self:?}")
    }
}
