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

        /// True if the QML module at `path` (`org/kde/union`) is in Qt's
        /// QML folder or on `QML_IMPORT_PATH`.
        fn kinoteka_qml_module_installed(path: &QString) -> bool;

        include!("icons.h");
        /// Registers the `image://themeicon/` provider for the control bar's
        /// icons (see `icons.h`). Call before loading QML.
        fn kinoteka_add_icon_provider(engine: Pin<&mut QQmlApplicationEngine>);

        include!("popup_background.h");
        /// Draws FluentWinUI3's menu shadow without its stray colour, a grey
        /// glow over the video (see `popup_background.h`). Call before
        /// loading QML.
        fn kinoteka_fix_popup_background(engine: Pin<&mut QQmlApplicationEngine>);
    }
}

/// The platform's default Qt Quick Controls style.
pub const DEFAULT_STYLE: &str = if cfg!(windows) { "FluentWinUI3" } else { KDE_DESKTOP_STYLE };

/// KDE's Qt Quick Controls style, the default on Linux.
const KDE_DESKTOP_STYLE: &str = "org.kde.desktop";

/// KDE's own Qt Quick Controls style for its Union widget style.
const UNION_STYLE: &str = "org.kde.union";

/// `QT_QUICK_CONTROLS_STYLE` if the user set it, else the platform's style:
/// on Linux, the one that matches KDE's widget style (`linux_style`).
pub fn quick_style() -> String {
    let env = std::env::var("QT_QUICK_CONTROLS_STYLE").ok();
    if cfg!(windows) || env.is_some() {
        return env.unwrap_or_else(|| DEFAULT_STYLE.into());
    }
    let widget_style = read_kde_widget_style();
    let union = widget_style.as_deref().is_some_and(is_union)
        && ffi::kinoteka_qml_module_installed(&cxx_qt_lib::QString::from("org/kde/union"));
    linux_style(None, widget_style.as_deref(), union)
}

/// The style to start again with if `style` fails to load: `org.kde.desktop`
/// when Kinoteka picked another itself, none when the user set
/// `QT_QUICK_CONTROLS_STYLE` or the default already failed.
pub fn fallback_style(style: &str) -> String {
    fallback_for(style, std::env::var_os("QT_QUICK_CONTROLS_STYLE").is_some())
}

fn fallback_for(style: &str, user_set: bool) -> String {
    if user_set || style == KDE_DESKTOP_STYLE { String::new() } else { KDE_DESKTOP_STYLE.into() }
}

/// The Qt Quick Controls style on Linux: `env` if set; Union's own style
/// when KDE's widget style is Union and that style is installed, since
/// `org.kde.desktop` draws Union's text fields without a background or a
/// focus line; otherwise `org.kde.desktop`.
pub fn linux_style(env: Option<String>, widget_style: Option<&str>, union_installed: bool) -> String {
    match env {
        Some(style) => style,
        None if union_installed && widget_style.is_some_and(is_union) => UNION_STYLE.into(),
        None => KDE_DESKTOP_STYLE.into(),
    }
}

fn is_union(widget_style: &str) -> bool {
    widget_style.eq_ignore_ascii_case("Union")
}

/// `widgetStyle` in the `[KDE]` group of a `kdeglobals` file.
pub fn kde_widget_style(kdeglobals: &str) -> Option<String> {
    let mut in_kde = false;
    for line in kdeglobals.lines().map(str::trim) {
        if line.starts_with('[') {
            in_kde = line == "[KDE]";
        } else if in_kde
            && let Some((key, value)) = line.split_once('=')
            && key.trim() == "widgetStyle"
        {
            return Some(value.trim().to_string());
        }
    }
    None
}

/// KDE's widget style: the user's `kdeglobals`, else the system's
/// (`$XDG_CONFIG_DIRS`, `/etc/xdg` by default).
fn read_kde_widget_style() -> Option<String> {
    let system = std::env::var("XDG_CONFIG_DIRS").unwrap_or_else(|_| "/etc/xdg".into());
    dirs::config_dir()
        .into_iter()
        .chain(system.split(':').filter(|d| !d.is_empty()).map(std::path::PathBuf::from))
        .find_map(|dir| kde_widget_style(&std::fs::read_to_string(dir.join("kdeglobals")).ok()?))
}

/// Selects the style from `quick_style()`; call before loading QML.
pub fn set_quick_style() {
    ffi::kinoteka_set_quick_style(&cxx_qt_lib::QString::from(&quick_style()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widget_style_read_from_kde_group() {
        let text = "[General]\nwidgetStyle=Breeze\n\n[KDE]\nLookAndFeelPackage=x\nwidgetStyle=Union\n\n[WM]\nwidgetStyle=Other\n";
        assert_eq!(kde_widget_style(text).as_deref(), Some("Union"));
    }

    #[test]
    fn widget_style_missing() {
        assert_eq!(kde_widget_style("[General]\nColorScheme=Amber\n"), None);
        assert_eq!(kde_widget_style(""), None);
    }

    #[test]
    fn union_desktop_gets_union_style() {
        assert_eq!(linux_style(None, Some("Union"), true), "org.kde.union");
        assert_eq!(linux_style(None, Some("union"), true), "org.kde.union");
    }

    #[test]
    fn union_style_only_when_installed() {
        assert_eq!(linux_style(None, Some("Union"), false), "org.kde.desktop");
    }

    #[test]
    fn other_widget_styles_keep_kde_desktop() {
        assert_eq!(linux_style(None, Some("Breeze"), true), "org.kde.desktop");
        assert_eq!(linux_style(None, None, true), "org.kde.desktop");
    }

    /// A style Kinoteka picked itself falls back to the default; the default
    /// and a style the user set don't, so starting again can't loop.
    #[test]
    fn only_a_picked_style_falls_back() {
        assert_eq!(fallback_for("org.kde.union", false), "org.kde.desktop");
        assert_eq!(fallback_for("org.kde.desktop", false), "");
        assert_eq!(fallback_for("org.kde.union", true), "");
    }

    #[test]
    fn environment_wins() {
        assert_eq!(linux_style(Some("Fusion".into()), Some("Union"), true), "Fusion");
    }
}
