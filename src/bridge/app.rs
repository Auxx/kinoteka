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

/// Uses `QT_QUICK_CONTROLS_STYLE` if the user set it, else FluentWinUI3.
pub fn set_quick_style() {
    let style = std::env::var("QT_QUICK_CONTROLS_STYLE").unwrap_or_else(|_| "FluentWinUI3".into());
    ffi::kinoteka_set_quick_style(&cxx_qt_lib::QString::from(&style));
}
