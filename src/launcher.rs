use std::{rc::Rc, sync::Arc};

use gpui::{
    Context, FocusHandle, KeyDownEvent, ScrollStrategy, UniformListScrollHandle, Window, div,
    prelude::*,
};

use crate::{
    application::{Application, resolve_icons, search_applications},
    components::{ApplicationList, OnRowClick, ROW_HEIGHT, SearchBar},
    theme,
};

pub const WINDOW_WIDTH: f32 = 450.0;
const VISIBLE_ROWS: f32 = 9.5;
pub const MAX_WINDOW_HEIGHT: f32 = ROW_HEIGHT * VISIBLE_ROWS;

pub fn window_height(application_count: usize) -> f32 {
    ROW_HEIGHT + (application_count as f32 * ROW_HEIGHT).min(MAX_WINDOW_HEIGHT)
}

pub struct Launcher {
    applications: Arc<Vec<Application>>,
    query: String,
    filtered: Arc<[Application]>,
    selected: usize,
    scroll_handle: UniformListScrollHandle,
    focus_handle: FocusHandle,
}

impl Launcher {
    pub fn new(applications: Arc<Vec<Application>>, cx: &mut Context<Self>) -> Self {
        let without_icons = applications.clone();

        // load icons in the background to speed up the render process.
        cx.spawn(async move |this, cx| {
            let with_icons = cx
                .background_executor()
                .spawn(async move { resolve_icons(&without_icons) })
                .await;
            this.update(cx, |this, cx| {
                this.applications = Arc::new(with_icons);
                this.filtered = search_applications(&this.applications, &this.query);
                cx.notify();
            })
        })
        .detach();

        let filtered = search_applications(&applications, "");
        Self {
            applications,
            query: String::new(),
            filtered,
            selected: 0,
            scroll_handle: UniformListScrollHandle::new(),
            focus_handle: cx.focus_handle(),
        }
    }

    fn select(&mut self, ix: usize) {
        self.selected = ix;
        self.scroll_handle
            .scroll_to_item(ix, ScrollStrategy::Nearest);
    }

    fn launch(&mut self, ix: usize, cx: &mut Context<Self>) {
        if let Some(application) = self.filtered.get(ix) {
            if let Err(e) = application.launch(cx) {
                println!("error: {}", e);
            }
            cx.quit();
        }
    }

    fn on_query_changed(&mut self) {
        self.filtered = search_applications(&self.applications, &self.query);
        self.select(0);
    }

    pub fn focus_handle(&self) -> &FocusHandle {
        &self.focus_handle
    }
}

impl Render for Launcher {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let launcher = cx.weak_entity();
        let on_click: OnRowClick = Rc::new(move |ix, _window, cx| {
            launcher.update(cx, |this, cx| this.launch(ix, cx)).ok();
        });

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::BACKGROUND)
            .text_color(theme::TEXT)
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                let Some(action) = LauncherAction::from_event(event) else {
                    return;
                };
                match action {
                    LauncherAction::Exit => return cx.quit(),
                    LauncherAction::Up => this.select(this.selected.saturating_sub(1)),
                    LauncherAction::Down => {
                        let last = this.filtered.len().saturating_sub(1);
                        this.select((this.selected + 1).min(last));
                    }
                    LauncherAction::Execute => return this.launch(this.selected, cx),
                    LauncherAction::Backspace => {
                        this.query.pop();
                        this.on_query_changed();
                    }
                    LauncherAction::InsertCharacter(ch) => {
                        this.query.push_str(ch);
                        this.on_query_changed();
                    }
                }
                cx.notify();
            }))
            .child(SearchBar::new(self.query.clone().into()))
            .child(ApplicationList::new(
                self.filtered.clone(),
                self.selected,
                self.scroll_handle.clone(),
                on_click,
            ))
    }
}

pub enum LauncherAction<'a> {
    Up,
    Down,
    Execute,
    Exit,
    Backspace,
    InsertCharacter(&'a str),
}

impl<'a> LauncherAction<'a> {
    pub fn from_event(event: &'a gpui::KeyDownEvent) -> Option<Self> {
        match event.keystroke.key.as_str() {
            "escape" => return Some(Self::Exit),
            "up" => return Some(Self::Up),
            "down" => return Some(Self::Down),
            "enter" => return Some(Self::Execute),
            "backspace" => return Some(Self::Backspace),
            _ => {}
        };

        // vim keybindings
        if event.keystroke.modifiers.control && event.keystroke.key.as_str() == "k" {
            return Some(Self::Up);
        }

        if event.keystroke.modifiers.control && event.keystroke.key.as_str() == "j" {
            return Some(Self::Down);
        }

        if let Some(key_char) = &event.keystroke.key_char {
            return Some(Self::InsertCharacter(key_char));
        };

        None
    }
}
