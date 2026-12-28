//! The Sight window.
//!
//! This crate is a shell: it owns a root path, registers the dialog plugin,
//! and exposes the core's five questions over IPC. It holds no rule about
//! what a bundle means, which is why the same window works unchanged
//! against `sight serve` in a browser.

mod commands;
mod live;
mod recent;
mod state;

use std::path::PathBuf;

use state::Root;
use tauri::Manager;

pub fn run(start: Option<PathBuf>, feature: Option<String>) {
    let mut context = tauri::generate_context!();
    if let Some(feature) = feature {
        let query = format!("?feature={}", urlencoding::encode(&feature));
        for window in &mut context.config_mut().app.windows {
            window.url =
                tauri::WebviewUrl::App(std::path::PathBuf::from(format!("index.html{query}")));
        }
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Root::new(start))
        .manage(live::Live::default())
        .setup(|app| {
            // Launched from Finder there is no argument, so the window opens
            // on the bundle it opened last rather than on an empty screen.
            let root = app.state::<Root>();
            if root.is_empty() {
                if let Some(last) = recent::read(app.handle()) {
                    let _ = root.set(last);
                }
            } else if let Ok(current) = root.get() {
                // A path given on the command line is the one to remember:
                // the next double-click has to land where this launch did.
                recent::write(app.handle(), &current);
            }
            // The reader starts with the window, on whatever folder it opened
            // on. A window with no bundle has no door to open yet.
            if let Ok(root) = app.state::<Root>().get() {
                live::watch(app.handle(), root);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::workspace,
            commands::levels,
            commands::slice,
            commands::node,
            commands::feature,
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
        .build(context)
        .expect("the Sight window could not start")
        .run(|app, event| {
            // Closing the window closes the door: a socket file left behind
            // is a name the next launch has to clear, and the promise in
            // `docs/live.md` is that it is unlinked when the workspace closes.
            if let tauri::RunEvent::Exit = event {
                app.state::<live::Live>().stop();
            }
        });
}
