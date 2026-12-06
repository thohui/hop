use std::{
    os::unix::process::CommandExt,
    process::{Command, Stdio},
};

use std::sync::Arc;

use anyhow::Context;
use gpui::{
    App, Bounds, WindowBounds, WindowKind, WindowOptions,
    layer_shell::{Anchor, KeyboardInteractivity, Layer, LayerShellOptions},
    point,
    prelude::*,
    px, size,
};
use gpui_platform::application;

use crate::launcher::{Launcher, WINDOW_WIDTH, window_height};

mod components;
mod launcher;
mod program;

fn main() {
    let programs = Arc::new(program::load_programs());

    application().run(move |cx: &mut App| {
        let bounds = Bounds {
            origin: point(px(0.), px(0.)),
            size: size(px(WINDOW_WIDTH), px(window_height(programs.len()))),
        };
        cx.open_window(
            WindowOptions {
                titlebar: None,
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                app_id: Some("launcher".into()),
                kind: WindowKind::LayerShell(LayerShellOptions {
                    namespace: "launcher".into(),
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
                    let launcher = Launcher::new(programs, cx);
                    window.focus(launcher.focus_handle(), cx);
                    launcher
                })
            },
        )
        .detach_and_log_err(cx);
    });
}

pub fn run_executable(exec: &[String]) -> anyhow::Result<()> {
    let (program, args) = exec.split_first().context("empty exec")?;
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0) // own process group
        .spawn()?;
    Ok(())
}
