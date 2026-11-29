#include "helpers.h"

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

void kinoteka_embed_window(QQuickWindow* child, QQuickItem* item)
{
    if (child && item && item->window())
        child->setParent(item->window());
}
