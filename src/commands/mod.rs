// SPDX-License-Identifier: GPL-3.0-or-later

//! Command modules, one responsibility per file. Each command parses its own
//! arguments and delegates input, simulation and rendering.

pub(crate) mod parse;
pub(crate) mod replay;
pub(crate) mod snapshot;
mod terminal;
