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
            OpCode::GetLocal => self.byte_instruction(instruction, offset),
            OpCode::SetLocal => self.byte_instruction(instruction, offset),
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

    #[cfg(any(feature = "trace", feature = "dump"))]
    fn byte_instruction(&self, code: OpCode, offset: usize) -> usize {
        println!("{:<16} {:>4}", code.to_string(), self.code[offset + 1]);

        offset + 2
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
    GetLocal,
    SetLocal,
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
            5 => Self::GetLocal,
            6 => Self::SetLocal,
            7 => Self::GetGlobal,
            8 => Self::DefineGlobal,
            9 => Self::SetGlobal,
            10 => Self::Equal,
            11 => Self::Greater,
            12 => Self::Less,
            13 => Self::Add,
            14 => Self::Subtract,
            15 => Self::Multiply,
            16 => Self::Divide,
            17 => Self::Not,
            18 => Self::Negate,
            19 => Self::Print,
            20 => Self::Return,
            _ => unreachable!(),
        }
    }
}

impl std::fmt::Display for OpCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Op_{self:?}")
    }
}
