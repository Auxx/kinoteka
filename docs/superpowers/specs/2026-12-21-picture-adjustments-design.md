# Picture adjustments: design

> Status: **Approved** (owner, 2026-12-21). Issue #96.

Points marked _(My call.)_ were not discussed and can be changed cheaply.

## Intent

Some HDR films are mastered too dark. The viewer can adjust brightness,
contrast and gamma while watching, and each file remembers its values.

## Goals

- Set the three values with the mouse, from a panel in the control bar, or
  with the keyboard.
- The values are kept per file.
- The panel is out of the way until it is wanted.

## Non-goals

- Saturation and hue, presets, a reset button, and values applied to all files
  from the UI (`mpv.conf` does that).
- On-screen feedback for the shortcuts: the panel shows the values.

**Anti-goal:** a file nobody has adjusted must look exactly as it does today.

## Constraints

- mpv's `brightness`, `contrast` and `gamma` run from -100 to 100, 0 is
  neutral, and they may be fractions. mpv's code applies them to HDR and SDR
  in both renderers Kinoteka uses (`gpu-next` on Windows, `libmpv` on Linux).
  The two renderers differ, so the same value may not look identical on both.
- Nothing may be drawn over the video inside the main window (D-1.2). The
  panel is part of the control bar, so it needs no popup.

## Approaches

1. **A popup slider above each of three buttons** (the issue's first idea).
   One slider close to its button, but the full-screen controls would have to
   stay open for it, and on Wayland they can't parent a popup window (#78).
2. **Popups in the window, sliders in the bar in full screen.** Uses the
   width, but takes it from the file name and makes the two modes differ.
3. **One button that slides a panel in and out of the control bar.** The
   three sliders are together, no popup is needed, and both modes are the same.

**Picked: 3** (owner), with the panel as a **new top row** rather than inside
the button row. The sliders are long and fit at the 640 px minimum width, and
no button moves. The video in the window is one row shorter while the panel
is open, which the owner accepts.

## Design

```
☀ ━━━━┿━━●━━   ◐ ━━━━●━━━━   ∿ ━━━━┿━●━━
━━━━━━━━━━━●━━━━━━━━━━━━━━━━━━━━━━━━━━━━
⏮ ▶ ⏭ │ 0:05 / 2:05        ⛶ [∿] │ 🔊 ━━●━
```

### Panel

- A toggle button between **Full screen** and the separator before **Mute**,
  tooltip `Picture adjustments`, shown pressed while the panel is open.
- The panel is a row above the seek bar with Brightness, Contrast and Gamma,
  in that order, sharing the width equally. Each is an icon, with its name as
  a tooltip, and a horizontal slider.
- It slides in and out in 150 ms, like the full-screen controls' fade.
  _(My call.)_
- It is closed when Kinoteka starts, and stays as it is across files and when
  full screen is entered or left. That state is not saved.
- In full screen it hides and returns with the full-screen controls. Their
  hover area is as tall as the bar, the open panel included. Dragging one of
  these sliders keeps the controls open, as the seek bar does.
- Like the rest of the bar, nothing in it takes the keyboard focus.

### Sliders

- Range -100 to 100, showing the value in effect for the current file.
- A visible notch at 0, also when `mpv.conf` sets another default.
- A drag snaps to 0 within 4 of it _(My call.)_ and otherwise gives whole
  numbers. The wheel and the shortcuts don't snap.
- The wheel over a slider changes the value by 1 per notch: up raises it.
- The picture changes live while dragging.
- The sliders and shortcuts are disabled with no file loaded and while a file
  the user opened is loading. The toggle button always works. _(My call.)_

### Shortcuts

| Keys  | Action                        |
| ----- | ----------------------------- |
| 1 / 2 | Contrast down / up by 1       |
| 3 / 4 | Brightness down / up by 1     |
| 5 / 6 | Gamma down / up by 1          |

They follow the rules of REQ-UI-003 (any keyboard layout, not while a menu or
dialog has the focus), repeat while held, and work with the panel closed.
Values stop at -100 and 100.

### Defaults and saving

- The defaults are mpv's three values after `mpv.conf` is loaded, read once at
  start, as for `target-contrast`: 0 unless `mpv.conf` sets them.
- A change applies to the current file only. The next file plays with its own
  saved values or the defaults.
- The three values are saved separately. One set back to its default is
  removed, so the file follows `mpv.conf` for it again. _(My call.)_
- They follow the saved contrast's rules (REQ-PLAY-009): in `state.json` with
  the Recent files entry, kept when the file is finished, dropped with the
  entry, not saved for a URL, and applied from the start of playback.
- A change is written to `state.json` once the user stops adjusting, and
  whenever the position is saved, not at each step. _(My call.)_
- A `state.json` without them loads with none. An invalid value is dropped
  alone.

### Contrast ratio

**Play → Contrast** becomes **Play → Contrast ratio** (mnemonic still `C`). It
works as before. The glossary's "Saved contrast" becomes "Saved contrast
ratio", and its key in `state.json` stays `contrast`, so saved choices are
kept.

### Icons

| Use                       | Breeze (bundled)  | Segoe Fluent Icons on Windows |
| ------------------------- | ----------------- | ----------------------------- |
| Brightness                | `brightness-high` | Brightness, U+E706            |
| Contrast                  | `contrast`        | half-filled circle, U+E7A1    |
| Gamma and toggle button   | `adjustcurves`    | line chart, U+E9D2            |

Kinoteka then bundles eleven Breeze icons instead of eight. Where the Windows
font lacks a glyph, the bundled copy is used, so no button is blank.

## Documents to change

- `playback.md`: a new requirement for picture adjustments; REQ-PLAY-009's
  new name.
- `main-window.md`: REQ-UI-001 (menu name), REQ-UI-002 (button, panel, icons)
  and REQ-UI-003 (shortcuts).
- Glossary: Picture adjustments, Adjustment panel, Saved adjustments, Saved
  contrast ratio.
- `mvp.md`, the README and `qml/icons/README.md`: the menu name, the shortcuts
  if listed, and the icons.

## Checks

- Automated: defaults, clamping, snapping, saving and loading, and the load
  command.
- By hand on Windows and KDE Wayland, with an HDR and an SDR file: each value
  changes the picture; the panel's animation doesn't make the video flicker;
  the panel works in full screen; the bar's layout at 640 px with the panel
  open (a layout check needs rendering, which the repo's string-based tests
  don't do).

## Left to the builder

How the notch is drawn in each platform's style, how the row is animated, how
the save is delayed, and the key's name in `state.json`.
