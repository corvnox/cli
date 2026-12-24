// SPDX-License-Identifier: GPL-3.0-or-later

//! Plain-text and JSON rendering of a simulated replay session.

use crate::output::events::{event_human, event_json};
use crate::output::json::string as json_string;
use crate::output::replies::{reply_human, reply_json};
use crate::output::rows::{RowMode, render_row};
use crate::replay::SessionState;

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

/// Renders plain replay output: rows, then optional cursor/events/replies.
#[must_use]
pub fn plain(session: &SessionState, options: &PlainOptions) -> String {
    let mut output = String::new();
    for row in &session.screen {
        output.push_str(&render_row(row, options.mode));
        output.push('\n');
    }
    if options.cursor {
        output.push_str(&format!(
            "cursor={},{}\n",
            session.cursor_row, session.cursor_col
        ));
    }
    if options.events {
        output.push_str(&format!("events={}\n", session.events.len()));
        for (index, event) in session.events.iter().enumerate() {
            output.push_str(&event_human(index, event));
            output.push('\n');
        }
    }
    if options.replies {
        output.push_str(&format!("replies={}\n", session.replies.len()));
        for (index, reply) in session.replies.iter().enumerate() {
            output.push_str(&reply_human(index, reply));
            output.push('\n');
        }
    }
    output
}

/// Renders one JSON object describing the session.
#[must_use]
pub fn json(session: &SessionState, options: &JsonOptions) -> String {
    let mut output = String::from("{\"cols\":");
    output.push_str(&format!("{},\"rows\":{},", session.cols, session.rows));
    output.push_str(&format!(
        "\"cursor\":{{\"row\":{},\"col\":{}}},",
        session.cursor_row, session.cursor_col
    ));
    output.push_str(&format!(
        "\"alt\":{},\"scrollback\":{},",
        session.alt, session.scrollback
    ));
    output.push_str("\"screen\":[");
    for (index, row) in session.screen.iter().enumerate() {
        if index > 0 {
            output.push(',');
        }
        output.push_str(&json_string(&render_row(row, options.mode)));
    }
    output.push(']');
    if options.events {
        output.push_str(",\"events\":[");
        for (index, event) in session.events.iter().enumerate() {
            if index > 0 {
                output.push(',');
            }
            output.push_str(&event_json(event));
        }
        output.push(']');
    }
    if options.replies {
        output.push_str(",\"replies\":[");
        for (index, reply) in session.replies.iter().enumerate() {
            if index > 0 {
                output.push(',');
            }
            output.push_str(&reply_json(reply));
        }
        output.push(']');
    }
    output.push_str("}\n");
    output
}
