use std::sync::Arc;

use iced::{
    Background, Element, Length,
    alignment::Vertical,
    widget::{Id, button, column, container, image, row, scrollable, space, text},
};

use crate::{application::Application, launcher::Message, theme};

pub const ROW_HEIGHT: f32 = 32.0;
pub const ICON_SIZE: f32 = 16.0;

pub type OnRowClick = fn(usize) -> Message;

pub struct ApplicationList {
    applications: Arc<[Application]>,
    selected: usize,
    scroll_id: Id,
    on_click: OnRowClick,
}

impl ApplicationList {
    pub fn new(
        applications: Arc<[Application]>,
        selected: usize,
        scroll_id: Id,
        on_click: OnRowClick,
    ) -> Self {
        Self {
            applications,
            selected,
            scroll_id,
            on_click,
        }
    }
}

impl<'a> From<ApplicationList> for Element<'a, Message> {
    fn from(list: ApplicationList) -> Self {
        let rows = list.applications.iter().enumerate().map(|(id, application)| {
            ApplicationRow {
                id,
                application: application.clone(),
                selected: id == list.selected,
                on_click: list.on_click,
            }
            .into()
        });

        scrollable(column(rows))
            .id(list.scroll_id)
            .on_scroll(Message::Scrolled)
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(0).scroller_width(0),
            ))
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

pub struct ApplicationRow {
    id: usize,
    application: Application,
    selected: bool,
    on_click: OnRowClick,
}

impl<'a> From<ApplicationRow> for Element<'a, Message> {
    fn from(row_: ApplicationRow) -> Self {
        let selected = row_.selected;
        let icon: Element<'a, Message> = match row_.application.icon {
            Some(icon) => image(icon).width(ICON_SIZE).height(ICON_SIZE).into(),
            None => space().width(ICON_SIZE).height(ICON_SIZE).into(),
        };

        button(
            row![icon, text(row_.application.name.to_string())]
                .spacing(8)
                .height(Length::Fill)
                .align_y(Vertical::Center),
        )
        .on_press((row_.on_click)(row_.id))
        .width(Length::Fill)
        .height(ROW_HEIGHT)
        .padding([0, 12])
        .style(move |_, status| button::Style {
            background: (selected || status == button::Status::Hovered)
                .then_some(Background::Color(theme::SURFACE)),
            text_color: theme::TEXT,
            ..Default::default()
        })
        .into()
    }
}

pub struct SearchBar {
    query: String,
}

impl SearchBar {
    pub fn new(query: String) -> Self {
        Self { query }
    }
}

const PLACEHOLDER: &str = "Search...";

impl<'a> From<SearchBar> for Element<'a, Message> {
    fn from(bar: SearchBar) -> Self {
        let text_ = if bar.query.is_empty() {
            PLACEHOLDER.to_string()
        } else {
            bar.query
        };
        column![
            container(text(text_))
                .height(ROW_HEIGHT)
                .width(Length::Fill)
                .padding([0, 12])
                .align_y(Vertical::Center),
            // bottom border
            container(space())
                .width(Length::Fill)
                .height(1)
                .style(|_| container::background(theme::SURFACE)),
        ]
        .into()
    }
}
