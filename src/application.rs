use std::{
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Arc,
};

use anyhow::Context;
use freedesktop_desktop_entry::{DesktopEntry, get_languages_from_env};
use gpui::{App, SharedString};

use crate::components::ICON_SIZE;

const EMPTY_LOCALES: [&str; 0] = [];

#[derive(Clone)]
pub struct Application {
    pub name: SharedString,
    /// Icon identifier, from the .desktop file
    pub icon_name: Option<Arc<str>>,
    /// Resolved icon path
    pub icon: Option<Arc<Path>>,
    pub exec: Arc<[String]>,
}

impl Application {
    fn new(entry: &DesktopEntry) -> Option<Self> {
        Some(Self {
            name: entry
                .name(&EMPTY_LOCALES)
                .map(|name| name.into_owned())
                .unwrap_or_else(|| entry.appid.clone())
                .into(),
            icon_name: entry.icon().map(Arc::from),
            icon: None,
            exec: entry.parse_exec().ok()?.into(),
        })
    }

    pub fn launch(&self, cx: &mut App) -> anyhow::Result<()> {
        let (program, args) = self.exec.split_first().context("empty exec")?;
        Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0) // own process group
            .spawn()?;
        cx.quit();
        Ok(())
    }
}

pub fn load_applications() -> Vec<Application> {
    let locales = get_languages_from_env();

    let mut applications: Vec<Application> = freedesktop_desktop_entry::desktop_entries(&locales)
        .iter()
        .filter(|entry| {
            entry.type_() == Some("Application")
                && !entry.no_display()
                && !entry.hidden()
                && entry.exec().is_some()
                && !entry.terminal()
        })
        .filter_map(Application::new)
        .collect();

    applications.sort_by_cached_key(|app| app.name.to_lowercase());
    applications
}

pub fn search_applications(applications: &[Application], query: &str) -> Vec<Application> {
    let query = query.to_lowercase();
    let mut matches: Vec<(u8, &Application)> = applications
        .iter()
        .filter_map(|app| rank_application(&app.name, &query).map(|r| (r, app)))
        .collect();
    matches.sort_by_key(|(rank, _)| *rank);
    matches
        .into_iter()
        .map(|(_, application)| application.clone())
        .collect()
}

fn rank_application(name: &str, query: &str) -> Option<u8> {
    let name = name.to_lowercase();
    if name.starts_with(query) {
        Some(0)
    } else if name.split_whitespace().any(|word| word.starts_with(query)) {
        Some(1)
    } else if name.contains(query) {
        Some(2)
    } else {
        None
    }
}

pub fn resolve_icons(applications: &[Application]) -> Vec<Application> {
    let theme = freedesktop_icons::default_theme_gtk();
    applications
        .iter()
        .cloned()
        .map(|mut app| {
            app.icon = app
                .icon_name
                .as_deref()
                .and_then(|name| find_icon(name, theme.as_deref()))
                .map(Arc::from);
            app
        })
        .collect()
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
