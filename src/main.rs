use kinoteka::{app_dirs, cli, logging};

const MAIN_QML: &str = "qrc:/qt/qml/com/kinoteka/app/qml/Main.qml";

fn main() {
    logging::init(&app_dirs::data_dir());
    match cli::parse_args(std::env::args()) {
        Ok(o) => cli::set_options(o),
        Err(e) => {
            log::error!("{e}");
            log::error!("usage: kinoteka [--screen=N] [--fullscreen] [--quit-after=SECONDS] [FILE]");
            log::logger().flush();
            std::process::exit(2);
        }
    }
    std::process::exit(run());
}

#[cfg(windows)]
fn run() -> i32 {
    use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QUrl};

    let mut app = QGuiApplication::new();
    kinoteka::bridge::app::set_quick_style();
    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from(MAIN_QML));
    }
    let code = app.as_mut().map_or(1, |app| app.exec());
    drop(engine);
    code
}

#[cfg(target_os = "linux")]
fn run() -> i32 {
    use cxx_qt_lib::QString;
    use kinoteka::bridge::{app::quick_style, linux_app::ffi::kinoteka_exec};

    kinoteka_exec(&QString::from(MAIN_QML), &QString::from(&quick_style()))
}
