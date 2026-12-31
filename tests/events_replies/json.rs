// SPDX-License-Identifier: GPL-3.0-or-later

use super::invocation::ok;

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
