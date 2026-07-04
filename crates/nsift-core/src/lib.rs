//! nightsiftOS 純粋ドメイン層。
//!
//! このクレートはI/OもLinux固有機能も持たない(macOSでも単体テストが走る)。
//! セッションの状態機械、changesetのモデル、intentの状態機械などの
//! 「強制の正しさ」を型とロジックで表現する場所。

pub mod session;
