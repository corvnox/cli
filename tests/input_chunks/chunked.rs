// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_cli::run;

use super::chunked_reader::ChunkedReader;
use super::fixtures::args;

#[test]
fn chunked_stdin_reader_works_across_read_boundaries() {
    let mut reader = ChunkedReader {
        data: b"hi\x1b[31m!\x1b[0m\r\nnext",
        step: 1,
        position: 0,
    };
    let output = run(
        &args(&["replay", "--cols", "8", "--rows", "2", "-"]),
        &mut reader,
    )
    .expect("chunked stdin should succeed");
    assert_eq!(output.stdout, "hi!\nnext\n");
}

#[test]
fn snapshot_reads_from_chunked_reader_too() {
    let mut reader = ChunkedReader {
        data: b"snap",
        step: 2,
        position: 0,
    };
    let output = run(
        &args(&["snapshot", "--cols", "4", "--rows", "1"]),
        &mut reader,
    )
    .expect("snapshot stdin");
    assert_eq!(
        output.stdout,
        "corvnox-snapshot 1\ncols=4 rows=1 cursor=0,3 alt=false scrollback=0\nsnap\n"
    );
}
