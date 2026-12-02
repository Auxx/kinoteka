# Contrast menu: design

> Status: **Draft**, for the owner's review (2026-12-02)

## Why

On Windows with the monitor in HDR mode, SDR videos show black as grey and
their shadows look lifted. The owner traced it (2026-12-02) with two files:

- `Breaking Bad.S04E13.Face Off.1080p.mkv`: shadows looked lifted, which
  first read as a gamma problem.
- `Dead-End.Job.2026.S01E07.1080p.NF.RGzsRutracker.mkv`: the opening frames
  are luma 16 (reference black, limited range) but showed grey once playback
  started, while the surface before any file is loaded is black.

Both files are untagged. Forcing limited range (`vf=format:colorlevels=limited`)
changed nothing; `target-contrast=inf` in `mpv.conf` fixed both. mpv's
default (`auto`) assumes a display black level from a finite contrast, so SDR
black is placed above 0 nits on an HDR output. With `inf` it goes to 0.

A gamma menu was the first idea and is dropped: gamma maps 0 to 0, so it
can't fix black, and the shadows were a black-level problem, not a curve one.

## Goal

The user can switch a file between mpv's default contrast and an infinite
one from the menu, the choice stays with that file, and `mpv.conf` sets the
default for every other file.

## Non-goals

- A Gamma menu, or any other picture control (brightness, gamma, range).
- Kinoteka choosing `inf` by itself, on Windows HDR output or anywhere: the
  default stays mpv's unless `mpv.conf` says otherwise. (Owner, 2026-12-02.)
- Entering a numeric contrast in the UI.
- Following `mpv.conf` auto profiles (`profile-cond`) that change
  `target-contrast` per file: see "The default" below.

## Behaviour

### Menu

**Play → Contrast ▸** (mnemonic `&Contrast`), after Subtitle track. Radio
entries: _(My call: placement, mnemonics.)_

- **`&Auto`**: `target-contrast=auto`.
- **`&Infinite`**: `target-contrast=inf`.
- Only when `mpv.conf` sets a number: a third entry **`<n>:1 (mpv.conf)`**,
  e.g. `5000:1 (mpv.conf)`, last. (Owner, 2026-12-02.)

The entry marked is the value in effect for the current file. The submenu is
disabled when no file is loaded, like the track submenus. It stays enabled
for HDR files: `target-contrast` is the display's black level for any
output. _(My call.)_

### The default

The default is the value of `target-contrast` after `mpv.conf` is loaded,
read once when mpv starts (before the first file): `auto`, `inf` or a
number. A file with no saved choice plays with the default, so editing
`mpv.conf` changes every such file at the next start.

If `mpv.conf` sets `auto` or `inf`, the menu has only Auto and Infinite and
marks that one; no "(mpv.conf)" entry appears. If it sets a number, the
number entry appears and is marked for files with no saved choice.

A value set by a conditional profile later is not seen as the default; a
file with a saved choice still plays with its choice. _(My call.)_

### Choosing an entry

Choosing an entry applies at once, without restarting the file, and only to
the current file. The next file opened plays with its own saved choice or
the default; a choice never carries over to another file.

Choosing the `(mpv.conf)` entry, or Auto/Infinite when it equals the
default, removes the file's saved choice rather than saving the default's
value, so the file goes back to following `mpv.conf`. _(My call.)_

### Saving

As saved tracks (AC-PLAY-006.7 to 006.10):

- A file's choice is saved whenever its position is saved (opening another
  file, auto-advance, exit, every 30 s), and also right after it is chosen.
- It is kept when the file is finished, and dropped with its Recent files
  entry.
- Only a choice the user made is saved. A file never touched has none.
- A URL (not on Recent files) can be switched but nothing is saved for it,
  as with its position.
- In `state.json` it is a field `contrast` on the Recent files entry, with
  mpv's value: `"auto"` or `"inf"`. Absent means none. A `state.json`
  written before this loads with none; any other value is dropped alone,
  never a reason for `state.json.bad`.
- Opened again by any route, the file plays with its saved choice from its
  first frame, and the menu marks it.

### `mpv.conf`

`target-contrast` stays out of the ignored options (`IGNORED` and the
README are unchanged). The README's `mpv.conf` section gains one line: the
value is the default for files without a choice in Play → Contrast.

### Both platforms

Same menu and behaviour on Windows and Linux. Kinoteka doesn't set
`target-contrast` anywhere else on either.

## How it fits the code

Suggestions for the builder, not decisions:

- mpv's per-file options do the reset for free: pass the saved choice as a
  `loadfile` option (`target-contrast=inf`, next to `start=`), and switch
  mid-file with `file-local-options/target-contrast`. mpv then restores the
  global (`mpv.conf`) value when the file ends, so Kinoteka never has to put
  the default back itself. Files mpv opens itself (`mpv_opened`) get the
  file-local option set as they open.
- Read the default with `target-contrast` right after `mpv_initialize`.
- `state.rs`: `RecentFile.contrast: Option<Contrast>`, lenient
  deserializer like `deserialize_choice`, `skip_serializing_if`.
- `bridge/player.rs`: a `contrast_menu` property and a `select_contrast`
  invokable, next to the track ones; QML adds the submenu.

## Docs to change

- `docs/requirements/playback.md`: a new requirement, REQ-PLAY-009 Contrast,
  with acceptance criteria for the above.
- `docs/requirements/main-window.md`: the Contrast submenu in REQ-UI-001 and
  its enabled/marked rules in AC-UI-001.5 or a new AC.
- `docs/product/glossary.md`: **Saved contrast**, defined like Saved tracks.
- `docs/product/mvp.md`: the feature in area 2's notes.
- `README.md`: the line in the `mpv.conf` section.

## Testing

- Unit: the state round trip, lenient reading, finished and dropped files;
  the menu model (labels, numeric entry, marked entry); the loadfile command
  with and without a choice.
- By hand, Windows HDR mode: the Dead-End Job episode's first frames are
  black with Infinite and grey with Auto; the choice survives a restart;
  another file is unaffected; `target-contrast=inf` in `mpv.conf` makes Auto
  the override and Infinite the default.
