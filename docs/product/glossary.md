# Glossary

> Status: **Draft**

This glossary defines the terms used in the product's documentation, code and
UI. Where a word has more than one common meaning, the glossary picks one and
lists the words to avoid.

Terms are grouped by area. Within each group they are listed in a logical order
rather than alphabetically.

## CI and releases

**PR checks**
: The checks GitHub Actions runs on every pull request and every push to
`master`, on a Windows and a Linux runner: formatting, Clippy, the tests and
the version check, and a build against the oldest Qt the AppImage accepts,
after the title check on a pull request. _Avoid_ CI checks, pipeline, build
checks.

**Title check**
: The first of the PR checks on a pull request: it fails if the title is
in the _Conventional Commits_ style (AC-REL-001.5). _Avoid_ PR lint, title
lint.

**Version check**
: The release tool's command that fails when the files it lists as
carrying the version disagree. _Avoid_ version lint, version validation.

**Release tool**
: The command the owner runs to start a release (`cargo xtask release
<part>`). It bumps the version and opens the release pull request; it never
pushes to `master`. _Avoid_ release script, bump script.

**Release pull request**
: The pull request the release tool opens from the branch `release/vX.Y.Z`,
containing only the version bump. Merging it tags the release. _Avoid_ bump
PR, version PR.

**Release build**
: The GitHub Actions workflow that runs for a `v*` tag: it checks the tag
against the version, builds the four packages and publishes the GitHub
release. _Avoid_ release pipeline, release job, deploy.

## Packages

**Package**
: One of the four forms Kinoteka is shipped in: the NSIS installer, the
MSIX package, the AppImage and the Flatpak bundle (REQ-PKG-001). The release
build attaches all four to the GitHub release. _Avoid_ build, artifact,
distribution (for a package).

**App ID**
: `org.hexmode.Kinoteka`: the Flatpak ID, the name of the `.desktop` file
and of the AppStream metainfo, the Wayland app ID and the icon name
(REQ-PKG-001). _Avoid_ bundle ID, application identifier.

**Pinned libraries**
: The library sources a package builds or downloads (libmpv, and on Linux
FFmpeg and libplacebo), each fixed in `third_party/` by version, URL and
SHA-256, so that an upgrade is a reviewed change (REQ-PKG-006). _Avoid_
vendored libraries, bundled dependencies (for the pins).

**System Qt mode**
: The AppImage running Kinoteka on the host's own Qt, plugins and
styles, chosen at start when the host's Qt is recent and complete
(AC-PKG-004.3, AC-PKG-004.10). _Avoid_ host mode, native mode.

**Bundled Qt mode**
: The AppImage running Kinoteka on the Qt it carries, with Fusion;
chosen when the host's Qt doesn't pass the check (AC-PKG-004.11).
_Avoid_ fallback mode, compatibility mode.

## Configuration

**Configuration folder**
: The per-user folder that holds `mpv.conf` and nothing else Kinoteka
writes: `%APPDATA%\Kinoteka` on Windows (in the MSIX, the package's private
folder unless the real one exists), `$XDG_CONFIG_HOME/Kinoteka` on
Linux (REQ-CONF-001, AC-CONF-001.4). _Avoid_ settings folder, config dir (in prose).

**Data folder**
: The per-user, per-machine folder that holds Kinoteka's state
(`state.json`), its log (`kinoteka.log`) and the filtered copy:
`%LOCALAPPDATA%\Kinoteka` on Windows (in the MSIX, the package's private
folder unless the real one exists), `$XDG_DATA_HOME/Kinoteka` on Linux (REQ-CONF-001, AC-PKG-003.4). _Avoid_ cache folder, app data (for this folder alone).

**Ignored option**
: An `mpv.conf` option that Kinoteka does not pass to libmpv, because it
would break Kinoteka or Kinoteka sets it itself; the list is `IGNORED` in
`src/conf/filter.rs` and the README (REQ-CONF-004). _Avoid_ blocked option,
forbidden option, overridden option.

**Filtered copy**
: The copy of the user's `mpv.conf` with every ignored option turned into a
comment, written to `mpv/mpv.conf` in the data folder at each start; it is
the file libmpv actually loads. _Avoid_ sanitised config, generated config.

## Playback

**Current file**
: The file or URL most recently opened, by any route, even if it failed to
play; Previous and Next move from it (REQ-PLAY-002). _Avoid_ active file,
loaded file.

**Folder list**
: The video files directly in the folder of the file being played, in
natural order; Previous, Next and auto-advance move through it
(REQ-PLAY-001). _Avoid_ playlist, queue.

**Natural order**
: File names compared with numbers by value, so `9` comes before `10`, and
text case-insensitively (REQ-PLAY-001). _Avoid_ alphabetical order, sort
order (for this order).

**Saved position**
: Where Kinoteka stopped playing a file, kept in `state.json`; the file
starts there when it is next opened (REQ-PLAY-004). _Avoid_ bookmark, watch
later, resume point.

**Saved tracks**
: The audio and subtitle track kept with a file in `state.json`, saved with
its position and restored when it is next opened (REQ-PLAY-006). _Avoid_
track memory, remembered tracks.

**Saved contrast ratio**
: The **Play → Contrast ratio** choice kept with a file in `state.json`
under the key `contrast` and applied when it is next opened; a file
without one plays with the `target-contrast` of `mpv.conf` (REQ-PLAY-009).
_Avoid_ contrast memory, black level setting.

**Picture adjustments**
: The brightness, contrast and gamma values the viewer adjusts for the
current file, with mpv's options of the same names; the Adjustment panel
and the keys 1 to 6 set them (REQ-PLAY-010). _Avoid_ picture settings,
image adjustments, colour adjustments.

**Saved adjustments**
: The three picture adjustment values kept with a file in `state.json`
and applied when it is next opened; a value at its default is not kept
(REQ-PLAY-010). _Avoid_ adjustment memory, remembered adjustments.

**Finished file**
: A file stopped within the last 5% of its duration or played to the end;
it has no saved position (REQ-PLAY-004). _Avoid_ watched, completed.

**Recent files**
: The 20 files opened most recently, newest first, shown under **File →
Recent files** (REQ-PLAY-005). _Avoid_ history, recently played.

**Track**
: One audio or subtitle stream of the current file, as mpv lists it in
`track-list` (REQ-PLAY-006). _Avoid_ stream (in the UI), channel.

## Main window

**Menu bar**
: The File, Play and Help menus at the top of the main window; hidden in
full screen (REQ-UI-001). _Avoid_ main menu, toolbar.

**Control bar**
: The seek bar, the row of buttons, time text, separators and volume
slider below the video, and the Adjustment panel above the seek bar
(REQ-UI-002); hidden while the welcome screen shows.
_Avoid_ toolbar, transport bar, OSC.

**Adjustment panel**
: The row of the three sliders — Brightness, Contrast and Gamma — in the
control bar, opened by the Picture adjustments button; the keys 1 to 6
step the values while it is open or closed (REQ-UI-002, REQ-UI-003).
_Avoid_ adjustment dialog, picture panel, sliders panel.

**Full-screen controls**
: The control bar in full screen: a separate window over the bottom of the
video, as tall as the control bar and hidden until the mouse enters it,
fading in and out; unlike the control bar, it shows the current file's
name, and it doesn't show while the welcome screen shows (REQ-UI-002,
REQ-UI-009). _Avoid_ overlay (in prose), OSD, OSC.

**Welcome screen**
: What the video area shows from start until the first file loads: the
app icon, **Open file…** and **Open URL…**, and Recent files
(REQ-UI-009). _Avoid_ start page, splash screen, home screen.

**About window**
: The non-modal window from **Help → About Kinoteka** with Kinoteka's and
libmpv's versions (REQ-UI-004). _Avoid_ About dialog, About box.

## Open questions

None at the moment.