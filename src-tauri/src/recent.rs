//! The last bundle this window opened.
//!
//! A window that forgets is a window you have to point at a folder every
//! time, and the folder you want is almost always the one from yesterday.
//! One line in the config directory, rewritten on every open.
//!
//! A path that no longer holds a bundle is ignored rather than reported: a
//! folder can be moved, renamed, or deleted between two launches, and none
//! of those is an error the person opening the window caused.

use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};

/// The file name inside the app's config directory.
const FILE: &str = "last";

fn file(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|dir| dir.join(FILE))
}

/// The last bundle, if it is still there and still a bundle.
pub fn read(app: &AppHandle) -> Option<PathBuf> {
    let text = std::fs::read_to_string(file(app)?).ok()?;
    let path = PathBuf::from(text.trim());
    // The check is on the bundle, not on the folder: a folder that was
    // opened once and never described would reopen onto the first screen,
    // which is the same as not remembering it at all.
    path.join(".sight").is_dir().then_some(path)
}

/// Remember a bundle. A folder without a bundle is not worth reopening.
pub fn write(app: &AppHandle, path: &Path) {
    if !path.join(".sight").is_dir() {
        return;
    }
    let Some(file) = file(app) else { return };
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(file, path.display().to_string());
}
