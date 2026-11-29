//! Application-level Qt helpers.

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("helpers.h");
        /// Selects the Qt Quick Controls style; call before loading QML.
        fn kinoteka_set_quick_style(name: &QString);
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
