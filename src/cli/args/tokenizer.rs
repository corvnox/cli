// SPDX-License-Identifier: GPL-3.0-or-later

//! Argument tokenizer supporting `--` end-of-options.

use super::token::Token;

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
