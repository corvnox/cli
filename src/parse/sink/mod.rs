// SPDX-License-Identifier: GPL-3.0-or-later

//! VT parser callback sink used by the `parse` command.

mod apc;
mod dcs;
mod dispatch;
mod perform;
mod state;
mod summary;

pub use state::ParseSink;
