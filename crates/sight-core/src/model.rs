//! The parsed bundle. Strings and TOML, exactly as they came off disk.
//!
//! This layer answers "what does the bundle say". It does not answer
//! "what is on screen" — that is the index and the slice. Keeping the
//! two apart is what lets the index be columnar and the slice be cheap.

use std::fmt;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// A node kind. The first nine describe code, the last six describe
/// things that reach the system without a caller. See docs/actors.md.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    Domain,
    Module,
    Class,
    Function,
    Method,
    Type,
    Variable,
    Constant,
    Field,
    Job,
    Script,
    Service,
    Config,
    Secret,
    Flag,
}

impl NodeKind {
    pub const ALL: [NodeKind; 15] = [
        NodeKind::Domain,
        NodeKind::Module,
        NodeKind::Class,
        NodeKind::Function,
        NodeKind::Method,
        NodeKind::Type,
        NodeKind::Variable,
        NodeKind::Constant,
        NodeKind::Field,
        NodeKind::Job,
        NodeKind::Script,
        NodeKind::Service,
        NodeKind::Config,
        NodeKind::Secret,
        NodeKind::Flag,
    ];

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "domain" => NodeKind::Domain,
            "module" => NodeKind::Module,
            "class" => NodeKind::Class,
            "function" => NodeKind::Function,
            "method" => NodeKind::Method,
            "type" => NodeKind::Type,
            "variable" => NodeKind::Variable,
            "constant" => NodeKind::Constant,
            "field" => NodeKind::Field,
            "job" => NodeKind::Job,
            "script" => NodeKind::Script,
            "service" => NodeKind::Service,
            "config" => NodeKind::Config,
            "secret" => NodeKind::Secret,
            "flag" => NodeKind::Flag,
            _ => return None,
        })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            NodeKind::Domain => "domain",
            NodeKind::Module => "module",
            NodeKind::Class => "class",
            NodeKind::Function => "function",
            NodeKind::Method => "method",
            NodeKind::Type => "type",
            NodeKind::Variable => "variable",
            NodeKind::Constant => "constant",
            NodeKind::Field => "field",
            NodeKind::Job => "job",
            NodeKind::Script => "script",
            NodeKind::Service => "service",
            NodeKind::Config => "config",
            NodeKind::Secret => "secret",
            NodeKind::Flag => "flag",
        }
    }

    /// Stable small integer, for the columnar index and for sort order.
    pub fn code(self) -> u8 {
        match self {
            NodeKind::Domain => 0,
            NodeKind::Module => 1,
            NodeKind::Class => 2,
            NodeKind::Function => 3,
            NodeKind::Method => 4,
            NodeKind::Type => 5,
            NodeKind::Variable => 6,
            NodeKind::Constant => 7,
            NodeKind::Field => 8,
            NodeKind::Job => 9,
            NodeKind::Script => 10,
            NodeKind::Service => 11,
            NodeKind::Config => 12,
            NodeKind::Secret => 13,
            NodeKind::Flag => 14,
        }
    }

    /// The runtime surface is drawn above and below code, never inside it.
    /// Band is a function of kind, so it never needs configuring.
    pub fn band(self) -> Band {
        match self {
            NodeKind::Job | NodeKind::Script => Band::Runtime,
            NodeKind::Service => Band::Service,
            _ => Band::Code,
        }
    }

    /// Declared kinds are badges on what they affect, not boxes in the flow.
    pub fn is_declared(self) -> bool {
        matches!(self, NodeKind::Config | NodeKind::Secret | NodeKind::Flag)
    }

    /// Rank used when a view has to pick "the top N". Runtime kinds first,
    /// because they are the ones a diff hides.
    pub fn rank(self) -> u8 {
        match self {
            NodeKind::Job => 0,
            NodeKind::Flag => 1,
            NodeKind::Secret => 2,
            NodeKind::Config => 3,
            NodeKind::Script => 4,
            NodeKind::Service => 5,
            NodeKind::Domain => 6,
            NodeKind::Module => 7,
            NodeKind::Class => 8,
            NodeKind::Function => 9,
            NodeKind::Method => 10,
            NodeKind::Type => 11,
            NodeKind::Constant => 12,
            NodeKind::Variable => 13,
            NodeKind::Field => 14,
        }
    }
}

impl fmt::Display for NodeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Band {
    Runtime,
    Code,
    Service,
}

/// A feature's relationship to a node or edge. Not the node's own state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Added,
    Changed,
    Removed,
    #[default]
    Unchanged,
}

impl State {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "added" => State::Added,
            "changed" => State::Changed,
            "removed" => State::Removed,
            "unchanged" => State::Unchanged,
            _ => return None,
        })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            State::Added => "added",
            State::Changed => "changed",
            State::Removed => "removed",
            State::Unchanged => "unchanged",
        }
    }

    pub fn code(self) -> u8 {
        match self {
            State::Added => 0,
            State::Changed => 1,
            State::Removed => 2,
            State::Unchanged => 3,
        }
    }
}

/// One anchor: a file, and optionally a symbol inside it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Anchor {
    pub path: PathBuf,
    /// `Symbol`, `kind:Symbol`, or `decl:KEY`.
    pub symbol: Option<String>,
    pub lines: Option<[u32; 2]>,
    /// The code does not exist yet. A missing planned anchor is info.
    pub planned: bool,
}

impl Anchor {
    /// The typed selector, split into (kind, name) when it has one.
    pub fn selector(&self) -> Option<(Option<&str>, &str)> {
        let raw = self.symbol.as_deref()?;
        match raw.split_once(':') {
            Some((kind, name)) => Some((Some(kind), name)),
            None => Some((None, raw)),
        }
    }

    pub fn is_decl(&self) -> bool {
        matches!(self.selector(), Some((Some("decl"), _)))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    pub kind: NodeKind,
    pub title: String,
    pub summary: String,
    pub tags: Vec<String>,
    pub anchors: Vec<Anchor>,
    /// Kind-specific required facts, kept untyped here. The check reads them.
    pub facts: toml::Table,
    /// Folder that holds this node, relative to the bundle root.
    pub dir: PathBuf,
    /// Segments in the id. `editor.buffer` is depth 2.
    pub depth: u8,
    /// Longest prefix that is itself a node, if any.
    pub parent: Option<String>,
    pub has_story: bool,
    /// A domain's durable map of its children. Feature maps live on Feature.
    #[serde(default)]
    pub map: Option<MapGraph>,
}

impl Node {
    pub fn segments(&self) -> Vec<&str> {
        self.id.split('.').collect()
    }

    /// The ancestor at `level`, or `None` when the node is shallower.
    pub fn ancestor_at(&self, level: u8) -> Option<String> {
        if self.depth < level {
            return None;
        }
        let segs = self.segments();
        Some(segs[..level as usize].join("."))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeatureKind {
    Feature,
    Bug,
    Refactor,
    Spike,
    Docs,
}

impl FeatureKind {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "feature" => FeatureKind::Feature,
            "bug" => FeatureKind::Bug,
            "refactor" => FeatureKind::Refactor,
            "spike" => FeatureKind::Spike,
            "docs" => FeatureKind::Docs,
            _ => return None,
        })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            FeatureKind::Feature => "feature",
            FeatureKind::Bug => "bug",
            FeatureKind::Refactor => "refactor",
            FeatureKind::Spike => "spike",
            FeatureKind::Docs => "docs",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feature {
    pub id: String,
    pub kind: FeatureKind,
    pub title: String,
    pub objective: String,
    pub status: String,
    pub dir: PathBuf,
    pub map: Option<MapGraph>,
    pub walk: Walk,
    pub has_story: bool,
    pub beats: Vec<String>,
    pub views: Vec<ViewFile>,
    pub decisions: Vec<Decision>,
}

impl Feature {
    /// A walkthrough is opt-in: the feature declares the narrative view, and
    /// the reader projects the existing map, beats, and anchors from it.
    pub fn has_walkthrough(&self) -> bool {
        self.views
            .iter()
            .any(|view| view.layer == "narrative" && view.ty == "walkthrough")
    }
}

/// Where a story starts.
///
/// A flow ranks nodes by how far the data has travelled, which answers
/// "what happens next" but not "why am I looking at this". A walk names a
/// place to start and ranks by distance from it, so the same picture can be
/// read from either end: from the click a person makes, which is where the
/// story begins for a reader, or from the table everything is stored in,
/// which is where it begins for the model. Both are node ids, because a
/// start has to be a place the map already draws.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Walk {
    /// The user's action: where a story begins for a reader.
    pub entry: Option<String>,
    /// The atomic thing everything else is made of: where a story begins
    /// for the model.
    pub root: Option<String>,
}

impl Walk {
    pub fn is_empty(&self) -> bool {
        self.entry.is_none() && self.root.is_none()
    }

    /// Every id the walk names, so a caller can check them all.
    pub fn ids(&self) -> Vec<&str> {
        [self.entry.as_deref(), self.root.as_deref()]
            .into_iter()
            .flatten()
            .collect()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MapGraph {
    pub nodes: Vec<MapNode>,
    pub edges: Vec<Edge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapNode {
    pub id: String,
    pub state: State,
    pub beat: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub kind: String,
    pub state: State,
    pub label: Option<String>,
    /// A stable name for the prose that explains this connection. The story
    /// is a sibling file, `edges/<id>.md`, so a relation gets a paragraph
    /// without turning the map into a document.
    pub id: Option<String>,
    /// The story itself, when the file was there.
    pub story: Option<String>,
    /// The condition under which this connection is taken. Two edges leaving
    /// one node that carry a `when` are alternatives, which is how a picture
    /// of a program shows a decision instead of a bundle of arrows.
    pub when: Option<String>,
    /// How many of the target this relation refers to: `one` or `many`.
    /// A relationship diagram is only one when its ends say which.
    pub cardinality: Option<String>,
    /// Whether the target may be absent, drawn as `0..1` rather than `1`.
    pub optional: Option<bool>,
    /// The code that decides this relation, when the bundle names it.
    ///
    /// A condition is not a thing of its own — it is the branch a relation
    /// takes — so its evidence is the `if`, `match`, or `guard` that chooses
    /// the branch, not the two ends in general. That is a place in a file,
    /// which is what an anchor is, so an edge carries anchors the same way a
    /// node does. Usually one, sometimes two when both ends test something.
    pub anchors: Vec<Anchor>,
}

/// The two ends a relation can have. Kept as a token rather than a number
/// because it is drawn, and the drawing is the only thing that reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cardinality {
    One,
    Many,
}

impl Cardinality {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "one" => Cardinality::One,
            "many" => Cardinality::Many,
            _ => return None,
        })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Cardinality::One => "one",
            Cardinality::Many => "many",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViewFile {
    pub id: String,
    pub layer: String,
    pub ty: String,
    pub title: String,
    pub source: String,
    pub options: toml::Table,
    pub filter: Option<toml::Table>,
    pub dir: PathBuf,
}

/// One moment inside a session where the work changed direction.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Beat {
    pub id: String,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionStatus {
    Active,
    Closed,
}

impl SessionStatus {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "active" => SessionStatus::Active,
            "closed" => SessionStatus::Closed,
            _ => return None,
        })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            SessionStatus::Active => "active",
            SessionStatus::Closed => "closed",
        }
    }
}

/// A bounded episode of work, usually one conversation with an agent.
///
/// The session holds one fact that does all the scoping: `base`, the commit
/// it started from. Everything the session changed is `git diff <base>` —
/// no bookkeeping, no watcher, nothing that can fall out of step with the
/// repository. The story is how the session got from one to the other.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub title: String,
    pub status: SessionStatus,
    pub actor: Option<String>,
    pub started: Option<String>,
    pub base: Option<String>,
    pub feature: Option<String>,
    pub dir: PathBuf,
    pub story: Option<String>,
    pub beats: Vec<Beat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Decision {
    pub id: String,
    pub title: String,
    pub status: String,
    pub chosen: Option<String>,
    pub options: Vec<String>,
    pub dir: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct Diagnostic {
    pub severity: Severity,
    /// Machine-readable code, e.g. `node.kind`.
    pub code: &'static str,
    /// Bundle-relative file the problem is in, when there is one.
    pub file: Option<PathBuf>,
    pub message: String,
}

impl Diagnostic {
    pub fn error(code: &'static str, file: Option<PathBuf>, message: impl Into<String>) -> Self {
        Diagnostic {
            severity: Severity::Error,
            code,
            file,
            message: message.into(),
        }
    }

    pub fn warning(code: &'static str, file: Option<PathBuf>, message: impl Into<String>) -> Self {
        Diagnostic {
            severity: Severity::Warning,
            code,
            file,
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Vocabulary {
    pub edge_kinds: Vec<String>,
    pub ignored_env: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Budgets {
    pub max_words_node: u32,
    pub max_words_beat: u32,
    pub max_words_feature: u32,
    pub min_coverage: f32,
}

impl Budgets {
    /// Defaults live here so the loader and the check cannot disagree.
    pub const NODE_WORDS: u32 = 250;
    pub const BEAT_WORDS: u32 = 300;
    pub const FEATURE_WORDS: u32 = 600;
    pub const COVERAGE: f32 = 0.90;
}

impl Default for Budgets {
    fn default() -> Self {
        Budgets {
            max_words_node: Budgets::NODE_WORDS,
            max_words_beat: Budgets::BEAT_WORDS,
            max_words_feature: Budgets::FEATURE_WORDS,
            min_coverage: Budgets::COVERAGE,
        }
    }
}

/// Everything the bundle says, plus what went wrong reading it.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Workspace {
    /// The `.sight` directory.
    pub root: PathBuf,
    /// The repository root, i.e. `root.parent()`.
    pub repo: PathBuf,
    pub name: String,
    pub schema: u32,
    pub roots: Vec<String>,
    pub ignore: Vec<String>,
    pub budgets: Budgets,
    pub vocabulary: Vocabulary,
    pub walk: Walk,
    pub nodes: Vec<Node>,
    pub features: Vec<Feature>,
    pub sessions: Vec<Session>,
    pub diagnostics: Vec<Diagnostic>,
    /// Top-level keys in `workspace.toml` that nothing reads. Recorded by
    /// the loader, judged by the checker: a key nobody reads is a setting
    /// that silently did nothing, and that is a bug the file cannot show.
    #[serde(skip)]
    pub unknown_keys: Vec<String>,
}

impl Workspace {
    pub fn node(&self, id: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn feature(&self, id: &str) -> Option<&Feature> {
        self.features.iter().find(|f| f.id == id)
    }

    /// The session being written right now, if there is one.
    pub fn active_session(&self) -> Option<&Session> {
        self.sessions
            .iter()
            .find(|s| s.status == SessionStatus::Active)
    }

    pub fn session(&self, id: &str) -> Option<&Session> {
        self.sessions.iter().find(|s| s.id == id)
    }

    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error)
    }
}
