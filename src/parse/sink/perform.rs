// SPDX-License-Identifier: GPL-3.0-or-later

//! `Perform` trait wiring delegating callbacks to sink handlers.

use corvnox_vt::{Params, Perform};

use super::state::ParseSink;

impl Perform for ParseSink {
    fn print(&mut self, ch: char) {
        self.on_print(ch);
    }

    fn execute(&mut self, byte: u8) {
        self.on_execute(byte);
    }

    fn csi_dispatch(
        &mut self,
        params: &Params,
        intermediates: &[u8],
        private: Option<u8>,
        final_byte: u8,
    ) {
        self.on_csi(params, intermediates, private, final_byte);
    }

    fn esc_dispatch(&mut self, intermediates: &[u8], final_byte: u8) {
        self.on_esc(intermediates, final_byte);
    }

    fn osc_dispatch(&mut self, number: u32, payload: &[u8]) {
        self.on_osc(number, payload);
    }

    fn dcs_hook(
        &mut self,
        params: &Params,
        intermediates: &[u8],
        private: Option<u8>,
        final_byte: u8,
    ) {
        self.on_dcs_hook(params, intermediates, private, final_byte);
    }

    fn dcs_put(&mut self, byte: u8) {
        self.on_dcs_put(byte);
    }

    fn dcs_unhook(&mut self) {
        self.on_dcs_end("dcs_unhook");
    }

    fn dcs_abort(&mut self) {
        self.on_dcs_end("dcs_abort");
    }

    fn apc_start(&mut self) {
        self.on_apc_start();
    }

    fn apc_put(&mut self, byte: u8) {
        self.on_apc_put(byte);
    }

    fn apc_end(&mut self) {
        self.on_apc_end("apc_end");
    }

    fn apc_abort(&mut self) {
        self.on_apc_end("apc_abort");
    }
}
