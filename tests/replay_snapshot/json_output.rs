// SPDX-License-Identifier: GPL-3.0-or-later

use super::invocation::ok;

#[test]
fn json_shape_and_optional_arrays() {
    let output = ok(&["replay", "--cols", "5", "--rows", "2", "--json"], b"hi");
    assert_eq!(
        output.stdout,
        "{\"cols\":5,\"rows\":2,\"cursor\":{\"row\":0,\"col\":2},\"alt\":false,\
         \"scrollback\":0,\"screen\":[\"hi\",\"\"]}\n"
    );

    let full = ok(
        &[
            "replay",
            "--cols",
            "4",
            "--rows",
            "1",
            "--json",
            "--raw-rows",
            "--events",
            "--replies",
        ],
        b"hi",
    );
    assert_eq!(
        full.stdout,
        "{\"cols\":4,\"rows\":1,\"cursor\":{\"row\":0,\"col\":2},\"alt\":false,\
         \"scrollback\":0,\"screen\":[\"hi  \"],\"events\":[],\"replies\":[]}\n"
    );
}
