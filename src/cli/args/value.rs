// SPDX-License-Identifier: GPL-3.0-or-later

//! Option value validation and bounded integer parsing.

use crate::cli::CliError;
use crate::output::escape::quote;

use super::tokenizer::Tokenizer;

/// Rejects an inline value on a boolean flag.
pub fn reject_value(name: &str, inline: Option<&str>, usage: &'static str) -> Result<(), CliError> {
    if inline.is_some() {
        return Err(CliError::usage(
            format!("option '--{name}' takes no value"),
            usage,
        ));
    }
    Ok(())
}

/// Reads a required option value from the tokenizer.
pub fn required_value<'a>(
    tokens: &mut Tokenizer<'a>,
    inline: Option<&'a str>,
    name: &str,
    usage: &'static str,
) -> Result<&'a str, CliError> {
    tokens
        .take_value(inline)
        .ok_or_else(|| CliError::usage(format!("option '--{name}' requires a value"), usage))
}

/// Parses an integer option value and checks its inclusive bounds.
pub fn parse_bounded(
    value: &str,
    option: &str,
    min: usize,
    max: usize,
    usage: &'static str,
) -> Result<usize, CliError> {
    let parsed = value.parse::<usize>().ok();
    match parsed {
        Some(number) if number >= min && number <= max => Ok(number),
        _ => Err(CliError::usage(
            format!(
                "invalid value {} for '--{option}' (expected an integer in {min}..={max})",
                quote(value)
            ),
            usage,
        )),
    }
}
