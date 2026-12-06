use std::sync::Arc;

use gpui::{Context, FocusHandle, KeyDownEvent, Window, div, prelude::*, rgb};

use crate::{
    components::{ProgramList, ROW_HEIGHT, SearchBar},
    program::Program,
};

pub const WINDOW_WIDTH: f32 = 450.0;
const VISIBLE_ROWS: f32 = 9.5;
pub const MAX_WINDOW_HEIGHT: f32 = ROW_HEIGHT * VISIBLE_ROWS;

pub fn window_height(program_count: usize) -> f32 {
    (program_count as f32 * ROW_HEIGHT).min(MAX_WINDOW_HEIGHT)
}

pub struct Launcher {
    programs: Arc<Vec<Program>>,
    focus_handle: FocusHandle,
}

impl Launcher {
    pub fn new(programs: Arc<Vec<Program>>, cx: &mut Context<Self>) -> Self {
        Self {
            programs,
            focus_handle: cx.focus_handle(),
        }
    }

    pub fn focus_handle(&self) -> &FocusHandle {
        &self.focus_handle
    }
}

impl Render for Launcher {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0x1e1e1e))
            .text_color(rgb(0xffffff))
            .track_focus(&self.focus_handle)
            .on_key_down(|event: &KeyDownEvent, _window, cx| {
                if event.keystroke.key == "escape" {
                    cx.quit();
                }
            })
            .child(SearchBar::new())
            .child(ProgramList::new(self.programs.clone()))
    }
}
