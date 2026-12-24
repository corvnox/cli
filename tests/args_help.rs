// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_cli::{CliError, Output, execute};

fn exec(args: &[&str], stdin: &[u8]) -> Result<Output, CliError> {
    let owned: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    execute(&owned, stdin)
}

fn usage_error(args: &[&str]) -> String {
    let error = exec(args, b"").expect_err("command must fail");
    assert_eq!(error.exit_code(), 2);
    error.to_string()
}

#[test]
fn help_variants_print_usage_to_stdout() {
    for args in [&["--help"][..], &["-h"][..], &["help"][..]] {
        let output = exec(args, b"").expect("help should succeed");
        assert!(output.stdout.contains("Usage: corvnox <command> [options]"));
        assert!(output.stdout.contains("replay"));
        assert!(output.stdout.contains("snapshot"));
        assert!(output.stdout.contains("parse"));
        assert!(output.stderr.is_empty());
    }
}

#[test]
fn version_variants_print_package_version() {
    for args in [&["version"][..], &["--version"][..], &["-V"][..]] {
        let output = exec(args, b"").expect("version should succeed");
        assert_eq!(output.stdout, "corvnox 0.1.0\n");
        assert!(output.stderr.is_empty());
    }
}

#[test]
fn missing_command_is_a_usage_error() {
    let text = usage_error(&[]);
    assert!(text.contains("missing command"));
    assert!(text.contains("Usage: corvnox <command> [options]"));
}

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

#[test]
fn command_help_wins_and_prints_dedicated_usage() {
    let output = exec(&["replay", "--help"], b"").expect("help should succeed");
    assert!(output.stdout.contains("corvnox replay -"));
    assert!(output.stdout.contains("--raw-rows"));

    let output = exec(&["snapshot", "--help"], b"").expect("help should succeed");
    assert!(output.stdout.contains("corvnox snapshot -"));
    assert!(output.stdout.contains("corvnox-snapshot 1"));

    let output = exec(&["parse", "-h"], b"").expect("help should succeed");
    assert!(output.stdout.contains("corvnox parse -"));
    assert!(output.stdout.contains("--max-events"));

    let output = exec(&["replay", "--bogus", "--help"], b"").expect("help should win");
    assert!(output.stdout.contains("corvnox replay -"));
}
