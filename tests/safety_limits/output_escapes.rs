// SPDX-License-Identifier: GPL-3.0-or-later

use super::invocation::ok;

#[test]
fn all_commands_escape_raw_control_bytes_in_stdout() {
    let input = b"\x1b[31mred\x1b[0m\x07\x1b]2;title\x07\x1b]52;c;aGVsbG8=\x07\x1b[c\x1bPqAB\x1b\\\x1b_Gx\x1b\\";
    for args in [
        &[
            "replay",
            "--cols",
            "10",
            "--rows",
            "2",
            "--trim",
            "--events",
            "--replies",
            "--cursor",
        ][..],
        &["snapshot", "--cols", "10", "--rows", "2"][..],
        &["parse", "--max-events", "100"][..],
    ] {
        let output = ok(args, input);
        assert!(!output.stdout.contains('\x1b'), "raw ESC for {args:?}");
        assert!(!output.stdout.contains('\x07'), "raw BEL for {args:?}");
        assert!(!output.stderr.contains('\x1b'));
    }
}
