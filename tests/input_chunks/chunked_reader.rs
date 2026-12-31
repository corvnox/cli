// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Read;

pub(super) struct ChunkedReader<'a> {
    pub(super) data: &'a [u8],
    pub(super) step: usize,
    pub(super) position: usize,
}

impl Read for ChunkedReader<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if self.position >= self.data.len() || buffer.is_empty() {
            return Ok(0);
        }
        let remaining = self.data.get(self.position..).unwrap_or(&[]);
        let take = remaining.len().min(self.step).min(buffer.len());
        let Some(source) = remaining.get(..take) else {
            return Ok(0);
        };
        let Some(target) = buffer.get_mut(..take) else {
            return Ok(0);
        };
        target.copy_from_slice(source);
        self.position += take;
        Ok(take)
    }
}
