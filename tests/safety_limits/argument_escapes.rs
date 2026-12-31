// SPDX-License-Identifier: GPL-3.0-or-later

use super::invocation::exec_owned;

#[test]
fn control_characters_in_arguments_are_escaped_in_errors() {
    let error = exec_owned(
        &[String::from("replay"), String::from("--bogus\x1b[31m")],
        b"",
    )
    .expect_err("unknown option must fail");
    let text = error.to_string();
    assert!(!text.contains('\x1b'));
    assert!(text.contains("\\x1b[31m"), "{text}");

    let error = exec_owned(
        &[
            String::from("replay"),
            String::from("--cols"),
            String::from("\x07bad"),
        ],
        b"",
    )
    .expect_err("bad value must fail");
    let text = error.to_string();
    assert!(!text.contains('\x07'));
    assert!(text.contains("\\x07bad"), "{text}");

    let path = format!(
        "{}/corvnox-missing-\x1b[31m",
        std::env::temp_dir().display()
    );
    let error =
        exec_owned(&[String::from("replay"), path], b"").expect_err("missing path must fail");
    let text = error.to_string();
    assert!(!text.contains('\x1b'));
    assert!(text.contains("\\x1b[31m"), "{text}");
}
