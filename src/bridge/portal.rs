//! Real paths for files the document portal hands over (AC-PKG-005.3).
//!
//! In the Flatpak, the file dialog (and a drop from another sandboxed app)
//! may give a document-portal path, `$XDG_RUNTIME_DIR/doc/<id>/<name>`,
//! whose folder holds only that one file: the folder list would be empty.
//! The sandbox can read the whole file system (D-4.5), so the file is opened
//! by its real path instead, which the portal's `GetHostPaths` gives.

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use cxx_qt_lib::QString;

use crate::paths::{document_portal_parts, host_file_path};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qbytearray.h");
        type QByteArray = cxx_qt_lib::QByteArray;

        include!("portal.h");
        /// The host path of document `id`, or empty with `error` set.
        fn kinoteka_document_host_path(id: &QString, error: &mut QString) -> QByteArray;
    }
}

/// `path` itself, or, for a document-portal path whose real path the
/// portal gives and the sandbox can read, that real path.
pub fn host_path(path: PathBuf) -> PathBuf {
    let Some(runtime_dir) = dirs::runtime_dir() else { return path };
    let Some((id, rest)) = document_portal_parts(&path, &runtime_dir) else { return path };
    let mut error = QString::default();
    let bytes = ffi::kinoteka_document_host_path(&QString::from(&id), &mut error);
    if bytes.is_empty() {
        log::warn!("no real path for {}: {error}", path.display());
        return path;
    }
    let document = PathBuf::from(OsString::from_vec(bytes.as_slice().to_vec()));
    match host_file_path(&document, &rest) {
        Some(host) if readable(&host) => {
            log::info!("{} is {}", path.display(), host.display());
            host
        }
        Some(host) => {
            log::warn!("{} is {}, which the sandbox can't read", path.display(), host.display());
            path
        }
        None => {
            log::warn!("{} is in document {}, which doesn't match", path.display(), document.display());
            path
        }
    }
}

fn readable(path: &Path) -> bool {
    std::fs::metadata(path).is_ok()
}
