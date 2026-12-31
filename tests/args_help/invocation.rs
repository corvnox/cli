// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_cli::{CliError, Output, execute};

pub(super) fn exec(args: &[&str], stdin: &[u8]) -> Result<Output, CliError> {
    let owned: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    execute(&owned, stdin)
}

pub(super) fn usage_error(args: &[&str]) -> String {
    let error = exec(args, b"").expect_err("command must fail");
    assert_eq!(error.exit_code(), 2);
    error.to_string()
}
