# 🦀 **Rust Eval**

**`Rust_eval`** (binary: `rs-eval`) is a lightweight Rust CLI tool that reads Rust source code interactively from standard input (`stdin`), validates it, compiles it using standalone `rustc`, and executes it on the fly in an `Eval`-style workflow.

---

## Features

* **Interactive Multi-Line Editing:** Write and edit multi-line Rust code with seamless cursor navigation. Pressing **Left (`←`)** or **Backspace** at the start of a line moves up to the previous line, and pressing **Right (`→`)** at the end of a line moves down to the next line. You can also use **Up (`↑`)** and **Down (`↓`)** to move vertically between lines and edit any line in place.
* **Input Streaming & Built-In REPL Commands:** Type code naturally line-by-line with `Enter` (splitting lines mid-text or inserting new lines). Press `Ctrl+D` (Unix/macOS) or `Ctrl+Z` (Windows) to submit code for evaluation, type `clear` to clear the terminal, or use `exit` / `quit` or `Ctrl+C` to exit.
* **AST Validation & Implicit `main` Wrapping:** Parses input with `syn` (`classify_input` / `prepare_source` producing `InputKind`) to detect top-level `fn main` (including `r#main`) and other top-level function definitions while ignoring strings, comments, function pointer types, and nested functions inside `mod`/`impl`/`trait`/blocks. Snippets and non-function items are automatically wrapped inside an implicit `fn main() { ... }`, malformed inputs are forwarded wrapped to `rustc` so full compiler diagnostics are preserved, and files defining other top-level functions without `main` return an error.
* **Standalone `rustc` Compilation:** Compiles snippets directly with `rustc`, so only the Rust standard library (`std`) is available (no external Cargo crates or dependencies).
* **Cross-Platform Support:** Automatically handles execution targets and temp paths for Unix (`Linux`/`macOS`) and `Windows` (`.exe`).
* **Per-Run Isolated Build Environment:** Creates a fresh `tempfile::TempDir` for each evaluation run so source generation and compilation never collide, relying on `tempfile::TempDir`'s `Drop` (RAII) implementation for automatic cleanup on return or error.
* **Direct Terminal I/O:** `compile_and_run!` inherits `stdin`, `stdout`, and `stderr` directly for both `rustc` diagnostics and the compiled program, and prints an error message if compilation fails or the program exits with a non-zero status.

---

### How It Works

1. **Input Reading:** Displays a `>>> ` prompt (and `... ` for continuation lines) and accepts multi-line code until `Ctrl+D` (Unix/macOS) or `Ctrl+Z` (Windows) is pressed. You can navigate left/right/up/down to edit any line before submitting, or use built-in commands (`clear`, `exit`/`quit`, `Ctrl+C`).
2. **Validation & Wrapping:** Parses the input AST once via `classify_input` / `prepare_source` (`InputKind`). If a top-level `fn main` exists (`InputKind::HasMain`), it uses the input as-is. If top-level functions are defined without `main` (`InputKind::HasOtherFn`), it returns an error. Otherwise (`InputKind::Snippet` or `InputKind::InvalidSyntax`), it wraps the input inside `fn main() { ... }` so snippets run and invalid syntax produces full `rustc` diagnostics.
3. **Source Preparation:** Creates a fresh `tempfile::TempDir` for the run and writes `tmp.rs`, wrapped with auto-generated header and footer comments.
4. **Compilation & Execution:** Invokes standalone `rustc` (standard library only, no external Cargo crates) to compile `tmp.rs` into the temporary directory. On successful compilation, executes the generated binary (`tmp` or `tmp.exe`) with `stdin`, `stdout`, and `stderr` inherited directly from the terminal. On compilation failure or a non-zero exit status, prints an error message.
5. **Cleanup:** Automatically removes the temporary workspace via RAII when `tempfile::TempDir` is dropped on return or error.

---

## Getting Started

### Prerequisites

* **Rust** toolchain installed with `rustc` available in your system `PATH`.
* Note: `rs-eval` invokes standalone `rustc` rather than `cargo`, so snippets can only use the Rust standard library (`std`) and cannot import external Cargo crates.

### Running locally

1. Clone the repository:
   ```bash
   git clone https://github.com/Jacob-Dayan/rust-eval.git
   cd rust-eval
   ```

2. Run using `cargo`:
   ```bash
   cargo run
   ```

---

## Example Usage

Upon starting the binary:

```text
To enter, stream EOF (ctrl+D on Unix, ctrl+Z on Windows)
To exit, press Ctrl+C or type `exit`.

>>> fn main() {
...     let numbers = vec![1, 2, 3, 4, 5];
...     let sum: i32 = numbers.iter().sum();
...     println!("The sum is: {sum}");
... }
```

Press `Ctrl+D` (or `Ctrl+Z` on Windows) to trigger evaluation:

```text
The sum is: 15
```

And if you just want to run a simple code snippet, you don't even have to write a `main` function:

```text
To enter, stream EOF (ctrl+D on Unix, ctrl+Z on Windows)
To exit, press Ctrl+C or type `exit`.

>>> let numbers = vec![1, 2, 3, 4, 5];
... let sum: i32 = numbers.iter().sum();
... println!("The sum is: {}", sum);
```

### REPL Commands & Shortcuts

| Input / Shortcut | Action |
| :--- | :--- |
| `Ctrl+D` (Unix/macOS) / `Ctrl+Z` (Windows) | Submit the current code buffer for compilation and execution (or exit on an empty buffer) |
| `Ctrl+C` | Exit the REPL immediately |
| `exit` or `quit` | Exit the REPL (case-insensitive, when entered on a single line) |
| `clear` | Clear the terminal screen and reset the prompt (case-insensitive, when entered on a single line) |
| `Enter` | Insert a new line or split the current line at the cursor |
| `←` / `Backspace` (at column 0), `→` (at line end), `↑` / `↓` | Navigate across lines in the multi-line buffer |

---

## Project Structure

```text
.
├── src/
│   ├── lib.rs              # Exported macros, helpers, and REPL input handling
│   ├── consts.rs           # Prompt/color constants and Header & Footer wrappers
│   ├── parse.rs            # `syn`-based AST input classification (`InputKind`) and wrapping
│   ├── prelude.rs          # Re-exports of common rustyline and I/O types
│   └── main.rs             # CLI entry point, validation, temp workspace lifecycle, and execution
├── tests/
│   └── integration_test.rs # Integration tests for compilation, macros, editor, and AST parser
├── install/
│   ├── install-unix.sh       # Release build & install script for Unix/macOS
│   ├── install-system.ps1    # System-wide release build & install script for Windows
│   └── install-user.ps1      # Per-user release build & install script for Windows
└── Cargo.toml
```

---

## License

This project is licensed under the MIT License.

---
## Development Progress
Even though `rust-eval`'s version is past-1.0, it's behavior is expected to be changed and development speed is slow. Do not treat it as a production-ready, stable tool.
