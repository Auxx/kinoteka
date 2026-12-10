//! The outside editor **Edit mpv.conf** opens `mpv.conf` in (REQ-CONF-005).

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::conf::defaults::{self, MPV_CONF};
use crate::conf::gpu;

/// How to open `mpv.conf`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Editor {
    /// Ask the desktop to open the file (Linux: `xdg-open`, or the portal in
    /// the Flatpak).
    System,
    /// Start this program with the file as its one argument.
    Program(PathBuf),
    /// Start Notepad with the file.
    Notepad,
}

/// The editor for this platform. `conf` and `txt` are the programs Windows
/// associates with `.conf` and `.txt` files; Linux ignores them.
pub fn choose(conf: Option<PathBuf>, txt: Option<PathBuf>) -> Editor {
    if cfg!(windows) { windows_editor(conf, txt) } else { Editor::System }
}

/// The editor for this machine, from its file associations.
#[cfg(windows)]
pub fn platform_editor() -> Editor {
    choose(associated_program(".conf"), associated_program(".txt"))
}

/// The editor for this machine: the desktop's.
#[cfg(not(windows))]
pub fn platform_editor() -> Editor {
    choose(None, None)
}

/// Opens `mpv.conf` with `editor`, creating it in `config_dir` first if it
/// is missing (AC-CONF-005.3). The editor gets the file in `physical_dir`,
/// called after the file exists: the folder Kinoteka actually loads it from,
/// which in the MSIX can be the package's private copy of `config_dir`
/// (AC-CONF-005.5). `system_open` asks the desktop to open a file and says
/// whether it could. Returns the opened file's path.
///
/// Limit: on Linux `system_open` only knows whether the request to the
/// desktop could be made, not whether a program opened the file (see
/// `kinoteka_open_file` in `cpp/helpers.h`). A desktop with no program for
/// the file gives `Ok` and nothing opens, with no error shown.
pub fn open_conf(
    config_dir: &Path,
    physical_dir: impl FnOnce() -> PathBuf,
    editor: Editor,
    system_open: impl FnOnce(&Path) -> bool,
) -> io::Result<PathBuf> {
    open_conf_with(config_dir, physical_dir, editor, notepad_path(std::env::var_os("SystemRoot")), system_open)
}

/// `open_conf` with Notepad at `notepad`.
fn open_conf_with(
    config_dir: &Path,
    physical_dir: impl FnOnce() -> PathBuf,
    editor: Editor,
    notepad: PathBuf,
    system_open: impl FnOnce(&Path) -> bool,
) -> io::Result<PathBuf> {
    if defaults::ensure_mpv_conf(config_dir, gpu::detect)? {
        log::info!("created {}", config_dir.join(MPV_CONF).display());
    }
    let path = physical_dir().join(MPV_CONF);
    if editor == Editor::System {
        return if system_open(&path) {
            Ok(path)
        } else {
            Err(io::Error::other("the desktop has no program to open it"))
        };
    }
    // An associated program can fail to start directly (a packaged app);
    // Notepad is then the fallback (AC-CONF-005.1).
    let mut error = None;
    for program in programs(editor, notepad) {
        // Not through a shell: the path is the program's one argument.
        match Command::new(&program).arg(&path).spawn() {
            Ok(_) => return Ok(path),
            Err(e) => {
                log::warn!("can't start {}: {e}", program.display());
                error = Some(io::Error::new(e.kind(), format!("can't start {}: {e}", program.display())));
            }
        }
    }
    Err(error.unwrap_or_else(|| io::Error::other("no program to open it")))
}

const NOTEPAD: &str = "notepad.exe";

/// Notepad in the system folder under `system_root` (`%SystemRoot%`). By its
/// full path: a bare name would first be looked up in Kinoteka's own folder.
/// The bare name only when `system_root` is unknown.
fn notepad_path(system_root: Option<OsString>) -> PathBuf {
    system_root.map_or_else(|| PathBuf::from(NOTEPAD), |root| PathBuf::from(root).join("System32").join(NOTEPAD))
}

/// The programs to try, in order, for an editor that isn't the desktop's.
fn programs(editor: Editor, notepad: PathBuf) -> Vec<PathBuf> {
    match editor {
        Editor::System => vec![],
        Editor::Program(program) => vec![program, notepad],
        Editor::Notepad => vec![notepad],
    }
}

/// Windows: the `.conf` program, else the `.txt` program, else Notepad, so
/// Windows' "How do you want to open this file?" prompt never shows
/// (AC-CONF-005.1).
fn windows_editor(conf: Option<PathBuf>, txt: Option<PathBuf>) -> Editor {
    conf.filter(|p| is_editor(p)).or(txt.filter(|p| is_editor(p))).map_or(Editor::Notepad, Editor::Program)
}

/// False for `OpenWith.exe`, which Windows can report for an extension with
/// no program: it is the "How do you want to open this file?" prompt.
fn is_editor(program: &Path) -> bool {
    let text = program.to_string_lossy();
    let name = text.rsplit(['\\', '/']).next().unwrap_or_default();
    !name.eq_ignore_ascii_case("OpenWith.exe")
}

/// The program Windows associates with files ending in `ext` (`".conf"`),
/// or `None` when there is none.
#[cfg(windows)]
pub fn associated_program(ext: &str) -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use windows::Win32::UI::Shell::{ASSOCF_NONE, ASSOCSTR_EXECUTABLE, AssocQueryStringW};
    use windows::core::{HSTRING, PWSTR, w};

    let ext = HSTRING::from(ext);
    let mut buf = vec![0u16; 1024];
    let mut len = buf.len() as u32;
    // SAFETY: `buf` holds `len` UTF-16 units; the strings are NUL-terminated.
    let result = unsafe {
        AssocQueryStringW(ASSOCF_NONE, ASSOCSTR_EXECUTABLE, &ext, w!("open"), Some(PWSTR(buf.as_mut_ptr())), &mut len)
    };
    if result.is_err() {
        return None;
    }
    // `len` counts the terminating NUL.
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    (end > 0).then(|| PathBuf::from(std::ffi::OsString::from_wide(&buf[..end])))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Option<PathBuf> {
        Some(PathBuf::from(s))
    }

    #[test]
    fn ac_conf_005_1_conf_program_first() {
        assert_eq!(windows_editor(p("conf.exe"), p("txt.exe")), Editor::Program(PathBuf::from("conf.exe")));
    }

    #[test]
    fn ac_conf_005_1_txt_program_next() {
        assert_eq!(windows_editor(None, p("txt.exe")), Editor::Program(PathBuf::from("txt.exe")));
    }

    #[test]
    fn ac_conf_005_1_notepad_last() {
        assert_eq!(windows_editor(None, None), Editor::Notepad);
    }

    #[test]
    fn ac_conf_005_1_open_with_is_no_association() {
        assert_eq!(
            windows_editor(p(r"C:\Windows\system32\OpenWith.exe"), p("txt.exe")),
            Editor::Program(PathBuf::from("txt.exe"))
        );
        assert_eq!(windows_editor(None, p("openwith.EXE")), Editor::Notepad);
    }

    #[test]
    fn ac_conf_005_1_notepad_when_the_program_fails() {
        let notepad = PathBuf::from("notepad");
        assert_eq!(
            programs(Editor::Program(PathBuf::from("txt.exe")), notepad.clone()),
            [PathBuf::from("txt.exe"), notepad.clone()]
        );
        assert_eq!(programs(Editor::Notepad, notepad.clone()), vec![notepad.clone()]);
        assert!(programs(Editor::System, notepad).is_empty());
    }

    #[test]
    fn notepad_from_the_system_folder() {
        let root = Path::new("C:").join("Windows");
        assert_eq!(notepad_path(Some(root.clone().into_os_string())), root.join("System32").join(NOTEPAD));
        assert_eq!(notepad_path(None), PathBuf::from(NOTEPAD));
    }

    #[test]
    fn ac_conf_005_3_missing_file_is_created_first() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("Kinoteka");
        let mut opened = None;
        let path = open_conf(
            &dir,
            || dir.clone(),
            Editor::System,
            |p| {
                opened = Some((p.to_path_buf(), p.exists()));
                true
            },
        )
        .unwrap();
        assert_eq!(path, dir.join("mpv.conf"));
        assert_eq!(opened, Some((dir.join("mpv.conf"), true)));
    }

    #[test]
    fn ac_conf_005_5_opens_the_physical_file() {
        let t = tempfile::tempdir().unwrap();
        let (merged, physical) = (t.path().join("merged"), t.path().join("physical"));
        let mut opened = None;
        let path = open_conf(
            &merged,
            || physical.clone(),
            Editor::System,
            |p| {
                opened = Some(p.to_path_buf());
                true
            },
        )
        .unwrap();
        // Created through the merged view; the editor gets the physical path.
        assert!(merged.join("mpv.conf").exists());
        assert_eq!(path, physical.join("mpv.conf"));
        assert_eq!(opened, Some(physical.join("mpv.conf")));
    }

    #[test]
    fn ac_conf_005_4_desktop_refusal_is_an_error() {
        let t = tempfile::tempdir().unwrap();
        assert!(open_conf(t.path(), || t.path().to_path_buf(), Editor::System, |_| false).is_err());
    }

    #[test]
    fn ac_conf_005_4_missing_program_is_an_error() {
        let t = tempfile::tempdir().unwrap();
        // Notepad missing too: no real program may start in a test.
        let program = Editor::Program(t.path().join("no-such-editor"));
        assert!(
            open_conf_with(t.path(), || t.path().to_path_buf(), program, t.path().join("no-such-notepad"), |_| true)
                .is_err()
        );
    }

    #[cfg(windows)]
    #[test]
    fn ac_conf_005_1_windows_uses_the_associations() {
        assert_eq!(choose(p("conf.exe"), None), Editor::Program(PathBuf::from("conf.exe")));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn ac_conf_005_2_linux_uses_the_system() {
        assert_eq!(choose(p("conf.exe"), p("txt.exe")), Editor::System);
    }
}
