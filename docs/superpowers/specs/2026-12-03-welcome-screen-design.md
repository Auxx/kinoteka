# Welcome screen — design

> Status: **Draft**, awaiting owner approval. Size: small change.

## Intent

At start, before anything plays, Kinoteka shows a black area under the menu
bar above a control bar that does nothing. The owner wants a friendlier
start: a welcome panel in place of the video that offers the ways to start
watching, and goes away once something plays.

## Goals

- While no file has loaded since start, the video area shows a **welcome
  panel**, centred in it, on the theme's window background (`palette.window`),
  not black:
  - the app icon (`kinoteka.svg`, medium size) and a **Welcome** heading;
  - a row with **Open file…** and **Open URL…** buttons, doing exactly what
    the File menu entries do;
  - **Recent files**: the whole list from the menu (up to 20), newest first,
    showing 10 rows and scrolling to the rest. A click opens the file as the
    menu entry does.
- The panel stays through failed opens (missing recent file, unplayable file,
  bad URL): the error dialog shows over it (REQ-PLAY-008).
- The first file that **loads without an error** (mpv's file-loaded event,
  the moment `hasFile` becomes true) hides the panel for good; nothing brings
  it back until Kinoteka restarts.
- A file on the command line: the panel shows until that file has loaded.
- Dropping files on the panel works as on the video (REQ-UI-007).
- Menu bar and control bar unchanged; the control bar stays visible and
  disabled (owner).

## Non-goals

- Showing the panel again when a file is closed or fails later.
- Managing Recent files from the panel (removing single entries, clearing):
  File → Recent files → Clear list stays the only way.

## Anti-goals

- Anything native left over the panel (a stray pixel of video window).
- The window changing size or jumping when the video appears.
- A click on the panel acting as play/pause or full screen.

## Constraints found

- The video is a native window above the Qt scene (D-1.2, D-2.1): Qt can't
  draw over it, so the panel must live in the area with the video window
  hidden.
- Click, double-click, drop and cursor handling sit on `videoArea` in
  `Main.qml`.

## Approaches

1. **Keep the video window hidden until the first load** (chosen, owner).
   Windows: the video host window is created without `WS_VISIBLE` and shown
   on the first load. Linux: the existing `surface->setVisible(true)` in
   `cpp/video_surface.cpp` is deferred to the first load. The show happens
   once. Risk: the Linux EGL render thread may expect a visible surface from
   the start; check this first.
2. **Shrink the video window to the minimum rect** via `setVideoRect`. No new
   platform code, but Linux's 1×1 minimum leaves a black pixel and the EGL
   window resizes from tiny to full. Rejected.
3. **Start mpv only at the first open.** mpv is what reports whether a file
   loaded, and the About window and error paths assume it runs. Rejected.

## Decided

**Owner:** the behaviour above; option 1; control bar visible and disabled;
themed background, not black.

**My calls** (proposed in the conversation, not objected to):
- Each recent row shows the **file name**, with its **folder** below in
  smaller, dimmer text; both plain text, elided (the same reasons as
  AC-UI-001.3).
- With **no recent files** the list is replaced by a hint, `Or drop a video
  file here`.
- A one-way Rust property on the Player (`welcome`, true at start, false
  after the first file-loaded) drives both the panel and the video window's
  show; unit-tested with the playback state.
- The panel's buttons and list take no keyboard focus, like the control bar
  (REQ-UI-002), so shortcuts keep reaching the window.
- In a window too short for 10 rows, the list shows fewer and still scrolls;
  the panel's width is capped so rows don't stretch across a wide window.

**Docs:** a new **REQ-UI-009: Welcome screen** in
`docs/requirements/main-window.md` with its acceptance criteria;
AC-UI-005.4 and the REQ-UI-007 drop target mention the panel; the glossary
gains **Welcome screen** (_avoid_ start page, splash, home screen); the MVP
status is updated.

## Left to the builder

- Exact sizes and spacing (icon around 96–128 px), the heading's wording
  beyond "Welcome", and which Qt Quick Controls items to use, following the
  native look (D-1.1).
- How the show on first load reaches the native window on each platform.
