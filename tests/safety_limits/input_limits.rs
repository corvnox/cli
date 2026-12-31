// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs::OpenOptions;

use super::fixtures::{MAX_INPUT, temp_path};
use super::invocation::exec_owned;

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
