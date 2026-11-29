#include "window_id.h"

#include <QtQuick/QQuickWindow>

std::uint64_t kinoteka_window_id(QQuickItem* item)
{
    if (!item || !item->window())
        return 0;
    return static_cast<std::uint64_t>(item->window()->winId());
}
