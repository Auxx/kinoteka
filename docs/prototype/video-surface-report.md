# Video surface prototypes: checklist and results

> Status: **`qpa` can replace `qt`** (owner, 2026-12-12): C1 passed in `qt` mode, C2–C8 passed for `qpa`; the `qt` column of C2–C8 was not run. **`own` can replace `qt`** (owner, 2026-12-12): C2–C11 passed

The owner's checklist for the video surface prototypes:

- [QPA fallback](../superpowers/plans/2026-12-09-0.4.0-07-video-surface-qpa-prototype.md),
  branch `prototype/surface-qpa`, sources `qt` and `qpa`.
- [Own subsurface](../superpowers/plans/2026-12-09-0.4.0-08-video-surface-own-prototype.md),
  branch `prototype/surface-own`, which adds the `own` column and
  checkpoints C9 to C11.

The question is whether the video surface can stop needing Qt's private
`QNativeInterface::Private::QWaylandWindow`. If it can, an RPM built
against Fedora's own Qt becomes practical, because Kinoteka would no longer
need an exact Qt version pin. Whatever replaces `qt` must keep everything
that decisions D-2.1 to D-2.3 require.

## Build and run

Build against Fedora's own Qt, because that is the RPM case being decided,
with the pinned libraries. `scripts/run.sh` builds before it runs, so set
the variables once for the whole terminal, or a run rebuilds against the
system libraries:

```sh
export KINOTEKA_DEPS=$HOME/kinoteka-deps QMAKE=qmake6
cargo build --release
KINOTEKA_DEBUG=1 KINOTEKA_SURFACE=qt  scripts/run.sh --release <hdr-file> 2>&1 | tee qt.log
KINOTEKA_DEBUG=1 KINOTEKA_SURFACE=qpa scripts/run.sh --release <hdr-file> 2>&1 | tee qpa.log
KINOTEKA_DEBUG=1 KINOTEKA_SURFACE=own scripts/run.sh --release <hdr-file> 2>&1 | tee own.log
```

For C1 and C4, run the same commands with `KINOTEKA_SURFACE_CHURN=3000`
added. The churn timer then hides and re-shows the video window every
3 seconds:

```sh
KINOTEKA_DEBUG=1 KINOTEKA_SURFACE=qt  KINOTEKA_SURFACE_CHURN=3000 scripts/run.sh --release <hdr-file> 2>&1 | tee qt-churn.log
KINOTEKA_DEBUG=1 KINOTEKA_SURFACE=qpa KINOTEKA_SURFACE_CHURN=3000 scripts/run.sh --release <hdr-file> 2>&1 | tee qpa-churn.log
KINOTEKA_DEBUG=1 KINOTEKA_SURFACE=own KINOTEKA_SURFACE_CHURN=3000 scripts/run.sh --release <hdr-file> 2>&1 | tee own-churn.log
```

In `own` mode churn destroys the video's subsurface and creates a new one
each time (`kinoteka: surface event own subsurface destroyed` / `created`),
so C4 there does test a new `wl_surface`.

Check that each log has a `kinoteka: video surface source: <source>` line
naming the source you asked for. Lines Qt printed before the video surface
started can come before it. In `qt` mode, a
`kinoteka: Qt's QWaylandWindow interface is missing, using qpa` line means
the run used `qpa` after all. In `own` mode, a
`kinoteka: own subsurface unavailable: <reason>, using qpa` line means the
same: that run tested `qpa`, not `own`.

The variables:

| Variable | Values | Effect |
|---|---|---|
| `KINOTEKA_SURFACE` | `qt` (default), `qpa`, `own` | How the video's `wl_surface` is found: from Qt's private interface, through QPA, or created by Kinoteka itself as a subsurface of the main window. Any other value logs a warning and uses `qt` |
| `KINOTEKA_DEBUG` | set | Logs `kinoteka: surface event <name> wl_surface 0x…` for the window's Show, Hide, Expose and PlatformSurface events and, in `qt` mode, for Qt's `surfaceCreated` and `surfaceDestroyed` signals. `kinoteka: video wl_surface 0x…` lines show the surface the EGL is put on (`0x0`: dropped) |
| `KINOTEKA_SURFACE_CHURN` | milliseconds | Once the first file loads, hides and re-shows the video window at that interval (`kinoteka: churn hide` / `kinoteka: churn show`); in `own` mode, destroys and recreates the subsurface |

## Checkpoints

Fill in each cell with pass, fail or a note.

C1 is about Qt's events, so it has no `own` cell. C9 to C11 are for
`own`, where Kinoteka stacks and places the video itself; `qt` and `qpa`
cells there are optional, for comparison.

| # | Checkpoint | Expected | `qt` | `qpa` | `own` | Notes |
|---|---|---|---|---|---|---|
| C1 | `qt` mode, trace: open a file, toggle full screen 5 times, drag the window between the two monitors, run churn for 30 s. In the log, check whether every `surfaceDestroyed` comes after a `Hide`, an `Expose unexposed` or a `SurfaceAboutToBeDestroyed` for the same pointer | Always after. If one is not, `qpa` is unsafe as written: note the case | pass | — | — | Qt never destroyed the `wl_surface`: no `surfaceDestroyed` in the log at all, through full screen, monitor moves and churn |
| C2 | Welcome screen, then open an HDR file | Video appears; HDR looks as on `master` | | pass | pass | |
| C3 | Open HDR → SDR → HDR files in turn | Colours follow each file | | pass | pass | |
| C4 | Churn at 3000 ms for 60 s while playing HDR | Video comes back every time, still HDR; no crash; no `cannot create the EGL window surface` | | pass | pass | |
| C5 | Full screen on and off 10 times; hover the bottom edge | Video fills the screen; the full-screen controls appear above the video | | pass | pass | Hovering a control until its tooltip shows crashes in `qt` and `qpa` alike on Fedora's Qt: [#78](https://github.com/Auxx/kinoteka/issues/78), not the video surface |
| C6 | Close the window while playing, windowed and in full screen | Exits within 2 s | | pass | pass | |
| C7 | Drag between monitors with different scales; resize the window | Video stays sharp and aligned with the video area | | pass | pass | |
| C8 | Double-click the video; move the mouse in full screen | Full screen toggles; the cursor hides after 2 s | | pass | pass | |
| C9 | Full screen on, hover the bottom edge; repeat 10 times, and after dragging to the other monitor | The full-screen controls appear above the video every time | | | pass | |
| C10 | Drag the window's corner continuously for 10 s while playing | The video tracks the video area; at most a single-frame gap or overlap at the edges | | | pass | |
| C11 | Open the Recent files popup and a menu over the video | Popups and menus draw above the video | | | pass | |

**Verdict:** `qpa` can replace `qt`: **yes** (owner, 2026-12-12).

**Verdict:** `own` can replace `qt`: **yes** (owner, 2026-12-12).

## Builder's check (2026-12-12)

This is a check by the builder, not a checkpoint. It ran on Fedora KDE
(Wayland) with Fedora's Qt 6.11.2 and the system libmpv, on an SDR desktop,
with a debug build. The video was an SDR file, so HDR was not seen.

- Both sources play video in the window, and `qpa` looks the same as `qt`.
  Both exit by themselves after `--quit-after`.
- `KINOTEKA_SURFACE=bogus` logs `unknown KINOTEKA_SURFACE=bogus, using qt`
  and uses `qt`.
- With `qpa` and churn at 2500 ms, screenshots taken while the window was
  shown had video, and screenshots taken while it was hidden had none.
  After each show, the colour tag was applied again.
- **On this Qt, hiding the video window keeps its `wl_surface`.** The
  pointer doesn't change, and in `qt` mode Qt sends no `surfaceDestroyed`
  during churn. The order on hide is `Expose unexposed` and then `Hide`.
  So churn tests a hide and a show, not a new `wl_surface`: C1's churn part
  and C4 don't reach Review Focus 3 (a reused address) or 4 (the HDR tag on
  a new surface). Full screen and monitor changes may still recreate the
  surface; C1's trace shows whether they do.
- `qpa` lets go of the surface on `Expose unexposed`, not only on `Hide`.
  Qt sends Hide only after its platform window has hidden, so waiting for
  Hide could draw on a surface that is already gone (Review Focus 2).

## Builder's check of `own` (2026-12-12)

This is a check by the builder, not a checkpoint. The setup was the same
as above: Fedora KDE, Fedora's Qt 6.11.2, an SDR desktop and an SDR file,
with a debug build against the system libraries.

- `own` plays video in the window, lined up with the video area. A run
  started with `--fullscreen` fills the screen (a 3840×2160 buffer), and
  it exits by itself after `--quit-after`.
- With churn at 2500 ms, every show created a new `wl_surface` and the
  video came back. The colour tag was applied again each time, and
  nothing crashed.
- Not checked: whether the full-screen controls stay above the video
  (C9). It needs a hover, which the builder can't make.
- How `own` keeps the controls on top: the video subsurface is placed
  directly above the main window's surface, so it sits below every
  subsurface Qt makes. This is done again whenever another child window
  of the main window is exposed, after Qt's own `raise()`. Then Kinoteka
  asks the Qt Quick window to draw, so that Qt commits the new order.
