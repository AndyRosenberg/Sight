//! Slices: what is on screen, and nothing else.
//!
//! The model never crosses the process boundary. A view asks for a level
//! and a viewport and gets back exactly the nodes it can draw. That is the
//! rule that makes the whole pipeline flat in model size, because there is
//! no command that returns the model for a view to accidentally use.

use serde::Serialize;

use crate::index::Index;
use crate::level::{self, Density};
use crate::model::{Band, MapGraph, NodeKind, State};

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn contains(&self, x: f32, y: f32, pad: f32) -> bool {
        x >= self.x - pad
            && x <= self.x + self.w + pad
            && y >= self.y - pad
            && y <= self.y + self.h + pad
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SliceNode {
    pub id: String,
    pub title: String,
    /// One sentence on what this part does, in the words its author used.
    /// A picture of boxes labelled only with their names makes a reader open
    /// each one to find out what it is for.
    pub summary: String,
    pub kind: &'static str,
    pub band: &'static str,
    pub state: &'static str,
    pub depth: u8,
    /// Children drawn inside this box at the current level.
    pub children: u32,
    /// Children in the model, drawn or not. A node with children that are
    /// not drawn is a door; one whose children are drawn is a group.
    pub has_children: bool,
    /// Edges that collapsed inside this node. High means cohesive.
    pub internal: u32,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// The primary anchor's path, or empty. A view that filters by folder
    /// needs this on the node; asking per box would be one request each.
    pub path: String,
    /// How far the story travels to reach this box: zero is where it starts,
    /// one is what that touches. `None` means the flow never reaches this
    /// box, and the view draws it apart.
    pub distance: Option<u32>,
    /// This box is part of the story the reader chose. False means the box
    /// belongs to another feature, and the view dims it rather than hiding
    /// it, because a story that removes the rest of the system teaches a
    /// reader that the system is smaller than it is.
    pub in_feature: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SliceEdge {
    pub from: String,
    pub to: String,
    pub kind: String,
    pub count: u32,
    pub state: &'static str,
    /// The condition on this path, when the edge stands for exactly one
    /// original edge. Empty when unconditional or ambiguous.
    pub when: String,
    /// `one` or `many`, when the edge stands for exactly one relation.
    pub cardinality: Option<&'static str>,
    /// The target may be absent. Meaningless without a cardinality.
    pub optional: bool,
    /// Prose exists for this arrow, so it can be opened. A merged edge says
    /// no: it stands for several relations and may explain none of them.
    pub has_story: bool,
    /// The declared edge this arrow stands for, when it stands for exactly
    /// one. A coarse level draws `cli -> core` where the bundle declares
    /// `cli.serve -> core.slice`, and the story belongs to the declared edge,
    /// not to the pair of boxes that happened to lift to the same arrow.
    /// Empty when the arrow merges several relations.
    pub source: String,
    pub target: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Slice {
    pub level: u8,
    pub nodes: Vec<SliceNode>,
    pub edges: Vec<SliceEdge>,
    pub density: Density,
    /// Drawn before the viewport cull, so a view can say "412 of 1,240".
    pub total: usize,
    pub truncated: bool,
    pub order: &'static str,
    pub bounds: Rect,
    /// The node the story started from, echoed so a view can say what the
    /// outside of the picture means without asking again.
    pub origin: Option<String>,
    /// Which end of the story the picture was drawn from.
    pub direction: &'static str,
}

pub struct Request<'a> {
    pub level: u8,
    /// Draw only this subtree. `None` is the whole workspace.
    pub scope: Option<&'a str>,
    pub viewport: Option<Rect>,
    pub limit: usize,
    /// Feature map, when the slice belongs to a feature. Gives states.
    pub map: Option<&'a MapGraph>,
    /// Where the story starts. `None` lets the layout find the ends of the
    /// graph, which is the only answer available to a bundle with no walk.
    pub from: Option<&'a str>,
    /// Which end of the story to start from.
    pub direction: crate::layout::Direction,
}

impl Default for Request<'_> {
    fn default() -> Self {
        Request {
            level: 1,
            scope: None,
            viewport: None,
            limit: 5_000,
            map: None,
            from: None,
            direction: crate::layout::Direction::default(),
        }
    }
}

pub fn build(idx: &Index, req: &Request<'_>) -> Slice {
    let mut coarse = level::coarsen(idx, req.level);

    // A scope is a prefix, not a selector. `editor` means the subtree
    // rooted at `editor` and nothing else, so drilling in never has to
    // explain why a neighbour appeared.
    if let Some(scope) = req.scope {
        let inside = |idx: &Index, node: u32| {
            let id = idx.name(node);
            id == scope || id.starts_with(&format!("{scope}."))
        };
        coarse.nodes.retain(|&i| inside(idx, i));
        coarse
            .edges
            .retain(|e| inside(idx, e.src) && inside(idx, e.dst));
        coarse.internal.retain(|(i, _)| inside(idx, *i));
    }
    let total = coarse.nodes.len();

    let state_of = |id: &str| -> State {
        req.map
            .and_then(|m| m.nodes.iter().find(|n| n.id == id).map(|n| n.state))
            .unwrap_or(State::Unchanged)
    };

    // Placement. Authored positions in layout.toml override it, because
    // layout never affects meaning and deleting it only changes the picture.
    let arcs: Vec<(u32, u32)> = coarse.edges.iter().map(|e| (e.src, e.dst)).collect();
    // A story starts at a place, and a level may not draw that place: at
    // level one the thing a person clicks sits inside a domain box, and the
    // box is what the reader can see. So the start is the deepest drawn node
    // that contains the id asked for. A story works at every zoom instead of
    // dragging the reader into a level they did not ask for.
    let deepest = |id: &str| {
        coarse
            .nodes
            .iter()
            .copied()
            .filter(|&i| {
                let name = idx.name(i);
                name == id || id.starts_with(&format!("{name}."))
            })
            .max_by_key(|&i| idx.name(i).len())
    };
    // A reading says where it starts twice. Once by pointing at a box, and
    // once by the order it lists its parts in, because the author of a
    // feature met them in an order and wrote that down. So a feature with no
    // explicit origin still starts at the first part the reader is told
    // about, and the story walks out from there instead of from whichever
    // box happens to have no arrows in.
    let start = req.from.map(str::to_string).or_else(|| {
        req.map.and_then(|m| {
            m.nodes
                .iter()
                .find(|n| !n.id.is_empty())
                .map(|n| n.id.clone())
        })
    });
    let origin = start.as_deref().and_then(deepest);
    // Which boxes the chosen feature touches. A feature names the nodes it
    // talks about, and a box is in the story when it is one of them or holds
    // one of them: at level one the story's nodes are inside domain boxes,
    // and a domain that contains a character belongs to the cast.
    let touched: Option<std::collections::HashSet<String>> = req.map.map(|map| {
        let mut set = std::collections::HashSet::new();
        for node in &map.nodes {
            let mut id = node.id.as_str();
            loop {
                set.insert(id.to_string());
                match id.rfind('.') {
                    Some(cut) => id = &id[..cut],
                    None => break,
                }
            }
        }
        set
    });

    let placement = crate::layout::place(
        idx,
        &coarse.nodes,
        &arcs,
        origin,
        req.direction,
        touched.as_ref(),
    );
    // A folder is not a step, so the nodes the layout placed are the nodes to
    // draw. Dropping the rest here is what keeps the picture a story rather
    // than a filing cabinet with arrows on it.
    let keep: std::collections::HashSet<u32> = placement.drawn.iter().copied().collect();
    coarse.nodes.retain(|i| keep.contains(i));
    coarse
        .edges
        .retain(|e| keep.contains(&e.src) && keep.contains(&e.dst));
    coarse.internal.retain(|(i, _)| keep.contains(i));
    let internal: std::collections::HashMap<u32, u32> = coarse.internal.iter().copied().collect();

    let boxes = placement.boxes.clone();

    let mut nodes = Vec::with_capacity(coarse.nodes.len());
    for &i in &coarse.nodes {
        let id = idx.name(i).to_string();
        let kind = idx.kind(i);
        let area = boxes.get(&i).copied().unwrap_or_default();
        nodes.push(SliceNode {
            title: idx.title(i).to_string(),
            summary: idx.summary(i).to_string(),
            kind: kind.as_str(),
            band: band_name(kind.band()),
            state: state_of(&id).as_str(),
            depth: idx.nodes[i as usize].depth,
            children: idx
                .children(i)
                .map(|c| c.iter().filter(|c| coarse.nodes.contains(c)).count() as u32)
                .unwrap_or(0),
            has_children: idx.children(i).is_some_and(|c| !c.is_empty()),
            internal: internal.get(&i).copied().unwrap_or(0),
            x: area.x,
            y: area.y,
            w: area.w,
            h: area.h,
            in_feature: touched.as_ref().is_none_or(|set| set.contains(&id)),
            id,
            path: idx.path(i).to_string(),
            distance: placement.distance.get(&i).copied(),
        });
    }

    let mut edges: Vec<SliceEdge> = coarse
        .edges
        .iter()
        .map(|e| {
            let from = idx.name(e.src).to_string();
            let to = idx.name(e.dst).to_string();
            let state = if state_of(&from) != State::Unchanged {
                state_of(&from)
            } else {
                state_of(&to)
            };
            // A merged edge is a summary of several relations, so it
            // carries none of their attributes: showing one of three
            // conditions would be a lie told in the singular.
            let only = if e.count == 1 {
                idx.edges.get(e.sample as usize)
            } else {
                None
            };
            SliceEdge {
                kind: idx.edge_kind_name(e.kind).to_string(),
                count: e.count,
                state: state.as_str(),
                when: only
                    .map(|r| idx.edge_when(r).to_string())
                    .unwrap_or_default(),
                cardinality: only.and_then(|r| r.cardinality()).map(|c| c.as_str()),
                optional: only.map(|r| r.optional).unwrap_or(false),
                has_story: only.map(|r| r.has_story).unwrap_or(false),
                source: only
                    .map(|r| idx.name(r.src).to_string())
                    .unwrap_or_default(),
                target: only
                    .map(|r| idx.name(r.dst).to_string())
                    .unwrap_or_default(),
                from,
                to,
            }
        })
        .collect();

    // Order is part of the contract: changed first, then runtime kinds.
    nodes.sort_by_key(|n| (state_rank(n.state), n.id.clone()));
    let mut truncated = false;
    if nodes.len() > req.limit {
        nodes.truncate(req.limit);
        truncated = true;
    }

    if let Some(vp) = req.viewport {
        let keep: std::collections::HashSet<String> = nodes
            .iter()
            .filter(|n| vp.contains(n.x + n.w / 2.0, n.y + n.h / 2.0, 120.0))
            .map(|n| n.id.clone())
            .collect();
        nodes.retain(|n| keep.contains(&n.id));
        edges.retain(|e| keep.contains(&e.from) && keep.contains(&e.to));
    }

    let bounds = bounds_of(&nodes);
    Slice {
        level: coarse.level,
        nodes,
        edges,
        density: coarse.density,
        total,
        truncated,
        order: "state,kind,id",
        bounds,
        origin: origin.map(|i| idx.name(i).to_string()),
        direction: req.direction.as_str(),
    }
}

fn bounds_of(nodes: &[SliceNode]) -> Rect {
    let mut x0 = f32::MAX;
    let mut y0 = f32::MAX;
    let mut x1 = f32::MIN;
    let mut y1 = f32::MIN;
    for n in nodes {
        x0 = x0.min(n.x);
        y0 = y0.min(n.y);
        x1 = x1.max(n.x + n.w);
        y1 = y1.max(n.y + n.h);
    }
    if nodes.is_empty() {
        return Rect {
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
        };
    }
    Rect {
        x: x0,
        y: y0,
        w: x1 - x0,
        h: y1 - y0,
    }
}

fn band_name(b: Band) -> &'static str {
    match b {
        Band::Runtime => "runtime",
        Band::Code => "code",
        Band::Service => "service",
    }
}

fn state_rank(s: &str) -> u8 {
    match s {
        "added" => 0,
        "changed" => 1,
        "removed" => 2,
        _ => 3,
    }
}

/// The kind a container draws as, when the container is a domain.
pub fn container_kind(idx: &Index, node: u32) -> NodeKind {
    idx.kind(node)
}
