#pragma once

#include <QtQml/QQmlApplicationEngine>

// Registers the `image://themeicon/<name>` provider (REQ-UI-002): the icon
// QIcon::fromTheme(name) gives, as a pixmap. Qt Quick's own `icon.name` only
// searches icon-theme files; QIcon::fromTheme first asks the platform's icon
// engine, which on Windows draws the Segoe Fluent Icons glyphs, and then the
// themes, ending with the bundled copies in `:/icons/hicolor` (build.rs).
// Call before loading QML.
void kinoteka_add_icon_provider(QQmlApplicationEngine& engine);
