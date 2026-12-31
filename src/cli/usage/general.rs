// SPDX-License-Identifier: GPL-3.0-or-later

//! Top-level usage and help texts.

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
