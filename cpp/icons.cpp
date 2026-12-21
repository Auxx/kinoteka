#include "icons.h"

#include <QtGui/QIcon>
#include <QtQuick/QQuickImageProvider>

namespace {

// The Segoe Fluent Icons glyph to draw for `id` instead of the one Qt's
// Windows icon engine maps it to, or an empty string (AC-UI-002.6, issue
// #64). Qt draws a one-character theme name as that glyph of the font.
QString glyphFor(const QString& id)
{
    if (id == QLatin1String("view-fullscreen")) return QString(QChar(0xE92D)); // ChromeFullScreen
    if (id == QLatin1String("view-restore")) return QString(QChar(0xE92C)); // ChromeBackToWindow
    if (id == QLatin1String("brightness-high")) return QString(QChar(0xE706)); // Brightness
    if (id == QLatin1String("contrast")) return QString(QChar(0xE7A1)); // Contrast
    if (id == QLatin1String("adjustcurves")) return QString(QChar(0xE9D2)); // AreaChart
    return QString();
}

// The glyph override for `id` if the platform draws it, else the theme's `id`.
QIcon iconFor(const QString& id)
{
    const QString glyph = glyphFor(id);
    if (!glyph.isEmpty()) {
        const QIcon icon = QIcon::fromTheme(glyph);
        if (!icon.isNull())
            return icon;
    }
    return QIcon::fromTheme(id);
}

class ThemeIconProvider : public QQuickImageProvider
{
public:
    ThemeIconProvider() : QQuickImageProvider(QQuickImageProvider::Pixmap) {}

    QPixmap requestPixmap(const QString& id, QSize* size, const QSize& requestedSize) override
    {
        const QSize wanted = requestedSize.isEmpty() ? QSize(20, 20) : requestedSize;
        // Device pixel ratio 1: `wanted` is already in device pixels.
        const QPixmap pixmap = iconFor(id).pixmap(wanted, 1.0);
        if (size)
            *size = pixmap.size();
        return pixmap;
    }
};

} // namespace

void kinoteka_add_icon_provider(QQmlApplicationEngine& engine)
{
    // The engine owns the provider.
    engine.addImageProvider(QStringLiteral("themeicon"), new ThemeIconProvider);
}
