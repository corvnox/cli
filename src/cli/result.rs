// SPDX-License-Identifier: GPL-3.0-or-later

//! Rendered output of a successful CLI invocation.

/// Text to write to standard output and standard error.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Output {
    /// Text to write to standard output.
    pub stdout: String,
    /// Text to write to standard error.
    pub stderr: String,
}

impl Output {
    /// Creates an output that writes `text` to standard output.
    #[must_use]
    pub fn stdout(text: impl Into<String>) -> Self {
        Self {
            stdout: text.into(),
            stderr: String::new(),
        }
    }

    /// Creates an output that writes `text` to standard error.
    #[must_use]
    pub fn stderr(text: impl Into<String>) -> Self {
        Self {
            stdout: String::new(),
            stderr: text.into(),
        }
    }
}
