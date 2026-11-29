#pragma once

#include <QtQuick/QQuickItem>
#include <cstdint>

// Native handle (HWND) of the window that contains `item`, or 0.
std::uint64_t kinoteka_window_id(QQuickItem* item);
