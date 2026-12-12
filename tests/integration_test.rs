use rust_eval::{
    InputKind, NavAction, RustEvalHelper, classify_input, compile_and_run, consts, create_editor,
    prelude::*, prepare_source,
};
use std::fs;
use std::io::Cursor;
use std::path::PathBuf;
use std::process::Stdio;

fn temp_eval_env() -> io::Result<(tempfile::TempDir, PathBuf, PathBuf)> {
    let dir = tempfile::tempdir()?;
    let code_file = dir.path().join("tmp.rs");
    let exec_file = dir
        .path()
        .join(if cfg!(windows) { "tmp.exe" } else { "tmp" });
    Ok((dir, code_file, exec_file))
}

macro_rules! simulate_stdin {
    ($input:expr) => {{
        let mut stdin_mock = Cursor::new($input.as_bytes());
        let mut buffer = String::new();
        stdin_mock.read_to_string(&mut buffer).unwrap();
        buffer.trim().to_string()
    }};
}

#[test]
fn test_simulate_stdin_variations() {
    assert_eq!(simulate_stdin!("hello world"), "hello world");
    assert_eq!(simulate_stdin!(""), "");
    assert_eq!(simulate_stdin!("   trimmed content   "), "trimmed content");
    assert_eq!(
        simulate_stdin!("first line\nsecond line\n"),
        "first line\nsecond line"
    );
}

#[test]
fn test_compile_and_run_success() -> io::Result<()> {
    let (dir, code_file, exec_file) = temp_eval_env()?;

    let code = format!(
        "{}\nfn main() {{\n    println!(\"Hello from integration test!\");\n}}\n{}",
        consts::HEADER,
        consts::FOOTER
    );
    fs::write(&code_file, code)?;

    let result = compile_and_run!(&code_file, dir.path(), &exec_file);
    assert!(
        result.is_ok(),
        "Expected code compilation and execution to succeed"
    );

    Ok(())
}

#[test]
fn test_compile_and_run_compilation_failure() -> io::Result<()> {
    let (dir, code_file, exec_file) = temp_eval_env()?;

    let invalid_code = format!(
        "{}\nfn main() {{\n    println!(\"Missing closing parenthesis\";\n}}\n{}",
        consts::HEADER,
        consts::FOOTER
    );
    fs::write(&code_file, invalid_code)?;

    let result = compile_and_run!(&code_file, dir.path(), &exec_file, Stdio::null());
    assert!(
        result.is_err(),
        "Expected compilation to fail for invalid syntax"
    );
    assert_eq!(result.unwrap_err().to_string(), "Compilation failed.");

    Ok(())
}

#[test]
fn test_compile_and_run_runtime_panic() -> io::Result<()> {
    let (dir, code_file, exec_file) = temp_eval_env()?;

    let panic_code = format!(
        "{}\nfn main() {{\n    panic!(\"Explicit runtime test panic!\");\n}}\n{}",
        consts::HEADER,
        consts::FOOTER
    );
    fs::write(&code_file, panic_code)?;

    let result = compile_and_run!(&code_file, dir.path(), &exec_file);
    assert!(
        result.is_err(),
        "Expected runtime execution to fail due to panic"
    );
    assert_eq!(
        result.unwrap_err().to_string(),
        "Program has exited with a non-zero status."
    );

    Ok(())
}

#[test]
fn test_compile_and_run_arithmetic_evaluation() -> io::Result<()> {
    let (dir, code_file, exec_file) = temp_eval_env()?;

    let arithmetic_code = format!(
        "{}\nfn main() {{\n    let a = 10;\n    let b = 20;\n    assert_eq!(a + b, 30);\n}}\n{}",
        consts::HEADER,
        consts::FOOTER
    );
    fs::write(&code_file, arithmetic_code)?;

    let result = compile_and_run!(&code_file, dir.path(), &exec_file);
    assert!(
        result.is_ok(),
        "Expected arithmetic expressions to evaluate successfully"
    );

    Ok(())
}

#[test]
fn test_default_editor_and_history() {
    let mut rl = DefaultEditor::new().expect("Failed to create DefaultEditor");
    let test_line = "let x = 42;";
    let added = rl.add_history_entry(test_line);
    assert!(added.is_ok(), "Failed to add history entry");

    let mut eval_rl = create_editor().expect("Failed to create EvalEditor");
    let added_eval = eval_rl.add_history_entry(test_line);
    assert!(
        added_eval.is_ok(),
        "Failed to add history entry to EvalEditor"
    );
}

#[test]
fn test_eval_helper_nav_action() {
    let helper = RustEvalHelper::new();
    assert_eq!(helper.get_nav_action(), NavAction::Enter);
    assert_eq!(helper.get_split_pos(), None);

    helper.set_nav_action(NavAction::PrevLine);
    assert_eq!(helper.get_nav_action(), NavAction::PrevLine);

    helper.set_nav_action(NavAction::NextLine);
    assert_eq!(helper.get_nav_action(), NavAction::NextLine);

    helper.set_nav_action(NavAction::Submit);
    assert_eq!(helper.get_nav_action(), NavAction::Submit);

    helper.set_split_pos(Some(7));
    assert_eq!(helper.get_split_pos(), Some(7));

    helper.set_split_pos(None);
    assert_eq!(helper.get_split_pos(), None);
}

#[test]
fn test_create_editor_with_enter_binding() {
    let editor = create_editor();
    assert!(
        editor.is_ok(),
        "Failed to create EvalEditor with Enter binding"
    );
    let rl = editor.unwrap();
    assert!(
        rl.helper().is_some(),
        "EvalEditor helper should be configured"
    );
}

#[test]
fn test_classify_input_has_main() {
    let cases = [
        "fn main() {}",
        "fn main () {}",
        "pub fn main() {}",
        "pub(crate) fn main() {}",
        "fn main() -> Result<(), Box<dyn std::error::Error>> { Ok(()) }",
        "pub(crate)fn main(){}",
        "#[allow(dead_code)]fn main(){}",
        "fn main()->(){}",
        r#"extern"C" fn main(){}"#,
        "fn r#main() {}",
        "#[allow(dead_code)]\nfn main() {}",
        "/// Entry point doc comment\nfn main() {}",
        "#![allow(unused)]\nfn main() {}",
        "\u{feff}fn main() {}",
        "fn helper() -> i32 { 42 }\nfn main() { let _ = helper(); }",
        "fn main() { let _ = helper(); }\nfn helper() -> i32 { 42 }",
        "fn main() { fn inner() {} inner(); }",
        "mod sub { pub fn run() {} }\nfn main() { sub::run(); }",
    ];

    for case in cases {
        assert_eq!(
            classify_input(case),
            InputKind::HasMain,
            "Expected HasMain for: {case:?}"
        );
    }
}

#[test]
fn test_classify_input_has_other_fn() {
    let cases = [
        "fn foo() {}",
        "fn foo () {}",
        "    fn indented(x: i32) -> i32 { x }",
        "pub fn bar() {}",
        "pub(crate) fn baz(a: usize) {}",
        "pub(super) fn qux() {}",
        "pub(in crate::a::b) fn scoped() {}",
        "const fn add(a: i32, b: i32) -> i32 { a + b }",
        "async fn fetch() {}",
        "unsafe fn danger() {}",
        "extern fn ffi_default() {}",
        r#"extern "C" fn ffi_c() {}"#,
        r#"extern "C-unwind" fn ffi_unwind() {}"#,
        r#"pub const unsafe extern "C" fn combo<T: Clone>(x: T) -> T { x }"#,
        "pub async unsafe fn combo_async<'a, T>(x: &'a T) {}",
        "fn generic<T>(x: T) -> T { x }",
        "fn nested_generic<T: Into<Vec<u8>>>(x: T) {}",
        "fn closure_bound<F: Fn(i32) -> i32>(f: F) {}",
        "fn spaced_generic <T, U> (x: T, y: U) {}",
        "fn with_where<T>(x: T) where T: Clone { let _ = x.clone(); }",
        "fn r#match() {}",
        "fn r#fn() {}",
        "pub(crate)fn foo(){}",
        r#"extern"C" fn foo(){}"#,
        r#"pub(crate)const unsafe extern"C" fn bar(){}"#,
        "#[inline]fn attr_no_space(){}",
        "fn compact_ret()->i32{42}",
        "fn compact_where<T>()where T:Copy{}",
        "#[inline]\nfn attr_fn() {}",
        "#![allow(dead_code)]\nfn inner_attr_fn() {}",
        "const X: i32 = 1;\nfn later_line() {}",
        "fn outer() { fn main() {} }",
        "fn one() {}\nfn two() {}",
    ];

    for case in cases {
        assert_eq!(
            classify_input(case),
            InputKind::HasOtherFn,
            "Expected HasOtherFn for: {case:?}"
        );
    }
}

#[test]
fn test_classify_input_snippet() {
    let cases = [
        // Bare statements and expressions
        "let x = 1 + 2;",
        "1 + 2",
        r#"println!("hello")"#,
        r#"println!("hello");"#,
        "if true { 1 } else { 2 }",
        "for i in 0..3 { println!(\"{i}\"); }",
        "{ let a = 1; a + 2 }",
        // Empty, whitespace, and comment-only inputs
        "",
        "   \n\t  ",
        "// fn main() {}",
        "/* fn foo() {} */",
        "/* outer /* fn main() {} */ */",
        // False positives inside strings, raw strings, and comments
        r#"println!("fn main() {{}}");"#,
        r#"let s = "pub fn bar() {}";"#,
        r###"let raw = r#"fn main() {}"#;"###,
        "let multi = \"hello\nfn foo() {}\nworld\";",
        "/*\nfn main() {}\n*/\nlet x = 1;",
        // Function pointer types and `fn`-prefixed identifiers
        "let f: fn(i32) -> i32 = |x| x;",
        "type Callback = fn(i32) -> i32;",
        "fn_helper();",
        "let fn_name = 42;",
        "let r#fn = 42;",
        "struct FnWrapper;",
        // Nested items inside mod / impl / trait / macro_rules! / extern blocks
        "mod inner { fn main() {} }",
        "mod inner { pub fn helper() -> i32 { 42 } }\nprintln!(\"{}\", inner::helper());",
        "struct S;\nimpl S { fn main() {} }",
        "struct S;\nimpl S { fn hi() {} }\nS::hi();",
        "trait T { fn main() {} }",
        "macro_rules! mk { () => { fn main() {} }; }",
        r#"extern "C" { fn abs(x: i32) -> i32; }"#,
        r#"unsafe extern "C" { fn abs(x: i32) -> i32; }"#,
        // Statements mixed with local helper functions
        "let x = 1;\nfn later_line() {}",
        "let x = 1;\nfn local_helper(n: i32) -> i32 { n + 1 }\nprintln!(\"{}\", local_helper(x));",
        // Inner and outer attributes on snippets
        "#![allow(unused)]\nlet x = 1;",
        "#[allow(unused_variables)]\nlet x = 1;",
        "#[derive(Debug)]\nstruct P { x: i32 }\nlet p = P { x: 1 };\nprintln!(\"{p:?}\");",
        // Non-function items only
        "use std::fmt;",
        "struct Foo { x: i32 }",
        "const N: usize = 4;",
    ];

    for case in cases {
        assert_eq!(
            classify_input(case),
            InputKind::Snippet,
            "Expected Snippet for: {case:?}"
        );
    }
}

#[test]
fn test_classify_input_invalid_syntax() {
    let cases = [
        "fn main() {",
        r#"println!("Missing closing parenthesis";"#,
        "fn main( { }",
        r#"println!("unclosed"#,
        "let x = ;",
        "struct Foo { x: }",
        "fn main() { let x = ; }",
        "fn 123() {}",
        "use std::io::;",
        "@@@",
        // `"C"fn` lexes as a string literal with an invalid suffix `fn` in Rust.
        r#"extern"C"fn main(){}"#,
        r#"extern"C"fn foo(){}"#,
    ];

    for case in cases {
        assert_eq!(
            classify_input(case),
            InputKind::InvalidSyntax,
            "Expected InvalidSyntax for: {case:?}"
        );
    }
}

#[test]
fn test_prepare_source_wrapping_and_rejection() {
    let has_main = "fn main() { println!(\"ok\"); }";
    let prepared_main = prepare_source(has_main).expect("HasMain should succeed");
    assert_eq!(
        prepared_main,
        format!("{}{has_main}{}", consts::HEADER, consts::FOOTER)
    );

    let has_other_fn = "fn helper() -> i32 { 42 }";
    let err = prepare_source(has_other_fn).expect_err("HasOtherFn should return an error");
    assert_eq!(err.to_string(), "No valid main function found.");

    let snippet = "let x = 1 + 2;";
    let prepared_snippet = prepare_source(snippet).expect("Snippet should succeed");
    assert_eq!(
        prepared_snippet,
        format!(
            "{}fn main() {{\n{snippet}\n}}{}",
            consts::HEADER,
            consts::FOOTER
        )
    );

    let invalid = "let x = ;";
    let prepared_invalid = prepare_source(invalid).expect("InvalidSyntax should wrap for rustc");
    assert_eq!(
        prepared_invalid,
        format!(
            "{}fn main() {{\n{invalid}\n}}{}",
            consts::HEADER,
            consts::FOOTER
        )
    );
}

#[test]
fn test_prepare_source_end_to_end_compile_and_run() -> io::Result<()> {
    let cases = [
        r#"fn r#main() { println!("raw main ok"); }"#,
        "struct Counter(i32);\nimpl Counter {\n    fn inc(&self) -> i32 { self.0 + 1 }\n}\nassert_eq!(Counter(41).inc(), 42);",
        "let x = 41;\nfn add_one(n: i32) -> i32 { n + 1 }\nassert_eq!(add_one(x), 42);",
    ];

    for input in cases {
        let (dir, code_file, exec_file) = temp_eval_env()?;
        let source = prepare_source(input)?;
        fs::write(&code_file, source)?;
        let result = compile_and_run!(&code_file, dir.path(), &exec_file);
        assert!(
            result.is_ok(),
            "Expected prepared source to compile and run for: {input:?}"
        );
    }

    let (dir, code_file, exec_file) = temp_eval_env()?;
    let invalid_source = prepare_source("let x = ;")?;
    fs::write(&code_file, invalid_source)?;
    let err = compile_and_run!(&code_file, dir.path(), &exec_file, Stdio::null())
        .expect_err("Expected rustc compilation failure for malformed statement");
    assert_eq!(err.to_string(), "Compilation failed.");

    Ok(())
}

#[test]
fn test_temp_dir_isolation_and_raii_cleanup() -> io::Result<()> {
    let (dir1, code_file1, exec_file1) = temp_eval_env()?;
    let (dir2, _code_file2, _exec_file2) = temp_eval_env()?;

    assert_ne!(dir1.path(), dir2.path());
    assert!(code_file1.starts_with(dir1.path()));
    assert!(exec_file1.starts_with(dir1.path()));

    let dir1_path = dir1.path().to_path_buf();
    fs::write(&code_file1, "fn main() {}")?;
    assert!(dir1_path.exists());
    assert!(code_file1.exists());

    drop(dir1);
    assert!(!dir1_path.exists());

    Ok(())
}
