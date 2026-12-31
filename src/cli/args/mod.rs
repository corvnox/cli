// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared argument tokenizer and bounded numeric option parsing.

mod diagnostics;
mod token;
mod tokenizer;
mod value;

pub use diagnostics::{unexpected_operand, unknown_option, unknown_short};
pub use token::Token;
pub use tokenizer::{Tokenizer, wants_help};
pub use value::{parse_bounded, reject_value, required_value};
