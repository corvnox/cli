// SPDX-License-Identifier: GPL-3.0-or-later

//! Command-line interface wiring: argument parsing, input reading, usage and
//! dispatch. No terminal model or rendering logic lives here.

pub(crate) mod args;
mod dispatch;
pub(crate) mod error;
pub(crate) mod input;
mod result;
pub(crate) mod usage;

pub use dispatch::{execute, run};
pub use error::CliError;
pub use result::Output;
