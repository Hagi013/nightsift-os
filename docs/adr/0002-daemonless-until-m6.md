# ADR-0002: M1〜M5はデーモンレス、nsiftdはM6で導入

日付: 2026-07-04 / 状態: 採択

## 背景
MVP構成に「intent logデーモン」があるが、最初からデーモンを立てると
開発サイクル(小さく動くものを作る)が重くなる。

## 決定
M1〜M5は `nsift` CLI自身がオーケストレータ(fork+unshareする親、intent collector、
commit実行者)を兼ねる。常駐デーモン `nsiftd` は夜間自律実行が必要になるM6で導入する。

## 理由
- セッション状態を全てディスク(`~/.local/share/nsift/sessions/<ulid>/`)に永続化すれば、
  run と diff/commit/discard は別プロセス起動でよい(overlayマウントはrun中のみ存在し、
  upperdirは通常ディレクトリとして残る)
- 「強制の正しさ」はデーモンの有無と独立: commit判断プロセスが名前空間の外にいることで実現
- nsift-hostのAPIを共有するため、M6でのnsiftd移行は薄い

## 影響
- IPCメッセージ型はM6で `nsift-proto` に切り出す(それまでcoreに置く)
- asyncランタイムはM6まで導入しない(支配的レイテンシはLLM推論)
