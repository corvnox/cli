// SPDX-License-Identifier: GPL-3.0-or-later

//! Version line rendering.

/// Returns the version line printed by `version` and `--version`.
#[must_use]
pub fn version_line() -> String {
    format!("corvnox {}", env!("CARGO_PKG_VERSION"))
}
