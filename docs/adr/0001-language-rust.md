# ADR-0001: 実装言語をRustにする

日付: 2026-07-04 / 状態: 採択

## 背景
DESIGN.md未決事項でGo/Rustが有力候補だった。本プロジェクトの核は
unshare/mount/seccomp等のsyscall直叩きと「bypass不能な強制」の正しさ。

## 決定
Rust(edition 2024)。

## 理由
- fork+pre_exec間の安全性、seccomp適用、mount new API(open_tree/mount_setattr)等の
  低レベル制御でGoのランタイム(マルチスレッド前提、CLONE_NEWUSERとの相性)が障害になる
- 「署名検証済み型を経ないとexecutorに渡せない」等、強制を型で表現できる
- rustix/seccompiler/ratatui等、必要なエコシステムが揃っている

## 影響
- クレート構成は nsift → nsift-host → nsift-core の一方向依存(ADR-0002参照)
