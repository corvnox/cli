// SPDX-License-Identifier: GPL-3.0-or-later

//! Usage error constructors for unrecognized or misplaced operands.

use crate::cli::CliError;
use crate::output::escape::quote;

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
