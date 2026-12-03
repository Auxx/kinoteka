#pragma once

#include <QtCore/QByteArray>
#include <QtCore/QString>

// The host path of the document `id` of the document portal, from its
// GetHostPaths method (org.freedesktop.portal.Documents version 5,
// xdg-desktop-portal 1.17): the path, as bytes, of the file or folder the
// document exports. Empty if the portal doesn't answer or doesn't know `id`;
// then `error` says why.
QByteArray kinoteka_document_host_path(const QString& id, QString& error);
