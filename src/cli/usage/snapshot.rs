// SPDX-License-Identifier: GPL-3.0-or-later

//! Usage and help texts for `snapshot`.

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
