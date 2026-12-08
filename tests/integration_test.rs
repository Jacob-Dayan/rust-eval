use rust_eval::{
    NavAction, RustEvalHelper, clean_temp_dir, compile_and_run, consts, create_editor, prelude::*,
};
use std::fs;
use std::io::Cursor;
use std::process::Stdio;
use std::sync::Mutex;

static ENV_MUTEX: Mutex<()> = Mutex::new(());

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
    let _guard = ENV_MUTEX.lock().unwrap_or_else(|p| p.into_inner());
    clean_temp_dir!();

    fs::create_dir_all(&*consts::TEMP_DIR)?;
    let code = format!(
        "{}\nfn main() {{\n    println!(\"Hello from integration test!\");\n}}\n{}",
        consts::HEADER,
        consts::FOOTER
    );
    fs::write(&*consts::CODE_FILE, code)?;

    let result = compile_and_run!();
    assert!(
        result.is_ok(),
        "Expected code compilation and execution to succeed"
    );

    clean_temp_dir!();
    Ok(())
}

#[test]
fn test_compile_and_run_compilation_failure() -> io::Result<()> {
    let _guard = ENV_MUTEX.lock().unwrap_or_else(|p| p.into_inner());
    clean_temp_dir!();

    fs::create_dir_all(&*consts::TEMP_DIR)?;
    let invalid_code = format!(
        "{}\nfn main() {{\n    println!(\"Missing closing parenthesis\";\n}}\n{}",
        consts::HEADER,
        consts::FOOTER
    );
    fs::write(&*consts::CODE_FILE, invalid_code)?;

    let result = compile_and_run!(Stdio::null());
    assert!(
        result.is_err(),
        "Expected compilation to fail for invalid syntax"
    );
    assert_eq!(result.unwrap_err().to_string(), "Compilation failed.");

    clean_temp_dir!();
    Ok(())
}

#[test]
fn test_compile_and_run_runtime_panic() -> io::Result<()> {
    let _guard = ENV_MUTEX.lock().unwrap_or_else(|p| p.into_inner());
    clean_temp_dir!();

    fs::create_dir_all(&*consts::TEMP_DIR)?;
    let panic_code = format!(
        "{}\nfn main() {{\n    panic!(\"Explicit runtime test panic!\");\n}}\n{}",
        consts::HEADER,
        consts::FOOTER
    );
    fs::write(&*consts::CODE_FILE, panic_code)?;

    let result = compile_and_run!();
    assert!(
        result.is_err(),
        "Expected runtime execution to fail due to panic"
    );
    assert_eq!(
        result.unwrap_err().to_string(),
        "Program has exited with a non-zero status."
    );

    clean_temp_dir!();
    Ok(())
}

#[test]
fn test_compile_and_run_arithmetic_evaluation() -> io::Result<()> {
    let _guard = ENV_MUTEX.lock().unwrap_or_else(|p| p.into_inner());
    clean_temp_dir!();

    fs::create_dir_all(&*consts::TEMP_DIR)?;
    let arithmetic_code = format!(
        "{}\nfn main() {{\n    let a = 10;\n    let b = 20;\n    assert_eq!(a + b, 30);\n}}\n{}",
        consts::HEADER,
        consts::FOOTER
    );
    fs::write(&*consts::CODE_FILE, arithmetic_code)?;

    let result = compile_and_run!();
    assert!(
        result.is_ok(),
        "Expected arithmetic expressions to evaluate successfully"
    );

    clean_temp_dir!();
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
fn test_fn_re_matches_function_definitions() {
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
        "fn r#match() {}",
        "let x = 1;\nfn later_line() {}",
    ];

    for case in cases {
        assert!(
            consts::FN_RE.is_match(case),
            "Expected FN_RE to match: {case:?}"
        );
    }
}

#[test]
fn test_fn_re_rejects_non_function_inputs() {
    let cases = [
        "let x = 1 + 2;",
        r#"println!("hello world");"#,
        r#"println!("fn foo() {{}}");"#,
        r#"let s = "pub fn bar() {}";"#,
        "// fn commented() {}",
        "/* fn block_commented() {} */",
        "let f: fn(i32) -> i32 = |x| x;",
        "type Callback = fn(i32) -> i32;",
        "fn_helper();",
        "let fn_name = 42;",
        "struct FnWrapper;",
    ];

    for case in cases {
        assert!(
            !consts::FN_RE.is_match(case),
            "Expected FN_RE NOT to match: {case:?}"
        );
    }
}

#[test]
fn test_temp_dir_scoped_per_process() {
    let expected_name = format!("rust-eval-{}", std::process::id());
    assert_eq!(
        consts::TEMP_DIR.file_name().and_then(|n| n.to_str()),
        Some(expected_name.as_str())
    );
    assert!(consts::CODE_FILE.starts_with(&*consts::TEMP_DIR));
    assert!(consts::EXEC_FILE.starts_with(&*consts::TEMP_DIR));
}
