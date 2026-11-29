# Non-functional requirements

> Status: **Draft**

This document records the non-functional requirements (NFRs) and architecture
drivers of the product: scale, performance, storage, backup, upgrades, secrets,
resilience, observability, security, browser support, accessibility and
localisation. Together with [decisions.md](decisions.md), it is the input for
the architecture.

Rules are numbered **NF-x.y** so that requirements and the architecture can cite
them. Rules marked _(My call.)_ were decided during writing and not explicitly
confirmed; they can be revisited cheaply.

## NF-1: Diagnostics

Kinoteka started from the Start menu or a desktop entry has no console to
read, and it shows no on-screen warnings for configuration problems, so its
log file is where a broken
`mpv.conf` or a broken package shows why. The MVP's risks ask for the libmpv
build, the hardware decoder in use and the colour tag to be logged.

- **NF-1.1** Kinoteka writes its log to `kinoteka.log` in the data folder
  (REQ-CONF-001) and to stderr. The file is replaced at each start, so it
  holds the current run only. Two instances running at once overwrite each
  other's log; that is accepted for the MVP. _(My call.)_ If the file can't
  be opened, Kinoteka still starts and logs to stderr only, with a warning
  there.
- **NF-1.2** At startup the log records the Kinoteka version, libmpv's
  `mpv-version` and `ffmpeg-version`, the configuration and data folders,
  and every ignored `mpv.conf` option with its line number (AC-CONF-004.4).
- **NF-1.3** When a file's video starts, the log records `hwdec-current`;
  on Linux also the colour tag sent to the compositor and whether the
  compositor accepted it.
- **NF-1.4** Each log line has the time since start and a level (debug,
  info, warning, error). Debug lines are written only when
  `KINOTEKA_DEBUG` is set. _(My call.)_

## Consequences for the architecture

- One logger for the whole app, through the `log` crate; after plan 04
  nothing prints with `eprintln!` (NF-1.1).

## Open questions

None at the moment.
