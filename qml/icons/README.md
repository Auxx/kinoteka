# Bundled icons

The control bar's fallback icons (REQ-UI-002): Qt uses these when the
platform's icon theme has no icon of that name, or when no theme is known
(the AppImage). `build.rs` puts them in the resources twice: next to
`Controls.qml` (`icons/<name>.svg`, the buttons' `icon.source`) and as part
of the `hicolor` theme under `:/icons` (with `index.theme`), which every
icon loader searches last, so a lookup by name finds them too. They are copied unchanged from KDE's
[breeze-icons](https://invent.kde.org/frameworks/breeze-icons) release
**v6.29.0** (commit `a806a2dbc75b9d7d089c2d0053bc5db46a31340a`):

| File                       | Source path                                 |
| -------------------------- | ------------------------------------------- |
| `media-skip-backward.svg`  | `icons/actions/22/media-skip-backward.svg`  |
| `media-playback-start.svg` | `icons/actions/22/media-playback-start.svg` |
| `media-playback-pause.svg` | `icons/actions/22/media-playback-pause.svg` |
| `media-skip-forward.svg`   | `icons/actions/22/media-skip-forward.svg`   |
| `view-fullscreen.svg`      | `icons/actions/22/view-fullscreen.svg`      |
| `view-restore.svg`         | `icons/actions/22/view-restore.svg`         |
| `brightness-high.svg`      | `icons/actions/22/brightness-high.svg`      |
| `contrast.svg`             | `icons/actions/22/contrast.svg`             |
| `adjustcurves.svg`         | `icons/actions/22/adjustcurves.svg`         |
| `audio-volume-high.svg`    | `icons/status/22/audio-volume-high.svg`     |
| `audio-volume-muted.svg`   | `icons/status/22/audio-volume-muted.svg`    |

`COPYING-ICONS` is the release's licence file for everything under `icons/`:
GNU Lesser General Public License, version 3 or later. (The release's other
licence file, `COPYING.LIB`, covers its build scripts, not the icons.)
