// SPDX-License-Identifier: GPL-3.0-or-later

//! Stable usage and help texts for the `corvnox` binary.

mod general;
mod parse;
mod replay;
mod snapshot;
mod version;

pub use general::{GENERAL, GENERAL_HELP};
pub use parse::{PARSE, PARSE_HELP};
pub use replay::{REPLAY, REPLAY_HELP};
pub use snapshot::{SNAPSHOT, SNAPSHOT_HELP};
pub use version::version_line;
