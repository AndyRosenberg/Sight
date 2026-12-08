//! The five questions, as IPC commands.
//!
//! Each one is a two-line wrapper around `sight_core::api`, which is the
//! same module `sight serve` calls. If a command ever grows logic, the
//! protocol has forked.

use std::path::PathBuf;

use sight_core::api;
use sight_core::slice::Slice;
use tauri::{AppHandle, State};

use crate::live;
use crate::recent;
use crate::state::Root;

#[tauri::command]
pub fn workspace(root: State<Root>) -> Result<api::WorkspaceInfo, String> {
    api::workspace(&root.get()?).map_err(|e| format!("{e:#}"))
}

/// Whether the command line is reachable, and where it would go.
#[tauri::command]
pub fn cli_status() -> sight_core::install::Status {
    sight_core::install::status(&sight_core::install::default_dir())
}

/// The app ships the command line beside itself, so installing it is a
/// pointer to a file that already exists rather than a second download.
#[tauri::command]
pub fn install_cli() -> Result<sight_core::install::Status, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = exe
        .parent()
        .ok_or_else(|| "the app has no folder".to_string())?;
    let cli = dir.join(if cfg!(windows) { "sight.exe" } else { "sight" });
    if !cli.is_file() {
        return Err(format!(
            "{} is missing. In development, run `cargo build` first.",
            cli.display()
        ));
    }
    sight_core::install::install(&cli, &sight_core::install::default_dir())
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub fn levels(root: State<Root>) -> Result<Vec<api::LevelRow>, String> {
    api::levels(&root.get()?).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub fn slice(root: State<Root>, query: api::SliceQuery) -> Result<Slice, String> {
    api::slice(&root.get()?, query).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub fn node(root: State<Root>, id: String) -> Result<api::NodeDetail, String> {
    api::node(&root.get()?, &id).map_err(|e| format!("{e:#}"))
}

/// One feature as a story: its Before, its beats, and the parts it names.
#[tauri::command]
pub fn feature(root: State<Root>, id: String) -> Result<api::FeatureDetail, String> {
    api::feature(&root.get()?, &id).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub fn source(root: State<Root>, path: String) -> Result<api::SourceFile, String> {
    api::source(&root.get()?, &path).map_err(|e| format!("{e:#}"))
}

/// Saving is the one write in the app, and it carries the fingerprint of
/// what the editor was showing so a file that moved underneath is refused.
#[tauri::command]
pub fn write_file(
    root: State<Root>,
    path: String,
    text: String,
    expect: Option<String>,
) -> Result<api::SourceFile, String> {
    api::write_file(&root.get()?, &path, &text, expect.as_deref()).map_err(|e| format!("{e:#}"))
}

/// One connection and its story. Asked for on click, not carried on the
/// slice, because a slice is drawn once and an edge is read once.
#[tauri::command]
pub fn edge(
    root: State<Root>,
    from: String,
    to: String,
    kind: String,
) -> Result<Option<api::EdgeDetail>, String> {
    api::edge(&root.get()?, &from, &to, &kind).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub fn sessions(root: State<Root>) -> Result<Vec<api::SessionInfo>, String> {
    api::sessions(&root.get()?).map_err(|e| format!("{e:#}"))
}

/// Opening a folder is the one command that changes what the window is
/// looking at, so it is the one command that writes state.
#[tauri::command]
pub fn open_bundle(
    app: AppHandle,
    root: State<Root>,
    path: String,
) -> Result<api::WorkspaceInfo, String> {
    let path = PathBuf::from(path);
    let opened = root.set(path)?;
    recent::write(&app, &opened);
    // The reader moves with the window: the socket is the folder's, so
    // opening a second folder means closing the first one's door.
    live::watch(&app, opened.clone());
    api::workspace(&opened).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub fn init_bundle(
    app: AppHandle,
    root: State<Root>,
    path: String,
) -> Result<api::WorkspaceInfo, String> {
    let path = PathBuf::from(path);
    api::init(&path).map_err(|e| format!("{e:#}"))?;
    let opened = root.set(path)?;
    recent::write(&app, &opened);
    live::watch(&app, opened.clone());
    api::workspace(&opened).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub fn current_bundle(root: State<Root>) -> Option<String> {
    root.0
        .lock()
        .ok()
        .and_then(|r| r.clone())
        .map(|p| p.display().to_string())
}
