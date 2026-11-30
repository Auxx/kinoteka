#include "icons.h"

#include <QtGui/QIcon>
#include <QtQuick/QQuickImageProvider>

namespace {

class ThemeIconProvider : public QQuickImageProvider
{
public:
    ThemeIconProvider() : QQuickImageProvider(QQuickImageProvider::Pixmap) {}

    QPixmap requestPixmap(const QString& id, QSize* size, const QSize& requestedSize) override
    {
        const QSize wanted = requestedSize.isEmpty() ? QSize(20, 20) : requestedSize;
        // Device pixel ratio 1: `wanted` is already in device pixels.
        const QPixmap pixmap = QIcon::fromTheme(id).pixmap(wanted, 1.0);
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
