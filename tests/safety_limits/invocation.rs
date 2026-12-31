// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_cli::{CliError, Output, execute};

pub(super) fn exec_owned(args: &[String], stdin: &[u8]) -> Result<Output, CliError> {
    execute(args, stdin)
}

pub(super) fn ok(args: &[&str], stdin: &[u8]) -> Output {
    let owned: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    execute(&owned, stdin).expect("command should succeed")
}
