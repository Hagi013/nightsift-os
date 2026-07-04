//! nightsiftOS Linux機構層。
//!
//! sandbox構築(unshare/mount/seccomp)、overlayのcommit/diff、session storeを持つ。
//! Linux固有部は `linux/` サブモジュールに隔離し、クレート自体はmacOSでも
//! コンパイルが通る(CLIのビルドと純粋部分のテストを止めないため)。

pub mod store;

#[cfg(target_os = "linux")]
pub mod linux;
