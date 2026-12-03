//! Putting the command on the path.
//!
//! The desktop app and the command line are the same program with two
//! fronts, so a person who installs the app should end up able to type
//! `sight` in a terminal. That is a symlink, not a download: the binary
//! the app ships is the binary the shell runs, which means there is never
//! a second copy to fall out of step.
//!
//! Nothing here edits a shell profile. Writing to someone's `.zshrc` is a
//! change they cannot see and will not find for months; printing the line
//! to add is a change they make once and understand.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

#[derive(Debug, serde::Serialize)]
pub struct Status {
    /// Where `sight` resolves on this machine, if it does. This is a search
    /// of the PATH the process was started with, and the app is started by
    /// the desktop, which hands it a shorter PATH than a login shell has.
    pub found: Option<String>,
    /// Whether the link exists at `target`. This is the question the app can
    /// answer about itself, so it is the one the button reports on.
    pub linked: bool,
    /// Where a new install would land.
    pub target: String,
    /// Whether that folder is already searched.
    pub target_on_path: bool,
    /// The line to add to a shell profile when the folder is not searched.
    pub path_line: String,
    /// The window binary beside the command, if it is linked too.
    pub window: Option<String>,
}

/// Where a command line tool belongs on this platform.
pub fn default_dir() -> PathBuf {
    if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Sight")
            .join("bin")
    } else {
        home().join(".local").join("bin")
    }
}

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn exe_name() -> &'static str {
    if cfg!(windows) {
        "sight.exe"
    } else {
        "sight"
    }
}

/// The window is a second binary, and `sight app` finds it beside the
/// command, so the link and the window belong on the path together.
fn window_name() -> &'static str {
    if cfg!(windows) {
        "sight-app.exe"
    } else {
        "sight-app"
    }
}

fn path_dirs() -> Vec<PathBuf> {
    std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default()
}

fn search() -> Option<PathBuf> {
    path_dirs()
        .into_iter()
        .map(|dir| dir.join(exe_name()))
        .find(|candidate| candidate.is_file())
}

/// What the path looks like for a given install folder. It takes the folder
/// rather than assuming the default, because `sight install /somewhere` must
/// report on `/somewhere` and used to describe `~/.local/bin` instead.
pub fn status(dir: &Path) -> Status {
    let target = dir;
    let on_path = path_dirs().iter().any(|d| same(d, target));
    Status {
        found: search().map(|p| p.display().to_string()),
        linked: target.join(exe_name()).is_file(),
        target: target.join(exe_name()).display().to_string(),
        target_on_path: on_path,
        path_line: format!("export PATH=\"{}:$PATH\"", target.display()),
        window: Some(target.join(window_name()))
            .filter(|p| p.is_file())
            .map(|p| p.display().to_string()),
    }
}

/// A symlink is a pointer to the file that exists, so updating the app
/// updates the command. A copy would go stale the first time either moved.
pub fn install(source: &Path, dir: &Path) -> Result<Status> {
    if !source.is_file() {
        anyhow::bail!("{} is not a file", source.display());
    }
    std::fs::create_dir_all(dir).with_context(|| format!("cannot create {}", dir.display()))?;
    let link = dir.join(exe_name());

    link_to(source, &link)?;

    // The app bundle keeps both binaries in one folder, so installing from
    // inside it can put both on the path. A lone CLI has no window to link,
    // and that is not a failure.
    let window = source.parent().map(|dir| dir.join(window_name()));
    if let Some(window) = window.filter(|p| p.is_file()) {
        link_to(&window, &dir.join(window_name()))?;
    }

    Ok(status(dir))
}

fn link_to(source: &Path, link: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        if link.symlink_metadata().is_ok() {
            std::fs::remove_file(link)
                .with_context(|| format!("cannot replace {}", link.display()))?;
        }
        std::os::unix::fs::symlink(source, link)
            .with_context(|| format!("cannot link {} to {}", link.display(), source.display()))?;
    }
    #[cfg(not(unix))]
    {
        std::fs::copy(source, link)
            .with_context(|| format!("cannot copy to {}", link.display()))?;
    }
    Ok(())
}

fn same(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}
