// SPDX-License-Identifier: GPL-3.0-or-later

//! Formatting and payload capture for DCS callbacks.

use corvnox_vt::Params;

use crate::output::escape::quote_bytes;
use crate::parse::format::{byte_field, optional_byte, params_field};

use super::state::ParseSink;

impl ParseSink {
    pub(super) fn on_dcs_hook(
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

    pub(super) fn on_dcs_put(&mut self, byte: u8) {
        self.dcs.push(byte);
    }

    pub(super) fn on_dcs_end(&mut self, name: &str) {
        self.record(format!(
            "{name} payload={} bytes={} truncated={}",
            quote_bytes(self.dcs.bytes()),
            self.dcs.total(),
            self.dcs.is_truncated()
        ));
    }
}
