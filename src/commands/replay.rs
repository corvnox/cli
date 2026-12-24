// SPDX-License-Identifier: GPL-3.0-or-later

//! `corvnox replay`: feed bytes, then print final rows and optional metadata.

use std::io::Read;

use crate::cli::args::{Token, Tokenizer, reject_value, unknown_option, unknown_short, wants_help};
use crate::cli::{CliError, Output, usage};
use crate::commands::terminal::TerminalArgs;
use crate::output::session::{JsonOptions, PlainOptions, json, plain};
use crate::replay::simulate;

/// Runs the `replay` command.
pub fn run<R: Read + ?Sized>(args: &[String], stdin: &mut R) -> Result<Output, CliError> {
    if wants_help(args) {
        return Ok(Output::stdout(usage::REPLAY_HELP));
    }
    let mut tokens = Tokenizer::new(args);
    let mut terminal = TerminalArgs::new();
    let mut as_json = false;
    let mut show_events = false;
    let mut show_replies = false;
    let mut show_cursor = false;
    while let Some(token) = tokens.next_token() {
        match token {
            Token::Flag { name, inline } => {
                if terminal.apply_option(name, inline, &mut tokens, usage::REPLAY)? {
                    continue;
                }
                match name {
                    "json" => {
                        reject_value(name, inline, usage::REPLAY)?;
                        as_json = true;
                    }
                    "events" => {
                        reject_value(name, inline, usage::REPLAY)?;
                        show_events = true;
                    }
                    "replies" => {
                        reject_value(name, inline, usage::REPLAY)?;
                        show_replies = true;
                    }
                    "cursor" => {
                        reject_value(name, inline, usage::REPLAY)?;
                        show_cursor = true;
                    }
                    _ => return Err(unknown_option(name, usage::REPLAY)),
                }
            }
            Token::Short(short) => return Err(unknown_short(short, usage::REPLAY)),
            Token::Operand(operand) => terminal.apply_operand(operand, usage::REPLAY)?,
        }
    }
    let (options, mode, source) = terminal.finish(usage::REPLAY)?;
    let input = source.read(stdin)?;
    let session = simulate(&input, &options);
    let text = if as_json {
        json(
            &session,
            &JsonOptions {
                mode,
                events: show_events,
                replies: show_replies,
            },
        )
    } else {
        plain(
            &session,
            &PlainOptions {
                mode,
                cursor: show_cursor,
                events: show_events,
                replies: show_replies,
            },
        )
    };
    Ok(Output::stdout(text))
}
