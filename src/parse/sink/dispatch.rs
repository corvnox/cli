// SPDX-License-Identifier: GPL-3.0-or-later

//! Formatting of print, execute, CSI, ESC and OSC callbacks.

use corvnox_vt::Params;

use crate::output::escape::quote_bytes;
use crate::parse::format::{bounded, byte_field, char_field, optional_byte, params_field};

use super::state::ParseSink;

impl ParseSink {
    pub(super) fn on_print(&mut self, ch: char) {
        self.record(format!("print {}", char_field(ch)));
    }

    pub(super) fn on_execute(&mut self, byte: u8) {
        self.record(format!("execute 0x{byte:02x}"));
    }

    pub(super) fn on_csi(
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

    pub(super) fn on_esc(&mut self, intermediates: &[u8], final_byte: u8) {
        self.record(format!(
            "esc intermediates={} final={}",
            quote_bytes(intermediates),
            byte_field(final_byte)
        ));
    }

    pub(super) fn on_osc(&mut self, number: u32, payload: &[u8]) {
        let (shown, truncated) = bounded(payload);
        self.record(format!(
            "osc number={number} payload={} truncated={truncated}",
            quote_bytes(shown)
        ));
    }
}
