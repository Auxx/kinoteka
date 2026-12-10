# Video Surface Own-Subsurface Prototype Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A third surface source, `KINOTEKA_SURFACE=own`, in which Kinoteka
creates and owns the video's `wl_surface` and `wl_subsurface` itself with
libwayland instead of using a Qt child window's surface. The owner compares
it with `qt` and `qpa` on Fedora KDE.

**Architecture:** A new `OwnSubsurface` class (`cpp/own_subsurface.{h,cpp}`)
owns the `wl_surface`, the `wl_subsurface` (desynchronised) and a
`wp_viewport`, and gives the surface an empty input region. The only thing
taken from Qt is the main window's `wl_surface`, the parent, through
`qpa_surface()`. In `own` mode `KinotekaVideoSurface` never creates its
`QWindow` platform window. Its geometry still comes from
`kinoteka_video_set_geometry`, and the scale comes from the main window.
The render thread sets the viewport's destination together with each
resize, so the buffer size and the logical size change in the same commit.

**Tech Stack:** C++17, libwayland-client, `wayland-scanner` with
wayland-protocols' `stable/viewporter/viewporter.xml`, EGL, Qt 6.11+ (public
`QNativeInterface::QWaylandApplication` and the QPA native interface).

**Spec:** None. Background: the RPM discussion of 2026-12-09, D-2.1 to D-2.3
in `docs/architecture/decisions.md`, and the QPA prototype plan
`docs/superpowers/plans/2026-12-09-video-surface-qpa-prototype.md`. This
plan builds on that one.

## Global Constraints

- Builds on branch `prototype/surface-qpa` (the QPA plan, Tasks 1 to 3 done). Work on `prototype/surface-own`, branched from it. Push it and open a **draft** PR against `prototype/surface-qpa`. Don't merge it.
- `qt` and `qpa` behave exactly as on `prototype/surface-qpa`.
- `own` mode must not call `nativeInterface<QNativeInterface::Private::QWaylandWindow>()`, and must not call `create()`, `setVisible()` or `show()` on the video `QWindow`.
- If any part of `own` setup fails (no parent surface, no `wl_subcompositor`, no `wp_viewporter`), log `kinoteka: own subsurface unavailable: <reason>, using qpa` and fall back to `qpa` for the rest of the run.
- The video subsurface takes no input: its input region is empty, so mouse and keyboard reach the Qt Quick window, as with `Qt::WindowTransparentForInput` today.
- The full-screen controls (`qml/FsOverlayWayland.qml`, a Qt child window) must stay above the video.
- Buffer size: `kinoteka_buffer_size(w, h, dpr)` with the main window's `devicePixelRatio()`, and the viewport destination set to the logical `w × h`. `wl_surface.set_buffer_scale` stays 1.
- The EGL surface is dropped before `OwnSubsurface` destroys the `wl_surface`.
- The Linux job of the PR checks is the compile check (the owner is on Windows). Only the owner declares a checkpoint passed.
- Every commit message ends with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Review Focus

1. **The full-screen controls end up under the video**, because Qt's `raise()` of the overlay doesn't know about Kinoteka's subsurface. Expected: the controls appear over the video every time full screen is entered. Covered by re-stacking in Task 2 Step 4 and by checkpoint C9.
2. **The size changes before the position**, because the position is applied on the parent's commit while the desynchronised video commits on its own. Expected: no visible gap or overlap while resizing, apart from at most one frame. Covered by C10.
3. **A fractional scale change** (dragging between the 1.5× and 1.49167× monitors) without a resize: the buffer must be resized from the main window's `DevicePixelRatioChange`. Covered by the parent event filter in Task 2 Step 3 and by C7.
4. **Clicks and double-clicks over the video, and cursor hiding** in full screen. Expected: identical to `qt`. Covered by the empty input region (Task 1) and by C8.
5. **The welcome screen** (REQ-UI-009): no subsurface exists until the first file loads, so nothing covers the welcome screen. Covered by creating the subsurface in `kinoteka_video_show` (Task 2 Step 2) and by C2.

---

## File structure

| File | Change |
|---|---|
| `build.rs` | `generate_wayland_protocols` generates a list of protocols: color-management-v1 and viewporter |
| `cpp/own_subsurface.h`, `cpp/own_subsurface.cpp` | new: `OwnSubsurface` |
| `build.rs` (Linux file list) | adds `.cpp_file("cpp/own_subsurface.cpp")` |
| `cpp/video_surface.h`, `cpp/video_surface.cpp` | `SurfaceSource::Own`; own-mode show, geometry, scale, stacking and teardown; the viewport destination on the render thread |
| `docs/prototype/video-surface-report.md` | an `own` column and checkpoints C9 to C11 |

No automated tests, for the same reason as in the QPA plan: no compositor
in the PR checks. `cargo test --workspace` must keep passing.

---

### Task 1: `OwnSubsurface` and the viewporter protocol

**Files:**
- Modify: `build.rs` (`generate_wayland_protocols`, Linux `.cpp_file` list)
- Create: `cpp/own_subsurface.h`
- Create: `cpp/own_subsurface.cpp`

**Interfaces:**
- Produces:
  ```cpp
  class OwnSubsurface {
  public:
      // Null (and logged with the reason) if the compositor lacks
      // wl_subcompositor or wp_viewporter.
      static std::unique_ptr<OwnSubsurface> create(wl_display* display, wl_compositor* compositor,
                                                   wl_surface* parent);
      ~OwnSubsurface();           // destroys viewport, subsurface, surface, globals, queue
      wl_surface* surface() const;
      wp_viewport* viewport() const;     // used by the render thread only
      void setPosition(int x, int y);    // logical px; applied on the parent's next commit
      void placeBelow(wl_surface* sibling); // applied on the parent's next commit
  };
  ```

- [ ] **Step 1: Create the branch**

Run: `git switch -c prototype/surface-own prototype/surface-qpa`

- [ ] **Step 2: Generate viewporter in `build.rs`**

Make `generate_wayland_protocols` loop over `[("staging/color-management/color-management-v1.xml", "color-management-v1"), ("stable/viewporter/viewporter.xml", "viewporter")]`. For each, write `<name>-client-protocol.h` and `<name>-protocol.c`, and compile both `.c` files into the one `kinoteka_wayland_protocols` library. Viewporter is in every wayland-protocols version the builds use, both Ubuntu's 1.34 and the pinned 1.50.

- [ ] **Step 3: Implement `OwnSubsurface::create`**

Copy `ColorSurface::create`'s pattern: a private `wl_event_queue`, a registry on a display wrapper, and one roundtrip to bind `wl_subcompositor` (version 1) and `wp_viewporter` (version 1). Then:
- `wl_compositor_create_surface(compositor)`
- an empty input region: `wl_compositor_create_region`, `wl_surface_set_input_region(surface, region)`, `wl_region_destroy`
- `wl_subcompositor_get_subsurface(sub, surface, parent)`, then `wl_subsurface_set_desync`, then `wl_subsurface_place_above(sub, parent)`
- `wp_viewporter_get_viewport(viewporter, surface)`
- `wl_surface_commit(surface)`, so the input region applies

Leave the parent alone: Qt commits it on its next frame. Pass `compositor` in from `QNativeInterface::QWaylandApplication::compositor()`, which is public API.

- [ ] **Step 4: Add the file to the build, check, commit**

Add `.cpp_file("cpp/own_subsurface.cpp")` to the Linux list in `build.rs`.

Run: `cargo fmt --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace`
Expected: all pass.

```bash
git add build.rs cpp/own_subsurface.h cpp/own_subsurface.cpp
git commit -m "prototype: OwnSubsurface, a Kinoteka-owned video wl_subsurface"
git push -u origin prototype/surface-own
gh pr create --draft --base prototype/surface-qpa --title "Prototype: Kinoteka-owned video subsurface" --body "<goal and link to this plan>"
```

Expected: the PR checks' Linux job compiles the new files.

### Task 2: The `own` surface source

**Files:**
- Modify: `cpp/video_surface.h`
- Modify: `cpp/video_surface.cpp`

**Interfaces:**
- Consumes: `OwnSubsurface` (Task 1); `SurfaceSource`, `surface_source()`, `qpa_surface()`, `setSurface()` (QPA plan, Task 1 and 2); `kinoteka_buffer_size(double, double, double) -> BufferSize` (existing bridge, `src/bridge/video.rs`).
- Produces: `SurfaceSource::Own`; members `std::unique_ptr<OwnSubsurface> m_own` (GUI thread), and `int m_logicalW, m_logicalH` plus `wp_viewport* m_viewport` (under `m_mutex`, read by the render thread).

- [ ] **Step 1: Accept `own` in `surface_source()`**

Add the value `own`, and log it at start as the other values are.

- [ ] **Step 2: Create and show in `own` mode**

- `kinoteka_video_create`: in `own` mode, skip `surface->create()`.
- `start()`: skip `watchSurface()`.
- `kinoteka_video_show`: in `own` mode, call `OwnSubsurface::create(display, compositor, qpa_surface(parent()))`. On null, fall back to `qpa` as Global Constraints says: `create()`, `watchSurface()`, `setVisible(true)`. Otherwise:
  - store it in `m_own` and set `m_viewport` under the lock
  - apply the current geometry (Step 3)
  - restack (Step 4)
  - `setSurface(m_own->surface())`

  `setSurface` already creates the `ColorSurface` and reapplies `m_lastColor`.
- The churn timer in `own` mode destroys and recreates `m_own` instead of toggling `setVisible`: first `setSurface(nullptr)`, then reset `m_own`, then repeat the show path.

- [ ] **Step 3: Geometry and scale without a platform window**

- `kinoteka_video_set_geometry` in `own` mode:
  - store the rounded logical rect as it does now (`setGeometry` works on a window with no platform window)
  - call `m_own->setPosition(x, y)` if `m_own` exists
  - call `updateSize()`
- `updateSize()`: use `parent()->devicePixelRatio()` in `own` mode and `devicePixelRatio()` otherwise. Under the lock, also store `m_logicalW` and `m_logicalH`.
- In `own` mode, install an event filter on `parent()` that calls `updateSize()` on `QEvent::DevicePixelRatioChange`. This window gets no such event of its own, because it has no platform window.
- `updateDisplayFps()` already uses the top-level window.

- [ ] **Step 4: Keep the full-screen controls on top**

Restack in `own` mode after each `setPosition`, and in `kinoteka_video_show`. For every direct child `QWindow` of `parent()` other than `this` that is visible and has a `qpa_surface()`, call `m_own->placeBelow(thatSurface)`. Today that is only the full-screen controls window. The order takes effect on the parent's next commit, and Qt commits the parent when the layout changes.

- [ ] **Step 5: Set the viewport destination on the render thread**

In `renderLoop`, take `m_viewport`, `m_logicalW` and `m_logicalH` together with `w` and `h` under the lock. In `VideoRenderer`, whenever the surface was (re)created or resized and the viewport is non-null, call `wp_viewport_set_destination(viewport, logicalW, logicalH)` just before `eglSwapBuffers`. The destination and the new buffer then land in the same commit.

- [ ] **Step 6: Tear down in order**

In the destructor, after the render thread is joined: `m_color.reset()`, then `m_own.reset()`. The render thread has already dropped its EGL surface when it shut down. In `own` mode `destroy()` has nothing to destroy.

- [ ] **Step 7: Check, commit, push**

Run: `cargo fmt --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace`
Expected: all pass.

```bash
git add cpp/video_surface.h cpp/video_surface.cpp
git commit -m "prototype: KINOTEKA_SURFACE=own renders into a Kinoteka-owned subsurface"
git push
```

Expected: the PR checks' Linux job passes.

### Task 3: Extend the owner's checklist

**Files:**
- Modify: `docs/prototype/video-surface-report.md`

- [ ] **Step 1: Add the `own` runs and column**

Add `KINOTEKA_DEBUG=1 KINOTEKA_SURFACE=own scripts/run.sh --release <hdr-file> 2>&1 | tee own.log`, and the same with `KINOTEKA_SURFACE_CHURN=3000`. Add an `own` column to C2 to C8. C1 is about Qt's events, so it stays `qt` only. Note that the log must not contain `using qpa`, or the run tested `qpa`, not `own`.

- [ ] **Step 2: Add checkpoints C9 to C11**

| # | Checkpoint | Expected |
|---|---|---|
| C9 | Full screen on, hover the bottom edge; repeat 10 times, and after dragging to the other monitor | The controls appear above the video every time |
| C10 | Drag the window's corner continuously for 10 s while playing | The video tracks the video area; at most a single-frame gap or overlap at the edges |
| C11 | Open the Recent files popup and a menu over the video | Popups and menus draw above the video |

Add a verdict line: "`own` can replace `qt`: yes / no / only with …".

- [ ] **Step 3: Commit, push, hand over**

```bash
git add docs/prototype/video-surface-report.md
git commit -m "prototype: owner checklist for the own-subsurface source"
git push
```

Tell the owner the branch, the draft PR link and the report path. The owner fills in the `own` column on Fedora KDE with an HDR display.
