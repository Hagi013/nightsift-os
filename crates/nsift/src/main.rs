mod cli;
mod cmd;

use clap::Parser;

fn main() -> anyhow::Result<()> {
    // 注意: __selfcheck(将来は__sandboxも)はunshareを行うため、
    // ここより前にスレッドを生成してはならない。
    let cli = cli::Cli::parse();
    match cli.command {
        cli::Command::Selfcheck => cmd::selfcheck::run(),
    }
}
