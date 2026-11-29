use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QUrl};

use kinoteka::cli;

fn main() {
    match cli::parse_args(std::env::args()) {
        Ok(o) => cli::set_options(o),
        Err(e) => {
            eprintln!("kinoteka: {e}");
            eprintln!("usage: kinoteka [--fs-controls=qt|osc] [--screen=N] [FILE]");
            std::process::exit(2);
        }
    }

    let mut app = QGuiApplication::new();
    kinoteka::bridge::app::set_quick_style();
    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/com/kinoteka/app/qml/Main.qml"));
    }
    let code = app.as_mut().map_or(1, |app| app.exec());
    drop(engine);
    std::process::exit(code);
}
