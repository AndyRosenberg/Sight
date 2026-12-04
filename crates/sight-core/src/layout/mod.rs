//! Placement: where the boxes go.
//!
//! Two layouts, one question each. `flow` answers "what happens, and what
//! matters most" and is the default, because the first thing a reader wants
//! from a picture of a system is the story of it: the most important thing
//! outermost, and everything it needs nested inside, in the order it is
//! needed. `structure` answers "what belongs to what" and draws folders.
//!
//! Neither is a solver. Both are deterministic single passes over the
//! index, so the same bundle draws the same picture on every machine and
//! two screenshots a week apart can be compared.

pub mod flow;
pub mod tree;

use std::collections::HashMap;

use crate::index::Index;

pub use tree::{LEAF_H, LEAF_W, PAD, TITLE_H};

/// Which end of the story the picture starts from. A flow is the same
/// system either way; what changes is what sits at the outside of the
/// picture, and therefore what a reader sees first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Direction {
    /// Start at what a person experiences and nest the consequences inside
    /// it. The outside of the picture is the surface; the inside is the
    /// result. This is the default because a reader arrives from outside.
    #[default]
    TopDown,
    /// Start at the most important thing happening under the hood and nest
    /// what it touches inside it. The outside of the picture is the work;
    /// the inside is everything that work moves.
    BottomUp,
}

impl Direction {
    pub fn parse(name: &str) -> Option<Direction> {
        match name.trim().to_ascii_lowercase().replace('-', "_").as_str() {
            "top_down" | "topdown" => Some(Direction::TopDown),
            "bottom_up" | "bottomup" => Some(Direction::BottomUp),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Direction::TopDown => "top_down",
            Direction::BottomUp => "bottom_up",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Rank by data flow. Domains are colour, not containment.
    #[default]
    Flow,
    /// Containers around children. Domains are boxes.
    Structure,
}

impl Mode {
    pub fn parse(name: &str) -> Option<Mode> {
        match name {
            "flow" => Some(Mode::Flow),
            "structure" | "tree" => Some(Mode::Structure),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Flow => "flow",
            Mode::Structure => "structure",
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Box2 {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Box2 {
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
}

pub struct Placement {
    pub boxes: HashMap<u32, Box2>,
    /// Drawn children of each container, in draw order. Empty in flow mode,
    /// where nothing is drawn inside anything.
    pub children: HashMap<u32, Vec<u32>>,
    /// Nodes the layout actually placed. Flow mode drops containers,
    /// because a container has no position of its own in a pipeline.
    pub drawn: Vec<u32>,
    /// How deep in the picture a node sits: its column in a pipeline, its
    /// importance in a flow. Zero is the outside.
    pub ranks: HashMap<u32, u32>,
    /// The box this box sits inside, in flow mode. A container in structure
    /// mode is a folder, which is a different claim, so it is not here.
    pub parent: HashMap<u32, u32>,
    /// Hops from where the story starts, which is the same number as how
    /// deep in the picture the box sits: zero is the outermost box, and the
    /// flow itself. A node missing from this map is not part of the story.
    /// The layout still places it, apart from the tree, but a view should
    /// not present it as a step.
    pub distance: HashMap<u32, u32>,
}

impl Placement {
    pub fn empty() -> Placement {
        Placement {
            boxes: HashMap::new(),
            children: HashMap::new(),
            drawn: Vec::new(),
            ranks: HashMap::new(),
            parent: HashMap::new(),
            distance: HashMap::new(),
        }
    }
}

/// A drawn child of each node, in draw order. Both layouts need it: one to
/// nest, the other to know what is a container and therefore not a step.
pub fn children_of(idx: &Index, drawn: &[u32]) -> HashMap<u32, Vec<u32>> {
    let set: std::collections::HashSet<u32> = drawn.iter().copied().collect();
    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
    for &node in drawn {
        let parent = idx.nodes[node as usize].parent;
        if parent != crate::index::NO_PARENT && set.contains(&parent) {
            children.entry(parent).or_default().push(node);
        }
    }
    for list in children.values_mut() {
        list.sort_by_key(|&i| (idx.kind(i).rank(), idx.name(i).to_string()));
    }
    children
}

pub fn place(
    idx: &Index,
    drawn: &[u32],
    edges: &[(u32, u32)],
    mode: Mode,
    start: Option<u32>,
    direction: Direction,
) -> Placement {
    match mode {
        Mode::Flow => flow::place(idx, drawn, edges, start, direction),
        Mode::Structure => tree::place(idx, drawn),
    }
}
