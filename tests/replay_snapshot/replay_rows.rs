// SPDX-License-Identifier: GPL-3.0-or-later

use super::invocation::ok;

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
