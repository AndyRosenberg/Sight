//! The event channel has one name, and this is where it is checked.
//!
//! The writer of the name is Rust (`src-tauri/src/live.rs`) and the reader is
//! TypeScript (`src/lib/bridge.ts`), and neither can import the other. Two
//! hand-kept copies of a string agree on the day they are written and drift
//! the day after — and the failure is silent, because a listener on a name
//! nobody emits is indistinguishable from a workspace where nothing changes.
//!
//! So the test reads both files and compares them to each other, not to a
//! third copy kept here.

use std::fs;

fn read(rel: &str) -> String {
    let path = format!("{}/../../{rel}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

/// The one string literal on the line that declares the channel, in either
/// language: `pub const CHANNEL: &str = "…"` or `listen<…>("…")`.
fn channel_in(source: &str) -> Option<String> {
    for line in source.lines() {
        if !(line.contains("CHANNEL") || line.contains("listen<")) {
            continue;
        }
        let mut quotes = line.match_indices('"');
        if let (Some((start, _)), Some((end, _))) = (quotes.next(), quotes.next()) {
            return Some(line[start + 1..end].to_string());
        }
    }
    None
}

#[test]
fn the_app_and_the_window_listen_on_one_name() {
    let rust =
        channel_in(&read("src-tauri/src/live.rs")).expect("src-tauri/src/live.rs names no channel");
    let ts = channel_in(&read("src/lib/bridge.ts")).expect("src/lib/bridge.ts names no channel");
    assert_eq!(
        rust, ts,
        "the window listens on `{ts}` and the app emits on `{rust}`; nobody would ever hear anything"
    );
}

#[test]
fn the_channel_is_namespaced_so_it_cannot_collide_with_a_dom_event() {
    let rust = channel_in(&read("src-tauri/src/live.rs")).expect("no channel");
    assert!(
        rust.contains("://"),
        "`{rust}` looks like a DOM event name; a Tauri channel is namespaced"
    );
}
