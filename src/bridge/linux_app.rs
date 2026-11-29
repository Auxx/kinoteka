//! Linux application start (QApplication, needed by the org.kde.desktop style).

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("app.h");
        /// Runs the application with `qml_url` loaded; returns the exit code.
        fn kinoteka_exec(qml_url: &QString, style: &QString) -> i32;
    }
}
