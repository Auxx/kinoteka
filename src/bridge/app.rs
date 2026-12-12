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

use std::path::PathBuf;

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

/// The folders to look for `kdeglobals` in, first to last: the user's own
/// configuration folder on the host (`host_config`, in a Flatpak only), the
/// configuration folder, then each folder of `xdg_config_dirs`, without
/// duplicates.
pub fn kdeglobals_dirs(
    config_dir: Option<PathBuf>,
    host_config: Option<PathBuf>,
    xdg_config_dirs: &str,
) -> Vec<PathBuf> {
    let system = xdg_config_dirs.split(':').filter(|d| !d.is_empty()).map(PathBuf::from);
    let mut dirs = Vec::new();
    for dir in host_config.into_iter().chain(config_dir).chain(system) {
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    dirs
}

/// The user's configuration folder on the host, when Kinoteka runs in a
/// Flatpak: `HOST_XDG_CONFIG_HOME` if set and absolute, else `~/.config`.
/// The Flatpak may read its `kdeglobals` (AC-PKG-005.2). `None` outside a
/// Flatpak.
fn host_config_dir() -> Option<PathBuf> {
    std::env::var_os("FLATPAK_ID")?;
    std::env::var_os("HOST_XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
        .or_else(|| Some(dirs::home_dir()?.join(".config")))
}

/// KDE's widget style: the user's `kdeglobals`, else the system's
/// (`$XDG_CONFIG_DIRS`, `/etc/xdg` by default). In a Flatpak the user's file
/// on the host comes first, before the sandbox's own (D-1.3).
fn read_kde_widget_style() -> Option<String> {
    let system = std::env::var("XDG_CONFIG_DIRS").unwrap_or_else(|_| "/etc/xdg".into());
    kdeglobals_dirs(dirs::config_dir(), host_config_dir(), &system)
        .into_iter()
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
    fn flatpak_reads_the_users_kdeglobals_first() {
        let dirs = kdeglobals_dirs(
            Some("/home/u/.var/app/org.hexmode.Kinoteka/config".into()),
            Some("/home/u/.config".into()),
            "/etc/xdg",
        );
        assert_eq!(
            dirs,
            [
                PathBuf::from("/home/u/.config"),
                "/home/u/.var/app/org.hexmode.Kinoteka/config".into(),
                "/etc/xdg".into(),
            ]
        );
    }

    #[test]
    fn outside_flatpak_the_folders_are_unchanged() {
        let dirs = kdeglobals_dirs(Some("/home/u/.config".into()), None, "/etc/xdg::/usr/etc");
        assert_eq!(dirs, [PathBuf::from("/home/u/.config"), "/etc/xdg".into(), "/usr/etc".into()]);
    }

    #[test]
    fn environment_wins() {
        assert_eq!(linux_style(Some("Fusion".into()), Some("Union"), true), "Fusion");
    }
}
