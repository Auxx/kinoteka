# Glossary

> Status: **Draft**

This glossary defines the terms used in the product's documentation, code and
UI. Where a word has more than one common meaning, the glossary picks one and
lists the words to avoid.

Terms are grouped by area. Within each group they are listed in a logical order
rather than alphabetically.

## CI and releases

**PR checks**
: The checks GitHub Actions runs on every pull request and every push to
`master`, on a Windows and a Linux runner: formatting, Clippy, the tests and
the version check. _Avoid_ CI checks, pipeline, build checks.

**Version check**
: The release tool's command that fails when the files carrying the version
(`Cargo.toml`, `Cargo.lock`, the package manifests) disagree. _Avoid_ version
lint, version validation.

**Release tool**
: The command the owner runs to start a release (`cargo xtask release
<part>`). It bumps the version and opens the release pull request; it never
pushes to `master`. _Avoid_ release script, bump script.

**Release pull request**
: The pull request the release tool opens from the branch `release/vX.Y.Z`,
containing only the version bump. Merging it tags the release. _Avoid_ bump
PR, version PR.

**Release build**
: The GitHub Actions workflow that runs for a `v*` tag: it checks the tag
against the version, builds the four packages and publishes the GitHub
release. _Avoid_ release pipeline, release job, deploy.

## Open questions

<!-- Terms that are not settled yet. Write "None at the moment." when empty. -->