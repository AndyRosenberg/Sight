//! The window's only state: which bundle it is looking at.
//!
//! There is no cache, no index, no session. The root is a path, and every
//! command re-reads the folder through `sight_core::api`. That is slower
//! than remembering and it is the reason a reload always tells the truth.

use std::path::PathBuf;
use std::sync::Mutex;

use sight_core::api;

pub struct Root(pub Mutex<Option<PathBuf>>);

impl Root {
    pub fn new(start: Option<PathBuf>) -> Self {
        Root(Mutex::new(start))
    }

    /// Whether anything has been opened yet.
    pub fn is_empty(&self) -> bool {
        self.0.lock().map(|r| r.is_none()).unwrap_or(true)
    }

    /// The current bundle, or an error the frontend can show verbatim.
    pub fn get(&self) -> Result<PathBuf, String> {
        self.0
            .lock()
            .map_err(|_| "the root lock is poisoned".to_string())?
            .clone()
            .ok_or_else(|| "No bundle open.".to_string())
    }

    pub fn set(&self, path: PathBuf) -> Result<PathBuf, String> {
        // Opening is also a check: a folder that cannot be read should fail
        // here, where the message can name the folder, not later in a pane.
        api::workspace(&path).map_err(|e| format!("{e:#}"))?;
        *self
            .0
            .lock()
            .map_err(|_| "the root lock is poisoned".to_string())? = Some(path.clone());
        Ok(path)
    }
}
