//! The socket, end to end: one process writes, another listens.
//!
//! These are the only tests that touch a real socket, and they are here
//! rather than in the unit tests because a socket is a file on disk and a
//! file on disk is what an integration test is for.

use sight_core::live;

/// A folder that is nobody's workspace, removed on the way out.
struct Temp(std::path::PathBuf);

impl Temp {
    fn new(name: &str) -> Temp {
        let dir = std::env::temp_dir().join(format!("sight-live-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".sight")).unwrap();
        Temp(dir)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_written_event_arrives_at_the_reader() {
    let temp = Temp::new("round-trip");
    let listening = live::listen(&temp.0).unwrap();
    assert!(live::bound_path(&listening).exists());

    let heard = std::thread::spawn(move || listening.next_events());
    assert!(live::emit(
        &temp.0,
        "node.changed",
        "node:editor.buffer",
        serde_json::json!({ "path": ".sight/nodes/editor/buffer/node.toml" })
    )
    .unwrap());

    let events = heard.join().unwrap();
    assert_eq!(events.len(), 1);
    let (kind, subject, payload) = &events[0];
    assert_eq!(kind, "node.changed");
    assert_eq!(subject, "node:editor.buffer");
    assert_eq!(payload["path"], ".sight/nodes/editor/buffer/node.toml");
}

#[test]
fn a_walkthrough_update_arrives_as_a_notification() {
    let temp = Temp::new("walkthrough-update");
    let listening = live::listen(&temp.0).unwrap();
    let heard = std::thread::spawn(move || listening.next_events());
    assert!(live::emit(
        &temp.0,
        "walkthrough.updated",
        "feature:004-read-the-invite-path",
        serde_json::json!({ "path": ".sight/features/004-read-the-invite-path/map.toml" })
    )
    .unwrap());

    let events = heard.join().unwrap();
    assert_eq!(events.len(), 1);
    let (kind, subject, payload) = &events[0];
    assert_eq!(kind, "walkthrough.updated");
    assert_eq!(subject, "feature:004-read-the-invite-path");
    assert_eq!(
        payload["path"],
        ".sight/features/004-read-the-invite-path/map.toml"
    );
}

#[test]
fn a_burst_arrives_in_the_order_it_was_written() {
    let temp = Temp::new("burst");
    let listening = live::listen(&temp.0).unwrap();
    // Each `sight emit` is its own connection, so the reader hears a burst
    // one connection at a time. The order is the order the writes arrived in,
    // which is the only order a reader can promise.
    let writer = std::thread::spawn({
        let root = temp.0.clone();
        move || {
            for n in 0..5 {
                live::emit(
                    &root,
                    "agent.note",
                    &format!("step:{n}"),
                    serde_json::Value::Null,
                )
                .unwrap();
            }
        }
    });
    let mut subjects = Vec::new();
    while subjects.len() < 5 {
        for (_, subject, _) in listening.next_events() {
            subjects.push(subject);
        }
    }
    writer.join().unwrap();
    assert_eq!(subjects, ["step:0", "step:1", "step:2", "step:3", "step:4"]);
}

#[test]
fn one_connection_carrying_two_lines_is_two_events() {
    let temp = Temp::new("two-lines");
    let listening = live::listen(&temp.0).unwrap();
    let path = live::socket_path(&temp.0);
    let writer = std::thread::spawn(move || {
        use interprocess::local_socket::traits::Stream as _;
        use std::io::Write as _;
        let name = {
            use interprocess::local_socket::ToFsName as _;
            path.to_fs_name::<interprocess::local_socket::GenericFilePath>()
                .unwrap()
        };
        let mut stream = interprocess::local_socket::Stream::connect(name).unwrap();
        for n in 0..2 {
            let line = format!("{{\"v\":1,\"type\":\"agent.note\",\"subject\":\"step:{n}\"}}\n");
            stream.write_all(line.as_bytes()).unwrap();
        }
        stream.flush().unwrap();
    });
    let events = listening.next_events();
    writer.join().unwrap();
    assert_eq!(events.len(), 2);
}

#[test]
fn a_reader_that_goes_away_leaves_no_socket_behind() {
    let temp = Temp::new("unlink");
    let path = live::socket_path(&temp.0);
    {
        let _listening = live::listen(&temp.0).unwrap();
        assert!(path.exists());
    }
    assert!(!path.exists(), "the socket outlived its reader");
}

#[test]
fn a_second_reader_takes_the_place_of_a_crashed_one() {
    let temp = Temp::new("crash");
    // A crash leaves the file. Binding must not care.
    std::fs::create_dir_all(live::run_dir(&temp.0)).unwrap();
    std::fs::write(live::socket_path(&temp.0), "not a socket").unwrap();
    let listening = live::listen(&temp.0).unwrap();
    assert!(live::bound_path(&listening).exists());
}

#[test]
fn a_writer_with_no_reader_does_nothing_at_all() {
    let temp = Temp::new("nobody-home");
    assert!(!live::emit(&temp.0, "agent.note", "workspace", serde_json::Value::Null).unwrap());
}
