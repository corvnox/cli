// SPDX-License-Identifier: GPL-3.0-or-later

//! Usage and help texts for `parse`.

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
