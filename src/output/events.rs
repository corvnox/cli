// SPDX-License-Identifier: GPL-3.0-or-later

//! Safe human and JSON rendering of kernel events.

use corvnox_kernel::{CoreEvent, GraphicsEvent, ShellMarkKind};

use crate::output::escape::{escape_bytes, quote, quote_bytes};
use crate::output::json;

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

/// Formats one event as a JSON object.
#[must_use]
pub fn event_json(event: &CoreEvent) -> String {
    match event {
        CoreEvent::Bell => String::from("{\"type\":\"bell\"}"),
        CoreEvent::TitleChanged(text) => {
            format!("{{\"type\":\"title\",\"text\":{}}}", json::string(text))
        }
        CoreEvent::CwdChanged(text) => {
            format!("{{\"type\":\"cwd\",\"text\":{}}}", json::string(text))
        }
        CoreEvent::ClipboardRead { selection } => {
            format!("{{\"type\":\"clipboard_read\",\"selection\":{selection}}}")
        }
        CoreEvent::ClipboardWrite { selection, payload } => format!(
            "{{\"type\":\"clipboard_write\",\"selection\":{selection},\"payload\":{}}}",
            json::string(&escape_bytes(payload))
        ),
        CoreEvent::Notification(text) => format!(
            "{{\"type\":\"notification\",\"text\":{}}}",
            json::string(text)
        ),
        CoreEvent::Progress { state, percent } => format!(
            "{{\"type\":\"progress\",\"state\":{state},\"percent\":{}}}",
            percent.map_or_else(|| String::from("null"), |value| value.to_string())
        ),
        CoreEvent::ShellMark { kind, exit_code } => format!(
            "{{\"type\":\"shell_mark\",\"kind\":\"{}\",\"exit_code\":{}}}",
            shell_kind_name(*kind),
            exit_code.map_or_else(|| String::from("null"), |value| value.to_string())
        ),
        CoreEvent::Hyperlink { uri } => {
            format!("{{\"type\":\"hyperlink\",\"uri\":{}}}", json::string(uri))
        }
        CoreEvent::Graphics(event) => {
            let (protocol, bytes, row, col) = graphics_parts(event);
            format!(
                "{{\"type\":\"graphics\",\"protocol\":\"{protocol}\",\"bytes\":{bytes},\"row\":{row},\"col\":{col}}}"
            )
        }
        CoreEvent::Scroll { delta_rows } => {
            format!("{{\"type\":\"scroll\",\"delta_rows\":{delta_rows}}}")
        }
    }
}

fn graphics_parts(event: &GraphicsEvent) -> (&'static str, usize, usize, usize) {
    match event {
        GraphicsEvent::Iterm2 { payload, cursor } => {
            ("iterm2", payload.len(), cursor.row, cursor.col)
        }
        GraphicsEvent::Sixel {
            payload, cursor, ..
        } => ("sixel", payload.len(), cursor.row, cursor.col),
        GraphicsEvent::Kitty { payload, cursor } => {
            ("kitty", payload.len(), cursor.row, cursor.col)
        }
        GraphicsEvent::Clear => ("clear", 0, 0, 0),
    }
}

fn shell_kind_name(kind: ShellMarkKind) -> &'static str {
    match kind {
        ShellMarkKind::PromptStart => "prompt_start",
        ShellMarkKind::PromptEnd => "prompt_end",
        ShellMarkKind::CommandStart => "command_start",
        ShellMarkKind::CommandEnd => "command_end",
    }
}
