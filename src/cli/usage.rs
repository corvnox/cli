// SPDX-License-Identifier: GPL-3.0-or-later

//! Stable usage and help texts for the `corvnox` binary.

/// One-line usage appended to top-level usage errors.
pub const GENERAL: &str = "Usage: corvnox <command> [options]";

/// Full top-level help text.
pub const GENERAL_HELP: &str = "\
corvnox - headless terminal tooling for Corvnox Terminal

Usage: corvnox <command> [options]

Commands:
  replay    Feed bytes into the terminal kernel and print final screen rows
  snapshot  Feed bytes and print a stable screen snapshot
  parse     Dump VT parser callbacks with a bounded event limit
  version   Print the program version
  help      Print this help

Global options:
  -h, --help       Print help
  -V, --version    Print version

Run 'corvnox <command> --help' for command options.
Exit codes: 0 success, 1 I/O or input error, 2 usage error.
";

/// Usage line for `replay`.
pub const REPLAY: &str = "Usage: corvnox replay [FILE|-] [--cols N] [--rows N] [--scrollback N] [--json] [--events] [--replies] [--trim|--raw-rows] [--cursor]";

/// Help text for `replay`.
pub const REPLAY_HELP: &str = "\
corvnox replay - feed bytes into the terminal kernel and print final rows

Usage: corvnox replay [FILE|-] [options]

Arguments:
  FILE|-   Input file path, or '-'/omitted to read standard input

Options:
  --cols N         Grid columns, 1..=4096 (default 80)
  --rows N         Grid rows, 1..=2048 (default 24)
  --scrollback N   Scrollback line limit, 0..=100000 (default 10000)
  --json           Print one JSON object instead of plain text
  --events         Include drained kernel events
  --replies        Include drained protocol replies
  --trim           Trim trailing row spaces (default)
  --raw-rows       Keep trailing row spaces; conflicts with --trim
  --cursor         Print cursor=ROW,COL (zero-based) after rows
  -h, --help       Print this help

Exit codes: 0 success, 1 I/O or input error, 2 usage error.
";

/// Usage line for `snapshot`.
pub const SNAPSHOT: &str =
    "Usage: corvnox snapshot [FILE|-] [--cols N] [--rows N] [--scrollback N] [--trim|--raw-rows]";

/// Help text for `snapshot`.
pub const SNAPSHOT_HELP: &str = "\
corvnox snapshot - print a stable screen snapshot

Usage: corvnox snapshot [FILE|-] [options]

Arguments:
  FILE|-   Input file path, or '-'/omitted to read standard input

Options:
  --cols N         Grid columns, 1..=4096 (default 80)
  --rows N         Grid rows, 1..=2048 (default 24)
  --scrollback N   Scrollback line limit, 0..=100000 (default 10000)
  --trim           Trim trailing row spaces (default)
  --raw-rows       Keep trailing row spaces; conflicts with --trim
  -h, --help       Print this help

Output: 'corvnox-snapshot 1' header, one meta line
'cols=... rows=... cursor=ROW,COL alt=BOOL scrollback=N', then rows.
";

/// Usage line for `parse`.
pub const PARSE: &str = "Usage: corvnox parse [FILE|-] [--max-events N]";

/// Help text for `parse`.
pub const PARSE_HELP: &str = "\
corvnox parse - dump bounded VT parser callbacks

Usage: corvnox parse [FILE|-] [options]

Arguments:
  FILE|-   Input file path, or '-'/omitted to read standard input

Options:
  --max-events N   Maximum event lines to print, 0..=1000000 (default 1000)
  -h, --help       Print this help

String fields are escaped and truncated to 1024 bytes. The final line
'events total=N shown=M truncated=BOOL' reports callback counts.
";

/// Returns the version line printed by `version` and `--version`.
#[must_use]
pub fn version_line() -> String {
    format!("corvnox {}", env!("CARGO_PKG_VERSION"))
}
