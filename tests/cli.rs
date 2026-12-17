use std::process::{Command, Output};

fn dic(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_horizon"))
        .env_remove("HORIZON_DB")
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn print_and_brief() {
    let result = dic(&["-p", " APPLE  PIE "]);
    assert!(result.status.success());
    assert!(result.stderr.is_empty());
    let full = String::from_utf8(result.stdout).unwrap();
    assert!(full.starts_with("苹果馅饼\n\n例句\n1. "));
    assert!(full.contains("\n2. "));
    let brief = dic(&["--print", "apple pie", "--brief"]);
    assert_eq!(brief.stdout, "苹果馅饼\n".as_bytes());
    assert!(brief.stderr.is_empty());
}

#[test]
fn exit_status_and_streams() {
    for (args, code) in [
        (&["-p", "zzzzzzzzzzzzzzzz"][..], 1),
        (&["-p", " "], 2),
        (&["--brief"], 2),
        (&[], 2),
    ] {
        let output = dic(args);
        assert_eq!(output.status.code(), Some(code));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}
