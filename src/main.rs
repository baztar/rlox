use std::env;
use std::ffi::OsString;
use std::io::Write;
use std::process::ExitCode;

use crate::vm::Vm;

mod chunk;
mod compiler;
mod scanner;
mod value;
mod vm;

fn main() -> Result<(), ExitCode> {
    let mut vm = Vm::new();

    let args: Vec<_> = env::args_os().skip(1).collect();

    if args.is_empty() {
        repl(&mut vm)?;
    } else if args.len() == 1 {
        run_file(&mut vm, &args[0])?;
    } else {
        eprintln!("Usage: rlox [script]");
        return Err(ExitCode::from(64));
    }

    Ok(())
}

fn repl(vm: &mut Vm) -> Result<(), ExitCode> {
    loop {
        let mut line = String::new();
        print!("> ");
        std::io::stdout().flush().unwrap();
        std::io::stdin().read_line(&mut line).unwrap();
        if line.trim().is_empty() {
            break Ok(());
        }
        _ = vm.interpret(&line);
    }
}

fn run_file(vm: &mut Vm, path: &OsString) -> Result<(), ExitCode> {
    let content = std::fs::read_to_string(path).map_err(|_| {
        eprintln!("Should have been able to read the file");
        ExitCode::from(64)
    })?;
    vm.interpret(&content).map_err(|_| ExitCode::from(70))?;

    Ok(())
}
