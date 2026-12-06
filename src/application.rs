use std::{
    cmp::Reverse,
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Arc,
};

use anyhow::Context;
use freedesktop_desktop_entry::DesktopEntry;
use gpui::{App, RenderImage, SharedString};
use image::{Frame, RgbaImage};
use resvg::{
    tiny_skia::{IntSize, Pixmap, Transform},
    usvg,
};

use crate::{
    components::ICON_SIZE,
    history::{self, LaunchHistory},
};

const EMPTY_LOCALES: [&str; 0] = [];

#[derive(Clone)]
pub struct Application {
    /// Desktop entry id
    pub id: Arc<str>,
    /// Launch count
    pub launches: u32,
    /// Application name
    pub name: SharedString,
    /// Icon identifier
    pub icon_name: Option<Arc<str>>,
    /// Icon decoded at display size
    pub icon: Option<Arc<RenderImage>>,
    /// Executable arguments
    pub exec: Arc<[String]>,
}

impl Application {
    fn new(entry: &DesktopEntry, history: &LaunchHistory) -> Option<Self> {
        Some(Self {
            id: entry.appid.as_str().into(),
            launches: history.get(&entry.appid).copied().unwrap_or(0),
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
        if let Err(e) = history::increment_launch_count(&self.id) {
            eprintln!("failed to record launch: {e}");
        }
        cx.quit();
        Ok(())
    }
}

pub fn load_applications() -> Vec<Application> {
    let history = history::load();
    let mut applications: Vec<Application> = freedesktop_desktop_entry::desktop_entries(&[])
        .iter()
        .filter(|entry| {
            entry.type_() == Some("Application")
                && !entry.no_display()
                && !entry.hidden()
                && entry.exec().is_some()
                && !entry.terminal()
        })
        .filter_map(|entry| Application::new(entry, &history))
        .collect();

    applications.sort_by_cached_key(|app| app.name.to_lowercase());
    applications
}

pub fn search_applications(applications: &[Application], query: &str) -> Arc<[Application]> {
    let query = query.to_lowercase();
    let mut matches: Vec<(u8, &Application)> = applications
        .iter()
        .filter_map(|app| rank_application(&app.name, &query).map(|r| (r, app)))
        .collect();
    matches.sort_by_key(|(rank, app)| (*rank, Reverse(app.launches)));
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
                .and_then(|path| load_icon(&path));
            app
        })
        .collect()
}

const ICON_PIXELS: u32 = ICON_SIZE as u32 * 2;

fn load_icon(path: &Path) -> Option<Arc<RenderImage>> {
    let mut image = if path.extension().is_some_and(|ext| ext == "svg") {
        rasterize_svg(path)?
    } else {
        image::open(path)
            .ok()?
            .thumbnail(ICON_PIXELS, ICON_PIXELS)
            .into_rgba8()
    };
    // gpui expects BGRA, so we have to convert it
    image.pixels_mut().for_each(|p| p.0.swap(0, 2));
    Some(Arc::new(RenderImage::new([Frame::new(image)])))
}

/// Load and transform a `.svg` image to the defined pixel sizing.
fn rasterize_svg(path: &Path) -> Option<RgbaImage> {
    let tree = usvg::Tree::from_data(&std::fs::read(path).ok()?, &Default::default()).ok()?;
    let size = tree
        .size()
        .to_int_size()
        .scale_to(IntSize::from_wh(ICON_PIXELS, ICON_PIXELS)?);
    let mut pixmap = Pixmap::new(size.width(), size.height())?;
    let scale = size.width() as f32 / tree.size().width();
    resvg::render(
        &tree,
        Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let pixels = pixmap.pixels().iter().flat_map(|p| {
        let c = p.demultiply();
        [c.red(), c.green(), c.blue(), c.alpha()]
    });
    RgbaImage::from_raw(size.width(), size.height(), pixels.collect())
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
