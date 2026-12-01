//! `cargo xtask run`: builds Kinoteka and runs it, the same way on Windows and
//! Linux, as `scripts/run.ps1` and `scripts/run.sh` do.

use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::SystemTime;

pub const USAGE: &str = "usage: cargo xtask run [--release] [--screen=N] [--fullscreen] \
                         [--quit-after=SECS] [--mpv-dll=PATH] [FILE]";

/// What `cargo xtask run` was asked to do.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct RunArgs {
    pub release: bool,
    pub screen: Option<u32>,
    pub fullscreen: bool,
    pub quit_after: Option<u64>,
    /// Windows only: the libmpv to copy next to the executable.
    pub mpv_dll: Option<PathBuf>,
    pub file: Option<PathBuf>,
}

/// Parses `cargo xtask run`'s arguments. `--screen` defaults to 1 on Windows,
/// as `run.ps1` does; on Linux KWin's development rule places the window.
pub fn parse_args(args: &[String]) -> Result<RunArgs, String> {
    let mut a = RunArgs { screen: if cfg!(windows) { Some(1) } else { None }, ..RunArgs::default() };
    for arg in args {
        if arg == "--release" {
            a.release = true;
        } else if arg == "--fullscreen" {
            a.fullscreen = true;
        } else if let Some(v) = arg.strip_prefix("--screen=") {
            a.screen = Some(v.parse().map_err(|_| format!("invalid --screen value '{v}'"))?);
        } else if let Some(v) = arg.strip_prefix("--quit-after=") {
            a.quit_after = Some(v.parse().map_err(|_| format!("invalid --quit-after value '{v}'"))?);
        } else if let Some(v) = arg.strip_prefix("--mpv-dll=") {
            if !cfg!(windows) {
                return Err("--mpv-dll is for Windows only".into());
            }
            if v.is_empty() {
                return Err("--mpv-dll needs a path".into());
            }
            a.mpv_dll = Some(PathBuf::from(v));
        } else if arg.starts_with('-') {
            return Err(format!("unknown option: {arg}"));
        } else if a.file.is_some() {
            return Err(format!("only one file can be given: {arg}"));
        } else {
            a.file = Some(PathBuf::from(arg));
        }
    }
    Ok(a)
}

/// Kinoteka's arguments, in the order the scripts pass them.
pub fn app_args(a: &RunArgs) -> Vec<OsString> {
    let mut out = Vec::new();
    if let Some(n) = a.screen {
        out.push(format!("--screen={n}").into());
    }
    if a.fullscreen {
        out.push("--fullscreen".into());
    }
    if let Some(s) = a.quit_after {
        out.push(format!("--quit-after={s}").into());
    }
    if let Some(f) = &a.file {
        out.push(f.clone().into_os_string());
    }
    out
}

/// The variables in the output of `set` in `cmd`: `NAME=value` lines, split
/// at the first `=`; other lines are skipped.
#[cfg_attr(not(any(windows, test)), expect(dead_code, reason = "used on Windows only"))]
pub fn parse_env_dump(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| {
            let line = line.trim_end_matches('\r');
            let (name, value) = line.split_once('=')?;
            (!name.is_empty() && !name.contains(char::is_whitespace)).then(|| (name.to_string(), value.to_string()))
        })
        .collect()
}

#[cfg_attr(not(any(windows, test)), expect(dead_code, reason = "used on Windows only"))]
/// Text written as UTF-16LE, as `cmd /u` writes its built-in commands' output.
pub fn decode_utf16le(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes.as_chunks::<2>().0.iter().map(|&c| u16::from_le_bytes(c)).collect();
    String::from_utf16_lossy(&units)
}

/// Whether windeployqt must run: no stamp yet, or the executable is newer.
#[cfg_attr(not(any(windows, test)), expect(dead_code, reason = "used on Windows only"))]
pub fn needs_deploy(exe: SystemTime, stamp: Option<SystemTime>) -> bool {
    stamp.is_none_or(|stamp| exe > stamp)
}

/// Builds and runs Kinoteka; Kinoteka's exit code becomes the result.
pub fn run(root: &Path, mut a: RunArgs) -> Result<ExitCode, String> {
    if let Some(file) = &a.file {
        a.file = Some(std::path::absolute(file).map_err(|e| e.to_string())?);
    }

    #[cfg(target_os = "linux")]
    {
        let ok = Command::new(root.join("scripts/kwin-rule.sh"))
            .arg("status")
            .status()
            .map_err(|e| format!("scripts/kwin-rule.sh: {e}"))?
            .success();
        if !ok {
            eprintln!(
                "The KWin development rule is missing or out of date; \
                 run scripts/kwin-rule.sh install first."
            );
            return Ok(ExitCode::FAILURE);
        }
    }

    let mut build = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    build.current_dir(root).args(["build", "--package", "kinoteka"]);
    if a.release {
        build.arg("--release");
    }
    #[cfg(windows)]
    if env::var_os("KINOTEKA_DEV_ENV").is_none() {
        build.envs(windows::vs2022_env()?);
    }
    let qmake = qmake()?;
    build.env("QMAKE", &qmake);
    if !build.status().map_err(|e| format!("cargo build: {e}"))?.success() {
        return Err("cargo build failed".into());
    }

    let target = env::var_os("CARGO_TARGET_DIR").map(PathBuf::from).unwrap_or_else(|| root.join("target"));
    let out_dir = target.join(if a.release { "release" } else { "debug" });
    let exe = out_dir.join(format!("kinoteka{}", env::consts::EXE_SUFFIX));

    #[cfg(windows)]
    windows::deploy(root, &out_dir, &exe, &qmake, a.mpv_dll.as_deref())?;

    let mut app = Command::new(&exe);
    app.current_dir(root).args(app_args(&a));
    #[cfg(target_os = "linux")]
    // Qt logs to the journal when stderr is not a terminal; keep it on stderr.
    app.env("QT_FORCE_STDERR_LOGGING", "1");
    let status = app.status().map_err(|e| format!("{}: {e}", exe.display()))?;
    Ok(match status.code() {
        Some(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
        None => ExitCode::FAILURE,
    })
}

/// `QMAKE` if set; else the platform's default, which must exist on Windows.
fn qmake() -> Result<PathBuf, String> {
    if let Some(q) = env::var_os("QMAKE") {
        return Ok(q.into());
    }
    if cfg!(windows) {
        let q = PathBuf::from(r"C:\Qt\6.12.1\msvc2022_64\bin\qmake.exe");
        if !q.exists() {
            return Err(format!("qmake not found at {}", q.display()));
        }
        Ok(q)
    } else {
        Ok("qmake6".into())
    }
}

#[cfg(windows)]
mod windows {
    use super::{decode_utf16le, needs_deploy, parse_env_dump};
    use std::os::windows::process::CommandExt;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::{env, fs};

    /// The VS 2022 x64 C++ environment, as `dev-env.ps1` loads it: newer
    /// Visual Studio installs may be incomplete, so pick 2022 explicitly.
    pub fn vs2022_env() -> Result<Vec<(String, String)>, String> {
        let missing = || "Visual Studio 2022 C++ x64 build tools not found.".to_string();
        let program_files = env::var_os("ProgramFiles(x86)").ok_or_else(missing)?;
        let installer = PathBuf::from(program_files).join(r"Microsoft Visual Studio\Installer");
        let out = Command::new(installer.join("vswhere.exe"))
            .args([
                "-products",
                "*",
                "-version",
                "[17.0,18.0)",
                "-requires",
                "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
                "-latest",
                "-property",
                "installationPath",
            ])
            .output()
            .map_err(|_| missing())?;
        let vs = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if vs.is_empty() {
            return Err(missing());
        }
        let vcvars = Path::new(&vs).join(r"VC\Auxiliary\Build\vcvars64.bat");
        // vcvars itself calls vswhere.
        let path = env::var_os("PATH").unwrap_or_default();
        let mut paths = vec![installer];
        paths.extend(env::split_paths(&path));
        let out = Command::new("cmd")
            // /u: `set` writes UTF-16LE, not the OEM code page, so
            // non-ASCII paths (a user's name in TEMP, PATH) survive.
            .raw_arg(format!("/u /c \"\"{}\" >nul && set\"", vcvars.display()))
            .env("PATH", env::join_paths(paths).map_err(|e| e.to_string())?)
            .output()
            .map_err(|e| format!("vcvars64.bat: {e}"))?;
        if !out.status.success() {
            return Err(format!("{} failed", vcvars.display()));
        }
        Ok(parse_env_dump(&decode_utf16le(&out.stdout)))
    }

    /// Deploys Qt next to the executable when it changed, and copies libmpv.
    pub fn deploy(root: &Path, out_dir: &Path, exe: &Path, qmake: &Path, mpv_dll: Option<&Path>) -> Result<(), String> {
        let modified = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
        let stamp = out_dir.join(".windeployqt.stamp");
        let exe_time = modified(exe).ok_or_else(|| format!("{} is missing", exe.display()))?;
        if needs_deploy(exe_time, modified(&stamp)) {
            let windeployqt = qmake.with_file_name("windeployqt.exe");
            // cxx-qt links the release Qt libraries even in debug builds.
            let out = Command::new(&windeployqt)
                .args(["--release", "--no-translations", "--qmldir"])
                .arg(root.join("qml"))
                .arg(exe)
                .output()
                .map_err(|e| format!("{}: {e}", windeployqt.display()))?;
            if !out.status.success() {
                eprint!("{}", String::from_utf8_lossy(&out.stderr));
                return Err("windeployqt failed".into());
            }
            fs::write(&stamp, b"").map_err(|e| format!("{}: {e}", stamp.display()))?;
        }
        let dll = mpv_dll
            .map(Path::to_path_buf)
            .unwrap_or_else(|| root.join(r"third_party\mpv\windows-x86_64\bin\libmpv-2.dll"));
        fs::copy(&dll, out_dir.join("libmpv-2.dll")).map_err(|e| format!("{}: {e}", dll.display()))?;
        println!("libmpv: {}", dll.display());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parse_defaults() {
        let a = parse_args(&[]).unwrap();
        assert!(!a.release);
        assert!(!a.fullscreen);
        assert_eq!(a.file, None);
        assert_eq!(a.quit_after, None);
        assert_eq!(a.mpv_dll, None);
        let screen = if cfg!(windows) { Some(1) } else { None };
        assert_eq!(a.screen, screen);
    }

    #[test]
    fn parse_all_options() {
        let a = parse_args(&args(&["--release", "--screen=2", "--fullscreen", "--quit-after=5", "video.mkv"])).unwrap();
        assert_eq!(
            a,
            RunArgs {
                release: true,
                screen: Some(2),
                fullscreen: true,
                quit_after: Some(5),
                mpv_dll: None,
                file: Some(PathBuf::from("video.mkv")),
            }
        );
    }

    #[test]
    fn parse_rejects_unknown_option() {
        let e = parse_args(&args(&["--bogus"])).unwrap_err();
        assert!(e.contains("--bogus"), "{e}");
        // run.ps1's spellings are not options here.
        assert!(parse_args(&args(&["-Release"])).is_err());
        assert!(parse_args(&args(&["--screen=x"])).is_err());
        assert!(parse_args(&args(&["--quit-after="])).is_err());
    }

    #[test]
    fn parse_rejects_two_files() {
        let e = parse_args(&args(&["a.mkv", "b.mkv"])).unwrap_err();
        assert!(e.contains("b.mkv"), "{e}");
    }

    #[cfg(windows)]
    #[test]
    fn parse_mpv_dll_is_windows_only() {
        let a = parse_args(&args(&["--mpv-dll=C:\\mpv\\libmpv-2.dll"])).unwrap();
        assert_eq!(a.mpv_dll, Some(PathBuf::from("C:\\mpv\\libmpv-2.dll")));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn parse_mpv_dll_is_windows_only() {
        let e = parse_args(&args(&["--mpv-dll=/x/libmpv.so"])).unwrap_err();
        assert!(e.contains("--mpv-dll"), "{e}");
    }

    #[test]
    fn app_args_order() {
        let a = RunArgs {
            release: true,
            screen: Some(1),
            fullscreen: true,
            quit_after: Some(5),
            mpv_dll: None,
            file: Some(PathBuf::from("/videos/a.mkv")),
        };
        assert_eq!(
            app_args(&a),
            ["--screen=1", "--fullscreen", "--quit-after=5", "/videos/a.mkv"].map(OsString::from).to_vec()
        );
        assert!(app_args(&RunArgs::default()).is_empty());
    }

    #[test]
    fn env_dump_pairs() {
        let dump = "Path=C:\\VS\\bin;C:\\Windows\r\n\
                    some banner line\r\n\
                    INCLUDE=C:\\a;C:\\b\r\n\
                    WEIRD=a=b=c\r\n\
                    EMPTY=\r\n";
        assert_eq!(
            parse_env_dump(dump),
            vec![
                ("Path".to_string(), "C:\\VS\\bin;C:\\Windows".to_string()),
                ("INCLUDE".to_string(), "C:\\a;C:\\b".to_string()),
                ("WEIRD".to_string(), "a=b=c".to_string()),
                ("EMPTY".to_string(), String::new()),
            ]
        );
    }

    #[test]
    fn needs_deploy_without_stamp() {
        assert!(needs_deploy(SystemTime::now(), None));
    }

    #[test]
    fn needs_deploy_when_exe_is_newer() {
        let stamp = SystemTime::UNIX_EPOCH + Duration::from_secs(100);
        assert!(needs_deploy(stamp + Duration::from_secs(1), Some(stamp)));
    }

    #[test]
    fn no_deploy_when_stamp_is_newer() {
        let exe = SystemTime::UNIX_EPOCH + Duration::from_secs(100);
        assert!(!needs_deploy(exe, Some(exe + Duration::from_secs(1))));
        assert!(!needs_deploy(exe, Some(exe)));
    }

    #[test]
    fn env_dump_from_utf16() {
        // `cmd /u` writes `set`'s output as UTF-16LE, so non-ASCII survives.
        let text = "USERPROFILE=C:\\Users\\Александр\r\nTMP=C:\\Temp\r\n";
        let bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert_eq!(
            parse_env_dump(&decode_utf16le(&bytes)),
            vec![
                ("USERPROFILE".to_string(), "C:\\Users\\Александр".to_string()),
                ("TMP".to_string(), "C:\\Temp".to_string()),
            ]
        );
    }
}
