//! The verbs a person types.
//!
//! `sight show <id>` reads its argument as a name. The usage line says so,
//! and for a while the binary read it as a folder instead, so the one
//! command the docs give for inspecting a node failed on every bundle.

use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_sight");

struct Fixture {
    dir: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Fixture {
        let dir = std::env::temp_dir().join(format!("sight-verbs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".sight/nodes/a/one")).unwrap();
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join(".sight/workspace.toml"),
            "schema = 1\nname = \"fixture\"\n\n[code]\nroots = [\"src\"]\n",
        )
        .unwrap();
        std::fs::write(dir.join("src/a.rs"), "fn go() {}\n").unwrap();
        std::fs::write(
            dir.join(".sight/nodes/a/node.toml"),
            "schema = 1\nid = \"a\"\nkind = \"domain\"\ntitle = \"A\"\nsummary = \"A subject.\"\n",
        )
        .unwrap();
        std::fs::write(
            dir.join(".sight/nodes/a/story.md"),
            "This domain exists because a smaller version could not say what it does.\n",
        )
        .unwrap();
        std::fs::write(
            dir.join(".sight/nodes/a/one/node.toml"),
            "schema = 1\nid = \"a.one\"\nkind = \"module\"\ntitle = \"One\"\nsummary = \"A subject.\"\n\n[[anchors]]\npath = \"src/a.rs\"\nsymbol = \"function:go\"\n",
        )
        .unwrap();
        std::fs::write(
            dir.join(".sight/nodes/a/one/story.md"),
            "This module exists because a smaller version could not say what it does.\n",
        )
        .unwrap();
        Fixture { dir }
    }

    fn repo(&self) -> &Path {
        &self.dir
    }

    /// Declare a walk, the way an agent would: two ids, both real.
    fn walk(&self, entry: &str, root: &str) -> &Self {
        let file = self.dir.join(".sight/workspace.toml");
        let mut text = std::fs::read_to_string(&file).unwrap();
        text.push_str(&format!(
            "\n[walk]\nentry = \"{entry}\"\nroot = \"{root}\"\n"
        ));
        std::fs::write(&file, text).unwrap();
        self
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn run(cwd: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(BIN)
        .args(args)
        .current_dir(cwd)
        .output()
        .unwrap();
    let mut text = String::from_utf8_lossy(&out.stdout).to_string();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    (out.status.success(), text)
}

#[test]
fn show_reads_its_argument_as_a_node_id() {
    let f = Fixture::new("by-id");
    let (ok, text) = run(f.repo(), &["show", "a.one"]);
    assert!(ok, "{text}");
    assert!(text.contains("a.one"), "{text}");
}

#[test]
fn show_accepts_the_folder_before_the_id() {
    let f = Fixture::new("by-folder");
    let dir = f.repo().display().to_string();
    let (ok, text) = run(Path::new("/"), &["show", &dir, "a.one"]);
    assert!(ok, "{text}");
    assert!(text.contains("a.one"), "{text}");
}

#[test]
fn show_names_a_node_it_cannot_find() {
    let f = Fixture::new("missing");
    let (ok, text) = run(f.repo(), &["show", "a.two"]);
    assert!(!ok);
    assert!(text.contains("no node `a.two`"), "{text}");
}

#[test]
fn help_is_a_verb_and_a_flag() {
    let f = Fixture::new("help");
    for args in [["help"], ["--help"], ["-h"]] {
        let (ok, text) = run(f.repo(), &args);
        assert!(ok, "{args:?}: {text}");
        assert!(text.contains("sight check [path]"), "{args:?}: {text}");
    }
}

#[test]
fn an_unknown_verb_is_an_error_that_shows_the_list() {
    let f = Fixture::new("unknown");
    let (ok, text) = run(f.repo(), &["frobnicate"]);
    assert!(!ok);
    assert!(text.contains("unknown command"), "{text}");
    assert!(text.contains("sight check [path]"), "{text}");
}

#[test]
fn view_flow_walks_from_a_named_start() {
    // `--from entry` is the name the bundle declares, so a caller does not
    // have to know the id to ask the question the window asks.
    let f = Fixture::new("from-entry");
    f.walk("a.one", "a");
    // The default level draws domains, so the walk starts at the domain the
    // click lives in. Asking for level two starts at the click itself.
    let (ok, text) = run(f.repo(), &["view", "flow", "--from", "entry", "--json"]);
    assert!(ok, "{text}");
    assert!(text.contains("\"origin\":\"a\""), "{text}");

    let (ok, text) = run(
        f.repo(),
        &["view", "flow", "--from", "entry", "--level", "2", "--json"],
    );
    assert!(ok, "{text}");
    assert!(text.contains("\"origin\":\"a.one\""), "{text}");
    assert!(text.contains("\"distance\":0"), "{text}");
}

#[test]
fn a_bundle_with_no_walk_says_so_instead_of_drawing_nothing() {
    let f = Fixture::new("no-walk-flag");
    let (ok, text) = run(f.repo(), &["view", "flow", "--from", "entry"]);
    assert!(!ok, "{text}");
    assert!(text.contains("declares no walk"), "{text}");
}

#[test]
fn version_answers_the_first_question_after_a_download() {
    let f = Fixture::new("version");
    let (ok, text) = run(f.repo(), &["--version"]);
    assert!(ok, "{text}");
    assert!(text.starts_with("sight "), "{text}");
    assert!(text.contains(env!("CARGO_PKG_VERSION")), "{text}");
}
