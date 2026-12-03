#include "portal.h"

#include <QtCore/QStringList>
#include <QtDBus/QDBusArgument>
#include <QtDBus/QDBusConnection>
#include <QtDBus/QDBusMessage>

QByteArray kinoteka_document_host_path(const QString& id, QString& error)
{
    QDBusMessage call = QDBusMessage::createMethodCall(QStringLiteral("org.freedesktop.portal.Documents"),
        QStringLiteral("/org/freedesktop/portal/documents"), QStringLiteral("org.freedesktop.portal.Documents"),
        QStringLiteral("GetHostPaths"));
    call << QStringList { id };
    // Called when a file is opened: a portal that hangs must not hang the
    // window for D-Bus's default 25 s.
    const QDBusMessage reply = QDBusConnection::sessionBus().call(call, QDBus::Block, 2000);
    if (reply.type() != QDBusMessage::ReplyMessage) {
        error = reply.errorName() + QStringLiteral(": ") + reply.errorMessage();
        return {};
    }
    if (reply.arguments().isEmpty() || !reply.arguments().first().canConvert<QDBusArgument>()) {
        error = QStringLiteral("GetHostPaths returned no map");
        return {};
    }
    // a{say}: document id -> NUL-terminated path.
    const QDBusArgument map = reply.arguments().first().value<QDBusArgument>();
    QByteArray result;
    map.beginMap();
    while (!map.atEnd()) {
        QString key;
        QByteArray value;
        map.beginMapEntry();
        map >> key >> value;
        map.endMapEntry();
        if (key == id) {
            result = value;
        }
    }
    map.endMap();
    while (result.endsWith('\0')) {
        result.chop(1);
    }
    if (result.isEmpty()) {
        error = QStringLiteral("the document portal has no host path for document ") + id;
    }
    return result;
}
