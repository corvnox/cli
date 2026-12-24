// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Read;
use std::path::PathBuf;

use corvnox_cli::{execute, run};

struct ChunkedReader<'a> {
    data: &'a [u8],
    step: usize,
    position: usize,
}

impl Read for ChunkedReader<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if self.position >= self.data.len() || buffer.is_empty() {
            return Ok(0);
        }
        let remaining = self.data.get(self.position..).unwrap_or(&[]);
        let take = remaining.len().min(self.step).min(buffer.len());
        let Some(source) = remaining.get(..take) else {
            return Ok(0);
        };
        let Some(target) = buffer.get_mut(..take) else {
            return Ok(0);
        };
        target.copy_from_slice(source);
        self.position += take;
        Ok(take)
    }
}

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

fn temp_path(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("corvnox-cli-{}-{tag}.bin", std::process::id()))
}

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
fn dash_and_omitted_operand_both_read_stdin() {
    let input = b"abc";
    let omitted =
        execute(&args(&["replay", "--cols", "4", "--rows", "1"]), input).expect("omitted stdin");
    let dash =
        execute(&args(&["replay", "--cols", "4", "--rows", "1", "-"]), input).expect("dash stdin");
    let after_separator = execute(
        &args(&["replay", "--cols", "4", "--rows", "1", "--", "-"]),
        input,
    )
    .expect("dash after separator");
    assert_eq!(omitted.stdout, "abc\n");
    assert_eq!(omitted.stdout, dash.stdout);
    assert_eq!(omitted.stdout, after_separator.stdout);
}

#[test]
fn file_and_stdin_produce_identical_output() {
    let path = temp_path("parity");
    let input = b"same\x1b[32m\r\n";
    std::fs::write(&path, input).expect("fixture write");
    let path_text = path.to_string_lossy().into_owned();
    let from_file = execute(
        &args(&["replay", "--cols", "5", "--rows", "2", &path_text]),
        b"",
    )
    .expect("file input");
    let from_stdin =
        execute(&args(&["replay", "--cols", "5", "--rows", "2", "-"]), input).expect("stdin input");
    let _ = std::fs::remove_file(&path);
    assert_eq!(from_file.stdout, from_stdin.stdout);
    assert_eq!(from_file.stdout, "same\n\n");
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
