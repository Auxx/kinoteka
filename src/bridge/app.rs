//! Application-level Qt helpers.

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("helpers.h");
        /// Selects the Qt Quick Controls style; call before loading QML.
        fn kinoteka_set_quick_style(name: &QString);

        include!("cxx-qt-lib/qqmlapplicationengine.h");
        type QQmlApplicationEngine = cxx_qt_lib::QQmlApplicationEngine;

        /// True if `engine` has created a root object: its last load worked.
        fn kinoteka_engine_loaded(engine: &QQmlApplicationEngine) -> bool;

        include!("icons.h");
        /// Registers the `image://themeicon/` provider for the control bar's
        /// icons (see `icons.h`). Call before loading QML.
        fn kinoteka_add_icon_provider(engine: Pin<&mut QQmlApplicationEngine>);
    }
}

/// The platform's default Qt Quick Controls style.
pub const DEFAULT_STYLE: &str = if cfg!(windows) { "FluentWinUI3" } else { "org.kde.desktop" };

/// `QT_QUICK_CONTROLS_STYLE` if the user set it, else `DEFAULT_STYLE`.
pub fn quick_style() -> String {
    std::env::var("QT_QUICK_CONTROLS_STYLE").unwrap_or_else(|_| DEFAULT_STYLE.into())
}

/// Selects the style from `quick_style()`; call before loading QML.
pub fn set_quick_style() {
    ffi::kinoteka_set_quick_style(&cxx_qt_lib::QString::from(&quick_style()));
}
