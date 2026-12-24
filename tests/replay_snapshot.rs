// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use corvnox_cli::{CliError, Output, execute};

fn exec(args: &[&str], stdin: &[u8]) -> Result<Output, CliError> {
    let owned: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    execute(&owned, stdin)
}

fn ok(args: &[&str], stdin: &[u8]) -> Output {
    exec(args, stdin).expect("command should succeed")
}

fn temp_path(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("corvnox-cli-{}-{tag}.bin", std::process::id()))
}

#[test]
fn replay_trims_trailing_spaces_by_default() {
    let output = ok(
        &["replay", "--cols", "10", "--rows", "3"],
        b"hello\r\nworld   \r\n",
    );
    assert_eq!(output.stdout, "hello\nworld\n\n");
    assert!(output.stderr.is_empty());
}

#[test]
fn raw_rows_and_explicit_trim() {
    let raw = ok(
        &["replay", "--cols", "5", "--rows", "1", "--raw-rows"],
        b"hi",
    );
    assert_eq!(raw.stdout, "hi   \n");

    let trimmed = ok(&["replay", "--cols", "5", "--rows", "1", "--trim"], b"hi");
    assert_eq!(trimmed.stdout, "hi\n");
}

#[test]
fn replay_cursor_and_empty_input() {
    let output = ok(
        &["replay", "--cols", "5", "--rows", "2", "--cursor"],
        b"abc",
    );
    assert_eq!(output.stdout, "abc\n\ncursor=0,3\n");

    let empty = ok(&["replay", "--cols", "3", "--rows", "2"], b"");
    assert_eq!(empty.stdout, "\n\n");
}

#[test]
fn replay_replaces_invalid_utf8_and_escapes_controls() {
    let output = ok(
        &["replay", "--cols", "6", "--rows", "1"],
        b"a\xffb\xc2\x85c",
    );
    assert_eq!(output.stdout, "a\u{FFFD}b\\u{85}c\n");
    assert!(!output.stdout.contains('\u{85}'));
}

#[test]
fn snapshot_is_stable_and_reports_alt_and_scrollback() {
    let empty = ok(&["snapshot", "--cols", "3", "--rows", "2"], b"");
    assert_eq!(
        empty.stdout,
        "corvnox-snapshot 1\ncols=3 rows=2 cursor=0,0 alt=false scrollback=0\n\n\n"
    );

    let alt = ok(
        &["snapshot", "--cols", "4", "--rows", "2"],
        b"\x1b[?1049hhi",
    );
    assert_eq!(
        alt.stdout,
        "corvnox-snapshot 1\ncols=4 rows=2 cursor=0,2 alt=true scrollback=0\nhi\n\n"
    );

    let scrolled = ok(
        &[
            "snapshot",
            "--cols",
            "4",
            "--rows",
            "2",
            "--scrollback",
            "5",
        ],
        b"r0\r\nr1\r\nr2",
    );
    assert_eq!(
        scrolled.stdout,
        "corvnox-snapshot 1\ncols=4 rows=2 cursor=1,2 alt=false scrollback=1\nr1\nr2\n"
    );
}

#[test]
fn snapshot_respects_raw_rows() {
    let output = ok(
        &["snapshot", "--cols", "4", "--rows", "1", "--raw-rows"],
        b"hi",
    );
    assert_eq!(
        output.stdout,
        "corvnox-snapshot 1\ncols=4 rows=1 cursor=0,2 alt=false scrollback=0\nhi  \n"
    );
}

#[test]
fn json_shape_and_optional_arrays() {
    let output = ok(&["replay", "--cols", "5", "--rows", "2", "--json"], b"hi");
    assert_eq!(
        output.stdout,
        "{\"cols\":5,\"rows\":2,\"cursor\":{\"row\":0,\"col\":2},\"alt\":false,\
         \"scrollback\":0,\"screen\":[\"hi\",\"\"]}\n"
    );

    let full = ok(
        &[
            "replay",
            "--cols",
            "4",
            "--rows",
            "1",
            "--json",
            "--raw-rows",
            "--events",
            "--replies",
        ],
        b"hi",
    );
    assert_eq!(
        full.stdout,
        "{\"cols\":4,\"rows\":1,\"cursor\":{\"row\":0,\"col\":2},\"alt\":false,\
         \"scrollback\":0,\"screen\":[\"hi  \"],\"events\":[],\"replies\":[]}\n"
    );
}

#[test]
fn input_can_come_from_dash_omitted_or_file() {
    let omitted = ok(&["replay", "--cols", "5", "--rows", "1"], b"same");
    let dash = ok(&["replay", "--cols", "5", "--rows", "1", "-"], b"same");
    assert_eq!(omitted.stdout, dash.stdout);
    assert_eq!(dash.stdout, "same\n");

    let path = temp_path("replay-fixture");
    std::fs::write(&path, b"file").expect("fixture write");
    let path_text = path.to_string_lossy().into_owned();
    let output = ok(&["replay", "--cols", "5", "--rows", "1", &path_text], b"");
    let _ = std::fs::remove_file(&path);
    assert_eq!(output.stdout, "file\n");
}
