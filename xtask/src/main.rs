//! Kinoteka's development and release commands: `cargo xtask <command>`.

mod pins;
#[cfg_attr(not(test), expect(dead_code, reason = "the subcommand comes in the next commit"))]
mod release;
mod run;
mod version;

use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: cargo xtask <check-version | check-pins | run [OPTIONS] [FILE]>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("check-version") if args.len() == 1 => check_version(),
        Some("check-pins") if args.len() == 1 => check_pins(),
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
