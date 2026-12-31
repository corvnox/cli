// SPDX-License-Identifier: GPL-3.0-or-later

//! JSON rendering of a simulated replay session.

use crate::output::events::event_json;
use crate::output::json::string as json_string;
use crate::output::replies::reply_json;
use crate::output::rows::render_row;
use crate::replay::SessionState;

use super::options::JsonOptions;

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
