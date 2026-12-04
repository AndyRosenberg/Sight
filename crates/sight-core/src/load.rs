//! Reading a bundle off disk.
//!
//! The loader is deliberately forgiving: a broken file becomes a
//! diagnostic, never a panic, and never a reason to refuse the whole
//! workspace. One bad node should not hide the other thirty-three.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

use crate::model::*;

/// A file that failed to parse. Kept so the UI can show a tombstone
/// instead of silently dropping a node.
#[derive(Debug, Clone)]
pub struct ParseFailure {
    pub file: PathBuf,
    pub message: String,
}

#[derive(Debug, Default)]
pub struct Loaded {
    pub workspace: Workspace,
    pub failures: Vec<ParseFailure>,
}

/// Open a bundle. `root` may be the repository root or the `.sight` folder.
pub fn load(root: impl AsRef<Path>) -> Result<Loaded> {
    let given = root.as_ref();
    let bundle = if given.join("workspace.toml").is_file() {
        given.to_path_buf()
    } else if given.join(".sight").join("workspace.toml").is_file() {
        given.join(".sight")
    } else {
        anyhow::bail!(
            "no workspace.toml in {} or {}/.sight",
            given.display(),
            given.display()
        );
    };

    // Every path the loader hands out is built from this one, and readers
    // join it back onto the bundle. A relative `bundle` would make the second
    // join mean `.sight/.sight/...`, so the bundle is resolved once, here.
    let bundle = bundle.canonicalize().unwrap_or(bundle);

    let mut out = Loaded::default();
    let ws_file = bundle.join("workspace.toml");
    let ws_toml = read_toml(&ws_file)?;

    let mut workspace = Workspace {
        root: bundle.clone(),
        repo: bundle.parent().unwrap_or(&bundle).to_path_buf(),
        name: ws_toml
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("Sight")
            .to_string(),
        schema: ws_toml
            .get("schema")
            .and_then(|v| v.as_integer())
            .unwrap_or(1) as u32,
        budgets: Budgets::default(),
        ..Default::default()
    };

    if let Some(code) = ws_toml.get("code").and_then(|v| v.as_table()) {
        workspace.roots = string_array(code.get("roots"));
        workspace.ignore = string_array(code.get("ignore"));
    }
    if let Some(n) = ws_toml.get("narrative").and_then(|v| v.as_table()) {
        let b = &mut workspace.budgets;
        if let Some(v) = n.get("max_words_node").and_then(|v| v.as_integer()) {
            b.max_words_node = v as u32;
        }
        if let Some(v) = n.get("max_words_beat").and_then(|v| v.as_integer()) {
            b.max_words_beat = v as u32;
        }
        if let Some(v) = n.get("max_words_feature").and_then(|v| v.as_integer()) {
            b.max_words_feature = v as u32;
        }
    }
    if let Some(c) = ws_toml.get("coverage").and_then(|v| v.as_table()) {
        if let Some(v) = c.get("min").and_then(|v| v.as_float()) {
            workspace.budgets.min_coverage = v as f32;
        }
    }
    if let Some(v) = ws_toml.get("vocabulary").and_then(|v| v.as_table()) {
        workspace.vocabulary.edge_kinds = string_array(v.get("edge_kinds"));
        workspace.vocabulary.ignored_env = string_array(v.get("ignored_env"));
    }
    workspace.walk = parse_walk(ws_toml.get("walk"));

    // A key this version does not read is a setting that did nothing. It
    // cannot be an error — a newer file opened by an older app is a normal
    // thing to do — but it must not pass in silence either.
    for key in ws_toml.keys() {
        if !KNOWN_WORKSPACE_KEYS.contains(&key.as_str()) {
            workspace.unknown_keys.push(key.clone());
        }
    }
    // The toml crate hands keys back in its own order; a warning list that
    // reshuffles between runs is a diff nobody can read.
    workspace.unknown_keys.sort();

    workspace.nodes = load_nodes(&bundle, &mut out.failures);
    workspace.features = load_features(&bundle, &mut out.failures);
    workspace.sessions = load_sessions(&bundle, &mut out.failures);
    link_parents(&mut workspace.nodes);

    out.workspace = workspace;
    Ok(out)
}

/// Every key `workspace.toml` may carry at the top. A table counts once.
const KNOWN_WORKSPACE_KEYS: [&str; 7] = [
    "schema",
    "name",
    "code",
    "narrative",
    "coverage",
    "vocabulary",
    "walk",
];

/// A `[walk]` table, from wherever it was found. Two keys, both node ids.
fn parse_walk(value: Option<&toml::Value>) -> Walk {
    let Some(table) = value.and_then(|v| v.as_table()) else {
        return Walk::default();
    };
    let id = |key: &str| {
        table
            .get(key)
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    Walk {
        entry: id("entry"),
        root: id("root"),
    }
}

fn load_nodes(bundle: &Path, failures: &mut Vec<ParseFailure>) -> Vec<Node> {
    let nodes_dir = bundle.join("nodes");
    let mut out = Vec::new();
    if !nodes_dir.is_dir() {
        return out;
    }

    for entry in walkdir::WalkDir::new(&nodes_dir)
        .min_depth(1)
        .max_depth(6)
        .sort_by_file_name()
    {
        let Ok(entry) = entry else { continue };
        if entry.file_name() != "node.toml" || !entry.file_type().is_file() {
            continue;
        }
        let file = entry.path().to_path_buf();
        match parse_node(&file) {
            Ok(mut node) => {
                node.dir = file
                    .parent()
                    .and_then(|p| p.strip_prefix(bundle).ok())
                    .unwrap_or(Path::new("nodes"))
                    .to_path_buf();
                node.depth = node.id.split('.').count() as u8;
                node.has_story = file.with_file_name("story.md").is_file();
                out.push(node);
            }
            Err(e) => failures.push(ParseFailure {
                file: file.clone(),
                message: format!("{e:#}"),
            }),
        }
    }

    // Domain and feature maps attach to the folder that holds them.
    for entry in walkdir::WalkDir::new(&nodes_dir).min_depth(1).max_depth(6) {
        let Ok(entry) = entry else { continue };
        if entry.file_name() != "map.toml" || !entry.file_type().is_file() {
            continue;
        }
        let file = entry.path().to_path_buf();
        let Some(dir) = file.parent() else { continue };
        let Ok(map) = parse_map(&file) else {
            failures.push(ParseFailure {
                file: file.clone(),
                message: "map did not parse".into(),
            });
            continue;
        };
        if let Some(node) = out.iter_mut().find(|n| n.dir == rel(dir, bundle)) {
            node.map = Some(map);
        }
    }

    for entry in walkdir::WalkDir::new(&nodes_dir).min_depth(1).max_depth(6) {
        let Ok(entry) = entry else { continue };
        if entry.file_name() != "layout.toml" || !entry.file_type().is_file() {
            continue;
        }
        let file = entry.path().to_path_buf();
        let Some(dir) = file.parent() else { continue };
        if let Ok(layout) = parse_layout(&file) {
            if let Some(node) = out.iter_mut().find(|n| n.dir == rel(dir, bundle)) {
                node.layout = layout;
            }
        }
    }

    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

fn load_features(bundle: &Path, failures: &mut Vec<ParseFailure>) -> Vec<Feature> {
    let dir = bundle.join("features");
    let mut out = Vec::new();
    if !dir.is_dir() {
        return out;
    }

    for entry in walkdir::WalkDir::new(&dir).min_depth(1).max_depth(1) {
        let Ok(entry) = entry else { continue };
        if !entry.file_type().is_dir() {
            continue;
        }
        let fdir = entry.path().to_path_buf();
        let file = fdir.join("feature.toml");
        if !file.is_file() {
            continue;
        }
        match parse_feature(&file, &fdir) {
            Ok(f) => out.push(f),
            Err(e) => failures.push(ParseFailure {
                file: file.clone(),
                message: format!("{e:#}"),
            }),
        }
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

fn parse_node(file: &Path) -> Result<Node> {
    #[derive(Deserialize)]
    struct NodeFile {
        id: String,
        kind: String,
        title: String,
        #[serde(default)]
        summary: String,
        #[serde(default)]
        tags: Vec<String>,
        #[serde(default)]
        anchors: Vec<AnchorFile>,
        #[serde(flatten)]
        facts: toml::Table,
    }
    #[derive(Deserialize)]
    struct AnchorFile {
        path: PathBuf,
        #[serde(default)]
        symbol: Option<String>,
        #[serde(default)]
        lines: Option<Vec<i64>>,
        #[serde(default)]
        planned: bool,
    }

    let text = std::fs::read_to_string(file).with_context(|| file.display().to_string())?;
    let parsed: NodeFile = toml::from_str(&text).with_context(|| file.display().to_string())?;
    let kind = NodeKind::parse(&parsed.kind)
        .ok_or_else(|| anyhow::anyhow!("unknown node kind `{}`", parsed.kind))?;

    // `facts` keeps everything that is not a shared field, so the check can
    // ask for kind-specific requirements without the model knowing them.
    let mut facts = parsed.facts;
    for shared in [
        "schema", "id", "kind", "title", "summary", "tags", "anchors",
    ] {
        facts.remove(shared);
    }

    let anchors = parsed
        .anchors
        .into_iter()
        .map(|a| Anchor {
            path: a.path,
            symbol: a.symbol,
            lines: a
                .lines
                .and_then(|v| (v.len() == 2).then(|| [v[0] as u32, v[1] as u32])),
            planned: a.planned,
        })
        .collect();

    Ok(Node {
        id: parsed.id,
        kind,
        title: parsed.title,
        summary: parsed.summary,
        tags: parsed.tags,
        anchors,
        facts,
        dir: PathBuf::new(),
        depth: 0,
        parent: None,
        has_story: false,
        map: None,
        layout: Layout::default(),
    })
}

fn parse_feature(file: &Path, dir: &Path) -> Result<Feature> {
    #[derive(Deserialize)]
    struct FeatureFile {
        id: String,
        kind: String,
        title: String,
        #[serde(default)]
        objective: String,
        #[serde(default)]
        status: String,
        #[serde(default)]
        walk: Option<toml::Value>,
    }

    let text = std::fs::read_to_string(file).with_context(|| file.display().to_string())?;
    let parsed: FeatureFile = toml::from_str(&text).with_context(|| file.display().to_string())?;

    let map_file = dir.join("map.toml");
    let map = if map_file.is_file() {
        parse_map(&map_file).ok()
    } else {
        None
    };
    let layout_file = dir.join("layout.toml");
    let layout = if layout_file.is_file() {
        parse_layout(&layout_file).unwrap_or_default()
    } else {
        Layout::default()
    };

    let beats = read_dir_stems(&dir.join("beats"));
    let views = load_views(&dir.join("views"));
    let decisions = load_decisions(&dir.join("decisions"));

    Ok(Feature {
        id: parsed.id,
        kind: FeatureKind::parse(&parsed.kind).unwrap_or(FeatureKind::Feature),
        title: parsed.title,
        objective: parsed.objective,
        status: parsed.status,
        dir: dir.to_path_buf(),
        map,
        layout,
        walk: parse_walk(parsed.walk.as_ref()),
        has_story: dir.join("story.md").is_file(),
        beats,
        views,
        decisions,
    })
}

fn load_views(dir: &Path) -> Vec<ViewFile> {
    #[derive(Deserialize)]
    struct ViewToml {
        id: String,
        layer: String,
        #[serde(rename = "type")]
        ty: String,
        #[serde(default)]
        title: String,
        source: String,
        #[serde(default)]
        options: toml::Table,
        #[serde(default)]
        filter: Option<toml::Table>,
    }

    let mut out = Vec::new();
    for path in sorted_files(dir, "toml") {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(v) = toml::from_str::<ViewToml>(&text) else {
            continue;
        };
        out.push(ViewFile {
            id: v.id,
            layer: v.layer,
            ty: v.ty,
            title: v.title,
            source: v.source,
            options: v.options,
            filter: v.filter,
            dir: path,
        });
    }
    out
}

fn load_decisions(dir: &Path) -> Vec<Decision> {
    #[derive(Deserialize)]
    struct DecisionToml {
        id: String,
        title: String,
        #[serde(default)]
        status: String,
        #[serde(default)]
        chosen: Option<String>,
        #[serde(default)]
        options: Vec<OptionToml>,
    }
    #[derive(Deserialize)]
    struct OptionToml {
        id: String,
    }

    let mut out = Vec::new();
    for path in sorted_files(dir, "toml") {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(d) = toml::from_str::<DecisionToml>(&text) else {
            continue;
        };
        out.push(Decision {
            id: d.id,
            title: d.title,
            status: d.status,
            chosen: d.chosen,
            options: d.options.into_iter().map(|o| o.id).collect(),
            dir: path,
        });
    }
    out
}

fn parse_map(file: &Path) -> Result<MapGraph> {
    #[derive(Deserialize)]
    struct MapToml {
        #[serde(default)]
        nodes: Vec<MapNodeToml>,
        #[serde(default)]
        edges: Vec<EdgeToml>,
    }
    #[derive(Deserialize)]
    struct MapNodeToml {
        id: String,
        #[serde(default)]
        state: Option<String>,
        #[serde(default)]
        beat: Option<String>,
    }
    #[derive(Deserialize)]
    struct EdgeToml {
        from: String,
        to: String,
        kind: String,
        #[serde(default)]
        state: Option<String>,
        #[serde(default)]
        label: Option<String>,
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        when: Option<String>,
        #[serde(default)]
        cardinality: Option<String>,
        #[serde(default)]
        optional: Option<bool>,
    }

    let text = std::fs::read_to_string(file).with_context(|| file.display().to_string())?;
    let parsed: MapToml = toml::from_str(&text).with_context(|| file.display().to_string())?;
    Ok(MapGraph {
        nodes: parsed
            .nodes
            .into_iter()
            .map(|n| MapNode {
                id: n.id,
                state: n
                    .state
                    .as_deref()
                    .and_then(State::parse)
                    .unwrap_or(State::Unchanged),
                beat: n.beat,
            })
            .collect(),
        edges: parsed
            .edges
            .into_iter()
            .map(|e| Edge {
                from: e.from,
                to: e.to,
                kind: e.kind,
                state: e
                    .state
                    .as_deref()
                    .and_then(State::parse)
                    .unwrap_or(State::Unchanged),
                label: e.label,
                story: e.id.as_deref().and_then(|id| read_edge_story(file, id)),
                id: e.id,
                when: e.when,
                cardinality: e.cardinality,
                optional: e.optional,
            })
            .collect(),
    })
}

/// `edges/<id>.md` beside the map that declared the edge.
fn read_edge_story(map: &Path, id: &str) -> Option<String> {
    let file = map.parent()?.join("edges").join(format!("{id}.md"));
    std::fs::read_to_string(file).ok()
}

fn load_sessions(bundle: &Path, failures: &mut Vec<ParseFailure>) -> Vec<Session> {
    let dir = bundle.join("sessions");
    let mut out = Vec::new();
    if !dir.is_dir() {
        return out;
    }

    for entry in walkdir::WalkDir::new(&dir).min_depth(1).max_depth(1) {
        let Ok(entry) = entry else { continue };
        if !entry.file_type().is_dir() {
            continue;
        }
        let sdir = entry.path().to_path_buf();
        let file = sdir.join("session.toml");
        if !file.is_file() {
            continue;
        }
        match parse_session(&file, &sdir) {
            Ok(s) => out.push(s),
            Err(e) => failures.push(ParseFailure {
                file: file.clone(),
                message: format!("{e:#}"),
            }),
        }
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

fn parse_session(file: &Path, dir: &Path) -> Result<Session> {
    let toml = read_toml(file)?;
    let get = |k: &str| toml.get(k).and_then(|v| v.as_str()).map(str::to_string);
    let id = get("id").or_else(|| dir.file_name().and_then(|n| n.to_str()).map(str::to_string));
    let Some(id) = id else {
        anyhow::bail!("session has no id and its folder has no name");
    };
    let status = get("status")
        .as_deref()
        .and_then(SessionStatus::parse)
        .unwrap_or(SessionStatus::Closed);

    let story = std::fs::read_to_string(dir.join("story.md")).ok();
    let mut beats = Vec::new();
    for path in sorted_files(&dir.join("beats"), "md") {
        let id = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();
        let text = std::fs::read_to_string(&path)?;
        beats.push(Beat { id, text });
    }

    Ok(Session {
        title: get("title").unwrap_or_else(|| id.clone()),
        id,
        status,
        actor: get("actor"),
        // `session start` writes a unix timestamp; a hand-written bundle
        // may write the day directly. Both end up as a date, because a date
        // is the only thing anybody reads off it.
        started: get("started").or_else(|| {
            toml.get("started_unix")
                .and_then(|v| v.as_integer())
                .map(crate::time::date)
        }),
        base: get("base"),
        feature: get("feature"),
        dir: dir.to_path_buf(),
        story,
        beats,
    })
}

fn parse_layout(file: &Path) -> Result<Layout> {
    #[derive(Deserialize)]
    struct LayoutToml {
        #[serde(default)]
        nodes: BTreeMap<String, PosToml>,
    }
    #[derive(Deserialize)]
    struct PosToml {
        x: f32,
        y: f32,
        #[serde(default)]
        w: Option<f32>,
        #[serde(default)]
        h: Option<f32>,
    }

    let text = std::fs::read_to_string(file).with_context(|| file.display().to_string())?;
    let parsed: LayoutToml = toml::from_str(&text).with_context(|| file.display().to_string())?;
    Ok(Layout {
        nodes: parsed
            .nodes
            .into_iter()
            .map(|(id, p)| LayoutNode {
                id,
                x: p.x,
                y: p.y,
                w: p.w,
                h: p.h,
            })
            .collect(),
    })
}

fn link_parents(nodes: &mut [Node]) {
    let ids: Vec<String> = nodes.iter().map(|n| n.id.clone()).collect();
    let known: std::collections::HashSet<&str> = ids.iter().map(|s| s.as_str()).collect();
    for node in nodes.iter_mut() {
        let segs = node.segments();
        node.parent = (1..segs.len())
            .rev()
            .map(|n| segs[..n].join("."))
            .find(|prefix| known.contains(prefix.as_str()));
    }
}

fn read_toml(path: &Path) -> Result<toml::Table> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    toml::from_str(&text).with_context(|| path.display().to_string())
}

fn string_array(v: Option<&toml::Value>) -> Vec<String> {
    v.and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn rel(path: &Path, base: &Path) -> PathBuf {
    path.strip_prefix(base).unwrap_or(path).to_path_buf()
}

fn sorted_files(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some(ext))
        .collect();
    out.sort();
    out
}

fn read_dir_stems(dir: &Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            (p.extension().and_then(|e| e.to_str()) == Some("md"))
                .then(|| p.file_stem()?.to_str().map(str::to_string))?
        })
        .collect();
    out.sort();
    out
}
