//! Command-line options.

use std::sync::OnceLock;

/// Which controls to show in full screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FsControls {
    /// Qt hot-strip overlay window.
    #[default]
    Qt,
    /// mpv's built-in on-screen controller.
    Osc,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CliOptions {
    pub fs_controls: FsControls,
    /// Index into the list of screens to open the window on.
    pub screen: Option<usize>,
    /// File to open on start.
    pub file: Option<String>,
}

/// Parses process arguments; the first item is the executable and is skipped.
pub fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<CliOptions, String> {
    let mut o = CliOptions::default();
    for arg in args.into_iter().skip(1) {
        if let Some(v) = arg.strip_prefix("--fs-controls=") {
            o.fs_controls = match v {
                "qt" => FsControls::Qt,
                "osc" => FsControls::Osc,
                _ => return Err(format!("invalid --fs-controls value '{v}' (expected qt or osc)")),
            };
        } else if let Some(v) = arg.strip_prefix("--screen=") {
            o.screen = Some(v.parse().map_err(|_| format!("invalid --screen value '{v}'"))?);
        } else if arg.starts_with("--") {
            return Err(format!("unknown option '{arg}'"));
        } else if o.file.is_none() {
            o.file = Some(arg);
        } else {
            return Err(format!("unexpected extra argument '{arg}'"));
        }
    }
    Ok(o)
}

static OPTIONS: OnceLock<CliOptions> = OnceLock::new();

/// Stores the options for the rest of the process. Later calls are ignored.
pub fn set_options(o: CliOptions) {
    let _ = OPTIONS.set(o);
}

/// The options given to `set_options`, or defaults if it was never called.
pub fn options() -> &'static CliOptions {
    OPTIONS.get_or_init(CliOptions::default)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<CliOptions, String> {
        parse_args(args.iter().map(|s| s.to_string()))
    }

    #[test]
    fn defaults() {
        let o = parse(&["kinoteka"]).unwrap();
        assert_eq!(o.fs_controls, FsControls::Qt);
        assert_eq!(o.screen, None);
        assert_eq!(o.file, None);
    }

    #[test]
    fn fs_controls_osc() {
        assert_eq!(parse(&["kinoteka", "--fs-controls=osc"]).unwrap().fs_controls, FsControls::Osc);
        assert_eq!(parse(&["kinoteka", "--fs-controls=qt"]).unwrap().fs_controls, FsControls::Qt);
        assert!(parse(&["kinoteka", "--fs-controls=x"]).is_err());
    }

    #[test]
    fn screen_index() {
        assert_eq!(parse(&["kinoteka", "--screen=1"]).unwrap().screen, Some(1));
        assert!(parse(&["kinoteka", "--screen=a"]).is_err());
    }

    #[test]
    fn positional_file() {
        let o = parse(&["kinoteka", r"C:\v\a b.mkv"]).unwrap();
        assert_eq!(o.file.as_deref(), Some(r"C:\v\a b.mkv"));
    }

    #[test]
    fn unknown_flag() {
        assert!(parse(&["kinoteka", "--bogus"]).is_err());
    }
}
