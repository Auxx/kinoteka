---
name: linux-dev
description: How to build, test, run and screenshot Kinoteka on Linux, either in a native Linux session or from a Windows session through a Linux distribution in WSL. Use before running any Linux build, Linux test or Linux hand check of a plan, and whenever a Windows session needs to check Linux-only code (the C++ under cpp/ that only Linux compiles, Wayland behaviour).
---

# Linux development: native and through WSL

Kinoteka's Linux build is Wayland only and is checked by hand on KDE Plasma.
A session works on it in one of three ways. Find out which applies before
the first Linux command: your memory may record the machine's setup;
otherwise look (`uname`, `wsl.exe -l -v`) and ask the owner what is
installed.

| Where the session runs | Linux build and tests | Running the app |
|---|---|---|
| A Linux machine with KDE Plasma (Wayland) | in the session's own shell | `scripts/run.sh` or `cargo xtask run` |
| Windows, with a Linux distribution in WSL that runs a KDE Plasma Wayland session | in the distribution, through `wsl.exe` | the binary directly, on the distribution's KWin |
| Windows, no usable WSL | the Linux job of the PR checks only | the owner runs it |

The prerequisites are the README's "Linux (Fedora, KDE Plasma on Wayland)"
section. The PR checks' Linux job is still the check that counts: it builds
against the pinned libraries (`third_party/linux-deps.toml`), while a local
build uses the system Qt and libmpv unless `KINOTEKA_DEPS` is set.

## Native Linux

- Build, test and the PR checks as the README says; `scripts/run.sh [FILE]`
  or `cargo xtask run [FILE]` to run.
- Both refuse to start without the KWin development rule
  (`scripts/kwin-rule.sh status`). Don't install the rule yourself: it
  changes the owner's KWin settings. If it is missing, ask, or run the
  binary directly as in the WSL section.

## Windows with WSL

**Commands.** Run every Linux command through bash, never through the
distribution's default shell, which may be fish or zsh and won't parse bash:

```powershell
wsl.exe -d <distro> --exec bash -lc 'cd ~/<checkout> && export PATH=$HOME/.cargo/bin:$PATH && cargo test --workspace'
```

`--exec` skips the default shell (`wsl.exe -d <distro> -- …` goes through it).
A login bash may not have `~/.cargo/bin` on `PATH`, so add it. Builds take
minutes: run long ones in the background and write their output to a file
in the distribution's `/tmp`.

**The checkout.** Build from a checkout on the distribution's own filesystem,
never from `/mnt/c/…`, which is slow and has Windows line endings. That
checkout has a git remote named `windows` pointing at the Windows checkout
(`/mnt/c/<path>`), so a branch moves across without GitHub:

```sh
git fetch windows && git checkout -B <branch> windows/<branch>
```

Edit and commit on Windows; in WSL only fetch, build, test and run. Never
commit or push from the WSL checkout. If the remote is missing, add it with
`git remote add windows /mnt/c/<path>`.

**The display.** WSL may expose more than one Wayland socket in
`$XDG_RUNTIME_DIR`. The KDE session is the one KWin serves: `pgrep -a
kwin_wayland` shows it as `--socket wayland-N`. Set `WAYLAND_DISPLAY` to
that socket for everything that opens a window.

**Running the app.** `scripts/run.sh` and `cargo xtask run` need the KWin
rule (see above); run the binary instead:

```sh
export QMAKE=qmake6 WAYLAND_DISPLAY=wayland-N QT_FORCE_STDERR_LOGGING=1
export KINOTEKA_CONFIG_DIR=$(mktemp -d) KINOTEKA_DATA_DIR=$(mktemp -d)
cargo build && target/debug/kinoteka --quit-after=10 <video> > /tmp/kinoteka-run.log 2>&1
```

The two temporary folders keep the owner's own `mpv.conf`, Recent files and
saved positions out of it; drop them only to reproduce something that needs
the owner's state. Always pass `--quit-after`, so nothing is left running.

**Screenshots.** While the app runs, take one from a second command started
a few seconds after it, then copy it to Windows to look at it:

```sh
(sleep 7; spectacle -b -n -f -o /tmp/kinoteka-shot.png) & target/debug/kinoteka --quit-after=10 <video>; wait
```

```powershell
Copy-Item "\\wsl.localhost\<distro>\tmp\kinoteka-shot.png" "<scratchpad>\shot.png"
```

`-f` is the whole screen; `-a` the active window.

## What a session can't check

- **Input.** A session can't move the mouse or type in the Linux desktop.
  Hover (the full-screen controls fading in, tooltips), clicks, drags and
  shortcuts stay with the owner, unless a test drives them.
- **HDR and picture quality.** A desktop in WSL may not have HDR; the owner
  checks HDR on a real Linux machine.
- **Packages.** Flatpak may not work in WSL; the AppImage and the Flatpak
  are checked from the release build's packages.

Say in the plan's hand-check step, and in the pull request, which checks
ran where, and which are left for the owner.
