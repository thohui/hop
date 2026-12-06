use std::{collections::HashMap, env, fs, path::PathBuf};

use anyhow::Context;

fn history_path() -> Option<PathBuf> {
    let state_dir = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(".local/state")))?;
    Some(state_dir.join("hop/history"))
}

pub type LaunchHistory = HashMap<String, u32>;

pub fn load() -> LaunchHistory {
    let Some(contents) = history_path().and_then(|path| fs::read_to_string(path).ok()) else {
        return LaunchHistory::new();
    };
    contents
        .lines()
        .filter_map(|line| {
            let (count, id) = line.split_once(' ')?;
            Some((id.to_owned(), count.parse().ok()?))
        })
        .collect()
}

pub fn increment_launch_count(id: &str) -> anyhow::Result<()> {
    let path = history_path().context("could not determine state directory")?;
    let mut history = load();
    let count = history.entry(id.to_owned()).or_default();
    *count = count.saturating_add(1);

    let mut entries: Vec<_> = history.into_iter().collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let contents: String = entries
        .iter()
        .map(|(id, count)| format!("{count} {id}\n"))
        .collect();

    fs::create_dir_all(path.parent().context("history path has no parent")?)?;

    // write to a temporary file first to avoid a corrupt history
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, contents)?;
    fs::rename(&temporary, &path)?;
    Ok(())
}
