// SPDX-License-Identifier: GPL-3.0-or-later

//! Output option structs for plain-text and JSON replay rendering.

use crate::output::rows::RowMode;

/// Options for plain-text replay output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlainOptions {
    /// Trailing-space policy for rows.
    pub mode: RowMode,
    /// Print a `cursor=ROW,COL` line.
    pub cursor: bool,
    /// Print drained events.
    pub events: bool,
    /// Print drained replies.
    pub replies: bool,
}

impl Default for PlainOptions {
    fn default() -> Self {
        Self {
            mode: RowMode::Trimmed,
            cursor: false,
            events: false,
            replies: false,
        }
    }
}

/// Options for JSON replay output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JsonOptions {
    /// Trailing-space policy for rows.
    pub mode: RowMode,
    /// Include the `events` array.
    pub events: bool,
    /// Include the `replies` array.
    pub replies: bool,
}

impl Default for JsonOptions {
    fn default() -> Self {
        Self {
            mode: RowMode::Trimmed,
            events: false,
            replies: false,
        }
    }
}
