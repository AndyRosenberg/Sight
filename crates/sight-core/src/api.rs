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
use crate::model::{Severity, Workspace};
use crate::slice::{self, Request, Slice};

#[derive(Debug, Serialize)]
pub struct WorkspaceInfo {
    pub name: String,
    pub repo: String,
    pub root: String,
    pub nodes: usize,
    pub domains: usize,
    pub features: Vec<FeatureInfo>,
    pub diagnostics: Vec<crate::model::Diagnostic>,
    pub errors: usize,
}

#[derive(Debug, Serialize)]
pub struct FeatureInfo {
    pub id: String,
    pub title: String,
    pub objective: Option<String>,
    pub status: String,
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
}

#[derive(Debug, Serialize)]
pub struct SourceFile {
    pub path: String,
    pub text: String,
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
            })
            .collect(),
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
    let feature = query
        .feature
        .as_deref()
        .and_then(|id| ws.feature(id))
        .or_else(|| ws.features.first());
    let req = Request {
        level: query.level.max(1),
        scope: query.scope.as_deref(),
        limit: query.limit.unwrap_or(5_000),
        map: feature.and_then(|f| f.map.as_ref()),
        layout: feature.map(|f| &f.layout),
        ..Request::default()
    };
    Ok(slice::build(&index, &req))
}

pub fn node(repo: &Path, id: &str) -> Result<NodeDetail> {
    let ws = open(repo)?;
    let node = ws.node(id).with_context(|| format!("no node `{id}`"))?;
    let story = std::fs::read_to_string(ws.root.join(&node.dir).join("story.md"))
        .unwrap_or_default();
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
        anchors: node
            .anchors
            .iter()
            .map(|a| AnchorRef {
                path: a.path.display().to_string(),
                symbol: a.symbol.clone(),
                planned: a.planned,
                lines: a.lines,
            })
            .collect(),
    })
}

pub fn source(repo: &Path, rel: &str) -> Result<SourceFile> {
    let ws = open(repo)?;
    let full = safe_join(&ws.repo, rel)?;
    let text = std::fs::read_to_string(&full)
        .with_context(|| format!("cannot read {}", full.display()))?;
    Ok(SourceFile {
        path: rel.to_string(),
        text,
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
        format!(
            "schema = 1\nname = \"{name}\"\nroots = [\".\"]\n\n[budgets]\nnode = 250\nbeat = 300\nfeature = 600\ncoverage = 0.90\n"
        ),
    )?;
    std::fs::write(
        bundle.join("README.md"),
        "# This is a Sight bundle\n\nSight reads this folder; it never writes to it.\nAn agent writes the map, one subject per folder, one concern per file.\n\nStart with `docs/agent-spec.md` in the Sight repository, or run `sight spec`.\n",
    )?;
    Ok(bundle)
}
