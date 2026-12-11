# Video Surface QPA Fallback Prototype Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A build of Kinoteka that can find the video window's `wl_surface`
in two ways, chosen at start by `KINOTEKA_SURFACE`: through Qt's private
`QNativeInterface::Private::QWaylandWindow` (today's way, `qt`) or through
the QPA call `nativeResourceForWindow("surface", window)` plus the window's
own events (`qpa`). The owner runs both on Fedora KDE and records whether
`qpa` keeps everything D-2.1 to D-2.3 require.

**Architecture:** Only `cpp/video_surface.{h,cpp}` changes. A surface source
is read once from the environment. In `qpa` mode `watchSurface()` doesn't
touch the private native interface; `event()` picks up the surface on
expose and drops it on hide. Two debugging aids help the owner: a trace of
the window's surface events, and a churn timer that hides and re-shows the
video window to force Qt to destroy and recreate its `wl_surface`.

**Tech Stack:** C++17 in `cpp/`, Qt 6.11+ (QtGui QPA headers), libwayland,
EGL; Rust only through the existing cxx bridge (no Rust changes).

**Spec:** None. Background: the RPM discussion of 2026-12-09. An RPM built
against Fedora's Qt (for the user's own Qt theme) is only practical if the
video surface stops needing an exact Qt version pin. Read decisions D-2.1
to D-2.3 in `docs/architecture/decisions.md` and the header comment of
`cpp/video_surface.h` first.

## Global Constraints

- `KINOTEKA_SURFACE` unset or `qt` behaves exactly as `master` does. An unknown value logs `kinoteka: unknown KINOTEKA_SURFACE=<value>, using qt` and uses `qt`.
- `qpa` mode must not call `nativeInterface<QNativeInterface::Private::QWaylandWindow>()` at all.
- In `qt` mode, if that native interface is null, Kinoteka logs `kinoteka: Qt's QWaylandWindow interface is missing, using qpa` and continues in `qpa` mode.
- The EGL surface must be dropped (`setSurface(nullptr)` returns) before Qt destroys the `wl_surface` it was made on. That rule from the current code doesn't change.
- Wayland only, no X11 fallback (AC-PKG-004.4). Windows code is untouched.
- Trace lines only when `KINOTEKA_DEBUG` is set; the churn timer only when `KINOTEKA_SURFACE_CHURN` is set.
- This is a prototype: work on branch `prototype/surface-qpa` from `master`, push it and open a **draft** PR so the PR checks' Linux runner compiles it. Don't merge it.
- The owner is on Windows while this is built. The Linux C++ isn't compiled by a Windows `cargo build`, so the Linux job of the PR checks is the compile check. Nobody declares a checkpoint passed except the owner.
- Every commit message ends with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Review Focus

1. **Qt destroys the `wl_surface` without a Hide event first** (for example on a scale or screen change, or on a role change in full screen). In `qpa` mode EGL would then draw on a dead surface. That is a protocol error, and the app dies. Expected: the trace in `qt` mode shows whether this ever happens. It is checkpoint C1 in Task 3, run before any `qpa` checkpoint.
2. **The Hide event arrives after the surface is gone**, so the same crash happens on every hide. Covered by C1 (event order) and C4 (churn).
3. **The surface pointer is reused:** Qt destroys a surface and creates a new one at the same address, so an "address changed" check misses the new surface. Expected: a Hide always clears `m_surface`, so the next Expose sees null and picks the surface up again. Covered by the Expose/Hide rule in Task 2 and by C4.
4. **The HDR tag after a recreated surface:** `ColorSurface` belongs to one `wl_surface` and must be recreated with the last colour (`m_lastColor`). Covered by C4 (HDR still correct after churn).
5. **Closing the window while playing in `qpa` mode:** the app exits within 2 s, as in `qt` mode. Covered by C6.

---

## File structure

| File | Change |
|---|---|
| `cpp/video_surface.h` | `enum class SurfaceSource { Qt, Qpa }`; members `m_source`, `m_churn` (`QTimer*`); `event()` already overridden |
| `cpp/video_surface.cpp` | read `KINOTEKA_SURFACE`; helper `qpa_surface(QWindow*)`; trace; churn; `qpa` path in `watchSurface()` and `event()` |
| `docs/prototype/video-surface-report.md` | new: the owner's checklist and results table, shared with the own-subsurface prototype |

No automated tests: the code is Wayland and EGL glue, and nothing in the
PR checks runs a compositor. `cargo test --workspace` must keep passing
(it doesn't touch this code). Correctness is checked by the owner's
checkpoints in Task 3.

---

### Task 1: Surface source switch, trace and churn

**Files:**
- Modify: `cpp/video_surface.h`
- Modify: `cpp/video_surface.cpp`

**Interfaces:**
- Produces: `enum class SurfaceSource { Qt, Qpa };` (in `video_surface.h`, and Task 2 of the own-subsurface plan adds `Own`); `SurfaceSource surface_source();` (file-local in `video_surface.cpp`, reads the environment once into a `static`); `wl_surface* qpa_surface(QWindow* w);` (file-local; null if `w` has no platform window or no surface yet); member `SurfaceSource m_source` set in the constructor.

- [ ] **Step 1: Create the branch**

Run: `git switch -c prototype/surface-qpa master`

- [ ] **Step 2: Add `surface_source()`**

Values are `qt` and `qpa`, compared case-sensitively. Unset or empty means `qt`. Anything else logs the warning from Global Constraints once. `start()` logs the result once: `kinoteka: video surface source: qt` (or `qpa`).

- [ ] **Step 3: Add `qpa_surface(QWindow*)`**

`static_cast<wl_surface*>(QGuiApplication::platformNativeInterface()->nativeResourceForWindow("surface", w))`, with `#include <QtGui/qpa/qplatformnativeinterface.h>`. Return null when `w->handle()` is null.

- [ ] **Step 4: Trace the window's surface events**

In `KinotekaVideoSurface::event()`, when `debug()` is true, log these events with the `qpa_surface(this)` pointer at that moment: `Show`, `Hide`, `Expose` (with `isExposed()`) and `PlatformSurface` (with `SurfaceCreated` or `SurfaceAboutToBeDestroyed`). Use the format `kinoteka: surface event <name> wl_surface 0x…`. In `qt` mode, also log the `surfaceCreated` and `surfaceDestroyed` signals in the same format, from the existing lambdas, before they call `setSurface`. One log then shows the order of Qt's signals and the window's events.

- [ ] **Step 5: Add the churn timer**

If `KINOTEKA_SURFACE_CHURN=<ms>` is a positive integer, `kinoteka_video_show()` also starts a `QTimer` owned by the surface. On each timeout it toggles `setVisible(!isVisible())` on the video window, which makes Qt destroy and recreate the `wl_surface`. Log each toggle: `kinoteka: churn hide` / `kinoteka: churn show`. The timer stops in the destructor before the render thread is joined.

- [ ] **Step 6: Check formatting and the Windows build**

Run: `cargo fmt --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace`
Expected: all pass. They don't compile this C++ on Windows, but they prove nothing else changed.

- [ ] **Step 7: Commit, push, open a draft PR**

```bash
git add cpp/video_surface.h cpp/video_surface.cpp
git commit -m "prototype: video surface source switch, event trace and churn"
git push -u origin prototype/surface-qpa
gh pr create --draft --title "Prototype: video surface without Qt's private Wayland interface" --body "<goal and link to this plan>"
```

Expected: the PR checks' Linux job compiles the C++ and passes. If it fails, fix the error and push again before Task 2.

### Task 2: The `qpa` path

**Files:**
- Modify: `cpp/video_surface.cpp` (`watchSurface`, `event`, the destructor)

**Interfaces:**
- Consumes: `SurfaceSource`, `m_source`, `qpa_surface()` from Task 1.
- Produces: member `wl_surface* m_guiSurface` (GUI thread only, set in `setSurface`). `setSurface(wl_surface*)` keeps its contract: passing null blocks until the render thread has dropped its EGL surface.

- [ ] **Step 1: Make `watchSurface()` choose its source**

In `qpa` mode, return without touching the native interface. Then, if `qpa_surface(this)` is non-null, call `setSurface(it)`. In `qt` mode, if the native interface is null, log the warning from Global Constraints, set `m_source = SurfaceSource::Qpa` and take the same path.

- [ ] **Step 2: Track the surface from events in `qpa` mode**

In `event()`, in `qpa` mode only, before `QWindow::event(e)`:
- `Hide`, or `PlatformSurface` with `SurfaceAboutToBeDestroyed`: if `m_surface` is non-null, call `setSurface(nullptr)`.
- `Expose` with `isExposed()`: if `qpa_surface(this)` is non-null and differs from `m_surface`, call `setSurface(it)`.

Read `m_surface` under `m_mutex`, or keep a GUI-thread copy. It is written on the GUI thread only, so a GUI-thread member `wl_surface* m_guiSurface` set inside `setSurface` is the simplest choice.

The Hide must be handled before `QWindow::event(e)` returns. The trace from Task 1 tells the owner whether Qt has already destroyed the surface by then (Review Focus 1 and 2).

- [ ] **Step 3: Keep the destructor safe in `qpa` mode**

`m_wl` stays null in `qpa` mode, so the disconnect is skipped. `destroy()` sends `PlatformSurface`/`SurfaceAboutToBeDestroyed`, so Step 2 drops the EGL surface first. `m_quit` is already set by then, which makes `setSurface(nullptr)`'s wait return straight away, because the render thread has already been joined.

- [ ] **Step 4: Check, commit, push**

Run: `cargo fmt --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace`
Expected: all pass.

```bash
git add cpp/video_surface.cpp
git commit -m "prototype: find the video wl_surface through QPA (KINOTEKA_SURFACE=qpa)"
git push
```

Expected: the PR checks' Linux job passes.

### Task 3: The owner's checklist

**Files:**
- Create: `docs/prototype/video-surface-report.md`

**Interfaces:**
- Produces: the checklist and the results table with one column per surface source. The own-subsurface plan adds an `own` column and checkpoints C9 to C11 to this file.

- [ ] **Step 1: Write the build and run instructions**

Build against Fedora's own Qt, because that is the RPM case being decided, with the pinned libraries:
```sh
KINOTEKA_DEPS=~/kinoteka-deps QMAKE=qmake6 cargo build --release
KINOTEKA_DEBUG=1 KINOTEKA_SURFACE=qt  scripts/run.sh --release <hdr-file> 2>&1 | tee qt.log
KINOTEKA_DEBUG=1 KINOTEKA_SURFACE=qpa scripts/run.sh --release <hdr-file> 2>&1 | tee qpa.log
```
Add the same runs with `KINOTEKA_SURFACE_CHURN=3000`, and say that the first log line must name the source asked for.

- [ ] **Step 2: Write the checkpoints**

Each row has an expected result, a `qt` cell and a `qpa` cell (pass, fail or a note), and a notes column:

| # | Checkpoint | Expected |
|---|---|---|
| C1 | `qt` mode, trace: open a file, toggle full screen 5 times, drag the window between the two monitors, run churn for 30 s. In the log, check whether every `surfaceDestroyed` comes after a `Hide` or a `SurfaceAboutToBeDestroyed` for the same pointer | Always after. If one is not, `qpa` is unsafe as written: note the case |
| C2 | Welcome screen, then open an HDR file | Video appears; HDR looks as on `master` |
| C3 | Open HDR → SDR → HDR files in turn | Colours follow each file |
| C4 | Churn at 3000 ms for 60 s while playing HDR | Video comes back every time, still HDR; no crash; no `cannot create the EGL window surface` |
| C5 | Full screen on and off 10 times; hover the bottom edge | Video fills the screen; the full-screen controls appear above the video |
| C6 | Close the window while playing, windowed and in full screen | Exits within 2 s |
| C7 | Drag between monitors with different scales; resize the window | Video stays sharp and aligned with the video area |
| C8 | Double-click the video; move the mouse in full screen | Full screen toggles; the cursor hides after 2 s |

Add a verdict line for the owner to fill in: "`qpa` can replace `qt`: yes / no / only with …".

- [ ] **Step 3: Commit, push**

```bash
git add docs/prototype/video-surface-report.md
git commit -m "prototype: owner checklist for the video surface prototypes"
git push
```

- [ ] **Step 4: Hand over to the owner**

Tell the owner the branch, the draft PR link and the report path. The owner runs the checklist on Fedora KDE with an HDR display and fills in the `qt` and `qpa` columns.
