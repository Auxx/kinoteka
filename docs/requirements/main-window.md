# Main window

> Status: **Approved** (owner, 2026-11-30)

This file covers what the user sees and touches in Kinoteka's main window:
the menu bar, the control bar below the video and its full-screen form, the
keyboard and mouse input, the About window, opening a file from the
command line, the window title, dropping a file on the video, and the
welcome screen shown until the first file loads. It is MVP area 3,
[Main window](../product/mvp.md#3-main-window-req-ui). What
the menu entries and controls do is in [playback](playback.md) and
[configuration](configuration.md); this file says where they are, what they
are called and how they behave as UI. Points marked _(My call.)_ come from
the MVP with that mark, or were decided while writing this file.

The look comes from the platform's Qt Quick Controls style: FluentWinUI3 on
Windows, `org.kde.desktop` on KDE (D-1.1), or `org.kde.union` when KDE's
widget style is Union (D-1.3). Every Qt surface that can overlap
the video (menus, submenus, tooltips, dialogs, the full-screen controls) is
its own native window, so it shows above the video, and menus and submenus
open and close without animation (D-1.2).

## REQ-UI-001: Menu bar

The **menu bar** at the top of the main window has three menus. Their
entries, with the mnemonic (`&`) and shortcut each has, are: _(My call.)_

- **`&File`**
  - **`&Open file…`** (`Ctrl+O`): the native file dialog, filtered to video
    files (REQ-PLAY-001) with an "All files" choice; the chosen file is
    opened.
  - **`Open &URL…`** (`Ctrl+U`): the Open URL dialog (REQ-UI-008).
  - **`&Recent files`** ▸: one entry per file in Recent files
    (REQ-PLAY-005), newest first, showing the file name; then a separator
    and **`&Clear list`**. Disabled when the list is empty.
  - **`&Edit mpv.conf`**: REQ-CONF-005.
  - separator
  - **`E&xit`**: quits Kinoteka the same way as the window's close button,
    so the position is saved first (REQ-PLAY-004).
- **`&Play`**
  - **`&Audio track`** ▸: **`No audio`**, then the audio tracks
    (REQ-PLAY-006).
  - **`&Subtitle track`** ▸: **`No subtitles`**, then the subtitle tracks
    (REQ-PLAY-006).
  - **`&Contrast ratio`** ▸: **`&Auto`**, **`&Infinite`**, and the `mpv.conf`
    value when it is a number (REQ-PLAY-009).
- **`&Help`**
  - **`&About Kinoteka`**: the About window (REQ-UI-004).

All submenus are ordinary cascading submenus. A text Kinoteka doesn't write
itself (a file name, a track label) shows as it is: an `&` in it is not
taken as a mnemonic. _(My call.)_ The menu bar is hidden in full screen.
It is as tall as its entries, with no padding above or below them, as in
other Windows and KDE apps. (Owner report, 2026-11-30.)

**Acceptance criteria**

- **AC-UI-001.1** The menu bar has exactly the menus and entries above, in
  that order, with those texts, mnemonics and separators. _(My call.)_
- **AC-UI-001.2** Every menu and submenu opens as its own native window
  above the video, with no open or close animation, on both platforms
  (D-1.2). Each opens on the main window's monitor, also when the window is
  snapped to a screen edge or maximised. (Owner report, 2026-11-30.)
- **AC-UI-001.3** A Recent files entry shows the file name, with an `&` in
  it shown as `&`; hovering it shows the full path as a tooltip, which also
  appears above the video, so two files with the same name in different
  folders can be told apart. Choosing it opens the file (AC-PLAY-005.3).
  _(My call.)_
- **AC-UI-001.4** Recent files is disabled when the list is empty; Clear
  list empties it (AC-PLAY-005.5), after which it is disabled.
- **AC-UI-001.5** The Audio track and Subtitle track submenus are disabled
  when no file is loaded (AC-PLAY-006.5); otherwise their entries are radio
  style, with the active one marked (AC-PLAY-006.2). The mark always shows
  mpv's active track, also right after the user picks one. While a file the
  user opened is loading, each submenu shows a disabled **Loading tracks…**
  entry in place of the tracks; an open submenu fills in and resizes by
  itself once they are known. (Owner decision, 2026-11-30.) The separator
  under No audio / No subtitles shows only when tracks follow it. (Owner
  report, 2026-11-30.)
- **AC-UI-001.6** Exit closes Kinoteka exactly as the window's close button
  does: the position is saved, and an open About window or message window
  closes with it.
- **AC-UI-001.7** The menu bar is not shown in full screen and is back when
  full screen is left.
- **AC-UI-001.8** The Contrast ratio submenu is disabled when no file is
  loaded and while a file the user opened is loading; otherwise its
  entries are radio style, with the value in effect for the current file
  marked, also right after the user picks one. The `mpv.conf` entry reads
  `<n>:1 (mpv.conf)`, e.g. `5000:1 (mpv.conf)`. _(My call.)_

## REQ-UI-002: Control bar

The **control bar** sits below the video. Top to bottom, left to right, it
holds:

- the seek bar, across the bar inside its padding (AC-UI-002.10);
- **Previous**, **Play/Pause** and **Next** as icon buttons; a separator;
  the time text, `position / duration` (`0:05 / 2:05`, `1:02:05 / 2:00:00`
  once the duration reaches an hour, `--:-- / --:--` with no file or an
  unknown duration); in the full-screen controls only, the current file's
  name; empty space; **Full screen** as an icon button; **Picture
  adjustments** as a toggle button; a separator; **Mute** as an icon button;
  the volume slider (0–100).

**Full screen** toggles full screen, as F11 does (REQ-UI-003). (Owner
request, 2026-12-07.)

The **Picture adjustments** button (tooltip `Picture adjustments`, shown
pressed while the panel is open) opens the **adjustment panel**: a row above
the seek bar with Brightness, Contrast and Gamma, in that order, sharing the
width equally, each an icon with its name as a tooltip and a horizontal
slider (REQ-PLAY-010). Each slider runs from -100 to 100 and shows the value
in effect for the current file, with a visible notch at 0 (also when
`mpv.conf` sets another default). A drag snaps to 0 within 4 of it and
otherwise gives whole numbers; the wheel changes the value by 1 per notch, up
raises it; the picture changes live while dragging. The panel slides in and
out in 150 ms, like the full-screen controls' fade. It is closed at start and
its state is not saved; it stays as it is across files and when full screen
is entered or left. In full screen it hides and returns with the full-screen
controls; their hover area is as tall as the bar, the open panel included;
dragging one of these sliders keeps the controls open, as the seek bar does.
The sliders and the shortcuts (AC-UI-003.10) are disabled with no file
loaded and while a file the user opened is loading; the toggle button always
works. Like the rest of the bar, nothing in it takes the keyboard focus.
(Issue #96.)

The icons come from the platform's icon theme, by their standard
freedesktop names (`media-skip-backward`, `media-playback-start`,
`media-playback-pause`, `media-skip-forward`, `view-fullscreen`,
`view-restore`, `brightness-high`, `contrast`, `adjustcurves`,
`audio-volume-high`, `audio-volume-muted`), so they look
like the system's own: on Windows the Segoe Fluent Icons glyphs Qt maps
those names to, on Linux the user's icon theme (Breeze on KDE). The
exceptions are on Windows. **Full screen** uses the Segoe Fluent Icons
glyphs **ChromeFullScreen** (U+E92D) while windowed and
**ChromeBackToWindow** (U+E92C) in full screen, not the glyphs Qt maps
`view-fullscreen` and `view-restore` to (FullScreen, U+E740, and
UpdateRestore, U+E777, a circular "revert" arrow). (Issue #64, owner
decision 2026-12-11.) The picture adjustments use **Brightness**
(U+E706) for `brightness-high`, **Contrast** (U+E7A1) for `contrast`, and
the line chart **AreaChart** (U+E9D2) for `adjustcurves`, the Gamma slider
and the Picture adjustments button alike. (Issue #96.) Kinoteka
bundles Breeze's copies of these eleven icons
and uses one whenever the theme lacks it or no theme is known (the AppImage in
bundled Qt mode, which runs without KDE's platform theme). Icons are tinted with the style's
text colour, so they follow light and dark themes. (Owner decision,
2026-11-30.)

Each icon button has a tooltip. No control in the bar takes the keyboard
focus, so a shortcut like Space always reaches Kinoteka (REQ-UI-003).
_(My call.)_

In full screen the control bar is replaced by the **full-screen controls**:
the same bar, over the bottom of the video. They are hidden until the mouse
enters the area at the bottom edge where the bar shows, which is as tall as
the bar; they fade in while the mouse is over them and fade out when it
leaves, with no time-out; a drag of the seek bar, the volume slider or one
of the adjustment sliders keeps them open until the button is released.
(Owner decision at the Windows
prototype's checkpoint 3; the hover area was a 12 px strip until the owner
found it too hard to hit, and the fade was added at the same time.) They
are a separate top-level window on Windows and a child window of the main
window on Wayland (D-1.2).

The title bar is hidden in full screen, so the full-screen controls show
the current file's name after the time text. (Issue #66, 2026-12-11.)

**Acceptance criteria**

- **AC-UI-002.1** The control bar has the seek bar above a row with, in this
  order, Previous, Play/Pause, Next, a separator, the time text, in the
  full-screen controls only the current file's name, a space that takes the
  remaining width, Full screen, Picture adjustments, a separator, Mute and
  the volume slider, and the adjustment panel's row above the seek bar while
  it is open (AC-UI-002.13 to AC-UI-002.16 carry its rules). At the window's
  minimum width nothing overlaps; the space shrinks first,
  then the file name is elided (AC-UI-002.12).
- **AC-UI-002.2** Previous and Next are enabled as AC-PLAY-002.2 says.
  Play/Pause is disabled with no file loaded; it shows a play icon when
  paused, at the end of a file or with no file, and a pause icon while
  playing. Its tooltip
  says what a click does: `Play` or `Pause`. The others' tooltips are
  `Previous`, `Next`, and `Mute` or `Unmute`. Full screen shows the
  full-screen icon and the tooltip `Full screen` while windowed, and the
  restore icon and `Exit full screen` in full screen. _(My call.)_
- **AC-UI-002.3** The full-screen controls have every control the control
  bar has, in the same order, and behave the same; they also show the file
  name (AC-UI-002.12).
- **AC-UI-002.4** The seek bar follows playback, except while the user drags
  it; dragging seeks live, and releasing it seeks exactly to where it was
  let go. It is disabled when the file can't be seeked (no file, an unknown
  duration).
- **AC-UI-002.5** Mute shows a muted icon while muted and the volume icon
  otherwise; the volume slider shows the volume and is disabled while muted
  (AC-PLAY-007.2). The volume slider is a plain slider, with no tick marks.
  (Owner report, 2026-11-30.)
- **AC-UI-002.6** The icons are the platform's: Segoe Fluent Icons glyphs
  on Windows 11, the icon theme's on Linux (Breeze on KDE). On Windows, Full
  screen shows ChromeFullScreen (U+E92D) while windowed and
  ChromeBackToWindow (U+E92C) in full screen, not FullScreen (U+E740) and
  UpdateRestore (U+E777). (Issue #64, owner decision 2026-12-11.) The
  picture adjustments show Brightness (U+E706) for Brightness, Contrast
  (U+E7A1) for Contrast, and the line chart AreaChart (U+E9D2) for Gamma and
  the Picture adjustments button. (Issue #96.) Each icon
  is visible and tinted to the text colour in the light and the dark theme
  of each platform's style.
- **AC-UI-002.7** Every icon shows in every package and development build:
  where the icon theme lacks one, or no theme is known (the AppImage in
  bundled Qt mode),
  Kinoteka's bundled Breeze copy is used; on Windows, where the font lacks
  ChromeFullScreen or ChromeBackToWindow, Full screen uses the icon Qt gives
  `view-fullscreen` or `view-restore`, ending with the bundled copy. No
  button is ever blank. _(My call.)_
- **AC-UI-002.8** Tooltips appear above the video, in the window and in
  full screen (D-1.2).
- **AC-UI-002.9** In full screen, once a file has loaded (AC-UI-009.1), the
  full-screen controls are hidden until the mouse enters the area at the bottom edge they show in, which is as tall
  as the control bar, and hide when it leaves, fading in and out; a drag on
  the seek bar, the volume slider or one of the adjustment sliders that ends
  outside them hides them only
  once the button is released.
- **AC-UI-002.10** In the window, the control bar's contents sit as far
  from its edges as in the full-screen controls, which add 8 px on every
  side, so there is space between the seek bar and the video. In both, there are 4 px
  between the seek bar and the row below it. (Issue #63, 2026-12-11; the
  same space at the sides too: _(My call.)_)
- **AC-UI-002.11** A vertical separator, the style's own (`ToolSeparator`),
  stands between Next and the time text and between Full screen and Mute,
  in the window and in the full-screen controls. (Issue #65, 2026-12-11.)
- **AC-UI-002.12** In the full-screen controls, the current file's name, as
  the window title shows it (REQ-UI-006: the file name, or a URL's decoded
  file name), follows the time text, 8 px after it, in the time text's
  colour. It is elided at its end (`…`) once the space before Full screen
  is gone, before anything else shrinks, and shows the whole name as a
  tooltip when elided. The control bar in the window doesn't
  show it. (Issue #66, 2026-12-11; the elision and tooltip: _(My call.)_)
- **AC-UI-002.13** The Picture adjustments button stands between Full screen
  and the separator before Mute, with the tooltip `Picture adjustments`, and
  is shown pressed while the panel is open. It works with or without a file
  loaded. _(My call.)_
- **AC-UI-002.14** The adjustment panel is a row above the seek bar with
  Brightness, Contrast and Gamma, in that order, sharing the width equally,
  each an icon with its name as a tooltip and a horizontal slider from -100
  to 100 showing the value in effect for the current file, with a visible
  notch at 0 (also when `mpv.conf` sets another default). A drag snaps to 0
  within 4 of it and otherwise gives whole numbers; the wheel changes the
  value by 1 per notch, up raises it; the picture changes live while
  dragging. Nothing in the panel takes the keyboard focus. _(My call.)_
- **AC-UI-002.15** The panel slides in and out in 150 ms, like the
  full-screen controls' fade. Its open state is not saved: it stays as it is
  across files and when full screen is entered or left. In full screen it
  hides and returns with the full-screen controls, whose hover area is as
  tall as the bar, the open panel included; dragging one of its sliders
  keeps the controls open, as the seek bar does (AC-UI-002.9). _(My call.)_
- **AC-UI-002.16** The sliders and the shortcuts (AC-UI-003.10) are disabled
  with no file loaded and while a file the user opened is loading; the
  toggle button always works. _(My call.)_

## REQ-UI-003: Keyboard and mouse

| Input        | Action                                  |
| ------------ | --------------------------------------- |
| Space        | Play/Pause                              |
| Alt+Enter    | Toggle full screen                      |
| Ctrl+O       | Open file…                              |
| Ctrl+U       | Open URL…                               |
| F11          | Toggle full screen                      |
| Esc          | Leave full screen (only in full screen) |
| 1 / 2        | Contrast down / up by 1                 |
| 3 / 4        | Brightness down / up by 1               |
| 5 / 6        | Gamma down / up by 1                    |
| Click        | Play/Pause (on the video)               |
| Double-click | Toggle full screen (on the video)       |

These work wherever the focus is in Kinoteka's main window, the full-screen
controls included, and whether or not a file is loaded (Space does nothing
then). Qt handles all keyboard and mouse input on both platforms, the video
included (D-3.1); mpv's video window takes no input, so the video can't be
dragged and the shortcuts match keys, not the characters they type. (Owner
report, 2026-11-30.)

In full screen, the cursor over the video is hidden after 2 seconds without
mouse movement and shown again when the mouse moves, as in the prototypes.

**Acceptance criteria**

- **AC-UI-003.1** Each input in the table does its action, in the window and
  in full screen, on both platforms.
- **AC-UI-003.2** On Windows, each shortcut also works after a click on the
  video, and a press and drag on the video does nothing. (Owner report,
  2026-11-30.)
- **AC-UI-003.3** While a menu is open, keys go to the menu: Space activates
  the highlighted entry, it doesn't play or pause. Shortcuts don't fire while
  a dialog of Kinoteka's (the file dialog, Open URL, a message, About) has
  the focus.
  _(My call.)_
- **AC-UI-003.4** No control in the control bar or the full-screen controls
  keeps the focus after a click, so Space after clicking a button or the
  volume slider plays or pauses.
- **AC-UI-003.5** Alt+Enter and F11 in full screen leave it, and the window
  comes back to the state it had before (normal or maximised).
- **AC-UI-003.6** Ctrl+O in full screen shows the file dialog, and Ctrl+U
  the Open URL dialog, above the video; if a platform shows one below the
  video, Kinoteka leaves full screen first. _(My call.)_
- **AC-UI-003.7** Shortcuts work with any keyboard layout active: Ctrl+O is
  the key marked `O` on a Russian (standard or Mnemonic) or any other
  layout. (Owner report, 2026-11-30.)
- **AC-UI-003.8** In full screen the cursor over the video hides after 2
  seconds without movement and comes back when the mouse moves; it never
  hides over the expanded full-screen controls.
- **AC-UI-003.9** A left click on the video plays or pauses, as Space does,
  in the window and in full screen; with no file it does nothing. Each
  click of a double-click plays or pauses, so a double-click toggles full
  screen and leaves playing or paused as it was. A press and drag, a right
  or middle click, a click on the control bar or the full-screen controls,
  and a click that closes an open menu don't play or pause. _(My call.)_
  (Owner request, 2026-12-02.)
- **AC-UI-003.10** Keys 1 and 2 step the contrast down and up by 1, keys 3
  and 4 the brightness, keys 5 and 6 the gamma; they repeat while held and
  work with the panel closed, and the values stop at -100 and 100. They
  follow this requirement's own rules: any keyboard layout (AC-UI-003.7),
  and not while a menu or dialog has the focus (AC-UI-003.3). _(My call.)_

## REQ-UI-004: About window

**Help → About Kinoteka** opens the **About window**: a small non-modal
window titled `About Kinoteka`, owned by the main window, with two lines of
text and a **Close** button: _(My call.)_

```
Kinoteka {version}
libmpv {mpv-version}
```

`{version}` is Kinoteka's version (the version in `Cargo.toml`, REQ-REL-005);
`{mpv-version}` is mpv's own `mpv-version` string, as libmpv reports it
(`mpv v0.42.0-38-gbcde6b93c`), shown as it is. Before mpv has started, the
second line reads `libmpv (not started)`. The text can be selected and
copied, for a bug report. _(My call.)_

**Acceptance criteria**

- **AC-UI-004.1** The About window shows the two lines and a Close button;
  its size fits its content, a long mpv version included, and it can't be
  resized. The video keeps playing and the main window stays usable while it
  is open.
- **AC-UI-004.2** Choosing About Kinoteka while the window is open brings
  the existing window forward and gives it the focus; there is never more
  than one. _(My call.)_
- **AC-UI-004.3** Close, Esc or the window's close button closes it;
  closing the main window closes it too.
- **AC-UI-004.4** The text can be selected and copied.

## REQ-UI-005: Command line

`kinoteka <file>` starts Kinoteka and opens the file through the same route
as File → Open file…, so it resumes (REQ-PLAY-004), goes to the top of Recent
files (REQ-PLAY-005), and a file that can't be played shows the error
(REQ-PLAY-008). The packages register Kinoteka as an "Open with" choice for
video files so that the desktop starts it this way; that is REQ-PKG's part
(plan 22). The other command-line options (`--screen`, `--fullscreen`,
`--quit-after`) are testing aids and not part of the user's interface.
_(My call.)_

**Acceptance criteria**

- **AC-UI-005.1** A file passed on the command line is opened at start as by
  File → Open file…: it resumes at its saved position and goes to the top of
  Recent files.
- **AC-UI-005.2** A path given relative to the current folder, and a path
  with characters that aren't valid Unicode on Linux, opens the right file.
- **AC-UI-005.3** A file on the command line that doesn't exist or can't be
  played starts Kinoteka anyway and shows the error (REQ-PLAY-008).
- **AC-UI-005.4** With no file on the command line, Kinoteka starts with no
  file open, on the welcome screen (REQ-UI-009); it doesn't reopen the last
  file (AC-PLAY-004.2).

## REQ-UI-006: Window title

The main window's title is `{file name} — Kinoteka` while there is a current
file, and `Kinoteka` with none, so the title bar and the taskbar say which
file of a folder is playing. The file name shows as it is. (Owner request,
2026-11-30.)

**Acceptance criteria**

- **AC-UI-006.1** The title follows the current file however it was opened
  (Open, Recent files, Previous/Next, auto-advance, the command line, a
  drop), also when it can't be played; with no file it is `Kinoteka`.

## REQ-UI-007: Drag and drop

A video file dragged from the file manager and dropped on the video, or on
the welcome screen in its place (REQ-UI-009), is opened as by **File → Open
file…**. Kinoteka's own drop handling does it, in Qt (D-3.1);
mpv's is off, and `drag-and-drop` in `mpv.conf` is an ignored option
(REQ-CONF-004). (Owner request, 2026-12-02.)

**Acceptance criteria**

- **AC-UI-007.1** A local file dropped on the video, in the window or in
  full screen, is opened through the same route as File → Open file…: it
  resumes (REQ-PLAY-004), goes to the top of Recent files (REQ-PLAY-005),
  sets the title (REQ-UI-006), and shows the error if it can't be played
  (REQ-PLAY-008). The main window is brought forward, so Space works at
  once. _(My call.)_
- **AC-UI-007.2** Of several dropped items, the first video file
  (REQ-PLAY-001) in natural order is opened. One file is opened per drop.
  _(My call.)_
- **AC-UI-007.3** Folders, files that aren't video files (a subtitle dropped
  on the film) and anything that isn't a local file (a link from a browser)
  are skipped; a drag with nothing left is refused (the cursor shows it
  can't be dropped) and a drop of it does nothing, so the file playing goes
  on. _(My call.)_
- **AC-UI-007.6** A drop is always a copy: holding Shift or Ctrl while
  dragging never moves or deletes the dropped file. (Review finding,
  2026-12-02.)
- **AC-UI-007.4** Dropping on the menu bar, the control bar or the
  full-screen controls does nothing. _(My call: the request names the
  video.)_
- **AC-UI-007.5** In the Flatpak, a dropped file keeps its real path, so its
  folder list, Previous and Next work as for File → Open file….

## REQ-UI-008: Open URL

**File → Open URL…** plays a direct `http` or `https` link to a video file,
as a one-off: a URL is not remembered. Web pages (YouTube and the like) are
not designed for; mpv's youtube-dl support may play them where `yt-dlp` is
installed, which the README describes. (Owner request, 2026-12-03.)

**Acceptance criteria**

- **AC-UI-008.1** The Open URL dialog is titled `Open URL` and has a `URL:`
  field and the buttons **Open** and **Cancel**. It opens with the field
  empty and focused, modal to the main window, as its own window above the
  video, in full screen too. Open is the default button (Enter) and is
  disabled while the field is empty or only spaces; Cancel and Escape close
  the dialog and do nothing else. _(My call.)_
- **AC-UI-008.2** The text is checked when Open is pressed. Spaces around it
  are ignored. It must start with `http://` or `https://` (any case),
  otherwise the error is `The URL must start with http:// or https://.`; it
  must be a valid URL with a host, otherwise `This isn't a valid URL. Check
  it for typos.` An error shows under the field; the dialog stays open with
  the text selected, and editing the text hides the error. _(My call.)_
- **AC-UI-008.3** A URL that passes the check closes the dialog and plays as
  a file does: the file playing first has its position saved
  (REQ-PLAY-004), and the URL becomes the current file. The window title
  shows the URL's last path segment, decoded and without the query (the
  host when the path is empty). The URL is not added to Recent files and
  gets no saved position, saved tracks or saved contrast. Previous and Next
  are disabled, and at its end Kinoteka stops on the last frame. _(My
  call.)_
- **AC-UI-008.4** The dialog checks only the form of the URL. A link that
  can't be played (not found, no network, not a video) shows the error of
  REQ-PLAY-008 with the whole URL. _(My call.)_
- **AC-UI-008.5** The same on Windows and Linux, in all four packages
  (AC-PKG-001.7).

## REQ-UI-009: Welcome screen

From start until the first file loads, the video area shows a **welcome
screen** instead of the black video: the app icon, `Welcome`, the buttons
**Open file…** and **Open URL…**, and **Recent files**. It is ordinary Qt
content on the theme's window background: the video window is hidden until
the first file loads, so nothing covers it (D-1.2). (Owner request,
2026-12-03.)

**Acceptance criteria**

- **AC-UI-009.1** At start, the video area shows the welcome screen, centred,
  on the theme's window background; no video window is shown. The menu bar
  is as with no file. The control bar is hidden, and in full screen the
  full-screen controls don't show, until the first file loads
  (AC-UI-009.5). The window doesn't change size when the bar appears: the
  video area gives up the bar's height, and the window's minimum size
  counts the bar's height while it is hidden. (Issue #67, 2026-12-11; the
  full-screen controls and the size: _(My call.)_)
- **AC-UI-009.2** Its **Open file…** and **Open URL…** buttons do what the
  File menu entries do.
- **AC-UI-009.3** Under the title `Recent files` it lists all of Recent
  files (REQ-PLAY-005), newest first, in a list 500 px wide: each row shows
  the file name and, below it, smaller and dimmer, its folder, both as they
  are (never markup) and elided; the full path shows as a tooltip. Ten rows
  show and the rest scroll; a window too short for ten shows fewer and still
  scrolls. A click opens the file as its menu entry does. With no recent
  files, `Or drop a video file here` shows instead. _(My call: the folder
  line and the hint.)_
- **AC-UI-009.4** A file that fails to open, by any route, shows the error
  (REQ-PLAY-008) and leaves the welcome screen as it was.
- **AC-UI-009.5** The first file that loads hides the welcome screen until
  Kinoteka restarts: it doesn't come back when a later file fails or ends.
  A file from the command line (REQ-UI-005) shows the welcome screen until
  it has loaded.
- **AC-UI-009.6** A file dropped on the welcome screen opens as on the video
  (REQ-UI-007). A click or double-click on it neither plays nor toggles full
  screen; F11 and Alt+Enter still do. None of it takes the keyboard focus.
  _(My call.)_

## Open questions

None at the moment.
