//! The checks that stop a bundle from lying.
//!
//! Each test here is a bug a real bundle shipped: an anchor whose name was
//! not in the file, an anchor that climbed out of the workspace, a
//! condition with no story behind it, and a setting nothing read. All four
//! looked green and did nothing.

use std::path::{Path, PathBuf};

use sight_core::model::Severity;

struct Fixture {
    dir: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Fixture {
        let dir = std::env::temp_dir().join(format!("sight-check-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".sight/nodes")).unwrap();
        std::fs::write(
            dir.join(".sight/workspace.toml"),
            "schema = 1\nname = \"fixture\"\n\n[code]\nroots = [\"src\"]\n\n[vocabulary]\nedge_kinds = [\"calls\", \"reads\"]\n",
        )
        .unwrap();
        Fixture { dir }
    }

    fn repo(&self) -> &Path {
        &self.dir
    }

    fn file(&self, path: &str, text: &str) -> &Self {
        let full = self.dir.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
        self
    }

    fn node(&self, id: &str, kind: &str, extra: &str) -> &Self {
        let dir = self.dir.join(".sight/nodes").join(id.replace('.', "/"));
        std::fs::create_dir_all(&dir).unwrap();
        let mut toml = format!(
            "schema = 1\nid = \"{id}\"\nkind = \"{kind}\"\ntitle = \"{}\"\nsummary = \"A subject.\"\n",
            id.replace('.', " ")
        );
        toml.push_str(extra);
        std::fs::write(dir.join("node.toml"), toml).unwrap();
        std::fs::write(
            dir.join("story.md"),
            "This part exists because a smaller version could not say what it does.\n",
        )
        .unwrap();
        self
    }

    fn map(&self, domain: &str, body: &str) -> &Self {
        let dir = self.dir.join(".sight/nodes").join(domain);
        std::fs::write(dir.join("map.toml"), format!("schema = 1\n{body}")).unwrap();
        self
    }

    fn edge_story(&self, domain: &str, id: &str) -> &Self {
        let dir = self.dir.join(".sight/nodes").join(domain).join("edges");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(format!("{id}.md")),
            "The arrow is here because the caller has already checked the owner.\n",
        )
        .unwrap();
        self
    }

    fn workspace_toml(&self, text: &str) -> &Self {
        std::fs::write(self.dir.join(".sight/workspace.toml"), text).unwrap();
        self
    }

    fn codes(&self) -> Vec<(Severity, &'static str)> {
        sight_core::open(&self.dir)
            .unwrap()
            .diagnostics
            .into_iter()
            .map(|d| (d.severity, d.code))
            .collect()
    }

    fn has(&self, severity: Severity, code: &str) -> bool {
        self.codes()
            .iter()
            .any(|(s, c)| *s == severity && *c == code)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn a_symbol_that_is_not_in_the_file_is_a_warning() {
    let f = Fixture::new("symbol-gone");
    f.file("src/a.rb", "class Loader\n  def call\n  end\nend\n")
        .node("a", "domain", "")
        .node(
            "a.one",
            "module",
            "\n[[anchors]]\npath = \"src/a.rb\"\nsymbol = \"method:run\"\n",
        );

    assert!(f.has(Severity::Warning, "anchor.symbol"));
}

#[test]
fn a_symbol_that_is_there_says_nothing() {
    let f = Fixture::new("symbol-found");
    f.file("src/a.rb", "class Loader\n  def call\n  end\nend\n")
        .node("a", "domain", "")
        .node(
            "a.one",
            "module",
            "\n[[anchors]]\npath = \"src/a.rb\"\nsymbol = \"method:call\"\n",
        );

    assert!(!f.has(Severity::Warning, "anchor.symbol"));
}

#[test]
fn a_planned_anchor_promises_the_name_and_is_not_checked() {
    let f = Fixture::new("symbol-planned");
    f.file("src/a.rb", "class Loader\nend\n")
        .node("a", "domain", "")
        .node(
            "a.one",
            "module",
            "\n[[anchors]]\npath = \"src/a.rb\"\nsymbol = \"method:run\"\nplanned = true\n",
        );

    assert!(!f.has(Severity::Warning, "anchor.symbol"));
}

#[test]
fn a_decl_anchor_names_a_shape_not_a_word() {
    let f = Fixture::new("decl");
    f.file("src/a.rb", "class Loader\nend\n")
        .node("a", "domain", "")
        .node(
            "a.one",
            "module",
            "\n[[anchors]]\npath = \"src/a.rb\"\nsymbol = \"decl:class\"\n",
        );

    assert!(!f.has(Severity::Warning, "anchor.symbol"));
}

#[test]
fn an_anchor_that_climbs_out_of_the_workspace_is_an_error() {
    let f = Fixture::new("outside");
    f.node("a", "domain", "").node(
        "a.one",
        "module",
        "\n[[anchors]]\npath = \"../other/app/user.rb\"\n",
    );

    assert!(f.has(Severity::Error, "anchor.outside"));
}

#[test]
fn a_condition_with_no_story_is_a_warning() {
    let f = Fixture::new("when-bare");
    f.file("src/a.rs", "fn go() {}\n")
        .node(
            "a",
            "domain",
            "\n[[anchors]]\npath = \"src/a.rs\"\nsymbol = \"function:go\"\n",
        )
        .node("a.one", "module", "\n[[anchors]]\npath = \"src/a.rs\"\nsymbol = \"function:go\"\n")
        .node("a.two", "module", "\n[[anchors]]\npath = \"src/a.rs\"\nsymbol = \"function:go\"\n")
        .map(
            "a",
            "[[edges]]\nfrom = \"a.one\"\nto = \"a.two\"\nkind = \"calls\"\nwhen = \"When the caller is signed in\"\n",
        );

    assert!(f.has(Severity::Warning, "edge.when_no_story"));
}

#[test]
fn a_condition_with_a_story_says_nothing() {
    let f = Fixture::new("when-story");
    f.file("src/a.rs", "fn go() {}\n")
        .node(
            "a",
            "domain",
            "\n[[anchors]]\npath = \"src/a.rs\"\nsymbol = \"function:go\"\n",
        )
        .node("a.one", "module", "\n[[anchors]]\npath = \"src/a.rs\"\nsymbol = \"function:go\"\n")
        .node("a.two", "module", "\n[[anchors]]\npath = \"src/a.rs\"\nsymbol = \"function:go\"\n")
        .map(
            "a",
            "[[edges]]\nfrom = \"a.one\"\nto = \"a.two\"\nkind = \"calls\"\nid = \"signed-in\"\nwhen = \"When the caller is signed in\"\n",
        )
        .edge_story("a", "signed-in");

    assert!(!f.has(Severity::Warning, "edge.when_no_story"));
}

#[test]
fn a_setting_nothing_reads_is_a_warning() {
    let f = Fixture::new("unknown-key");
    f.workspace_toml(
        "schema = 1\nname = \"fixture\"\nroots = [\"src\"]\n\n[budgets]\nnode = 250\n\n[vocabulary]\nedge_kinds = [\"calls\"]\n",
    )
    .file("src/a.rs", "fn go() {}\n")
    .node("a", "domain", "")
    .node(
        "a.one",
        "module",
        "\n[[anchors]]\npath = \"src/a.rs\"\nsymbol = \"function:go\"\n",
    );

    let keys: Vec<String> = sight_core::open(f.repo()).unwrap().unknown_keys;
    assert_eq!(keys, vec!["budgets".to_string(), "roots".to_string()]);
    assert!(f.has(Severity::Warning, "workspace.unknown_key"));
}

#[test]
fn a_domain_needs_a_story_like_every_other_node() {
    let f = Fixture::new("domain-story");
    f.file("src/a.rs", "fn go() {}\n")
        .node("a", "domain", "")
        .node(
            "a.one",
            "module",
            "\n[[anchors]]\npath = \"src/a.rs\"\nsymbol = \"function:go\"\n",
        );
    std::fs::remove_file(f.repo().join(".sight/nodes/a/story.md")).unwrap();

    assert!(f.has(Severity::Error, "node.story"));
}

#[test]
fn a_session_started_by_the_app_keeps_its_date() {
    // `session start` writes `started_unix`; the loader used to read a key
    // called `started` and nothing else, so every session the app created
    // arrived with no date at all.
    let f = Fixture::new("session-date");
    let dir = f.repo().join(".sight/sessions/001-the-first");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("session.toml"),
        "schema = 1\nid = \"001-the-first\"\ntitle = \"The first\"\nstatus = \"closed\"\nbase = \"abc1234\"\nstarted_unix = 1796308800\n",
    )
    .unwrap();
    std::fs::write(dir.join("story.md"), "## What changed\n\nOne thing.\n").unwrap();

    let ws = sight_core::open(f.repo()).unwrap();
    assert_eq!(ws.sessions[0].started.as_deref(), Some("2026-12-03"));
}

#[test]
fn a_walk_that_names_a_node_that_is_not_there_is_an_error() {
    let f = Fixture::new("walk-unknown");
    f.node("a", "domain", "")
        .node("a.one", "module", "")
        .map(
            "a",
            "\n[[nodes]]\nid = \"a\"\n\n[[nodes]]\nid = \"a.one\"\n\n[[edges]]\nfrom = \"a\"\nto = \"a.one\"\nkind = \"calls\"\n",
        )
        .workspace_toml(
            "schema = 1\nname = \"fixture\"\n\n[code]\nroots = [\"src\"]\n\n[vocabulary]\nedge_kinds = [\"calls\", \"reads\"]\n\n[walk]\nentry = \"a.two\"\nroot = \"a.one\"\n",
        );

    // `a.two` was never written; `a.one` is fine. One error, not two.
    assert!(f.has(Severity::Error, "walk.unknown"));
    let unknown: Vec<_> = f
        .codes()
        .into_iter()
        .filter(|(_, c)| *c == "walk.unknown")
        .collect();
    assert_eq!(unknown.len(), 1);
}

#[test]
fn a_walk_that_names_real_nodes_says_nothing() {
    let f = Fixture::new("walk-fine");
    f.node("a", "domain", "")
        .node("a.one", "module", "")
        .map(
            "a",
            "\n[[nodes]]\nid = \"a\"\n\n[[nodes]]\nid = \"a.one\"\n\n[[edges]]\nfrom = \"a\"\nto = \"a.one\"\nkind = \"calls\"\n",
        )
        .workspace_toml(
            "schema = 1\nname = \"fixture\"\n\n[code]\nroots = [\"src\"]\n\n[vocabulary]\nedge_kinds = [\"calls\", \"reads\"]\n\n[walk]\nentry = \"a.one\"\nroot = \"a\"\n",
        );

    assert!(!f.has(Severity::Error, "walk.unknown"));
    assert!(!f.has(Severity::Warning, "workspace.unknown_key"));
}

#[test]
fn an_edge_anchor_lands_where_a_node_anchor_would() {
    let f = Fixture::new("edge-anchor");
    f.file("src/a.rb", "class Loader\n  def call\n  end\nend\n")
        .node("a", "domain", "")
        .node(
            "a.one",
            "module",
            "\n[[anchors]]\npath = \"src/a.rb\"\nsymbol = \"class:Loader\"\n",
        )
        .node(
            "a.two",
            "module",
            "\n[[anchors]]\npath = \"src/a.rb\"\nsymbol = \"method:call\"\n",
        )
        .map(
            "a",
            "[[nodes]]\nid = \"a.one\"\n\n[[nodes]]\nid = \"a.two\"\n\n[[edges]]\nfrom = \"a.one\"\nto = \"a.two\"\nkind = \"calls\"\nid = \"branch\"\nwhen = \"When the loader is asked\"\n\n[[edges.anchors]]\npath = \"src/a.rb\"\nsymbol = \"method:run\"\n",
        )
        .edge_story("a", "branch");

    // The same rules, so the same warning: a condition that points at a name
    // the file does not have opens at line one, which reads as a bug in the
    // app rather than a typo in the map.
    assert!(f.has(Severity::Warning, "anchor.symbol"));
}

#[test]
fn an_edge_anchor_outside_the_workspace_is_an_error() {
    let f = Fixture::new("edge-anchor-outside");
    f.node("a", "domain", "")
        .node(
            "a.one",
            "module",
            "\n[[anchors]]\npath = \"src/a.rb\"\n",
        )
        .node("a.two", "module", "\n[[anchors]]\npath = \"src/a.rb\"\n")
        .file("src/a.rb", "def call\nend\n")
        .map(
            "a",
            "[[nodes]]\nid = \"a.one\"\n\n[[nodes]]\nid = \"a.two\"\n\n[[edges]]\nfrom = \"a.one\"\nto = \"a.two\"\nkind = \"calls\"\nid = \"branch\"\nwhen = \"When the loader is asked\"\n\n[[edges.anchors]]\npath = \"../outside.rb\"\n",
        )
        .edge_story("a", "branch");

    assert!(f.has(Severity::Error, "anchor.outside"));
}
