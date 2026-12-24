// SPDX-License-Identifier: GPL-3.0-or-later

//! `corvnox snapshot`: stable snapshot format over the shared replay core.

use std::io::Read;

use crate::cli::args::{Token, Tokenizer, unknown_option, unknown_short, wants_help};
use crate::cli::{CliError, Output, usage};
use crate::commands::terminal::TerminalArgs;
use crate::output::snapshot::snapshot;
use crate::replay::simulate;

/// Runs the `snapshot` command.
pub fn run<R: Read + ?Sized>(args: &[String], stdin: &mut R) -> Result<Output, CliError> {
    if wants_help(args) {
        return Ok(Output::stdout(usage::SNAPSHOT_HELP));
    }
    let mut tokens = Tokenizer::new(args);
    let mut terminal = TerminalArgs::new();
    while let Some(token) = tokens.next_token() {
        match token {
            Token::Flag { name, inline } => {
                if terminal.apply_option(name, inline, &mut tokens, usage::SNAPSHOT)? {
                    continue;
                }
                return Err(unknown_option(name, usage::SNAPSHOT));
            }
            Token::Short(short) => return Err(unknown_short(short, usage::SNAPSHOT)),
            Token::Operand(operand) => terminal.apply_operand(operand, usage::SNAPSHOT)?,
        }
    }
    let (options, mode, source) = terminal.finish(usage::SNAPSHOT)?;
    let input = source.read(stdin)?;
    let session = simulate(&input, &options);
    Ok(Output::stdout(snapshot(&session, mode)))
}
