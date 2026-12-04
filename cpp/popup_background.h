#pragma once

#include <QtQml/QQmlApplicationEngine>

// Makes FluentWinUI3 draw its popup background (menus' background and
// shadow) from copies of its images with the shadow's stray colour cleared.
//
// The style's popup-background images keep a colour of 1/255 in the shadow,
// where it should be black. Drawn into a menu's transparent window, that
// lifts whatever is below by one level: over the black video, a grey glow
// round the shadow. The engine's URL interceptor sends the style's requests
// for these images to the copies, written to a temporary folder the first
// time they are asked for; Qt then picks their `@2x` as it would the style's
// own. Call before loading QML.
void kinoteka_fix_popup_background(QQmlApplicationEngine& engine);
