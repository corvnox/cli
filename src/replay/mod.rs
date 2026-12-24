// SPDX-License-Identifier: GPL-3.0-or-later

//! Replay core: terminal simulation over untrusted bytes, shared by `replay`
//! and `snapshot`. No formatting or argument parsing lives here.

mod limits;
mod options;
mod session;

pub use limits::{MAX_COLS, MAX_ROWS, MAX_SCROLLBACK};
pub use options::TerminalOptions;
pub use session::{SessionState, simulate};
