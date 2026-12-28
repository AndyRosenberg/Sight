//! The five questions, and their answers.
//!
//! Both hosts — Tauri IPC and `sight serve` — call these functions and
//! nothing else. The shapes live here once, in Rust, and are serialized
//! from the same structs in both places, so there is no second copy of the
//! protocol to keep in sync. That is the whole claim of "one bridge, two
//! hosts": if it were two implementations, it would be two protocols.
//!
//! Every call re-reads the bundle. There is no cache and no session state,
//! which is what makes an answer always explainable: what you see is what
//! the files say right now.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::index::Index;
use crate::model::{Budgets, Severity, Workspace};
use crate::slice::{self, Request, Slice};

#[derive(Debug, Serialize)]
pub struct WorkspaceInfo {
    pub name: String,
    pub repo: String,
    pub root: String,
    pub nodes: usize,
    pub domains: usize,
    pub features: Vec<FeatureInfo>,
    /// The workspace's own walk, when it names one. A feature may override
    /// it, because a feature is a smaller story with a smaller start.
    pub walk: crate::model::Walk,
    pub diagnostics: Vec<crate::model::Diagnostic>,
    pub errors: usize,
}

#[derive(Debug, Serialize)]
pub struct FeatureInfo {
    pub id: String,
    pub title: String,
    pub objective: Option<String>,
    pub status: String,
    pub walk: crate::model::Walk,
    /// The declared views let a reader choose the feature's narrative path
    /// without fetching the whole feature first.
    pub views: Vec<ViewInfo>,
}

/// One feature, read as a story rather than as a filter.
///
/// A feature is a reading of the system: it names the parts it is about, it
/// has a Before, a Pressure, a Decision, and a Cost, and it may have beats
/// that walk through the change in order. Flipping between features is
/// flipping between readings of the same code, so the answer carries the
/// story, the beats, and the cast in one call.
#[derive(Debug, Serialize)]
pub struct FeatureDetail {
    pub id: String,
    pub title: String,
    pub objective: String,
    pub status: String,
    pub story: String,
    pub beats: Vec<BeatInfo>,
    /// The nodes the feature's map names, as links the pane can follow.
    pub cast: Vec<ChildRef>,
    /// The feature's declared views, including the optional walkthrough.
    pub views: Vec<ViewInfo>,
    /// The declared walkthrough's reading order. Empty when the feature has
    /// no `views/walkthrough.toml`; prose is the fallback narrative view.
    pub walkthrough: Vec<WalkthroughStep>,
}

/// One stop in a feature's guided reading path.
#[derive(Debug, Serialize)]
pub struct ViewInfo {
    pub id: String,
    pub layer: String,
    #[serde(rename = "type")]
    pub ty: String,
    pub title: String,
    pub source: String,
}

#[derive(Debug, Serialize)]
pub struct WalkthroughStep {
    pub node: ChildRef,
    pub summary: String,
    pub anchors: Vec<AnchorRef>,
    pub beat: Option<BeatInfo>,
    /// Relations that touch this node, in the map's own order. Their full
    /// stories and anchors are read only when the reader opens them.
    pub connections: Vec<ConnectionRef>,
}

/// The part of a connection the walkthrough needs before it is opened.
#[derive(Debug, Serialize)]
pub struct ConnectionRef {
    pub from: String,
    pub to: String,
    pub from_title: String,
    pub to_title: String,
    pub kind: String,
    pub label: Option<String>,
    pub when: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LevelRow {
    pub level: u8,
    pub nodes: usize,
    pub edges: usize,
    pub degree: f32,
    pub max_degree: usize,
    pub within_budget: bool,
    pub default: bool,
}

#[derive(Debug, Serialize)]
pub struct NodeDetail {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub summary: String,
    pub tags: Vec<String>,
    pub depth: u8,
    pub story: String,
    pub children: Vec<ChildRef>,
    pub anchors: Vec<AnchorRef>,
}

#[derive(Debug, Serialize)]
pub struct ChildRef {
    pub id: String,
    pub title: String,
    pub kind: String,
}

#[derive(Debug, Serialize)]
pub struct AnchorRef {
    pub path: String,
    pub symbol: Option<String>,
    pub planned: bool,
    pub lines: Option<[u32; 2]>,
    /// Where the symbol actually is, found by the same rule the checker
    /// uses. One answer for both, because a checker that passes an anchor
    /// the pane cannot land on is the bug this field exists to stop.
    pub line: Option<u32>,
}

/// An anchor as the pane needs it: where the file is, and the line the
/// symbol is on, found by the rule the checker uses.
///
/// One function for nodes and for edges, because a condition that opens at
/// line one is the same bug as a module that does.
fn anchor_ref(ws: &Workspace, a: &crate::model::Anchor) -> AnchorRef {
    AnchorRef {
        path: a.path.display().to_string(),
        line: a
            .symbol
            .as_deref()
            .filter(|_| !a.planned)
            .and_then(|symbol| {
                let text = std::fs::read_to_string(ws.repo.join(&a.path)).ok()?;
                crate::anchor::find(&text, symbol)
            }),
        symbol: a.symbol.clone(),
        planned: a.planned,
        lines: a.lines,
    }
}

/// One connection, with whatever the map said about it.
///
/// Edges are asked for one at a time rather than carried on the slice,
/// because a slice is drawn once and an edge is read once. Widening every
/// arrow with prose would put the narrative layer inside the picture.
#[derive(Debug, Serialize)]
pub struct EdgeDetail {
    pub from: String,
    pub to: String,
    pub from_title: String,
    pub to_title: String,
    pub kind: String,
    pub label: Option<String>,
    pub story: Option<String>,
    /// The condition under which this path is taken, if it is one of several.
    pub when: Option<String>,
    /// `one` or `many`, and whether the far end may be absent.
    pub cardinality: Option<String>,
    pub optional: bool,
    /// The map that declared it, so the reader can go and edit the file.
    pub declared_in: String,
    /// The code that decides this relation, when the bundle names it.
    pub anchors: Vec<AnchorRef>,
}

#[derive(Debug, Serialize)]
pub struct SessionInfo {
    pub id: String,
    pub title: String,
    pub status: String,
    pub actor: Option<String>,
    pub started: Option<String>,
    pub base: Option<String>,
    pub feature: Option<String>,
    pub story: Option<String>,
    pub beats: Vec<BeatInfo>,
    pub dir: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BeatInfo {
    pub id: String,
    pub text: String,
}

#[derive(Debug, Serialize)]
pub struct SourceFile {
    pub path: String,
    pub text: String,
    /// A hash of the bytes the reader is looking at. A save sends it back,
    /// so a file that changed underneath the editor is refused rather than
    /// silently overwritten.
    pub sha: String,
}

/// What the caller asked for. One struct for both hosts, so a query string
/// and an IPC payload cannot drift apart.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct SliceQuery {
    pub level: u8,
    pub scope: Option<String>,
    pub feature: Option<String>,
    pub limit: Option<usize>,
    /// A node id to start the story from. Everything else nests inside it
    /// by importance.
    pub from: Option<String>,
    /// `top_down` (default) or `bottom_up`. Absent means the flow view's own
    /// option decides, and failing that, the reader arrives from outside.
    pub direction: Option<String>,
}

pub fn edge(repo: &Path, from: &str, to: &str, kind: &str) -> Result<Option<EdgeDetail>> {
    let ws = open(repo)?;
    let mut graphs: Vec<(&PathBuf, &crate::model::MapGraph)> = Vec::new();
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
        for e in &map.edges {
            if e.from == from && e.to == to && e.kind == kind {
                let title = |id: &str| {
                    ws.node(id)
                        .map(|n| n.title.clone())
                        .unwrap_or_else(|| id.to_string())
                };
                return Ok(Some(EdgeDetail {
                    from: e.from.clone(),
                    to: e.to.clone(),
                    from_title: title(&e.from),
                    to_title: title(&e.to),
                    kind: e.kind.clone(),
                    label: e.label.clone(),
                    story: e.story.clone(),
                    when: e.when.clone(),
                    cardinality: e.cardinality.clone(),
                    optional: e.optional.unwrap_or(false),
                    declared_in: ws.root.join(dir).join("map.toml").display().to_string(),
                    anchors: e.anchors.iter().map(|a| anchor_ref(&ws, a)).collect(),
                }));
            }
        }
    }
    Ok(None)
}

pub fn sessions(repo: &Path) -> Result<Vec<SessionInfo>> {
    let ws = open(repo)?;
    Ok(ws.sessions.iter().map(session_info).collect())
}

fn session_info(s: &crate::model::Session) -> SessionInfo {
    SessionInfo {
        id: s.id.clone(),
        title: s.title.clone(),
        status: s.status.as_str().to_string(),
        actor: s.actor.clone(),
        started: s.started.clone(),
        base: s.base.clone(),
        feature: s.feature.clone(),
        story: s.story.clone(),
        beats: s
            .beats
            .iter()
            .map(|b| BeatInfo {
                id: b.id.clone(),
                text: b.text.clone(),
            })
            .collect(),
        dir: s.dir.display().to_string(),
    }
}

/// Start a session. One file, one commit hash, one folder.
///
/// The base commit is read from git at the moment of starting, because a
/// session that guesses where it began cannot answer what it changed.
pub fn session_start(
    repo: &Path,
    title: &str,
    feature: Option<&str>,
    actor: Option<&str>,
) -> Result<String> {
    let ws = open(repo)?;
    if let Some(active) = ws.active_session() {
        anyhow::bail!("session `{}` is already active; close it first", active.id);
    }

    let base = git_head(&ws.repo);
    let dir = next_session_dir(&ws.root, title)?;
    std::fs::create_dir_all(dir.join("beats"))?;

    let id = dir
        .file_name()
        .and_then(|n| n.to_str())
        .context("session folder has no name")?
        .to_string();

    let mut toml = format!(
        "schema = 1\nid = \"{id}\"\ntitle = \"{}\"\nstatus = \"active\"\n",
        title.replace('"', "'")
    );
    if let Some(base) = &base {
        toml.push_str(&format!("base = \"{base}\"\n"));
    }
    if let Some(feature) = feature {
        toml.push_str(&format!("feature = \"{feature}\"\n"));
    }
    if let Some(actor) = actor {
        toml.push_str(&format!("actor = \"{actor}\"\n"));
    }
    if let Ok(now) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        toml.push_str(&format!("started_unix = {}\n", now.as_secs()));
    }
    std::fs::write(dir.join("session.toml"), toml)?;
    std::fs::write(dir.join("story.md"), session_story_stub(title))?;
    Ok(dir.display().to_string())
}

pub fn session_close(repo: &Path, id: Option<&str>) -> Result<String> {
    let ws = open(repo)?;
    let session = match id {
        Some(id) => ws.session(id).context("no such session")?,
        None => ws.active_session().context("no active session")?,
    };
    let file = ws.root.join(&session.dir).join("session.toml");
    let text = std::fs::read_to_string(&file)?;
    let updated = text.replace("status = \"active\"", "status = \"closed\"");
    std::fs::write(&file, updated)?;
    Ok(session.id.clone())
}

/// Files changed since the session's base commit.
pub fn session_changed(repo: &Path, id: Option<&str>) -> Result<Vec<String>> {
    let ws = open(repo)?;
    let session = match id {
        Some(id) => ws.session(id).context("no such session")?,
        None => ws.sessions.last().context("no sessions in this bundle")?,
    };
    let Some(base) = &session.base else {
        anyhow::bail!("session `{}` has no base commit", session.id);
    };
    // A base is a commit, and a commit is hexadecimal. Anything else would be
    // handed to git as an option, and a bundle is untrusted input.
    if !base.chars().all(|c| c.is_ascii_hexdigit()) || base.len() < 7 {
        anyhow::bail!(
            "session `{}` has a base that is not a commit: {base}",
            session.id
        );
    }
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(&ws.repo)
        .args(["diff", "--name-only", base])
        .output()
        .context("git is not on the path")?;
    if !out.status.success() {
        anyhow::bail!(
            "git diff failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_string)
        .collect())
}

fn git_head(repo: &Path) -> Option<String> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let sha = String::from_utf8_lossy(&out.stdout).trim().to_string();
    Some(sha).filter(|s| !s.is_empty())
}

fn next_session_dir(bundle: &Path, title: &str) -> Result<PathBuf> {
    let dir = bundle.join("sessions");
    std::fs::create_dir_all(&dir)?;
    let slug: String = title
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let slug = if slug.is_empty() {
        "session".to_string()
    } else {
        slug.chars().take(48).collect()
    };

    let mut n = 1;
    loop {
        let candidate = dir.join(format!("{n:03}-{slug}"));
        if !candidate.exists() {
            return Ok(candidate);
        }
        n += 1;
    }
}

fn session_story_stub(title: &str) -> String {
    format!("{title}.\n\n## What changed\n\n\n## Why it went that way\n\n\n## What is left\n\n")
}

pub fn open(repo: &Path) -> Result<Workspace> {
    crate::open(repo)
}

pub fn workspace(repo: &Path) -> Result<WorkspaceInfo> {
    let ws = open(repo)?;
    let errors = ws
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .count();
    Ok(WorkspaceInfo {
        name: ws.name.clone(),
        repo: ws.repo.display().to_string(),
        root: ws.root.display().to_string(),
        nodes: ws.nodes.len(),
        domains: ws.nodes.iter().filter(|n| n.depth == 1).count(),
        features: ws
            .features
            .iter()
            .map(|f| FeatureInfo {
                id: f.id.clone(),
                title: f.title.clone(),
                objective: Some(f.objective.clone()).filter(|s| !s.is_empty()),
                status: f.status.clone(),
                walk: f.walk.clone(),
                views: f
                    .views
                    .iter()
                    .map(|view| ViewInfo {
                        id: view.id.clone(),
                        layer: view.layer.clone(),
                        ty: view.ty.clone(),
                        title: view.title.clone(),
                        source: view.source.clone(),
                    })
                    .collect(),
            })
            .collect(),
        walk: ws.walk.clone(),
        diagnostics: ws.diagnostics.clone(),
        errors,
    })
}

pub fn levels(repo: &Path) -> Result<Vec<LevelRow>> {
    let ws = open(repo)?;
    let index = Index::build(&ws);
    Ok(crate::level::report(&index)
        .into_iter()
        .map(|r| LevelRow {
            level: r.level,
            nodes: r.density.nodes,
            edges: r.density.edges,
            degree: r.density.degree,
            max_degree: r.density.max_degree,
            within_budget: r.density.within_budget,
            default: r.is_default,
        })
        .collect())
}

pub fn slice(repo: &Path, query: SliceQuery) -> Result<Slice> {
    let ws = open(repo)?;
    let index = Index::build(&ws);
    // No feature named means the whole system, not the first story in the
    // folder. A reading is something a reader chooses; a map that opened on
    // one would tell them four domains are not part of anything.
    let feature = query.feature.as_deref().and_then(|id| ws.feature(id));

    // Which end of the story. A caller that names a direction is asking a
    // question and gets that answer; otherwise the reading's own flow view
    // decides, because a feature written bottom-up should open bottom-up for
    // every reader; otherwise the reader arrives from outside.
    let direction = query
        .direction
        .as_deref()
        .and_then(crate::layout::Direction::parse)
        .or_else(|| {
            feature
                .and_then(|f| f.views.iter().find(|v| v.ty == "flow"))
                .and_then(|v| v.options.get("direction"))
                .and_then(|v| v.as_str())
                .and_then(crate::layout::Direction::parse)
        })
        .unwrap_or_default();

    // The bundle's walk names both ends of its own story, so the direction
    // picks the end: what a person does, or what the system is made of. An
    // explicit start wins over both.
    let walk = feature
        .map(|f| &f.walk)
        .filter(|w| !w.is_empty())
        .unwrap_or(&ws.walk);
    let start = query.from.clone().or_else(|| match direction {
        crate::layout::Direction::TopDown => walk.entry.clone(),
        crate::layout::Direction::BottomUp => walk.root.clone(),
    });

    let req = Request {
        level: query.level.max(1),
        scope: query.scope.as_deref(),
        limit: query.limit.unwrap_or(5_000),
        map: feature.and_then(|f| f.map.as_ref()),
        from: start.as_deref(),
        direction,
        ..Request::default()
    };
    Ok(slice::build(&index, &req))
}

pub fn feature(repo: &Path, id: &str) -> Result<FeatureDetail> {
    let ws = open(repo)?;
    let feature = ws
        .feature(id)
        .with_context(|| format!("no feature `{id}`"))?;
    let dir = ws.root.join(&feature.dir);
    let story = std::fs::read_to_string(dir.join("story.md")).unwrap_or_default();
    let beats: Vec<BeatInfo> = feature
        .beats
        .iter()
        .map(|beat| BeatInfo {
            id: beat.clone(),
            text: std::fs::read_to_string(dir.join("beats").join(format!("{beat}.md")))
                .unwrap_or_default(),
        })
        .collect();
    // The cast is the map's own list, in the order the map gives it, because
    // that order is the order the beats walk through it.
    let cast = feature
        .map
        .as_ref()
        .map(|map| {
            map.nodes
                .iter()
                .filter_map(|entry| ws.node(&entry.id))
                .map(|n| ChildRef {
                    id: n.id.clone(),
                    title: n.title.clone(),
                    kind: n.kind.as_str().to_string(),
                })
                .collect()
        })
        .unwrap_or_default();
    let walkthrough = if !feature.has_walkthrough() {
        Vec::new()
    } else {
        feature
            .map
            .as_ref()
            .map(|map| {
                let mut seen_beats = std::collections::HashSet::new();
                map.nodes
                    .iter()
                    .filter_map(|entry| {
                        let node = ws.node(&entry.id)?;
                        let beat = entry.beat.as_ref().and_then(|id| {
                            if !seen_beats.insert(id.clone()) {
                                return None;
                            }
                            beats.iter().find(|beat| &beat.id == id).cloned()
                        });
                        let connections = map
                            .edges
                            .iter()
                            .filter(|edge| edge.from == node.id || edge.to == node.id)
                            .filter_map(|edge| {
                                let title = |id: &str| {
                                    ws.node(id)
                                        .map(|n| n.title.clone())
                                        .unwrap_or_else(|| id.to_string())
                                };
                                Some(ConnectionRef {
                                    from: edge.from.clone(),
                                    to: edge.to.clone(),
                                    from_title: title(&edge.from),
                                    to_title: title(&edge.to),
                                    kind: edge.kind.clone(),
                                    label: edge.label.clone(),
                                    when: edge.when.clone(),
                                })
                            })
                            .collect();
                        Some(WalkthroughStep {
                            node: ChildRef {
                                id: node.id.clone(),
                                title: node.title.clone(),
                                kind: node.kind.as_str().to_string(),
                            },
                            summary: node.summary.clone(),
                            anchors: node.anchors.iter().map(|a| anchor_ref(&ws, a)).collect(),
                            beat,
                            connections,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default()
    };
    Ok(FeatureDetail {
        id: feature.id.clone(),
        title: feature.title.clone(),
        objective: feature.objective.clone(),
        status: feature.status.clone(),
        story,
        beats,
        cast,
        views: feature
            .views
            .iter()
            .map(|view| ViewInfo {
                id: view.id.clone(),
                layer: view.layer.clone(),
                ty: view.ty.clone(),
                title: view.title.clone(),
                source: view.source.clone(),
            })
            .collect(),
        walkthrough,
    })
}

pub fn node(repo: &Path, id: &str) -> Result<NodeDetail> {
    let ws = open(repo)?;
    let node = ws.node(id).with_context(|| format!("no node `{id}`"))?;
    let story =
        std::fs::read_to_string(ws.root.join(&node.dir).join("story.md")).unwrap_or_default();
    let children = ws
        .nodes
        .iter()
        .filter(|n| n.parent.as_deref() == Some(node.id.as_str()))
        .map(|n| ChildRef {
            id: n.id.clone(),
            title: n.title.clone(),
            kind: n.kind.as_str().to_string(),
        })
        .collect();
    Ok(NodeDetail {
        id: node.id.clone(),
        kind: node.kind.as_str().to_string(),
        title: node.title.clone(),
        summary: node.summary.clone(),
        tags: node.tags.clone(),
        depth: node.depth,
        story,
        children,
        anchors: node.anchors.iter().map(|a| anchor_ref(&ws, a)).collect(),
    })
}

pub fn source(repo: &Path, rel: &str) -> Result<SourceFile> {
    let ws = open(repo)?;
    let full = safe_join(&ws.repo, rel)?;
    let text = std::fs::read_to_string(&full)
        .with_context(|| format!("cannot read {}", full.display()))?;
    Ok(SourceFile {
        path: rel.to_string(),
        sha: fingerprint(&text),
        text,
    })
}

/// A stable, cheap fingerprint of a file's bytes.
///
/// Not a security hash: it exists so an editor can tell whether the text it
/// is showing is still the text on disk. FNV-1a is enough for that and
/// costs one pass with no dependency.
fn fingerprint(text: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x1000_0000_01b3);
    }
    format!("{hash:016x}")
}

/// A save, as it arrives from an editor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WriteRequest {
    pub path: String,
    pub text: String,
    /// The fingerprint the editor was showing when the buffer was opened.
    /// An empty string means "I know what I am doing, write it".
    #[serde(default)]
    pub expect: String,
}

/// Save a file, refusing when the buffer is stale.
///
/// `expect` is the fingerprint the editor was showing. If the file on disk
/// has moved on — an agent wrote it, a formatter ran, git checked out a
/// branch — the write is refused rather than silently discarding whoever
/// won the race. The caller re-reads and decides.
pub fn write_file(repo: &Path, rel: &str, text: &str, expect: Option<&str>) -> Result<SourceFile> {
    let ws = open(repo)?;
    let full = safe_join(&ws.repo, rel)?;

    let current = std::fs::read_to_string(&full).unwrap_or_default();
    let now = fingerprint(&current);
    if let Some(expect) = expect {
        if !expect.is_empty() && expect != now {
            // The path is already on screen beside this message, so the
            // sentence spends its words on what to do instead of on where.
            anyhow::bail!("changed on disk; reload before saving");
        }
    }

    std::fs::write(&full, text).with_context(|| format!("cannot write {}", full.display()))?;
    Ok(SourceFile {
        path: rel.to_string(),
        sha: fingerprint(text),
        text: text.to_string(),
    })
}

/// A path from a caller is untrusted input, even on localhost.
pub fn safe_join(repo: &Path, rel: &str) -> Result<PathBuf> {
    let repo = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());
    let full = repo.join(rel);
    let canonical = full
        .canonicalize()
        .with_context(|| format!("no file `{rel}`"))?;
    if !canonical.starts_with(&repo) {
        anyhow::bail!("path escapes the workspace: {rel}");
    }
    Ok(canonical)
}

/// Scaffold a feature folder: the three files every feature needs, with
/// the parts a person would have to look up already in place.
pub fn new_feature(repo: &Path, slug: &str, kind: Option<&str>) -> Result<PathBuf> {
    let bundle = repo.join(".sight");
    if !bundle.join("workspace.toml").is_file() {
        anyhow::bail!("{} has no bundle; run `sight init` first", repo.display());
    }
    let features = bundle.join("features");
    std::fs::create_dir_all(&features)?;
    let taken = std::fs::read_dir(&features)?
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .count();
    let id = format!("{:03}-{slug}", taken + 1);
    let dir = features.join(&id);
    if dir.exists() {
        anyhow::bail!("{} already exists", dir.display());
    }
    std::fs::create_dir_all(dir.join("beats"))?;
    let kind = kind.unwrap_or("feature");
    std::fs::write(
        dir.join("feature.toml"),
        format!(
            "id = \"{id}\"\nkind = \"{kind}\"\ntitle = \"{title}\"\nobjective = \"One sentence: what is true after this that was not true before.\"\nstatus = \"planned\"\n",
            title = slug.replace('-', " ")
        ),
    )?;
    std::fs::write(
        dir.join("map.toml"),
        "# One entry per node this feature touches, with its state.\n\n[nodes]\n\n[edges]\n",
    )?;
    std::fs::write(
        dir.join("story.md"),
        "## Before\n\nWhat was true, and why it was not enough.\n\n## Pressure\n\nThe constraint that forced a change rather than a patch.\n\n## Decision\n\nWhat was built, and the one rule that makes it hold together.\n\n## Cost\n\nWhat this makes harder later, and what would have to be true to undo it.\n",
    )?;
    Ok(dir)
}

/// Write the smallest bundle that can be opened. Sight never invents a map
/// for a repository — the agent writes the map — but an empty folder with a
/// name is a better starting point than a refusal.
pub fn init(repo: &Path) -> Result<PathBuf> {
    let bundle = repo.join(".sight");
    if bundle.join("workspace.toml").is_file() {
        anyhow::bail!("{} already has a bundle", repo.display());
    }
    std::fs::create_dir_all(bundle.join("nodes"))?;
    let name = repo
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "Sight".into());
    std::fs::write(
        bundle.join("workspace.toml"),
        // The sections here are the ones `load` reads. A file that teaches
        // the wrong shape is worse than no file: it looks like it works, and
        // every edit a person makes to it is silently dropped.
        format!(
            "schema = 1\nname = \"{name}\"\n\n\
             [code]\nroots = [\".\"]\n\n\
             [narrative]\nmax_words_node = {node}\nmax_words_beat = {beat}\nmax_words_feature = {feature}\n\n\
             [coverage]\nmin = {coverage:.2}\n",
            node = Budgets::NODE_WORDS,
            beat = Budgets::BEAT_WORDS,
            feature = Budgets::FEATURE_WORDS,
            coverage = Budgets::COVERAGE,
        ),
    )?;
    std::fs::write(
        bundle.join("README.md"),
        "# This is a Sight bundle\n\nSight reads this folder; it never writes to it.\nAn agent writes the map, one subject per folder, one concern per file.\n\nStart with `docs/agent-spec.md` in the Sight repository, or run `sight spec`.\n",
    )?;
    Ok(bundle)
}

/// The typed door to `write_file`, so both hosts deserialize one shape.
pub fn save(repo: &Path, req: WriteRequest) -> Result<SourceFile> {
    write_file(repo, &req.path, &req.text, Some(&req.expect))
}
