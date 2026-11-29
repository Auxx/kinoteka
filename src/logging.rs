//! Kinoteka's logger: each line goes to `kinoteka.log` in the data folder and
//! to stderr (NF-1).

use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::{Mutex, Once};
use std::time::{Duration, Instant};

use log::{Level, LevelFilter, Log, Metadata, Record};

/// The log file's name in the data folder.
pub const LOG_FILE: &str = "kinoteka.log";

/// Installs the logger once: creates the data folder, truncates
/// `kinoteka.log` in it and logs there and to stderr. Debug lines only when
/// `KINOTEKA_DEBUG` is set. Later calls do nothing.
pub fn init(data_dir: &Path) {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        let level = if std::env::var_os("KINOTEKA_DEBUG").is_some() { LevelFilter::Debug } else { LevelFilter::Info };
        let logger = Logger::new(open_log_file(data_dir), level);
        if log::set_logger(Box::leak(Box::new(logger))).is_ok() {
            log::set_max_level(level);
        }
    });
}

/// One log line, without the newline: `[{seconds:>9.3}] {LEVEL:<5} {msg}`.
pub fn format_line(elapsed: Duration, level: Level, msg: &str) -> String {
    format!("[{:>9.3}] {level:<5} {msg}", elapsed.as_secs_f64())
}

/// Creates the data folder and opens `kinoteka.log` in it, truncated. On
/// failure warns on stderr and returns `None`, so Kinoteka logs to stderr only.
pub fn open_log_file(data_dir: &Path) -> Option<File> {
    let path = data_dir.join(LOG_FILE);
    match std::fs::create_dir_all(data_dir).and_then(|()| File::create(&path)) {
        Ok(f) => Some(f),
        Err(e) => {
            eprintln!("kinoteka: can't open the log file {}: {e}; logging to stderr only", path.display());
            None
        }
    }
}

/// Writes each record to stderr (prefixed `kinoteka: `) and to the log file.
/// Write errors are ignored: a closed terminal must not stop the player.
pub struct Logger {
    start: Instant,
    level: LevelFilter,
    // Locked: mpv's event thread may log too.
    out: Mutex<Outputs>,
}

struct Outputs {
    file: Option<File>,
    stderr: Box<dyn Write + Send>,
}

impl Logger {
    pub fn new(file: Option<File>, level: LevelFilter) -> Self {
        Self::with_stderr(file, level, Box::new(std::io::stderr()))
    }

    /// As `new`, with another writer in place of stderr.
    pub fn with_stderr(file: Option<File>, level: LevelFilter, stderr: Box<dyn Write + Send>) -> Self {
        Self { start: Instant::now(), level, out: Mutex::new(Outputs { file, stderr }) }
    }
}

impl Log for Logger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= self.level
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let line = format_line(self.start.elapsed(), record.level(), &record.args().to_string());
        let mut out = self.out.lock().unwrap_or_else(|e| e.into_inner());
        let _ = writeln!(out.stderr, "kinoteka: {line}");
        if let Some(f) = out.file.as_mut() {
            let _ = writeln!(f, "{line}");
        }
    }

    fn flush(&self) {
        let mut out = self.out.lock().unwrap_or_else(|e| e.into_inner());
        let _ = out.stderr.flush();
        if let Some(f) = out.file.as_mut() {
            let _ = f.flush();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use log::{Log, Record};

    fn log_to(logger: &Logger, level: Level, msg: &str) {
        logger.log(&Record::builder().level(level).args(format_args!("{msg}")).build());
    }

    fn logger_on_temp_file(level: LevelFilter) -> (Logger, tempfile::NamedTempFile) {
        let tmp = tempfile::NamedTempFile::new().unwrap();
        let file = tmp.reopen().unwrap();
        (Logger::new(Some(file), level), tmp)
    }

    fn lines(tmp: &tempfile::NamedTempFile) -> Vec<String> {
        std::fs::read_to_string(tmp.path()).unwrap().lines().map(str::to_owned).collect()
    }

    #[test]
    fn formats_a_line() {
        assert_eq!(
            format_line(Duration::from_millis(12), Level::Info, "mpv-version = mpv v0.42.0"),
            "[    0.012] INFO  mpv-version = mpv v0.42.0"
        );
    }

    #[test]
    fn writes_to_the_file() {
        let (logger, tmp) = logger_on_temp_file(LevelFilter::Info);
        log_to(&logger, Level::Info, "first");
        log_to(&logger, Level::Error, "second");
        let lines = lines(&tmp);
        assert_eq!(lines.len(), 2);
        assert!(lines[0].ends_with("] INFO  first"), "{lines:?}");
        assert!(lines[1].ends_with("] ERROR second"), "{lines:?}");
    }

    #[test]
    fn writes_non_ascii_lines() {
        let (logger, tmp) = logger_on_temp_file(LevelFilter::Info);
        log_to(&logger, Level::Info, r"data folder = C:\Users\Кино\AppData\Local\Kinoteka");
        assert!(lines(&tmp)[0].ends_with(r"data folder = C:\Users\Кино\AppData\Local\Kinoteka"));
    }

    #[test]
    fn drops_debug_at_info_level() {
        let (logger, tmp) = logger_on_temp_file(LevelFilter::Info);
        log_to(&logger, Level::Debug, "hidden");
        log_to(&logger, Level::Warn, "shown");
        let lines = lines(&tmp);
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(lines[0].ends_with("] WARN  shown"));
    }

    struct BrokenPipe;

    impl Write for BrokenPipe {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::ErrorKind::BrokenPipe.into())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Err(std::io::ErrorKind::BrokenPipe.into())
        }
    }

    #[test]
    fn a_broken_stderr_does_not_panic() {
        let tmp = tempfile::NamedTempFile::new().unwrap();
        let logger = Logger::with_stderr(Some(tmp.reopen().unwrap()), LevelFilter::Info, Box::new(BrokenPipe));
        log_to(&logger, Level::Info, "still logged");
        assert!(lines(&tmp)[0].ends_with("] INFO  still logged"));
    }

    #[test]
    fn falls_back_to_stderr_when_the_file_cannot_open() {
        let tmp = tempfile::NamedTempFile::new().unwrap();
        let data_dir = tmp.path().join("Kinoteka");
        assert!(open_log_file(&data_dir).is_none());
    }

    #[test]
    fn open_log_file_creates_the_folder_and_truncates() {
        let tmp = tempfile::tempdir().unwrap();
        let data_dir = tmp.path().join("a").join("Kinoteka");
        drop(open_log_file(&data_dir).unwrap());
        std::fs::write(data_dir.join(LOG_FILE), "old run\n").unwrap();
        drop(open_log_file(&data_dir).unwrap());
        assert_eq!(std::fs::read_to_string(data_dir.join(LOG_FILE)).unwrap(), "");
    }
}
