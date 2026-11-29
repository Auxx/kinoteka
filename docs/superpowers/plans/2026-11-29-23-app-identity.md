# App Identity Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 23 of [the MVP index](2026-11-29-00-mvp-roadmap.md): Kinoteka
is `org.hexmode.Kinoteka` everywhere — Wayland app ID, desktop entry,
AppStream metainfo, icon — and has an icon on both platforms.

**Architecture:** The files every package needs live in `packaging/`, shared
by plans 25 to 29: `packaging/linux/` (desktop entry, metainfo),
`packaging/icons/` (one SVG source and the PNG and ICO renders, committed),
`packaging/windows/` (the resource script that puts the icon into
`kinoteka.exe`). The icon is a placeholder the owner can replace by swapping
the SVG and re-running the render script.

**Tech Stack:** `embed-resource = "3"` (build-dependency, Windows);
`rsvg-convert`, ImageMagick `magick` (the render script, run by hand);
`desktop-file-validate`, `appstreamcli` (checks).

**Spec:** `docs/requirements/packages.md` REQ-PKG-001 (app ID, Open with).

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply.
- App ID `org.hexmode.Kinoteka`: `QGuiApplication::setDesktopFileName`, the
  desktop file `org.hexmode.Kinoteka.desktop`, the metainfo
  `org.hexmode.Kinoteka.metainfo.xml` (`<id>` the same), the icon name
  `org.hexmode.Kinoteka`. `QCoreApplication::setApplicationName("Kinoteka")`
  on both platforms.
- Desktop entry: `Name=Kinoteka`, `GenericName=Video Player`,
  `Exec=kinoteka %f`, `Icon=org.hexmode.Kinoteka`, `Categories=AudioVideo;Video;Player;`,
  `MimeType=` one type per extension of `VIDEO_EXTENSIONS` (plan 09):
  `video/x-matroska;video/mp4;video/x-m4v;video/webm;video/x-msvideo;video/quicktime;video/x-ms-wmv;video/mp2t;video/vnd.dlna.mpeg-tts;video/mpeg;video/ogg;video/x-flv;`.
  Listing types registers "Open with" without becoming the default
  (REQ-PKG-001).
- Metainfo: `type="desktop-application"`, licence fields left for the owner
  (`metadata_license` `CC0-1.0`; `project_license` taken from the repository
  if it has a licence, else the plan stops and asks), one `<release
  version="0.1.0" date="…"/>` — the first version carrier after
  `Cargo.toml` (plan 28 checks them).
- Icon: `packaging/icons/kinoteka.svg` (a square film frame with a play
  triangle, flat, two colours); renders `kinoteka-{16,32,48,64,128,256}.png`,
  `kinoteka-{44,50,150}.png` (MSIX logos, plan 26), `kinoteka.ico`
  (16–256). `scripts/render-icons.sh` produces them all.
- The development KWin rule matches the new app ID; the owner re-runs
  `scripts/kwin-rule.sh install` once.

## Review Focus

- **The KWin rule** still opens the window on the secondary monitor after
  the rename → Task 2 step 4.
- **The exe icon on Windows** in Explorer, the taskbar and the title bar →
  Task 2 step 4.
- **Validators** pass (`desktop-file-validate`, `appstreamcli validate
  --no-net`) and stay passing → they join the Linux PR check.
- **`.m2ts` / `.mts`** MIME types vary by distribution → both
  `video/mp2t` and `video/vnd.dlna.mpeg-tts` are listed.
- **No licence in the repository** → the metainfo can't be valid without
  one; the plan asks the owner instead of guessing.

---

### Task 1: The files

**Files:**

- Create: `packaging/icons/kinoteka.svg`, the renders listed above,
  `scripts/render-icons.sh`, `packaging/linux/org.hexmode.Kinoteka.desktop`,
  `packaging/linux/org.hexmode.Kinoteka.metainfo.xml`
- Modify: `.github/workflows/checks.yml`

- [ ] **Step 1: Draw the icon and write `render-icons.sh`**; run it; commit
      the outputs.
- [ ] **Step 2: Write the desktop entry and the metainfo.**
- [ ] **Step 3: Validate locally** — `desktop-file-validate
      packaging/linux/org.hexmode.Kinoteka.desktop` and `appstreamcli validate
      --no-net packaging/linux/org.hexmode.Kinoteka.metainfo.xml`. Expected:
      no errors.
- [ ] **Step 4: Add both commands** to the Linux job of `checks.yml` (install
      `desktop-file-utils appstream`).
- [ ] **Step 5: Commit** — `build: desktop entry, metainfo and icon`

---

### Task 2: The app uses them

**Files:**

- Create: `packaging/windows/kinoteka.rc`
- Modify: `cpp/app.cpp`, `src/main.rs` (Windows: application name),
  `build.rs`, `Cargo.toml`, `scripts/kwin-rule.sh`, `README.md`,
  `docs/product/mvp.md`

- [ ] **Step 1: Linux**: `setDesktopFileName("org.hexmode.Kinoteka")` and the
      application name in `cpp/app.cpp`.
- [ ] **Step 2: Windows**: the application name before QML loads; the `.rc`
      file with `1 ICON "../icons/kinoteka.ico"`, compiled into the exe by
      `embed_resource::compile` in `build.rs` (Windows only).
- [ ] **Step 3: KWin rule**: `kwin-rule.sh` matches `org.hexmode.Kinoteka`;
      the README's KWin section says to run `install` again after this
      change.
- [ ] **Step 4: Run the app**: Linux — after `kwin-rule.sh install`, the
      window opens on the secondary monitor and `wayland-info` / KWin's
      window rules show app ID `org.hexmode.Kinoteka`; Windows — the icon in
      Explorer, the taskbar and the title bar.
- [ ] **Step 5: Check and commit** — as in the index's "Verifying"; MVP
      "4. Packages" note "App identity built"; set this plan's row to
      **Done**; commit `feat: org.hexmode.Kinoteka app identity`.
