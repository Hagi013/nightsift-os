use clap::{Parser, Subcommand};

/// nightsiftOS — 人間と自律エージェントが共存するための特権ユーザーランド層。
#[derive(Parser)]
#[command(name = "nsift", version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// 環境前提(unprivileged userns / userns内overlay)の検証。
    /// 内部利用のため非表示(CIとスモークテストが叩く)。
    #[command(name = "__selfcheck", hide = true)]
    Selfcheck,
}
