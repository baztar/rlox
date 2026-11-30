use crate::chunk::{Chunk, OpCode};
use crate::vm::Vm;

mod chunk;
mod value;
mod vm;

fn main() {
    let mut vm = Vm::new();

    let mut chunk = Chunk::new();

    let constant = chunk.add_constant(1.2);
    chunk.write(OpCode::Constant as u8, 123);
    chunk.write(constant, 123);

    let constant = chunk.add_constant(3.4);
    chunk.write(OpCode::Constant as u8, 123);
    chunk.write(constant, 123);

    chunk.write(OpCode::Add as u8, 123);

    let constant = chunk.add_constant(5.6);
    chunk.write(OpCode::Constant as u8, 123);
    chunk.write(constant, 123);

    chunk.write(OpCode::Divide as u8, 123);
    chunk.write(OpCode::Negate as u8, 123);

    chunk.write(OpCode::Return as u8, 123);

    chunk.disassemble("test chunk");
    vm.interpret(chunk.clone()).unwrap();

    vm.free();
}
