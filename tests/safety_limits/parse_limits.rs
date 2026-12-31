// SPDX-License-Identifier: GPL-3.0-or-later

use super::invocation::ok;

#[test]
fn parse_event_limit_is_bounded() {
    let input = b"\x07".repeat(2000);
    let output = ok(&["parse", "--max-events", "10"], &input);
    assert_eq!(output.stdout.lines().count(), 11);
    assert!(
        output
            .stdout
            .ends_with("events total=2000 shown=10 truncated=true\n")
    );
}
