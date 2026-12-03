# Product vision

> Status: **Draft**

This document describes the product's purpose, its users, its goals and its
long-term direction. Requirements, the MVP and the architecture build on it.

## Problem

People who watch HDR films and series on a desktop PC want two things at
once: picture quality that matches what the file contains, and a plain,
familiar player window. Today they get one or the other, and on Linux often
neither.

| Category                                 | Examples                           | Strengths                                   | Gaps                                                                 |
| ---------------------------------------- | ---------------------------------- | ------------------------------------------- | -------------------------------------------------------------------- |
| Classic Windows players                  | MPC-HC                             | Familiar menu bar and control bar, fast     | Windows only                                                         |
| General Linux players                    | VLC 3.x, Dragon Player, GNOME Videos | Installed everywhere                      | No HDR output on Wayland, or wrong colours                           |
| libmpv-based front ends                  | Haruna, Celluloid                  | mpv's decoding and scaling                  | Lose HDR: mpv draws into the toolkit's SDR surface                   |
| Standalone mpv (and mpv.net on Windows)  | mpv, mpv.net                       | Correct HDR on both platforms, configurable | Minimal on-screen UI that many users find hard to live with          |

**Kinoteka gives mpv's HDR quality an MPC-HC-style window, and makes it look
and behave the same on Linux and Windows.**

## Users

### The HDR viewer who came from MPC-HC

- **Role:** someone who watches films and series, mostly HDR, on a PC
  connected to an HDR monitor or TV.
- **Technical level:** comfortable with an `mpv.conf` file and installing a
  Flatpak or AppImage; not interested in scripting mpv or learning its
  keyboard-only UI.
- **Primary use:** open a file from a folder of episodes, watch it, and let
  the next episode follow. They used MPC-HC on Windows for years, now use
  Linux most of the time (KDE Plasma on Wayland), and still boot Windows now
  and then.
- **What disappoints them today:** mpv shows the picture correctly but its
  UI doesn't feel like a desktop app; the Linux players that do feel like one
  get HDR wrong.

### What this means for the design

- A menu bar and a control bar, not an on-screen overlay you have to learn.
- Folders are the playlist: series are watched as a run of files.
- Both platforms get the same menus, controls, shortcuts and behaviour.
- `mpv.conf` stays the way to tune playback; Kinoteka does not hide mpv.
- The playback engine must be current: new libmpv releases fix real picture
  quality problems, so Kinoteka ships its own up-to-date libmpv instead of
  relying on what a distribution packages.

## Goals

### 1. Correct HDR on Linux and Windows

HDR and SDR files look the same in Kinoteka as in standalone mpv on the same
machine: on Linux (Wayland, a compositor with `color-management-v1`, KDE
Plasma first) and on Windows 11.

### 2. The same player on both platforms

Menus, controls, shortcuts, file handling and configuration work the same
way on Linux and Windows. Platform differences stay inside the video output.

### 3. A familiar desktop player

A classic window with a menu bar and a control bar, in the platform's native
style, that someone used to MPC-HC can use without reading anything.

### 4. An up-to-date playback engine

Every release ships a recent libmpv (and its FFmpeg), on every package
format, so all users get the same playback quality.

### 5. mpv's configurability

Users tune playback with a normal `mpv.conf`. Kinoteka only overrides the
options it needs to draw the video and handle input, and says which ones.

## Non-goals

- **A media library or "home screen".** Kinoteka plays files; it does not
  scan, catalogue or fetch metadata.
- **Streaming services** as a feature. Kinoteka opens direct links to video
  files (**File → Open URL…**); pages such as YouTube may work through
  mpv's youtube-dl support, but aren't designed for.
- **mpv's on-screen controller or Lua UIs** (OSC, uosc). Kinoteka's UI is Qt.
- **Hiding mpv behind a settings window.** `mpv.conf` is the settings.

### Not now, maybe later

- macOS.
- X11 sessions on Linux.
- Playlists beyond the current folder.
- A settings window for Kinoteka's own options.
- Configurable keyboard shortcuts.
- Screenshots, chapters, A-B repeat and other MPC-HC extras.
- Automatic updates.

## Open questions

None at the moment.
