// SPDX-License-Identifier: GPL-3.0-or-later

use super::invocation::ok;

#[test]
fn events_and_replies_are_escaped_and_labelled() {
    let mut input = Vec::new();
    input.extend_from_slice(b"\x1b]2;build\x07");
    input.extend_from_slice(b"\x1b]8;;https://example.test\x07");
    input.extend_from_slice(b"\x1b]52;c;?\x07");
    input.extend_from_slice(b"\x1b]52;c;aGVsbG8=\x07");
    input.extend_from_slice(b"\x1b]9;4;1;42\x07");
    input.extend_from_slice(b"\x1b]133;D;7\x07");
    input.push(0x07);
    input.extend_from_slice(b"\x1b[?7$p");
    input.extend_from_slice(b"\x1b[6n");

    let output = ok(
        &[
            "replay",
            "--cols",
            "10",
            "--rows",
            "2",
            "--events",
            "--replies",
        ],
        &input,
    );
    let expected = [
        "events=7",
        "event 0 title \"build\"",
        "event 1 hyperlink \"https://example.test\"",
        "event 2 clipboard_read selection=\"c\"",
        "event 3 clipboard_write selection=\"c\" payload=\"aGVsbG8=\"",
        "event 4 progress state=1 percent=42",
        "event 5 shell_mark kind=command_end exit_code=7",
        "event 6 bell",
        "replies=2",
        "reply 0 text=\"\\x1b[?7;1$y\" hex=1b5b3f373b312479",
        "reply 1 text=\"\\x1b[1;1R\" hex=1b5b313b3152",
    ];
    for needle in expected {
        assert!(
            output.stdout.contains(needle),
            "missing {needle:?} in {}",
            output.stdout
        );
    }
    assert!(!output.stdout.contains('\x1b'));
    assert!(!output.stdout.contains('\x07'));
}

#[test]
fn empty_events_and_replies_report_zero() {
    let output = ok(
        &[
            "replay",
            "--cols",
            "2",
            "--rows",
            "1",
            "--events",
            "--replies",
        ],
        b"ok",
    );
    assert!(output.stdout.contains("events=0\n"));
    assert!(output.stdout.contains("replies=0\n"));
}
