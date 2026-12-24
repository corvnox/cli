// SPDX-License-Identifier: GPL-3.0-or-later

#![forbid(unsafe_code)]

use std::io::{self, Write};

fn main() {
    let mut args = Vec::new();
    for arg in std::env::args_os().skip(1) {
        match arg.into_string() {
            Ok(text) => args.push(text),
            Err(_) => {
                let _ = writeln!(
                    io::stderr(),
                    "corvnox: error: arguments must be valid UTF-8"
                );
                std::process::exit(2);
            }
        }
    }

    let stdin = io::stdin();
    let mut input = stdin.lock();
    let code = match corvnox_cli::run(&args, &mut input) {
        Ok(output) => write_output(&output),
        Err(error) => {
            let _ = writeln!(io::stderr(), "{error}");
            error.exit_code()
        }
    };
    if code != 0 {
        std::process::exit(i32::from(code));
    }
}

fn write_output(output: &corvnox_cli::Output) -> u8 {
    let mut stdout = io::stdout().lock();
    let mut stderr = io::stderr().lock();
    let mut ok = true;
    if !output.stdout.is_empty() {
        ok = stdout
            .write_all(output.stdout.as_bytes())
            .and_then(|()| stdout.flush())
            .is_ok()
            && ok;
    }
    if !output.stderr.is_empty() {
        ok = stderr
            .write_all(output.stderr.as_bytes())
            .and_then(|()| stderr.flush())
            .is_ok()
            && ok;
    }
    if ok { 0 } else { 1 }
}
