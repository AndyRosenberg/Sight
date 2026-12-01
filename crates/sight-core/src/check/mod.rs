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
    "class",
    "function",
    "method",
    "type",
    "variable",
    "constant",
    "field",
    "module",
    "decl",
];

/// Required facts per runtime and declared kind. A kind with a schema is
/// what makes "show your work" checkable instead of aspirational.
const FACTS: [(&str, &[&str]); 6] = [
    ("job", &["trigger", "runs", "idempotent", "timeout", "on_failure"]),
    ("script", &["purpose", "invocation", "run_once", "safe_to_rerun"]),
    ("service", &["kind", "endpoint_from", "failure_mode"]),
    ("config", &["name", "required", "default", "scope"]),
    ("secret", &["name", "stored_in", "rotation", "owner"]),
    ("flag", &["key", "default", "owner", "remove_by", "kill_switch"]),
];

/// A secret lives in a template or a schema, never in the file that holds
/// the real value.
const TEMPLATE_HINTS: [&str; 6] = ["example", "sample", "template", "schema", ".dist", "readme"];

pub fn check(ws: &Workspace) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let vocab: HashSet<&str> = ws.vocabulary.edge_kinds.iter().map(String::as_str).collect();

    node_identity(ws, &mut out);
    anchors(ws, &mut out);
    facts(ws, &mut out);
    domain_maps(ws, &vocab, &mut out);
    features(ws, &vocab, &mut out);
    stories(ws, &mut out);
    docs(ws, &mut out);

    out.sort_by(|a, b| {
        b.severity
            .cmp(&a.severity)
            .then(a.file.cmp(&b.file))
            .then(a.message.cmp(&b.message))
    });
    out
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
            if let Some((kind, _)) = anchor.selector() {
                if let Some(kind) = kind {
                    if !SYMBOL_KINDS.contains(&kind) {
                        out.push(Diagnostic::error(
                            "anchor.kind",
                            Some(file.clone()),
                            format!("anchor kind `{kind}` is not one of {SYMBOL_KINDS:?}"),
                        ));
                    }
                }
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
            if let Some(runs) = block
                .and_then(|b| b.get("runs"))
                .and_then(|v| v.as_str())
            {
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
            if !["flow", "prose", "source", "dsm", "outline", "matrix", "timeline"].contains(&view.ty.as_str()) {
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

fn layout_coverage(
    file: &Path,
    ids: &HashSet<&str>,
    node_map: bool,
    out: &mut Vec<Diagnostic>,
) {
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
        let severity = if node_map { Severity::Warning } else { Severity::Error };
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
