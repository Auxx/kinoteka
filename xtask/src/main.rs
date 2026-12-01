//! Kinoteka's development and release commands: `cargo xtask <command>`.

use xtask::{pins, release, run, version};

use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: cargo xtask <check-version | check-pins | release <major | minor | patch> [--no-pr] | release-tag [BASE-COMMIT] | run [OPTIONS] [FILE]>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("check-version") if args.len() == 1 => check_version(),
        Some("check-pins") if args.len() == 1 => check_pins(),
        Some("release") => release(&args[1..]),
        Some("release-tag") if args.len() <= 2 => release_tag(args.get(1).map(String::as_str)),
        Some("run") => run(&args[1..]),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// The repository root: the parent of this package's folder.
fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask lives in the repository").to_path_buf()
}

fn check_version() -> ExitCode {
    match version::check(&repo_root()) {
        Ok(v) => {
            println!("version {v}: {} files agree", version::CARRIERS.len());
            ExitCode::SUCCESS
        }
        Err(errors) => {
            for e in errors {
                eprintln!("{e}");
            }
            ExitCode::FAILURE
        }
    }
}

fn check_pins() -> ExitCode {
    match pins::check(&repo_root()) {
        Ok(n) => {
            println!("{}: the {n} sources of {} agree", pins::MANIFEST, pins::PINS);
            ExitCode::SUCCESS
        }
        Err(errors) => {
            for e in errors {
                eprintln!("{e}");
            }
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> ExitCode {
    let parsed = match run::parse_args(args) {
        Ok(a) if a.file.as_ref().is_some_and(|f| !f.exists()) => {
            let file = a.file.unwrap();
            eprintln!("no such file: {}\n{}", file.display(), run::USAGE);
            return ExitCode::from(2);
        }
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}\n{}", run::USAGE);
            return ExitCode::from(2);
        }
    };
    match run::run(&repo_root(), parsed) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// Prints the tag `HEAD` needs, or nothing (REQ-REL-004).
fn release_tag(base: Option<&str>) -> ExitCode {
    match release::tag_for_head(&repo_root(), base) {
        Ok(tag) => {
            if let Some(tag) = tag {
                println!("{tag}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn release(args: &[String]) -> ExitCode {
    let mut part = None;
    let mut no_pr = false;
    for arg in args {
        if arg == "--no-pr" {
            no_pr = true;
        } else if part.is_none() && !arg.starts_with('-') {
            match arg.parse::<release::Part>() {
                Ok(p) => part = Some(p),
                Err(e) => {
                    eprintln!("{e}\n{}", release::USAGE);
                    return ExitCode::from(2);
                }
            }
        } else {
            eprintln!("unexpected argument: {arg}\n{}", release::USAGE);
            return ExitCode::from(2);
        }
    }
    let Some(part) = part else {
        eprintln!("{}", release::USAGE);
        return ExitCode::from(2);
    };
    match release::run(&repo_root(), part, no_pr) {
        Ok(out) => {
            println!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
