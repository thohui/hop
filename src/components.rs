use std::sync::Arc;

use gpui::{
    App, SharedString, UniformListScrollHandle, Window, div, img, prelude::*, px, uniform_list,
};

use crate::{application::Application, theme};

pub const ROW_HEIGHT: f32 = 32.0;
pub const ICON_SIZE: f32 = 16.0;

#[derive(IntoElement)]
pub struct ApplicationList {
    applications: Arc<[Application]>,
    selected: usize,
    scroll_handle: UniformListScrollHandle,
}

impl ApplicationList {
    pub fn new(
        applications: Arc<[Application]>,
        selected: usize,
        scroll_handle: UniformListScrollHandle,
    ) -> Self {
        Self {
            applications,
            selected,
            scroll_handle,
        }
    }
}

impl RenderOnce for ApplicationList {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let applications = self.applications;
        let selected = self.selected;

        uniform_list(
            "application-list",
            applications.len(),
            move |range, _window, _cx| {
                range
                    .map(|id| ApplicationRow {
                        id,
                        application: applications[id].clone(),
                        selected: id == selected,
                    })
                    .collect()
            },
        )
        .track_scroll(&self.scroll_handle)
        .w_full()
        .flex_1()
        .min_h_0()
    }
}

#[derive(IntoElement)]
pub struct ApplicationRow {
    id: usize,
    application: Application,
    selected: bool,
}

impl RenderOnce for ApplicationRow {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .flex()
            .w_full()
            .items_center()
            .gap_2()
            .h(px(ROW_HEIGHT))
            .px_3()
            .when(self.selected, |row| row.bg(theme::SURFACE))
            .hover(|style| style.bg(theme::SURFACE))
            .child(
                div()
                    .flex_none()
                    .size(px(ICON_SIZE))
                    .when_some(self.application.icon, |slot, icon| {
                        slot.child(img(icon).size_full())
                    }),
            )
            .child(div().text_base().child(self.application.name))
    }
}

#[derive(IntoElement)]
pub struct SearchBar {
    query: SharedString,
}

impl SearchBar {
    pub fn new(query: SharedString) -> Self {
        Self { query }
    }
}

const PLACEHOLDER: SharedString = SharedString::new_static("Search...");

impl RenderOnce for SearchBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let text = if self.query.is_empty() {
            PLACEHOLDER
        } else {
            self.query
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .h(px(ROW_HEIGHT))
            .px_3()
            .border_b_1()
            .border_color(theme::SURFACE)
            .child(div().child(text))
    }
}
