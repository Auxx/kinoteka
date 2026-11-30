# Owner checkpoint: the MVP UI on development builds

> Plan 21, Task 3. Date: 2026-11-30.

The owner ran the development builds on Windows and Linux and walked through
the menus, the control bar, the full-screen controls and the shortcuts of
REQ-UI, and the playback behaviour of REQ-PLAY, including the keyboard checks
of plan 21 (Space, Alt+Enter, Ctrl+O, F11, Esc, double-click; with the video
focused, with a menu open, in full screen, and Ctrl+O with a Russian layout).

## Result

**Pass** on both platforms: the owner reported that everything works. No
problems were found, so this pull request has no fixes from the checkpoint
and the index has no new plan rows.

## Machines and libmpv

| Platform | libmpv                               | Machine        |
| -------- | ------------------------------------ | -------------- |
| Linux    | mpv v0.41.0, FFmpeg 9.0.2 (from the log) | Not recorded |
| Windows  | Not recorded                         | Not recorded   |

The machine details and the Windows libmpv version weren't recorded at the
checkpoint; the startup log (`kinoteka.log` in the data folder) has them for
any later check.
