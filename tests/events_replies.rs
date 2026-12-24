// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_cli::{CliError, Output, execute};

fn exec(args: &[&str], stdin: &[u8]) -> Result<Output, CliError> {
    let owned: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    execute(&owned, stdin)
}

fn ok(args: &[&str], stdin: &[u8]) -> Output {
    exec(args, stdin).expect("command should succeed")
}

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
fn json_events_and_replies_use_stable_fields() {
    let input = b"\x1b]2;x\"y\\z\x07\x07\x1b[c";
    let output = ok(
        &[
            "replay",
            "--cols",
            "4",
            "--rows",
            "1",
            "--json",
            "--events",
            "--replies",
        ],
        input,
    );
    assert!(output.stdout.contains(
        "\"events\":[{\"type\":\"title\",\"text\":\"x\\\"y\\\\z\"},{\"type\":\"bell\"}]"
    ));
    assert!(
        output
            .stdout
            .contains("\"replies\":[{\"text\":\"\\\\x1b[?1;2c\",\"hex\":\"1b5b3f313b3263\"}]")
    );
    assert!(output.stdout.ends_with("}\n"));
    assert!(!output.stdout.contains('\x1b'));
    assert!(!output.stdout.contains('\x07'));
}

#[test]
fn events_and_replies_are_capped_by_kernel_queues() {
    let bells = vec![0x07_u8; 300];
    let output = ok(
        &["replay", "--cols", "2", "--rows", "1", "--events"],
        &bells,
    );
    assert!(output.stdout.contains("events=256\n"));
    assert_eq!(
        output.stdout.matches("\nevent ").count(),
        256,
        "event line count"
    );

    let mut queries = Vec::new();
    for _ in 0..100 {
        queries.extend_from_slice(b"\x1b[c");
    }
    let output = ok(
        &["replay", "--cols", "2", "--rows", "1", "--replies"],
        &queries,
    );
    assert!(output.stdout.contains("replies=32\n"));
    assert_eq!(
        output.stdout.matches("\nreply ").count(),
        32,
        "reply line count"
    );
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
