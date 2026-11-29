//! The `Player` QML element: mirrors mpv state into QML and forwards commands.

#[cxx_qt::bridge]
pub mod qobject {
    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(i32, initial_screen, READ, CONSTANT)]
        #[qproperty(bool, fs_controls_osc, READ, CONSTANT)]
        type Player = super::PlayerRust;
    }
}

use crate::cli::{options, FsControls};

pub struct PlayerRust {
    initial_screen: i32,
    fs_controls_osc: bool,
}

impl Default for PlayerRust {
    fn default() -> Self {
        let o = options();
        Self {
            initial_screen: o.screen.map_or(-1, |s| s as i32),
            fs_controls_osc: o.fs_controls == FsControls::Osc,
        }
    }
}
