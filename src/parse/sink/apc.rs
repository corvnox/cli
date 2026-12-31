// SPDX-License-Identifier: GPL-3.0-or-later

//! Formatting and payload capture for APC callbacks.

use crate::output::escape::quote_bytes;

use super::state::ParseSink;

impl ParseSink {
    pub(super) fn on_apc_start(&mut self) {
        self.apc.reset();
        self.record(String::from("apc_start"));
    }

    pub(super) fn on_apc_put(&mut self, byte: u8) {
        self.apc.push(byte);
    }

    pub(super) fn on_apc_end(&mut self, name: &str) {
        self.record(format!(
            "{name} payload={} bytes={} truncated={}",
            quote_bytes(self.apc.bytes()),
            self.apc.total(),
            self.apc.is_truncated()
        ));
    }
}
