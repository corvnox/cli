// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared argument tokenizer and bounded numeric option parsing.

use crate::cli::CliError;
use crate::output::escape::quote;

/// One token produced from the argument list.
pub enum Token<'a> {
    /// A long option `--name` or `--name=value`.
    Flag {
        /// Option name without leading dashes.
        name: &'a str,
        /// Inline value after `=`, if present.
        inline: Option<&'a str>,
    },
    /// A single-dash token such as `-x`.
    Short(&'a str),
    /// A positional operand, including `-`.
    Operand(&'a str),
}

/// Iterator-like tokenizer over argv, supporting `--` end-of-options.
pub struct Tokenizer<'a> {
    args: &'a [String],
    next: usize,
    end_options: bool,
}

impl<'a> Tokenizer<'a> {
    /// Creates a tokenizer over the command arguments (without argv[0]).
    #[must_use]
    pub fn new(args: &'a [String]) -> Self {
        Self {
            args,
            next: 0,
            end_options: false,
        }
    }

    /// Returns the next token, if any.
    pub fn next_token(&mut self) -> Option<Token<'a>> {
        loop {
            let arg = self.args.get(self.next)?.as_str();
            self.next = self.next.saturating_add(1);
            if self.end_options {
                return Some(Token::Operand(arg));
            }
            if arg == "--" {
                self.end_options = true;
                continue;
            }
            if arg == "-" {
                return Some(Token::Operand(arg));
            }
            if let Some(rest) = arg.strip_prefix("--") {
                let (name, inline) = match rest.split_once('=') {
                    Some((name, value)) => (name, Some(value)),
                    None => (rest, None),
                };
                return Some(Token::Flag { name, inline });
            }
            if let Some(short) = arg.strip_prefix('-')
                && !short.is_empty()
            {
                return Some(Token::Short(short));
            }
            return Some(Token::Operand(arg));
        }
    }

    /// Returns the value following an option, or the inline value.
    pub fn take_value(&mut self, inline: Option<&'a str>) -> Option<&'a str> {
        if inline.is_some() {
            return inline;
        }
        let value = self.args.get(self.next)?.as_str();
        self.next = self.next.saturating_add(1);
        Some(value)
    }
}

/// Returns `true` when `-h`/`--help` appears before a `--` separator.
#[must_use]
pub fn wants_help(args: &[String]) -> bool {
    for arg in args {
        if arg == "--" {
            break;
        }
        if arg == "--help" || arg == "-h" {
            return true;
        }
    }
    false
}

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

/// Reports an unexpected operand.
pub fn unexpected_operand(operand: &str, usage: &'static str) -> CliError {
    CliError::usage(format!("unexpected argument {}", quote(operand)), usage)
}

/// Reports an unknown long option.
pub fn unknown_option(name: &str, usage: &'static str) -> CliError {
    CliError::usage(
        format!("unknown option {}", quote(&format!("--{name}"))),
        usage,
    )
}

/// Reports an unknown short option token.
pub fn unknown_short(short: &str, usage: &'static str) -> CliError {
    CliError::usage(
        format!("unknown option {}", quote(&format!("-{short}"))),
        usage,
    )
}
