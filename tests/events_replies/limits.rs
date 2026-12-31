// SPDX-License-Identifier: GPL-3.0-or-later

use super::invocation::ok;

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
