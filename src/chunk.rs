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
            OpCode::Pop => self.simple_instruction(instruction, offset),
            OpCode::GetGlobal => self.constant_instruction(instruction, offset),
            OpCode::DefineGlobal => self.constant_instruction(instruction, offset),
            OpCode::SetGlobal => self.constant_instruction(instruction, offset),
            OpCode::Equal => self.simple_instruction(instruction, offset),
            OpCode::Greater => self.simple_instruction(instruction, offset),
            OpCode::Less => self.simple_instruction(instruction, offset),
            OpCode::Add => self.simple_instruction(instruction, offset),
            OpCode::Subtract => self.simple_instruction(instruction, offset),
            OpCode::Multiply => self.simple_instruction(instruction, offset),
            OpCode::Divide => self.simple_instruction(instruction, offset),
            OpCode::Not => self.simple_instruction(instruction, offset),
            OpCode::Negate => self.simple_instruction(instruction, offset),
            OpCode::Print => self.simple_instruction(instruction, offset),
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
    Pop,
    GetGlobal,
    DefineGlobal,
    SetGlobal,
    Equal,
    Greater,
    Less,
    Add,
    Subtract,
    Multiply,
    Divide,
    Not,
    Negate,
    Print,
    Return,
}

impl From<u8> for OpCode {
    fn from(value: u8) -> Self {
        match value {
            0 => Self::Constant,
            1 => Self::Nil,
            2 => Self::True,
            3 => Self::False,
            4 => Self::Pop,
            5 => Self::GetGlobal,
            6 => Self::DefineGlobal,
            7 => Self::SetGlobal,
            8 => Self::Equal,
            9 => Self::Greater,
            10 => Self::Less,
            11 => Self::Add,
            12 => Self::Subtract,
            13 => Self::Multiply,
            14 => Self::Divide,
            15 => Self::Not,
            16 => Self::Negate,
            17 => Self::Print,
            18 => Self::Return,
            _ => unreachable!(),
        }
    }
}

impl std::fmt::Display for OpCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Op_{self:?}")
    }
}
