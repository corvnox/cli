// SPDX-License-Identifier: GPL-3.0-or-later

use super::invocation::ok;

#[test]
fn snapshot_is_stable_and_reports_alt_and_scrollback() {
    let empty = ok(&["snapshot", "--cols", "3", "--rows", "2"], b"");
    assert_eq!(
        empty.stdout,
        "corvnox-snapshot 1\ncols=3 rows=2 cursor=0,0 alt=false scrollback=0\n\n\n"
    );

    let alt = ok(
        &["snapshot", "--cols", "4", "--rows", "2"],
        b"\x1b[?1049hhi",
    );
    assert_eq!(
        alt.stdout,
        "corvnox-snapshot 1\ncols=4 rows=2 cursor=0,2 alt=true scrollback=0\nhi\n\n"
    );

    let scrolled = ok(
        &[
            "snapshot",
            "--cols",
            "4",
            "--rows",
            "2",
            "--scrollback",
            "5",
        ],
        b"r0\r\nr1\r\nr2",
    );
    assert_eq!(
        scrolled.stdout,
        "corvnox-snapshot 1\ncols=4 rows=2 cursor=1,2 alt=false scrollback=1\nr1\nr2\n"
    );
}

#[test]
fn snapshot_respects_raw_rows() {
    let output = ok(
        &["snapshot", "--cols", "4", "--rows", "1", "--raw-rows"],
        b"hi",
    );
    assert_eq!(
        output.stdout,
        "corvnox-snapshot 1\ncols=4 rows=1 cursor=0,2 alt=false scrollback=0\nhi  \n"
    );
}
