//! セッション置き場のパス解決。
//!
//! セッション状態は全てディスクに永続化される(ADR-0002: デーモンレス)。
//! `NSIFT_DATA_DIR` はテスト・開発時の隔離用オーバーライド。

use std::path::PathBuf;

use nsift_core::session::SessionId;

/// データディレクトリを解決する。優先順: `NSIFT_DATA_DIR` > `$HOME/.local/share/nsift`。
pub fn data_dir() -> Option<PathBuf> {
    resolve_data_dir(std::env::var_os("NSIFT_DATA_DIR"), std::env::var_os("HOME"))
}

/// 環境値を引数に取る純粋なパス解決(単体テスト用の継ぎ目)。
fn resolve_data_dir(
    override_dir: Option<std::ffi::OsString>,
    home: Option<std::ffi::OsString>,
) -> Option<PathBuf> {
    if let Some(dir) = override_dir {
        return Some(PathBuf::from(dir));
    }
    home.map(|h| PathBuf::from(h).join(".local/share/nsift"))
}

/// セッションディレクトリ: `<data_dir>/sessions/<ulid>/`。
/// この下に meta.json / upper/ / work/ / cmd.log が置かれる(M1で実装)。
pub fn session_dir(data_dir: &std::path::Path, id: SessionId) -> PathBuf {
    data_dir.join("sessions").join(id.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn override_takes_precedence_over_home() {
        let dir = resolve_data_dir(Some("/custom".into()), Some("/home/u".into()));
        assert_eq!(dir, Some(PathBuf::from("/custom")));
    }

    #[test]
    fn falls_back_to_xdg_data_under_home() {
        let dir = resolve_data_dir(None, Some("/home/u".into()));
        assert_eq!(dir, Some(PathBuf::from("/home/u/.local/share/nsift")));
    }

    #[test]
    fn session_dir_is_under_sessions() {
        let id = SessionId::generate();
        let dir = session_dir(std::path::Path::new("/data"), id);
        assert_eq!(dir, PathBuf::from(format!("/data/sessions/{id}")));
    }
}
