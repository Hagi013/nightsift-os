# ADR-0003: root不使用、unprivileged usernsで強制を実現

日付: 2026-07-04 / 状態: 採択

## 背景
OverlayFSマウントやnamespace作成には従来root(CAP_SYS_ADMIN)が必要とされてきた。
特権の扱いは開発速度・テスト容易性・安全性の全てに影響する。

## 決定
MVP全期間でrootを一切使わない。unprivileged user namespace + userns内OverlayFS
(kernel 5.11+, `userxattr` オプション)で投機実行sandboxを構築する。
mountはrustixによるsyscall直叩き(unshare(1)委譲・fuse-overlayfsは不採用)。

## 理由
- CAP_SYS_ADMINは名前空間内でのみ有効。「信頼レイヤーが下」の構造は
  「commit判断プロセスが名前空間の外にいる」ことで実現でき、rootは不要
- root不要ならテストがCI(GitHub Actions)でそのまま動き、開発ループが速い
- 外部コマンド委譲はspawn_agentプリミティブ(budget/pidns/seccomp統合)への
  成長時に必ず書き直しになる

## 影響
- Ubuntu 24.04では `kernel.apparmor_restrict_unprivileged_userns=0` が必要
  (Lima provisionとCI冒頭stepで明示設定)
- `unshare(CLONE_NEWUSER)` はマルチスレッドプロセスでEINVAL
  → 結合テストは常に実バイナリを子プロセス起動(結合がE2Eを兼ねる)
- 環境前提は `nsift __selfcheck` で常時検証する
