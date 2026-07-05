# M0 設計メモ: 開発環境 + CI + スキャフォールド

> 図はmermaid。GitHub / JetBrains IDE(Markdownプレビュー)でレンダリングされる。

## ゴール

「Linux固有機能(userns/OverlayFS)がこの開発環境で本当に動く」を最初に検証し、
以後のマイルストーンが乗る土台(workspace / VM / CI / テスト規約)を作る。

## コンポーネント構成(M0時点)

```mermaid
graph TD
    subgraph "crates/ (依存は一方向のみ)"
        BIN["nsift (bin)<br/>clap CLI<br/>cmd/selfcheck.rs"]
        HOST["nsift-host (lib)<br/>store.rs: セッション置き場のパス解決<br/>linux/selfcheck.rs: 環境前提の検証"]
        CORE["nsift-core (lib)<br/>session.rs: セッション状態機械<br/>(I/OなしLinux依存なし = macOSでテスト可)"]
    end
    BIN --> HOST --> CORE

    TEST_E2E["tests/cli.rs (全OS)<br/>tests/smoke_selfcheck.rs (Linuxのみ)"] -.実バイナリを子プロセス起動.-> BIN
```

**なぜこの分割か**: 「強制の正しさ」を型とロジックで表現する部分(core)を
Linux固有のsyscall層(host)から分離する。coreはmacOSで秒でテストが回り、
hostのLinux固有部は `cargo check --target aarch64-unknown-linux-gnu` でコンパイル検証
+ VM/CIで実行検証する。

## セッション状態機械(nsift-core/src/session.rs)

アクション=トランザクション(DESIGN.md §3)の核。**終端状態からの遷移は型レベルで存在しない**。

```mermaid
stateDiagram-v2
    [*] --> Speculative : nsift run(M1で実装)
    Speculative --> Committed : transition_to(Committed)<br/>承認 → lowerへマージ
    Speculative --> Discarded : transition_to(Discarded)<br/>却下 → レイヤーごと破棄
    Committed --> [*]
    Discarded --> [*]

    note right of Speculative
        upperdirに変更が溜まっている状態。
        他の全遷移はErr(InvalidTransition)
    end note
```

## selfcheckのシーケンス(nsift __selfcheck)

M1以降のsandboxが依存する環境前提を、実際にやってみて検証する。
**このシーケンスの1〜4は、M1の `nsift run` のsandbox構築とほぼ同じ手順**
(M1ではさらに netns / pivot_root / overlay先がscopeディレクトリになる)。

```mermaid
sequenceDiagram
    participant U as ユーザー/テスト
    participant CLI as nsift (bin)
    participant SC as nsift-host<br/>linux/selfcheck
    participant K as Linuxカーネル

    U->>CLI: nsift __selfcheck
    Note over CLI: スレッド生成前に呼ぶこと<br/>(unshareはマルチスレッドでEINVAL)
    CLI->>SC: run(scratch_dir)
    SC->>K: ① unshare(NEWUSER | NEWNS)
    Note over SC,K: 以後このプロセスは新しい<br/>userns+mountnsの「中」
    SC->>K: ② /proc/self/{setgroups,gid_map,uid_map} 書き込み
    Note over SC,K: 順序が重要: deny→gid→uid。<br/>外のuid/gidを同値マップ
    SC->>K: ③ mount_change("/", PRIVATE|REC)
    Note over SC,K: マウントがホストへ漏れない保証
    SC->>K: ④ mount("overlay", merged, "userxattr,...")
    Note over SC,K: root不要。usernsの中では<br/>CAP_SYS_ADMINを持つため
    SC->>K: ⑤ merged/probe.txt へ write
    SC->>SC: ⑥ upper/probe.txt の存在確認
    SC-->>CLI: Ok([通過した6ステップ]) or<br/>Err(どこで失敗+是正手順)
    CLI-->>U: "all 6 checks passed" / sysctl案内
```

**設計判断**: 失敗時に「どのステップで・なぜ・どう直すか」(例: Ubuntu 24.04の
AppArmor sysctl)を返す。環境問題を数秒で切り分けるための投資。

## テスト規約(以後全マイルストーン共通)

| 層 | 場所 | 実行環境 |
|---|---|---|
| 単体 | 各クレートの `#[cfg(test)]` | macOS / VM / CI |
| 結合=E2E | `crates/nsift/tests/*.rs`、実バイナリを `assert_cmd` で子プロセス起動 | VM / CI(Linux限定は `#![cfg(target_os = "linux")]`) |

結合テストが実バイナリ起動なのは、`unshare(CLONE_NEWUSER)` がマルチスレッドの
テストランナー内で使えないというカーネル制約のため(ADR-0003)。

## 開発環境(M0-4〜)

- **Lima VM**: x86_64版lima(Rosetta環境)でまず試す。QEMU完全エミュレーションのため
  遅い可能性 → 実測して遅すぎればarm64版limaへ切り替え(ADR候補)
- **justfile**: `just test`(macOS単体) / `just lint` / `just check-linux`(クロスチェック) /
  `just vm-test`(Lima内で全テスト)
- **CI**: GitHub Actions。lint / test-linux(ubuntu-24.04 + sysctl) / test-macos
