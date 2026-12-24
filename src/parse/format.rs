// SPDX-License-Identifier: GPL-3.0-or-later

//! Parser callback formatting helpers with bounded fields.

use corvnox_vt::Params;

use crate::output::escape::{quote, quote_bytes};

/// Maximum raw bytes shown for one parser payload field.
pub const MAX_FIELD_BYTES: usize = 1024;

/// Formats CSI/DCS parameters as `entry:sub:sub;entry`.
#[must_use]
pub fn params_text(params: &Params) -> String {
    let mut output = String::new();
    for (entry_index, entry) in params.iter().enumerate() {
        if entry_index > 0 {
            output.push(';');
        }
        for (value_index, value) in entry.iter().enumerate() {
            if value_index > 0 {
                output.push(':');
            }
            output.push_str(&value.to_string());
        }
    }
    output
}

/// Quotes an optional single byte (`none` when absent).
#[must_use]
pub fn optional_byte(byte: Option<u8>) -> String {
    match byte {
        Some(value) => quote_bytes(&[value]),
        None => String::from("none"),
    }
}

/// Quotes one byte.
#[must_use]
pub fn byte_field(byte: u8) -> String {
    quote_bytes(&[byte])
}

/// Quotes a Unicode scalar.
#[must_use]
pub fn char_field(ch: char) -> String {
    let mut buffer = [0_u8; 4];
    let text = ch.encode_utf8(&mut buffer);
    quote(text)
}

/// Returns the bounded prefix of `bytes` and whether truncation occurred.
#[must_use]
pub fn bounded(bytes: &[u8]) -> (&[u8], bool) {
    let truncated = bytes.len() > MAX_FIELD_BYTES;
    let shown = bytes
        .get(..bytes.len().min(MAX_FIELD_BYTES))
        .unwrap_or(bytes);
    (shown, truncated)
}

/// Returns a quoted parameter string.
#[must_use]
pub fn params_field(params: &Params) -> String {
    quote(&params_text(params))
}
