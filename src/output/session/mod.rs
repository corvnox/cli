// SPDX-License-Identifier: GPL-3.0-or-later

//! Plain-text and JSON rendering of a simulated replay session.

mod json;
mod options;
mod plain;

pub use json::json;
pub use options::{JsonOptions, PlainOptions};
pub use plain::plain;
