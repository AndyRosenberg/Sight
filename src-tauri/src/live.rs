//! The window as a reader of live events.
//!
//! `sight emit` writes a line to a local socket; this module is the process
//! that owns the other end. It exists so the window can be told that a file
//! changed without watching the file system and without asking on a timer:
//! both of those are the wrong shape, one because it lies about *why*
//! something changed and the other because it spends a clock on a question
//! that has an answer only when it happens.
//!
//! Nothing here is trusted. An event is forwarded to the frontend as a
//! notification, and the frontend refetches through the same API a click
//! uses. If a line is lost the window is still correct; it is only older.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use sight_core::live::{self, Event};
use tauri::{AppHandle, Emitter, Manager};

/// The event name the frontend listens on.
pub const CHANNEL: &str = "sight://live";

/// The one reader this window has.
///
/// Rebinding is a stop and a start, in that order, so two sockets are never
/// open on two bundles at once — a window that answered an event meant for
/// the folder it used to look at would show the wrong thing confidently.
#[derive(Default)]
pub struct Live(Mutex<Option<Watching>>);

struct Watching {
    root: PathBuf,
    stop: Arc<AtomicBool>,
}

impl Live {
    /// Listen for this workspace, replacing whatever was being listened for.
    ///
    /// A bind failure is logged and swallowed: live mode is an improvement to
    /// reading, and a window that will not open because a socket could not be
    /// bound would be trading the product for the feature.
    pub fn watch(&self, app: AppHandle, root: PathBuf) {
        self.stop();
        let stop = Arc::new(AtomicBool::new(false));
        let listening = match live::listen(&root) {
            Ok(listening) => listening,
            Err(e) => {
                eprintln!("sight: live mode is off ({e:#})");
                return;
            }
        };
        if let Ok(mut slot) = self.0.lock() {
            *slot = Some(Watching {
                root: root.clone(),
                stop: stop.clone(),
            });
        }
        std::thread::spawn(move || {
            let mut seq = 0u64;
            while !stop.load(Ordering::Relaxed) {
                let heard = listening.next_events();
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                for (kind, subject, payload) in heard {
                    seq += 1;
                    let event = Event {
                        seq,
                        ts: live::now(),
                        kind,
                        subject,
                        payload,
                    };
                    // A window that is gone is not an error to report: the
                    // reader is the last thing to know, not the first.
                    let _ = app.emit(CHANNEL, &event);
                }
            }
            // Dropping the listener unlinks the socket, so the next launch
            // binds a fresh one instead of finding a corpse.
            drop(listening);
        });
    }

    /// Stop listening, and wake the thread so it notices.
    ///
    /// The thread is parked in `accept`, so setting a flag alone would leave
    /// it there until someone happened to emit. A connection with nothing to
    /// say is the cheapest way to say "wake up".
    pub fn stop(&self) {
        let previous = self.0.lock().ok().and_then(|mut slot| slot.take());
        if let Some(watching) = previous {
            watching.stop.store(true, Ordering::Relaxed);
            let _ = live::wake(&watching.root);
        }
    }
}

/// The reader for a window that has just been handed a bundle.
pub fn watch(app: &AppHandle, root: PathBuf) {
    app.state::<Live>().watch(app.clone(), root);
}
