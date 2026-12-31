// SPDX-License-Identifier: GPL-3.0-or-later

//! JSON rendering of kernel events.

use corvnox_kernel::CoreEvent;

use crate::output::escape::escape_bytes;
use crate::output::json;

use super::fields::{graphics_parts, shell_kind_name};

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
