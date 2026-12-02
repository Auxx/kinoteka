# MVP

> Status: **Approved** (owner, 2026-11-29)

This document defines the **minimum viable product (MVP)**: the smallest release
of the product that delivers the core promise of the [vision](vision.md) to one
kind of user, end to end. It decides what is built first. It does not change the
vision: everything left out here is deferred, not dropped.

The [requirements](../requirements/) stay the source of truth for behaviour.
This document lists which requirements the MVP needs, which already exist and
which still have to be written.

Points marked _(My call.)_ were proposed during the MVP discussion and accepted
by the owner without a separate decision; they can be revisited cheaply.

## Purpose

The Windows and Linux prototypes proved that the split-surface architecture
gives correct HDR and an MPC-HC-style UI on both platforms
([Windows report](../prototype/windows-prototype-report.md),
[Linux report](../prototype/linux-prototype-report.md)). They are development
builds that use the developer's own libraries, and they can only open a file
and play it.

The MVP turns them into a player the owner can use instead of MPC-HC and mpv
every evening, installed from a real package, and proves that:

- HDR stays correct in the **packaged** builds, with the bundled libmpv and
  inside the MSIX and Flatpak sandboxes (vision goals 1 and 4);
- the everyday player features behave the same on both platforms (vision
  goals 2 and 3);
- `mpv.conf` works as the configuration, without breaking Kinoteka (vision
  goal 5);
- a release can be cut and built without manual steps.

## Target user

The HDR viewer who came from MPC-HC (see the [vision](vision.md#users)): mostly
on KDE Plasma (Wayland) with an HDR display, sometimes on Windows 11, watching
series as folders of episode files.

Consequences of serving only this user:

- Linux support means Wayland with `color-management-v1`, tested on KDE
  Plasma. Other compositors may work; X11 is not supported.
- One user, one machine at a time: no accounts, no sync of history between
  machines.
- English UI only. _(My call.)_ Strings still go through `qsTr`.
- Tested on NVIDIA GPUs only (the owner's hardware). AMD and Intel get
  `hwdec=auto-safe` and are expected to work, but untested behaviour on them
  does not block the MVP. The README says so. (Owner decision, 2026-11-29.)
- On Linux, libmpv renders through the render API with mpv's `gpu` renderer,
  as in the Linux prototype; moving Linux to `gpu-next` is not part of the
  MVP. Picture problems found with `gpu` are fixed as bugs. (Owner decision,
  2026-11-29.)
- Windows and Linux don't have to ship the same libmpv build (Windows uses a
  shinchiro snapshot, Linux a pinned mpv release), but both stay recent and a
  libmpv upgrade updates both pins in the same change. _(My call.)_

## Goal of the MVP

> "I install Kinoteka from a package on Linux or Windows, open an episode, and
> watch the rest of the season in correct HDR: it carries on to the next
> episode, picks up where I stopped, and lets me switch audio and subtitles
> from the menu, the same way on both systems."

### Exit criteria

1. Every in-scope item below works from the **installed packages**: the NSIS
   installer and the MSIX package on Windows 11, the AppImage and the Flatpak
   on Fedora with KDE Plasma (Wayland). _(My call.)_
2. On each package, an HDR10 test file and an SDR test file look the same as
   in standalone mpv on the same machine and monitor (owner's check, as in
   the prototypes). _(My call.)_
3. Running the release tool on an up-to-date `master` and merging the release
   pull request it opens produces a GitHub release with all four packages
   attached, with no other manual steps. _(My call.)_
4. The PR checks pass on `master`.

## In scope

Each area below names its requirement file, linked once it is written, and
lists the points that file must cover. Writing that file is the first task of the
area's step in the [order of work](#order-of-work); its IDs follow the
pattern REQ-<AREA>-NNN / AC-<AREA>-NNN.N. All points listed here are in the
MVP in full unless marked _limited_.

### 1. Configuration: `mpv.conf` ([REQ-CONF](../requirements/configuration.md))

**Location.**

- Kinoteka's configuration folder is the platform's standard per-user
  configuration location for an app named "Kinoteka", taken from a library
  call, not hard-coded. On Windows this is `%APPDATA%\Kinoteka`
  (`C:\Users\<user>\AppData\Roaming\Kinoteka`); on Linux it is
  `$XDG_CONFIG_HOME/Kinoteka` (normally `~/.config/Kinoteka`). Inside the
  Flatpak sandbox this resolves to the app's own folder under
  `~/.var/app/org.hexmode.Kinoteka/config/`, which is expected.
- The configuration folder holds `mpv.conf`. Kinoteka's own state (recent
  files, resume positions, volume) is stored separately from `mpv.conf`, in
  the same folder or the platform's data folder; the format is the
  builder's choice. _(My call.)_

**First start.**

- At startup, if `mpv.conf` does not exist, Kinoteka creates the folder and
  the file with defaults for HDR playback, then loads it.
- The default content, with a short comment header that says the file
  belongs to the user and points to the README's list of ignored options:

  ```
  profile=high-quality
  hwdec=<see below>
  video-sync=display-resample
  interpolation=yes
  tscale=oversample
  ```

- `hwdec` is chosen once, when the file is created, from the GPU Kinoteka
  finds: `nvdec` for an NVIDIA GPU on Linux (the Linux prototype crashed
  without it on the owner's machine), and `auto-safe` otherwise, including
  Windows, where mpv's D3D11 output uses `d3d11va`. _(My call: the owner
  asked for `nvdec` on NVIDIA; on Windows `nvdec` doesn't work with mpv's
  D3D11 output, so Windows keeps `auto-safe`.)_ If detection fails, the value
  is `auto-safe`.
- After it exists, the file belongs to the user: Kinoteka never rewrites,
  upgrades or "repairs" it. If the user deletes it, the next start creates it
  again. _(My call.)_
- `target-colorspace-hint`, `vo`, `gpu-api` and `gpu-context` are not in the
  defaults: Kinoteka sets the output itself (see the next part).

**Ignored options.**

- Kinoteka reads `mpv.conf` with mpv's own syntax (including
  `[profile]` sections) and passes it to libmpv, **minus the options that
  would break Kinoteka or that Kinoteka sets itself**. Kinoteka's own values
  always win.
- The MVP defines that list as part of REQ-CONF. The starting point, from the
  prototypes' `src/mpv/config.rs`:
  - video output and window: `vo`, `wid`, `gpu-api`, `gpu-context`,
    `fullscreen`/`fs`, `border`, `geometry`, `autofit*`, `ontop`;
  - output colour space: `target-colorspace-hint`, `target-trc`,
    `target-prim`, `target-peak`;
  - input and on-screen UI: `input-default-bindings`, `input-vo-keyboard`,
    `input-conf`, `osc`, `cursor-autohide`;
  - playback flow that Kinoteka owns: `keep-open` (auto-advance depends on
    it), `save-position-on-quit` and the other watch-later options (Kinoteka
    handles resume itself), `include`, `config`, `config-dir`.
  - The builder confirms or trims the list per platform; an option ignored on
    only one platform is listed as such.
- The filter also applies to options inside profiles, including profiles that
  mpv applies later on its own (`profile-cond`). How that is enforced is the
  builder's choice.
- Each ignored option is written to Kinoteka's log with its line number.
  _(My call.)_ There is no on-screen warning.
- A syntax error or an unknown option in `mpv.conf` must not stop Kinoteka
  from starting: the bad line is logged and skipped. _(My call.)_
- The README has a section on `mpv.conf`: where it lives on each platform,
  the defaults, and the full list of ignored options with a one-line reason
  each.

**Edit mpv.conf.**

- **File → Edit mpv.conf** opens the file in the system's associated editor
  for `.conf` files (or for plain text when `.conf` has no association;
  Notepad on Windows as the last fallback). _(My call.)_
- Changes take effect the next time Kinoteka starts. _(My call.)_

### 2. Playback ([REQ-PLAY](../requirements/playback.md))

**Folder list.**

- The **folder list** is the video files in the folder of the file being
  played, not including subfolders, in natural order by file name with the
  extension ignored (`08.mkv`, `09.mkv`, `10.mkv`, `11.mkv`). The comparison
  ignores case; two names that differ only by extension are ordered by
  extension. _(My call for both.)_
- "Video file" means a file with a known video extension (at least `mkv`,
  `mp4`, `m4v`, `webm`, `avi`, `mov`, `wmv`, `ts`, `m2ts`, `mts`, `mpg`,
  `mpeg`, `ogv`, `flv`), compared case-insensitively. _(My call.)_
- The folder is read again whenever Previous, Next or auto-advance needs it,
  so files added or removed while watching are noticed. _(My call.)_

**Previous / Next / auto-advance.**

- Previous plays the file before the current one in the folder list, Next the
  one after. Each is disabled when there is no such file, or no file is
  loaded.
- When a file plays to its end, Kinoteka plays the next file in the folder
  list. After the last file it stops at the end of that file, as the
  prototypes do now.
- If a file can't be played, Kinoteka shows the error (as the prototypes do)
  and does not skip on to the next file on its own. _(My call.)_

**Resume.**

- Kinoteka saves the playback position of each file when playback of that
  file stops for any reason (another file is opened, the app exits, the file
  ends).
- Whenever a file is opened, by any route (Open, Recent files, Previous,
  Next, auto-advance, the command line, a drop on the video), playback
  starts at its saved
  position without asking.
- A file stopped within the last 5% of its duration, or played to the end,
  counts as finished: its saved position is cleared and it starts from the
  beginning next time. _(My call.)_
- Positions are kept for the files in the recent-files list and dropped when
  a file falls off it. _(My call.)_

**Recent files.**

- Kinoteka keeps the 20 most recently opened files, newest first, without
  duplicates. Opening a file moves it to the top.
- Clicking an entry plays it (from its saved position). If the file no longer
  exists, Kinoteka shows an error and removes it from the list. _(My call.)_
  If its folder can't be reached (an unplugged drive), the entry stays.
  (Owner decision, 2026-11-30.)
- The list and the positions survive restarts.

**Tracks.**

- **Play → Audio track** lists the current file's audio tracks, plus
  **No audio**; **Play → Subtitle track** lists its subtitle tracks, plus
  **No subtitles**. The active entry has a bullet (radio style). Choosing an
  entry switches to it immediately.
- With no file loaded, both submenus are empty (disabled).
- Each entry shows the track number, its title and/or language, and its
  codec, with channel layout for audio, as mpv reports them
  (`1: English (E-AC-3 5.1)`). _(My call.)_
- Each file's audio and subtitle track are saved with its position and
  restored when it is opened again. A file with no saved tracks starts with
  whatever mpv picks (`alang`/`slang` and similar options in `mpv.conf`
  apply). (Owner request, 2026-12-02.)

**Volume.**

- Mute toggles mpv's mute; while muted, the volume slider is disabled.
- The volume (0–100) and the mute state are saved and restored on the next
  start. _(My call.)_

### 3. Main window ([REQ-UI](../requirements/main-window.md))

The look comes from the platform style (FluentWinUI3 on Windows,
`org.kde.desktop` on KDE), as in the prototypes (D-1.1). Every menu and
submenu follows D-1.2: its own native popup window, no open/close
animation.

**Menu bar.**

- **File**
  - **Open…** (Ctrl+O): the native file dialog, as now.
  - **Recent files** ▸: a submenu with up to 20 entries showing the file
    name, the full path as a tooltip, then a separator and **Clear list**.
    Disabled when the list is empty. _(My call for the tooltip and Clear
    list.)_
  - **Edit mpv.conf**
  - separator
  - **Exit**: quits the app (position saved first).
- **Play**
  - **Audio track** ▸
  - **Subtitle track** ▸
- **Help**
  - **About Kinoteka**: a non-modal window with the Kinoteka version and the
    libmpv version (mpv's `mpv-version` property). Opening it again brings
    the existing window forward.

All submenus are ordinary cascading submenus.

**Control bar** (below the video, and the same bar in the full-screen
overlay _(My call)_):

- the full-width seek bar, as now;
- then, left to right: **Previous**, **Play/Pause**, **Next** as icon buttons
  (Play/Pause shows a play or pause icon instead of text), the time text
  (`position / duration`, as now), empty space, **Mute** (icon shows muted or
  not) and the **volume slider**.
- Icon buttons have tooltips. The icons come from the platform's icon theme
  (Segoe Fluent Icons on Windows, the user's theme on Linux, Breeze on KDE),
  with Breeze's copies bundled as the fallback. (Owner decision,
  2026-11-30.)

**Keyboard and mouse.**

| Input        | Action                 | Status in the prototypes |
| ------------ | ---------------------- | ------------------------ |
| Space        | Play/Pause             | new                      |
| Alt+Enter    | Toggle full screen     | new                      |
| Ctrl+O       | Open…                  | new                      |
| F11          | Toggle full screen     | exists                   |
| Esc          | Leave full screen      | exists                   |
| Click        | Play/Pause             | new                      |
| Double-click | Toggle full screen     | exists                   |

Shortcuts work wherever the focus is in Kinoteka's windows, including when
the video has it. Qt handles all keyboard and mouse input on both platforms
(D-3.1), so shortcuts follow the key, whatever the keyboard layout. A click
on the video plays or pauses; a double-click leaves that as it was. (Owner
request, 2026-12-02.)

**Drag and drop.** A video file dropped on the video is opened as by
**Open…**. (Owner request, 2026-12-02.)

**Command line.** Passing a file on the command line opens it, as now. The
packages register Kinoteka as an "Open with" choice for video files
_(limited: no default-app association is forced)_. _(My call.)_

### 4. Packages ([REQ-PKG](../requirements/packages.md))

All packages are built by CI (area 5) for x86-64 only. _(My call.)_ Each
bundles Qt and a recent libmpv; none uses the system's libmpv (vision goal
4).

The app ID is **`org.hexmode.Kinoteka`** (owner decision, 2026-11-29): the
Flatpak ID, the AppStream metainfo and `.desktop` file names, and the Wayland
app ID. The development KWin rule in `scripts/kwin-rule.sh` matches the app
ID `kinoteka` today and is updated with it. Changing the ID after the first
release breaks updates and moves users' configuration, so it is fixed now.

- **Windows, NSIS installer** (`.exe`): an ordinary unsigned per-machine
  installer with Start-menu entry and uninstaller, bundling the Qt runtime
  (`windeployqt`), the shinchiro libmpv already pinned in
  `third_party/libmpv.toml`, and the MSVC runtime. NSIS is the choice: it is
  what the Rust packaging tools (cargo-packager, Tauri) use, and WiX/MSI adds
  weight for nothing here. SmartScreen's warning on an unsigned installer is
  accepted. _(My call.)_
- **Windows, MSIX** (`.msix`): unsigned, for upload to the Microsoft Store,
  which signs it. Upload is manual. The Store identity comes from the
  owner's Partner Center reservation of "Kinoteka" (name
  `62205hexmode.org.Kinoteka`, Store ID `9P19XX4T7189`; the full values are
  in REQ-PKG-003). Installing it locally for the exit check may use a
  self-signed test certificate.
- **Linux, AppImage**: bundles Qt, the Qt Wayland plugin and the KDE style
  Kinoteka uses, and a libmpv built in CI from a pinned recent mpv release
  (0.42 or newer) with its FFmpeg and libplacebo. It uses the host's GPU
  drivers. It must start and play on current Fedora and on Ubuntu 24.04 LTS;
  HDR is checked on Fedora with KDE Plasma only. _(My call.)_ It updates
  with the zsync method: it carries AppImage update information pointing at
  the GitHub releases, and each release has its `.zsync` file (owner
  decision, 2026-11-30).
- **Linux, Flatpak** (a `.flatpak` bundle attached to the GitHub release):
  built on the KDE runtime, with libmpv, FFmpeg and libplacebo built from
  pinned sources in the manifest. Permissions: Wayland only (no X11
  fallback), GPU (`--device=dri`), audio, and read access to the user's files
  for opening videos and reading neighbouring files for the folder list.
  _(My call.)_ Publishing on Flathub is out of scope.
- The libmpv version for Linux is pinned in the repository in the same way
  as `third_party/libmpv.toml` pins it for Windows, so that a libmpv upgrade
  is a reviewed change. _(My call.)_
- Each package carries the same version as `Cargo.toml` (area 5).

### 5. CI and releases ([REQ-REL](../requirements/releases.md))

**PR checks** (GitHub Actions, on every pull request and every push to
`master`), on both a Windows and a Linux runner: _(My call for the list.)_

- `cargo fmt --check`;
- `cargo clippy --all-targets -- -D warnings`;
- `cargo test`, including the libmpv smoke test;
- the version check (below).

**Release build** (GitHub Actions, on a pushed tag matching `v*`):

- checks that the tag equals `v` + the version in `Cargo.toml` and that the
  version check passes; stops otherwise;
- builds the four packages (area 4);
- creates a GitHub release for the tag with the four packages attached.
  _(My call: a published, non-draft release.)_

**Release tool.**

Nothing is committed or pushed to `master` directly; every change, the
version bump included, goes through a pull request. `master` will be
protected. (Owner decision, 2026-11-29.) The flow is therefore two steps:

- **Prepare** (the tool, run by the owner with one argument: `major`,
  `minor` or `patch`). It works on Windows and on Linux; a
  `cargo xtask release <part>` command is the suggested form. _(My call.)_
  - It refuses to run unless the current branch is `master`, the working
    tree is clean, and local `master` is identical to `origin/master` after a
    fetch.
  - It computes the next SemVer version from `Cargo.toml` and writes it to
    every place that holds a version (`Cargo.toml` and `Cargo.lock`, the MSIX
    manifest as `X.Y.Z.0`, the AppStream metainfo with a release entry, and
    any other file area 4 adds), then runs the version check.
  - It commits ("Release vX.Y.Z") on a new branch `release/vX.Y.Z`, pushes
    the branch and opens a pull request to `master` (with `gh`). _(My call.)_
- **Tag** (GitHub Actions, automatic). When a release pull request is merged
  (the `Cargo.toml` version on `master` changed and no tag `vX.Y.Z` exists
  yet), a workflow creates the annotated tag `vX.Y.Z` on the merge commit and
  starts the release build. A tag pushed with the default `GITHUB_TOKEN`
  doesn't trigger other workflows, so this workflow either calls the release
  build directly (a reusable workflow) or pushes the tag with a token that
  does; the builder chooses. Pushing a `v*` tag by hand still starts the
  release build too. _(My call.)_
- **Version check**: a command (the same tool, e.g. `cargo xtask
  check-version`) that fails if any of those places disagree. The PR checks
  and the release build run it. _(My call.)_

**Documentation.** The README describes installing each package, where
`mpv.conf` lives and which options are ignored (area 1), and how to cut a
release.

## Out of scope (deferred)

| Item                                                   | Where it comes from                |
| ------------------------------------------------------ | ---------------------------------- |
| Playlists beyond the current folder                    | Vision, "not now, maybe later"     |
| A settings window (`mpv.conf` is the settings)         | Vision, non-goals and later list   |
| Configurable keyboard shortcuts, more shortcuts        | Vision, later list                 |
| Screenshots, chapters, A-B repeat, other MPC-HC extras | Vision, later list                 |
| Automatic updates (except the AppImage's zsync update) | Vision, later list                 |
| macOS, X11, ARM builds                                 | Vision, later list                 |
| Code signing for the NSIS installer                    | MVP discussion                     |
| Automatic Store submission, Flathub publishing         | MVP discussion                     |
| Live reload of `mpv.conf` while playing                | MVP discussion                     |
| Translations                                           | MVP discussion                     |

## Order of work

Each step starts by writing its area's requirement file; the owner reviews
it before that area is built. The owner checks HDR on their Windows and Linux
machines after step 4 (development builds) and after step 5 (installed
packages), so packaging problems surface before the final check. _(My call.)_

1. **PR checks.** The checks workflow on both runners, including building or
   fetching the Linux libmpv that the tests and, later, the packages use.
   Delivers: every later step is checked.
2. **Configuration** (area 1). Paths, first-start defaults with GPU
   detection, the filtered loader, the ignored-option list and its README
   section, Kinoteka's own state store. Delivers: the prototypes' hard-coded
   options move to `mpv.conf`.
3. **Playback** (area 2). Folder list, Previous/Next, auto-advance, resume,
   recent files, tracks, volume, behind the existing UI where possible.
4. **Main window** (area 3). Menus, control bar, icons, shortcuts, About,
   the full-screen bar. Delivers: the whole MVP in development builds.
5. **Packages** (area 4) and the **release build**. Delivers: the four
   packages from a test tag.
6. **Release tool and version check** (rest of area 5).
7. **Exit check.** A real release with the tool, the owner's HDR check on
   all four installed packages.

## Implementation status

| Area                 | Status      | Notes |
| -------------------- | ----------- | ----- |
| 1. Configuration     | Built       |       |
| 2. Playback          | Built       | Requirements written; saved tracks built (plan 33); folder list, state store, Previous/Next, auto-advance, resume, recent files, tracks, volume and mute, and playback errors built; their menus and controls are built (plans 18 and 20); Recent files is in the File menu |
| 3. Main window       | Built       | Requirements written; click to play/pause and drag and drop built (plan 33), owner check on Linux and in the Flatpak pending (plan 33 Task 3 step 2, Task 4 step 8); File menu, Play menu, About, control bar and keyboard shortcuts built; owner checkpoint on development builds passed (`docs/release/checkpoint-dev-builds.md`) |
| 4. Packages          | In progress | Requirements written; "Open with" registration checked by tests for NSIS, MSIX and the `.desktop` file (plan 33), owner check on each installed package pending (plan 33 Task 5 step 6); app identity built (`org.hexmode.Kinoteka`, desktop entry, metainfo, icon); Linux libraries built (pinned libmpv, FFmpeg, libplacebo; Linux checks on Ubuntu 24.04), owner check on Fedora pending (plan 24 Task 1 step 4); NSIS built, owner check on Windows pending (plan 25 Task 2 steps 3–4); MSIX built (unsigned, Store identity, AppData unvirtualised; built by the release build), owner check on Windows pending (plan 26 Task 1 steps 3–6: local build, test signing, the installed package, the App Certification Kit); AppImage built (Qt 6.12.1, pinned libraries, zsync update information; starts and plays on Fedora KDE with `nvdec` and the HDR tag accepted, and on Ubuntu 24.04), owner check of colours, menus and full screen pending (plan 27 Task 1 step 4), update from an older release in plan 32; Flatpak built (KDE runtime 6.11, the pinned libraries plus libass and LuaJIT; starts and plays on Fedora KDE with `nvdec` and the colour tag accepted; bundle installs), owner checkpoint on the four packages pending (plan 29 Task 1 steps 4–5, Task 3) |
| 5. CI and releases   | In progress | Requirements written; PR checks built; release build built, owner check of a v9.9.9 manual run pending (plan 25 Task 2 step 3); version check built (`cargo xtask check-version`, in the PR checks and the release build); `cargo xtask run` built next to the scripts, owner check on Windows pending (plan 28 Task 2 step 6); pin check built (`cargo xtask check-pins`, in the PR checks and the release build); release tool built (`cargo xtask release <part>`: the bump on `release/vX.Y.Z` and the release pull request; README "Releasing"), owner run on the real repository pending (plan 30 Task 2 step 4); tagging on merge built (`tag-release.yml` and `cargo xtask release-tag`: tags the pushed commit when the push changed the version, and calls the release build; README "Releasing"), its first real run is plan 32 step 2 |

### Keeping it up to date

Update this section in the same change that implements any part of the MVP.

## Risks

- **Linux packaging with a bundled libmpv and Qt.** Building libmpv, FFmpeg
  and libplacebo in CI, and bundling Qt with its Wayland plugin, is the
  largest piece of new work. _Handling:_ do it early (step 1 needs libmpv on
  the Linux runner anyway), pin every source, and keep the AppImage and
  Flatpak on the same libmpv version.
- **HDR inside the packages.** A libmpv built without a needed feature, the
  Flatpak sandbox blocking `color-management-v1`, or NVIDIA `nvdec` missing in
  the Flatpak (it needs the NVIDIA GL extension from the host) could break HDR
  only in the packaged builds. _Handling:_ exit criterion 2; log the libmpv
  build, hwdec in use and the colour tag at startup so a broken package shows
  why.
- **MSIX file-system virtualisation.** A packaged app's writes under
  `%APPDATA%` can be redirected to a private per-package folder, so the file
  that **Edit mpv.conf** opens in an outside editor might not be the one
  Kinoteka reads, and the README's path would be wrong for Store users.
  _Handling:_ the builder checks this in step 5 and either opts the
  configuration folder out of virtualisation in the manifest or documents
  the real path and opens that one.
- **Shortcuts on Windows** while mpv's own window has the focus (see area
  3). _Handling:_ D-3.1, done in plan 21a: Qt handles all input.
- **GPU detection picks the wrong `hwdec`.** _Handling:_ it only sets a
  default in a file the user can edit; `auto-safe` is the fallback.

## Open questions

None at the moment.
