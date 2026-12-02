# MVP exit check

> Plan 32. Release: **v0.2.0** (release pull request #42). Date: _to fill_.
> Status: **In progress**: the owner fills in the results below.

The check uses the packages attached to the GitHub release, downloaded fresh,
not local builds (plan 32, global constraints). A problem found here is fixed
in its own pull request, followed by a patch release, and the check is
repeated on that release.

## Exit criteria

| # | Criterion (`docs/product/mvp.md`)                                         | Result | Note |
| - | ------------------------------------------------------------------------- | ------ | ---- |
| 1 | Every in-scope item works from the four installed packages                |        | See the acceptance criteria below |
| 2 | HDR10 and SDR test files look the same as in standalone mpv, per package |        |      |
| 3 | Release tool + merging the release pull request â†’ GitHub release with all four packages, no other manual steps | | Tag, release build and release appear by themselves |
| 4 | The PR checks pass on `master` at the release commit                      |        |      |

## Release

| Step                                             | Result | Note |
| ------------------------------------------------ | ------ | ---- |
| `cargo xtask release minor` on up-to-date master | Pass   | Opened #42 from `release/v0.2.0` (Cargo.toml, Cargo.lock, metainfo, AppxManifest) |
| Release pull request checks green                |        |      |
| Merged; `v0.2.0` tag on the merge commit         |        |      |
| Release build ran by itself                      |        |      |
| GitHub release has NSIS, MSIX, AppImage, Flatpak |        |      |
| Branch protection on `master`; `tag-release` re-run skips and isn't blocked | | |

## Packages

The MSIX from the release is unsigned; installing it needs plan 26's
test-signing script. That is fine for the check, and not what Store users get.

| Package           | Machine and OS     | libmpv | `hwdec-current` | HDR10 vs mpv | SDR vs mpv |
| ----------------- | ------------------ | ------ | --------------- | ------------ | ---------- |
| NSIS              | Windows 11         |        |                 |              |            |
| MSIX              | Windows 11         |        |                 |              |            |
| AppImage          | Fedora KDE (Wayland) |      |                 |              |            |
| AppImage          | Ubuntu 24.04       |        |                 |              |            |
| Flatpak           | Fedora KDE (Wayland) |      |                 |              |            |

The libmpv version and `hwdec-current` are in the startup log
(`kinoteka.log` in the data folder).

## Acceptance criteria

Every `AC-*` ID from `docs/requirements/`, with its result per package:
**pass**, **fail** or **n/a**. The release criteria (REQ-REL) don't depend
on a package; their result goes in the note.

### REQ-CONF-001: Configuration and data folders

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-CONF-001.1 |  |  |  |  |  |  |
| AC-CONF-001.2 |  |  |  |  |  |  |
| AC-CONF-001.3 |  |  |  |  |  |  |
| AC-CONF-001.4 |  |  |  |  |  |  |
| AC-CONF-001.5 |  |  |  |  |  |  |

### REQ-CONF-002: Default `mpv.conf`

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-CONF-002.1 |  |  |  |  |  |  |
| AC-CONF-002.2 |  |  |  |  |  |  |
| AC-CONF-002.3 |  |  |  |  |  |  |
| AC-CONF-002.4 |  |  |  |  |  |  |
| AC-CONF-002.5 |  |  |  |  |  |  |

### REQ-CONF-003: Loading `mpv.conf`

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-CONF-003.1 |  |  |  |  |  |  |
| AC-CONF-003.2 |  |  |  |  |  |  |
| AC-CONF-003.3 |  |  |  |  |  |  |
| AC-CONF-003.4 |  |  |  |  |  |  |

### REQ-CONF-004: Ignored options

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-CONF-004.1 |  |  |  |  |  |  |
| AC-CONF-004.2 |  |  |  |  |  |  |
| AC-CONF-004.3 |  |  |  |  |  |  |
| AC-CONF-004.4 |  |  |  |  |  |  |
| AC-CONF-004.5 |  |  |  |  |  |  |
| AC-CONF-004.6 |  |  |  |  |  |  |

### REQ-CONF-005: Edit mpv.conf

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-CONF-005.1 |  |  |  |  |  |  |
| AC-CONF-005.2 |  |  |  |  |  |  |
| AC-CONF-005.3 |  |  |  |  |  |  |
| AC-CONF-005.4 |  |  |  |  |  |  |
| AC-CONF-005.5 |  |  |  |  |  |  |

### REQ-PLAY-001: Folder list

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PLAY-001.1 |  |  |  |  |  |  |
| AC-PLAY-001.2 |  |  |  |  |  |  |
| AC-PLAY-001.3 |  |  |  |  |  |  |
| AC-PLAY-001.4 |  |  |  |  |  |  |
| AC-PLAY-001.5 |  |  |  |  |  |  |
| AC-PLAY-001.6 |  |  |  |  |  |  |

### REQ-PLAY-002: Previous and Next

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PLAY-002.1 |  |  |  |  |  |  |
| AC-PLAY-002.2 |  |  |  |  |  |  |
| AC-PLAY-002.3 |  |  |  |  |  |  |

### REQ-PLAY-003: Auto-advance

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PLAY-003.1 |  |  |  |  |  |  |
| AC-PLAY-003.2 |  |  |  |  |  |  |
| AC-PLAY-003.3 |  |  |  |  |  |  |
| AC-PLAY-003.4 |  |  |  |  |  |  |

### REQ-PLAY-004: Resume

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PLAY-004.1 |  |  |  |  |  |  |
| AC-PLAY-004.2 |  |  |  |  |  |  |
| AC-PLAY-004.3 |  |  |  |  |  |  |
| AC-PLAY-004.4 |  |  |  |  |  |  |
| AC-PLAY-004.5 |  |  |  |  |  |  |
| AC-PLAY-004.6 |  |  |  |  |  |  |
| AC-PLAY-004.7 |  |  |  |  |  |  |
| AC-PLAY-004.8 |  |  |  |  |  |  |

### REQ-PLAY-005: Recent files

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PLAY-005.1 |  |  |  |  |  |  |
| AC-PLAY-005.2 |  |  |  |  |  |  |
| AC-PLAY-005.3 |  |  |  |  |  |  |
| AC-PLAY-005.4 |  |  |  |  |  |  |
| AC-PLAY-005.5 |  |  |  |  |  |  |
| AC-PLAY-005.6 |  |  |  |  |  |  |

### REQ-PLAY-006: Audio and subtitle tracks

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PLAY-006.1 |  |  |  |  |  |  |
| AC-PLAY-006.2 |  |  |  |  |  |  |
| AC-PLAY-006.3 |  |  |  |  |  |  |
| AC-PLAY-006.4 |  |  |  |  |  |  |
| AC-PLAY-006.5 |  |  |  |  |  |  |
| AC-PLAY-006.6 |  |  |  |  |  |  |
| AC-PLAY-006.7 |  |  |  |  |  |  |
| AC-PLAY-006.8 |  |  |  |  |  |  |
| AC-PLAY-006.9 |  |  |  |  |  |  |
| AC-PLAY-006.10 |  |  |  |  |  |  |

### REQ-PLAY-007: Volume and mute

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PLAY-007.1 |  |  |  |  |  |  |
| AC-PLAY-007.2 |  |  |  |  |  |  |
| AC-PLAY-007.3 |  |  |  |  |  |  |
| AC-PLAY-007.4 |  |  |  |  |  |  |

### REQ-PLAY-008: Playback errors

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PLAY-008.1 |  |  |  |  |  |  |
| AC-PLAY-008.2 |  |  |  |  |  |  |
| AC-PLAY-008.3 |  |  |  |  |  |  |
| AC-PLAY-008.4 |  |  |  |  |  |  |
| AC-PLAY-008.5 |  |  |  |  |  |  |

### REQ-UI-001: Menu bar

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-UI-001.1 |  |  |  |  |  |  |
| AC-UI-001.2 |  |  |  |  |  |  |
| AC-UI-001.3 |  |  |  |  |  |  |
| AC-UI-001.4 |  |  |  |  |  |  |
| AC-UI-001.5 |  |  |  |  |  |  |
| AC-UI-001.6 |  |  |  |  |  |  |
| AC-UI-001.7 |  |  |  |  |  |  |

### REQ-UI-002: Control bar

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-UI-002.1 |  |  |  |  |  |  |
| AC-UI-002.2 |  |  |  |  |  |  |
| AC-UI-002.3 |  |  |  |  |  |  |
| AC-UI-002.4 |  |  |  |  |  |  |
| AC-UI-002.5 |  |  |  |  |  |  |
| AC-UI-002.6 |  |  |  |  |  |  |
| AC-UI-002.7 |  |  |  |  |  |  |
| AC-UI-002.8 |  |  |  |  |  |  |
| AC-UI-002.9 |  |  |  |  |  |  |

### REQ-UI-003: Keyboard and mouse

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-UI-003.1 |  |  |  |  |  |  |
| AC-UI-003.2 |  |  |  |  |  |  |
| AC-UI-003.3 |  |  |  |  |  |  |
| AC-UI-003.4 |  |  |  |  |  |  |
| AC-UI-003.5 |  |  |  |  |  |  |
| AC-UI-003.6 |  |  |  |  |  |  |
| AC-UI-003.7 |  |  |  |  |  |  |
| AC-UI-003.8 |  |  |  |  |  |  |
| AC-UI-003.9 |  |  |  |  |  |  |

### REQ-UI-004: About window

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-UI-004.1 |  |  |  |  |  |  |
| AC-UI-004.2 |  |  |  |  |  |  |
| AC-UI-004.3 |  |  |  |  |  |  |
| AC-UI-004.4 |  |  |  |  |  |  |

### REQ-UI-005: Command line

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-UI-005.1 |  |  |  |  |  |  |
| AC-UI-005.2 |  |  |  |  |  |  |
| AC-UI-005.3 |  |  |  |  |  |  |
| AC-UI-005.4 |  |  |  |  |  |  |

### REQ-UI-006: Window title

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-UI-006.1 |  |  |  |  |  |  |

### REQ-UI-007: Drag and drop

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-UI-007.1 |  |  |  |  |  |  |
| AC-UI-007.2 |  |  |  |  |  |  |
| AC-UI-007.3 |  |  |  |  |  |  |
| AC-UI-007.6 |  |  |  |  |  |  |
| AC-UI-007.4 |  |  |  |  |  |  |
| AC-UI-007.5 |  |  |  |  |  |  |

### REQ-PKG-001: Every package

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PKG-001.1 |  |  |  |  |  |  |
| AC-PKG-001.2 |  |  |  |  |  |  |
| AC-PKG-001.3 |  |  |  |  |  |  |
| AC-PKG-001.4 |  |  |  |  |  |  |
| AC-PKG-001.5 |  |  |  |  |  |  |
| AC-PKG-001.6 |  |  |  |  |  |  |

### REQ-PKG-002: NSIS installer

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PKG-002.1 |  | n/a | n/a | n/a | n/a |  |
| AC-PKG-002.2 |  | n/a | n/a | n/a | n/a |  |
| AC-PKG-002.3 |  | n/a | n/a | n/a | n/a |  |
| AC-PKG-002.4 |  | n/a | n/a | n/a | n/a |  |
| AC-PKG-002.5 |  | n/a | n/a | n/a | n/a |  |

### REQ-PKG-003: MSIX package

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PKG-003.1 | n/a |  | n/a | n/a | n/a |  |
| AC-PKG-003.2 | n/a |  | n/a | n/a | n/a |  |
| AC-PKG-003.3 | n/a |  | n/a | n/a | n/a |  |
| AC-PKG-003.4 | n/a |  | n/a | n/a | n/a |  |
| AC-PKG-003.5 | n/a |  | n/a | n/a | n/a |  |

### REQ-PKG-004: AppImage

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PKG-004.1 | n/a | n/a |  |  | n/a |  |
| AC-PKG-004.2 | n/a | n/a |  |  | n/a |  |
| AC-PKG-004.3 | n/a | n/a |  |  | n/a |  |
| AC-PKG-004.4 | n/a | n/a |  |  | n/a |  |
| AC-PKG-004.5 | n/a | n/a |  |  | n/a |  |
| AC-PKG-004.6 | n/a | n/a |  |  | n/a |  |
| AC-PKG-004.7 | n/a | n/a |  |  | n/a |  |
| AC-PKG-004.8 | n/a | n/a |  |  | n/a |  |

### REQ-PKG-005: Flatpak

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PKG-005.1 | n/a | n/a | n/a | n/a |  |  |
| AC-PKG-005.2 | n/a | n/a | n/a | n/a |  |  |
| AC-PKG-005.3 | n/a | n/a | n/a | n/a |  |  |
| AC-PKG-005.4 | n/a | n/a | n/a | n/a |  |  |
| AC-PKG-005.5 | n/a | n/a | n/a | n/a |  |  |
| AC-PKG-005.6 | n/a | n/a | n/a | n/a |  |  |

### REQ-PKG-006: Pinned libmpv

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PKG-006.1 |  |  |  |  |  |  |
| AC-PKG-006.2 |  |  |  |  |  |  |
| AC-PKG-006.3 |  |  |  |  |  |  |
| AC-PKG-006.4 |  |  |  |  |  |  |
| AC-PKG-006.5 |  |  |  |  |  |  |

### REQ-REL-001: PR checks

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-REL-001.1 | — | — | — | — | — |  |
| AC-REL-001.2 | — | — | — | — | — |  |
| AC-REL-001.3 | — | — | — | — | — |  |
| AC-REL-001.4 | — | — | — | — | — |  |

### REQ-REL-002: Release build

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-REL-002.1 | — | — | — | — | — |  |
| AC-REL-002.2 | — | — | — | — | — |  |
| AC-REL-002.3 | — | — | — | — | — |  |
| AC-REL-002.4 | — | — | — | — | — |  |

### REQ-REL-003: Preparing a release

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-REL-003.1 | — | — | — | — | — |  |
| AC-REL-003.2 | — | — | — | — | — |  |
| AC-REL-003.3 | — | — | — | — | — |  |
| AC-REL-003.4 | — | — | — | — | — |  |
| AC-REL-003.5 | — | — | — | — | — |  |
| AC-REL-003.6 | — | — | — | — | — |  |
| AC-REL-003.7 | — | — | — | — | — |  |
| AC-REL-003.8 | — | — | — | — | — |  |

### REQ-REL-004: Tagging a release

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-REL-004.1 | — | — | — | — | — |  |
| AC-REL-004.2 | — | — | — | — | — |  |
| AC-REL-004.3 | — | — | — | — | — |  |
| AC-REL-004.4 | — | — | — | — | — |  |
| AC-REL-004.5 | — | — | — | — | — |  |

### REQ-REL-005: Version check

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-REL-005.1 | — | — | — | — | — |  |
| AC-REL-005.2 | — | — | — | — | — |  |
| AC-REL-005.3 | — | — | — | — | — |  |
| AC-REL-005.4 | — | — | — | — | — |  |
