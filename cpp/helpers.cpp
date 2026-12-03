#include "helpers.h"

#include <QtCore/QDir>
#include <QtCore/QFileInfo>
#include <QtCore/QLibraryInfo>
#include <QtCore/QUrl>
#include <QtGui/QDesktopServices>
#include <QtQuick/QQuickWindow>
#include <QtQuickControls2/QQuickStyle>

std::uint64_t kinoteka_window_id(QQuickItem* item)
{
    if (!item || !item->window())
        return 0;
    return static_cast<std::uint64_t>(item->window()->winId());
}

void kinoteka_set_quick_style(const QString& name)
{
    QQuickStyle::setStyle(name);
}

bool kinoteka_qml_module_installed(const QString& path)
{
    QStringList dirs = qEnvironmentVariable("QML_IMPORT_PATH").split(QDir::listSeparator(), Qt::SkipEmptyParts);
    dirs << QLibraryInfo::path(QLibraryInfo::QmlImportsPath);
    for (const QString& dir : dirs) {
        if (QFileInfo::exists(dir + QLatin1Char('/') + path + QStringLiteral("/qmldir")))
            return true;
    }
    return false;
}

void kinoteka_embed_window(QQuickWindow* child, QQuickItem* item)
{
    if (child && item && item->window())
        child->setParent(item->window());
}

bool kinoteka_open_file(const QString& path)
{
    return QDesktopServices::openUrl(QUrl::fromLocalFile(path));
}

bool kinoteka_engine_loaded(const QQmlApplicationEngine& engine)
{
    return !engine.rootObjects().isEmpty();
}
