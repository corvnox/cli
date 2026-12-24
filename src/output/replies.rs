// SPDX-License-Identifier: GPL-3.0-or-later

//! Safe human and JSON rendering of protocol replies.

use crate::output::escape::{escape_bytes, hex_bytes, quote_bytes};
use crate::output::json;

/// Formats one reply as escaped text plus lowercase hex.
#[must_use]
pub fn reply_human(index: usize, bytes: &[u8]) -> String {
    format!(
        "reply {index} text={} hex={}",
        quote_bytes(bytes),
        hex_bytes(bytes)
    )
}

/// Formats one reply as a JSON object with `text` and `hex` fields.
#[must_use]
pub fn reply_json(bytes: &[u8]) -> String {
    format!(
        "{{\"text\":{},\"hex\":{}}}",
        json::string(&escape_bytes(bytes)),
        json::string(&hex_bytes(bytes))
    )
}
