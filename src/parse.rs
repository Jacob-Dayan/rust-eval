//! AST-based Rust input classification and source preparation.

use std::io;

use syn::parse::{ParseStream, Parser as _, discouraged::Speculative as _};

use crate::consts::{FOOTER, HEADER};

/// Classification of a Rust input buffer submitted to the REPL.
///
/// Determines whether the input already provides a crate entry point, defines
/// non-`main` functions that should be rejected, or should be wrapped in an
/// implicit `fn main() { ... }` before compiling with `rustc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputKind {
    /// A valid Rust file containing a top-level `fn main` (or `fn r#main`) item.
    HasMain,
    /// A valid Rust file containing at least one top-level `fn` item, none of which is `main`.
    HasOtherFn,
    /// Valid statements, expressions, or non-function items to wrap in an implicit `fn main`.
    Snippet,
    /// Input that failed to parse as either a Rust file or a function body.
    ///
    /// Forwarded wrapped in `fn main() { ... }` to `rustc` so the compiler emits
    /// full diagnostics with spans, colors, and fix suggestions.
    InvalidSyntax,
}

/// Classifies a Rust input string using `syn` AST parsing.
///
/// Strips an optional leading UTF-8 BOM (`\u{feff}`) and tokenizes `input` at most once.
/// First attempts to parse the stream as a complete [`syn::File`]:
///
/// - If any top-level item is a function named `main` (including raw `r#main`),
///   returns [`InputKind::HasMain`].
/// - If any top-level item is a function without `main`, returns
///   [`InputKind::HasOtherFn`].
/// - If the file contains only non-function items (e.g., `struct`, `use`, `mod`,
///   `impl`, `trait`, `const`, `macro_rules!`, or comments), returns [`InputKind::Snippet`].
///
/// When file-level parsing fails, falls back on the forked token stream to
/// optional inner attributes followed by [`syn::Block::parse_within`]:
///
/// - If parsing succeeds as statements/expressions, returns [`InputKind::Snippet`].
/// - Otherwise, returns [`InputKind::InvalidSyntax`].
///
/// # Examples
///
/// ```
/// use rust_eval::parse::{InputKind, classify_input};
///
/// assert_eq!(classify_input("fn main() { println!(\"hi\"); }"), InputKind::HasMain);
/// assert_eq!(classify_input("fn helper() -> i32 { 42 }"), InputKind::HasOtherFn);
/// assert_eq!(classify_input("let x = 1 + 2;"), InputKind::Snippet);
/// assert_eq!(classify_input("let x = ;"), InputKind::InvalidSyntax);
/// ```
#[must_use]
pub fn classify_input(input: &str) -> InputKind {
    let content = input.strip_prefix('\u{feff}').unwrap_or(input);
    parse_classified
        .parse_str(content)
        .unwrap_or(InputKind::InvalidSyntax)
}

fn parse_classified(input: ParseStream<'_>) -> syn::Result<InputKind> {
    let fork = input.fork();
    if let Ok(file) = fork.parse::<syn::File>() {
        input.advance_to(&fork);
        return Ok(classify_file(&file));
    }

    let _inner_attrs = input.call(syn::Attribute::parse_inner)?;
    let _stmts = input.call(syn::Block::parse_within)?;
    Ok(InputKind::Snippet)
}

fn classify_file(file: &syn::File) -> InputKind {
    let mut has_other_fn = false;
    for item in &file.items {
        if let syn::Item::Fn(item_fn) = item {
            if is_main_ident(&item_fn.sig.ident) {
                return InputKind::HasMain;
            }
            has_other_fn = true;
        }
    }

    if has_other_fn {
        InputKind::HasOtherFn
    } else {
        InputKind::Snippet
    }
}

fn is_main_ident(ident: &syn::Ident) -> bool {
    ident == "main" || ident == "r#main"
}

/// Validates `input` and wraps it with [`HEADER`], optional `fn main()`, and [`FOOTER`].
///
/// - [`InputKind::HasMain`] keeps `input` unwrapped between [`HEADER`] and [`FOOTER`].
/// - [`InputKind::Snippet`] and [`InputKind::InvalidSyntax`] wrap `input` inside
///   `fn main() {\n...\n}` so snippets execute and malformed statements receive
///   statement-context `rustc` diagnostics.
/// - [`InputKind::HasOtherFn`] is rejected with an error instead of silently wrapping
///   top-level function definitions without an entry point.
///
/// # Errors
///
/// Returns an [`io::Error`] with message `"No valid main function found."` when
/// [`classify_input`] returns [`InputKind::HasOtherFn`].
///
/// # Examples
///
/// ```
/// use rust_eval::parse::prepare_source;
///
/// let wrapped = prepare_source("println!(\"hello\");").unwrap();
/// assert!(wrapped.contains("fn main() {\nprintln!(\"hello\");\n}"));
///
/// let err = prepare_source("fn helper() {}").unwrap_err();
/// assert_eq!(err.to_string(), "No valid main function found.");
/// ```
pub fn prepare_source(input: &str) -> io::Result<String> {
    match classify_input(input) {
        InputKind::HasMain => Ok(format!("{HEADER}{input}{FOOTER}")),
        InputKind::HasOtherFn => crate::new_io_error!("No valid main function found."),
        InputKind::Snippet | InputKind::InvalidSyntax => {
            Ok(format!("{HEADER}fn main() {{\n{input}\n}}{FOOTER}"))
        }
    }
}
