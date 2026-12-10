# MSIX with Virtualised AppData Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The MSIX drops the restricted capability `unvirtualizedResources`.
Windows then redirects Kinoteka's AppData writes to the package's private
folder, and **File → Edit mpv.conf** opens the `mpv.conf` Kinoteka loads by
its physical path.

**Architecture:** A new `src/package.rs` tells whether Kinoteka runs from a
package (`GetCurrentPackageFamilyName`) and computes the package's private
folders. It also picks the physical configuration folder with Windows' open
rule: private first, then real. `editor::open_conf` takes the physical folder
from a closure called after the file is created. `main.rs` logs the private
folders. The manifest loses the capability, and the docs describe the new
paths.

**Tech Stack:** Rust 2024, `windows` 0.62 crate (Win32), cxx-qt bridge
(`src/bridge/player.rs`), MSIX manifest, Markdown docs.

**Spec:** `docs/superpowers/specs/2026-12-10-msix-virtualised-appdata-design.md`

## Global Constraints

- Unpackaged builds (NSIS, development, Linux) behave exactly as today.
- `KINOTEKA_CONFIG_DIR` set and non-empty: used as given, even when packaged.
- Private base: `<%LOCALAPPDATA%>\Packages\<family name>\LocalCache`;
  private configuration folder `…\LocalCache\Roaming\Kinoteka`, private data
  folder `…\LocalCache\Local\Kinoteka` (confirmed in Task 4).
- Physical configuration folder when packaged: the private one if
  `mpv.conf` exists there, else the real one if `mpv.conf` exists there, else
  the private one.
- Kinoteka's own reads and writes keep using `app_dirs::config_dir()` and
  `app_dirs::data_dir()` (Windows' merged view). Only the path handed to the
  editor, the error message and the log use the physical folder.
- The manifest has neither `unvirtualizedResources` nor
  `desktop6:FileSystemWriteVirtualization` (nor the `desktop6` namespace if
  nothing else uses it).
- `docs/release/mvp-exit-check.md` is not edited.

## Review Focus

- **An NSIS user already has `%APPDATA%\Kinoteka\mpv.conf`, then installs the
  MSIX.** Edit mpv.conf opens that real file, because Windows reads it. Task 1
  test `real_file_only_is_used`.
- **Both copies exist** (the private one created first, then a real one made
  by NSIS). Edit mpv.conf opens the private one. Task 1 test
  `private_file_wins`.
- **A non-ASCII user folder** (`C:\Users\Кино`). The private path keeps it
  intact. Task 1 test `private_folders_keep_non_ascii`.
- **`KINOTEKA_CONFIG_DIR` set in a packaged run.** The override is opened.
  Task 1 test `no_private_folder_means_config_dir`.
- **Opening fails in the MSIX.** The error names the physical path, not
  the `%APPDATA%` one the user can't find. Task 2 Step 5 (the error path in
  `edit_config`).

---

### Task 1: Package awareness and the physical folder

**Files:**
- Create: `src/package.rs`
- Modify: `src/lib.rs` (add `pub mod package;`), `Cargo.toml` (add the
  `windows` feature `Win32_Storage_Packaging_Appx`)
- Test: unit tests in `src/package.rs`

**Interfaces:**
- Produces:
  - `pub struct PrivateFolders { pub config: PathBuf, pub data: PathBuf }`
    (`Debug, Clone, PartialEq, Eq`)
  - `pub fn family_name() -> Option<String>`: the current package's family
    name. `None` when unpackaged or not on Windows.
  - `pub fn private_folders(local_app_data: &Path, family: &str) -> PrivateFolders`
  - `pub fn current_private_folders() -> Option<PrivateFolders>`: from
    `family_name()` and `dirs::data_local_dir()`. `None` when unpackaged.
  - `pub fn physical_config_dir(config_dir: &Path, private_config: Option<&Path>) -> PathBuf`

- [ ] **Step 1: Write the failing tests** in `src/package.rs`

```rust
#[test]
fn private_folders_under_local_cache() {
    let f = private_folders(Path::new(r"C:\Users\a\AppData\Local"), "62205hexmode.org.Kinoteka_abc");
    let base = Path::new(r"C:\Users\a\AppData\Local").join("Packages").join("62205hexmode.org.Kinoteka_abc").join("LocalCache");
    assert_eq!(f.config, base.join("Roaming").join("Kinoteka"));
    assert_eq!(f.data, base.join("Local").join("Kinoteka"));
}

#[test]
fn private_folders_keep_non_ascii() {
    let f = private_folders(Path::new(r"C:\Users\Кино\AppData\Local"), "fam");
    assert!(f.config.starts_with(r"C:\Users\Кино\AppData\Local"));
}

#[test]
fn no_private_folder_means_config_dir() {
    let t = tempfile::tempdir().unwrap();
    assert_eq!(physical_config_dir(t.path(), None), t.path());
}

#[test]
fn private_file_wins() {
    // real/ and private/ both hold mpv.conf → private
}

#[test]
fn real_file_only_is_used() {
    // only real/mpv.conf exists → real
}

#[test]
fn neither_file_means_private() {
    // no mpv.conf anywhere → private
}

#[test]
fn unpackaged_test_run_has_no_family() {
    assert_eq!(family_name(), None); // cargo test never runs from a package
}
```

The last three tests make `real` and `private` subfolders of one temp folder
and write `mpv.conf` (use `crate::conf::defaults::MPV_CONF`) where the case
says. They assert on the returned folder.

- [ ] **Step 2: Run them and check that they fail**

Run: `cargo test --lib package::`
Expected: compile error (module missing).

- [ ] **Step 3: Implement `src/package.rs`**

`family_name` under `cfg(windows)`: call `GetCurrentPackageFamilyName` with a
256-unit `u16` buffer. A non-success result (`APPMODEL_ERROR_NO_PACKAGE` when
unpackaged) gives `None`. Otherwise decode the buffer up to its NUL with
`OsString::from_wide`. Use a `// SAFETY:` comment as in
`editor::associated_program`. On non-Windows, return `None`. The module doc
cites REQ-PKG-003 and D-4.4.

- [ ] **Step 4: Run the tests and check that they pass**

Run: `cargo test --lib package::` then `cargo clippy --workspace --all-targets -- -D warnings`
Expected: all pass, no warnings.

- [ ] **Step 5: Commit** (with the design doc and this plan)

```bash
git add src/package.rs src/lib.rs Cargo.toml Cargo.lock docs/superpowers/specs/2026-12-10-msix-virtualised-appdata-design.md docs/superpowers/plans/2026-12-10-37-msix-virtualised-appdata.md
git commit -m "feat: find the MSIX's private AppData folders"
```

### Task 2: Edit mpv.conf opens the physical file; startup log

**Files:**
- Modify: `src/app_dirs.rs`, `src/editor.rs` (`open_conf`, `open_conf_with`,
  tests), `src/bridge/player.rs:567-575` (`edit_config`), `src/main.rs:12-15`
- Test: unit tests in `src/editor.rs`

**Interfaces:**
- Consumes: `package::current_private_folders`, `package::physical_config_dir` (Task 1).
- Produces:
  - `app_dirs::editable_config_dir() -> PathBuf`: `config_dir()` when
    `KINOTEKA_CONFIG_DIR` is set and non-empty. Otherwise
    `package::physical_config_dir(&config_dir(), private.as_deref())` with
    `private = current_private_folders().map(|f| f.config)`.
  - `editor::open_conf(config_dir: &Path, physical_dir: impl FnOnce() -> PathBuf, editor: Editor, system_open: impl FnOnce(&Path) -> bool) -> io::Result<PathBuf>`.
    It creates the file through `config_dir`, calls `physical_dir()` after
    that, and opens and returns `physical_dir().join(MPV_CONF)`.
    `open_conf_with` gains the same parameter.

- [ ] **Step 1: Write the failing test** in `src/editor.rs`

```rust
#[test]
fn ac_conf_005_5_opens_the_physical_file() {
    let t = tempfile::tempdir().unwrap();
    let (merged, physical) = (t.path().join("merged"), t.path().join("physical"));
    let mut opened = None;
    let path = open_conf(&merged, || physical.clone(), Editor::System, |p| { opened = Some(p.to_path_buf()); true }).unwrap();
    assert!(merged.join("mpv.conf").exists());           // created through the merged view
    assert_eq!(path, physical.join("mpv.conf"));
    assert_eq!(opened, Some(physical.join("mpv.conf")));
}
```

Update the existing `open_conf` and `open_conf_with` tests to pass
`|| dir.clone()` (or `|| t.path().to_path_buf()`).

- [ ] **Step 2: Run it and check that it fails**

Run: `cargo test --lib editor::`
Expected: compile error (wrong number of arguments).

- [ ] **Step 3: Implement** the new `open_conf` signature and
`app_dirs::editable_config_dir()` (see Interfaces). Update `open_conf`'s doc
comment for AC-CONF-005.5.

- [ ] **Step 4: Wire `edit_config`** in `src/bridge/player.rs`. Pass
`app_dirs::editable_config_dir` as `physical_dir`. On error, build the
message's path from `app_dirs::editable_config_dir().join(MPV_CONF)`
(AC-CONF-005.4).

- [ ] **Step 5: Log the private folders** in `src/main.rs`. Right after the
two folder lines, add three lines when `package::family_name()` is `Some`:
`package = <family>`, `private configuration folder = <path>` and
`private data folder = <path>`. Get the paths from `current_private_folders()`.

- [ ] **Step 6: Run the tests and clippy**

Run: `cargo test --workspace` then `cargo clippy --workspace --all-targets -- -D warnings`
Expected: all pass, no warnings.

- [ ] **Step 7: Commit**

```bash
git add src/app_dirs.rs src/editor.rs src/bridge/player.rs src/main.rs
git commit -m "feat: Edit mpv.conf opens the MSIX's physical mpv.conf"
```

### Task 3: Manifest and documents

**Files:**
- Modify: `packaging/windows/AppxManifest.xml`, `tests/packaging.rs:67-72`,
  `docs/architecture/decisions.md` (D-4.4, the "Consequences" bullet on
  folders), `docs/requirements/configuration.md` (AC-CONF-001.4,
  AC-CONF-005.5), `docs/requirements/packages.md` (AC-PKG-003.4, .5),
  `docs/product/glossary.md` (configuration folder, data folder),
  `README.md` (MSIX paragraph ~l.52, `mpv.conf` table ~l.467, Debugging
  ~l.526), `docs/product/mvp.md` (Packages status row, MSIX risk)

- [ ] **Step 1: Change the test first.** Rename it to
`ac_pkg_003_4_msix_keeps_write_virtualisation`. Assert that the manifest
contains neither `unvirtualizedResources` nor `FileSystemWriteVirtualization`.

- [ ] **Step 2: Run it and check that it fails**

Run: `cargo test --test packaging ac_pkg_003_4`
Expected: FAIL.

- [ ] **Step 3: Edit the manifest.** Remove the capability, the `<desktop6:…>`
property, and the `desktop6` namespace and its entry in `IgnorableNamespaces`.
Rewrite the header comment: write virtualisation stays on (D-4.4), so the
files live in the package's private folder and Edit mpv.conf opens them there.

- [ ] **Step 4: Run it and check that it passes**

Run: `cargo test --test packaging`
Expected: PASS.

- [ ] **Step 5: Update the documents** using the spec's "Documents to
update" list and these wordings:
  - D-4.4: the MSIX keeps file-system write virtualisation. The Store refused
    `unvirtualizedResources` (owner, 2026-12-10). New files under
    `%APPDATA%\Kinoteka` and `%LOCALAPPDATA%\Kinoteka` land in
    `%LOCALAPPDATA%\Packages\<family>\LocalCache\{Roaming,Local}\Kinoteka`.
    An existing real file is read in place. Edit mpv.conf opens the physical
    file. Uninstall removes the private folders. Drop the justification text.
  - AC-PKG-003.5 now says removing the package removes its private folders.
    A real `%APPDATA%\Kinoteka` left by NSIS stays.
  - README `mpv.conf` table: add the row
    `| MSIX (Store) | %LOCALAPPDATA%\Packages\62205hexmode.org.Kinoteka_<id>\LocalCache\Roaming\Kinoteka\mpv.conf (File → Edit mpv.conf opens it) |`.
    Add the matching `…\LocalCache\Local\Kinoteka` path for the log in
    Debugging. Fill in `<id>` in Task 4 if it's stable (it derives from the
    publisher, so it is).
  - mvp.md row: "MSIX (unsigned, Store identity, AppData virtualised; Edit
    mpv.conf opens the private copy)". Mark the risk as handled by plan 37.

- [ ] **Step 6: Check that nothing else claims the old behaviour**

Run: `git grep -n -i "unvirtualized\|unvirtualised\|FileSystemWriteVirtualization" -- . ":!docs/release" ":!docs/superpowers"`
Expected: no hits, except D-4.4's history sentence.

- [ ] **Step 7: Commit**

```bash
git add packaging/windows/AppxManifest.xml tests/packaging.rs docs README.md
git commit -m "feat(packaging): MSIX without unvirtualizedResources"
```

### Task 4: Owner check on an installed MSIX

Manual. The owner runs it, because it needs the test certificate.

- [ ] **Step 1:** Uninstall the earlier test MSIX. Build with
`./scripts/package-windows.ps1 -Msix`, sign with `./scripts/sign-msix-test.ps1`,
and install.
- [ ] **Step 2:** Move any real `%APPDATA%\Kinoteka\mpv.conf` aside, then
start Kinoteka. Expected: `kinoteka.log` and `mpv.conf` appear under
`%LOCALAPPDATA%\Packages\62205hexmode.org.Kinoteka_*\LocalCache\{Local,Roaming}\Kinoteka`.
The log's `private … folder` lines match. If Windows uses another layout, fix
`private_folders` and its test, and fix the README and D-4.4.
- [ ] **Step 3:** File → Edit mpv.conf. Expected: the editor (try both
Notepad and an associated non-Store editor) opens the private file. Add
`volume=50`, restart, and check that the volume is 50.
- [ ] **Step 4:** Put back a real `%APPDATA%\Kinoteka\mpv.conf`. Delete the
private one, start Kinoteka, then Edit mpv.conf. Expected: the real file
opens, and its options apply.
- [ ] **Step 5:** Uninstall. Expected: the `Packages\…Kinoteka_*` folder is
gone, and the real `%APPDATA%\Kinoteka` is untouched.
- [ ] **Step 6:** Record the package family name's `<id>` in the README if
Task 3 left it open, then commit:

```bash
git add README.md
git commit -m "docs: the MSIX's private folder path"
```
