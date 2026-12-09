use std::{rc::Rc, sync::Arc};

use gpui::{
    App, SharedString, UniformListScrollHandle, Window, div, img, prelude::*, px, uniform_list,
};

use crate::{application::Application, theme};

pub const ROW_HEIGHT: f32 = 32.0;
pub const ICON_SIZE: f32 = 16.0;

pub type OnRowClick = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct ApplicationList {
    applications: Arc<[Application]>,
    selected: usize,
    scroll_handle: UniformListScrollHandle,
    on_click: OnRowClick,
}

impl ApplicationList {
    pub fn new(
        applications: Arc<[Application]>,
        selected: usize,
        scroll_handle: UniformListScrollHandle,
        on_click: OnRowClick,
    ) -> Self {
        Self {
            applications,
            selected,
            scroll_handle,
            on_click,
        }
    }
}

impl RenderOnce for ApplicationList {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let applications = self.applications;
        let selected = self.selected;
        let on_click = self.on_click;

        uniform_list(
            "application-list",
            applications.len(),
            move |range, _window, _cx| {
                range
                    .map(|id| ApplicationRow {
                        id,
                        application: applications[id].clone(),
                        selected: id == selected,
                        on_click: on_click.clone(),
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
    on_click: OnRowClick,
}

impl RenderOnce for ApplicationRow {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let on_click = self.on_click;

        div()
            .id(id)
            .flex()
            .w_full()
            .items_center()
            .gap_2()
            .h(px(ROW_HEIGHT))
            .px_3()
            .when(self.selected, |row| row.bg(theme::SURFACE))
            .hover(|style| style.bg(theme::SURFACE))
            .on_click(move |_, window, cx| on_click(id, window, cx))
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
