// SPDX-License-Identifier: GPL-3.0-or-later

//! Argument token kinds produced by the tokenizer.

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
