use rs_eval::prelude::*;
use rs_eval::*;
use rust_eval as rs_eval;
use std::{fs, process::ExitCode};

pub fn main() -> ExitCode {
    let mut rl = match create_editor() {
        Ok(rl) => rl,
        Err(e) => {
            eprintln!("Failed to initialize line editor: {e}");
            return ExitCode::FAILURE;
        }
    };

    println!(
        "To enter, stream EOF (ctrl+D on Unix, ctrl+Z on Windows)\nTo exit, press Ctrl+C or type `exit`.\n"
    );

    loop {
        match run(&mut rl) {
            Ok(true) => return ExitCode::SUCCESS,
            Ok(false) => print!("\n\n"),
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        }
    }
}

/// Reads code from stdin, validates and wraps it via [`prepare_source`], and runs it with `rustc`.
///
/// Returns `Ok(true)` on exit signals, or `Ok(false)` to continue the REPL loop.
/// Inputs that define top-level functions without a `main` entry point
/// ([`InputKind::HasOtherFn`]) are rejected with an error instead of being wrapped.
pub fn run(rl: &mut EvalEditor) -> io::Result<bool> {
    let Some(input) = read_input(rl)? else {
        return Ok(true);
    };

    if input.trim().is_empty() {
        return Ok(false);
    }

    let source = prepare_source(&input)?;

    let dir = tempfile::tempdir()?;
    let code_file = dir.path().join("tmp.rs");
    let exec_file = dir
        .path()
        .join(if cfg!(windows) { "tmp.exe" } else { "tmp" });

    fs::write(&code_file, source)?;

    print!("\n\n");
    compile_and_run!(&code_file, dir.path(), &exec_file)?;

    Ok(false)
}
