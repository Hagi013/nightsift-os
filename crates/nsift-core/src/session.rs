//! セッション = アクション単位のトランザクション。
//!
//! DESIGN.md §3: アクション開始時に書き込みレイヤーを積み、
//! 承認でcommit、却下でレイヤーごと破棄する。

use serde::{Deserialize, Serialize};

/// セッション識別子。ULIDなので時刻順ソートがそのままセッション一覧の順序になる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SessionId(pub ulid::Ulid);

impl SessionId {
    pub fn generate() -> Self {
        Self(ulid::Ulid::new())
    }
}

impl std::fmt::Display for SessionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::str::FromStr for SessionId {
    type Err = ulid::DecodeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.parse()?))
    }
}

/// セッションの状態。遷移は Speculative → Committed | Discarded のみ。
/// commit/discard済みセッションが再び動き出すパスは存在しない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionStatus {
    /// 投機実行中または投機実行済み(未承認)。upperdirに変更が溜まっている
    Speculative,
    /// 承認され、変更がlower(実スコープ)へマージ済み
    Committed,
    /// 却下され、レイヤーごと破棄済み
    Discarded,
}

/// 不正な状態遷移。
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("invalid session transition: {from:?} -> {to:?}")]
pub struct InvalidTransition {
    pub from: SessionStatus,
    pub to: SessionStatus,
}

impl SessionStatus {
    /// 状態遷移を検証する。終端状態(Committed/Discarded)からの遷移は常に拒否。
    pub fn transition_to(self, to: SessionStatus) -> Result<SessionStatus, InvalidTransition> {
        use SessionStatus::*;
        match (self, to) {
            (Speculative, Committed) | (Speculative, Discarded) => Ok(to),
            (from, to) => Err(InvalidTransition { from, to }),
        }
    }

    /// 終端状態か(以後一切の操作を受け付けない)。
    pub fn is_terminal(self) -> bool {
        !matches!(self, SessionStatus::Speculative)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use SessionStatus::*;

    #[test]
    fn speculative_can_commit_or_discard() {
        assert_eq!(Speculative.transition_to(Committed), Ok(Committed));
        assert_eq!(Speculative.transition_to(Discarded), Ok(Discarded));
    }

    #[test]
    fn terminal_states_reject_all_transitions() {
        for from in [Committed, Discarded] {
            for to in [Speculative, Committed, Discarded] {
                assert!(
                    from.transition_to(to).is_err(),
                    "{from:?} -> {to:?} must fail"
                );
            }
        }
        // Speculative → Speculative も不正(遷移ではない)
        assert!(Speculative.transition_to(Speculative).is_err());
    }

    #[test]
    fn session_ids_sort_by_creation_time() {
        let a = SessionId::generate();
        std::thread::sleep(std::time::Duration::from_millis(2));
        let b = SessionId::generate();
        assert!(a.0 < b.0);
    }

    #[test]
    fn session_id_roundtrips_via_string_and_json() {
        let id = SessionId::generate();
        let parsed: SessionId = id.to_string().parse().unwrap();
        assert_eq!(id, parsed);

        let json = serde_json::to_string(&id).unwrap();
        let from_json: SessionId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, from_json);
    }

    #[test]
    fn status_serializes_snake_case() {
        assert_eq!(
            serde_json::to_string(&Speculative).unwrap(),
            "\"speculative\""
        );
    }
}
