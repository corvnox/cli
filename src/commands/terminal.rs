// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared option parsing for commands that simulate a terminal grid.

use crate::cli::CliError;
use crate::cli::args::{
    Tokenizer, parse_bounded, reject_value, required_value, unexpected_operand,
};
use crate::cli::input::InputSource;
use crate::output::rows::RowMode;
use crate::replay::{MAX_COLS, MAX_ROWS, MAX_SCROLLBACK, TerminalOptions};

/// Accumulates grid, scrollback, row-mode options and one input operand.
pub struct TerminalArgs {
    options: TerminalOptions,
    trim: bool,
    raw: bool,
    source: Option<String>,
}

impl TerminalArgs {
    /// Creates arguments with defaults (80x24, kernel default scrollback).
    #[must_use]
    pub fn new() -> Self {
        Self {
            options: TerminalOptions::default(),
            trim: false,
            raw: false,
            source: None,
        }
    }

    /// Applies a terminal-related long option; returns `false` if not handled.
    pub fn apply_option<'a>(
        &mut self,
        name: &str,
        inline: Option<&'a str>,
        tokens: &mut Tokenizer<'a>,
        usage: &'static str,
    ) -> Result<bool, CliError> {
        match name {
            "cols" => {
                let value = required_value(tokens, inline, name, usage)?;
                self.options.cols = parse_bounded(value, "cols", 1, MAX_COLS, usage)?;
            }
            "rows" => {
                let value = required_value(tokens, inline, name, usage)?;
                self.options.rows = parse_bounded(value, "rows", 1, MAX_ROWS, usage)?;
            }
            "scrollback" => {
                let value = required_value(tokens, inline, name, usage)?;
                self.options.scrollback =
                    parse_bounded(value, "scrollback", 0, MAX_SCROLLBACK, usage)?;
            }
            "trim" => {
                reject_value(name, inline, usage)?;
                self.trim = true;
            }
            "raw-rows" => {
                reject_value(name, inline, usage)?;
                self.raw = true;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Records the single positional input operand.
    pub fn apply_operand(&mut self, operand: &str, usage: &'static str) -> Result<(), CliError> {
        if self.source.is_some() {
            return Err(unexpected_operand(operand, usage));
        }
        self.source = Some(operand.to_owned());
        Ok(())
    }

    /// Validates conflicts and returns options, row mode and input source.
    pub fn finish(
        self,
        usage: &'static str,
    ) -> Result<(TerminalOptions, RowMode, InputSource), CliError> {
        if self.trim && self.raw {
            return Err(CliError::usage(
                "options '--trim' and '--raw-rows' conflict",
                usage,
            ));
        }
        let mode = if self.raw {
            RowMode::Raw
        } else {
            RowMode::Trimmed
        };
        let source = InputSource::from_operand(self.source.as_deref());
        Ok((self.options, mode, source))
    }
}
