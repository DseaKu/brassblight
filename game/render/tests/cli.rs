//! Runs the program with bad arguments. It stops before it starts Bevy, so it needs no display.

use std::process::Command;

#[test]
fn sprites_without_screenshot_exits_with_code_2() {
    let out = Command::new(env!("CARGO_BIN_EXE_brassblight-render")).arg("--sprites").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains("--sprites works only with --screenshot PATH"), "{err}");
}
