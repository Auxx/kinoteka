# Configuration

> Status: **Approved** (owner, 2026-11-29)

This file covers Kinoteka's configuration: where its folders are, the
`mpv.conf` it creates on first start, how it loads that file into libmpv, the
options it ignores, and **File → Edit mpv.conf**. It is MVP area 1,
[Configuration](../product/mvp.md#1-configuration-mpvconf-req-conf); the log
that several criteria write to is NF-1 in
[non-functional.md](../architecture/non-functional.md#nf-1-diagnostics).
Points marked _(My call.)_ come from the MVP with that mark, or were decided
while writing this file.

There is no settings window: `mpv.conf` is the configuration. Kinoteka never
writes to it after creating it, and a broken file never stops Kinoteka from
starting.

## REQ-CONF-001: Configuration and data folders

Kinoteka has two folders, both taken from a library call for the platform's
standard per-user locations for an app named "Kinoteka", not hard-coded:

| Folder                   | Windows                   | Linux                                                          | Holds                                                            |
| ------------------------ | ------------------------- | -------------------------------------------------------------- | ---------------------------------------------------------------- |
| **configuration folder** | `%APPDATA%\Kinoteka`      | `$XDG_CONFIG_HOME/Kinoteka` (normally `~/.config/Kinoteka`)    | `mpv.conf` only                                                  |
| **data folder**          | `%LOCALAPPDATA%\Kinoteka` | `$XDG_DATA_HOME/Kinoteka` (normally `~/.local/share/Kinoteka`) | `state.json`, `kinoteka.log`, the filtered copy (`mpv/mpv.conf`) |

Recent files and resume positions are per machine, so Kinoteka's state lives
in the local data folder, apart from `mpv.conf`. _(My call: the MVP allows
either folder.)_ Inside the Flatpak sandbox both resolve to the app's own
folders under `~/.var/app/org.hexmode.Kinoteka/`, which is expected.

For tests and development, the environment variables `KINOTEKA_CONFIG_DIR`
and `KINOTEKA_DATA_DIR`, when set and not empty, replace the two folders as
given. _(My call.)_

**Acceptance criteria**

- **AC-CONF-001.1** With no override set, the configuration folder is
  `Kinoteka` under the platform's per-user configuration folder and the data
  folder is `Kinoteka` under the platform's per-user local data folder, as in
  the table above.
- **AC-CONF-001.2** `KINOTEKA_CONFIG_DIR` and `KINOTEKA_DATA_DIR`, when set
  to a non-empty value, are used as the folders as given (no `Kinoteka`
  appended); an empty value counts as unset.
- **AC-CONF-001.3** The configuration folder holds nothing Kinoteka writes
  except `mpv.conf`; the state, the log and the filtered copy are in the
  data folder.
- **AC-CONF-001.4** In the MSIX package, when the real `%APPDATA%\Kinoteka`
  doesn't exist, Windows keeps the configuration folder in the package's
  private folder
  (`%LOCALAPPDATA%\Packages\<package family name>\LocalCache\Roaming\Kinoteka`),
  which the README names; when it exists, the real folder is used. Either
  way Edit mpv.conf opens the file Kinoteka loads (AC-CONF-005.5, D-4.4).
  _(Owner decision, 2026-12-10.)_
- **AC-CONF-001.5** The startup log records both folders (NF-1.2).

## REQ-CONF-002: Default `mpv.conf`

At startup, if `mpv.conf` does not exist in the configuration folder,
Kinoteka creates the folder and the file with defaults for HDR playback,
then loads it. The file starts with a short comment header that says the
file belongs to the user, that changes take effect on the next start, and
points to the README's list of ignored options; then:

```
profile=high-quality
hwdec=<see below>
video-sync=display-resample
interpolation=yes
tscale=oversample
```

`hwdec` is chosen once, when the file is created: `nvdec` on Linux when every
display GPU Kinoteka finds is NVIDIA, otherwise `auto-safe`. Windows always
gets `auto-safe` (mpv's D3D11 output uses `d3d11va`; `nvdec` does not work
with it). A machine with an NVIDIA GPU and another GPU, or one where detection
fails, gets `auto-safe`. _(My call: the owner asked for `nvdec` on NVIDIA;
`nvdec` only works when the NVIDIA GPU also renders, which Kinoteka can't
tell on a mixed machine.)_

`target-colorspace-hint`, `vo`, `gpu-api` and `gpu-context` are not in the
defaults: Kinoteka sets the output itself (REQ-CONF-004).

**Acceptance criteria**

- **AC-CONF-002.1** When `mpv.conf` is missing at startup, Kinoteka creates
  the configuration folder (if needed) and the file, and the same start
  loads it.
- **AC-CONF-002.2** The created file contains the comment header and exactly
  the five options above, with `hwdec` chosen as described.
- **AC-CONF-002.3** When `mpv.conf` exists, whatever it contains (even
  nothing), Kinoteka never writes to it: it never rewrites, upgrades or
  "repairs" it. _(My call.)_
- **AC-CONF-002.4** If the user deletes `mpv.conf`, the next start creates
  it again as in AC-CONF-002.1. _(My call.)_
- **AC-CONF-002.5** If the file can't be created (for example, the folder
  is not writable), Kinoteka logs the error and starts anyway, as with an
  empty `mpv.conf`.

## REQ-CONF-003: Loading `mpv.conf`

Kinoteka reads `mpv.conf` with mpv's own syntax, including `[profile]`
sections and profiles that mpv applies later on its own (`profile-cond`), and
gives it to libmpv minus the ignored options (REQ-CONF-004). How the file
reaches libmpv is the builder's choice (the plans use a filtered copy in the
data folder). Only this file is loaded: mpv's own configuration folder
(`~/.config/mpv`, `%APPDATA%\mpv`, `portable_config`) is never read.
_(My call.)_ Changes take effect on the next start; there is no live reload.

**Acceptance criteria**

- **AC-CONF-003.1** An option in `mpv.conf` that is not ignored takes effect
  in libmpv, at the top level and inside a profile that is applied.
- **AC-CONF-003.2** A syntax error or an unknown option in `mpv.conf` does
  not stop Kinoteka from starting or from playing: the bad line is skipped
  and logged, and the other lines still apply. _(My call.)_ If libmpv refuses
  to start with the file at all, Kinoteka logs it and starts libmpv without
  the file, so playback still works.
- **AC-CONF-003.3** A missing, unreadable or non-UTF-8 `mpv.conf` does not
  stop Kinoteka from starting: a missing or unreadable file counts as empty
  (and is logged), a non-UTF-8 file is read with the invalid bytes replaced.
- **AC-CONF-003.4** Files in mpv's own configuration folders
  (`~/.config/mpv/mpv.conf`, `input.conf`, `scripts/`, `watch_later/`) have
  no effect on Kinoteka.

## REQ-CONF-004: Ignored options

Kinoteka ignores the `mpv.conf` options that would break it or that it sets
itself; Kinoteka's own values always win. The authoritative list is
`IGNORED` in `src/conf/filter.rs`, mirrored in the README's `mpv.conf`
section with a one-line reason each. The list at the time of writing, the
same on both platforms _(My call: nothing on it is safe on either platform)_;
`*` marks a prefix, so `autofit*` covers `autofit-larger` too:

| Option(s)                                                                                          | Reason                                                 |
| -------------------------------------------------------------------------------------------------- | ------------------------------------------------------ |
| `vo`, `wid`, `gpu-api`, `gpu-context`                                                              | Kinoteka chooses the video output and its window.      |
| `fullscreen`, `fs`, `border`, `geometry`, `autofit*`, `ontop`, `force-window`                      | Kinoteka manages its own window.                       |
| `target-colorspace-hint`, `target-trc`, `target-prim`, `target-peak`                               | Kinoteka sets the output colour space for each file.   |
| `input-default-bindings`, `input-vo-keyboard`, `input-conf`, `osc`, `cursor-autohide`              | Kinoteka handles input and its own controls.           |
| `drag-and-drop`                                                                                    | Kinoteka opens dropped files itself.                   |
| `keep-open`, `idle`                                                                                | Kinoteka needs mpv to stay open to play the next file. |
| `loop`, `loop-file`, `loop-playlist`                                                               | Kinoteka plays the next file when one ends.            |
| `pause`                                                                                            | Kinoteka starts every file it opens playing.           |
| `save-position-on-quit`, `resume-playback`, `watch-later*`, `write-filename-in-watch-later-config`, `ignore-path-in-watch-later-config`, `start` | Kinoteka remembers positions itself. |
| `include`, `config`, `config-dir`                                                                  | Kinoteka loads `mpv.conf` itself.                      |

`idle` and `force-window` are added to the MVP's starting list: `idle=no`
makes mpv quit when a file fails, and `force-window` opens mpv's own window.
_(My call.)_ `loop`, `loop-file`, `loop-playlist`, `start` and `pause` are
added by the playback requirements: a looping file never ends, so
auto-advance never happens (AC-PLAY-003.4), and `start` or `pause` would
override where and how Kinoteka starts a file (AC-PLAY-004.8). (Owner
decision, 2026-11-29.) Changing the list means changing `IGNORED` and the README
together; this file's table is then updated too.

Commenting out lines is not enough on its own: mpv's built-in profiles set
some of these options too (`profile=pseudo-gui` sets `force-window` and
`idle`, `profile=encoding` sets `vo`, `keep-open` and `osc`). So once mpv has
loaded `mpv.conf`, Kinoteka sets its own options again, and sets every other
listed option that a built-in profile of the pinned libmpv changes back to
mpv's default. _(My call.)_

**Acceptance criteria**

- **AC-CONF-004.1** An option on the list has no effect, whatever its value;
  Kinoteka's own value, or mpv's default where Kinoteka sets none, applies.
- **AC-CONF-004.2** Every form of an ignored option is ignored: with a
  leading `--` (`--vo=gpu`), its `no-` form (`no-osc`), and its alias
  (`fs` as well as `fullscreen`). An option whose name only starts like an
  ignored one (`osc-layout`, `vo-something`) is not ignored, unless the list
  entry is a prefix.
- **AC-CONF-004.3** An ignored option inside a `[profile]` section is
  ignored too, including profiles mpv applies later through `profile-cond`.
- **AC-CONF-004.4** Each ignored option is written to the log at warning
  level with its line number in `mpv.conf` and its name as written. There is
  no on-screen warning. _(My call.)_
- **AC-CONF-004.5** The README has a `mpv.conf` section that says where the
  file lives on each platform (and in the Flatpak), the defaults, that
  changes apply on the next start, and lists every option in `IGNORED` with
  its reason; a test fails when the README misses one.
- **AC-CONF-004.6** A built-in profile named in `mpv.conf` (for example
  `profile=pseudo-gui` or `profile=encoding`), at the top or inside a
  `[profile]` section, changes none of the listed options: each has
  Kinoteka's value, or mpv's default where Kinoteka sets none.

## REQ-CONF-005: Edit mpv.conf

**File → Edit mpv.conf** opens `mpv.conf` in an outside editor. On Linux it
asks the desktop to open the file (`xdg-open`, or the portal in the Flatpak).
On Windows it uses the program associated with `.conf` files, else the one
for `.txt` files, else Notepad, so it never lands on Windows' "How do you
want to open this file?" prompt. _(My call.)_ Changes take effect the next
time Kinoteka starts. _(My call.)_

**Acceptance criteria**

- **AC-CONF-005.1** On Windows, Edit mpv.conf opens the file with the
  program associated with `.conf`; when there is none, with the program
  associated with `.txt`; when there is none either, with Notepad.
- **AC-CONF-005.2** On Linux, Edit mpv.conf opens the file with the desktop's
  default application for it, inside and outside the Flatpak.
- **AC-CONF-005.3** If `mpv.conf` is missing when Edit mpv.conf is chosen, it
  is created first as in REQ-CONF-002, then opened.
- **AC-CONF-005.4** If the file can't be opened, Kinoteka logs the reason
  and shows an error with the file's full path.
- **AC-CONF-005.5** The file opened is the one Kinoteka loads at its next
  start. In the MSIX package the editor gets its physical path: the
  package's private copy if it exists, else the real
  `%APPDATA%\Kinoteka\mpv.conf` if it exists, else the private one
  (AC-CONF-001.4, D-4.4).

## Open questions

None at the moment.
