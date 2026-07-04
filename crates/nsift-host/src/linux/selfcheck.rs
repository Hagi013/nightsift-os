//! 環境前提の検証(`nsift __selfcheck`)。
//!
//! nightsiftOSのsandboxは unprivileged userns + userns内OverlayFS(userxattr)に
//! 依存する(ADR-0003)。このモジュールはその前提が成立するかを実際に
//! 「userns作成 → overlayマウント → 書き込み → upperdirに現れる」で検証する。
//!
//! 注意: `unshare(CLONE_NEWUSER)` はマルチスレッドプロセスではEINVALで失敗する。
//! この関数は必ずスレッド生成前のCLIプロセスから呼ぶこと(テストからは実バイナリを
//! 子プロセス起動する)。

use std::fmt::Write as _;
use std::path::Path;

use rustix::mount::{MountFlags, MountPropagationFlags, UnmountFlags};
use rustix::thread::UnshareFlags;

/// 検証ステップ。失敗レポートで「どこまで通ったか」を示すのに使う。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    UnshareUserAndMountNs,
    WriteIdMaps,
    MakeMountsPrivate,
    MountOverlayUserxattr,
    WriteThroughOverlay,
    UpperdirReflectsWrite,
}

impl Step {
    pub fn describe(self) -> &'static str {
        match self {
            Step::UnshareUserAndMountNs => "unshare(CLONE_NEWUSER | CLONE_NEWNS)",
            Step::WriteIdMaps => "uid_map/gid_map の書き込み (setgroups=deny)",
            Step::MakeMountsPrivate => "mount propagation の遮断 (rprivate)",
            Step::MountOverlayUserxattr => "userns内 overlay マウント (userxattr)",
            Step::WriteThroughOverlay => "overlay 経由のファイル書き込み",
            Step::UpperdirReflectsWrite => "upperdir への書き込み反映確認",
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("selfcheck failed at [{}]: {source}\n{guidance}", step.describe())]
pub struct SelfcheckError {
    pub step: Step,
    #[source]
    pub source: std::io::Error,
    pub guidance: String,
}

fn fail(step: Step, source: impl Into<std::io::Error>) -> SelfcheckError {
    let source = source.into();
    SelfcheckError {
        guidance: guidance_for(step, &source),
        step,
        source,
    }
}

/// 失敗ステップとerrnoから、環境側の是正手順を組み立てる。
fn guidance_for(step: Step, err: &std::io::Error) -> String {
    let mut g = String::from("考えられる原因と対処:\n");
    match step {
        Step::UnshareUserAndMountNs => {
            if err.raw_os_error() == Some(rustix::io::Errno::INVAL.raw_os_error()) {
                let _ = writeln!(
                    g,
                    "  - マルチスレッドプロセスからのunshareはEINVALになります。\
                     __selfcheckはスレッド生成前に呼んでください(実装バグの可能性)"
                );
            }
            let _ = writeln!(
                g,
                "  - Ubuntu 23.10+/24.04: sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0\n\
                 - Debian系: sudo sysctl -w kernel.unprivileged_userns_clone=1\n\
                 - 上記を /etc/sysctl.d/99-nsift.conf に永続化することを推奨"
            );
        }
        Step::MountOverlayUserxattr => {
            let _ = writeln!(
                g,
                "  - userns内のOverlayFSマウントには kernel 5.11+ が必要です (uname -r で確認)\n\
                 - `userxattr` オプション非対応のカーネル/FSの可能性があります\n\
                 - upperdir/workdir が同一ファイルシステム上にあるか確認してください"
            );
        }
        _ => {
            let _ = writeln!(
                g,
                "  - 予期しない失敗です。カーネルバージョンとdmesgを確認してください"
            );
        }
    }
    g
}

/// 検証本体。成功時は通過したステップ列を返す。
///
/// 呼び出しプロセス自身が userns/mountns に入る(以後プロセスを続行する用途には使わない)。
pub fn run(scratch: &Path) -> Result<Vec<Step>, SelfcheckError> {
    let mut passed = Vec::new();

    // unshare前にホスト側のuid/gidを記録しておく(map書き込みに使う)
    let uid = rustix::process::getuid().as_raw();
    let gid = rustix::process::getgid().as_raw();

    // 1. userns + mountns
    // SAFETY: このプロセスはシングルスレッドで(呼び出し規約はモジュールdoc参照)、
    // unshare後はselfcheckを終えて即exitする。共有fs状態への影響はない。
    unsafe { rustix::thread::unshare_unsafe(UnshareFlags::NEWUSER | UnshareFlags::NEWNS) }
        .map_err(|e| fail(Step::UnshareUserAndMountNs, e))?;
    passed.push(Step::UnshareUserAndMountNs);

    // 2. 自プロセスのid map(順序が重要: setgroups=deny → gid_map → uid_map)
    write_id_maps(uid, gid).map_err(|e| fail(Step::WriteIdMaps, e))?;
    passed.push(Step::WriteIdMaps);

    // 3. propagation遮断: raw unshareは共有伝播を引き継ぐため、
    //    以後のマウントがホスト側へ漏れないことをここで保証する
    rustix::mount::mount_change(
        "/",
        MountPropagationFlags::PRIVATE | MountPropagationFlags::REC,
    )
    .map_err(|e| fail(Step::MakeMountsPrivate, e))?;
    passed.push(Step::MakeMountsPrivate);

    // 4. overlayマウント(lower/upper/work/merged を scratch 下に用意)
    let lower = scratch.join("lower");
    let upper = scratch.join("upper");
    let work = scratch.join("work");
    let merged = scratch.join("merged");
    for d in [&lower, &upper, &work, &merged] {
        std::fs::create_dir_all(d).map_err(|e| fail(Step::MountOverlayUserxattr, e))?;
    }
    let opts = std::ffi::CString::new(format!(
        "lowerdir={},upperdir={},workdir={},userxattr",
        lower.display(),
        upper.display(),
        work.display()
    ))
    .expect("mount options contain no NUL");
    rustix::mount::mount("overlay", &merged, "overlay", MountFlags::empty(), &*opts)
        .map_err(|e| fail(Step::MountOverlayUserxattr, e))?;
    passed.push(Step::MountOverlayUserxattr);

    // 5-6. merged越しの書き込みがupperdirに現れること
    let result = (|| {
        std::fs::write(merged.join("probe.txt"), b"nightsift selfcheck")
            .map_err(|e| fail(Step::WriteThroughOverlay, e))?;
        passed.push(Step::WriteThroughOverlay);

        let in_upper = upper.join("probe.txt");
        if !in_upper.exists() {
            return Err(fail(
                Step::UpperdirReflectsWrite,
                std::io::Error::other(format!("{} が存在しない", in_upper.display())),
            ));
        }
        passed.push(Step::UpperdirReflectsWrite);
        Ok(())
    })();

    // 成否に関わらずunmountを試みる(namespaceごと消えるので失敗しても実害はない)
    let _ = rustix::mount::unmount(&merged, UnmountFlags::DETACH);

    result.map(|()| passed)
}

/// setgroups=deny → gid_map → uid_map の順で自プロセスのid mapを書く。
/// 外側のuid/gidを同値でマップし、ファイル所有権の見た目を保つ。
fn write_id_maps(uid: u32, gid: u32) -> std::io::Result<()> {
    std::fs::write("/proc/self/setgroups", "deny")?;
    std::fs::write("/proc/self/gid_map", format!("{gid} {gid} 1"))?;
    std::fs::write("/proc/self/uid_map", format!("{uid} {uid} 1"))?;
    Ok(())
}
