// SPDX-License-Identifier: GPL-3.0-or-later

//! Validated terminal configuration for a replay session.

use corvnox_kernel::DEFAULT_SCROLLBACK_LINES;

use crate::replay::limits::{DEFAULT_COLS, DEFAULT_ROWS};

/// Dimensions and scrollback limit passed to `corvnox-kernel`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerminalOptions {
    /// Grid columns.
    pub cols: usize,
    /// Grid rows.
    pub rows: usize,
    /// Maximum stored scrollback lines.
    pub scrollback: usize,
}

impl Default for TerminalOptions {
    fn default() -> Self {
        Self {
            cols: DEFAULT_COLS,
            rows: DEFAULT_ROWS,
            scrollback: DEFAULT_SCROLLBACK_LINES,
        }
    }
}
