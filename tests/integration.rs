use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("anchor_zen")
        .unwrap()
        .assert()
        .success();
}