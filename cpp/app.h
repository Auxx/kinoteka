#pragma once

#include <QtCore/QString>

// Linux: creates the QApplication, loads the QML at `qml_url` with the given
// Qt Quick Controls style and runs the event loop. Returns the exit code.
// A QApplication (not QGuiApplication) is needed because the org.kde.desktop
// style draws through QStyle.
int kinoteka_exec(const QString& qml_url, const QString& style);
