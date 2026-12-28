//! Fixture bundles, built on disk, read the way the app reads them.
//!
//! These are the rules the format promises, written as files rather than
//! as structs, because the thing being tested is whether a folder of text
//! produces the map we say it does. A test that builds a `Workspace` in
//! memory would pass while the loader was broken.

use std::path::{Path, PathBuf};

use sight_core::api;
use sight_core::model::Severity;

/// A bundle in a fresh folder, removed when the test ends.
struct Fixture {
    dir: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Fixture {
        Fixture::at(std::env::temp_dir().join(format!("sight-test-{name}-{}", std::process::id())))
    }

    fn at(dir: std::path::PathBuf) -> Fixture {
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".sight/nodes")).unwrap();
        std::fs::write(
            dir.join(".sight/workspace.toml"),
            "schema = 1\nname = \"fixture\"\n\n[code]\nroots = [\"src\"]\n\n[vocabulary]\nedge_kinds = [\"calls\", \"reads\", \"writes\", \"feeds\"]\n",
        )
        .unwrap();
        Fixture { dir }
    }

    fn repo(&self) -> &Path {
        &self.dir
    }

    /// One node: a folder with a `node.toml` and a story that passes lint.
    fn node(&self, id: &str, kind: &str, anchor: Option<&str>) -> &Self {
        let dir = self.dir.join(".sight/nodes").join(id.replace('.', "/"));
        std::fs::create_dir_all(&dir).unwrap();
        let mut toml = format!(
            "schema = 1\nid = \"{id}\"\nkind = \"{kind}\"\ntitle = \"{}\"\nsummary = \"A subject.\"\n",
            id.replace('.', " ")
        );
        if let Some(path) = anchor {
            toml.push_str(&format!("\n[[anchors]]\npath = \"{path}\"\n"));
        }
        std::fs::write(dir.join("node.toml"), toml).unwrap();
        std::fs::write(
            dir.join("story.md"),
            "This part exists because a smaller version could not say what it does.\n",
        )
        .unwrap();
        self
    }

    fn file(&self, path: &str) -> &Self {
        let full = self.dir.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, "// fixture\n").unwrap();
        self
    }

    fn story(&self, id: &str, text: &str) -> &Self {
        let dir = self.dir.join(".sight/nodes").join(id.replace('.', "/"));
        std::fs::write(dir.join("story.md"), text).unwrap();
        self
    }

    fn map(&self, domain: &str, body: &str) -> &Self {
        let dir = self.dir.join(".sight/nodes").join(domain);
        std::fs::write(dir.join("map.toml"), format!("schema = 1\n{body}")).unwrap();
        self
    }

    /// The two ends of the workspace's own story.
    fn walk(&self, entry: &str, root: &str) -> &Self {
        let path = self.dir.join(".sight/workspace.toml");
        let mut text = std::fs::read_to_string(&path).unwrap();
        text.push_str(&format!(
            "\n[walk]\nentry = \"{entry}\"\nroot = \"{root}\"\n"
        ));
        std::fs::write(path, text).unwrap();
        self
    }

    /// One feature: a story, a beat, and a map that names the parts it is about.
    fn feature(&self, id: &str, map: &str) -> &Self {
        let dir = self.dir.join(".sight/features").join(id);
        std::fs::create_dir_all(dir.join("beats")).unwrap();
        std::fs::write(
            dir.join("feature.toml"),
            format!("schema = 1\nid = \"{id}\"\nkind = \"feature\"\ntitle = \"A change\"\nobjective = \"Make one thing work.\"\nstatus = \"shipped\"\n"),
        )
        .unwrap();
        std::fs::write(dir.join("map.toml"), format!("schema = 1\n{map}")).unwrap();
        std::fs::write(
            dir.join("story.md"),
            "## Before\n\nOne thing.\n\n## Pressure\n\nTwo.\n\n## Decision\n\nThree.\n\n## Cost\n\nFour.\n",
        )
        .unwrap();
        std::fs::write(dir.join("beats/01-one.md"), "The first beat.\n").unwrap();
        self
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn codes(fixture: &Fixture) -> Vec<(Severity, &'static str)> {
    sight_core::open(fixture.repo())
        .unwrap()
        .diagnostics
        .into_iter()
        .map(|d| (d.severity, d.code))
        .collect()
}

fn has(fixture: &Fixture, severity: Severity, code: &str) -> bool {
    codes(fixture)
        .iter()
        .any(|(s, c)| *s == severity && *c == code)
}

#[test]
fn a_clean_bundle_has_nothing_to_say() {
    let f = Fixture::new("clean");
    f.file("src/a.rs")
        .node("a", "domain", None)
        .node("a.one", "module", Some("src/a.rs"));

    assert_eq!(codes(&f), vec![]);
}

#[test]
fn a_domain_needs_no_anchor_but_a_module_does() {
    let f = Fixture::new("anchors");
    f.file("src/a.rs")
        .node("a", "domain", None)
        .node("a.one", "module", None);

    assert!(has(&f, Severity::Error, "anchor.missing"));
}

#[test]
fn an_anchor_to_a_file_that_is_not_there_is_an_error() {
    let f = Fixture::new("missing-anchor");
    f.node("a", "domain", None)
        .node("a.one", "module", Some("src/gone.rs"));

    assert!(has(&f, Severity::Error, "anchor.path"));
}

#[test]
fn a_planned_anchor_that_now_resolves_is_a_warning() {
    let f = Fixture::new("built");
    f.file("src/a.rs").node("a", "domain", None);
    let dir = f.repo().join(".sight/nodes/a/one");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("node.toml"),
        "schema = 1\nid = \"a.one\"\nkind = \"module\"\ntitle = \"One\"\nsummary = \"A subject.\"\n\n[[anchors]]\npath = \"src/a.rs\"\nplanned = true\n",
    )
    .unwrap();
    std::fs::write(dir.join("story.md"), "A short reason.\n").unwrap();

    assert!(has(&f, Severity::Warning, "anchor.built"));
}

#[test]
fn a_map_edge_to_a_node_that_does_not_exist_is_an_error() {
    let f = Fixture::new("edge");
    f.file("src/a.rs")
        .node("a", "domain", None)
        .node("a.one", "module", Some("src/a.rs"))
        .map("a", "\n[[nodes]]\nid = \"a.one\"\n\n[[edges]]\nfrom = \"a.one\"\nto = \"a.two\"\nkind = \"calls\"\n");

    assert!(has(&f, Severity::Error, "map.edge.unknown"));
}

#[test]
fn an_edge_kind_outside_the_vocabulary_is_an_error() {
    let f = Fixture::new("kind");
    f.file("src/a.rs")
        .node("a", "domain", None)
        .node("a.one", "module", Some("src/a.rs"))
        .node("a.two", "module", Some("src/a.rs"))
        .map("a", "\n[[nodes]]\nid = \"a.one\"\n\n[[nodes]]\nid = \"a.two\"\n\n[[edges]]\nfrom = \"a.one\"\nto = \"a.two\"\nkind = \"vibes\"\n");

    assert!(has(&f, Severity::Error, "map.edge.kind"));
}

#[test]
fn a_banned_phrase_is_an_error_not_a_suggestion() {
    let f = Fixture::new("prose");
    f.file("src/a.rs")
        .node("a", "domain", None)
        .node("a.one", "module", Some("src/a.rs"));
    f.story(
        "a.one",
        "This module is responsible for keeping the buffer honest.\n",
    );

    assert!(has(&f, Severity::Error, "prose.banned"));
}

#[test]
fn a_story_over_budget_is_an_error() {
    let f = Fixture::new("budget");
    f.file("src/a.rs")
        .node("a", "domain", None)
        .node("a.one", "module", Some("src/a.rs"));
    let long = "word ".repeat(400);
    f.story("a.one", &long);

    assert!(has(&f, Severity::Error, "prose.budget"));
}

#[test]
fn levels_coarsen_by_id_depth_and_keep_every_node() {
    let f = Fixture::new("levels");
    f.file("src/a.rs");
    for domain in ["a", "b"] {
        f.node(domain, "domain", None);
        for module in ["one", "two"] {
            f.node(&format!("{domain}.{module}"), "module", Some("src/a.rs"));
        }
    }

    let rows = api::levels(f.repo()).unwrap();
    assert_eq!(rows.len(), 2, "two depths, two levels");
    assert_eq!(rows[0].level, 1);
    assert_eq!(rows[0].nodes, 2);
    assert_eq!(rows[1].level, 2);
    // A level shows everything down to that depth, so the two domains are
    // still drawn inside level 2 rather than replaced by their children.
    assert_eq!(rows[1].nodes, 6);
    assert!(rows[0].default, "the first level is the default");
}

#[test]
fn a_slice_drops_the_folder_whose_children_it_draws() {
    let f = Fixture::new("slice");
    f.file("src/a.rs");
    f.node("a", "domain", None);
    for module in ["one", "two"] {
        f.node(&format!("a.{module}"), "module", Some("src/a.rs"));
    }

    let slice = api::slice(
        f.repo(),
        api::SliceQuery {
            level: 2,
            scope: None,
            feature: None,
            limit: None,
            from: None,
            direction: None,
        },
    )
    .unwrap();

    // Nothing is drawn inside anything. A folder whose children are drawn is
    // the filing system, not a step, so it is not drawn at all — and every
    // relation between the steps that remain is still an arrow.
    assert!(
        !slice.nodes.iter().any(|n| n.id == "a"),
        "the folder is not a box"
    );

    let boxes: Vec<&_> = slice
        .nodes
        .iter()
        .filter(|n| n.id.starts_with("a."))
        .collect();
    assert_eq!(boxes.len(), 2, "both children are drawn");
    for (i, one) in boxes.iter().enumerate() {
        for other in &boxes[i + 1..] {
            let apart = one.x + one.w <= other.x
                || other.x + other.w <= one.x
                || one.y + one.h <= other.y
                || other.y + other.h <= one.y;
            assert!(apart, "{} and {} overlap", one.id, other.id);
        }
    }
}

#[test]
fn a_leaf_carries_the_path_its_story_talks_about() {
    let f = Fixture::new("path");
    f.file("src/a.rs")
        .node("a", "domain", None)
        .node("a.one", "module", Some("src/a.rs"));

    let slice = api::slice(
        f.repo(),
        api::SliceQuery {
            level: 2,
            scope: Some("a".into()),
            feature: None,
            limit: None,
            from: None,
            direction: None,
        },
    )
    .unwrap();

    let leaf = slice.nodes.iter().find(|n| n.id == "a.one").unwrap();
    assert_eq!(leaf.path, "src/a.rs");
}

// --- edges, sessions, and the first sentence -------------------------------

/// A story that opens with a formula could open any other document, which
/// is the test for a buried lede.
#[test]
fn a_story_that_opens_with_a_formula_is_an_error() {
    let f = Fixture::new("lede");
    f.node("a", "domain", None);
    f.story(
        "a",
        "This module explains what the part does and why it exists.\n",
    );

    let diags = api::workspace(f.repo()).unwrap().diagnostics;
    assert!(
        diags
            .iter()
            .any(|d| d.code == "prose.buries" && d.severity == Severity::Error),
        "{diags:#?}"
    );
}

/// The summary is already on screen above the story. A first sentence that
/// repeats it spends the only line the reader is guaranteed to read.
#[test]
fn a_story_that_restates_its_summary_is_a_warning() {
    let f = Fixture::new("restates");
    f.node("a", "domain", None);
    // A three-word summary is too short to be restated, so this fixture
    // writes a real one: the rule only fires when the reader has already
    // read something substantial above the story.
    let dir = f.repo().join(".sight/nodes/a");
    std::fs::write(
        dir.join("node.toml"),
        "schema = 1\nid = \"a\"\nkind = \"domain\"\ntitle = \"A\"\nsummary = \"Bounded selection, subject, objective, and the diff for an agent.\"\n",
    )
    .unwrap();
    f.story(
        "a",
        "Bounded selection, subject, objective, and the diff is what this produces, and the sentence says nothing else.\n",
    );

    let diags = api::workspace(f.repo()).unwrap().diagnostics;
    assert!(
        diags.iter().any(|d| d.code == "prose.restates"),
        "{diags:#?}"
    );
}

#[test]
fn a_named_edge_needs_its_story() {
    let f = Fixture::new("edge-missing");
    f.node("a", "domain", None);
    f.node("a.one", "module", None);
    f.node("a.two", "module", None);
    f.map(
        "a",
        "[[nodes]]\nid = \"a.one\"\n\n[[nodes]]\nid = \"a.two\"\n\n[[edges]]\nfrom = \"a.one\"\nto = \"a.two\"\nkind = \"calls\"\nid = \"one-calls-two\"\n",
    );

    let diags = api::workspace(f.repo()).unwrap().diagnostics;
    assert!(
        diags.iter().any(|d| d.code == "edge.no_story"),
        "{diags:#?}"
    );

    f.file(".sight/nodes/a/edges/one-calls-two.md");
    let diags = api::workspace(f.repo()).unwrap().diagnostics;
    assert!(
        !diags.iter().any(|d| d.code == "edge.no_story"),
        "{diags:#?}"
    );
}

#[test]
fn an_edge_story_nobody_points_at_is_a_warning() {
    let f = Fixture::new("edge-orphan");
    f.node("a", "domain", None);
    f.map("a", "");
    f.file(".sight/nodes/a/edges/gone.md");

    let diags = api::workspace(f.repo()).unwrap().diagnostics;
    assert!(diags.iter().any(|d| d.code == "edge.orphan"), "{diags:#?}");
}

/// "What is this change part of" has one answer, so two active sessions is
/// not a preference, it is a contradiction.
#[test]
fn only_one_session_may_be_active() {
    let f = Fixture::new("sessions");
    f.node("a", "domain", None);
    for id in ["001-one", "002-two"] {
        let dir = f.repo().join(".sight/sessions").join(id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("session.toml"),
            format!("schema = 1\nid = \"{id}\"\ntitle = \"{id}\"\nstatus = \"active\"\nbase = \"abc1234\"\n"),
        )
        .unwrap();
        std::fs::write(
            dir.join("story.md"),
            "The work went one way and then the other, which is why it is two sessions.\n",
        )
        .unwrap();
    }

    let diags = api::workspace(f.repo()).unwrap().diagnostics;
    assert!(
        diags.iter().any(|d| d.code == "session.multiple_active"),
        "{diags:#?}"
    );
}

#[test]
fn a_closed_session_without_a_story_is_a_warning() {
    let f = Fixture::new("session-story");
    f.node("a", "domain", None);
    let dir = f.repo().join(".sight/sessions/001-quiet");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("session.toml"),
        "schema = 1\nid = \"001-quiet\"\ntitle = \"Quiet\"\nstatus = \"closed\"\nbase = \"abc1234\"\n",
    )
    .unwrap();

    let diags = api::workspace(f.repo()).unwrap().diagnostics;
    assert!(
        diags.iter().any(|d| d.code == "session.no_story"),
        "{diags:#?}"
    );
}

#[test]
fn a_bundle_with_no_nodes_still_answers_every_question() {
    // The first thing a stranger sees is an empty repository: `sight init`
    // writes a workspace file and nothing else. Every door has to open onto
    // an empty room rather than onto a panic, because a crash here is the
    // difference between "nothing is mapped yet" and "this app is broken".
    let f = Fixture::new("empty");

    let ws = api::workspace(f.repo()).unwrap();
    assert!(ws.diagnostics.is_empty(), "{:#?}", ws.diagnostics);

    let slice = api::slice(f.repo(), api::SliceQuery::default()).unwrap();
    assert!(slice.nodes.is_empty());
    assert!(slice.edges.is_empty());
    assert_eq!(slice.bounds.w, 0.0);
    assert_eq!(slice.bounds.h, 0.0);
    assert_eq!(slice.total, 0);

    // Structure mode asks a different layout the same empty question.
    let structural = api::slice(
        f.repo(),
        api::SliceQuery {
            ..Default::default()
        },
    )
    .unwrap();
    assert!(structural.nodes.is_empty());

    assert!(api::sessions(f.repo()).unwrap().is_empty());

    // And a node nobody has written is an error rather than a panic.
    assert!(api::node(f.repo(), "nothing.here").is_err());
}

/// A bundle `init` writes is a bundle the loader understands. The two halves
/// live in different files and used to disagree: `init` wrote a `[budgets]`
/// section and a top-level `roots`, and the loader read neither.
#[test]
fn a_fresh_bundle_keeps_its_roots_and_limits() {
    let dir = std::env::temp_dir().join(format!("sight-init-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let bundle = api::init(&dir).unwrap();
    let ws = sight_core::open(&bundle).unwrap();
    assert_eq!(ws.roots, vec![".".to_string()], "roots survive init");
    assert_eq!(ws.budgets.max_words_node, 250);
    assert_eq!(ws.budgets.max_words_beat, 300);
    assert_eq!(ws.budgets.max_words_feature, 600);
    assert!((ws.budgets.min_coverage - 0.9).abs() < 0.001);

    // And the file is editable: change a limit in the place a person would
    // look for it and the loader must hear it.
    let file = bundle.join("workspace.toml");
    let text = std::fs::read_to_string(&file)
        .unwrap()
        .replace("max_words_node = 250", "max_words_node = 120");
    std::fs::write(&file, text).unwrap();
    let ws = sight_core::open(&bundle).unwrap();
    assert_eq!(ws.budgets.max_words_node, 120, "an edited limit is read");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_walk_ranks_by_hops_from_its_origin() {
    // a → b → c, and d, which nothing touches.
    let f = Fixture::new("walk");
    f.file("src/a.rs");
    f.node("a", "domain", None);
    for module in ["one", "two", "three", "four"] {
        f.node(&format!("a.{module}"), "module", Some("src/a.rs"));
    }
    f.map(
        "a",
        "\n[[nodes]]\nid = \"a\"\n\n[[nodes]]\nid = \"a.one\"\n\n[[nodes]]\nid = \"a.two\"\n\n[[nodes]]\nid = \"a.three\"\n\n[[nodes]]\nid = \"a.four\"\n\n[[edges]]\nfrom = \"a.one\"\nto = \"a.two\"\nkind = \"calls\"\n\n[[edges]]\nfrom = \"a.two\"\nto = \"a.three\"\nkind = \"calls\"\n",
    );

    let slice = api::slice(
        f.repo(),
        api::SliceQuery {
            level: 2,
            scope: None,
            feature: None,
            limit: None,
            from: Some("a.two".into()),
            direction: None,
        },
    )
    .unwrap();

    assert_eq!(slice.origin.as_deref(), Some("a.two"));

    let at = |id: &str| slice.nodes.iter().find(|n| n.id == id).unwrap().distance;
    assert_eq!(at("a.two"), Some(0));
    assert_eq!(
        at("a.one"),
        None,
        "a caller of the origin happens before it, so it is not on the walk"
    );
    assert_eq!(at("a.three"), Some(1));
    assert_eq!(
        at("a.four"),
        None,
        "nothing reaches it, so it is not on the walk"
    );
}

#[test]
fn no_walk_still_starts_the_story_where_the_arrows_do() {
    let f = Fixture::new("no-walk");
    f.file("src/a.rs")
        .node("a", "domain", None)
        .node("a.one", "module", Some("src/a.rs"));

    let slice = api::slice(
        f.repo(),
        api::SliceQuery {
            level: 2,
            ..Default::default()
        },
    )
    .unwrap();

    // A bundle that names no walk still gets a picture, because a picture
    // that refuses to draw is worse than one that starts at the only place
    // left to start: the boxes nothing points at.
    assert!(slice.origin.is_none(), "the bundle named no start");
    assert_eq!(slice.direction, "top_down");
    assert!(
        slice.nodes.iter().any(|n| n.distance == Some(0)),
        "something is the outside of the picture"
    );
}

#[test]
fn a_walk_at_a_coarser_level_starts_at_the_box_that_contains_the_origin() {
    // Level one draws domains. `a.two` is inside `a`, and the reader can see
    // `a`, so that is where the ranking starts. Raising the level instead
    // would jump the reader into modules they did not ask for.
    let f = Fixture::new("walk-coarse");
    f.file("src/a.rs");
    f.node("a", "domain", None);
    f.node("a.one", "module", Some("src/a.rs"));
    f.node("b", "domain", None);
    f.node("b.one", "module", Some("src/a.rs"));
    f.map(
        "a",
        "\n[[nodes]]\nid = \"a\"\n\n[[nodes]]\nid = \"a.one\"\n\n[[edges]]\nfrom = \"a.one\"\nto = \"b.one\"\nkind = \"calls\"\n",
    );

    let slice = api::slice(
        f.repo(),
        api::SliceQuery {
            level: 1,
            from: Some("a.one".into()),
            ..Default::default()
        },
    )
    .unwrap();

    assert_eq!(slice.level, 1, "the level the reader asked for");
    assert_eq!(slice.origin.as_deref(), Some("a"));
    let at = |id: &str| slice.nodes.iter().find(|n| n.id == id).unwrap().distance;
    assert_eq!(at("a"), Some(0));
    assert_eq!(at("b"), Some(1), "one hop over the coarsened edge");
}

/// A feature is a reading of the same code: it lights the parts it names,
/// including the boxes that hold them, and leaves the rest on the map.
#[test]
fn a_feature_lights_the_parts_it_names_and_the_boxes_that_hold_them() {
    let f = Fixture::new("lens");
    f.file("src/a.rs");
    f.node("a", "domain", None)
        .node("a.one", "module", Some("src/a.rs"))
        .node("a.two", "module", Some("src/a.rs"))
        .node("b", "domain", None)
        .node("b.one", "module", Some("src/a.rs"));
    f.map(
        "a",
        "\n[[nodes]]\nid = \"a.one\"\n\n[[nodes]]\nid = \"a.two\"\n",
    );
    f.feature(
        "001-one",
        "\n[[nodes]]\nid = \"a.one\"\nbeat = \"01-one\"\n",
    );

    let at = |level: u8| {
        api::slice(
            f.repo(),
            api::SliceQuery {
                level,
                feature: Some("001-one".into()),
                ..Default::default()
            },
        )
        .unwrap()
    };

    let fine = at(2);
    let lit = |id: &str| fine.nodes.iter().find(|n| n.id == id).unwrap().in_feature;
    assert!(lit("a.one"), "the node the feature names");
    assert!(!lit("a.two"), "its sibling is another story");
    assert!(!lit("b.one"), "and so is another domain");

    // At level one the reader sees domains, and the domain that holds the
    // story's node is part of the cast.
    let coarse = at(1);
    let lit = |id: &str| coarse.nodes.iter().find(|n| n.id == id).unwrap().in_feature;
    assert!(
        lit("a"),
        "a domain that holds a character belongs to the cast"
    );
    assert!(!lit("b"));
}

/// With no feature named, the map is the whole system: nothing is dimmed,
/// because there is no story for a box to be outside of.
#[test]
fn no_feature_means_every_box_is_in_the_story() {
    let f = Fixture::new("no-lens");
    f.file("src/a.rs");
    f.node("a", "domain", None)
        .node("a.one", "module", Some("src/a.rs"))
        .node("b", "domain", None)
        .node("b.one", "module", Some("src/a.rs"));
    f.feature("001-one", "\n[[nodes]]\nid = \"a.one\"\n");

    let slice = api::slice(
        f.repo(),
        api::SliceQuery {
            level: 2,
            ..Default::default()
        },
    )
    .unwrap();

    assert!(
        slice.nodes.iter().all(|n| n.in_feature),
        "a bundle opens on the system, not on the first story in the folder"
    );
}

/// A feature answers with its own prose, its beats in order, and the cast its
/// map names, so the pane can read the story and then walk into the code.
#[test]
fn a_feature_reads_as_a_story_with_its_beats_and_cast() {
    let f = Fixture::new("feature-detail");
    f.file("src/a.rs");
    f.node("a", "domain", None)
        .node("a.one", "module", Some("src/a.rs"))
        .node("a.two", "module", Some("src/a.rs"));
    f.feature(
        "001-one",
        "\n[[nodes]]\nid = \"a.one\"\nbeat = \"01-one\"\n\n[[nodes]]\nid = \"a.two\"\nbeat = \"01-one\"\n\n[[edges]]\nfrom = \"a.one\"\nto = \"a.two\"\nkind = \"reads\"\n",
    );
    let views = f.repo().join(".sight/features/001-one/views");
    std::fs::create_dir_all(&views).unwrap();
    std::fs::write(
        views.join("walkthrough.toml"),
        "schema = 1\nlayer = \"narrative\"\ntype = \"walkthrough\"\nsource = \"map.toml\"\n",
    )
    .unwrap();

    let detail = api::feature(f.repo(), "001-one").unwrap();
    assert_eq!(detail.title, "A change");
    assert!(
        detail.story.starts_with("## Before"),
        "the prose comes back"
    );
    assert_eq!(detail.beats.len(), 1);
    assert_eq!(detail.beats[0].text.trim(), "The first beat.");
    assert_eq!(
        detail
            .cast
            .iter()
            .map(|c| c.id.as_str())
            .collect::<Vec<_>>(),
        vec!["a.one", "a.two"],
        "the cast keeps the map's order, which is the order the beats walk"
    );
    assert_eq!(detail.walkthrough.len(), 2);
    assert_eq!(detail.walkthrough[0].node.id, "a.one");
    assert_eq!(detail.walkthrough[0].beat.as_ref().unwrap().id, "01-one");
    assert_eq!(
        detail.walkthrough[0].beat.as_ref().unwrap().text.trim(),
        "The first beat."
    );
    assert_eq!(detail.walkthrough[0].summary, "A subject.");
    assert_eq!(detail.walkthrough[1].node.id, "a.two");
    assert!(
        detail.walkthrough[1].beat.is_none(),
        "a beat is shown once, at its first node"
    );
    assert_eq!(detail.walkthrough[0].connections.len(), 1);
    assert_eq!(detail.walkthrough[0].connections[0].from, "a.one");
    assert_eq!(detail.walkthrough[0].connections[0].to, "a.two");
    assert_eq!(detail.views.len(), 1);
    assert_eq!(detail.views[0].id, "walkthrough");
    assert_eq!(detail.views[0].ty, "walkthrough");
}

#[test]
fn a_feature_without_a_walkthrough_view_keeps_prose_as_its_narrative() {
    let f = Fixture::new("feature-prose");
    f.file("src/a.rs")
        .node("a", "domain", None)
        .node("a.one", "module", Some("src/a.rs"));
    f.feature(
        "001-one",
        "\n[[nodes]]\nid = \"a.one\"\nbeat = \"01-one\"\n",
    );

    let detail = api::feature(f.repo(), "001-one").unwrap();
    assert!(detail.views.is_empty());
    assert!(detail.walkthrough.is_empty());
    assert!(!detail.story.is_empty());
    assert_eq!(detail.beats.len(), 1);
}

/// `sight serve .` hands the loader the folder as the user typed it. The
/// loader built every path it returned from that string, and every reader
/// joined it back onto the bundle, so a story became `.sight/.sight/...` and
/// arrived empty — in the terminal, and in the app when the folder was given
/// relatively.
#[test]
fn a_bundle_opened_by_a_relative_path_still_finds_its_files() {
    let name = format!("relative-{}", std::process::id());
    let f = Fixture::at(
        std::env::current_dir()
            .unwrap()
            .join("target/tmp")
            .join(&name),
    );
    f.file("src/a.rs");
    f.node("a", "domain", None)
        .node("a.one", "module", Some("src/a.rs"));
    f.feature("001-one", "\n[[nodes]]\nid = \"a.one\"\n");

    let relative = std::path::Path::new("target/tmp").join(&name);
    let detail = api::feature(&relative, "001-one").unwrap();
    assert!(
        detail.story.starts_with("## Before"),
        "the feature story is found through a relative root"
    );
    assert_eq!(detail.beats[0].text.trim(), "The first beat.");

    let node = api::node(&relative, "a.one").unwrap();
    assert!(!node.story.is_empty(), "and so is a node's story");
}

/// Three modules in a line and a fourth nothing points at.
fn a_line(name: &str) -> Fixture {
    let f = Fixture::new(name);
    for (id, path) in [
        ("a.one", "src/one.rs"),
        ("a.two", "src/two.rs"),
        ("a.three", "src/three.rs"),
        ("b.four", "src/four.rs"),
    ] {
        f.file(path).node(id, "module", Some(path));
    }
    f.node("a", "domain", None).node("b", "domain", None);
    f.map(
        "a",
        "[[edges]]\nfrom = \"a.one\"\nto = \"a.two\"\nkind = \"calls\"\n\n[[edges]]\nfrom = \"a.two\"\nto = \"a.three\"\nkind = \"reads\"\n",
    );
    f.walk("a.one", "a.three");
    f
}

fn flow(f: &Fixture, direction: Option<&str>) -> sight_core::slice::Slice {
    api::slice(
        f.repo(),
        api::SliceQuery {
            level: 2,
            direction: direction.map(str::to_string),
            ..Default::default()
        },
    )
    .unwrap()
}

fn at<'a>(slice: &'a sight_core::slice::Slice, id: &str) -> &'a sight_core::slice::SliceNode {
    slice.nodes.iter().find(|n| n.id == id).unwrap()
}

#[test]
fn the_flow_follows_every_arrow_and_draws_the_rest_apart() {
    let f = a_line("flow");
    let slice = flow(&f, None);

    assert_eq!(slice.direction, "top_down", "the default is the surface");
    assert_eq!(slice.origin.as_deref(), Some("a.one"));

    // Distance is hops from the start, and the rows follow it: one box per
    // stage, each stage below the one that needed it.
    assert_eq!(at(&slice, "a.one").distance, Some(0));
    assert_eq!(at(&slice, "a.two").distance, Some(1));
    assert_eq!(at(&slice, "a.three").distance, Some(2));

    assert_eq!(
        at(&slice, "b.four").distance,
        None,
        "the flow never reaches it"
    );
    assert_eq!(slice.nodes.len(), 4, "a box the flow misses is still drawn");
}

#[test]
fn every_relation_is_an_arrow_and_no_two_boxes_overlap() {
    let f = a_line("arrows");
    let slice = flow(&f, None);

    // The two declared relations, both drawn, so the chain a reader traces
    // is the chain the bundle claims.
    assert_eq!(slice.edges.len(), 2, "every relation is on the page");

    for (i, a) in slice.nodes.iter().enumerate() {
        for b in slice.nodes.iter().skip(i + 1) {
            let apart =
                a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
            assert!(
                apart,
                "{} and {} are drawn on top of each other",
                a.id, b.id
            );
        }
    }

    // Rows run down the page, in the order the flow reaches them.
    let (one, two, three) = (
        at(&slice, "a.one"),
        at(&slice, "a.two"),
        at(&slice, "a.three"),
    );
    assert!(
        one.y < two.y && two.y < three.y,
        "the story reads downwards"
    );

    // And a box outside the story does not land on top of it.
    let outside = at(&slice, "b.four");
    assert!(
        outside.y >= three.y + three.h,
        "the boxes the flow never reaches are drawn apart, not on top"
    );
}

#[test]
fn bottom_up_starts_at_the_other_end() {
    let f = a_line("bottom-up");
    let slice = flow(&f, Some("bottom_up"));

    assert_eq!(slice.direction, "bottom_up");
    assert_eq!(
        slice.origin.as_deref(),
        Some("a.three"),
        "the walk's root is the end that reads inward"
    );
    assert_eq!(at(&slice, "a.three").distance, Some(0));
    assert_eq!(at(&slice, "a.two").distance, Some(1));
    assert_eq!(at(&slice, "a.one").distance, Some(2));
    // The same chain, read from the other end: what leads here comes after.
    let (one, three) = (at(&slice, "a.one"), at(&slice, "a.three"));
    assert!(three.y < one.y, "reading inward puts the work at the top");
}

#[test]
fn a_flow_view_can_ask_to_be_read_from_the_inside_out() {
    let f = a_line("view-option");
    let dir = f.repo().join(".sight/features/002-inside");
    std::fs::create_dir_all(dir.join("beats")).unwrap();
    std::fs::write(
        dir.join("feature.toml"),
        "schema = 1\nid = \"002-inside\"\nkind = \"feature\"\ntitle = \"Inside\"\nobjective = \"Read the work.\"\nstatus = \"active\"\n",
    )
    .unwrap();
    std::fs::write(dir.join("map.toml"), "schema = 1\n").unwrap();
    std::fs::write(
        dir.join("story.md"),
        "## Before\n\nOne.\n\n## Pressure\n\nTwo.\n\n## Decision\n\nThree.\n\n## Cost\n\nFour.\n",
    )
    .unwrap();
    std::fs::write(dir.join("beats/01-one.md"), "The first beat.\n").unwrap();
    std::fs::create_dir_all(dir.join("views")).unwrap();
    std::fs::write(
        dir.join("views/flow.toml"),
        "schema = 1\nid = \"flow\"\nlayer = \"visual\"\ntype = \"flow\"\ntitle = \"Flow\"\nsource = \"map.toml\"\noptions = { direction = \"bottom_up\" }\n",
    )
    .unwrap();

    let slice = api::slice(
        f.repo(),
        api::SliceQuery {
            level: 2,
            feature: Some("002-inside".into()),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        slice.direction, "bottom_up",
        "a reading that was written inward opens inward for every reader"
    );

    // A caller that says what it wants still gets it.
    let asked = flow(&f, Some("top_down"));
    assert_eq!(asked.direction, "top_down");
}

#[test]
fn a_coarse_arrow_remembers_the_edge_it_stands_for() {
    let f = a_line("declared");
    // One arrow crosses a domain boundary, so a coarse level draws it
    // between two boxes where the bundle declares it between two modules.
    f.map(
        "a",
        "[[edges]]\nfrom = \"a.one\"\nto = \"a.two\"\nkind = \"calls\"\n\n[[edges]]\nfrom = \"a.one\"\nto = \"b.four\"\nkind = \"reads\"\nid = \"over\"\nwhen = \"When the reader looks\"\n",
    );
    f.file(".sight/nodes/a/edges/over.md");

    let slice = api::slice(
        f.repo(),
        api::SliceQuery {
            level: 1,
            ..Default::default()
        },
    )
    .unwrap();
    let e = slice
        .edges
        .iter()
        .find(|e| e.from == "a" && e.to == "b")
        .expect("the arrow is drawn between the two domains");
    assert_eq!(e.count, 1);
    assert!(
        e.has_story,
        "the arrow stands for one relation, so it has one"
    );
    // The story belongs to the declared edge. Asking for the pair of boxes
    // finds nothing, which is what an empty pane is made of.
    assert_eq!(e.source, "a.one");
    assert_eq!(e.target, "b.four");
    assert_eq!(e.kind, "reads");
}

#[test]
fn an_edge_anchor_reaches_the_pane_with_a_line() {
    let f = a_line("edge-anchor");
    f.file("src/one.rs").file(".sight/nodes/a/edges/over.md");
    std::fs::write(
        f.repo().join("src/one.rs"),
        "// one\n\npub fn one() {\n    if ready() {\n    }\n}\n",
    )
    .unwrap();
    f.map(
        "a",
        "[[edges]]\nfrom = \"a.one\"\nto = \"a.two\"\nkind = \"calls\"\nid = \"over\"\nwhen = \"When the loader is ready\"\n\n[[edges.anchors]]\npath = \"src/one.rs\"\nsymbol = \"function:one\"\n",
    );

    let e = api::edge(f.repo(), "a.one", "a.two", "calls")
        .unwrap()
        .expect("the edge is declared");
    assert_eq!(e.anchors.len(), 1);
    assert_eq!(e.anchors[0].path, "src/one.rs");
    // The condition opens at the function that decides it, not at line one:
    // the whole point of anchoring a branch is landing on the branch.
    assert_eq!(e.anchors[0].line, Some(3));
}

#[test]
fn an_anchor_skips_a_comment_that_names_the_word() {
    // The release workflow says "the names on the release page" six lines
    // above `on:`, and a substring search lands in the sentence. A comment
    // never declares anything, so it is never the answer.
    let text = "# The names on the release page.\n\non:\n  push:\n";
    assert_eq!(sight_core::anchor::find(text, "decl:on"), Some(3));
}
