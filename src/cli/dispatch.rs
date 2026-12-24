// SPDX-License-Identifier: GPL-3.0-or-later

//! Command dispatch and help/version handling.

use std::io::Read;

use crate::cli::{CliError, Output, usage};
use crate::commands;
use crate::output::escape::quote;

/// Runs a command with in-memory standard input.
pub fn execute(args: &[String], stdin: &[u8]) -> Result<Output, CliError> {
    let mut reader = stdin;
    run(args, &mut reader)
}

/// Runs a command, reading standard input lazily when the command needs it.
pub fn run<R: Read + ?Sized>(args: &[String], stdin: &mut R) -> Result<Output, CliError> {
    let Some(first) = args.first() else {
        return Err(CliError::usage("missing command", usage::GENERAL));
    };
    let rest = args.get(1..).unwrap_or(&[]);
    match first.as_str() {
        "-h" | "--help" | "help" => Ok(Output::stdout(usage::GENERAL_HELP)),
        "-V" | "--version" | "version" => {
            Ok(Output::stdout(format!("{}\n", usage::version_line())))
        }
        "replay" => commands::replay::run(rest, stdin),
        "snapshot" => commands::snapshot::run(rest, stdin),
        "parse" => commands::parse::run(rest, stdin),
        other => Err(CliError::usage(
            format!("unknown command {}", quote(other)),
            usage::GENERAL,
        )),
    }
}
