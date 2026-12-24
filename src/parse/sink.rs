// SPDX-License-Identifier: GPL-3.0-or-later

//! `Perform` sink that records bounded parser callbacks.

use corvnox_vt::{Params, Perform};

use crate::output::escape::quote_bytes;
use crate::parse::format::{bounded, byte_field, char_field, optional_byte, params_field};
use crate::parse::payload::PayloadCapture;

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

/// Parser sink with a hard record limit.
pub struct ParseSink {
    max_events: usize,
    lines: Vec<String>,
    total: usize,
    dcs: PayloadCapture,
    apc: PayloadCapture,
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

    fn record(&mut self, line: String) {
        self.total = self.total.saturating_add(1);
        if self.lines.len() < self.max_events {
            self.lines.push(line);
        }
    }
}

impl Perform for ParseSink {
    fn print(&mut self, ch: char) {
        self.record(format!("print {}", char_field(ch)));
    }

    fn execute(&mut self, byte: u8) {
        self.record(format!("execute 0x{byte:02x}"));
    }

    fn csi_dispatch(
        &mut self,
        params: &Params,
        intermediates: &[u8],
        private: Option<u8>,
        final_byte: u8,
    ) {
        self.record(format!(
            "csi params={} intermediates={} private={} final={}",
            params_field(params),
            quote_bytes(intermediates),
            optional_byte(private),
            byte_field(final_byte)
        ));
    }

    fn esc_dispatch(&mut self, intermediates: &[u8], final_byte: u8) {
        self.record(format!(
            "esc intermediates={} final={}",
            quote_bytes(intermediates),
            byte_field(final_byte)
        ));
    }

    fn osc_dispatch(&mut self, number: u32, payload: &[u8]) {
        let (shown, truncated) = bounded(payload);
        self.record(format!(
            "osc number={number} payload={} truncated={truncated}",
            quote_bytes(shown)
        ));
    }

    fn dcs_hook(
        &mut self,
        params: &Params,
        intermediates: &[u8],
        private: Option<u8>,
        final_byte: u8,
    ) {
        self.dcs.reset();
        self.record(format!(
            "dcs_hook params={} intermediates={} private={} final={}",
            params_field(params),
            quote_bytes(intermediates),
            optional_byte(private),
            byte_field(final_byte)
        ));
    }

    fn dcs_put(&mut self, byte: u8) {
        self.dcs.push(byte);
    }

    fn dcs_unhook(&mut self) {
        self.record(format!(
            "dcs_unhook payload={} bytes={} truncated={}",
            quote_bytes(self.dcs.bytes()),
            self.dcs.total(),
            self.dcs.is_truncated()
        ));
    }

    fn dcs_abort(&mut self) {
        self.record(format!(
            "dcs_abort payload={} bytes={} truncated={}",
            quote_bytes(self.dcs.bytes()),
            self.dcs.total(),
            self.dcs.is_truncated()
        ));
    }

    fn apc_start(&mut self) {
        self.apc.reset();
        self.record(String::from("apc_start"));
    }

    fn apc_put(&mut self, byte: u8) {
        self.apc.push(byte);
    }

    fn apc_end(&mut self) {
        self.record(format!(
            "apc_end payload={} bytes={} truncated={}",
            quote_bytes(self.apc.bytes()),
            self.apc.total(),
            self.apc.is_truncated()
        ));
    }

    fn apc_abort(&mut self) {
        self.record(format!(
            "apc_abort payload={} bytes={} truncated={}",
            quote_bytes(self.apc.bytes()),
            self.apc.total(),
            self.apc.is_truncated()
        ));
    }
}
