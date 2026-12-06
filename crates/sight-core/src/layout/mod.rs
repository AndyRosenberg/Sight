//! Placement: where the boxes go.
//!
//! One layout, one question: what happens next. A box per step, an arrow for
//! every relation, and each row below the one that caused it, starting at the
//! top with the thing a person does. A folder is not a step, so it is not
//! drawn: the filing system is what the code is called, not what it does.
//!
//! This is not a solver. It is a deterministic single pass over the index, so
//! the same bundle draws the same picture on every machine and two screenshots
//! a week apart can be compared.

pub mod flow;

use std::collections::HashMap;

use crate::index::Index;

pub use flow::{GAP, LEAF_H, LEAF_W, ORIGIN, ROW_GAP};

/// Which end of the story the picture starts from. A flow is the same system
/// either way; what changes is what sits at the top of the picture, and
/// therefore what a reader sees first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Direction {
    /// Start at what a person does and follow what it touches down the page.
    /// The default, because a reader arrives from outside and wants to see
    /// what the surface sets in motion.
    #[default]
    TopDown,
    /// Start at the work the system does and follow what leads to it. The
    /// same chain read backwards, for a reader who knows what the change is
    /// and wants to know what it reaches.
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
    /// Nodes the layout actually placed. A folder is dropped, because a
    /// folder has no position of its own in a story.
    pub drawn: Vec<u32>,
    /// Which row of the picture a node sits in. Zero is the top row, and it
    /// is always where the story starts.
    pub ranks: HashMap<u32, u32>,
    /// Hops from where the story starts: zero is the first thing that
    /// happens. A node missing from this map is not part of the story. The
    /// layout still places it, below the chain, but a view should not present
    /// it as a step.
    pub distance: HashMap<u32, u32>,
}

impl Placement {
    pub fn empty() -> Placement {
        Placement {
            boxes: HashMap::new(),
            drawn: Vec::new(),
            ranks: HashMap::new(),
            distance: HashMap::new(),
        }
    }
}

/// A drawn child of each node, in draw order.
///
/// The flow uses it for one thing: a node whose children are also drawn is
/// the filing system, and a filing system is not a step in a story.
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
    start: Option<u32>,
    direction: Direction,
    cast: Option<&std::collections::HashSet<String>>,
) -> Placement {
    flow::place(idx, drawn, edges, start, direction, cast)
}
