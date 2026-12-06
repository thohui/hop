use std::sync::Arc;

use gpui::{App, SharedString, Window, div, img, prelude::*, px, rgb};

use crate::program::Program;

pub const ROW_HEIGHT: f32 = 32.0;
pub const ICON_SIZE: f32 = 16.0;

#[derive(IntoElement)]
pub struct ProgramList {
    programs: Arc<Vec<Program>>,
}

impl ProgramList {
    pub fn new(programs: Arc<Vec<Program>>) -> Self {
        Self { programs }
    }
}

impl RenderOnce for ProgramList {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .id("program-list")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .children(
                self.programs
                    .iter()
                    .enumerate()
                    .map(|(id, program)| ProgramRow {
                        id,
                        program: program.clone(),
                    }),
            )
    }
}

#[derive(IntoElement)]
pub struct ProgramRow {
    id: usize,
    program: Program,
}

impl RenderOnce for ProgramRow {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let exec = self.program.exec.clone();
        div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .h(px(ROW_HEIGHT))
            .px_3()
            .hover(|style| style.bg(rgb(0x2a2a2a)))
            .when_some(self.program.icon, |row, icon| {
                row.child(img(icon).size(px(ICON_SIZE)))
            })
            .child(div().text_base().child(self.program.name))
            .on_click(move |_, _, app| {
                if let Err(e) = crate::run_executable(&exec) {
                    println!("error: {}", e);
                }
                app.quit();
            })
    }
}

#[derive(IntoElement)]
pub struct SearchBar {
    input: SharedString,
}

impl SearchBar {
    pub fn new() -> Self {
        Self {
            input: SharedString::new(""),
        }
    }
}

const PLACEHOLDER: SharedString = SharedString::new_static("Search...");

impl RenderOnce for SearchBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let text = match (self.input.len(), self.input) {
            (0, _) => PLACEHOLDER,
            (_, text) => text,
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .h(px(ROW_HEIGHT))
            .px_3()
            .border_b_1()
            .border_color(rgb(0x2a2a2a))
            .child(div().text_color(rgb(0x888888)).child(text))
    }
}
