//! `cargo xtask release <part>`: the release tool's first step (REQ-REL-003).
//!
//! The decisions — the next version and whether the repository is ready — are
//! pure functions over [`Facts`], which `git::facts` collects.

use std::fs;
use std::path::Path;
use std::process::Command;

use semver::Version;
use time::OffsetDateTime;

use crate::{git, version};

pub const USAGE: &str = "usage: cargo xtask release <major | minor | patch> [--no-pr]";

/// Which part of the version a release bumps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Major,
    Minor,
    Patch,
}

impl std::str::FromStr for Part {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "major" => Ok(Part::Major),
            "minor" => Ok(Part::Minor),
            "patch" => Ok(Part::Patch),
            _ => Err(format!("unknown part '{s}': expected major, minor or patch")),
        }
    }
}

/// The next version for `part`; pre-release and build metadata are dropped
/// (AC-REL-003.3).
pub fn bump(v: &Version, part: Part) -> Version {
    match part {
        Part::Major => Version::new(v.major + 1, 0, 0),
        Part::Minor => Version::new(v.major, v.minor + 1, 0),
        Part::Patch => Version::new(v.major, v.minor, v.patch + 1),
    }
}

/// The tag to create for the commit whose version is `current`, given its
/// first parent's version (`None` for a root commit) and whether the tag
/// already exists on `origin` (REQ-REL-004). A version that changed in either
/// direction is tagged; the release pull request's review is where a wrong
/// version is caught.
pub fn tag_needed(current: &Version, previous: Option<&Version>, tag_exists: bool) -> Option<String> {
    let previous = previous?;
    if previous == current || tag_exists {
        return None;
    }
    Some(git::names(current).0)
}

pub const TAG_USAGE: &str = "usage: cargo xtask release-tag [BASE-COMMIT]";

/// The revision to compare `HEAD` with, from `release-tag`'s optional
/// argument: `HEAD^1` without one, else the commit id `master` was at before
/// the push (GitHub's `before`). An all-zero id, GitHub's `before` for a push
/// that created the branch, means no previous version. Anything but a hex
/// commit id is refused, so the argument never reaches git as an option.
pub fn base_rev(arg: Option<&str>) -> Result<Option<String>, String> {
    let Some(arg) = arg else { return Ok(Some("HEAD^1".to_string())) };
    if !(7..=64).contains(&arg.len()) || !arg.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("'{arg}' is not a commit id\n{TAG_USAGE}"));
    }
    if arg.bytes().all(|b| b == b'0') {
        return Ok(None);
    }
    Ok(Some(arg.to_string()))
}

/// `cargo xtask release-tag [BASE-COMMIT]`: the tag `HEAD` needs, if any, in
/// `root`, comparing the version with `base` (see [`base_rev`]). Fails when
/// the version changed and the version carriers disagree.
pub fn tag_for_head(root: &Path, base: Option<&str>) -> Result<Option<String>, String> {
    let Some(base) = base_rev(base)? else { return Ok(None) };
    let parse = |text: &str, at: &str| -> Result<Version, String> {
        let v = version::read_root(text).ok_or_else(|| format!("{at}{}: found no version", version::ROOT))?;
        Version::parse(&v).map_err(|e| format!("{at}{}: {v} is not SemVer: {e}", version::ROOT))
    };
    let text = fs::read_to_string(root.join(version::ROOT)).map_err(|e| format!("{}: {e}", version::ROOT))?;
    let current = parse(&text, "")?;
    let previous = match git::file_at(root, &base, version::ROOT).map_err(|e| e.to_string())? {
        None => None,
        Some(text) => Some(parse(&text, &format!("{base}:"))?),
    };
    // Only a release needs the carriers to agree: an unrelated push to master
    // is not failed by them.
    if previous.as_ref().is_none_or(|p| *p == current) {
        return Ok(None);
    }
    version::check(root).map_err(|errors| {
        format!("the version carriers disagree; run `cargo xtask check-version`:\n{}", errors.join("\n"))
    })?;
    let tag_exists = git::remote_tag_exists(root, &git::names(&current).0).map_err(|e| e.to_string())?;
    Ok(tag_needed(&current, previous.as_ref(), tag_exists))
}

/// What the release tool needs to know about the repository before it changes
/// anything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    /// The current branch, empty when `HEAD` is detached.
    pub branch: String,
    /// Staged, unstaged or untracked changes exist.
    pub dirty: bool,
    /// The commit of `HEAD`.
    pub head: String,
    /// The commit of `origin/master` after a fetch.
    pub origin_master: String,
    /// `cargo xtask check-version` passes.
    pub versions_agree: bool,
    /// The next version's tag exists on `origin`.
    pub tag_exists: bool,
    /// The next version's release branch exists locally or on `origin`.
    pub branch_exists: bool,
}

/// `Ok` when a release may start, else the first failing check's message
/// (AC-REL-003.1).
pub fn preconditions(f: &Facts) -> Result<(), String> {
    if f.branch != "master" {
        let on = if f.branch.is_empty() { "a detached HEAD".to_string() } else { format!("branch '{}'", f.branch) };
        return Err(format!("not on master (on {on}): switch to master first"));
    }
    if f.dirty {
        return Err("the working tree is not clean (staged, unstaged or untracked changes): \
                    commit, stash or remove them first"
            .into());
    }
    if f.head != f.origin_master {
        return Err("local master is not identical to origin/master: pull or push first".into());
    }
    if !f.versions_agree {
        return Err("the version carriers disagree: run `cargo xtask check-version` and fix them first".into());
    }
    if f.tag_exists {
        return Err("the next version's tag already exists on origin".into());
    }
    if f.branch_exists {
        return Err("the next version's release branch already exists, locally or on origin".into());
    }
    Ok(())
}

/// Runs a release from `root`: bumps `part` on a new branch
/// `release/vX.Y.Z`, pushes it and opens the release pull request with `gh`.
/// The pull request's URL, or with `no_pr` the pushed branch. Nothing is
/// changed unless every precondition holds; nothing is ever pushed to
/// `master`, tagged or deleted.
pub fn run(root: &Path, part: Part, no_pr: bool) -> Result<String, String> {
    let text = fs::read_to_string(root.join(version::ROOT)).map_err(|e| format!("{}: {e}", version::ROOT))?;
    let current = version::read_root(&text).ok_or_else(|| format!("{}: found no version", version::ROOT))?;
    let current = Version::parse(&current).map_err(|e| format!("{}: {current} is not SemVer: {e}", version::ROOT))?;
    let next = bump(&current, part);
    let (tag, branch) = git::names(&next);

    let facts = git::facts(root, &next).map_err(|e| e.to_string())?;
    preconditions(&facts).map_err(|e| format!("cannot release {tag} (branch {branch}): {e}"))?;
    if !no_pr {
        gh(root, &["auth", "status"]).map_err(|e| format!("cannot release {tag}: gh is not signed in: {e}"))?;
    }

    let mut done = Progress { branch: branch.clone(), stage: Stage::Nothing, url: None };
    let fail = |done: &Progress, e: String| done.report(&e);
    git::git(root, &["switch", "--quiet", "-c", &branch]).map_err(|e| fail(&done, e.to_string()))?;
    done.stage = Stage::Branched;
    let today = OffsetDateTime::now_utc().date();
    version::write_all(root, &next, today).map_err(|e| fail(&done, format!("writing the version: {e}")))?;
    done.stage = Stage::Written;
    version::check(root)
        .map_err(|errors| fail(&done, format!("the version check failed after the bump:\n{}", errors.join("\n"))))?;
    let message = format!("Release {tag}");
    git::git(root, &["commit", "--quiet", "-am", &message]).map_err(|e| fail(&done, e.to_string()))?;
    done.stage = Stage::Committed;
    let files = git::git(root, &["diff", "--name-only", "HEAD~1", "HEAD"]).map_err(|e| fail(&done, e.to_string()))?;
    git::git(root, &["push", "--quiet", "-u", "origin", &branch]).map_err(|e| fail(&done, e.to_string()))?;
    done.stage = Stage::Pushed;

    let result = if no_pr {
        format!("pushed {branch}; no pull request opened (--no-pr)")
    } else {
        let body = pr_body(&tag, &files);
        let url =
            gh(root, &["pr", "create", "--base", "master", "--head", &branch, "--title", &message, "--body", &body])
                .map_err(|e| fail(&done, format!("gh pr create: {e}")))?;
        done.stage = Stage::Opened;
        done.url = Some(url.clone());
        url
    };
    git::git(root, &["switch", "--quiet", "master"]).map_err(|e| fail(&done, e.to_string()))?;
    Ok(result)
}

/// The release pull request's description.
fn pr_body(tag: &str, files: &str) -> String {
    let list: String = files.lines().map(|f| format!("- `{f}`\n")).collect();
    format!("Merging this pull request tags `{tag}` and starts the release build.\n\nFiles changed:\n\n{list}")
}

/// Runs `gh <args>` in `root`: its trimmed stdout, or its stderr as the error.
fn gh(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("gh").current_dir(root).args(args).output().map_err(|e| format!("cannot run gh: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// How far a release got, for the message when a later step fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Stage {
    Nothing,
    Branched,
    Written,
    Committed,
    Pushed,
    /// The pull request is open: the release is prepared.
    Opened,
}

struct Progress {
    branch: String,
    stage: Stage,
    /// The pull request's URL, once it is open.
    url: Option<String>,
}

impl Progress {
    /// The error, what was done, and the commands that undo it. The tool
    /// never runs them itself.
    fn report(&self, error: &str) -> String {
        let b = &self.branch;
        if self.stage == Stage::Opened {
            let url = self.url.as_deref().unwrap_or("(no URL)");
            return format!(
                "{error}\n\nThe release pull request is open: {url}\n\
                 Only switching back failed; switch to master yourself:\n  git switch master\n"
            );
        }
        let mut done = Vec::new();
        let mut undo = Vec::new();
        if self.stage >= Stage::Branched {
            done.push(format!("created the local branch {b}"));
        }
        if self.stage == Stage::Written {
            done.push("wrote the new version to the files (not committed)".to_string());
        }
        if self.stage >= Stage::Committed {
            done.push(format!("committed the new version on {b}"));
        }
        if self.stage >= Stage::Pushed {
            done.push(format!("pushed {b} to origin"));
        }
        if self.stage >= Stage::Branched {
            undo.push("git switch --discard-changes master".to_string());
            undo.push(format!("git branch -D {b}"));
        }
        if self.stage >= Stage::Pushed {
            undo.push(format!("git push origin --delete {b}"));
        }
        let mut out = error.to_string();
        if !done.is_empty() {
            out += "\n\nDone so far:\n";
            out += &done.iter().map(|d| format!("  - {d}\n")).collect::<String>();
            if self.stage == Stage::Pushed {
                out += "\nTo finish the release, open the pull request yourself:\n";
                out += &format!("  gh pr create --base master --head {b} --fill-first\n");
                out += "\nOr, to undo it:\n";
            } else {
                out += "\nTo undo it:\n";
            }
            out += &undo.iter().map(|u| format!("  {u}\n")).collect::<String>();
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    fn progress(stage: Stage) -> Progress {
        Progress { branch: "release/v0.2.0".into(), stage, url: None }
    }

    #[test]
    fn base_defaults_to_first_parent() {
        assert_eq!(base_rev(None), Ok(Some("HEAD^1".to_string())));
    }

    #[test]
    fn base_is_the_commit_before_the_push() {
        let sha = "9851e9392e21590dfc35854db8745c7b9c6dfbbc";
        assert_eq!(base_rev(Some(sha)), Ok(Some(sha.to_string())));
    }

    #[test]
    fn null_base_has_no_previous_version() {
        // GitHub's `before` for a push that created the branch.
        assert_eq!(base_rev(Some(&"0".repeat(40))), Ok(None));
    }

    #[test]
    fn base_must_be_a_commit_id() {
        for bad in ["", "-c", "--upload-pack=x", "HEAD", "master", "9851e93 x", "xyz"] {
            assert!(base_rev(Some(bad)).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn changed_version_needs_a_tag() {
        assert_eq!(tag_needed(&v("0.2.0"), Some(&v("0.1.0")), false), Some("v0.2.0".to_string()));
    }

    #[test]
    fn unchanged_version_needs_no_tag() {
        assert_eq!(tag_needed(&v("0.1.0"), Some(&v("0.1.0")), false), None);
    }

    #[test]
    fn existing_tag_needs_no_tag() {
        assert_eq!(tag_needed(&v("0.2.0"), Some(&v("0.1.0")), true), None);
    }

    #[test]
    fn no_parent_needs_no_tag() {
        assert_eq!(tag_needed(&v("0.1.0"), None, false), None);
    }

    #[test]
    fn lower_version_still_tags_if_new() {
        assert_eq!(tag_needed(&v("0.1.0"), Some(&v("0.2.0")), false), Some("v0.1.0".to_string()));
        assert_eq!(tag_needed(&v("0.1.0"), Some(&v("0.2.0")), true), None);
    }

    #[test]
    fn report_before_push_undoes_locally() {
        let out = progress(Stage::Written).report("boom");
        assert!(out.starts_with("boom"), "{out}");
        assert!(out.contains("not committed"), "{out}");
        assert!(out.contains("git switch --discard-changes master"), "{out}");
        assert!(out.contains("git branch -D release/v0.2.0"), "{out}");
        assert!(!out.contains("git push origin --delete"), "{out}");
        assert_eq!(progress(Stage::Nothing).report("boom"), "boom");
    }

    #[test]
    fn report_after_push_offers_retry() {
        let out = progress(Stage::Pushed).report("gh pr create: no default repository");
        // Opening the pull request by hand finishes the release…
        assert!(out.contains("gh pr create --base master --head release/v0.2.0 --fill-first"), "{out}");
        // …or everything can be undone.
        assert!(out.contains("git push origin --delete release/v0.2.0"), "{out}");
    }

    #[test]
    fn report_after_pr_keeps_it() {
        let p = Progress { url: Some("https://github.com/o/r/pull/7".into()), ..progress(Stage::Opened) };
        let out = p.report("git switch master: failed");
        assert!(out.contains("https://github.com/o/r/pull/7"), "{out}");
        assert!(out.contains("git switch master"), "{out}");
        assert!(!out.contains("--delete") && !out.contains("branch -D"), "{out}");
    }

    fn good() -> Facts {
        Facts {
            branch: "master".into(),
            dirty: false,
            head: "abc".into(),
            origin_master: "abc".into(),
            versions_agree: true,
            tag_exists: false,
            branch_exists: false,
        }
    }

    #[test]
    fn ac_rel_003_3_bump_major() {
        assert_eq!(bump(&v("1.4.2"), Part::Major), v("2.0.0"));
    }

    #[test]
    fn ac_rel_003_3_bump_minor() {
        assert_eq!(bump(&v("1.4.2"), Part::Minor), v("1.5.0"));
    }

    #[test]
    fn ac_rel_003_3_bump_patch() {
        assert_eq!(bump(&v("1.4.2"), Part::Patch), v("1.4.3"));
    }

    #[test]
    fn bump_drops_pre_release() {
        assert_eq!(bump(&v("1.4.2-rc.1+build.5"), Part::Patch), v("1.4.3"));
        assert_eq!(bump(&v("1.4.2-rc.1"), Part::Minor), v("1.5.0"));
    }

    #[test]
    fn ac_rel_003_2_part_parses() {
        assert_eq!("major".parse::<Part>(), Ok(Part::Major));
        assert_eq!("minor".parse::<Part>(), Ok(Part::Minor));
        assert_eq!("patch".parse::<Part>(), Ok(Part::Patch));
        for bad in ["", "Major", "PATCH", "1.2.3", "--no-pr", "pre"] {
            let err = bad.parse::<Part>().unwrap_err();
            assert!(err.contains("major, minor or patch"), "{bad:?}: {err}");
        }
    }

    #[test]
    fn all_good_passes() {
        assert_eq!(preconditions(&good()), Ok(()));
    }

    #[test]
    fn ac_rel_003_1_not_on_master() {
        let f = Facts { branch: "feature".into(), ..good() };
        assert!(preconditions(&f).unwrap_err().contains("master"));
        let detached = Facts { branch: String::new(), ..good() };
        assert!(preconditions(&detached).is_err());
    }

    #[test]
    fn untracked_files_are_dirty() {
        let f = Facts { dirty: true, ..good() };
        assert!(preconditions(&f).unwrap_err().contains("not clean"));
    }

    #[test]
    fn ac_rel_003_1_behind_origin() {
        let f = Facts { origin_master: "def".into(), ..good() };
        assert!(preconditions(&f).unwrap_err().contains("origin/master"));
    }

    #[test]
    fn versions_must_agree() {
        let f = Facts { versions_agree: false, ..good() };
        assert!(preconditions(&f).unwrap_err().contains("check-version"));
    }

    #[test]
    fn tag_or_branch_exists() {
        let tag = Facts { tag_exists: true, ..good() };
        assert!(preconditions(&tag).unwrap_err().contains("tag"));
        let branch = Facts { branch_exists: true, ..good() };
        assert!(preconditions(&branch).unwrap_err().contains("branch"));
    }

    #[test]
    fn checks_run_in_order() {
        // Everything wrong: the first check (the branch) is the one reported.
        let f = Facts {
            branch: "x".into(),
            dirty: true,
            head: "a".into(),
            origin_master: "b".into(),
            versions_agree: false,
            tag_exists: true,
            branch_exists: true,
        };
        assert!(preconditions(&f).unwrap_err().contains("not on master"));
        let f = Facts { branch: "master".into(), ..f };
        assert!(preconditions(&f).unwrap_err().contains("not clean"));
    }
}
