// SPDX-License-Identifier: GPL-3.0-or-later

//! Plain-text rendering of a simulated replay session.

use crate::output::events::event_human;
use crate::output::replies::reply_human;
use crate::output::rows::render_row;
use crate::replay::SessionState;

use super::options::PlainOptions;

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
