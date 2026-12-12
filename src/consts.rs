/// ANSI escape code for the purple prompt color.
pub const PURPLE: &str = "\x1b[35m";

/// ANSI escape code that resets terminal text styling.
pub const RESET: &str = "\x1b[0m";

/// Primary prompt displayed on the first line of REPL input.
pub const PROMPT_MAIN: &str = "\x1b[35m>>> \x1b[0m";

/// Continuation prompt displayed on subsequent lines of REPL input.
pub const PROMPT_CONT: &str = "\x1b[35m... \x1b[0m";

/// Banner comment prepended to generated temporary Rust source files.
pub const HEADER: &str = "\
// Auto-generated temporary source file created by rs-eval.
// Normally removed automatically after evaluation; safe to delete if left behind.
// ===============================================================================
// CODE:
";

/// Banner comment appended to generated temporary Rust source files.
pub const FOOTER: &str =
    "\n// ===============================================================================\n// END";
