// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded capture of DCS/APC payload bytes.

use crate::parse::format::MAX_FIELD_BYTES;

/// Accumulates a payload prefix while counting all received bytes.
#[derive(Clone, Debug, Default)]
pub struct PayloadCapture {
    bytes: Vec<u8>,
    total: usize,
    truncated: bool,
}

impl PayloadCapture {
    /// Creates an empty capture.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Clears the prefix and counters.
    pub fn reset(&mut self) {
        self.bytes.clear();
        self.total = 0;
        self.truncated = false;
    }

    /// Records one received byte.
    pub fn push(&mut self, byte: u8) {
        self.total = self.total.saturating_add(1);
        if self.bytes.len() < MAX_FIELD_BYTES {
            self.bytes.push(byte);
        } else {
            self.truncated = true;
        }
    }

    /// Returns the captured prefix.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Returns the total number of bytes received.
    #[must_use]
    pub fn total(&self) -> usize {
        self.total
    }

    /// Returns `true` when bytes were received beyond the captured prefix.
    #[must_use]
    pub fn is_truncated(&self) -> bool {
        self.truncated
    }
}
