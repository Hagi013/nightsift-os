//! 環境前提スモークテスト(Linux限定)。
//!
//! userns + userns内overlay(userxattr)が成立することを実バイナリ経由で検証する。
//! `unshare(CLONE_NEWUSER)` はマルチスレッドの `cargo test` プロセス内では
//! 必ずEINVALになるため、テストは常に実バイナリを子プロセスとして起動する。
//! このテストが落ちる環境では M1 以降のsandboxは動かない
//! (Ubuntu 24.04: `sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0`)。

#![cfg(target_os = "linux")]

use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn userns_and_overlay_are_available() {
    Command::cargo_bin("nsift")
        .unwrap()
        .arg("__selfcheck")
        .assert()
        .success()
        .stdout(predicate::str::contains("all 6 checks passed"));
}
