#pragma once

#include <QtCore/QString>
#include <QtQml/QQmlApplicationEngine>
#include <QtQuick/QQuickItem>
#include <QtQuick/QQuickWindow>
#include <cstdint>

// Native handle (HWND) of the window that contains `item`, or 0.
std::uint64_t kinoteka_window_id(QQuickItem* item);

// Makes `child` a child window of `item`'s window (on Wayland: a
// wl_subsurface). Its x/y become relative to that window.

void kinoteka_embed_window(QQuickWindow* child, QQuickItem* item);

// Selects the Qt Quick Controls style. Must run before the QML engine loads.
// (Setting QT_QUICK_CONTROLS_STYLE from Rust doesn't reach Qt on Windows:
// Qt reads the C runtime's copy of the environment.)
void kinoteka_set_quick_style(const QString& name);

// True if the QML module at `path` (e.g. `org/kde/union`) has a qmldir in
// Qt's QML folder or a folder of QML_IMPORT_PATH.
bool kinoteka_qml_module_installed(const QString& path);

// Asks the desktop to open the local file `path` with its default program
// (Linux: xdg-open, or the OpenURI portal in the Flatpak). False only if that
// request can't be made: xdg-open runs detached and the portal answers later,
// so a desktop with no program for the file still returns true and nothing
// opens. Edit mpv.conf accepts this limit (AC-CONF-005.4 covers only what
// is reported here).
bool kinoteka_open_file(const QString& path);

// True if `engine` has created a root object, i.e. its last load() worked.
bool kinoteka_engine_loaded(const QQmlApplicationEngine& engine);
