//! `cargo xtask release` end to end, against a temporary repository whose
//! `origin` is a bare repository in the same temporary folder (REQ-REL-003).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use semver::Version;
use time::{Date, Month};
use xtask::release::{self, Part};
use xtask::version;

/// Runs git in `dir` and returns its trimmed stdout; panics if it fails.
fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git").current_dir(dir).args(args).output().unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

/// A temporary folder with `origin.git` (bare) and `work`, a clone whose
/// `master` has one commit: the real carrier files at version 0.1.0.
struct Repo {
    _dir: tempfile::TempDir,
    origin: PathBuf,
    work: PathBuf,
}

impl Repo {
    fn new() -> Repo {
        let dir = tempfile::tempdir().unwrap();
        let origin = dir.path().join("origin.git");
        let work = dir.path().join("work");
        fs::create_dir_all(&origin).unwrap();
        fs::create_dir_all(&work).unwrap();
        git(&origin, &["init", "--quiet", "--bare", "--initial-branch=master"]);
        git(&work, &["init", "--quiet", "--initial-branch=master"]);
        configure(&work);
        git(&work, &["remote", "add", "origin", origin.to_str().unwrap()]);

        let real = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        for path in std::iter::once(version::ROOT).chain(version::CARRIERS.iter().map(|c| c.path)) {
            let to = work.join(path);
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::copy(real.join(path), to).unwrap();
        }
        version::write_all(&work, &Version::new(0, 1, 0), Date::from_calendar_date(2026, Month::January, 1).unwrap())
            .unwrap();
        git(&work, &["add", "--all"]);
        git(&work, &["commit", "--quiet", "-m", "Initial"]);
        git(&work, &["push", "--quiet", "-u", "origin", "master"]);
        Repo { _dir: dir, origin, work }
    }

    fn origin_ref(&self, name: &str) -> Option<String> {
        let out = git(&self.origin, &["for-each-ref", "--format=%(objectname)", name]);
        if out.is_empty() { None } else { Some(out) }
    }

    fn commit(&self, dir: &Path, message: &str) {
        git(dir, &["commit", "--quiet", "--allow-empty", "-m", message]);
    }
}

/// Identity and signing set in the repository, so the user's global git
/// configuration doesn't change what the tests do.
fn configure(dir: &Path) {
    for (key, value) in [
        ("user.name", "Test"),
        ("user.email", "test@example.invalid"),
        ("commit.gpgsign", "false"),
        ("tag.gpgsign", "false"),
        ("push.gpgsign", "false"),
    ] {
        git(dir, &["config", key, value]);
    }
}

#[test]
fn ac_rel_003_5_bumps_and_pushes_a_branch() {
    let repo = Repo::new();
    let master_before = repo.origin_ref("refs/heads/master").unwrap();

    let out = release::run(&repo.work, Part::Minor, true).unwrap();
    assert!(out.contains("release/v0.2.0"), "{out}");

    // The release branch is on origin, one commit "Release v0.2.0" ahead of master.
    let branch = repo.origin_ref("refs/heads/release/v0.2.0").expect("release branch pushed");
    assert_eq!(git(&repo.origin, &["log", "--format=%s", &format!("master..{branch}")]), "Release v0.2.0");
    // AC-REL-003.6: master is unchanged on origin and no tag exists.
    assert_eq!(repo.origin_ref("refs/heads/master").unwrap(), master_before);
    assert_eq!(git(&repo.origin, &["tag"]), "");
    // Local is back on an unchanged master with a clean tree.
    assert_eq!(git(&repo.work, &["symbolic-ref", "--short", "HEAD"]), "master");
    assert_eq!(git(&repo.work, &["rev-parse", "HEAD"]), master_before);
    assert_eq!(git(&repo.work, &["status", "--porcelain"]), "");
    // AC-REL-003.4: every carrier is at 0.2.0 on the release branch.
    git(&repo.work, &["switch", "--quiet", "release/v0.2.0"]);
    assert_eq!(version::check(&repo.work).unwrap(), Version::new(0, 2, 0));
}

/// Nothing changed locally or on origin by a refused run.
fn assert_untouched(repo: &Repo, head: &str) {
    assert_eq!(repo.origin_ref("refs/heads/release/v0.2.0"), None);
    assert_eq!(git(&repo.work, &["branch", "--list", "release/*"]), "");
    assert_eq!(git(&repo.work, &["rev-parse", "HEAD"]), head);
    assert_eq!(git(&repo.work, &["symbolic-ref", "--short", "HEAD"]), "master");
    assert_eq!(version::check(&repo.work).unwrap(), Version::new(0, 1, 0));
}

#[test]
fn ac_rel_003_1_stale_master_is_refused() {
    // Local master ahead of origin.
    let repo = Repo::new();
    repo.commit(&repo.work, "Local only");
    let head = git(&repo.work, &["rev-parse", "HEAD"]);
    let err = release::run(&repo.work, Part::Minor, true).unwrap_err();
    assert!(err.contains("origin/master"), "{err}");
    assert_untouched(&repo, &head);

    // Local master behind origin: a commit pushed from elsewhere.
    let repo = Repo::new();
    repo.commit(&repo.work, "Pushed from elsewhere");
    git(&repo.work, &["push", "--quiet", "origin", "master"]);
    git(&repo.work, &["reset", "--quiet", "--hard", "HEAD~1"]);
    let head = git(&repo.work, &["rev-parse", "HEAD"]);
    let err = release::run(&repo.work, Part::Minor, true).unwrap_err();
    assert!(err.contains("origin/master"), "{err}");
    assert_untouched(&repo, &head);
}

#[test]
fn existing_tag_is_refused() {
    let repo = Repo::new();
    git(&repo.work, &["tag", "v0.2.0"]);
    git(&repo.work, &["push", "--quiet", "origin", "v0.2.0"]);
    git(&repo.work, &["tag", "--delete", "v0.2.0"]);
    let head = git(&repo.work, &["rev-parse", "HEAD"]);
    let err = release::run(&repo.work, Part::Minor, true).unwrap_err();
    assert!(err.contains("v0.2.0") && err.contains("tag"), "{err}");
    assert_untouched(&repo, &head);
}

#[test]
fn existing_release_branch_is_refused() {
    let repo = Repo::new();
    git(&repo.work, &["push", "--quiet", "origin", "master:refs/heads/release/v1.0.0"]);
    let head = git(&repo.work, &["rev-parse", "HEAD"]);
    let err = release::run(&repo.work, Part::Major, true).unwrap_err();
    assert!(err.contains("release/v1.0.0"), "{err}");
    assert_eq!(git(&repo.work, &["rev-parse", "HEAD"]), head);
}

#[test]
fn dirty_tree_is_refused() {
    let repo = Repo::new();
    fs::write(repo.work.join("notes.txt"), "untracked").unwrap();
    let head = git(&repo.work, &["rev-parse", "HEAD"]);
    let err = release::run(&repo.work, Part::Minor, true).unwrap_err();
    assert!(err.contains("not clean"), "{err}");
    assert_untouched(&repo, &head);
}

#[test]
fn not_on_master_is_refused() {
    let repo = Repo::new();
    git(&repo.work, &["switch", "--quiet", "-c", "feature"]);
    let err = release::run(&repo.work, Part::Patch, true).unwrap_err();
    assert!(err.contains("not on master"), "{err}");
    assert_eq!(repo.origin_ref("refs/heads/release/v0.1.1"), None);
}
