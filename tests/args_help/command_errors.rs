// SPDX-License-Identifier: GPL-3.0-or-later

use super::invocation::usage_error;

#[test]
fn unknown_command_and_options_report_usage() {
    let text = usage_error(&["frobnicate"]);
    assert!(text.contains("unknown command"));
    assert!(text.contains("frobnicate"));
    assert!(text.contains("Usage:"));

    let text = usage_error(&["replay", "--bogus"]);
    assert!(text.contains("unknown option"));
    assert!(text.contains("--bogus"));
    assert!(text.contains("Usage: corvnox replay"));

    let text = usage_error(&["snapshot", "-x"]);
    assert!(text.contains("unknown option"));
    assert!(text.contains("Usage: corvnox snapshot"));
}

#[test]
fn missing_and_invalid_option_values_are_usage_errors() {
    let text = usage_error(&["replay", "--cols"]);
    assert!(text.contains("requires a value"));

    for args in [
        &["replay", "--cols", "0"][..],
        &["replay", "--cols", "4097"][..],
        &["replay", "--cols", "abc"][..],
        &["snapshot", "--rows", "2049"][..],
        &["snapshot", "--scrollback", "100001"][..],
        &["parse", "--max-events", "1000001"][..],
        &["parse", "--max-events", "-1"][..],
    ] {
        let text = usage_error(args);
        assert!(text.contains("invalid value"), "args {args:?}: {text}");
        assert!(text.contains("Usage: corvnox"));
    }
}

#[test]
fn conflicting_or_misused_options_are_usage_errors() {
    let text = usage_error(&["replay", "--trim", "--raw-rows"]);
    assert!(text.contains("conflict"));

    let text = usage_error(&["replay", "--json=1"]);
    assert!(text.contains("takes no value"));

    let text = usage_error(&["replay", "a", "b"]);
    assert!(text.contains("unexpected argument"));

    let text = usage_error(&["parse", "a", "b"]);
    assert!(text.contains("unexpected argument"));
}
