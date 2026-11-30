#include "app.h"
#include "icons.h"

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
    // The Wayland app_id; the KWin development rule matches on it.
    QGuiApplication::setDesktopFileName(QStringLiteral("kinoteka"));
    QQuickStyle::setStyle(style);

    QQmlApplicationEngine engine;
    kinoteka_add_icon_provider(engine);
    engine.load(QUrl(qml_url));
    if (engine.rootObjects().isEmpty())
        return 1;
    return app.exec();
}
