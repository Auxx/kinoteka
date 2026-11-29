# Requirements: Packages Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 22 of [the MVP index](2026-11-29-00-mvp-roadmap.md): write
`docs/requirements/packages.md` for MVP area 4, including the "Open with"
registration from area 3.

**Architecture:** Docs only, in the format plan 01 set. Also records, as
decisions D-4.x in `docs/architecture/decisions.md`, the packaging choices the
plans make that the MVP leaves to the builder.

**Tech Stack:** Markdown.

**Spec:** `docs/product/mvp.md` "In scope" § 4 and § 3 ("Command line" —
Open with), "Risks" (Linux packaging, HDR in the packages, MSIX
virtualisation).

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply.
- The format of `docs/requirements/releases.md` (plan 01).
- Decisions D-4.x to record _(plan's calls, for the owner's review)_:
  - **D-4.1** The Linux CI build and the AppImage use Qt 6.12.1 from the Qt
    installer (`aqtinstall`) on Ubuntu 24.04, and libmpv 0.42 with FFmpeg and
    libplacebo built from pinned sources (`third_party/linux-deps.toml`).
    Ubuntu's own Qt (6.4), libmpv (0.37) and wayland-protocols (1.34, no
    colour management) are too old.
  - **D-4.2** The AppImage uses Qt's **Fusion** style, not `org.kde.desktop`:
    that style is part of KDE Frameworks, built against the system's Qt, and
    can't be loaded by the AppImage's own Qt. The Flatpak, on the KDE
    runtime, keeps `org.kde.desktop`. `QT_QUICK_CONTROLS_STYLE` still
    overrides both.
  - **D-4.3** The Flatpak builds Rust with the SDK's `rust-stable` extension
    and lets the build download crates (`--share=network` in `build-args`),
    which Flathub would refuse; Flathub publishing is out of scope.
  - **D-4.4** The MSIX turns off file-system write virtualisation for
    Kinoteka's AppData folders (`desktop6:FileSystemWriteVirtualization` with
    the `unvirtualizedResources` capability), so `mpv.conf` is at the same
    path as with the NSIS installer and outside editors see it.
  - **D-4.5** The Flatpak reads the whole file system
    (`--filesystem=host:ro`): the folder list needs a played file's
    neighbours, which a portal-picked single file doesn't give.

## Review Focus

- **Ubuntu 24.04 means "starts and plays"**, HDR only on Fedora KDE →
  AC-PKG-004.2 says so.
- **The AppImage style** differs from the Flatpak's → D-4.2 and AC-PKG-004.3
  name it, so the owner can object.
- **Open with** registers Kinoteka without making it the default →
  AC-PKG-001.4.
- **The same libmpv version** in the AppImage and the Flatpak →
  AC-PKG-006.2.
- **Unsigned NSIS** shows SmartScreen's warning; accepted → AC-PKG-002.3.

---

### Task 1: The requirement file

**Files:**

- Create: `docs/requirements/packages.md`
- Modify: `docs/requirements/README.md`, `docs/architecture/decisions.md`,
  `docs/product/glossary.md`, `docs/product/mvp.md`

**Interfaces:**

- Produces the IDs plans 23 to 29 cite:

| ID          | Title              | MVP points it covers                                                          |
| ----------- | ------------------ | ----------------------------------------------------------------------------- |
| REQ-PKG-001 | Every package      | x86-64; bundled Qt and libmpv; app ID `org.hexmode.Kinoteka`; version; Open with |
| REQ-PKG-002 | NSIS installer     | Per-machine, Start menu, uninstaller, runtime DLLs, unsigned                  |
| REQ-PKG-003 | MSIX package       | Unsigned for the Store, identity placeholders, local test signing             |
| REQ-PKG-004 | AppImage           | Pinned libraries, host drivers, Fedora and Ubuntu 24.04                       |
| REQ-PKG-005 | Flatpak            | KDE runtime, pinned libraries, permissions, `.flatpak` on the release         |
| REQ-PKG-006 | Pinned libmpv      | Pins in the repository; AppImage and Flatpak agree; upgrades update both platforms |

- [ ] **Step 1: Write `docs/requirements/packages.md`** with the six
      requirements.
- [ ] **Step 2: Add D-4.1 to D-4.5** to `decisions.md`, each marked
      _(My call.)_, and update its "Consequences for the architecture".
- [ ] **Step 3: Add glossary terms**: **package**, **app ID**, **pinned
      libraries**.
- [ ] **Step 4: Add the row** to `docs/requirements/README.md`.
- [ ] **Step 5: Update the status**: MVP "In scope" § 4 links the file; row
      "4. Packages" **In progress**, note "Requirements written".
- [ ] **Step 6: Commit** — `docs: requirements for packages`; set this
      plan's row to **Done**. The owner reviews before plans 23 to 29 start.
