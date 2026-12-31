// SPDX-License-Identifier: GPL-3.0-or-later

//! Safe text and byte escaping for untrusted terminal data.

mod bytes;
mod text;

pub use bytes::{escape_bytes, hex_bytes, quote_bytes};
pub use text::{escape_text, quote};
