# CLAUDE.md

## このプロジェクトについて

**nightsiftOS** — 人間と自律エージェントが共存するエージェントネイティブOSを、Linux上の
特権ユーザーランド層として実装するプロジェクト。カーネルは書かない。
名前の由来は night + sift(夜間にエージェントの試行をふるいにかけ、朝には選別済みの提案が残る)。
不可逆操作が通るcommit境界のサブシステムは "airlock" と呼ぶ。

**必読: `docs/DESIGN.md`** — 全設計決定とその根拠。実装判断に迷ったらまずここに立ち返る。

## 設計原理(要約)

- 一言: 「一人が十人分の主体性を持てるOS」「信頼を構造で作り、構造があるから速い」
- ターゲット: 人間+自律エージェント共存(人間の不在が一級の状態)
- 基底抽象: capability + append-onlyログ。ログが一次データ、状態は導出物
- アクション=トランザクション。ローカルは投機実行、外部副作用はintent logに溜めてcommit境界で実行
- エージェントは計画を生成する純粋関数、OSが唯一の副作用実行者
- 強制(capability, commit境界, verifier分離)は下のレイヤーへ、ポリシー(compaction, ループ中身)は上へ
- verifierはエージェントと別プロセス・別権限。verifierがcommitへの署名権を持つ

## MVP構成

1. OverlayFSによるアクション単位の書き込みレイヤー(投機実行/undo)
2. seccomp/namespaceによるsandboxと外向きI/O遮断(書き込みバリア)
3. intent logデーモン(意図の蓄積→commit時の冪等実行)
4. 朝のdiff TUI(night logのapprove/reject)

## 開発の進め方

- **作業開始時は `docs/ROADMAP.md` 冒頭の「▶ NOW」を確認する。** マイルストーン完了時にNOW行と
  チェックボックスを更新する。ROADMAPが「今何をやっているか」の単一情報源
- マイルストーン着手時に `docs/milestones/M<n>/requirements.md` + `design.md` を書いてから実装する
- アーキテクチャ上の決定は `docs/adr/` に短いADRとして記録する
- テストはTDD。nsift-coreの単体はmacOSで走る。Linux固有の結合/E2Eは実バイナリを
  子プロセス起動する形で書き(usernsの制約)、`just vm-test`(Lima VM)とCIで検証する

## 開発上の注意

- パフォーマンス最適化よりも「bypass不能な強制」の正しさを優先する
  (支配的レイテンシはLLM推論なのでμs単位の最適化は無意味)
- 不可逆操作(クラス3副作用)がcommit境界を迂回できるパスを絶対に作らない
- エージェント本体のプロセスにverifierやintent log実行のcapabilityを持たせない
- スキーマやインターフェースを決めたら docs/DESIGN.md の未決事項を更新する
