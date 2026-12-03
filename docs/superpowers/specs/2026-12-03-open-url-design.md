# Open URL — design

> Status: **Draft**, awaiting owner approval. Size: small change.

## Intent

Kinoteka opens only local files today. The owner wants it to play **direct
links to video files** (`https://host/film.mkv`) as well, through
**File → Open URL…**. A URL is a one-off: it isn't remembered.

## Goals

- **File → `&Open file…`** (renamed from `&Open…`, still `Ctrl+O`) and,
  right below it, **`Open &URL…`**.
- **Open URL…** shows a modal dialog with a text field and the buttons
  **Open** and **Cancel**. Open passes the URL to libmpv, which plays it like
  any other video. Cancel closes the dialog and does nothing else.
- Only `http` and `https` URLs are accepted. A malformed URL shows an error
  under the field.
- Direct HTTPS links play in all four packages.

## Non-goals

- **Remembering URLs.** A URL doesn't go on Recent files and gets no saved
  position, saved tracks or saved contrast, as today for a URL mpv opens
  itself (AC-PLAY-009.5).
- **Page URLs (YouTube and the like).** These aren't designed for. mpv's
  youtube-dl hook is already active (Lua is built in, `ytdl=yes` is mpv's
  default and isn't an ignored option), so a page plays where `yt-dlp` is on
  `PATH` or set with `script-opts=ytdl_hook-ytdl_path=…`, except in the
  Flatpak, whose sandbox can't run it. The README says so; the requirements
  don't.
- Other schemes (`ftp`, `rtsp`, `dvd`, `ytdl`) and dropping links on the video
  (AC-UI-007.3 stays).

## Anti-goals

- An entry that is shown but can't work: the packages must be able to play
  HTTPS links.
- A dialog that closes on a bad URL and loses what was typed.

## Constraints found

- The Linux FFmpeg (`scripts/build-linux-deps.sh` for the AppImage, the
  Flatpak manifest) is built without a TLS library, so `https` fails there
  today.
- The Flatpak has no network access at run time (`finish-args`).
- mpv's default is `tls-verify=no`; Kinoteka keeps it (a user can turn it on
  in `mpv.conf`).
- The vision lists "Streaming services and network sources" as a non-goal;
  direct links become a feature, streaming services stay a non-goal.

## Approaches

1. **QML `Window` like `ErrorDialog.qml`, validation in Rust** (chosen).
   Matches how Kinoteka's dialogs are built (own native window above the
   video, D-1.2) and keeps the URL check unit-testable with the `url` crate,
   already a dependency.
2. **QtQuick.Dialogs** — has no text-input dialog, and its KDE fallback is
   why `ErrorDialog` is hand-built. Rejected.
3. **QtWidgets `QInputDialog`** — pulls Widgets into a QML-only app and can't
   show an inline error. Rejected.

## Decided

**Packaging (owner).**
- FFmpeg is built with **GnuTLS** (`--enable-gnutls`) for the AppImage and
  the Flatpak; the AppImage's build packages gain `libgnutls28-dev`.
- The Flatpak gains `--share=network` in `finish-args`.
- Windows: the pinned libmpv is expected to have TLS already; the builder
  confirms it with an HTTPS link.
- The README states which packages play direct links (all) and that page
  URLs need `yt-dlp` and don't work in the Flatpak.

**The dialog.** _(My calls, following common KDE/Windows practice.)_

```
┌ Open URL ─────────────────────────────── ✕ ┐
│ URL:                                        │
│ [https://example.com/film.mkv             ] │
│ ⚠ The URL must start with http:// or https://│
│                              [Open] [Cancel]│
└─────────────────────────────────────────────┘
```

- Title **Open URL**; label **`&URL:`**; the field is focused and empty when
  the dialog opens. Modal to the main window, an own window above the video,
  in full screen too.
- **Open** is the default button (Enter) and is disabled while the field is
  empty or only spaces; **Cancel** and Escape close the dialog.
- The URL is checked when Open is pressed, not while typing. Spaces around
  it are trimmed. If it is bad, the dialog stays open, an error line in the
  theme's negative colour appears under the field, and the field keeps its
  text, selected and focused. Editing the text hides the error.
- Errors: no `http://`/`https://` at the start (including `example.com/x`
  with no scheme); not a valid URL (the `url` crate rejects it, or it has no
  host).
- The dialog checks only the form of the URL. A link that is well formed but
  can't be played (404, no network, not a video) closes the dialog and shows
  the usual error (REQ-PLAY-008), naming the URL.

**Playback of a URL.** _(My calls.)_
- Opening a URL saves the previous file's position as any open does, then
  loads the URL with no start position or contrast. It becomes the current
  file.
- The window title shows the URL's last path segment, percent-decoded,
  without the query (`film.mkv — Kinoteka`), or the host if the path is
  empty.
- Previous and Next are disabled; at the end it stops on the last frame
  (no auto-advance).
- Shortcut **`Ctrl+U`** opens the dialog, also in full screen, like
  `Ctrl+O`.

**Documents to update.** REQ-UI-001 (menu entries), REQ-UI-003 (shortcut
table), a new **REQ-UI-008: Open URL**, REQ-PKG (Flatpak network, FFmpeg TLS),
the vision's non-goal, and the README.

## Left to the builder

- Exact wording of the two error messages and the window size.
- Whether the URL path goes through `open_path` with a flag or a sibling
  `open_url`; the existing `open_url` (file-dialog `file:` URLs) may need
  renaming to avoid confusion.
- Where the title's URL name is computed (`messages::window_title` today
  takes a `Path`).
