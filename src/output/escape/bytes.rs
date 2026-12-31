// SPDX-License-Identifier: GPL-3.0-or-later

//! Byte escaping and hexadecimal rendering for untrusted terminal data.

use super::text::push_char;

/// Escapes arbitrary bytes: printable UTF-8 is preserved, controls and invalid
/// bytes become `\xNN` or `\u{...}` escapes.
#[must_use]
pub fn escape_bytes(bytes: &[u8]) -> String {
    escape_bytes_with(bytes, false)
}

/// Like [`escape_bytes`], escaping backslash and quote characters too, and
/// wrapping the result in double quotes.
#[must_use]
pub fn quote_bytes(bytes: &[u8]) -> String {
    let mut output = String::new();
    output.push('"');
    output.push_str(&escape_bytes_with(bytes, true));
    output.push('"');
    output
}

/// Returns lowercase hexadecimal for `bytes`.
#[must_use]
pub fn hex_bytes(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len().saturating_mul(2));
    for &byte in bytes {
        let high = DIGITS.get(usize::from(byte >> 4)).copied().unwrap_or(b'0');
        let low = DIGITS
            .get(usize::from(byte & 0x0F))
            .copied()
            .unwrap_or(b'0');
        output.push(char::from(high));
        output.push(char::from(low));
    }
    output
}

fn escape_bytes_with(bytes: &[u8], in_quote: bool) -> String {
    let mut output = String::new();
    let mut rest = bytes;
    while !rest.is_empty() {
        match std::str::from_utf8(rest) {
            Ok(valid) => {
                for ch in valid.chars() {
                    push_char(&mut output, ch, in_quote);
                }
                break;
            }
            Err(error) => {
                let valid_len = error.valid_up_to();
                if let Some(valid) = rest
                    .get(..valid_len)
                    .and_then(|bytes| std::str::from_utf8(bytes).ok())
                {
                    for ch in valid.chars() {
                        push_char(&mut output, ch, in_quote);
                    }
                }
                let bad_len = error
                    .error_len()
                    .unwrap_or_else(|| rest.len().saturating_sub(valid_len));
                let start = valid_len;
                let end = start.saturating_add(bad_len).min(rest.len());
                if let Some(bad) = rest.get(start..end) {
                    for &byte in bad {
                        if in_quote && byte == b'\\' {
                            output.push_str("\\\\");
                        } else if in_quote && byte == b'"' {
                            output.push_str("\\\"");
                        } else {
                            push_byte(&mut output, byte);
                        }
                    }
                }
                rest = rest.get(end..).unwrap_or(&[]);
            }
        }
    }
    output
}

fn push_byte(output: &mut String, byte: u8) {
    if (0x20..=0x7E).contains(&byte) {
        output.push(char::from(byte));
    } else {
        output.push_str(&format!("\\x{byte:02x}"));
    }
}
