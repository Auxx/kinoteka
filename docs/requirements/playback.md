# Playback

> Status: **Approved** (owner, 2026-11-29)

This file covers what Kinoteka does around playing a file: the folder list,
Previous and Next, carrying on to the next file, resuming where a file was
stopped, recent files, audio and subtitle tracks, volume and mute, what happens
when a file can't be played, the contrast ratio and the picture adjustments.
It is MVP area 2, [Playback](../product/mvp.md#2-playback-req-play). The menus
and buttons that reach these features are area 3 (main window); this file says
what they do, not how they look. Kinoteka's state is stored in `state.json` in
the data folder (REQ-CONF-001). Points marked _(My call.)_ come from the MVP
with that mark, or were decided while writing this file.

Throughout, a file is **opened** by any of these routes: **File → Open
file…**, an entry in **Recent files**, Previous, Next, auto-advance, the
command line, or a drop on the video (REQ-UI-007).
Every path Kinoteka keeps is first made absolute (`std::path::absolute`) and
then has its `.` and `..` parts removed lexically, so `~/films/x/../a.mkv` is
kept as `~/films/a.mkv`. Two such paths name the same file when they are
equal, compared case-insensitively on Windows (Unicode lower case, as
`char::to_lowercase` gives) and exactly on Linux, so `C:\Films\A.mkv` and
`c:\films\a.mkv` are one file. Symbolic links and Windows short names
(`FILMS~1`) are not resolved: the same file reached by two such paths counts
as two files. _(My call: resolving links would need the file to exist, and a
missing recent file still has to be matched.)_ A kept path keeps the
spelling it was first opened with: opening `c:\films\a.mkv` again doesn't
change a kept `C:\Films\A.mkv`. (Owner decision, 2026-11-29.)

## REQ-PLAY-001: Folder list

The **folder list** is the video files directly in the folder of the file
being played (no subfolders), in natural order by name. A **video file** is a
regular file, or a symbolic link to one, whose extension is one of `mkv`,
`mp4`, `m4v`, `webm`, `avi`, `mov`, `wmv`, `ts`, `m2ts`, `mts`, `mpg`,
`mpeg`, `ogv`, `flv`, compared case-insensitively. _(My call.)_

**Natural order** compares file names without their extension (the stem:
`a.b` for `a.b.mkv`), as runs of ASCII digits and runs of other characters,
run by run from the start:

1. Two text runs compare case-insensitively; two digit runs by their numeric
   value whatever their length, so `08`, `09`, `10`, `11`, and `Ep 2` before
   `Ep 10`. Where one name has a text run and the other a digit run, the text
   run comes first (`Ep a` before `Ep 1`).
2. When one stem runs out first and all its runs were equal, it comes first
   (`Ep` before `Ep 1`).
3. When the stems are equal so far, the one with fewer leading zeros comes
   first (`1` before `01`).
4. Still equal: the extension, case-insensitively (`x.avi` before `x.mkv`);
   then the names' exact bytes, so no two files ever tie.

_(My call.)_

The folder is read again each time Previous, Next or auto-advance needs it,
so files added or removed while watching are noticed. _(My call.)_ A file
whose extension isn't on the list still plays when opened; it is not in the
folder list, but its neighbours are the video files that sort just before and
after its name. _(My call.)_

**Acceptance criteria**

- **AC-PLAY-001.1** The folder list is in natural order: numbers compare by
  value (`9.mkv` before `10.mkv`, `Ep 2` before `Ep 10`), text comes before a
  number in the same place (`Ep a` before `Ep 1`), a stem that ends first
  comes first (`Ep` before `Ep 1`), and the same number written with more
  leading zeros comes after (`1` before `01`). _(My call.)_
- **AC-PLAY-001.2** Text compares case-insensitively (`a 2` before `B 1`);
  names that differ only by case or by extension are ordered by extension,
  case-insensitively, then by their exact bytes (`Ep 1.mkv` before
  `ep 1.mp4`). _(My call.)_
- **AC-PLAY-001.3** Only video files directly in the folder are in the list:
  subfolders and their contents, other files (`cover.jpg`, `ep1.srt`,
  `.DS_Store`) and files with no extension are left out; `A.MKV` is in.
- **AC-PLAY-001.4** A file added to or removed from the folder after the
  current file was opened is taken into account by the next Previous, Next or
  auto-advance.
- **AC-PLAY-001.5** A file opened with an extension not on the list, or
  deleted while it plays, still has neighbours: the video files whose names
  sort just before and after its own.
- **AC-PLAY-001.6** A folder that can't be read (a removed drive, no
  permission) gives no neighbours; it never stops playback of the current
  file.

## REQ-PLAY-002: Previous and Next

Previous plays the file before the current one in the folder list, Next the
one after. Each is disabled when there is no such file or no current file.
A file opened by Previous or Next starts playing even if the one before was
paused. _(My call.)_

The **current file** is the file most recently opened, by any route, even if
it failed to play: Previous and Next still move from it. There is no current
file only before the first file is opened. _(My call.)_

**Acceptance criteria**

- **AC-PLAY-002.1** Previous opens the neighbour before the current file,
  Next the neighbour after it (REQ-PLAY-001), and each starts it playing.
- **AC-PLAY-002.2** Previous is disabled on the first file of the folder
  list, Next on the last; both are disabled when there is no current file,
  and when the current file is the only video file in its folder. A current
  file that failed to play (REQ-PLAY-008) keeps its neighbours, so Previous
  and Next stay enabled as for any other file.
- **AC-PLAY-002.3** Whether Previous and Next are enabled is worked out when
  a file loads and again when either is used; if the folder changed, the
  action uses the folder as it is now.

## REQ-PLAY-003: Auto-advance

When a file plays to its end, Kinoteka opens the next file in the folder list
and plays it. After the last file it stops at the end of that file, showing
its last frame, as the prototypes do now; Play then plays it again from the
start. A seek to the very end counts as reaching the end. If the next file
can't be played, Kinoteka shows the error (REQ-PLAY-008) and goes no further.
_(My call.)_

**Acceptance criteria**

- **AC-PLAY-003.1** When the current file reaches its end, by playing or by a
  seek to the end, Kinoteka opens the next file in the folder list and plays
  it, once per end: it never skips two files.
- **AC-PLAY-003.2** At the end of the last file in the folder list, Kinoteka
  stops on that file's last frame and opens nothing; Play restarts the file.
- **AC-PLAY-003.3** If the file auto-advance opens can't be played, Kinoteka
  shows the error (REQ-PLAY-008), keeps that file as the current file with
  nothing playing, and doesn't try the file after it. Previous and Next
  stay usable (AC-PLAY-002.2). _(My call.)_
- **AC-PLAY-003.4** Auto-advance doesn't depend on looping options in
  `mpv.conf`: `loop`, `loop-file` and `loop-playlist` are ignored options
  (REQ-CONF-004), so every file reaches its end.

## REQ-PLAY-004: Resume

Kinoteka remembers where each file was stopped and starts it there the next
time it is opened, by any route, without asking. A file's position is saved
when playback of it stops: another file is opened (including the same file
again), auto-advance moves on, or Kinoteka exits. While a file plays, its
position is also saved every 30 seconds, so a crash or a logout loses at most
30 seconds. _(My call.)_

A **finished file** is one stopped within the last 5% of its duration, or
played to the end: its **saved position** is cleared, and it starts from the
beginning next time. _(My call.)_ A duration mpv reports as 0 or less counts
as known, so every stop of that file is a finish. (Owner decision,
2026-11-29.) A file whose duration is unknown keeps its
position unless it reached its end. A file with no saved position starts at
the beginning, and every file Kinoteka opens starts playing: `start` and
`pause` in `mpv.conf` are ignored options (REQ-CONF-004). _(My call.)_
Positions are kept only for the files in Recent files
(REQ-PLAY-005) and dropped when a file falls off that list. _(My call.)_

**Acceptance criteria**

- **AC-PLAY-004.1** A file opened by any route (Open file…, Recent files,
  Previous, Next, auto-advance, the command line, a drop on the video) that
  has a saved position
  starts at that position, with no prompt. Opening the file that is playing
  restarts it at its current position. _(My call.)_
- **AC-PLAY-004.2** The position is saved when another file is opened, when
  auto-advance moves on, and when Kinoteka exits (also while paused), and
  every 30 seconds while a file plays. After Kinoteka is killed, the next
  time that file is opened it resumes within 30 seconds of where it was.
  Kinoteka doesn't reopen the last file on its own at start. _(My call.)_
- **AC-PLAY-004.3** A file stopped in the last 5% of its duration, or that
  reached its end (including by a seek to the end), is finished: its saved
  position is cleared and it next opens at the beginning. _(My call.)_
- **AC-PLAY-004.4** A file whose duration is unknown has no 5% rule: it
  keeps its saved position wherever it was stopped, unless it reached its end
  (AC-PLAY-004.3).
- **AC-PLAY-004.5** A file's saved position is dropped when the file falls
  off Recent files or the list is cleared. _(My call.)_
- **AC-PLAY-004.6** If `state.json` can't be written, playback goes on and
  the error is logged. _(My call.)_
- **AC-PLAY-004.7** If `state.json` is read but its content isn't
  Kinoteka's state (not JSON, or not the expected shape), Kinoteka renames it
  to `state.json.bad` (replacing an older one), logs a warning and starts
  with no recent files, positions or saved volume and mute. If it can't be
  read at all (locked by another program, no permission), Kinoteka logs an
  error, leaves the file as it is and starts with that same empty state,
  and doesn't write `state.json` during that run, so the file is still
  there next time. A missing `state.json` is an empty state, not an error.
  _(My call.)_
- **AC-PLAY-004.8** A file with no saved position, or a finished one, starts
  at the beginning, and a file Kinoteka opens always starts playing, whatever
  `start` or `pause` say in `mpv.conf` (ignored options, REQ-CONF-004).
  _(My call.)_

## REQ-PLAY-005: Recent files

**Recent files** are the 20 files opened most recently, newest first,
without duplicates (REQ-PLAY-001's path comparison). Opening a file by any
route puts it at the top. Choosing an entry opens that file, at its saved
position. The list and the positions survive restarts.

**Acceptance criteria**

- **AC-PLAY-005.1** Recent files holds at most 20 files, newest first;
  opening a 21st drops the oldest, with its saved position.
- **AC-PLAY-005.2** Opening a file already in the list moves it to the top;
  it is never listed twice, also not under two spellings of one path on
  Windows (`C:\A.mkv`, `c:\a.mkv`). _(My call.)_
- **AC-PLAY-005.3** Choosing an entry opens its file, at its saved position
  (REQ-PLAY-004).
- **AC-PLAY-005.4** Choosing an entry whose file no longer exists (its
  folder can be read, and the file isn't in it) shows an error
  (REQ-PLAY-008) and removes the entry, with its saved position.
  _(My call.)_ When the file's folder can't be read (an unplugged drive, a
  network share that is down, a deleted folder), Kinoteka shows an error and
  keeps the entry and its saved position, so the file can be played again
  once the drive is back. (Owner decision, 2026-11-30.)
- **AC-PLAY-005.5** The list can be cleared; clearing also drops every saved
  position. _(My call.)_
- **AC-PLAY-005.6** After Kinoteka is closed and started again, the list and
  the saved positions are as they were.

## REQ-PLAY-006: Audio and subtitle tracks

**Play → Audio track** lists the current file's audio tracks, plus
**No audio**; **Play → Subtitle track** lists its subtitle tracks, including
external subtitle files mpv loads, plus **No subtitles**. A **track** here is
one audio or subtitle stream as mpv reports it in `track-list`. The active
entry is marked (radio style), and choosing an entry switches to it
immediately.

Each entry shows the track number, its title and/or language, and its codec,
with the channel layout for audio, built from mpv's own fields: the language
code as mpv gives it (`eng`), the codec name in upper case (`eac3` → `EAC3`)
and the channel layout without its parenthesised suffix (`5.1(side)` →
`5.1`), so `1: eng (EAC3 5.1)`. _(My call: the MVP's example
`1: English (E-AC-3 5.1)` would need a language and codec name table that
mpv doesn't provide.)_

Each file's audio and subtitle track, its **saved tracks**, are saved with
its position (REQ-PLAY-004) and restored when it is opened again, by any
route. A file with no saved tracks starts with whatever mpv picks (`alang`,
`slang` and similar options in `mpv.conf` apply). The tracks saved are the
ones playing, whether the user or mpv picked them, so for a file in Recent
files they win over a later change to `alang` or `slang`. (Owner request,
2026-12-02.)

**Acceptance criteria**

- **AC-PLAY-006.1** The audio list has one entry per audio track of the
  current file and then No audio; the subtitle list one entry per subtitle
  track and then No subtitles. Video tracks are not listed.
- **AC-PLAY-006.2** The active track's entry is marked, and only it; when
  mpv plays no track of a kind, No audio or No subtitles is marked.
- **AC-PLAY-006.3** Choosing an entry switches to that track (or to none)
  at once, without restarting the file; the mark follows, also when the
  track changes some other way (mpv's own pick when a file loads).
- **AC-PLAY-006.4** An entry reads `<number>: <name>` and, where mpv reports
  them, ` (<CODEC> <layout>)` for audio or ` (<CODEC>)` for subtitles. The
  name is `<title> [<language>]`, or the one of the two mpv has, or `Track`;
  the codec is upper-cased and the layout loses its parenthesised suffix:
  `1: eng (EAC3 5.1)`, `2: Commentary [eng] (AAC 2.0)`,
  `3: Signs [eng] (ASS)`. _(My call.)_
- **AC-PLAY-006.5** With no file loaded, both lists are empty and their
  submenus disabled.
- **AC-PLAY-006.6** A file with no saved tracks starts with the tracks mpv
  picks with `mpv.conf` applied; a choice made in one file never carries
  over to another file.
- **AC-PLAY-006.7** The active audio track and subtitle track, No audio and
  No subtitles included, are saved whenever the file's position is saved
  (AC-PLAY-004.2). They are kept when the file is finished (its position is
  cleared, its tracks are not), and dropped with its Recent files entry
  (AC-PLAY-004.5). _(My call.)_
- **AC-PLAY-006.8** Opened again by any route, the file plays with its saved
  tracks from the start, and the Play menu marks them.
- **AC-PLAY-006.9** A saved track the file no longer has (by mpv's track id)
  is not restored: that kind starts with mpv's pick; the other kind is still
  restored. A secondary subtitle (`secondary-sid`) is not saved.
  _(My call.)_
- **AC-PLAY-006.10** A `state.json` written before saved tracks existed
  loads with none; a saved track value Kinoteka can't read is dropped
  without affecting the rest of the state (it is not a reason for
  AC-PLAY-004.7's `state.json.bad`). _(My call.)_

## REQ-PLAY-007: Volume and mute

The volume runs from 0 to 100. Mute silences mpv without changing the
volume; while muted, the volume slider is disabled. The volume and the mute
state are saved and restored on the next start. _(My call.)_ Each is saved
on its own: a saved volume wins over a `volume=` in `mpv.conf` and a saved
mute state over a `mute=`; for one not saved yet, `mpv.conf` decides.
_(My call.)_

**Acceptance criteria**

- **AC-PLAY-007.1** The volume can be set from 0 to 100; a value outside is
  clamped, and a higher mpv volume (from `mpv.conf`) shows as 100.
- **AC-PLAY-007.2** Mute toggles mpv's mute and leaves the volume as it was;
  unmuting plays at that volume again. While muted, the volume slider is
  disabled.
- **AC-PLAY-007.3** After Kinoteka is closed and started again, the volume
  and the mute state are as they were when it closed, also when no file was
  open, and they override a `volume=` or `mute=` in `mpv.conf`.
  _(My call.)_
- **AC-PLAY-007.4** On a start with no saved volume, or no saved mute state
  (the first start, or an older `state.json`), that one comes from
  `mpv.conf`, or mpv's default: `mute=yes` in `mpv.conf` with no
  `state.json` starts muted.

## REQ-PLAY-008: Playback errors

When a file can't be played, or a recent file no longer exists or can't be
reached, Kinoteka
shows a non-modal message window with the file name and the reason (mpv's
own reason for a file that can't be played); the prototypes only log it.
_(My call.)_ The message is its own window above the video, in full screen
too (D-1.2). Nothing skips on to the next file on its own. _(My call.)_

**Acceptance criteria**

- **AC-PLAY-008.1** A file that can't be played, opened by any route, shows
  a non-modal message window with the file name and mpv's reason, and an OK
  button. Kinoteka stays responsive and nothing else is opened.
- **AC-PLAY-008.2** A recent file that no longer exists shows a message
  window with the file name, saying it was removed from Recent files; one
  whose folder can't be read shows a message window with the file name,
  saying its drive or folder can't be reached and that it stays in Recent
  files (AC-PLAY-005.4).
- **AC-PLAY-008.3** Each message is also logged at error level with the
  file's full path.
- **AC-PLAY-008.4** Another error while a message is showing replaces its
  text; there is never more than one message window. _(My call.)_
- **AC-PLAY-008.5** The file name is shown as plain text, as it is: a name
  like `<b>.mkv` is not read as markup.

## REQ-PLAY-009: Contrast

**Play → Contrast ratio** sets mpv's `target-contrast`, the display's black
level, for the current file. With mpv's default (`auto`), SDR black shows as
grey on Windows with the display in HDR mode; `inf` shows it as black.
(Owner request, 2026-12-02.) The entries are **Auto** (`auto`) and
**Infinite** (`inf`), and, when `mpv.conf` sets a number, that number. The
choice made for a file, its **saved contrast**, is kept in `state.json` like
its saved tracks; a file without one plays with the `mpv.conf` value.

**Acceptance criteria**

- **AC-PLAY-009.1** The entries are Auto (`auto`) and Infinite (`inf`); when
  `mpv.conf` sets a number `n`, a last entry `n:1 (mpv.conf)`.
- **AC-PLAY-009.2** The default is `target-contrast` after `mpv.conf` is
  loaded, read once at start (mpv's `auto` when `mpv.conf` doesn't set it). A
  file with no saved contrast plays with the default and the menu marks it.
  A value a conditional profile sets later is not the default. _(My call.)_
- **AC-PLAY-009.3** Choosing an entry applies at once, without restarting
  the file, to the current file only; the next file plays with its own saved
  contrast or the default.
- **AC-PLAY-009.4** Choosing the entry that equals the default removes the
  file's saved contrast, so the file follows `mpv.conf` again. _(My call.)_
- **AC-PLAY-009.5** The saved contrast is written right after it is chosen
  and whenever the position is saved (AC-PLAY-004.2). It is kept when the
  file is finished and dropped with its Recent files entry (AC-PLAY-004.5).
  A URL's is not saved. _(My call.)_
- **AC-PLAY-009.6** Opened again by any route, the file plays with its saved
  contrast from the start (a file mpv opens itself: from when it has
  loaded), and the menu marks it.
- **AC-PLAY-009.7** A `state.json` without saved contrasts loads with none;
  a saved contrast other than `"auto"` or `"inf"` is dropped without
  affecting the rest of the state (not AC-PLAY-004.7's `state.json.bad`).
- **AC-PLAY-009.8** The same on Windows and Linux, and for SDR and HDR files
  alike. _(My call.)_

## REQ-PLAY-010: Picture adjustments

The viewer adjusts mpv's `brightness`, `contrast` and `gamma` while watching
a file, from the panel in the control bar (REQ-UI-002) and the keys 1 to 6
(REQ-UI-003). Each runs from -100 to 100, 0 is neutral, and the values may be
fractions. A change applies to the current file only and changes the picture
at once, without restarting it. The defaults are mpv's three values after
`mpv.conf` is loaded, read once at start (mpv's own, 0, when `mpv.conf` sets
none). The three values are saved separately, like the saved contrast ratio,
in `state.json` with the file's Recent files entry; one value back to its
default is removed, so the file follows `mpv.conf` for it again. A change is
written once the user stops adjusting and whenever the position is saved, not
at each step. _(My call.)_

**Acceptance criteria**

- **AC-PLAY-010.1** Each value changes the current file's picture at once,
  without restarting it; the next file plays with its own saved values or the
  defaults.
- **AC-PLAY-010.2** The defaults are mpv's `brightness`, `contrast` and
  `gamma` after `mpv.conf` is loaded, read once at start (mpv's own, 0, when
  `mpv.conf` sets none). A value a conditional profile sets later is not the
  default. _(My call.)_
- **AC-PLAY-010.3** The saved values are written with the file's entry, kept
  when the file is finished, dropped with its Recent files entry
  (AC-PLAY-004.5), and not saved for a URL. A value set back to its default
  is removed, so the file follows `mpv.conf` for it again.
- **AC-PLAY-010.4** A change reaches `state.json` once the user stops
  adjusting and whenever the position is saved (AC-PLAY-004.2), not at each
  step of a drag. _(My call.)_
- **AC-PLAY-010.5** A `state.json` without saved adjustments loads with none;
  a saved value Kinoteka can't read is dropped without affecting the rest of
  the state (not AC-PLAY-004.7's `state.json.bad`).
- **AC-PLAY-010.6** The same on Windows and Linux, and for SDR and HDR files
  alike. _(My call.)_

## Open questions

None at the moment.
