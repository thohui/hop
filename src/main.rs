use std::{cell::Cell, env, fs::File, path::PathBuf, sync::Arc};

use iced_layershell::{
    application,
    reexport::{Anchor, KeyboardInteractivity, Layer},
    settings::{LayerShellSettings, Settings, StartMode},
};

use crate::launcher::{Launcher, WINDOW_WIDTH, window_height};

mod application;
mod components;
mod history;
mod launcher;
mod theme;

fn main() -> Result<(), iced_layershell::Error> {
    // only allow a single instance of hop
    let Some(_lock) = acquire_lock() else {
        eprintln!("hop is already running");
        return Ok(());
    };

    let applications = Arc::new(application::load_applications());
    let height = window_height(applications.len());
    let applications = Cell::new(Some(applications));

    application(
        move || Launcher::new(applications.take().unwrap_or_default()),
        || "hop".to_string(),
        Launcher::update,
        Launcher::view,
    )
    .style(Launcher::style)
    .subscription(Launcher::subscription)
    .settings(Settings {
        layer_settings: LayerShellSettings {
            size: Some((WINDOW_WIDTH as u32, height as u32)),
            anchor: Anchor::empty(), // center on screen
            layer: Layer::Overlay,
            exclusive_zone: 0,
            keyboard_interactivity: KeyboardInteractivity::Exclusive, // take all keyboard input when opened
            start_mode: StartMode::Active,
            ..Default::default()
        },
        // gpui's fallback for its default font
        default_font: iced::Font::with_name("Adwaita Sans"),
        ..Default::default()
    })
    .run()
}

pub fn acquire_lock() -> Option<File> {
    let path = PathBuf::from(env::var_os("XDG_RUNTIME_DIR")?).join("hop.lock");
    let file = File::create(path).ok()?;
    file.try_lock().ok()?;
    Some(file)
}
