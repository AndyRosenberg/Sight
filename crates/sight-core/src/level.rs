//! Coarsening.
//!
//! A level is the number of segments in a node id, so the level is a
//! function of the tree and cannot disagree with it. At level `L` every
//! node with depth at most `L` is drawn, and every edge is lifted to the
//! pair of ancestors that are actually on screen.
//!
//! An edge whose ends lift to the same node is not a self-loop. It becomes
//! an internal count on that node, which is the number that tells you
//! whether a box is cohesive or just a folder with a label.

use crate::index::{Index, NO_PARENT};

/// Readability, not performance. A thousand edges on one screen says
/// nothing however fast it draws, which is why these constants belong to
/// perception and do not move when the renderer improves.
pub const MAX_NODES: usize = 300;
pub const MAX_EDGE_RATIO: f32 = 1.5;
/// Below this many edges nothing is dense, because two dozen arrows on one
/// screen read fine however few boxes they join. Without the floor the
/// ratio fires on a dozen domains and the warning stops meaning anything.
pub const MIN_DENSE_EDGES: usize = 24;
/// A single hub wired to everything is unreadable whatever the average is,
/// and a hub is a design smell worth naming. This is a different measure
/// from the edge ratio, not a looser version of it.
pub const MAX_HUB_DEGREE: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct Density {
    pub nodes: usize,
    pub edges: usize,
    pub degree: f32,
    pub max_degree: usize,
    pub within_budget: bool,
}

impl Density {
    pub fn of(nodes: usize, edges: usize, max_degree: usize) -> Density {
        let degree = if nodes == 0 {
            0.0
        } else {
            (edges as f32 * 2.0) / nodes as f32
        };
        Density {
            nodes,
            edges,
            degree,
            max_degree,
            within_budget: nodes <= MAX_NODES
                && (edges <= MIN_DENSE_EDGES || (edges as f32) <= MAX_EDGE_RATIO * nodes as f32)
                && max_degree <= MAX_HUB_DEGREE,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CoarseEdge {
    pub src: u32,
    pub dst: u32,
    pub kind: u8,
    /// How many original edges this one stands for.
    pub count: u32,
    /// Index into `Index::edges` of the first original edge behind this one.
    /// When `count` is 1 the attributes of that edge are the attributes of
    /// this one; when it is more they are not, and a view says nothing
    /// rather than picking one of several truths.
    pub sample: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Coarse {
    pub level: u8,
    /// Drawn nodes, in index order.
    pub nodes: Vec<u32>,
    pub edges: Vec<CoarseEdge>,
    /// `(node, count)` for edges that collapsed inside the node.
    pub internal: Vec<(u32, u32)>,
    pub density: Density,
}

impl Default for Density {
    fn default() -> Self {
        Density::of(0, 0, 0)
    }
}

/// The deepest ancestor at or above `level`, following real parent links.
/// A prefix that has no node of its own is skipped rather than invented.
fn ancestor(idx: &Index, mut node: u32, level: u8) -> u32 {
    loop {
        let rec = &idx.nodes[node as usize];
        if rec.depth <= level || rec.parent == NO_PARENT {
            return node;
        }
        node = rec.parent;
    }
}

pub fn coarsen(idx: &Index, level: u8) -> Coarse {
    let level = level.max(1);
    let mut drawn = Vec::new();
    for &i in idx.up_to_level(level) {
        if idx.nodes[i as usize].depth <= level {
            drawn.push(i);
        }
    }

    // Map every node to the drawn node that represents it.
    let mut rep: Vec<u32> = vec![u32::MAX; idx.nodes.len()];
    for &i in &drawn {
        rep[i as usize] = i;
    }
    for i in 0..idx.nodes.len() as u32 {
        if rep[i as usize] == u32::MAX {
            let a = ancestor(idx, i, level);
            rep[i as usize] = if rep[a as usize] != u32::MAX {
                a
            } else {
                u32::MAX
            };
        }
    }

    // Lift, then merge parallel edges.
    let mut merged: std::collections::HashMap<(u32, u32, u8), (u32, u32)> = Default::default();
    let mut internal: std::collections::HashMap<u32, u32> = Default::default();
    for (at, e) in idx.edges.iter().enumerate() {
        let (src, dst) = (rep[e.src as usize], rep[e.dst as usize]);
        if src == u32::MAX || dst == u32::MAX {
            continue;
        }
        if src == dst {
            *internal.entry(src).or_default() += 1;
        } else {
            let slot = merged.entry((src, dst, e.kind)).or_insert((0, at as u32));
            slot.0 += 1;
        }
    }

    let mut edges: Vec<CoarseEdge> = merged
        .into_iter()
        .map(|((src, dst, kind), (count, sample))| CoarseEdge {
            src,
            dst,
            kind,
            count,
            sample,
        })
        .collect();
    edges.sort_by_key(|e| (e.src, e.dst, e.kind));

    let mut internal: Vec<(u32, u32)> = internal.into_iter().collect();
    internal.sort();

    let mut degree: std::collections::HashMap<u32, usize> = Default::default();
    for e in &edges {
        *degree.entry(e.src).or_default() += 1;
        *degree.entry(e.dst).or_default() += 1;
    }
    let max_degree = degree.values().copied().max().unwrap_or(0);
    let density = Density::of(drawn.len(), edges.len(), max_degree);
    Coarse {
        level,
        nodes: drawn,
        edges,
        internal,
        density,
    }
}

/// Every level the bundle has, with its density. `default` is the coarsest
/// level that is still readable, never coarser than 1.
#[derive(Debug, Clone)]
pub struct LevelReport {
    pub level: u8,
    pub density: Density,
    pub is_default: bool,
}

pub fn report(idx: &Index) -> Vec<LevelReport> {
    let max = idx.max_depth.max(1);
    let mut rows: Vec<LevelReport> = (1..=max)
        .map(|level| LevelReport {
            level,
            density: coarsen(idx, level).density,
            is_default: false,
        })
        .collect();

    // Level 1 is the default because level 1 is the whole system. The
    // budget never moves the camera; it only has something to say.
    if let Some(row) = rows.first_mut() {
        row.is_default = true;
    }
    rows
}

/// The whole system, always. Not a function of the budget: a view that
/// picks its own resolution is a view whose coordinates stop meaning
/// anything between two launches.
pub fn default_level(_idx: &Index) -> u8 {
    1
}
