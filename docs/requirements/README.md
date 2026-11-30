# Requirements

> Status: **Draft**

The requirement files in this folder are the source of truth for the
product's behaviour: where a requirement and any other document disagree, the
requirement wins. Each file belongs to one area. Requirements are numbered
`REQ-<AREA>-NNN` and their acceptance criteria `AC-<AREA>-NNN.N`,
so that plans, tests and pull requests can cite them; a test that proves a
criterion starts its name with the criterion's ID (`ac_rel_002_1_...`). Points
that the [MVP](../product/mvp.md) marks _(My call.)_ keep that mark here: they
were not confirmed separately and can be revisited cheaply.

| File                                 | Area            | IDs        |
| ------------------------------------ | --------------- | ---------- |
| [configuration.md](configuration.md) | Configuration   | `REQ-CONF` |
| [main-window.md](main-window.md)     | Main window     | `REQ-UI`   |
| [packages.md](packages.md)           | Packages        | `REQ-PKG`  |
| [playback.md](playback.md)           | Playback        | `REQ-PLAY` |
| [releases.md](releases.md)           | CI and releases | `REQ-REL`  |
