// SPDX-License-Identifier: GPL-3.0-or-later

use super::fixtures::temp_path;
use super::invocation::ok;

#[test]
fn input_can_come_from_dash_omitted_or_file() {
    let omitted = ok(&["replay", "--cols", "5", "--rows", "1"], b"same");
    let dash = ok(&["replay", "--cols", "5", "--rows", "1", "-"], b"same");
    assert_eq!(omitted.stdout, dash.stdout);
    assert_eq!(dash.stdout, "same\n");

    let path = temp_path("replay-fixture");
    std::fs::write(&path, b"file").expect("fixture write");
    let path_text = path.to_string_lossy().into_owned();
    let output = ok(&["replay", "--cols", "5", "--rows", "1", &path_text], b"");
    let _ = std::fs::remove_file(&path);
    assert_eq!(output.stdout, "file\n");
}
