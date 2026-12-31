// SPDX-License-Identifier: GPL-3.0-or-later

//! Text escaping for untrusted terminal strings.

/// Escapes control characters in `text`, preserving printable UTF-8.
#[must_use]
pub fn escape_text(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    for ch in text.chars() {
        push_char(&mut output, ch, false);
    }
    output
}

/// Escapes control, backslash and quote characters and wraps `text` in quotes.
#[must_use]
pub fn quote(text: &str) -> String {
    let mut output = String::with_capacity(text.len().saturating_add(2));
    output.push('"');
    for ch in text.chars() {
        push_char(&mut output, ch, true);
    }
    output.push('"');
    output
}

pub(super) fn push_char(output: &mut String, ch: char, in_quote: bool) {
    if ch.is_control() {
        let value = ch as u32;
        if value <= 0x7F {
            output.push_str(&format!("\\x{value:02x}"));
        } else {
            output.push_str(&format!("\\u{{{value:x}}}"));
        }
    } else if in_quote && ch == '\\' {
        output.push_str("\\\\");
    } else if in_quote && ch == '"' {
        output.push_str("\\\"");
    } else {
        output.push(ch);
    }
}
