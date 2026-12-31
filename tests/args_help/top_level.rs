// SPDX-License-Identifier: GPL-3.0-or-later

use super::invocation::{exec, usage_error};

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
