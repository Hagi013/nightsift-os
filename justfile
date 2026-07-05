# nightsiftOS 開発コマンド。`just --list` で一覧。

# デフォルト: macOSで速く回る単体テスト
default: test

# 単体テスト(nsift-coreの純粋ロジック中心。macOSでは Linux固有E2E は自動的にスキップ)
test:
    cargo test --workspace

# fmt + clippy(CIと同一基準)
lint:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings

fmt:
    cargo fmt --all

# macOSからLinuxターゲットのコンパイル検証(実行はしない。Linux固有部の型/APIエラーを即検出)
check-linux:
    cargo check --workspace --target x86_64-unknown-linux-gnu
    cargo check --workspace --target aarch64-unknown-linux-gnu

# ---- Lima VM(Linux固有機能の実行検証) ----

# VM作成+起動(初回のみ時間がかかる)
vm:
    limactl start --name=nsift --tty=false lima.yaml

vm-stop:
    limactl stop nsift

vm-shell:
    limactl shell nsift

# VM内で全テスト(Linux固有のE2E含む)。targetはVM内ローカルに分離(共有mountと混ぜない)
vm-test:
    limactl shell nsift -- bash -lc 'cd {{justfile_directory()}} && CARGO_TARGET_DIR=$HOME/nsift-target cargo test --workspace'

# VM内で環境前提の検証(userns / userns内overlay)
vm-selfcheck:
    limactl shell nsift -- bash -lc 'cd {{justfile_directory()}} && CARGO_TARGET_DIR=$HOME/nsift-target cargo run -q -p nsift -- __selfcheck'
