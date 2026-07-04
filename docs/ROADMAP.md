# ROADMAP

> **▶ NOW: M0 — 開発環境 + CI + スキャフォールド**
>
> この行が「今何をやっているか」の単一情報源。マイルストーン完了時に更新する。

各マイルストーンは「動いて目に見えるもの」を必ず produce する。
着手時に `milestones/M<n>/requirements.md` + `design.md` を書いてから実装する
(要件整理 → 設計 → 実装のサイクル)。完了時に `retro.md`(5行でよい)。

## マイルストーン一覧

### M0: 開発環境 + CI + スキャフォールド
- [ ] docs/整備(DESIGN.md移動、ROADMAP、ADR-0001〜0003)
- [ ] Cargo workspace化(nsift-core / nsift-host / nsift)
- [ ] Lima VM(Ubuntu 24.04 + userns sysctl)+ justfile
- [ ] GitHub Actions(lint / test-linux / test-macos)
- [ ] `nsift __selfcheck` + userns/overlayスモークテスト

**DoD**: CI green。`just vm-test` がLima内で全テスト通過。スモークテストがCIとVM両方で通る。
**デモ**: VM内で `cargo test` が通る様子。

### M1: `nsift run` — overlay投機実行CLI
- [ ] `nsift run [--scope DIR] -- <cmd>`: userns+mountns+netns内でOverlayFS投機実行
- [ ] `nsift ls` / `nsift diff <id>` / `nsift commit <id>` / `nsift discard <id>`
- [ ] ネットワークはnetnsでデフォルト遮断(書き込みバリアはday 1から)

**DoD**: E2E群 — (a) `rm -rf` してもdiscardで無傷 (b) commitで変更反映(whiteout=削除含む)
(c) scope外書き込みがEROFS (d) sandbox内からの外部通信が失敗。
**デモ**: 「`nsift run -- sh -c 'rm -rf ./src'` → diff → discard で無傷」30秒デモ。

### M2: sandbox硬化
- [ ] pidns + 新規proc mount、seccompフィルタ、no_new_privs、rlimit
- [ ] escape-attemptテストスイート新設(以後全マイルストーンの回帰ゲート)

**DoD**: escapeスイート全パス。mount(2)拒否、外部通信即時失敗。

### M3: intent log(スキーマ設計 + 蓄積 + 冪等実行)
- [ ] 冒頭タスク: intentスキーマ設計 → `milestones/M3/design.md` + DESIGN.md未決事項更新
- [ ] sandbox内へのintent socket露出 + `nsift intent emit`、collector
- [ ] commit時のexecutor(コネクタ定義、ジャーナルで再実行安全)

**DoD**: intent経由の副作用がcommit後のみ発生 / executor中の `kill -9` → 再commitで二重実行なし /
discardでintent不実行。
**デモ**: 「commitした瞬間だけwebhookが1回飛ぶ。2回commitしても1回」。

### M4: 朝のdiff TUI `nsift review`
- [ ] ratatui: セッション一覧 + diff/intentタブ、a=approve、r=reject

**DoD**: キーボードだけで複数セッションを捌けるroundtrip(TestBackendで単体テスト)。
**デモ**: 「セッション5個をコーヒー片手に1分でレビュー」。

### M5: モックエージェント + verifier分離
- [ ] `nsift agent run --plan <plan.yaml>`(スクリプト化された偽エージェント)
- [ ] `nsift-verifier`: 別プロセス・ed25519署名。commitは署名検証必須化

**DoD**: 署名なしcommitが型レベルで不可能。エージェントがverifier鍵に触れないテスト。
**デモ**: 「テストを書き換えるplan → verifierがreject」(reward hacking防御の縮図)。

### M6: nsiftd + night mode = MVP完成
- [ ] `nsiftd` 常駐デーモン、`nsift night --goals goals.yaml`

**DoD**: 「goals投入 → デタッチ → 朝review → 承認分だけcommit+intent実行」のE2E通過。
デーモン再起動でセッション復元。
**デモ**: **キラーデモ**「寝る前にgoalsを置く → 朝、昨夜の提案が並ぶ → ふるいにかける」。

### M7〜: LLM統合
- [ ] plan生成をLLM(Claude API)に差し替え、budget(トークン/コスト/試行回数)の最小実装

## アーキテクチャ概要(合意済み)

- **M1〜M5はデーモンレス**: `nsift` CLI自身がオーケストレータ。セッションは
  `~/.local/share/nsift/sessions/<ulid>/` に永続化(ログが一次データ)
- **root不使用**: unprivileged userns。commit判断プロセスは名前空間の外 = bypass構造的に不能
- **クレート構成**: `nsift → nsift-host → nsift-core` の一方向依存。
  M5で `nsift-verifier`、M6で `nsiftd` + `nsift-proto` を分割(それまでやらない)
- **asyncランタイムなし**(M6で再評価。支配的レイテンシはLLM推論)
- 詳細な根拠は [DESIGN.md](DESIGN.md) と [adr/](adr/)
