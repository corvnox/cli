// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_cli::{CliError, Output, execute};

fn exec(args: &[&str], stdin: &[u8]) -> Result<Output, CliError> {
    let owned: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    execute(&owned, stdin)
}

fn ok(args: &[&str], stdin: &[u8]) -> Output {
    exec(args, stdin).expect("command should succeed")
}

const SAMPLE: &[u8] = b"a\x07\x1b[1;2:3m\x1b(0\x1b]2;hi\x07\x1bPqAB\x1b\\\x1b_Gx\x1b\\";

#[test]
fn parse_dumps_callback_kinds_and_escapes_payloads() {
    let output = ok(&["parse"], SAMPLE);
    let expected = [
        "print \"a\"",
        "execute 0x07",
        "csi params=\"1;2:3\" intermediates=\"\" private=none final=\"m\"",
        "esc intermediates=\"(\" final=\"0\"",
        "osc number=2 payload=\"hi\" truncated=false",
        "dcs_hook params=\"\" intermediates=\"\" private=none final=\"q\"",
        "dcs_unhook payload=\"AB\" bytes=2 truncated=false",
        "apc_start",
        "apc_end payload=\"Gx\" bytes=2 truncated=false",
        "events total=9 shown=9 truncated=false",
    ];
    for needle in expected {
        assert!(
            output.stdout.lines().any(|line| line == needle),
            "missing {needle:?} in {}",
            output.stdout
        );
    }
    assert!(!output.stdout.contains('\x1b'));
    assert!(!output.stdout.contains('\x07'));
}

#[test]
fn parse_max_events_truncates_without_hiding_totals() {
    let output = ok(&["parse", "--max-events", "2"], SAMPLE);
    assert_eq!(output.stdout.lines().count(), 3);
    assert!(output.stdout.starts_with("print \"a\"\nexecute 0x07\n"));
    assert!(
        output
            .stdout
            .ends_with("events total=9 shown=2 truncated=true\n")
    );

    let zero = ok(&["parse", "--max-events", "0"], SAMPLE);
    assert_eq!(zero.stdout, "events total=9 shown=0 truncated=true\n");
}

#[test]
fn parse_truncates_long_osc_payloads() {
    let mut input = Vec::from(b"\x1b]2;".as_slice());
    input.extend(std::iter::repeat_n(b'A', 2000));
    input.push(0x07);
    let output = ok(&["parse", "--max-events", "5"], &input);
    assert!(output.stdout.starts_with("osc number=2 payload=\""));
    assert!(output.stdout.contains("truncated=true"));
    assert!(
        output
            .stdout
            .ends_with("events total=1 shown=1 truncated=false\n")
    );
    assert!(output.stdout.len() < 1500);
}

#[test]
fn parse_handles_malformed_and_non_utf8_bytes_safely() {
    let input = b"\xff\xfe\x1b[\x18\x1b]2;bad\x1b\x07\x1bP";
    let output = ok(&["parse", "--max-events", "50"], input);
    assert!(
        output.stdout.ends_with("truncated=false\n") || output.stdout.contains("truncated=true\n")
    );
    assert!(!output.stdout.contains('\x1b'));
    assert!(!output.stdout.contains('\x07'));
}

#[test]
fn parse_handles_aborted_apc_and_dcs() {
    let input = b"\x1b_Gabc\x18\x1bPqabc\x18";
    let output = ok(&["parse", "--max-events", "20"], input);
    assert!(
        output
            .stdout
            .contains("apc_abort payload=\"Gabc\" bytes=4 truncated=false")
    );
    assert!(
        output
            .stdout
            .contains("dcs_abort payload=\"abc\" bytes=3 truncated=false")
    );
    assert!(!output.stdout.contains('\x1b'));
}
