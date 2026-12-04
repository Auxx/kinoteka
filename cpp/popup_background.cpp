#include "popup_background.h"

#include <QtCore/QDir>
#include <QtCore/QFileInfo>
#include <QtCore/QHash>
#include <QtCore/QTemporaryDir>
#include <QtGui/QImage>
#include <QtQml/QQmlAbstractUrlInterceptor>

#include <algorithm>

namespace {

// Where FluentWinUI3 keeps its images (its StyleImage.qml), and the name of
// the popup background's: `<theme>/images/popup-background.png`.
const QString style_images = QStringLiteral("/qt-project.org/imports/QtQuick/Controls/FluentWinUI3/");
const QString popup_background = QStringLiteral("/images/popup-background.png");

// `image` with the stray colour cleared: no channel above 1 (premultiplied)
// in a pixel that isn't opaque. Real colour there, the edge of the rounded
// corners, is brighter.
QImage without_stray_colour(const QImage& image)
{
    QImage fixed = image.convertToFormat(QImage::Format_ARGB32_Premultiplied);
    for (int y = 0; y < fixed.height(); ++y) {
        auto* line = reinterpret_cast<QRgb*>(fixed.scanLine(y));
        for (int x = 0; x < fixed.width(); ++x) {
            const QRgb pixel = line[x];
            if (qAlpha(pixel) < 255 && std::max({qRed(pixel), qGreen(pixel), qBlue(pixel)}) <= 1)
                line[x] = qRgba(0, 0, 0, qAlpha(pixel));
        }
    }
    return fixed;
}

class PopupBackgroundInterceptor : public QQmlAbstractUrlInterceptor
{
public:
    QUrl intercept(const QUrl& url, DataType type) override
    {
        if (type != UrlString || url.scheme() != QLatin1String("qrc"))
            return url;
        const QString path = url.path();
        if (!path.startsWith(style_images) || !path.endsWith(popup_background))
            return url;
        // `dark/images/popup-background.png`
        const QString name = path.mid(style_images.size());
        auto found = copies.constFind(name);
        if (found == copies.constEnd())
            found = copies.insert(name, copy(name));
        return found->isEmpty() ? url : *found;
    }

private:
    // Writes the fixed copies of the style's image `name` and its `@2x` and
    // `@3x`; the copy's URL, or an empty one if it couldn't.
    QUrl copy(const QString& name)
    {
        if (!folder.isValid())
            return {};
        const QFileInfo info(name);
        if (!QDir(folder.path()).mkpath(info.path()))
            return {};
        for (const QString& suffix : {QString(), QStringLiteral("@2x"), QStringLiteral("@3x")}) {
            const QString variant = info.path() + QLatin1Char('/') + info.completeBaseName() + suffix
                                    + QStringLiteral(".png");
            const QImage image(QLatin1Char(':') + style_images + variant);
            if (image.isNull()) {
                // Without the 100% image there is nothing to stand in for; a
                // missing `@2x` or `@3x` only leaves Qt scaling another.
                if (suffix.isEmpty())
                    return {};
                continue;
            }
            if (!without_stray_colour(image).save(folder.filePath(variant), "PNG"))
                return {};
        }
        return QUrl::fromLocalFile(folder.filePath(name));
    }

    QTemporaryDir folder;
    QHash<QString, QUrl> copies;
};

} // namespace

void kinoteka_fix_popup_background(QQmlApplicationEngine& engine)
{
    // For as long as the process runs: the engine keeps a pointer to it, and
    // the folder is removed at exit.
    static PopupBackgroundInterceptor interceptor;
    engine.addUrlInterceptor(&interceptor);
}
