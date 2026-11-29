# HDR Video Player — Project Brief

Working notes for a cross-platform (Linux + Windows) desktop video player with **correct HDR output**, built on **libmpv** with a **Rust + Qt Quick** front end.

> **Superseded in part (2026-11-29):** both prototypes are done. Where this
> brief differs from them, the prototype specs and reports win:
> [Windows report](prototype/windows-prototype-report.md),
> [Linux report](prototype/linux-prototype-report.md), and
> [`architecture/decisions.md`](architecture/decisions.md). In particular the
> phase plan in section 5 (an HDR-only Linux spike) and the "child `QWindow`
> with Qt's OpenGL" approach for Linux are out of date.

> **Update (2026-11-29):** the UI uses plain **Qt Quick / Qt Quick Controls**, not
> Kirigami, so it looks native on both Windows and KDE. See D-1.1 in
> [`architecture/decisions.md`](architecture/decisions.md).

> Status: brainstorming / pre-prototype. Items marked **[verify]** are assumptions that need to be confirmed early.

---

## 1. Why this project exists

On Fedora 45 + KDE Plasma (Wayland), almost no desktop player renders HDR correctly:

| Player | Result |
|---|---|
| VLC 3.x (Fedora + Flathub) | No HDR output on Wayland (HDR output is planned for VLC 4.0, which is unreleased) |
| Dragon Player | Outputs HDR, but colours are wrong |
| GNOME Videos | No HDR |
| libmpv-based players (Haruna, Celluloid, …) | No HDR |
| **Standalone mpv** | **Correct HDR** (`vo=gpu-next`, `target-colorspace-hint=yes`) |

**Root cause for libmpv players:** HDR only works when the *final on-screen surface* is HDR (10-bit / FP16 swapchain + colour-space info passed to the compositor). Standalone mpv owns its window and does this itself. With the libmpv **render API**, mpv draws into the toolkit's framebuffer, the toolkit owns an SDR swapchain, and the HDR signal is lost.

**Goal:** a libmpv-based player with a native Qt Quick UI (native-looking on KDE and Windows) that keeps mpv's HDR quality on both Linux (Wayland) and Windows.

---

## 2. Key technical facts

### libmpv
- The render API (`render.h`) supports only **OpenGL** (`MPV_RENDER_API_TYPE_OPENGL`) and **software** (`MPV_RENDER_API_TYPE_SW`). There is **no Vulkan / D3D11 render API**. **[verify: still true in the mpv version we target, 0.42+]**
- **Window embedding** (`wid` option): mpv creates its own swapchain inside a native child window and does HDR itself.
  - **Windows:** works well (HWND + mpv's d3d11 output, HDR supported).
  - **Linux:** `wid` is **X11-only**; there's no Wayland embedding, so no HDR under Wayland.
- mpv 0.42 (Nov 2026) added direct Wayland colour management (no longer relying on the Vulkan WSI for it), plus improved BT.2100 / scRGB handling.
- With the render API, the host must tell mpv what the target is: `target-trc`, `target-prim`, `target-peak` (e.g. `pq` + `bt.2020` for an HDR10 surface).

### Qt
- Qt **does** support Vulkan: `QVulkanInstance`/`QVulkanWindow`, and QRhi has a Vulkan backend for Qt Quick (`QSG_RHI_BACKEND=vulkan`). The OpenGL-only restriction comes from **libmpv**, not Qt.
- QRhi has HDR swapchain support plus `QRhiSwapChainHdrInfo` (Qt 6.6+): max luminance, SDR white level, scene- vs display-referred behaviour.
- Qt 6.10 (backported) / 6.11 implement Wayland **`color-management-v1`**, so Qt can tag a window's colour space for the compositor. **[verify: how much of this is public API, and whether it works for the OpenGL backend and for child windows]**
- On Wayland, a **child `QWindow` becomes a `wl_subsurface`**, which is what makes the split-surface design below possible. **[verify]**

### Wayland colour management
- There is a single upstream protocol, **`color-management-v1`** (`wp_color_manager_v1`). Its interface has gone through compatible revisions (interface version 2, wayland-protocols 1.47). "v2/v4" names you may see (`xx-color-management-v2`, `-v4`, `frog-color-management-v1`) are **obsolete experimental drafts**.
- KWin has supported the final protocol since Plasma 6.3.
- Colour space is set **per `wl_surface`**, so one window can mix an HDR (PQ/BT.2020) video subsurface with an sRGB UI surface, and KWin composites them correctly.
- The single-colour-space limitation comes from **Qt Quick**: it renders the whole scene (video + UI) into one swapchain, which means one surface and one colour space.

### Windows HDR
- The Windows compositor is **scene-referred** (scRGB: 1.0 = 80 nits). If SDR UI shares an HDR surface, it needs scaling by `sdrWhiteLevel / 80`. A separate video child window (mpv via `wid`) avoids this.

---

## 3. Proposed architecture

**Core idea:** keep the video in its **own surface/window** with its own colour space, separate from the SDR UI. Hide the platform differences behind a single Rust trait.

```
┌──────────────────────── Main window (Qt Quick / QML, SDR sRGB) ────────────────────────┐
│  Toolbar, playlist, settings …                                                         │
│  ┌──────────────── Video child window / surface ────────────────┐                       │
│  │  Linux:   child QWindow → wl_subsurface, OpenGL, tagged      │                       │
│  │           BT.2020/PQ via color-management-v1; libmpv render  │                       │
│  │           API draws into it (target-trc=pq, target-prim=…)   │                       │
│  │  Windows: native child HWND; mpv embedded via `wid`, mpv's   │                       │
│  │           own d3d11 HDR swapchain                            │                       │
│  └──────────────────────────────────────────────────────────────┘                       │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

```rust
// Sketch only
trait VideoSurface {
    fn attach(&mut self, mpv: &Mpv) -> Result<()>;
    fn resize(&mut self, w: u32, h: u32, scale: f64);
    fn set_target_colorspace(&mut self, cs: TargetColorspace); // Linux render-API path
    fn redraw(&mut self);                                      // no-op for `wid` path
}
// impls: WaylandGlSubsurface (Linux), Win32EmbeddedHwnd (Windows)
```

### Stack
- **Rust** for core logic: playback state, playlist, history, settings, IPC.
- **cxx-qt** (KDAB) for the Rust ↔ Qt/QML bridge.
- **Qt Quick / Qt Quick Controls** for the UI, with the platform style (FluentWinUI3 on Windows, Breeze on KDE). Not Kirigami: it forces the KDE look (D-1.1).
- **`libmpv2`** crate for libmpv bindings. **[verify: maintenance status, render-API coverage]**
- Linux fallback if Qt can't tag the child surface: get the native `wl_surface` through `QNativeInterface` and call `color-management-v1` directly using the `wayland-client` + `wayland-protocols` crates.

### Trade-off to design around
With a separate video surface, **QML controls can't simply be drawn on top of the video**. Options:
1. Controls outside the video area (simplest).
2. A transparent SDR overlay window/subsurface above the video (an OSC-style overlay).
3. Use mpv's own OSD/OSC (e.g. a uosc-like Lua UI) for in-video controls, and Qt for everything else.

---

## 4. Alternatives considered

| Option | Pros | Cons |
|---|---|---|
| **A. Split surface (chosen direction)** | Correct HDR, SDR UI needs no brightness hacks, matches the Wayland design | Harder overlays; two code paths |
| B. Single HDR Qt Quick window (render API, GL backend) | One code path on Linux | UI brightness correction needed; GL+HDR in Qt unproven; Windows needs GL↔D3D interop |
| C. libplacebo + FFmpeg directly, own Vulkan swapchain | Full control everywhere | Have to rebuild demuxing, A/V sync, audio, subtitles: huge scope |
| D. Drive standalone mpv over JSON IPC | Trivial HDR | Not a real integrated app; no native embedding on Wayland |

---

## 5. Prototype plan (do the risky part first)

**Phase 0: Linux HDR spike (no real UI)**
1. Minimal Qt 6.10+ app with a top-level window and a **child `QWindow`** (OpenGL).
2. Confirm the child window is a `wl_subsurface` (`WAYLAND_DEBUG=1`).
3. Tag the child surface as BT.2020/PQ (Qt API, or raw `color-management-v1`).
4. Render one HDR10 test file through the libmpv render API with `target-trc=pq`, `target-prim=bt.2020`, and `target-peak` from the output's reported luminance.
5. Compare side by side with standalone mpv (`vo=gpu-next`, `target-colorspace-hint=yes`). Check KWin's view of the surface (e.g. KWin debug console / `wayland-info`).

**Success criterion:** visually identical to standalone mpv, with the SDR parent window unaffected.

**Phase 1: Windows spike**
- Child HWND + `wid` embedding; check HDR passthrough matches standalone mpv on Windows 11.

**Phase 2: Rust skeleton**
- cxx-qt + Qt Quick app shell, `VideoSurface` trait with both implementations, basic transport controls.

**Phase 3: Features**
- See section 6.

---

## 6. Feature wishlist (from current mpv setup)

Defaults to carry over from the current `mpv.conf`:

```
vo=gpu-next
profile=high-quality
hwdec=nvdec                 # NVIDIA; make configurable (vaapi / d3d11va / vulkan)
target-colorspace-hint=yes
video-sync=display-resample
interpolation=yes
tscale=oversample
keep-open=yes
alang=eng,en
slang=eng,en
save-position-on-quit=yes
watch-later-options=start,aid,sid
```

App features:
- Resume playback (mpv `watch_later` or our own store).
- Recent files / history.
- Audio and subtitle language preferences; track menus.
- Fixed initial window size, no auto-resize on file change.
- Settings UI for quality options (scalers, deband, interpolation, optional GLSL shaders such as ArtCNN).
- Reload settings at runtime where mpv allows (`load-config-file` style), and flag startup-only options.
- HDR status indicator (source format, peak, output mode).

---

## 7. Open questions

- Does Qt 6.10/6.11 expose a per-`QWindow` colour space publicly, and does it work for **child** windows and the **OpenGL** backend?
- Does the libmpv render API's GL output into a 10-bit / FP16 default framebuffer behave correctly with `target-trc=pq`? Which format: `RGB10_A2` (PQ) or FP16 (scRGB/linear)?
- How should frame pacing work for the video subsurface: Qt's update loop vs `mpv_render_context_set_update_callback`? (Desync vs sync subsurface mode.)
- Hardware decoding interop in the render API path (`nvdec` vs `vaapi` vs `vulkan` hwdec with GL output) and its performance.
- Dolby Vision (profiles 5/7/8) and HDR10+: handled fully by libplacebo inside mpv?
- Overlay strategy for in-video controls (section 3).
- Packaging: Flatpak (KDE runtime with a new enough Qt + mpv) and a Windows installer bundling libmpv.

---

## 8. Dev environment

- Fedora 45, KDE Plasma (Wayland), HDR enabled
- NVIDIA RTX 5080, i7-12700K, 32 GB RAM
- Shell: **Fish**. Keep scripts POSIX `sh`, or provide Fish versions; avoid Bash-only snippets in docs.
- Windows 11 dual-boot for the Windows path

---

## 9. References

- mpv manual: https://mpv.io/manual/master/
- libmpv render API header: https://github.com/mpv-player/mpv/blob/master/include/mpv/render.h
- Wayland `color-management-v1`: https://wayland.app/protocols/color-management-v1
- Qt `QRhiSwapChainHdrInfo`: https://doc.qt.io/qt-6/qrhiswapchainhdrinfo.html
- cxx-qt: https://github.com/KDAB/cxx-qt
- Qt Quick Controls styles: https://doc.qt.io/qt-6/qtquickcontrols-styles.html
- libplacebo: https://code.videolan.org/videolan/libplacebo
- Arch Wiki, HDR: https://wiki.archlinux.org/title/HDR
