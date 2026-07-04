//! CLI基本動作のE2E(全OS共通)。

use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn version_prints_name_and_version() {
    Command::cargo_bin("nsift")
        .unwrap()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::starts_with("nsift "));
}

#[test]
fn unknown_subcommand_fails() {
    Command::cargo_bin("nsift")
        .unwrap()
        .arg("no-such-command")
        .assert()
        .failure();
}
