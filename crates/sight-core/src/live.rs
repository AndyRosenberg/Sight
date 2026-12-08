//! Live events: one short-lived writer, one long-lived reader.
//!
//! The rule this module exists to keep is in `docs/live.md`: **files are the
//! truth, events are notifications**. An event says what changed; the reader
//! refetches and revalidates. Nothing here carries state, and nothing here is
//! allowed to become something the system depends on — if the socket is
//! missing, `emit` exits quietly and the bundle on disk is still correct.
//!
//! The direction follows the Language Server Protocol's socket transport and
//! `emacsclient`: the long-lived reader binds, the short-lived writer
//! connects, writes one line, and leaves. There is no daemon and no timer
//! anywhere in this file.
//!
//! The name is a filesystem path under `.sight/run/`, hashed from the
//! workspace so two windows on two bundles never share a socket. On Windows
//! that path becomes a named pipe, which is why the crate underneath is
//! `interprocess` rather than `std::os::unix`.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use interprocess::local_socket::traits::{Listener as _, Stream as _};
use interprocess::local_socket::{GenericFilePath, ListenerOptions, Stream, ToFsName};

/// The protocol version in the envelope. A reader that does not know this
/// number ignores the line rather than guessing what it means.
pub const V: u32 = 1;

/// One notification, as it arrives at the reader.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Event {
    /// Counts lines for this reader, starting at 1. The writer is one-shot
    /// and cannot count, so the number belongs to the reader — and a gap in
    /// it is a dropped line, which is the only thing a reader can do
    /// anything with.
    pub seq: u64,
    /// When the reader received it, in RFC 3339.
    pub ts: String,
    /// `node.changed`, `session.status`, and the rest of the table in
    /// `docs/live.md`.
    #[serde(rename = "type")]
    pub kind: String,
    /// What changed, as `node:editor.buffer` or `feature:000-base-editor`.
    pub subject: String,
    /// Anything else the writer knew. The reader may show it; it must never
    /// treat it as the new state.
    pub payload: serde_json::Value,
}

/// `.sight/run`, created on demand.
pub fn run_dir(root: &Path) -> PathBuf {
    root.join(".sight").join("run")
}

/// The longest name this module will try to bind, in bytes.
///
/// A Unix socket address is a `sockaddr_un`, whose `sun_path` is 104 bytes on
/// macOS and 108 on Linux, and the kernel counts the whole path. A bundle in
/// a deep folder would otherwise fail to open live mode for a reason nobody
/// could guess from the message.
const NAME_MAX: usize = 100;

/// The socket for this workspace: `.sight/run/<hash>.sock`.
///
/// The hash is of the canonical path, so the same bundle reached through a
/// symlink and through its real path is one socket, and two bundles with the
/// same folder name are two. The name is a hash and not the path because a
/// socket name is short, and because two workspaces must never share a door.
///
/// When the bundle sits too deep for a socket name, the same hash names a
/// socket in the system temp folder instead: the writer computes the same
/// name, so discovery still works, and nothing has to be read from a file.
pub fn socket_path(root: &Path) -> PathBuf {
    let real = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let name = format!("{:016x}.sock", hash(real.to_string_lossy().as_bytes()));
    let local = run_dir(root).join(&name);
    if local.as_os_str().len() <= NAME_MAX {
        local
    } else {
        std::env::temp_dir().join(format!("sight-{name}"))
    }
}

/// FNV-1a, 64 bit. Not a security hash: it names a socket, and the only
/// property needed is that two different folders almost never collide.
fn hash(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x1000_0000_01b3);
    }
    h
}

/// A reader that has bound the socket and is waiting for writers.
pub struct Listening {
    listener: interprocess::local_socket::Listener,
    path: PathBuf,
}

impl Listening {
    /// Wait for the next connection and hand back the events on it.
    ///
    /// A writer may send more than one line, though `sight emit` sends one.
    /// A line that is not an envelope is dropped, because a reader that
    /// panics on a stranger's bytes is a reader a stranger can kill.
    pub fn next_events(&self) -> Vec<(String, String, serde_json::Value)> {
        let mut out = Vec::new();
        let Ok(conn) = self.listener.accept() else {
            return out;
        };
        let mut line = String::new();
        let mut reader = BufReader::new(conn);
        while matches!(reader.read_line(&mut line), Ok(n) if n > 0) {
            if let Some(event) = parse(&line) {
                out.push(event);
            }
            line.clear();
        }
        out
    }
}

/// The path this reader is listening on, for a message that names it.
pub fn bound_path(listening: &Listening) -> &Path {
    &listening.path
}

impl Drop for Listening {
    fn drop(&mut self) {
        // A socket file left behind would make the next launch fail to bind
        // on Unix, where the name is a file that exists.
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Bind the socket for this workspace, replacing one left by a crash.
///
/// Binding is the reader's whole setup: no thread pool, no loop, no state.
/// The caller decides how to wait (`accept` blocks) and what to do with what
/// it gets.
pub fn listen(root: &Path) -> Result<Listening> {
    let path = socket_path(root);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("cannot create {}", dir.display()))?;
    }
    // A stale file from a crash is not a listener. Removing it before bind
    // is what makes a crash a cosmetic problem for the reader too.
    let _ = std::fs::remove_file(&path);
    let name = path
        .as_path()
        .to_fs_name::<GenericFilePath>()
        .with_context(|| format!("{} is not a socket name", path.display()))?;
    let listener = ListenerOptions::new()
        .name(name)
        .create_sync()
        .with_context(|| format!("cannot listen on {}", path.display()))?;
    // Owner-only. The socket is a door into this workspace, and on Unix the
    // mode of the file is the whole lock.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(Listening { listener, path })
}

/// Write one event. `Ok(false)` means nobody was listening.
///
/// The human not having a window open is not an error, so this returns a
/// bool rather than failing: `sight emit` exits 0 either way, and a script
/// that emits does not need to know whether anyone heard it.
pub fn emit(root: &Path, kind: &str, subject: &str, payload: serde_json::Value) -> Result<bool> {
    let path = socket_path(root);
    if !path.exists() {
        return Ok(false);
    }
    let name = path
        .as_path()
        .to_fs_name::<GenericFilePath>()
        .with_context(|| format!("{} is not a socket name", path.display()))?;
    let Ok(mut stream) = Stream::connect(name) else {
        return Ok(false);
    };
    let line = serde_json::json!({
        "v": V,
        "ts": now(),
        "type": kind,
        "subject": subject,
        "payload": payload,
    });
    stream
        .write_all(format!("{line}\n").as_bytes())
        .context("cannot write the event")?;
    stream.flush().context("cannot flush the event")?;
    Ok(true)
}

/// Wake a reader that is parked in `accept`, without saying anything.
///
/// A reader blocks waiting for a writer, so a reader told to stop has no way
/// to hear it. A connection that closes immediately is the smallest possible
/// "look again": the reader returns an empty batch and checks whether it
/// still has a job.
pub fn wake(root: &Path) -> Result<()> {
    let path = socket_path(root);
    let name = path
        .as_path()
        .to_fs_name::<GenericFilePath>()
        .with_context(|| format!("{} is not a socket name", path.display()))?;
    if let Ok(stream) = Stream::connect(name) {
        drop(stream);
    }
    Ok(())
}

/// One line of the wire, or nothing if it is not an envelope this reader
/// understands.
fn parse(line: &str) -> Option<(String, String, serde_json::Value)> {
    let value: serde_json::Value = serde_json::from_str(line).ok()?;
    let v = value.get("v")?.as_u64()?;
    if v != V as u64 {
        return None;
    }
    let kind = value.get("type")?.as_str()?.to_string();
    let subject = value.get("subject")?.as_str()?.to_string();
    let payload = value
        .get("payload")
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    Some((kind, subject, payload))
}

/// Now, in RFC 3339 with milliseconds and a `Z`.
///
/// The envelope's `ts` is for a human reading a log, not for ordering: the
/// reader's `seq` orders events, and the file's mtime orders writes.
pub fn now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_millis())
        .unwrap_or(0);
    let (y, m, d) = civil(secs.div_euclid(86_400));
    let day = secs.rem_euclid(86_400);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{millis:03}Z",
        day / 3600,
        (day % 3600) / 60,
        day % 60
    )
}

/// The same civil calendar as `time.rs`, kept here because that module
/// answers a different question (which day a session began) and a shared
/// helper between the two would be a third thing to keep in step.
fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_workspaces_do_not_share_a_socket() {
        let a = Path::new("/tmp/one");
        let b = Path::new("/tmp/two");
        assert_ne!(socket_path(a), socket_path(b));
    }

    #[test]
    fn the_socket_lives_in_the_run_folder() {
        let path = socket_path(Path::new("/tmp/one"));
        assert_eq!(path.parent().unwrap().file_name().unwrap(), "run");
        assert!(path.to_string_lossy().ends_with(".sock"));
    }

    #[test]
    fn a_deep_bundle_still_gets_a_socket_name() {
        // 104 bytes of `sun_path` is less than it looks once a temp folder
        // and a hash are in it, and a bundle nobody can open live mode on is
        // a bug with no visible cause.
        let deep = Path::new(
            "/tmp/one/two/three/four/five/six/seven/eight/nine/ten/eleven/twelve/thirteen/fourteen",
        );
        let path = socket_path(deep);
        assert!(path.as_os_str().len() <= NAME_MAX, "{}", path.display());
        assert!(path.to_string_lossy().ends_with(".sock"));
    }

    #[test]
    fn a_line_that_is_not_an_envelope_is_dropped() {
        assert!(parse("hello").is_none());
        assert!(parse("{}").is_none());
        assert!(parse(r#"{"v":99,"type":"a","subject":"b"}"#).is_none());
    }

    #[test]
    fn an_envelope_is_read() {
        let line = r#"{"v":1,"type":"node.changed","subject":"node:editor.buffer","payload":{"path":"x"}}"#;
        let (kind, subject, payload) = parse(line).unwrap();
        assert_eq!(kind, "node.changed");
        assert_eq!(subject, "node:editor.buffer");
        assert_eq!(payload["path"], "x");
    }

    #[test]
    fn a_missing_payload_is_not_a_missing_event() {
        let line = r#"{"v":1,"type":"check.completed","subject":"workspace"}"#;
        let (kind, _, payload) = parse(line).unwrap();
        assert_eq!(kind, "check.completed");
        assert!(payload.is_null());
    }

    #[test]
    fn the_stamp_has_the_shape_a_log_reader_expects() {
        let stamp = now();
        assert_eq!(stamp.len(), 24, "{stamp}");
        assert!(stamp.ends_with('Z'));
        assert_eq!(&stamp[4..5], "-");
        assert_eq!(&stamp[10..11], "T");
    }

    #[test]
    fn emitting_with_no_reader_is_not_an_error() {
        let dir = std::env::temp_dir().join("sight-emit-no-reader");
        std::fs::create_dir_all(&dir).unwrap();
        assert!(!emit(&dir, "agent.note", "workspace", serde_json::Value::Null).unwrap());
    }
}
