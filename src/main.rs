use rs_eval::prelude::*;
use rs_eval::{consts::*, *};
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

/// Reads code from stdin, auto-wraps in `fn main` if omitted, and runs it via `rustc`.
///
/// Returns `Ok(true)` on exit signals, or `Ok(false)` to continue the REPL loop.
/// If no `fn main` is detected by [`MAIN_RE`], [`FN_RE`] is used to reject inputs
/// that define other functions instead of wrapping them in an implicit `main`.
pub fn run(rl: &mut EvalEditor) -> io::Result<bool> {
    let Some(mut input) = read_input(rl)? else {
        return Ok(true);
    };

    if input.trim().is_empty() {
        return Ok(false);
    }

    if !MAIN_RE.is_match(&input) {
        if FN_RE.is_match(&input) {
            return new_io_error!("No valid main function found.");
        }
        input = format!("fn main() {{\n{input}\n}}");
    }

    let dir = tempfile::tempdir()?;
    let code_file = dir.path().join("tmp.rs");
    let exec_file = dir.path().join(if cfg!(windows) { "tmp.exe" } else { "tmp" });

    fs::write(&code_file, format!("{HEADER}{input}{FOOTER}"))?;

    print!("\n\n");
    compile_and_run!(&code_file, dir.path(), &exec_file)?;

    Ok(false)
}
