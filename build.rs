use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

use cxx_qt_build::{CxxQtBuilder, QResource, QResources, QmlModule};
use qt_build_utils::QResourceFile;

const MPV_DIR: &str = "third_party/mpv/windows-x86_64";
const MPV_DLL: &str = "libmpv-2.dll";
/// The C libraries the Linux C++ code includes and links, besides libmpv.
const LINUX_C_LIBS: [&str; 3] = ["egl", "wayland-egl", "wayland-client"];
const MPV_NOT_FOUND: &str =
    "libmpv 2.3 (mpv 0.38) or newer not found; install mpv-devel or set KINOTEKA_DEPS (see README.md)";

fn main() {
    let windows = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    if !windows {
        use_linux_deps();
    }

    let mut builder = CxxQtBuilder::new_qml_module(QmlModule::new("com.kinoteka.app").qml_files([
        "qml/Main.qml",
        "qml/Controls.qml",
        "qml/FsOverlay.qml",
        "qml/FsOverlayWayland.qml",
        "qml/ErrorDialog.qml",
        "qml/OpenUrlDialog.qml",
        "qml/PopupMenu.qml",
        "qml/RecentFileItem.qml",
        "qml/TrackItem.qml",
        "qml/About.qml",
        "qml/WelcomeScreen.qml",
        "qml/PlainToolTip.qml",
    ]))
    // The control bar's fallback icons, next to the QML files that use them
    // (`icons/<name>.svg` relative to `Controls.qml`).
    .qrc_resources([
        "qml/icons/media-skip-backward.svg",
        "qml/icons/media-playback-start.svg",
        "qml/icons/media-playback-pause.svg",
        "qml/icons/media-skip-forward.svg",
        "qml/icons/view-fullscreen.svg",
        "qml/icons/view-restore.svg",
        "qml/icons/brightness-high.svg",
        "qml/icons/contrast.svg",
        "qml/icons/adjustcurves.svg",
        "qml/icons/audio-volume-high.svg",
        "qml/icons/audio-volume-muted.svg",
    ])
    // The same icons as part of the `hicolor` theme, which every icon loader
    // (Qt's and KDE's) searches last: a name the user's theme lacks finds
    // them, and KDE's loader recolours them like its own icons.
    .qrc_resources(hicolor_icons())
    .qrc_resources(app_icons())
    .qt_module("Quick")
    .qt_module("QuickControls2")
    .files(["src/bridge/player.rs", "src/bridge/app.rs"])
    .include_dir("cpp")
    .cpp_file("cpp/helpers.cpp")
    .cpp_file("cpp/icons.cpp")
    .cpp_file("cpp/popup_background.cpp");
    // SAFETY: only adds a warning flag.
    builder = unsafe {
        // GCC 16 warns about Qt 6.11's own headers (QChar); not our code.
        builder.cc_builder(|cc| {
            cc.flag_if_supported("-Wno-sfinae-incomplete");
        })
    };
    if !windows {
        let gui_qpa = qt_gui_qpa_include();
        let lib_includes = linux_lib_includes();
        let protocols = generate_wayland_protocols(&lib_includes);
        // SAFETY: only adds include directories and the generated protocol code.
        builder = unsafe {
            builder.cc_builder(move |cc| {
                cc.include(&gui_qpa);
                cc.include(&protocols.include_dir);
                for dir in &lib_includes {
                    cc.include(dir);
                }
            })
        };
        // QApplication: the org.kde.desktop style draws through QStyle.
        builder = builder
            .qt_module("Widgets")
            // The document portal's real paths (src/bridge/portal.rs).
            .qt_module("DBus")
            .files(["src/bridge/linux_app.rs", "src/bridge/video.rs", "src/bridge/portal.rs"])
            .cpp_file("cpp/app.cpp")
            .cpp_file("cpp/video_surface.cpp")
            .cpp_file("cpp/color_surface.cpp")
            .cpp_file("cpp/own_subsurface.cpp")
            .cpp_file("cpp/portal.cpp");
    }
    builder.build();

    if windows {
        link_mpv();
        println!("cargo::rerun-if-changed={MPV_DIR}");
        // The icon Explorer, the taskbar and the title bar show (REQ-PKG-001).
        embed_resource::compile("packaging/windows/kinoteka.rc", embed_resource::NONE).manifest_required().unwrap();
        println!("cargo::rerun-if-changed=packaging/icons/kinoteka.ico");
    } else {
        // libmpv from the KINOTEKA_DEPS prefix, or the system's (Fedora's
        // mpv-devel). mpv.pc carries the client API version: 2.3 is mpv 0.38,
        // the first whose `loadfile` takes the index argument that the resume
        // command (`start=`) needs.
        mpv_pkg_config().probe("mpv").expect(MPV_NOT_FOUND);
        // The video surface drives its own EGL on the Wayland surface.
        for lib in LINUX_C_LIBS {
            pkg_config::probe_library(lib).unwrap_or_else(|e| panic!("{lib} not found: {e}"));
        }
    }
    println!("cargo::rerun-if-changed=qml");
    println!("cargo::rerun-if-changed=cpp");
    for size in APP_ICON_SIZES {
        println!("cargo::rerun-if-changed=packaging/icons/kinoteka-{size}.png");
    }
}

/// With `KINOTEKA_DEPS=<prefix>` (built by `scripts/build-linux-deps.sh`),
/// pkg-config finds libmpv, FFmpeg, libplacebo and wayland-protocols in the
/// prefix before the system's, and the binaries and tests load the prefix's
/// libraries through an rpath. Without it, the system libraries are used.
fn use_linux_deps() {
    println!("cargo::rerun-if-env-changed=KINOTEKA_DEPS");
    let Some(prefix) = env::var_os("KINOTEKA_DEPS").filter(|p| !p.is_empty()) else {
        return;
    };
    let prefix = PathBuf::from(prefix);
    // The script copies the pins into the prefix when it finishes; a rebuilt
    // prefix or changed pins rerun this check.
    let built_from = prefix.join("linux-deps.toml");
    let pins = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("third_party/linux-deps.toml");
    println!("cargo::rerun-if-changed={}", built_from.display());
    println!("cargo::rerun-if-changed={}", pins.display());
    let read = |path: &Path| fs::read_to_string(path).ok().map(|s| s.replace("\r\n", "\n"));
    let Some(built_from) = read(&built_from) else {
        panic!("KINOTEKA_DEPS={} is not a complete prefix; run scripts/build-linux-deps.sh {0}", prefix.display());
    };
    assert!(
        read(&pins).as_ref() == Some(&built_from),
        "KINOTEKA_DEPS={} was built from other pins than third_party/linux-deps.toml; run scripts/build-linux-deps.sh {0} again",
        prefix.display()
    );
    let lib_dirs = [prefix.join("lib"), prefix.join("lib/x86_64-linux-gnu")];
    let mut paths: Vec<PathBuf> = lib_dirs.iter().map(|d| d.join("pkgconfig")).collect();
    paths.push(prefix.join("share/pkgconfig"));
    paths.extend(env::var_os("PKG_CONFIG_PATH").iter().flat_map(env::split_paths));
    // SAFETY: the build script is still single-threaded here.
    unsafe { env::set_var("PKG_CONFIG_PATH", env::join_paths(paths).unwrap()) };
    for dir in &lib_dirs {
        println!("cargo::rustc-link-arg=-Wl,-rpath,{}", dir.display());
    }
}

/// `qml/icons/` as `:/icons/hicolor/22x22/{actions,status}/` (Qt's last icon
/// search path is `:/icons`).
fn hicolor_icons() -> QResources {
    let mut res = QResource::new()
        .prefix("/icons/hicolor")
        .file(QResourceFile::new("qml/icons/index.theme").alias("index.theme"));
    for (context, names) in [
        (
            "actions",
            &[
                "media-skip-backward",
                "media-playback-start",
                "media-playback-pause",
                "media-skip-forward",
                "view-fullscreen",
                "view-restore",
                "brightness-high",
                "contrast",
                "adjustcurves",
            ][..],
        ),
        ("status", &["audio-volume-high", "audio-volume-muted"][..]),
    ] {
        for name in names {
            res = res
                .file(QResourceFile::new(format!("qml/icons/{name}.svg")).alias(format!("22x22/{context}/{name}.svg")));
        }
    }
    QResources::new().resource(res)
}

/// Kinoteka's own icon as `:/kinoteka/icon-<size>.png`, set as every
/// window's icon (AC-PKG-001.6). On Wayland Qt sends the pixels with
/// `xdg_toplevel_icon_v1`, so the window has its icon even where no desktop
/// entry is installed (an AppImage that isn't integrated).
fn app_icons() -> QResources {
    let mut res = QResource::new().prefix("/kinoteka");
    for size in APP_ICON_SIZES {
        res = res
            .file(QResourceFile::new(format!("packaging/icons/kinoteka-{size}.png")).alias(format!("icon-{size}.png")));
    }
    QResources::new().resource(res)
}

/// The sizes of `packaging/icons/kinoteka-<size>.png` in the window icon;
/// `cpp/app.cpp` lists the same.
const APP_ICON_SIZES: [u32; 6] = [16, 32, 48, 64, 128, 256];

/// Include directories of libmpv and the C libraries the C++ code uses, from
/// pkg-config (the KINOTEKA_DEPS prefix's headers aren't on the default
/// path). Linking is set up after the C++ build, so that the libraries come
/// after the code that uses them. `/usr/include` is left out: it's searched
/// anyway, and as an `-I` folder it would come before Qt's own headers.
fn linux_lib_includes() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mpv = mpv_pkg_config().cargo_metadata(false).probe("mpv").expect(MPV_NOT_FOUND);
    let others = LINUX_C_LIBS.map(|lib| {
        pkg_config::Config::new().cargo_metadata(false).probe(lib).unwrap_or_else(|e| panic!("{lib} not found: {e}"))
    });
    for found in std::iter::once(mpv).chain(others) {
        for dir in found.include_paths {
            if dir != Path::new("/usr/include") && !dirs.contains(&dir) {
                dirs.push(dir);
            }
        }
    }
    dirs
}

/// libmpv from the KINOTEKA_DEPS prefix, or the system's (Fedora's
/// mpv-devel). mpv.pc carries the client API version: 2.3 is mpv 0.38, the
/// first whose `loadfile` takes the index argument that the resume command
/// (`start=`) needs.
fn mpv_pkg_config() -> pkg_config::Config {
    let mut config = pkg_config::Config::new();
    config.atleast_version("2.3");
    config
}

/// The protocols `generate_wayland_protocols` generates: the XML's path under
/// wayland-protocols' `pkgdatadir`, and the name of the generated files.
const WAYLAND_PROTOCOLS: [(&str, &str); 2] = [
    ("staging/color-management/color-management-v1.xml", "color-management-v1"),
    ("stable/viewporter/viewporter.xml", "viewporter"),
];

struct WaylandProtocols {
    include_dir: PathBuf,
}

/// Generates the client headers and glue code of the Wayland protocols
/// Kinoteka uses (color-management-v1 and viewporter) with `wayland-scanner`
/// (protocol XML from wayland-protocols-devel). The glue code is compiled
/// with `includes` (wayland-client's headers) into one library.
fn generate_wayland_protocols(includes: &[PathBuf]) -> WaylandProtocols {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("wayland");
    fs::create_dir_all(&out).unwrap();
    let pkgdatadir = pkg_config::get_variable("wayland-protocols", "pkgdatadir")
        .expect("wayland-protocols not found; install wayland-protocols-devel");
    // The scanner that belongs to the libwayland being built against (the
    // prefix's with KINOTEKA_DEPS): an older one rejects newer protocol XML.
    let scanner = pkg_config::get_variable("wayland-scanner", "wayland_scanner")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "wayland-scanner".into());
    // The glue code is C (C linkage for the interface symbols).
    let mut glue = cc::Build::new();
    glue.includes(includes);
    for (path, name) in WAYLAND_PROTOCOLS {
        let xml = PathBuf::from(&pkgdatadir).join(path);
        let header = out.join(format!("{name}-client-protocol.h"));
        let code = out.join(format!("{name}-protocol.c"));
        for (mode, dest) in [("client-header", &header), ("private-code", &code)] {
            let status = Command::new(&scanner)
                .arg(mode)
                .arg(&xml)
                .arg(dest)
                .status()
                .expect("wayland-scanner not found; install wayland-devel");
            assert!(status.success(), "wayland-scanner {mode} {name} failed");
        }
        println!("cargo::rerun-if-changed={}", xml.display());
        glue.file(&code);
    }
    glue.compile("kinoteka_wayland_protocols");
    WaylandProtocols { include_dir: out }
}

/// The include directory of QtGui's QPA headers, from `qmake6 -query`:
/// `<QT_INSTALL_HEADERS>/QtGui/<QT_VERSION>`, which holds
/// `QtGui/qpa/qplatformnativeinterface.h`. That header declares the QPA
/// native interface through which the video surface finds the main window's
/// `wl_surface`. Its call is virtual, so the binary takes no private Qt symbol
/// (`tests/linux_binary.rs`).
fn qt_gui_qpa_include() -> PathBuf {
    let qmake = env::var("QMAKE").unwrap_or_else(|_| "qmake6".into());
    let query = |key: &str| {
        let out = Command::new(&qmake).args(["-query", key]).output().expect("qmake6 not found");
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    let (headers, version) = (PathBuf::from(query("QT_INSTALL_HEADERS")), query("QT_VERSION"));
    let dir = headers.join("QtGui").join(&version);
    let header = dir.join("QtGui/qpa/qplatformnativeinterface.h");
    assert!(header.exists(), "{} not found; install qt6-qtbase-private-devel (Qt's QPA headers)", header.display());
    dir
}

/// Links libmpv and copies its DLL where the binaries and test binaries find it.
fn link_mpv() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let mpv = manifest.join(MPV_DIR);
    let dll = mpv.join("bin").join(MPV_DLL);
    assert!(dll.exists(), "{} not found; run ./scripts/fetch-libmpv.ps1 (see README.md)", dll.display());

    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let lib = out.join("mpv.lib");
    // Regenerate whenever the DLL changes (upgrade or downgrade), so the import
    // library always matches its exports. Dates alone aren't enough: unpacked
    // files keep the archive's timestamps.
    let stamp = out.join("mpv.lib.stamp");
    let fingerprint = fingerprint(&dll);
    if !lib.exists() || fs::read_to_string(&stamp).ok().as_deref() != Some(fingerprint.as_str()) {
        generate_import_lib(&dll, &out);
        fs::write(&stamp, &fingerprint).unwrap();
    }
    println!("cargo::rustc-link-search=native={}", out.display());
    println!("cargo::rustc-link-lib=dylib=mpv");

    // OUT_DIR is target/<profile>/build/<pkg>-<hash>/out, or
    // target/<profile>/build/<pkg>/<hash>/out in Cargo's newer build-dir layout,
    // where test binaries also run from their OUT_DIR. OUT_DIR is a link-search
    // path inside target/, so Cargo puts it on PATH for `cargo test` and `cargo
    // run`; the profile directory is for starting target/<profile>/kinoteka.exe
    // directly.
    let profile_dir = out.ancestors().find(|d| d.file_name().is_some_and(|n| n == "build")).unwrap().parent().unwrap();
    for dir in [out.clone(), profile_dir.to_path_buf(), profile_dir.join("deps")] {
        fs::create_dir_all(&dir).unwrap();
        let dest = dir.join(MPV_DLL);
        // Copy if missing or different (e.g. after a libmpv upgrade). `run.ps1`
        // copies the DLL again after building, so `-MpvDll` still wins there.
        let same = fs::metadata(&dest).is_ok_and(|d| {
            let s = fs::metadata(&dll).unwrap();
            d.len() == s.len() && d.modified().ok() == s.modified().ok()
        });
        if !same {
            fs::copy(&dll, &dest).unwrap();
        }
    }
}

/// Size and modification time of a file, as a string.
fn fingerprint(path: &Path) -> String {
    let m = fs::metadata(path).unwrap();
    format!("{} {:?}", m.len(), m.modified().unwrap())
}

/// An MSVC tool (`dumpbin.exe`, `lib.exe`) with the environment it needs: the
/// developer shell's when there is one, else the newest Visual Studio with the
/// x64 C++ tools, as cc finds `cl.exe`. So the build also works outside
/// `scripts/dev-env.ps1`, e.g. when an IDE runs it.
fn msvc_tool(tool: &str) -> Command {
    let target = env::var("TARGET").unwrap();
    cc::windows_registry::find(&target, tool).unwrap_or_else(|| {
        panic!("{tool} not found: install Visual Studio with the x64 C++ tools, or run from scripts/dev-env.ps1")
    })
}

/// Builds an MSVC import library (`mpv.lib`) from the DLL's export table.
/// `libmpv.dll.a` from the MinGW build is not reliably accepted by link.exe.
fn generate_import_lib(dll: &Path, out: &Path) {
    let dump =
        msvc_tool("dumpbin.exe").args(["/nologo", "/exports"]).arg(dll).output().expect("dumpbin.exe failed to start");
    assert!(dump.status.success(), "dumpbin failed");
    let text = String::from_utf8_lossy(&dump.stdout);

    // Export lines look like: "    1    0 00012340 mpv_abort_async_command"
    let mut def = format!("LIBRARY {MPV_DLL}\nEXPORTS\n");
    for line in text.lines() {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() == 4 && cols[0].parse::<u32>().is_ok() && cols[3].starts_with("mpv_") {
            def.push_str(cols[3]);
            def.push('\n');
        }
    }
    let def_path = out.join("mpv.def");
    fs::write(&def_path, def).unwrap();

    let status = msvc_tool("lib.exe")
        .args(["/nologo", "/machine:x64"])
        .arg(format!("/def:{}", def_path.display()))
        .arg(format!("/out:{}", out.join("mpv.lib").display()))
        .status()
        .expect("lib.exe failed to start");
    assert!(status.success(), "lib.exe failed to create mpv.lib");
}
