use std::{env, fs::File, path::PathBuf, sync::Arc};

use gpui::{
    App, Bounds, WindowBounds, WindowKind, WindowOptions,
    layer_shell::{Anchor, KeyboardInteractivity, Layer, LayerShellOptions},
    point,
    prelude::*,
    px, size,
};
use gpui_platform::application;

use crate::launcher::{Launcher, WINDOW_WIDTH, window_height};

mod application;
mod components;
mod history;
mod launcher;
mod theme;

fn main() {
    // only allow a single instance of hop
    let Some(_lock) = acquire_lock() else {
        eprintln!("hop is already running");
        return;
    };

    application().run(move |cx: &mut App| {
        let applications = Arc::new(application::load_applications());
        let bounds = Bounds {
            origin: point(px(0.), px(0.)),
            size: size(px(WINDOW_WIDTH), px(window_height(applications.len()))),
        };

        cx.open_window(
            WindowOptions {
                titlebar: None,
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                app_id: Some("hop".into()),
                kind: WindowKind::LayerShell(LayerShellOptions {
                    namespace: "hop".into(),
                    layer: Layer::Overlay,
                    anchor: Anchor::empty(), // center on screen
                    keyboard_interactivity: KeyboardInteractivity::Exclusive, // take all keyboard input when opened
                    ..Default::default()
                }),
                inactive_frame_interval: None,
                ..Default::default()
            },
            |window, cx| {
                cx.new(|cx| {
                    let launcher = Launcher::new(applications, cx);
                    window.focus(launcher.focus_handle(), cx);
                    launcher
                })
            },
        )
        .detach_and_log_err(cx);
    });
}

pub fn acquire_lock() -> Option<File> {
    let path = PathBuf::from(env::var_os("XDG_RUNTIME_DIR")?).join("hop.lock");
    let file = File::create(path).ok()?;
    file.try_lock().ok()?;
    Some(file)
}
