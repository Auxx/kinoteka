# MSIX with virtualised AppData — design

> Status: **Draft**, awaiting owner approval. Size: small change.

## Intent

Microsoft Store certification refused the justification for the restricted
capability `unvirtualizedResources` (D-4.4). Without it, Windows redirects
the MSIX's new files under `%APPDATA%` and `%LOCALAPPDATA%` to a private
per-package folder. The owner accepts that redirect (2026-12-10): the MSIX
keeps its files where Windows puts them, and **File → Edit mpv.conf** opens
the file Kinoteka actually loads, wherever it is physically.

## Goals

- The MSIX manifest declares no `unvirtualizedResources` capability and no
  `desktop6:FileSystemWriteVirtualization`, so the Store can accept it.
- In the MSIX, **Edit mpv.conf** opens, by its physical path, the
  `mpv.conf` Kinoteka loads, in any editor (one in the package's context or
  outside it, such as the Store Notepad).
- The startup log names the physical folders, so a bug report from a Store
  user shows where the files really are.
- The README tells MSIX users where `mpv.conf` and `kinoteka.log` are.

## Non-goals

- Moving the configuration folder out of AppData (the alternative the
  owner turned down).
- A bundled text editor.
- Migrating files from an earlier MSIX install that wrote the real AppData
  folders: the Store never shipped one; only the owner's test install did.
- Sharing `mpv.conf` between the MSIX and the NSIS installer. It still
  happens by Windows' own rule when the real `%APPDATA%\Kinoteka\mpv.conf`
  already exists (below), but it is not promised.

## Anti-goals

- **Edit mpv.conf** opening a file Kinoteka doesn't load (an editor seeing
  the empty real path while Kinoteka reads the private copy).

## Constraints found

- Windows' rule for a packaged app's AppData (Microsoft's "behind the
  scenes" page): new files go to the private location; opening a file looks
  in the private location first, then the real one; an existing real file is
  modified in place, without a private copy.
- The private location is
  `%LOCALAPPDATA%\Packages\<package family name>\LocalCache\Roaming\…` for
  `%APPDATA%` and `…\LocalCache\Local\…` for `%LOCALAPPDATA%`. Microsoft's
  page doesn't state the path; the builder confirms it on an installed
  package.
- Inside the package, `dirs::config_dir()` still returns the real
  `%APPDATA%` path; Kinoteka's own reads and writes go through Windows'
  merged view and need no change.
- An uninstall removes the private files, so the configuration and the
  state go with the package (AC-PKG-003.5 is reversed).

## Approaches

1. **Accept the redirect and open the physical path** (chosen by the
   owner). Small change: the manifest, one function to find the physical
   path, the docs.
2. **Move the configuration folder out of AppData on Windows** (for example
   `%USERPROFILE%\.config\Kinoteka`), where Windows doesn't redirect. One
   path for every package, but it changes REQ-CONF-001 for every Windows
   install, needs moving existing NSIS users' files and is an unusual place
   on Windows. Turned down.
3. **A bundled text editor.** The most work, and the file still can't be
   found from outside the app. Turned down.

## Decided

**Finding the physical `mpv.conf`.** _(My calls.)_
- Kinoteka knows it is packaged when `GetCurrentPackageFamilyName` succeeds;
  unpackaged (NSIS, development) nothing changes.
- Packaged, the physical configuration folder is the private one if
  `mpv.conf` exists there, else the real one if `mpv.conf` exists there,
  else the private one. This mirrors Windows' open rule. **Edit mpv.conf**
  first creates the file if missing (AC-CONF-005.3, through the merged view
  as today), then picks the folder this way and passes that path to the
  editor.
- The choice is a pure function of the two candidate folders, unit-tested
  with temporary folders; only the package query and the private base path
  are Windows-only.
- `KINOTEKA_CONFIG_DIR` set: the override is used as given, as today.

**Logging.** _(My call.)_ Packaged, the startup log adds the package family
name and the two private folders next to the folders it logs today
(AC-CONF-001.5).

**Documents to update.**
- D-4.4: rewritten. The MSIX keeps write virtualisation on; the Store
  refused the capability (2026-12-10); Edit mpv.conf opens the physical path.
- AC-CONF-001.4 and AC-CONF-005.5: the MSIX's configuration folder is
  Windows' private per-package folder; Edit mpv.conf opens the file at its
  physical path.
- AC-PKG-003.4 and AC-PKG-003.5: the new folders; uninstall removes them.
- The glossary's **configuration folder** and **data folder**: a note on the
  MSIX.
- README: the MSIX paragraph, the `mpv.conf` table (an MSIX row), the log
  path in Debugging.
- `mvp.md`: the Packages status row and the MSIX virtualisation risk.
- The manifest's comment and `tests/packaging.rs` (the test asserts the
  capability is **absent**).
- `docs/release/mvp-exit-check.md` is a record of v0.2.0 and stays as it is.

## Left to the builder

- How to get the private base path: `%LOCALAPPDATA%` + `Packages\<family
  name>\LocalCache`, or `ApplicationData::Current().LocalCacheFolder()` via
  WinRT; whichever needs fewer new `windows` crate features.
- Confirming on an installed test-signed package: a first start creates
  `mpv.conf` in the private folder, Edit mpv.conf opens it in Notepad, an
  edit takes effect on the next start, and uninstall removes it.
