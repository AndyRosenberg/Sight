//! The Sight window.
//!
//! This crate is a shell: it owns a root path, registers the dialog plugin,
//! and exposes the core's five questions over IPC. It holds no rule about
//! what a bundle means, which is why the same window works unchanged
//! against `sight serve` in a browser.

mod commands;
mod state;

use std::path::PathBuf;

use state::Root;

pub fn run(start: Option<PathBuf>) {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Root::new(start))
        .invoke_handler(tauri::generate_handler![
            commands::workspace,
            commands::levels,
            commands::slice,
            commands::node,
            commands::source,
            commands::write_file,
            commands::edge,
            commands::sessions,
            commands::open_bundle,
            commands::init_bundle,
            commands::current_bundle,
            commands::cli_status,
            commands::install_cli,
        ])
        .run(tauri::generate_context!())
        .expect("the Sight window could not start");
}
