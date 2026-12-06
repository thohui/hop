use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use freedesktop_desktop_entry::{DesktopEntry, get_languages_from_env};
use gpui::SharedString;

use crate::components::ICON_SIZE;

const EMPTY_LOCALES: [&str; 0] = [];

#[derive(Clone)]
pub struct Program {
    pub name: SharedString,
    pub icon: Option<Arc<Path>>,
    pub exec: Arc<[String]>,
}

impl Program {
    fn new(entry: &DesktopEntry, icon_theme: Option<&str>) -> Option<Self> {
        Some(Self {
            name: entry
                .name(&EMPTY_LOCALES)
                .map(|name| name.into_owned())
                .unwrap_or_else(|| entry.appid.clone())
                .into(),
            icon: entry
                .icon()
                .and_then(|icon| find_icon(icon, icon_theme))
                .map(Arc::from),
            exec: entry.parse_exec().ok()?.into(),
        })
    }
}

pub fn load_programs() -> Vec<Program> {
    let locales = get_languages_from_env();
    let icon_theme = freedesktop_icons::default_theme_gtk();

    let mut programs: Vec<Program> = freedesktop_desktop_entry::desktop_entries(&locales)
        .iter()
        .filter(|entry| {
            entry.type_() == Some("Application")
                && !entry.no_display()
                && !entry.hidden()
                && entry.exec().is_some()
        })
        .filter_map(|entry| Program::new(entry, icon_theme.as_deref()))
        .collect();

    programs.sort_by_cached_key(|program| program.name.to_lowercase());
    programs
}

fn find_icon(icon: &str, theme: Option<&str>) -> Option<PathBuf> {
    if Path::new(icon).is_absolute() {
        return Some(PathBuf::from(icon));
    }
    let mut lookup = freedesktop_icons::lookup(icon)
        .with_size(ICON_SIZE as u16 * 2)
        .with_cache();
    if let Some(theme) = theme {
        lookup = lookup.with_theme(theme);
    }
    lookup.find()
}
