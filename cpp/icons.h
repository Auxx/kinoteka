#pragma once

#include <QtQml/QQmlApplicationEngine>

// Registers the `image://themeicon/<name>` provider (REQ-UI-002): the icon
// QIcon::fromTheme(name) gives, as a pixmap. Qt Quick's own `icon.name` only
// searches icon-theme files; QIcon::fromTheme first asks the platform's icon
// engine, which on Windows draws the Segoe Fluent Icons glyphs, and then the
// themes, ending with the bundled copies in `:/icons/hicolor` (build.rs).
// Two names are drawn with other glyphs than Qt maps them to (AC-UI-002.6,
// issue #64): `view-fullscreen` as ChromeFullScreen (U+E92D) and
// `view-restore` as ChromeBackToWindow (U+E92C), instead of FullScreen and
// UpdateRestore; where the platform has no such glyph, the name itself is used.
// Call before loading QML.
void kinoteka_add_icon_provider(QQmlApplicationEngine& engine);
