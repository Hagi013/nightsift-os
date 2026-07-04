//! `nsift __selfcheck` — sandbox前提(userns + userns内overlay)の検証。

#[cfg(target_os = "linux")]
pub fn run() -> anyhow::Result<()> {
    let scratch = tempdir()?;
    match nsift_host::linux::selfcheck::run(&scratch) {
        Ok(passed) => {
            for step in &passed {
                println!("ok: {}", step.describe());
            }
            println!("selfcheck: all {} checks passed", passed.len());
            let _ = std::fs::remove_dir_all(&scratch);
            Ok(())
        }
        Err(e) => {
            let _ = std::fs::remove_dir_all(&scratch);
            Err(e.into())
        }
    }
}

#[cfg(target_os = "linux")]
fn tempdir() -> anyhow::Result<std::path::PathBuf> {
    // unshare前のプロセスで使う依存を最小に保つため手作りする(pidで衝突回避)
    let dir = std::env::temp_dir().join(format!("nsift-selfcheck-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[cfg(not(target_os = "linux"))]
pub fn run() -> anyhow::Result<()> {
    anyhow::bail!(
        "selfcheck はLinux専用です(unprivileged userns / OverlayFS が必要)。\n\
         macOSでは Lima VM 内で実行してください: just vm-test"
    );
}
