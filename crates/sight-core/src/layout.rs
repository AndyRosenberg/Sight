//! Placement.
//!
//! A container is a box around its children, not a box beside them. That
//! one rule is the difference between a diagram that shows structure and a
//! flat list of every node at every depth, which is what a graph looks like
//! when levels are added without nesting.
//!
//! The algorithm is a row-packed tree, measured bottom-up and placed
//! top-down. No solver: it is deterministic, it runs in one pass, and it
//! never produces a crossing that the input order did not already imply.
//! A real layered solver replaces this file, not the call site.

use std::collections::HashMap;

use crate::index::Index;

pub const LEAF_W: f32 = 196.0;
pub const LEAF_H: f32 = 50.0;
pub const TITLE_H: f32 = 24.0;
pub const PAD: f32 = 12.0;
pub const GAP: f32 = 12.0;
/// How wide a row of siblings may get before it wraps. Wide enough for
/// three leaves, so a domain with three modules reads as one group.
pub const INNER_W: f32 = LEAF_W * 3.0 + GAP * 2.0;
/// How wide the top-level row may get before it wraps.
pub const OUTER_W: f32 = 1240.0;
pub const ORIGIN: f32 = 56.0;
/// Space between top-level boxes. Wide enough that two hulls never share
/// an edge, because a shared edge reads as one big box.
pub const ROOT_GAP: f32 = 40.0;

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
    /// Drawn children of each container, in draw order.
    pub children: HashMap<u32, Vec<u32>>,
}

pub fn place(idx: &Index, drawn: &[u32]) -> Placement {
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

    // Roots keep the caller's order, which is domain-sorted.
    let roots: Vec<u32> = drawn
        .iter()
        .copied()
        .filter(|node| {
            let parent = idx.nodes[*node as usize].parent;
            parent == crate::index::NO_PARENT || !set.contains(&parent)
        })
        .collect();

    let mut placement = Placement {
        boxes: HashMap::with_capacity(drawn.len()),
        children: children.clone(),
    };

    let mut sizes: HashMap<u32, Box2> = HashMap::with_capacity(drawn.len());
    for &root in &roots {
        measure(idx, root, &children, &mut sizes);
    }

    let mut x = ORIGIN;
    let mut y = ORIGIN;
    let mut row_h = 0.0f32;
    let mut filled = false;
    for &root in &roots {
        let size = sizes[&root];
        if filled && x + size.w > OUTER_W {
            x = ORIGIN;
            y += row_h + ROOT_GAP;
            row_h = 0.0;
        }
        emit(root, x, y, &sizes, &children, &mut placement);
        x += size.w + ROOT_GAP;
        row_h = row_h.max(size.h);
        filled = true;
    }

    placement
}

fn measure(
    idx: &Index,
    node: u32,
    children: &HashMap<u32, Vec<u32>>,
    sizes: &mut HashMap<u32, Box2>,
) -> Box2 {
    let kids = children.get(&node).cloned().unwrap_or_default();
    if kids.is_empty() {
        let h = if idx.kind(node).band() == crate::model::Band::Code {
            LEAF_H
        } else {
            LEAF_H - 8.0
        };
        let size = Box2 { x: 0.0, y: 0.0, w: LEAF_W, h };
        sizes.insert(node, size);
        return size;
    }

    // Children flow left to right inside the parent, wrapping at INNER_W.
    let mut x = PAD;
    let mut y = TITLE_H + PAD;
    let mut row_h = 0.0f32;
    let mut inner_w = 0.0f32;
    for kid in kids {
        let size = measure(idx, kid, children, sizes);
        if x > PAD && x + size.w > INNER_W + PAD {
            x = PAD;
            y += row_h + GAP;
            row_h = 0.0;
        }
        sizes.get_mut(&kid).unwrap().x = x;
        sizes.get_mut(&kid).unwrap().y = y;
        x += size.w + GAP;
        row_h = row_h.max(size.h);
        inner_w = inner_w.max(x - GAP);
    }

    let size = Box2 {
        x: 0.0,
        y: 0.0,
        w: inner_w + PAD,
        h: y + row_h + PAD,
    };
    sizes.insert(node, size);
    size
}

fn emit(
    node: u32,
    x: f32,
    y: f32,
    sizes: &HashMap<u32, Box2>,
    children: &HashMap<u32, Vec<u32>>,
    out: &mut Placement,
) {
    let size = sizes[&node];
    out.boxes.insert(
        node,
        Box2 { x, y, w: size.w, h: size.h },
    );
    let kids = children.get(&node).cloned().unwrap_or_default();
    for kid in kids {
        let kid_size = sizes[&kid];
        emit(kid, x + kid_size.x, y + kid_size.y, sizes, children, out);
    }
}
