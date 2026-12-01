//! The files that carry Kinoteka's version (REQ-REL-005).
//!
//! `Cargo.toml` is the source of truth; every entry of [`CARRIERS`] must
//! carry the same version in its own form. The version check reads this list
//! and the release tool writes it, so a file added here is both bumped and
//! checked (AC-REL-005.3).

use std::fs;
use std::io;
use std::path::Path;

use regex::{Captures, Regex};
use semver::Version;
use time::Date;
use toml_edit::{DocumentMut, Formatted, Item, Value};

/// A file other than `Cargo.toml` that carries the version.
pub struct Carrier {
    /// The path from the repository root, with `/` separators.
    pub path: &'static str,
    /// The version the file carries, in the file's own form.
    pub read: fn(&str) -> Option<String>,
    /// The file with its version set to the given one; every other byte stays.
    pub write: fn(&str, &Version, Date) -> String,
}

/// Every file that carries the version, besides `Cargo.toml`.
pub const CARRIERS: &[Carrier] = &[
    Carrier { path: "Cargo.lock", read: read_lock, write: write_lock },
    Carrier { path: "packaging/windows/AppxManifest.xml", read: read_msix, write: write_msix },
    Carrier { path: "packaging/linux/org.hexmode.Kinoteka.metainfo.xml", read: read_metainfo, write: write_metainfo },
];

/// The root manifest, the source of truth.
pub const ROOT: &str = "Cargo.toml";

pub fn read_root(text: &str) -> Option<String> {
    let doc: DocumentMut = text.parse().ok()?;
    Some(doc.get("package")?.get("version")?.as_str()?.to_string())
}

#[cfg_attr(not(test), expect(dead_code, reason = "used by the release tool, plan 30"))]
pub fn write_root(text: &str, v: &Version) -> String {
    let Ok(mut doc) = text.parse::<DocumentMut>() else {
        return text.to_string();
    };
    if let Some(Item::Value(Value::String(old))) = doc.get_mut("package").and_then(|p| p.get_mut("version")) {
        let decor = old.decor().clone();
        let mut new = Formatted::new(v.to_string());
        *new.decor_mut() = decor;
        *old = new;
    }
    keep_line_endings(text, doc.to_string())
}

/// `new` with CRLF line endings if `old` had them: toml_edit writes LF, and a
/// Windows checkout has CRLF.
fn keep_line_endings(old: &str, new: String) -> String {
    if old.contains("\r\n") && !new.contains("\r\n") { new.replace('\n', "\r\n") } else { new }
}

/// The `kinoteka` entry's version in `Cargo.lock`.
fn read_lock(text: &str) -> Option<String> {
    let doc: DocumentMut = text.parse().ok()?;
    let packages = doc.get("package")?.as_array_of_tables()?;
    let kinoteka = packages.iter().find(|p| p.get("name").and_then(Item::as_str) == Some("kinoteka"))?;
    Some(kinoteka.get("version")?.as_str()?.to_string())
}

fn write_lock(text: &str, v: &Version, _date: Date) -> String {
    let Ok(mut doc) = text.parse::<DocumentMut>() else {
        return text.to_string();
    };
    let packages = doc.get_mut("package").and_then(Item::as_array_of_tables_mut);
    if let Some(packages) = packages {
        for p in packages.iter_mut() {
            if p.get("name").and_then(Item::as_str) == Some("kinoteka") {
                p["version"] = toml_edit::value(v.to_string());
            }
        }
    }
    keep_line_endings(text, doc.to_string())
}

/// `<Identity … Version="X.Y.Z.0" …>`: group 2 is the version.
fn msix_pattern() -> Regex {
    Regex::new(r#"(<Identity\b[^>]*?\sVersion=")([^"]*)(")"#).unwrap()
}

fn read_msix(text: &str) -> Option<String> {
    Some(msix_pattern().captures(text)?[2].to_string())
}

fn write_msix(text: &str, v: &Version, _date: Date) -> String {
    msix_pattern().replace(text, |c: &Captures| format!("{}{v}.0{}", &c[1], &c[3])).into_owned()
}

/// The first (newest) `<release version="…" …>`: group 2 is its indent,
/// group 3 the version.
fn metainfo_pattern() -> Regex {
    Regex::new(r#"(?m)^(([ \t]*)<release\s[^>]*?\bversion=")([^"]*)(")"#).unwrap()
}

fn read_metainfo(text: &str) -> Option<String> {
    Some(metainfo_pattern().captures(text)?[3].to_string())
}

/// Adds `<release version="X.Y.Z" date="…"/>` before the newest release, so
/// the history grows; unchanged if the newest release is already `v`.
fn write_metainfo(text: &str, v: &Version, date: Date) -> String {
    let Some(c) = metainfo_pattern().captures(text) else {
        return text.to_string();
    };
    if c[3] == v.to_string() {
        return text.to_string();
    }
    let at = c.get(0).unwrap().start();
    let indent = &c[2];
    let date = format!("{:04}-{:02}-{:02}", date.year(), u8::from(date.month()), date.day());
    format!("{}{indent}<release version=\"{v}\" date=\"{date}\"/>\n{}", &text[..at], &text[at..])
}

/// Checks every carrier against `Cargo.toml`: the version, or one line per
/// disagreeing file (`<file>: found <value>, expected <value>`).
pub fn check(root: &Path) -> Result<Version, Vec<String>> {
    let text = fs::read_to_string(root.join(ROOT)).map_err(|e| vec![format!("{ROOT}: cannot read: {e}")])?;
    let found = read_root(&text).ok_or_else(|| vec![format!("{ROOT}: found no version")])?;
    let v = Version::parse(&found).map_err(|e| vec![format!("{ROOT}: version {found} is not SemVer: {e}")])?;
    if !v.pre.is_empty() || !v.build.is_empty() {
        return Err(vec![format!(
            "{ROOT}: version {v} has a pre-release or build part; \
             the MSIX manifest takes plain X.Y.Z only"
        )]);
    }
    // Any date: it only shapes a release entry the read doesn't look at.
    let date = Date::from_calendar_date(2000, time::Month::January, 1).unwrap();
    let mut errors = Vec::new();
    for carrier in CARRIERS {
        let text = match fs::read_to_string(root.join(carrier.path)) {
            Ok(text) => text,
            Err(e) => {
                errors.push(format!("{}: cannot read: {e}", carrier.path));
                continue;
            }
        };
        // The expected value in the file's own form is what writing `v`
        // would leave there, so the check and the release tool can't drift.
        let expected = (carrier.read)(&(carrier.write)(&text, &v, date));
        let found = (carrier.read)(&text);
        match (found, expected) {
            (Some(f), Some(e)) if f == e => {}
            (found, Some(e)) => errors.push(format!(
                "{}: found {}, expected {e}",
                carrier.path,
                found.as_deref().unwrap_or("no version")
            )),
            (_, None) => {
                errors.push(format!("{}: found no version, expected {}", carrier.path, expected_form(carrier, &v)))
            }
        }
    }
    if errors.is_empty() { Ok(v) } else { Err(errors) }
}

/// A carrier's form of `v` when the file has no place to write it.
fn expected_form(carrier: &Carrier, v: &Version) -> String {
    if carrier.path.ends_with("AppxManifest.xml") { format!("{v}.0") } else { v.to_string() }
}

/// Writes `v` to `Cargo.toml` and every carrier (the release tool, plan 30).
#[cfg_attr(not(test), expect(dead_code, reason = "used by the release tool, plan 30"))]
pub fn write_all(root: &Path, v: &Version, date: Date) -> io::Result<()> {
    let path = root.join(ROOT);
    let text = fs::read_to_string(&path)?;
    fs::write(&path, write_root(&text, v))?;
    for carrier in CARRIERS {
        let path = root.join(carrier.path);
        let text = fs::read_to_string(&path)?;
        fs::write(&path, (carrier.write)(&text, v, date))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use time::Month;

    /// A temporary copy of the repository's real version carriers.
    fn copy_of_repo() -> tempfile::TempDir {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let dir = tempfile::tempdir().unwrap();
        for path in std::iter::once(ROOT).chain(CARRIERS.iter().map(|c| c.path)) {
            let to = dir.path().join(path);
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::copy(repo.join(path), to).unwrap();
        }
        dir
    }

    fn edit(dir: &Path, path: &str, from: &str, to: &str) {
        let file = dir.join(path);
        let text = fs::read_to_string(&file).unwrap();
        assert!(text.contains(from), "{path} has no {from:?}");
        fs::write(file, text.replacen(from, to, 1)).unwrap();
    }

    fn repo_version() -> String {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        read_root(&fs::read_to_string(repo.join(ROOT)).unwrap()).unwrap()
    }

    fn date() -> Date {
        Date::from_calendar_date(2027, Month::March, 4).unwrap()
    }

    const MSIX: &str = "packaging/windows/AppxManifest.xml";
    const METAINFO: &str = "packaging/linux/org.hexmode.Kinoteka.metainfo.xml";

    #[test]
    fn ac_rel_005_1_all_agree() {
        let dir = copy_of_repo();
        let v = check(dir.path()).unwrap();
        assert_eq!(v.to_string(), repo_version());
    }

    #[test]
    fn lock_mismatch_is_reported() {
        let dir = copy_of_repo();
        let v = repo_version();
        edit(dir.path(), ROOT, &format!("version = \"{v}\""), "version = \"9.8.7\"");
        let errors = check(dir.path()).unwrap_err();
        assert!(errors.contains(&format!("Cargo.lock: found {v}, expected 9.8.7")), "{errors:?}");
    }

    #[test]
    fn msix_mismatch_is_reported() {
        let dir = copy_of_repo();
        let v = repo_version();
        edit(dir.path(), MSIX, &format!("Version=\"{v}.0\""), "Version=\"3.2.1.0\"");
        assert_eq!(check(dir.path()).unwrap_err(), vec![format!("{MSIX}: found 3.2.1.0, expected {v}.0")]);
    }

    #[test]
    fn msix_fourth_part_must_be_zero() {
        let dir = copy_of_repo();
        let v = repo_version();
        edit(dir.path(), MSIX, &format!("Version=\"{v}.0\""), &format!("Version=\"{v}.1\""));
        assert_eq!(check(dir.path()).unwrap_err(), vec![format!("{MSIX}: found {v}.1, expected {v}.0")]);
    }

    #[test]
    fn metainfo_mismatch_is_reported() {
        let dir = copy_of_repo();
        let v = repo_version();
        edit(dir.path(), METAINFO, &format!("<release version=\"{v}\""), "<release version=\"0.0.9\"");
        assert_eq!(check(dir.path()).unwrap_err(), vec![format!("{METAINFO}: found 0.0.9, expected {v}")]);
    }

    #[test]
    fn a_carrier_without_a_version_is_reported() {
        let dir = copy_of_repo();
        let v = repo_version();
        edit(dir.path(), MSIX, &format!("Version=\"{v}.0\""), "");
        assert_eq!(check(dir.path()).unwrap_err(), vec![format!("{MSIX}: found no version, expected {v}.0")]);
    }

    #[test]
    fn only_the_newest_release_counts() {
        let dir = copy_of_repo();
        let v = repo_version();
        // An older, different release below the newest one doesn't matter.
        edit(
            dir.path(),
            METAINFO,
            &format!("<release version=\"{v}\""),
            &format!("<release version=\"{v}\" date=\"2026-12-01\"/>\n    <release version=\"0.0.1\""),
        );
        assert_eq!(check(dir.path()).unwrap().to_string(), v);
        // A newest release that disagrees does.
        edit(dir.path(), METAINFO, &format!("<release version=\"{v}\""), "<release version=\"5.0.0\"");
        assert_eq!(check(dir.path()).unwrap_err(), vec![format!("{METAINFO}: found 5.0.0, expected {v}")]);
    }

    #[test]
    fn pre_release_is_refused() {
        let dir = copy_of_repo();
        let rc = Version::parse("1.0.0-rc.1").unwrap();
        write_all(dir.path(), &Version::new(1, 0, 0), date()).unwrap();
        edit(dir.path(), ROOT, "version = \"1.0.0\"", &format!("version = \"{rc}\""));
        let errors = check(dir.path()).unwrap_err();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].starts_with("Cargo.toml: version 1.0.0-rc.1"), "{errors:?}");
        assert!(errors[0].contains("X.Y.Z"), "{errors:?}");
    }

    #[test]
    fn write_all_then_check_agrees() {
        let dir = copy_of_repo();
        write_all(dir.path(), &Version::new(1, 2, 3), date()).unwrap();
        assert_eq!(check(dir.path()).unwrap(), Version::new(1, 2, 3));
    }

    #[test]
    fn write_keeps_other_bytes() {
        let dir = copy_of_repo();
        let v = repo_version();
        let before = fs::read_to_string(dir.path().join(MSIX)).unwrap();
        write_all(dir.path(), &Version::new(1, 2, 3), date()).unwrap();
        let after = fs::read_to_string(dir.path().join(MSIX)).unwrap();
        assert_eq!(after, before.replacen(&format!("Version=\"{v}.0\""), "Version=\"1.2.3.0\"", 1));
        // The XML declaration's version is not the package's.
        assert!(after.starts_with("<?xml version=\"1.0\""));
    }

    #[test]
    fn write_adds_a_metainfo_release() {
        let dir = copy_of_repo();
        let v = repo_version();
        let before = fs::read_to_string(dir.path().join(METAINFO)).unwrap();
        let old = before.lines().find(|l| l.contains("<release ")).unwrap().to_string();
        write_all(dir.path(), &Version::new(1, 2, 3), date()).unwrap();
        let after = fs::read_to_string(dir.path().join(METAINFO)).unwrap();
        let releases: Vec<&str> = after.lines().filter(|l| l.contains("<release ")).collect();
        assert_eq!(releases, vec!["    <release version=\"1.2.3\" date=\"2027-03-04\"/>", old.as_str()]);
        assert!(old.contains(&format!("version=\"{v}\"")));
    }

    #[test]
    fn write_root_keeps_other_bytes() {
        let text = "[workspace]\nmembers = [\".\"]\n\n[package]\nname = \"k\" # n\nversion = \"0.1.0\" # v\n";
        assert_eq!(write_root(text, &Version::new(2, 0, 0)), text.replace("0.1.0", "2.0.0"));
    }

    #[test]
    fn write_lock_keeps_other_bytes() {
        let dir = copy_of_repo();
        let v = repo_version();
        let before = fs::read_to_string(dir.path().join("Cargo.lock")).unwrap();
        let after = write_lock(&before, &Version::new(1, 2, 3), date());
        // A Windows checkout has CRLF line endings; they stay.
        let nl = if before.contains("\r\n") { "\r\n" } else { "\n" };
        let entry = format!("name = \"kinoteka\"{nl}version = \"{v}\"");
        assert!(before.contains(&entry));
        assert_eq!(after, before.replacen(&entry, &format!("name = \"kinoteka\"{nl}version = \"1.2.3\""), 1));
    }

    #[test]
    fn write_keeps_crlf_line_endings() {
        let root = "[package]\r\nname = \"kinoteka\"\r\nversion = \"0.1.0\"\r\n";
        let lock = "version = 4\r\n\r\n[[package]]\r\nname = \"kinoteka\"\r\nversion = \"0.1.0\"\r\n";
        let v = Version::new(2, 0, 0);
        assert_eq!(write_root(root, &v), root.replace("0.1.0", "2.0.0"));
        assert_eq!(write_lock(lock, &v, date()), lock.replace("0.1.0", "2.0.0"));
    }
}
