# Architecture decisions

> Status: **Draft**

This document records product and technical decisions that shape the
architecture but are not yet written up as requirements. Each decision will
later move into a requirement (or into the architecture itself); until then,
this document is the source of truth for it.

Decisions are numbered **D-x.y** so that requirements and the architecture can
cite them. Decisions marked _(My call.)_ were proposed during discussion and not
explicitly confirmed; they can be revisited cheaply.

## D-1: UI toolkit

- **D-1.1** The UI uses plain **Qt Quick / Qt Quick Controls**, not Kirigami,
  so that it looks native on Windows and on KDE. Kirigami forces the KDE visual
  style. (Owner decision, 2026-11-29.)
- **D-1.2** Any Qt surface that can overlap the video is its **own native
  window**: menus use `popupType: Popup.Window` (without open/close
  animations), and the full-screen controls are a separate frameless window.
  Qt content drawn inside the main window's scene ends up underneath the
  native video window (the "airspace" problem). (Found in the Windows
  prototype, 2026-11-29; see `docs/prototype/windows-prototype-report.md`.)

## Consequences for the architecture

- The UI layer is Qt Quick with the platform's Qt Quick Controls style
  (FluentWinUI3 on Windows), selected through `QQuickStyle` before QML loads.
- Overlays over the video (full-screen controls, menus, future OSD-like UI)
  are designed as separate windows from the start (D-1.2).