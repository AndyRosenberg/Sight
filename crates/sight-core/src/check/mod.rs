//! The check.
//!
//! Every rule here answers a question a reader would ask: does this id
//! match its folder, does this anchor point at something, does a job name a
//! node that exists, does this story fit. A rule that cannot be stated as
//! such a question does not belong here.

pub mod prose;

use std::collections::HashSet;
use std::path::Path;

use crate::model::*;

const SYMBOL_KINDS: [&str; 9] = [
    "class", "function", "method", "type", "variable", "constant", "field", "module", "decl",
];

/// Required facts per runtime and declared kind. A kind with a schema is
/// what makes "show your work" checkable instead of aspirational.
const FACTS: [(&str, &[&str]); 6] = [
    (
        "job",
        &["trigger", "runs", "idempotent", "timeout", "on_failure"],
    ),
    (
        "script",
        &["purpose", "invocation", "run_once", "safe_to_rerun"],
    ),
    ("service", &["kind", "endpoint_from", "failure_mode"]),
    ("config", &["name", "required", "default", "scope"]),
    ("secret", &["name", "stored_in", "rotation", "owner"]),
    (
        "flag",
        &["key", "default", "owner", "remove_by", "kill_switch"],
    ),
];

/// A secret lives in a template or a schema, never in the file that holds
/// the real value.
/// An edge story is shorter than a node story. A relation needs a reason,
/// not a biography.
const EDGE_WORDS: u32 = 120;
/// A session story is the longest narrative in the format, because it is
/// the only one that has to explain a sequence rather than a state.
const SESSION_WORDS: u32 = 900;

const TEMPLATE_HINTS: [&str; 6] = ["example", "sample", "template", "schema", ".dist", "readme"];

pub fn check(ws: &Workspace) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let vocab: HashSet<&str> = ws
        .vocabulary
        .edge_kinds
        .iter()
        .map(String::as_str)
        .collect();

    workspace_keys(ws, &mut out);
    walks(ws, &mut out);
    node_identity(ws, &mut out);
    anchors(ws, &mut out);
    facts(ws, &mut out);
    domain_maps(ws, &vocab, &mut out);
    features(ws, &vocab, &mut out);
    stories(ws, &mut out);
    edge_stories(ws, &mut out);
    sessions(ws, &mut out);
    docs(ws, &mut out);

    out.sort_by(|a, b| {
        b.severity
            .cmp(&a.severity)
            .then(a.file.cmp(&b.file))
            .then(a.message.cmp(&b.message))
    });
    out
}

/// A top-level key nothing reads.
///
/// `init` once wrote `[budgets]` and a top-level `roots`, and the loader read
/// neither, so a fresh workspace lost its roots and its word limits without
/// saying anything. The file looked right, the app looked right, and the
/// numbers were defaults.
fn workspace_keys(ws: &Workspace, out: &mut Vec<Diagnostic>) {
    for key in &ws.unknown_keys {
        let where_it_goes = match key.as_str() {
            "roots" | "ignore" => "under `[code]`",
            "budgets" => "as `[narrative] max_words_*` and `[coverage] min`",
            _ => "in a table this version reads",
        };
        out.push(Diagnostic::warning(
            "workspace.unknown_key",
            Some(ws.root.join("workspace.toml")),
            format!("`{key}` is not a key this version reads; it belongs {where_it_goes}"),
        ));
    }
}

/// A walk that names a place the map does not draw.
///
/// `[walk] entry` is what a reader starts from, so a wrong id is not a
/// typo to be shrugged at: the button appears, the reader presses it, and
/// the picture rearranges itself around nothing. An error, because the app
/// cannot honour the instruction.
fn walks(ws: &Workspace, out: &mut Vec<Diagnostic>) {
    let mut check_one = |walk: &crate::model::Walk, file: std::path::PathBuf| {
        for id in walk.ids() {
            if ws.node(id).is_none() {
                out.push(Diagnostic::error(
                    "walk.unknown",
                    Some(file.clone()),
                    format!(
                        "`[walk]` names `{id}`, and there is no node with that id; a walk must start at a place the map draws"
                    ),
                ));
            }
        }
    };
    check_one(&ws.walk, ws.root.join("workspace.toml"));
    for feature in &ws.features {
        check_one(&feature.walk, feature.dir.join("feature.toml"));
    }
}

fn node_identity(ws: &Workspace, out: &mut Vec<Diagnostic>) {
    let mut seen: HashSet<&str> = HashSet::new();
    for node in &ws.nodes {
        let file = ws.root.join(&node.dir).join("node.toml");

        if !seen.insert(node.id.as_str()) {
            out.push(Diagnostic::error(
                "node.duplicate",
                Some(file.clone()),
                format!("duplicate node id `{}`", node.id),
            ));
        }

        // The folder is the id. A mismatch means a rename left one behind.
        let expected = node
            .dir
            .strip_prefix("nodes")
            .map(|p| {
                p.components()
                    .map(|c| c.as_os_str().to_string_lossy().to_string())
                    .collect::<Vec<_>>()
                    .join(".")
            })
            .unwrap_or_default();
        if expected != node.id {
            out.push(Diagnostic::error(
                "node.id",
                Some(file.clone()),
                format!("id `{}` does not match folder `{}`", node.id, expected),
            ));
        }

        if node.title.trim().is_empty() {
            out.push(Diagnostic::error(
                "node.title",
                Some(file.clone()),
                "empty title",
            ));
        }
        if !node.has_story {
            out.push(Diagnostic::error(
                "node.story",
                Some(file.clone()),
                "missing story.md",
            ));
        }
    }
}

fn anchors(ws: &Workspace, out: &mut Vec<Diagnostic>) {
    // One read per file: a module can carry six anchors and the file does
    // not change while we are looking at it.
    let mut texts: std::collections::HashMap<std::path::PathBuf, Option<String>> =
        std::collections::HashMap::new();

    for node in &ws.nodes {
        let file = ws.root.join(&node.dir).join("node.toml");
        // A domain is a grouping, not an artifact. Its evidence is its
        // children and its map, so a single anchor would be a claim that
        // the domain is one file.
        if node.anchors.is_empty() && node.kind != NodeKind::Domain {
            out.push(Diagnostic::error(
                "anchor.missing",
                Some(file.clone()),
                format!("`{}` has no anchor", node.id),
            ));
        }
        for anchor in &node.anchors {
            if let Some((Some(kind), _)) = anchor.selector() {
                if !SYMBOL_KINDS.contains(&kind) {
                    out.push(Diagnostic::error(
                        "anchor.kind",
                        Some(file.clone()),
                        format!("anchor kind `{kind}` is not one of {SYMBOL_KINDS:?}"),
                    ));
                }
            }
            // The app refuses to open anything outside the workspace, so a
            // bundle that anchors outside it is green in the checker and
            // blank in the window. The checker takes the app's side.
            if crate::anchor::escapes(&anchor.path) {
                out.push(Diagnostic::error(
                    "anchor.outside",
                    Some(file.clone()),
                    format!(
                        "`{}` is outside the workspace, so the app cannot open it. Open Sight on a folder that contains both, and anchor from there.",
                        anchor.path.display()
                    ),
                ));
                continue;
            }

            // A planned anchor is a promise. An unplanned missing one is a lie.
            let exists = ws.repo.join(&anchor.path).exists();
            if !anchor.planned && !exists {
                out.push(Diagnostic::error(
                    "anchor.path",
                    Some(file.clone()),
                    format!("anchor path missing: {}", anchor.path.display()),
                ));
            }
            // A path is half an anchor. The other half is a name, and a
            // name that is not in the file is an anchor that lands nowhere —
            // the reader clicks and the pane opens at line one, which looks
            // like a bug in the app rather than a typo in the bundle.
            if !anchor.planned && exists {
                if let Some(symbol) = &anchor.symbol {
                    let (kind, _) = crate::anchor::split(symbol);
                    // `decl:` names a shape rather than a word, and its rule
                    // belongs to the format. Guessing here would contradict
                    // `docs/protocol.md`.
                    if kind != "decl" {
                        let text = texts.entry(anchor.path.clone()).or_insert_with(|| {
                            std::fs::read_to_string(ws.repo.join(&anchor.path)).ok()
                        });
                        if let Some(text) = text {
                            if crate::anchor::find(text, symbol).is_none() {
                                out.push(Diagnostic::warning(
                                    "anchor.symbol",
                                    Some(file.clone()),
                                    format!(
                                        "no `{symbol}` in `{}`. Rename the symbol, point the anchor at the line, or set planned = true.",
                                        anchor.path.display()
                                    ),
                                ));
                            }
                        }
                    }
                }
            }

            // The other half of the same promise: a plan the code has since
            // overtaken. Warning rather than error, because the file may
            // exist for an unrelated reason, but it is worth a look — a
            // planned anchor that resolves is a node whose story is now
            // describing something real.
            if anchor.planned && exists {
                out.push(Diagnostic::warning(
                    "anchor.built",
                    Some(file.clone()),
                    format!(
                        "{} exists; drop `planned = true` on {}",
                        anchor.path.display(),
                        node.id
                    ),
                ));
            }
        }
    }
}

fn facts(ws: &Workspace, out: &mut Vec<Diagnostic>) {
    let known: HashSet<&str> = ws.nodes.iter().map(|n| n.id.as_str()).collect();

    for node in &ws.nodes {
        let file = ws.root.join(&node.dir).join("node.toml");
        let Some((kind, required)) = FACTS.iter().find(|(k, _)| *k == node.kind.as_str()) else {
            continue;
        };

        let block = node.facts.get(*kind).and_then(|v| v.as_table());
        for field in *required {
            let present = block.map(|b| b.contains_key(*field)).unwrap_or(false);
            if !present {
                out.push(Diagnostic::error(
                    "fact.missing",
                    Some(file.clone()),
                    format!("{kind} missing required fact `{field}`"),
                ));
            }
        }

        if *kind == "job" {
            if let Some(runs) = block.and_then(|b| b.get("runs")).and_then(|v| v.as_str()) {
                if !known.contains(runs) {
                    out.push(Diagnostic::error(
                        "job.runs",
                        Some(file.clone()),
                        format!("job.runs `{runs}` is not a known node"),
                    ));
                }
            }
        }

        if *kind == "secret" {
            for anchor in &node.anchors {
                let path = anchor.path.to_string_lossy().to_lowercase();
                if !TEMPLATE_HINTS.iter().any(|h| path.contains(h)) {
                    out.push(Diagnostic::error(
                        "secret.anchor",
                        Some(file.clone()),
                        format!(
                            "secret anchored at `{}`, not a template or schema",
                            anchor.path.display()
                        ),
                    ));
                }
            }
        }
    }
}

fn domain_maps(ws: &Workspace, vocab: &HashSet<&str>, out: &mut Vec<Diagnostic>) {
    let known: HashSet<&str> = ws.nodes.iter().map(|n| n.id.as_str()).collect();

    for node in &ws.nodes {
        let Some(map) = &node.map else { continue };
        let dir = ws.root.join(&node.dir);
        let file = dir.join("map.toml");

        let ids: HashSet<&str> = map.nodes.iter().map(|n| n.id.as_str()).collect();
        for member in &map.nodes {
            if !known.contains(member.id.as_str()) {
                out.push(Diagnostic::error(
                    "map.unknown",
                    Some(file.clone()),
                    format!("unknown node `{}`", member.id),
                ));
            }
            // A domain map that lists a node from another domain is
            // probably an edge wearing a membership badge.
            if !member.id.starts_with(&format!("{}.", node.id)) && member.id != node.id {
                out.push(Diagnostic::warning(
                    "map.outside",
                    Some(file.clone()),
                    format!("`{}` is outside domain `{}`", member.id, node.id),
                ));
            }
        }

        for edge in &map.edges {
            for end in [&edge.from, &edge.to] {
                if !known.contains(end.as_str()) {
                    out.push(Diagnostic::error(
                        "map.edge.unknown",
                        Some(file.clone()),
                        format!("edge end `{end}` is not a known node"),
                    ));
                }
            }
            if !ids.contains(edge.from.as_str()) && !ids.contains(edge.to.as_str()) {
                out.push(Diagnostic::error(
                    "map.edge.floating",
                    Some(file.clone()),
                    format!(
                        "edge {} -> {} touches no node in this map",
                        edge.from, edge.to
                    ),
                ));
            }
            if !vocab.contains(edge.kind.as_str()) {
                out.push(Diagnostic::error(
                    "map.edge.kind",
                    Some(file.clone()),
                    format!("edge kind `{}` is not in vocabulary", edge.kind),
                ));
            }
            edge_attributes(edge, &file, out);
        }

        layout_coverage(&dir.join("layout.toml"), &ids, true, out);
    }
}

fn features(ws: &Workspace, vocab: &HashSet<&str>, out: &mut Vec<Diagnostic>) {
    let nodes: HashSet<&str> = ws.nodes.iter().map(|n| n.id.as_str()).collect();
    let runtime: HashSet<&str> = ws
        .nodes
        .iter()
        .filter(|n| FACTS.iter().any(|(k, _)| *k == n.kind.as_str()))
        .map(|n| n.id.as_str())
        .collect();

    for feature in &ws.features {
        let dir = &feature.dir;
        let file = dir.join("feature.toml");

        if dir.file_name().and_then(|n| n.to_str()) != Some(feature.id.as_str()) {
            out.push(Diagnostic::error(
                "feature.id",
                Some(file.clone()),
                format!("id `{}` does not match folder", feature.id),
            ));
        }
        if feature.objective.trim().is_empty() {
            out.push(Diagnostic::error(
                "feature.objective",
                Some(file.clone()),
                "empty objective",
            ));
        }

        let mut map_ids: HashSet<&str> = HashSet::new();
        if let Some(map) = &feature.map {
            let mfile = dir.join("map.toml");
            map_ids = map.nodes.iter().map(|n| n.id.as_str()).collect();

            for member in &map.nodes {
                if !nodes.contains(member.id.as_str()) {
                    out.push(Diagnostic::error(
                        "feature.map.unknown",
                        Some(mfile.clone()),
                        format!("unknown node `{}`", member.id),
                    ));
                }
                if let Some(beat) = &member.beat {
                    if !dir.join("beats").join(format!("{beat}.md")).exists() {
                        out.push(Diagnostic::error(
                            "feature.map.beat",
                            Some(mfile.clone()),
                            format!("missing beat `{beat}.md`"),
                        ));
                    }
                }
            }

            for edge in &map.edges {
                for end in [&edge.from, &edge.to] {
                    if !map_ids.contains(end.as_str()) {
                        out.push(Diagnostic::error(
                            "feature.map.edge",
                            Some(mfile.clone()),
                            format!("edge end `{end}` is not in the map"),
                        ));
                    }
                }
                if !vocab.contains(edge.kind.as_str()) {
                    out.push(Diagnostic::error(
                        "feature.map.edge.kind",
                        Some(mfile.clone()),
                        format!("edge kind `{}` is not in vocabulary", edge.kind),
                    ));
                }
                edge_attributes(edge, &mfile, out);
            }

            layout_coverage(&dir.join("layout.toml"), &map_ids, false, out);
        }

        let story = dir.join("story.md");
        if !feature.has_story {
            out.push(Diagnostic::error(
                "feature.story",
                Some(file.clone()),
                "missing story.md",
            ));
        } else if let Ok(text) = std::fs::read_to_string(&story) {
            prose::prose(&story, &text, ws.budgets.max_words_feature, out);
            prose::links(&story, &text, &|t| known(ws, t), out);
            // A runtime node the story never mentions is a change the
            // reader will not see. That is the whole point of the check.
            for id in &map_ids {
                if runtime.contains(id) && !text.contains(&format!("[[{id}]]")) {
                    out.push(Diagnostic::error(
                        "feature.story.unlinked",
                        Some(story.clone()),
                        format!("runtime node `{id}` is not linked from the story"),
                    ));
                }
            }
        }

        for path in prose::sorted_files(&dir.join("beats"), "md") {
            if let Ok(text) = std::fs::read_to_string(&path) {
                prose::prose(&path, &text, ws.budgets.max_words_beat, out);
                prose::links(&path, &text, &|t| known(ws, t), out);
            }
        }

        for view in &feature.views {
            let file = &view.dir;
            if !["visual", "narrative", "code"].contains(&view.layer.as_str()) {
                out.push(Diagnostic::error(
                    "view.layer",
                    Some(file.clone()),
                    format!("bad layer `{}`", view.layer),
                ));
            }
            if ![
                "flow", "prose", "source", "dsm", "outline", "matrix", "timeline",
            ]
            .contains(&view.ty.as_str())
            {
                out.push(Diagnostic::warning(
                    "view.type",
                    Some(file.clone()),
                    format!("unknown view type `{}`", view.ty),
                ));
            }
            let src = Path::new(&view.source);
            if !dir.join(src).exists() && !ws.root.join(src).exists() {
                out.push(Diagnostic::error(
                    "view.source",
                    Some(file.clone()),
                    format!("source `{}` missing", view.source),
                ));
            }
        }

        for decision in &feature.decisions {
            let file = &decision.dir;
            if file.file_stem().and_then(|s| s.to_str()) != Some(decision.id.as_str()) {
                out.push(Diagnostic::error(
                    "decision.id",
                    Some(file.clone()),
                    "id does not match filename",
                ));
            }
            if !["open", "decided", "rejected"].contains(&decision.status.as_str()) {
                out.push(Diagnostic::error(
                    "decision.status",
                    Some(file.clone()),
                    format!("bad status `{}`", decision.status),
                ));
            }
            if decision.options.len() < 2 {
                out.push(Diagnostic::warning(
                    "decision.options",
                    Some(file.clone()),
                    "fewer than two options",
                ));
            }
            if decision.status == "decided" && decision.chosen.is_none() {
                out.push(Diagnostic::error(
                    "decision.chosen",
                    Some(file.clone()),
                    "decided without chosen",
                ));
            }
        }
    }
}

/// What an edge may say about itself beyond its kind.
///
/// A condition is a sentence a reader has to act on, so it gets the same
/// budget as a caption. A cardinality is one of two words; anything else is
/// a typo that would draw as nothing.
/// Why a condition has a voice rule at all.
///
/// A `when` is the one place a reader learns that data does not always move,
/// and they read it in the middle of an arrow, looking for the answer to
/// "why did nothing happen?". A fragment makes them guess what was being
/// tested: "the team matches" matches what? A sentence names the subject and
/// the state, so it answers the question without a second file.
fn voice(cond: &str) -> Option<String> {
    const OPENERS: [&str; 5] = ["when", "if", "unless", "once", "while"];
    let mut words = cond.split_whitespace();
    let first = words.next().unwrap_or("").to_ascii_lowercase();
    if !OPENERS.contains(&first.as_str()) {
        return Some("does not start with When or If".to_string());
    }
    // "When demo" is a sentence opener and nothing else: a condition has to
    // name something and say what is true of it.
    if words.count() < 3 {
        return Some("is too short to name what is being tested".to_string());
    }
    None
}

fn edge_attributes(edge: &crate::model::Edge, file: &Path, out: &mut Vec<Diagnostic>) {
    // A condition is the most interesting thing an arrow can carry, so an
    // unexplained one is the most expensive thing to leave bare: the reader
    // sees a branch and has nowhere to go. A 102-edge map shipped 31 of
    // these before a person noticed.
    if edge.when.is_some() && edge.story.is_none() {
        out.push(Diagnostic::warning(
            "edge.when_no_story",
            Some(file.to_path_buf()),
            format!(
                "{} -> {} has a condition but no story. Name the edge with `id` and write `edges/<id>.md`: why the condition, what decides it, what happens otherwise.",
                edge.from, edge.to
            ),
        ));
    }

    if let Some(cond) = &edge.when {
        let words = cond.split_whitespace().count();
        if cond.trim().is_empty() {
            out.push(Diagnostic::error(
                "edge.empty_when",
                Some(file.to_path_buf()),
                format!(
                    "edge {} -> {} has an empty `when`; drop the key or say the condition",
                    edge.from, edge.to
                ),
            ));
        } else if words > 12 {
            out.push(Diagnostic::error(
                "edge.long_when",
                Some(file.to_path_buf()),
                format!(
                    "`when` on {} -> {} is {words} words; a condition is read on the arrow, so keep it to 12",
                    edge.from, edge.to
                ),
            ));
        } else {
            // A condition is prose too, and it is read in the middle of an
            // arrow where the actor is the whole answer.
            crate::check::prose::passive(file, cond, out);
        }
        if let Some(problem) = voice(cond) {
            out.push(Diagnostic::error(
                "edge.when_voice",
                Some(file.to_path_buf()),
                format!(
                    "`when` on {} -> {} {problem}; write the sentence a person would say, like `When the flow belongs to a team you are in`",
                    edge.from, edge.to
                ),
            ));
        }
    }

    if let Some(card) = &edge.cardinality {
        if crate::model::Cardinality::parse(card).is_none() {
            out.push(Diagnostic::error(
                "edge.bad_cardinality",
                Some(file.to_path_buf()),
                format!(
                    "cardinality `{card}` on {} -> {} is not `one` or `many`",
                    edge.from, edge.to
                ),
            ));
        }
    }

    if edge.optional == Some(true) && edge.cardinality.is_none() {
        out.push(Diagnostic::error(
            "edge.optional_without_cardinality",
            Some(file.to_path_buf()),
            format!(
                "edge {} -> {} is optional but has no cardinality; `0..1` needs the `1`",
                edge.from, edge.to
            ),
        ));
    }
}

fn layout_coverage(file: &Path, ids: &HashSet<&str>, node_map: bool, out: &mut Vec<Diagnostic>) {
    if !file.exists() {
        return;
    }
    let Ok(text) = std::fs::read_to_string(file) else {
        return;
    };
    let Ok(table) = toml::from_str::<toml::Table>(&text) else {
        out.push(Diagnostic::error(
            "layout.parse",
            Some(file.to_path_buf()),
            "layout did not parse",
        ));
        return;
    };
    let positions: HashSet<&str> = table
        .get("nodes")
        .and_then(|v| v.as_table())
        .map(|t| t.keys().map(String::as_str).collect())
        .unwrap_or_default();

    // A map with a layout must place every member: a half-placed picture
    // is a picture where the reader cannot tell what moved.
    for missing in ids.iter().filter(|id| !positions.contains(*id)) {
        out.push(Diagnostic::error(
            "layout.missing",
            Some(file.to_path_buf()),
            format!("no position for `{missing}`"),
        ));
    }
    for extra in positions.iter().filter(|id| !ids.contains(*id)) {
        let severity = if node_map {
            Severity::Warning
        } else {
            Severity::Error
        };
        out.push(Diagnostic {
            severity,
            code: "layout.extra",
            file: Some(file.to_path_buf()),
            message: format!("position for unknown `{extra}`"),
        });
    }
}

fn stories(ws: &Workspace, out: &mut Vec<Diagnostic>) {
    for node in &ws.nodes {
        let path = ws.root.join(&node.dir).join("story.md");
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        prose::prose(&path, &text, ws.budgets.max_words_node, out);
        prose::no_headings(&path, &text, out);
        prose::links(&path, &text, &|t| known(ws, t), out);
        prose::lede(&path, &text, Some(&node.summary), out);
    }
}

/// An edge's story is a paragraph about a relation, so it gets the same
/// rules as a node story at a smaller budget: no headings, no bullets, the
/// claim first, and every link must resolve.
fn edge_stories(ws: &Workspace, out: &mut Vec<Diagnostic>) {
    let mut graphs: Vec<(&std::path::PathBuf, &MapGraph)> = Vec::new();
    for node in &ws.nodes {
        if let Some(map) = &node.map {
            graphs.push((&node.dir, map));
        }
    }
    for feature in &ws.features {
        if let Some(map) = &feature.map {
            graphs.push((&feature.dir, map));
        }
    }

    for (dir, map) in graphs {
        let folder = ws.root.join(dir).join("edges");
        let mut named: Vec<String> = Vec::new();
        for edge in &map.edges {
            let Some(id) = edge.id.as_deref() else {
                if edge.story.is_none() {
                    continue;
                }
                continue;
            };
            named.push(id.to_string());
            let path = folder.join(format!("{id}.md"));
            let Some(text) = edge.story.as_deref() else {
                out.push(Diagnostic::error(
                    "edge.no_story",
                    Some(path),
                    format!("`{id}` is named but `edges/{id}.md` is missing"),
                ));
                continue;
            };
            prose::prose(&path, text, EDGE_WORDS, out);
            prose::no_headings(&path, text, out);
            prose::links(&path, text, &|t| known(ws, t), out);
            prose::lede(&path, text, edge.label.as_deref(), out);
        }

        // A file nobody points at is a story about a connection that no
        // longer exists. It reads as documentation and it is not.
        for path in prose::sorted_files(&folder, "md") {
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_string();
            if !named.contains(&stem) {
                out.push(Diagnostic::warning(
                    "edge.orphan",
                    Some(path),
                    format!("no edge declares `{stem}`"),
                ));
            }
        }
    }
}

/// Sessions.
///
/// Two rules matter and both are about time. Only one session can be
/// active, because "what is this change part of" has one answer. And a
/// closed session must say how it went, because a session with no story is
/// a branch name.
fn sessions(ws: &Workspace, out: &mut Vec<Diagnostic>) {
    let active: Vec<&Session> = ws
        .sessions
        .iter()
        .filter(|s| s.status == SessionStatus::Active)
        .collect();

    if active.len() > 1 {
        out.push(Diagnostic::error(
            "session.multiple_active",
            Some(active[1].dir.clone()),
            format!(
                "{} sessions are active ({}); close all but one",
                active.len(),
                active
                    .iter()
                    .map(|s| s.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        ));
    }

    for session in &ws.sessions {
        let dir = ws.root.join(&session.dir);
        if session.base.is_none() {
            out.push(Diagnostic::warning(
                "session.no_base",
                Some(dir.join("session.toml")),
                "no `base` commit, so the session cannot say what it changed",
            ));
        }
        match session.story.as_deref() {
            Some(text) => {
                let path = dir.join("story.md");
                // Sessions are the one narrative with sections, because a
                // session has a shape in time: what changed, why, what is
                // left. A node story has no such excuse.
                prose::prose(&path, text, SESSION_WORDS, out);
                prose::links(&path, text, &|t| known(ws, t), out);
                prose::lede(&path, text, Some(&session.title), out);
            }
            None if session.status == SessionStatus::Closed => {
                out.push(Diagnostic::warning(
                    "session.no_story",
                    Some(dir.join("story.md")),
                    "closed session has no story",
                ));
            }
            None => {}
        }
        for beat in &session.beats {
            let path = dir.join("beats").join(format!("{}.md", beat.id));
            prose::prose(&path, &beat.text, ws.budgets.max_words_beat, out);
            prose::no_headings(&path, &beat.text, out);
        }
    }
}

fn docs(ws: &Workspace, out: &mut Vec<Diagnostic>) {
    let docs = ws.repo.join("docs");
    let mut files: Vec<std::path::PathBuf> = walkdir::WalkDir::new(&docs)
        .into_iter()
        .flatten()
        .map(|e| e.path().to_path_buf())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("md"))
        .collect();
    for extra in ["README.md", "PLAN.md"] {
        let p = ws.repo.join(extra);
        if p.exists() {
            files.push(p);
        }
    }
    for path in files {
        if let Ok(text) = std::fs::read_to_string(&path) {
            prose::md_links(&path, &text, out);
        }
    }
}

fn known(ws: &Workspace, id: &str) -> bool {
    ws.node(id).is_some() || ws.feature(id).is_some()
}

/// Files the work changed that the feature's map never mentions.
///
/// A map is a set of claims, and a set can be incomplete without being
/// wrong. This is the rule that makes the difference visible: the changed
/// files come from git, the anchors say which nodes live there, and any
/// file with no node in the map is a part of the change the reader will
/// never be shown.
///
/// It is a warning, not an error. A lockfile, a fixture, and a screenshot
/// are real changes with no story, and a rule that refuses to pass on them
/// is a rule people learn to skip.
pub fn untold(ws: &Workspace, feature: &str, changed: &[String]) -> Vec<Diagnostic> {
    let Some(feature) = ws.feature(feature) else {
        return Vec::new();
    };
    let Some(map) = &feature.map else {
        return Vec::new();
    };
    let in_map: HashSet<&str> = map.nodes.iter().map(|n| n.id.as_str()).collect();
    let file = feature.dir.join("map.toml");

    // Anchors are the only link to code, so they are the only honest way to
    // turn a path into a node.
    let mut by_path: std::collections::HashMap<String, Vec<&str>> = Default::default();
    for node in &ws.nodes {
        for anchor in &node.anchors {
            // Anchors are stored relative to the repository, and git reports
            // the same way, so the comparison is on the written path.
            let ids = by_path
                .entry(anchor.path.display().to_string())
                .or_default();
            if !ids.contains(&node.id.as_str()) {
                ids.push(node.id.as_str());
            }
        }
    }

    let mut out = Vec::new();
    for path in changed {
        if skip_path(ws, path) {
            continue;
        }
        match by_path.get(path.as_str()) {
            Some(ids) if ids.iter().any(|id| in_map.contains(id)) => {}
            Some(ids) => out.push(Diagnostic::warning(
                "feature.untold",
                Some(file.clone()),
                format!(
                    "`{path}` changed, and its nodes ({}) are not in this map",
                    ids.join(", ")
                ),
            )),
            None => out.push(Diagnostic::warning(
                "feature.untold",
                Some(file.clone()),
                format!("`{path}` changed and no node anchors it"),
            )),
        }
    }
    out
}

/// Files a feature map is not expected to cover.
fn skip_path(ws: &Workspace, path: &str) -> bool {
    const NOISE: [&str; 8] = [
        ".sight/",
        "node_modules/",
        "dist/",
        "target/",
        "vendor/",
        "package-lock.json",
        "yarn.lock",
        "Cargo.lock",
    ];
    NOISE
        .iter()
        .any(|n| path.starts_with(n) || path.ends_with(n))
        || ws.ignore.iter().any(|glob| {
            let stem = glob.trim_start_matches('*').trim_end_matches('*');
            !stem.is_empty() && path.contains(stem)
        })
}

#[cfg(test)]
mod tests {
    use super::voice;

    #[test]
    fn a_condition_opens_with_a_conjunction() {
        assert!(voice("When the flow belongs to a team you are in").is_none());
        assert!(voice("If the recorder has no video").is_none());
        assert!(voice("Once the transaction commits").is_none());
    }

    #[test]
    fn a_fragment_is_not_a_condition() {
        // Grammatical, and it matches what? The reader cannot check it.
        assert!(voice("The team matches").is_some());
        assert!(voice("When demo").is_some());
        assert!(voice("").is_some());
    }
}
