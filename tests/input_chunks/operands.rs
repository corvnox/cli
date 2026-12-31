// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_cli::execute;

use super::fixtures::{args, temp_path};

#[test]
fn dash_and_omitted_operand_both_read_stdin() {
    let input = b"abc";
    let omitted =
        execute(&args(&["replay", "--cols", "4", "--rows", "1"]), input).expect("omitted stdin");
    let dash =
        execute(&args(&["replay", "--cols", "4", "--rows", "1", "-"]), input).expect("dash stdin");
    let after_separator = execute(
        &args(&["replay", "--cols", "4", "--rows", "1", "--", "-"]),
        input,
    )
    .expect("dash after separator");
    assert_eq!(omitted.stdout, "abc\n");
    assert_eq!(omitted.stdout, dash.stdout);
    assert_eq!(omitted.stdout, after_separator.stdout);
}

#[test]
fn file_and_stdin_produce_identical_output() {
    let path = temp_path("parity");
    let input = b"same\x1b[32m\r\n";
    std::fs::write(&path, input).expect("fixture write");
    let path_text = path.to_string_lossy().into_owned();
    let from_file = execute(
        &args(&["replay", "--cols", "5", "--rows", "2", &path_text]),
        b"",
    )
    .expect("file input");
    let from_stdin =
        execute(&args(&["replay", "--cols", "5", "--rows", "2", "-"]), input).expect("stdin input");
    let _ = std::fs::remove_file(&path);
    assert_eq!(from_file.stdout, from_stdin.stdout);
    assert_eq!(from_file.stdout, "same\n\n");
}
