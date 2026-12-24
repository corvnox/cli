// SPDX-License-Identifier: GPL-3.0-or-later

//! Stable textual snapshot rendering.

use crate::output::rows::{RowMode, render_row};
use crate::replay::SessionState;

/// Renders the snapshot header, meta line and rows.
#[must_use]
pub fn snapshot(session: &SessionState, mode: RowMode) -> String {
    let mut output = String::from("corvnox-snapshot 1\n");
    output.push_str(&format!(
        "cols={} rows={} cursor={},{} alt={} scrollback={}\n",
        session.cols,
        session.rows,
        session.cursor_row,
        session.cursor_col,
        session.alt,
        session.scrollback
    ));
    for row in &session.screen {
        output.push_str(&render_row(row, mode));
        output.push('\n');
    }
    output
}
