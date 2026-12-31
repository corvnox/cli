// SPDX-License-Identifier: GPL-3.0-or-later

//! Parser sink state and bounded record accounting.

use crate::parse::payload::PayloadCapture;

use super::summary::ParseSummary;

/// Parser sink with a hard record limit.
pub struct ParseSink {
    max_events: usize,
    lines: Vec<String>,
    total: usize,
    pub(super) dcs: PayloadCapture,
    pub(super) apc: PayloadCapture,
}

impl ParseSink {
    /// Creates a sink that records at most `max_events` lines.
    #[must_use]
    pub fn new(max_events: usize) -> Self {
        Self {
            max_events,
            lines: Vec::new(),
            total: 0,
            dcs: PayloadCapture::new(),
            apc: PayloadCapture::new(),
        }
    }

    /// Consumes the sink and returns recorded lines and counters.
    #[must_use]
    pub fn into_summary(self) -> ParseSummary {
        let shown = self.lines.len();
        ParseSummary {
            lines: self.lines,
            total: self.total,
            truncated: self.total > shown,
        }
    }

    pub(super) fn record(&mut self, line: String) {
        self.total = self.total.saturating_add(1);
        if self.lines.len() < self.max_events {
            self.lines.push(line);
        }
    }
}
