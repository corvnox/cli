// SPDX-License-Identifier: GPL-3.0-or-later

//! Recorded parser callback summary.

/// Result of parsing one input stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseSummary {
    /// Recorded event lines (at most `max_events`).
    pub lines: Vec<String>,
    /// Total callback records observed, including skipped ones.
    pub total: usize,
    /// Whether records were omitted after the limit.
    pub truncated: bool,
}
