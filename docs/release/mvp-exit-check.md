# MVP exit check

> Plan 32. Release: **v0.2.0**
> ([GitHub release](https://github.com/Auxx/kinoteka/releases/tag/v0.2.0),
> release pull request #42). Date: 2026-12-02. Result: **Pass**.

The check used the packages attached to the GitHub release, downloaded fresh,
not local builds (plan 32, global constraints). The owner installed all four,
played an HDR10 and an SDR test file in each against standalone mpv, walked
the requirements, and reported that everything works. No problem was found,
so there is no patch release and the index has no new plan rows.

## Exit criteria

| # | Criterion (`docs/product/mvp.md`)                                         | Result | Note                                              |
| - | ------------------------------------------------------------------------- | ------ | ------------------------------------------------- |
| 1 | Every in-scope item works from the four installed packages                | Pass   | See the acceptance criteria below                 |
| 2 | HDR10 and SDR test files look the same as in standalone mpv, per package | Pass   | Owner's check                                     |
| 3 | The release tool and merging its pull request give a GitHub release with all four packages, with no other manual steps | Pass | The tag, the release build and the release appeared by themselves after merging #42 |
| 4 | The PR checks pass on `master` at the release commit                      | Pass   | `checks` run 46878971442 on `d3d178e`             |

## Release

| Step                                             | Result | Note |
| ------------------------------------------------ | ------ | ---- |
| `cargo xtask release minor` on an up-to-date `master` | Pass | Opened #42 from `release/v0.2.0` (`Cargo.toml`, `Cargo.lock`, the metainfo, `AppxManifest.xml`) |
| Release pull request checks green                | Pass   | The first run failed: a test assumed the metainfo held one release; fixed in #43, then #42 was updated from `master`. One Linux job was re-run for a rustup conflict installing Clippy on the runner |
| Merged; `v0.2.0` tag on the merge commit         | Pass   | `d3d178e`, tagged by `tag-release` run 46878971498 |
| Release build ran by itself                      | Pass   | Called by `tag-release` |
| GitHub release has the four packages             | Pass   | `Kinoteka-0.2.0-x64-setup.exe`, `Kinoteka-0.2.0-x64.msix`, `Kinoteka-0.2.0-x86_64.AppImage` (with its `.zsync`), `Kinoteka-0.2.0-x86_64.flatpak`; published 2026-12-02 |
| Branch protection on `master`                    | Pass   | Ruleset `master` (id 28568383): pull requests required, the `linux` and `windows` checks required, no deletion or force push; tags aren't covered |
| `tag-release` re-run with the ruleset on         | Pass   | Attempt 2 of run 46878971498: "No release: the version is unchanged or its tag exists"; the release job skipped, nothing blocked |

## Packages

The MSIX from the release is unsigned; the owner installed it after signing
it with plan 26's test-signing script (`scripts/sign-msix-test.ps1`). That is
fine for the check, and not what Store users get. The installer lists the
package's two restricted capabilities, `runFullTrust` and
`unvirtualizedResources` (D-4.4), as expected.

| Package  | Machine and OS       | HDR10 vs mpv | SDR vs mpv |
| -------- | -------------------- | ------------ | ---------- |
| NSIS     | Windows 11           | Pass         | Pass       |
| MSIX     | Windows 11           | Pass         | Pass       |
| AppImage | Fedora KDE (Wayland) | Pass         | Pass       |
| AppImage | Ubuntu 24.04         | Pass         | Pass       |
| Flatpak  | Fedora KDE (Wayland) | Pass         | Pass       |

The libmpv version and `hwdec-current` of each package weren't recorded at
the check; the startup log (`kinoteka.log` in the data folder) of each
installed package has them for any later check.

## Acceptance criteria

Every `AC-*` ID from `docs/requirements/`, with its result per package:
**pass**, **fail** or **n/a**. The release criteria (REQ-REL) don't depend
on a package; their result goes in the note.

### REQ-CONF-001: Configuration and data folders

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-CONF-001.1 | pass | pass | pass | pass | pass |  |
| AC-CONF-001.2 | pass | pass | pass | pass | pass |  |
| AC-CONF-001.3 | pass | pass | pass | pass | pass |  |
| AC-CONF-001.4 | pass | pass | pass | pass | pass |  |
| AC-CONF-001.5 | pass | pass | pass | pass | pass |  |

### REQ-CONF-002: Default `mpv.conf`

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-CONF-002.1 | pass | pass | pass | pass | pass |  |
| AC-CONF-002.2 | pass | pass | pass | pass | pass |  |
| AC-CONF-002.3 | pass | pass | pass | pass | pass |  |
| AC-CONF-002.4 | pass | pass | pass | pass | pass |  |
| AC-CONF-002.5 | pass | pass | pass | pass | pass |  |

### REQ-CONF-003: Loading `mpv.conf`

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-CONF-003.1 | pass | pass | pass | pass | pass |  |
| AC-CONF-003.2 | pass | pass | pass | pass | pass |  |
| AC-CONF-003.3 | pass | pass | pass | pass | pass |  |
| AC-CONF-003.4 | pass | pass | pass | pass | pass |  |

### REQ-CONF-004: Ignored options

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-CONF-004.1 | pass | pass | pass | pass | pass |  |
| AC-CONF-004.2 | pass | pass | pass | pass | pass |  |
| AC-CONF-004.3 | pass | pass | pass | pass | pass |  |
| AC-CONF-004.4 | pass | pass | pass | pass | pass |  |
| AC-CONF-004.5 | pass | pass | pass | pass | pass |  |
| AC-CONF-004.6 | pass | pass | pass | pass | pass |  |

### REQ-CONF-005: Edit mpv.conf

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-CONF-005.1 | pass | pass | pass | pass | pass |  |
| AC-CONF-005.2 | pass | pass | pass | pass | pass |  |
| AC-CONF-005.3 | pass | pass | pass | pass | pass |  |
| AC-CONF-005.4 | pass | pass | pass | pass | pass |  |
| AC-CONF-005.5 | pass | pass | pass | pass | pass |  |

### REQ-PLAY-001: Folder list

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PLAY-001.1 | pass | pass | pass | pass | pass |  |
| AC-PLAY-001.2 | pass | pass | pass | pass | pass |  |
| AC-PLAY-001.3 | pass | pass | pass | pass | pass |  |
| AC-PLAY-001.4 | pass | pass | pass | pass | pass |  |
| AC-PLAY-001.5 | pass | pass | pass | pass | pass |  |
| AC-PLAY-001.6 | pass | pass | pass | pass | pass |  |

### REQ-PLAY-002: Previous and Next

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PLAY-002.1 | pass | pass | pass | pass | pass |  |
| AC-PLAY-002.2 | pass | pass | pass | pass | pass |  |
| AC-PLAY-002.3 | pass | pass | pass | pass | pass |  |

### REQ-PLAY-003: Auto-advance

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PLAY-003.1 | pass | pass | pass | pass | pass |  |
| AC-PLAY-003.2 | pass | pass | pass | pass | pass |  |
| AC-PLAY-003.3 | pass | pass | pass | pass | pass |  |
| AC-PLAY-003.4 | pass | pass | pass | pass | pass |  |

### REQ-PLAY-004: Resume

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PLAY-004.1 | pass | pass | pass | pass | pass |  |
| AC-PLAY-004.2 | pass | pass | pass | pass | pass |  |
| AC-PLAY-004.3 | pass | pass | pass | pass | pass |  |
| AC-PLAY-004.4 | pass | pass | pass | pass | pass |  |
| AC-PLAY-004.5 | pass | pass | pass | pass | pass |  |
| AC-PLAY-004.6 | pass | pass | pass | pass | pass |  |
| AC-PLAY-004.7 | pass | pass | pass | pass | pass |  |
| AC-PLAY-004.8 | pass | pass | pass | pass | pass |  |

### REQ-PLAY-005: Recent files

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PLAY-005.1 | pass | pass | pass | pass | pass |  |
| AC-PLAY-005.2 | pass | pass | pass | pass | pass |  |
| AC-PLAY-005.3 | pass | pass | pass | pass | pass |  |
| AC-PLAY-005.4 | pass | pass | pass | pass | pass |  |
| AC-PLAY-005.5 | pass | pass | pass | pass | pass |  |
| AC-PLAY-005.6 | pass | pass | pass | pass | pass |  |

### REQ-PLAY-006: Audio and subtitle tracks

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PLAY-006.1 | pass | pass | pass | pass | pass |  |
| AC-PLAY-006.2 | pass | pass | pass | pass | pass |  |
| AC-PLAY-006.3 | pass | pass | pass | pass | pass |  |
| AC-PLAY-006.4 | pass | pass | pass | pass | pass |  |
| AC-PLAY-006.5 | pass | pass | pass | pass | pass |  |
| AC-PLAY-006.6 | pass | pass | pass | pass | pass |  |
| AC-PLAY-006.7 | pass | pass | pass | pass | pass |  |
| AC-PLAY-006.8 | pass | pass | pass | pass | pass |  |
| AC-PLAY-006.9 | pass | pass | pass | pass | pass |  |
| AC-PLAY-006.10 | pass | pass | pass | pass | pass |  |

### REQ-PLAY-007: Volume and mute

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PLAY-007.1 | pass | pass | pass | pass | pass |  |
| AC-PLAY-007.2 | pass | pass | pass | pass | pass |  |
| AC-PLAY-007.3 | pass | pass | pass | pass | pass |  |
| AC-PLAY-007.4 | pass | pass | pass | pass | pass |  |

### REQ-PLAY-008: Playback errors

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PLAY-008.1 | pass | pass | pass | pass | pass |  |
| AC-PLAY-008.2 | pass | pass | pass | pass | pass |  |
| AC-PLAY-008.3 | pass | pass | pass | pass | pass |  |
| AC-PLAY-008.4 | pass | pass | pass | pass | pass |  |
| AC-PLAY-008.5 | pass | pass | pass | pass | pass |  |

### REQ-UI-001: Menu bar

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-UI-001.1 | pass | pass | pass | pass | pass |  |
| AC-UI-001.2 | pass | pass | pass | pass | pass |  |
| AC-UI-001.3 | pass | pass | pass | pass | pass |  |
| AC-UI-001.4 | pass | pass | pass | pass | pass |  |
| AC-UI-001.5 | pass | pass | pass | pass | pass |  |
| AC-UI-001.6 | pass | pass | pass | pass | pass |  |
| AC-UI-001.7 | pass | pass | pass | pass | pass |  |

### REQ-UI-002: Control bar

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-UI-002.1 | pass | pass | pass | pass | pass |  |
| AC-UI-002.2 | pass | pass | pass | pass | pass |  |
| AC-UI-002.3 | pass | pass | pass | pass | pass |  |
| AC-UI-002.4 | pass | pass | pass | pass | pass |  |
| AC-UI-002.5 | pass | pass | pass | pass | pass |  |
| AC-UI-002.6 | pass | pass | pass | pass | pass |  |
| AC-UI-002.7 | pass | pass | pass | pass | pass |  |
| AC-UI-002.8 | pass | pass | pass | pass | pass |  |
| AC-UI-002.9 | pass | pass | pass | pass | pass |  |

### REQ-UI-003: Keyboard and mouse

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-UI-003.1 | pass | pass | pass | pass | pass |  |
| AC-UI-003.2 | pass | pass | pass | pass | pass |  |
| AC-UI-003.3 | pass | pass | pass | pass | pass |  |
| AC-UI-003.4 | pass | pass | pass | pass | pass |  |
| AC-UI-003.5 | pass | pass | pass | pass | pass |  |
| AC-UI-003.6 | pass | pass | pass | pass | pass |  |
| AC-UI-003.7 | pass | pass | pass | pass | pass |  |
| AC-UI-003.8 | pass | pass | pass | pass | pass |  |
| AC-UI-003.9 | pass | pass | pass | pass | pass |  |

### REQ-UI-004: About window

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-UI-004.1 | pass | pass | pass | pass | pass |  |
| AC-UI-004.2 | pass | pass | pass | pass | pass |  |
| AC-UI-004.3 | pass | pass | pass | pass | pass |  |
| AC-UI-004.4 | pass | pass | pass | pass | pass |  |

### REQ-UI-005: Command line

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-UI-005.1 | pass | pass | pass | pass | pass |  |
| AC-UI-005.2 | pass | pass | pass | pass | pass |  |
| AC-UI-005.3 | pass | pass | pass | pass | pass |  |
| AC-UI-005.4 | pass | pass | pass | pass | pass |  |

### REQ-UI-006: Window title

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-UI-006.1 | pass | pass | pass | pass | pass |  |

### REQ-UI-007: Drag and drop

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-UI-007.1 | pass | pass | pass | pass | pass |  |
| AC-UI-007.2 | pass | pass | pass | pass | pass |  |
| AC-UI-007.3 | pass | pass | pass | pass | pass |  |
| AC-UI-007.6 | pass | pass | pass | pass | pass |  |
| AC-UI-007.4 | pass | pass | pass | pass | pass |  |
| AC-UI-007.5 | pass | pass | pass | pass | pass |  |

### REQ-PKG-001: Every package

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PKG-001.1 | pass | pass | pass | pass | pass |  |
| AC-PKG-001.2 | pass | pass | pass | pass | pass |  |
| AC-PKG-001.3 | pass | pass | pass | pass | pass |  |
| AC-PKG-001.4 | pass | pass | pass | pass | pass |  |
| AC-PKG-001.5 | pass | pass | pass | pass | pass |  |
| AC-PKG-001.6 | pass | pass | pass | pass | pass |  |

### REQ-PKG-002: NSIS installer

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PKG-002.1 | pass | n/a | n/a | n/a | n/a |  |
| AC-PKG-002.2 | pass | n/a | n/a | n/a | n/a |  |
| AC-PKG-002.3 | pass | n/a | n/a | n/a | n/a |  |
| AC-PKG-002.4 | pass | n/a | n/a | n/a | n/a |  |
| AC-PKG-002.5 | pass | n/a | n/a | n/a | n/a |  |

### REQ-PKG-003: MSIX package

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PKG-003.1 | n/a | pass | n/a | n/a | n/a |  |
| AC-PKG-003.2 | n/a | pass | n/a | n/a | n/a |  |
| AC-PKG-003.3 | n/a | pass | n/a | n/a | n/a |  |
| AC-PKG-003.4 | n/a | pass | n/a | n/a | n/a |  |
| AC-PKG-003.5 | n/a | pass | n/a | n/a | n/a |  |

### REQ-PKG-004: AppImage

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PKG-004.1 | n/a | n/a | pass | pass | n/a |  |
| AC-PKG-004.2 | n/a | n/a | pass | pass | n/a |  |
| AC-PKG-004.3 | n/a | n/a | pass | pass | n/a |  |
| AC-PKG-004.4 | n/a | n/a | pass | pass | n/a |  |
| AC-PKG-004.5 | n/a | n/a | pass | pass | n/a |  |
| AC-PKG-004.6 | n/a | n/a | pass | pass | n/a |  |
| AC-PKG-004.7 | n/a | n/a | pass | pass | n/a |  |
| AC-PKG-004.8 | n/a | n/a | pass | pass | n/a |  |

### REQ-PKG-005: Flatpak

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PKG-005.1 | n/a | n/a | n/a | n/a | pass |  |
| AC-PKG-005.2 | n/a | n/a | n/a | n/a | pass |  |
| AC-PKG-005.3 | n/a | n/a | n/a | n/a | pass |  |
| AC-PKG-005.4 | n/a | n/a | n/a | n/a | pass |  |
| AC-PKG-005.5 | n/a | n/a | n/a | n/a | pass |  |
| AC-PKG-005.6 | n/a | n/a | n/a | n/a | pass |  |

### REQ-PKG-006: Pinned libmpv

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-PKG-006.1 | pass | pass | pass | pass | pass |  |
| AC-PKG-006.2 | pass | pass | pass | pass | pass |  |
| AC-PKG-006.3 | pass | pass | pass | pass | pass |  |
| AC-PKG-006.4 | pass | pass | pass | pass | pass |  |
| AC-PKG-006.5 | pass | pass | pass | pass | pass |  |

### REQ-REL-001: PR checks

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-REL-001.1 | — | — | — | — | — | pass |
| AC-REL-001.2 | — | — | — | — | — | pass |
| AC-REL-001.3 | — | — | — | — | — | pass |
| AC-REL-001.4 | — | — | — | — | — | pass |

### REQ-REL-002: Release build

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-REL-002.1 | — | — | — | — | — | pass |
| AC-REL-002.2 | — | — | — | — | — | pass |
| AC-REL-002.3 | — | — | — | — | — | pass |
| AC-REL-002.4 | — | — | — | — | — | pass |

### REQ-REL-003: Preparing a release

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-REL-003.1 | — | — | — | — | — | pass |
| AC-REL-003.2 | — | — | — | — | — | pass |
| AC-REL-003.3 | — | — | — | — | — | pass |
| AC-REL-003.4 | — | — | — | — | — | pass |
| AC-REL-003.5 | — | — | — | — | — | pass |
| AC-REL-003.6 | — | — | — | — | — | pass |
| AC-REL-003.7 | — | — | — | — | — | pass |
| AC-REL-003.8 | — | — | — | — | — | pass |

### REQ-REL-004: Tagging a release

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-REL-004.1 | — | — | — | — | — | pass |
| AC-REL-004.2 | — | — | — | — | — | pass |
| AC-REL-004.3 | — | — | — | — | — | pass |
| AC-REL-004.4 | — | — | — | — | — | pass |
| AC-REL-004.5 | — | — | — | — | — | pass |

### REQ-REL-005: Version check

| AC | NSIS | MSIX | AppImage (Fedora) | AppImage (Ubuntu) | Flatpak | Note |
| -- | -- | -- | -- | -- | -- | -- |
| AC-REL-005.1 | — | — | — | — | — | pass |
| AC-REL-005.2 | — | — | — | — | — | pass |
| AC-REL-005.3 | — | — | — | — | — | pass |
| AC-REL-005.4 | — | — | — | — | — | pass |
