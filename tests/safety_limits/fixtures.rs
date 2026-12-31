// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

pub(super) const MAX_INPUT: usize = 16 * 1024 * 1024;

pub(super) fn temp_path(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("corvnox-cli-{}-{tag}.bin", std::process::id()))
}
