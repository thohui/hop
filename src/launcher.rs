use std::sync::Arc;

use iced::{
    Element, Subscription, Task, Theme,
    keyboard::{self, Key, key::Named},
    widget::{
        Id, column,
        operation::{AbsoluteOffset, scroll_to},
        scrollable::Viewport,
    },
};
use iced_layershell::to_layer_message;

use crate::{
    application::{Application, resolve_icons, search_applications},
    components::{ApplicationList, ROW_HEIGHT, SearchBar},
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
    scroll_id: Id,
    scroll_offset: f32,
}

#[to_layer_message]
#[derive(Debug, Clone)]
pub enum Message {
    IconsLoaded(Vec<Application>),
    Key(keyboard::Event),
    Scrolled(Viewport),
    Launch(usize),
}

impl Launcher {
    pub fn new(applications: Arc<Vec<Application>>) -> (Self, Task<Message>) {
        let without_icons = applications.clone();

        // load icons in the background to speed up the render process.
        let load_icons = Task::perform(
            async move { resolve_icons(&without_icons) },
            Message::IconsLoaded,
        );

        let filtered = search_applications(&applications, "");
        let launcher = Self {
            applications,
            query: String::new(),
            filtered,
            selected: 0,
            scroll_id: Id::unique(),
            scroll_offset: 0.0,
        };
        (launcher, load_icons)
    }

    fn select(&mut self, ix: usize) -> Task<Message> {
        self.selected = ix;

        // scroll to the nearest edge that keeps the selection visible
        let viewport = (self.filtered.len() as f32 * ROW_HEIGHT).min(MAX_WINDOW_HEIGHT);
        let top = ix as f32 * ROW_HEIGHT;
        let y = if top < self.scroll_offset {
            top
        } else if top + ROW_HEIGHT > self.scroll_offset + viewport {
            top + ROW_HEIGHT - viewport
        } else {
            return Task::none();
        };
        scroll_to(self.scroll_id.clone(), AbsoluteOffset { x: None, y: Some(y) })
    }

    fn launch(&mut self, ix: usize) -> Task<Message> {
        if let Some(application) = self.filtered.get(ix) {
            if let Err(e) = application.launch() {
                println!("error: {}", e);
            }
            return iced::exit();
        }
        Task::none()
    }

    fn on_query_changed(&mut self) -> Task<Message> {
        self.filtered = search_applications(&self.applications, &self.query);
        self.select(0)
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::IconsLoaded(with_icons) => {
                self.applications = Arc::new(with_icons);
                self.filtered = search_applications(&self.applications, &self.query);
                Task::none()
            }
            Message::Scrolled(viewport) => {
                self.scroll_offset = viewport.absolute_offset().y;
                Task::none()
            }
            Message::Launch(ix) => self.launch(ix),
            Message::Key(event) => {
                let Some(action) = LauncherAction::from_event(&event) else {
                    return Task::none();
                };
                match action {
                    LauncherAction::Exit => iced::exit(),
                    LauncherAction::Up => self.select(self.selected.saturating_sub(1)),
                    LauncherAction::Down => {
                        let last = self.filtered.len().saturating_sub(1);
                        self.select((self.selected + 1).min(last))
                    }
                    LauncherAction::Execute => self.launch(self.selected),
                    LauncherAction::Backspace => {
                        self.query.pop();
                        self.on_query_changed()
                    }
                    LauncherAction::InsertCharacter(ch) => {
                        self.query.push_str(ch);
                        self.on_query_changed()
                    }
                }
            }
            _ => Task::none(),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        column![
            SearchBar::new(self.query.clone()),
            ApplicationList::new(
                self.filtered.clone(),
                self.selected,
                self.scroll_id.clone(),
                Message::Launch,
            ),
        ]
        .into()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        keyboard::listen().map(Message::Key)
    }

    pub fn style(&self, _theme: &Theme) -> iced::theme::Style {
        iced::theme::Style {
            background_color: theme::BACKGROUND,
            text_color: theme::TEXT,
        }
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
    pub fn from_event(event: &'a keyboard::Event) -> Option<Self> {
        let keyboard::Event::KeyPressed {
            key,
            modifiers,
            text,
            ..
        } = event
        else {
            return None;
        };

        match key {
            Key::Named(Named::Escape) => return Some(Self::Exit),
            Key::Named(Named::ArrowUp) => return Some(Self::Up),
            Key::Named(Named::ArrowDown) => return Some(Self::Down),
            Key::Named(Named::Enter) => return Some(Self::Execute),
            Key::Named(Named::Backspace) => return Some(Self::Backspace),
            _ => {}
        };

        // vim keybindings
        if modifiers.control() && key.as_ref() == Key::Character("k") {
            return Some(Self::Up);
        }

        if modifiers.control() && key.as_ref() == Key::Character("j") {
            return Some(Self::Down);
        }

        if let Some(key_char) = text
            && !modifiers.control()
            && !key_char.chars().any(char::is_control)
        {
            return Some(Self::InsertCharacter(key_char));
        };

        None
    }
}
