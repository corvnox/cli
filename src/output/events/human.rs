// SPDX-License-Identifier: GPL-3.0-or-later

//! Plain-text rendering of kernel events.

use corvnox_kernel::CoreEvent;

use crate::output::escape::{quote, quote_bytes};

use super::fields::{graphics_parts, shell_kind_name};

/// Formats one event as a single plain-text line.
#[must_use]
pub fn event_human(index: usize, event: &CoreEvent) -> String {
    let body = match event {
        CoreEvent::Bell => String::from("bell"),
        CoreEvent::TitleChanged(text) => format!("title {}", quote(text)),
        CoreEvent::CwdChanged(text) => format!("cwd {}", quote(text)),
        CoreEvent::ClipboardRead { selection } => {
            format!("clipboard_read selection={}", quote_bytes(&[*selection]))
        }
        CoreEvent::ClipboardWrite { selection, payload } => format!(
            "clipboard_write selection={} payload={}",
            quote_bytes(&[*selection]),
            quote_bytes(payload)
        ),
        CoreEvent::Notification(text) => format!("notification {}", quote(text)),
        CoreEvent::Progress { state, percent } => format!(
            "progress state={state} percent={}",
            percent.map_or_else(|| String::from("none"), |value| value.to_string())
        ),
        CoreEvent::ShellMark { kind, exit_code } => format!(
            "shell_mark kind={} exit_code={}",
            shell_kind_name(*kind),
            exit_code.map_or_else(|| String::from("none"), |value| value.to_string())
        ),
        CoreEvent::Hyperlink { uri } => format!("hyperlink {}", quote(uri)),
        CoreEvent::Graphics(event) => {
            let (protocol, bytes, row, col) = graphics_parts(event);
            format!("graphics protocol={protocol} bytes={bytes} row={row} col={col}")
        }
        CoreEvent::Scroll { delta_rows } => format!("scroll delta_rows={delta_rows}"),
    };
    format!("event {index} {body}")
}
