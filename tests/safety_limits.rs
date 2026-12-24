// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs::OpenOptions;
use std::path::PathBuf;

use corvnox_cli::{CliError, Output, execute};

const MAX_INPUT: usize = 16 * 1024 * 1024;

fn exec_owned(args: &[String], stdin: &[u8]) -> Result<Output, CliError> {
    execute(args, stdin)
}

fn ok(args: &[&str], stdin: &[u8]) -> Output {
    let owned: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    execute(&owned, stdin).expect("command should succeed")
}

fn temp_path(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("corvnox-cli-{}-{tag}.bin", std::process::id()))
}

#[test]
fn oversized_stdin_is_rejected_with_exit_code_one() {
    let input = vec![b'a'; MAX_INPUT + 1];
    let args = vec![
        String::from("replay"),
        String::from("--cols"),
        String::from("2"),
        String::from("--rows"),
        String::from("1"),
    ];
    let error = exec_owned(&args, &input).expect_err("oversized stdin must fail");
    assert_eq!(error.exit_code(), 1);
    let text = error.to_string();
    assert!(text.contains("exceeds the 16777216-byte limit"), "{text}");
    assert!(text.contains("\"stdin\""), "{text}");
}

#[test]
fn oversized_sparse_file_is_rejected() {
    let path = temp_path("oversized");
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&path)
        .expect("create sparse fixture");
    file.set_len((MAX_INPUT + 1) as u64).expect("set length");
    drop(file);

    let args = vec![
        String::from("snapshot"),
        path.to_string_lossy().into_owned(),
    ];
    let error = exec_owned(&args, b"").expect_err("oversized file must fail");
    let _ = std::fs::remove_file(&path);
    assert_eq!(error.exit_code(), 1);
    assert!(
        error
            .to_string()
            .contains("exceeds the 16777216-byte limit")
    );
}

#[test]
fn missing_file_is_an_io_error() {
    let path = temp_path("missing");
    let args = vec![String::from("replay"), path.to_string_lossy().into_owned()];
    let error = exec_owned(&args, b"").expect_err("missing file must fail");
    assert_eq!(error.exit_code(), 1);
    assert!(error.to_string().contains("failed to open input"));
}

#[test]
fn control_characters_in_arguments_are_escaped_in_errors() {
    let error = exec_owned(
        &[String::from("replay"), String::from("--bogus\x1b[31m")],
        b"",
    )
    .expect_err("unknown option must fail");
    let text = error.to_string();
    assert!(!text.contains('\x1b'));
    assert!(text.contains("\\x1b[31m"), "{text}");

    let error = exec_owned(
        &[
            String::from("replay"),
            String::from("--cols"),
            String::from("\x07bad"),
        ],
        b"",
    )
    .expect_err("bad value must fail");
    let text = error.to_string();
    assert!(!text.contains('\x07'));
    assert!(text.contains("\\x07bad"), "{text}");

    let path = format!(
        "{}/corvnox-missing-\x1b[31m",
        std::env::temp_dir().display()
    );
    let error =
        exec_owned(&[String::from("replay"), path], b"").expect_err("missing path must fail");
    let text = error.to_string();
    assert!(!text.contains('\x1b'));
    assert!(text.contains("\\x1b[31m"), "{text}");
}

#[test]
fn all_commands_escape_raw_control_bytes_in_stdout() {
    let input = b"\x1b[31mred\x1b[0m\x07\x1b]2;title\x07\x1b]52;c;aGVsbG8=\x07\x1b[c\x1bPqAB\x1b\\\x1b_Gx\x1b\\";
    for args in [
        &[
            "replay",
            "--cols",
            "10",
            "--rows",
            "2",
            "--trim",
            "--events",
            "--replies",
            "--cursor",
        ][..],
        &["snapshot", "--cols", "10", "--rows", "2"][..],
        &["parse", "--max-events", "100"][..],
    ] {
        let output = ok(args, input);
        assert!(!output.stdout.contains('\x1b'), "raw ESC for {args:?}");
        assert!(!output.stdout.contains('\x07'), "raw BEL for {args:?}");
        assert!(!output.stderr.contains('\x1b'));
    }
}

#[test]
fn parse_event_limit_is_bounded() {
    let input = b"\x07".repeat(2000);
    let output = ok(&["parse", "--max-events", "10"], &input);
    assert_eq!(output.stdout.lines().count(), 11);
    assert!(
        output
            .stdout
            .ends_with("events total=2000 shown=10 truncated=true\n")
    );
}
