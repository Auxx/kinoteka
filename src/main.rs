// A release build is a GUI program on Windows: no console window; the log
// file (NF-1) replaces it.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use kinoteka::conf::{defaults, gpu};
use kinoteka::{app_dirs, cli, logging, package};

const MAIN_QML: &str = "qrc:/qt/qml/com/kinoteka/app/qml/Main.qml";

fn main() {
    logging::init(&app_dirs::data_dir());
    // First, so they are in the log even if mpv won't start (NF-1.2).
    log::info!("kinoteka-version = {}", kinoteka::app_version());
    log::info!("configuration folder = {}", app_dirs::config_dir().display());
    log::info!("data folder = {}", app_dirs::data_dir().display());
    if let (Some(family), Some(private)) = (package::family_name(), package::current_private_folders()) {
        log::info!("package = {family}");
        log::info!("private configuration folder = {}", private.config.display());
        log::info!("private data folder = {}", private.data.display());
    }
    match cli::parse_args(std::env::args_os()) {
        Ok(o) => cli::set_options(o),
        Err(e) => {
            log::error!("{e}");
            log::error!("usage: kinoteka [--screen=N] [--fullscreen] [--quit-after=SECONDS] [FILE]");
            log::logger().flush();
            std::process::exit(2);
        }
    }
    ensure_mpv_conf();
    std::process::exit(run());
}

/// Creates the default `mpv.conf` if there is none; Kinoteka starts anyway
/// if that fails (AC-CONF-002.5).
fn ensure_mpv_conf() {
    let dir = app_dirs::config_dir();
    let path = dir.join(defaults::MPV_CONF);
    let mut hwdec = "";
    let detect = || {
        let gpu = gpu::detect();
        hwdec = defaults::default_hwdec(gpu);
        gpu
    };
    match defaults::ensure_mpv_conf(&dir, detect) {
        Ok(true) => log::info!("created {} (hwdec={hwdec})", path.display()),
        Ok(false) => {}
        Err(e) => log::error!("can't create {}: {e}", path.display()),
    }
}

#[cfg(windows)]
fn run() -> i32 {
    use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QUrl};

    let mut app = QGuiApplication::new();
    if let Some(app) = app.as_mut() {
        app.set_application_name(&cxx_qt_lib::QString::from("Kinoteka"));
    }
    kinoteka::bridge::app::set_quick_style();
    let mut engine = QQmlApplicationEngine::new();
    if let Some(mut engine) = engine.as_mut() {
        kinoteka::bridge::app::ffi::kinoteka_add_icon_provider(engine.as_mut());
        kinoteka::bridge::app::ffi::kinoteka_fix_popup_background(engine.as_mut());
        engine.load(&QUrl::from(MAIN_QML));
    }
    // Without a window the event loop would run hidden and forever: the
    // release build has no console to show Qt's error.
    if !engine.as_ref().is_some_and(kinoteka::bridge::app::ffi::kinoteka_engine_loaded) {
        log::error!("the main window failed to load ({MAIN_QML}); a debug build prints Qt's messages");
        return 1;
    }
    let code = app.as_mut().map_or(1, |app| app.exec());
    drop(engine);
    code
}

#[cfg(target_os = "linux")]
fn run() -> i32 {
    use std::os::unix::process::CommandExt;

    use cxx_qt_lib::QString;
    use kinoteka::bridge::{
        app::{fallback_style, quick_style},
        linux_app::ffi::kinoteka_exec,
    };

    /// `kinoteka_exec`'s result when the QML fails to load
    /// (`KINOTEKA_LOAD_FAILED` in `cpp/app.h`).
    const LOAD_FAILED: i32 = 3;

    let style = quick_style();
    log::info!("Qt Quick style = {style}");
    let code = kinoteka_exec(&QString::from(MAIN_QML), &QString::from(&style));
    if code != LOAD_FAILED {
        return code;
    }
    // A style Kinoteka picked itself (org.kde.union, D-1.3) that can't be
    // loaded mustn't stop it from starting. Qt fixes the style for the whole
    // process, so start again with the default one, set in the environment:
    // that run has no fallback.
    let fallback = fallback_style(&style);
    if fallback.is_empty() {
        return 1;
    }
    log::warn!("the main window failed to load with the {style} style; starting again with {fallback}");
    let err = std::process::Command::new(std::env::current_exe().unwrap_or_else(|_| "kinoteka".into()))
        .args(std::env::args_os().skip(1))
        .env("QT_QUICK_CONTROLS_STYLE", &fallback)
        .exec();
    log::error!("can't start again: {err}");
    1
}
