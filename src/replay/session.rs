// SPDX-License-Identifier: GPL-3.0-or-later

//! Session simulation: feed bytes once into `corvnox-kernel` and capture state.

use corvnox_kernel::{CoreEvent, Terminal, TerminalConfig};

use crate::replay::TerminalOptions;

/// Final screen state plus drained kernel events and replies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionState {
    /// Actual grid columns after kernel validation.
    pub cols: usize,
    /// Actual grid rows after kernel validation.
    pub rows: usize,
    /// Zero-based cursor row.
    pub cursor_row: usize,
    /// Zero-based cursor column.
    pub cursor_col: usize,
    /// Whether the alternate screen is active.
    pub alt: bool,
    /// Number of stored scrollback lines.
    pub scrollback: usize,
    /// Final screen rows, one string per row (untrimmed, uneescaped).
    pub screen: Vec<String>,
    /// Events drained from the kernel queue (bounded by the kernel).
    pub events: Vec<CoreEvent>,
    /// Replies drained from the kernel queue (bounded by the kernel).
    pub replies: Vec<Vec<u8>>,
}

/// Feeds `input` into a fresh terminal and captures the final state.
#[must_use]
pub fn simulate(input: &[u8], options: &TerminalOptions) -> SessionState {
    let mut config = TerminalConfig::new(options.cols, options.rows);
    config.scrollback_lines = options.scrollback;
    let mut terminal = Terminal::new(config);
    terminal.feed(input);

    let (cols, rows, cursor_row, cursor_col, alt, scrollback, screen) = {
        let view = terminal.screen();
        let size = view.size();
        let cursor = view.cursor();
        let screen = (0..size.rows).map(|row| view.row_text(row)).collect();
        (
            size.cols,
            size.rows,
            cursor.row,
            cursor.col,
            view.alt_active(),
            view.scrollback_len(),
            screen,
        )
    };
    let events = terminal.take_events();
    let replies = terminal.take_replies();
    SessionState {
        cols,
        rows,
        cursor_row,
        cursor_col,
        alt,
        scrollback,
        screen,
        events,
        replies,
    }
}
