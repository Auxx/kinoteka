#pragma once

#include <QtCore/QString>

// Linux: creates the QApplication, loads the QML at `qml_url` with the given
// Qt Quick Controls style and runs the event loop. Returns the exit code.
// A QApplication (not QGuiApplication) is needed because the org.kde.desktop
// style draws through QStyle. Returns KINOTEKA_LOAD_FAILED if the QML fails
// to load.
int kinoteka_exec(const QString& qml_url, const QString& style);

// kinoteka_exec's result when the QML fails to load (src/main.rs has the
// same value).
constexpr int KINOTEKA_LOAD_FAILED = 3;
