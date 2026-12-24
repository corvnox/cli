// SPDX-License-Identifier: GPL-3.0-or-later

//! Screen row rendering with trailing-space policy and control escaping.

use crate::output::escape::escape_text;

/// How trailing row spaces are handled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowMode {
    /// Trim trailing spaces (default).
    Trimmed,
    /// Keep the full row width.
    Raw,
}

/// Renders one row as safe text without a line terminator.
#[must_use]
pub fn render_row(text: &str, mode: RowMode) -> String {
    let trimmed = match mode {
        RowMode::Trimmed => text.trim_end_matches(' '),
        RowMode::Raw => text,
    };
    escape_text(trimmed)
}
