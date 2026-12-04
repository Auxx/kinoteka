#include "app.h"
#include "icons.h"
#include "popup_background.h"

#include <QtGui/QIcon>
#include <QtQml/QQmlApplicationEngine>
#include <QtQuickControls2/QQuickStyle>
#include <QtWidgets/QApplication>

#include <clocale>

int kinoteka_exec(const QString& qml_url, const QString& style)
{
    static int argc = 1;
    static char name[] = "kinoteka";
    static char* argv[] = {name, nullptr};
    QApplication app(argc, argv);
    // Qt sets the locale from the environment; libmpv refuses to start
    // unless numbers are formatted the C way.
    std::setlocale(LC_NUMERIC, "C");
    QCoreApplication::setApplicationName(QStringLiteral("Kinoteka"));
    // The Wayland app_id and the desktop entry's name (REQ-PKG-001); the KWin
    // development rule matches on it.
    QGuiApplication::setDesktopFileName(QStringLiteral("org.hexmode.Kinoteka"));
    // Every window's icon, from the resources (build.rs `app_icons`), so it
    // doesn't depend on an installed desktop entry (AC-PKG-001.6).
    QIcon icon;
    for (int size : {16, 32, 48, 64, 128, 256})
        icon.addFile(QStringLiteral(":/kinoteka/icon-%1.png").arg(size), QSize(size, size));
    QGuiApplication::setWindowIcon(icon);
    QQuickStyle::setStyle(style);

    QQmlApplicationEngine engine;
    kinoteka_add_icon_provider(engine);
    kinoteka_fix_popup_background(engine);
    engine.load(QUrl(qml_url));
    if (engine.rootObjects().isEmpty())
        return KINOTEKA_LOAD_FAILED;
    return app.exec();
}
