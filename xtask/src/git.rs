//! The thin git layer of the release tool: runs `git` with argument lists,
//! never through a shell, and collects the [`Facts`] the tool decides on.

use std::io;
use std::path::Path;
use std::process::Command;

use semver::Version;

use crate::release::Facts;
use crate::version;

/// Runs `git <args>` in `root`: its trimmed stdout, or an error carrying its
/// stderr.
pub fn git(root: &Path, args: &[&str]) -> io::Result<String> {
    let out = Command::new("git").current_dir(root).args(args).output()?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(io::Error::other(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim())))
    }
}

/// Whether `git <args>` succeeds; an error only if git can't be started.
fn git_ok(root: &Path, args: &[&str]) -> io::Result<bool> {
    Ok(Command::new("git").current_dir(root).args(args).output()?.status.success())
}

/// The release tag and branch names for `v`: `vX.Y.Z`, `release/vX.Y.Z`.
pub fn names(v: &Version) -> (String, String) {
    (format!("v{v}"), format!("release/v{v}"))
}

/// Fetches from `origin`, then collects the facts for releasing `next`.
pub fn facts(root: &Path, next: &Version) -> io::Result<Facts> {
    git(root, &["fetch", "--quiet", "origin"])?;
    let (tag, branch) = names(next);
    let current = git(root, &["symbolic-ref", "--quiet", "--short", "HEAD"]).unwrap_or_default();
    // Untracked files count as changes: `--porcelain` lists them by default.
    let dirty = !git(root, &["status", "--porcelain"])?.is_empty();
    let head = git(root, &["rev-parse", "HEAD"])?;
    let origin_master =
        git(root, &["rev-parse", "--verify", "--quiet", "refs/remotes/origin/master"]).unwrap_or_default();
    let tag_exists = remote_tag_exists(root, &tag)?;
    let branch_exists = git_ok(root, &["rev-parse", "--verify", "--quiet", &format!("refs/heads/{branch}")])?
        || !git(root, &["ls-remote", "--heads", "origin", &format!("refs/heads/{branch}")])?.is_empty();
    Ok(Facts {
        branch: current,
        dirty,
        head,
        origin_master,
        versions_agree: version::check(root).is_ok(),
        tag_exists,
        branch_exists,
    })
}

/// `path` as it was at the revision `rev`, or `None` when `rev` isn't a
/// commit here (a root commit's `HEAD^1`) or the file didn't exist there.
pub fn file_at(root: &Path, rev: &str, path: &str) -> io::Result<Option<String>> {
    if !git_ok(root, &["rev-parse", "--verify", "--quiet", &format!("{rev}^{{commit}}")])? {
        return Ok(None);
    }
    let spec = format!("{rev}:{path}");
    if !git_ok(root, &["cat-file", "-e", &spec])? {
        return Ok(None);
    }
    git(root, &["show", &spec]).map(Some)
}

/// Whether the tag exists on `origin`.
pub fn remote_tag_exists(root: &Path, tag: &str) -> io::Result<bool> {
    Ok(!git(root, &["ls-remote", "--tags", "origin", &format!("refs/tags/{tag}")])?.is_empty())
}
