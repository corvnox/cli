// SPDX-License-Identifier: GPL-3.0-or-later

//! JSON string encoding without third-party dependencies.

/// Returns `text` encoded as a JSON string literal.
#[must_use]
pub fn string(text: &str) -> String {
    let mut output = String::with_capacity(text.len().saturating_add(2));
    output.push('"');
    for ch in text.chars() {
        match ch {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{08}' => output.push_str("\\b"),
            '\u{0C}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            control if control.is_control() => {
                output.push_str(&format!("\\u{:04x}", control as u32));
            }
            printable => output.push(printable),
        }
    }
    output.push('"');
    output
}
