// SPDX-License-Identifier: GPL-3.0-or-later

use super::invocation::exec;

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
