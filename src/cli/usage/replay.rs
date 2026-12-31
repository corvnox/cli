// SPDX-License-Identifier: GPL-3.0-or-later

//! Usage and help texts for `replay`.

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
