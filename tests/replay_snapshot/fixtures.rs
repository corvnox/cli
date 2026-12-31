// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

pub(super) fn temp_path(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("corvnox-cli-{}-{tag}.bin", std::process::id()))
}
