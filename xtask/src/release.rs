//! `cargo xtask release <part>`: the release tool's first step (REQ-REL-003).
//!
//! The decisions — the next version and whether the repository is ready — are
//! pure functions over [`Facts`], which `git::facts` collects.

use semver::Version;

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

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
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
