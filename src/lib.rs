// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless terminal tooling for Corvnox Terminal.
//!
//! The library parses command arguments, reads bounded input, drives the
//! `corvnox-kernel` terminal model (and the `corvnox-vt` parser for `parse`)
//! and returns rendered output. It performs no windowing or GPU work and never
//! executes data from the terminal stream.

#![forbid(unsafe_code)]

mod cli;
mod commands;
mod output;
mod parse;
mod replay;

pub use cli::{CliError, Output, execute, run};
