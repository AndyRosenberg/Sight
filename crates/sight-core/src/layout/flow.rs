//! Flow: the story of what happens, drawn as nesting.
//!
//! A flow is not a scatter of boxes with arrows between them. It is a story,
//! and a story has a shape: the most important thing in it is the outermost
//! box, and everything the story needs in order to happen sits inside that
//! box, in the order it is needed. A reader who can see the shape can tell
//! what happens without reading a label, and the labels are there to confirm
//! what the shape already said.
//!
//! The shape comes from distance. Start at the place the story starts, take
//! one step out along every relation, and the place you reach first is the
//! place that matters first. That walk makes a spanning tree, and the tree is
//! the picture: depth in the tree is importance to the flow, so the outermost
//! box is the flow itself and the boxes inside it are what the flow needs.
//!
//! Two directions read the same tree. Top-down starts at the thing a person
//! experiences and nests the consequences inside it, so the outside of the
//! picture is the surface and the inside is the result. Bottom-up starts at
//! the thing the system is really doing and nests what that touches inside
//! it. Neither is more true; they answer different questions, and the caller
//! says which one it asked.
//!
//! Sizes are honest. A leaf is the smallest box that reads at a glance, and a
//! container is exactly its children plus a band for the title and padding to
//! breathe, so no box is ever bigger than what it holds. Children wrap at
//! three leaves a row, which keeps the width of the whole picture bounded by
//! its depth instead of by its node count: a bundle ten times larger gets
//! taller, not wider, and a picture that fits today keeps fitting.
//!
//! Nothing is dropped. A node the flow never reaches is not part of the
//! story, but it is still part of the system, so it is drawn apart from the
//! tree and dimmed. A flow that deletes the rest of the system teaches a
//! reader that the system is smaller than it is.

use std::collections::{HashMap, HashSet};

use crate::index::Index;

use super::{children_of, Box2, Direction, Placement};

/// The smallest box that reads at a glance. Below this a title wraps and the
/// picture stops being skimmable, which is the one thing it is for.
pub const LEAF_W: f32 = 208.0;
pub const LEAF_H: f32 = 52.0;
/// The band at the top of a box that holds something. The title lives at
/// the top of it and a condition hangs at the bottom of it, so the story
/// below starts clear of both. A band is nearly a leaf's height, which is
/// what makes nesting read as one rhythm rather than as two.
pub const BAND_H: f32 = 48.0;
pub const PAD: f32 = 16.0;
pub const GAP: f32 = 16.0;
pub const ROW_GAP: f32 = 14.0;
/// Space between two trees when the flow starts in more than one place.
pub const ROOT_GAP: f32 = 40.0;
/// Distance from the top-left of the picture to the first box.
pub const ORIGIN: f32 = 48.0;
/// Space between the story and the boxes that are not in it.
pub const APART: f32 = 72.0;
/// The widest a row of children may get before it wraps.
pub const ROW_W: f32 = LEAF_W * 3.0 + GAP * 2.0;

pub fn place(
    idx: &Index,
    drawn: &[u32],
    edges: &[(u32, u32)],
    start: Option<u32>,
    direction: Direction,
) -> Placement {
    let children = children_of(idx, drawn);

    // A container is not a step. At the level a reader asked for, a box that
    // holds other drawn boxes is the filing system, and the flow is what
    // happens between the things filed. The nesting in this picture is
    // importance, not folders.
    let mut steps: Vec<u32> = drawn
        .iter()
        .copied()
        .filter(|n| !children.contains_key(n))
        .collect();
    steps.sort_by_key(|&i| idx.name(i).to_string());
    if steps.is_empty() {
        return Placement::empty();
    }

    let slot: HashMap<u32, usize> = steps.iter().enumerate().map(|(s, &n)| (n, s)).collect();
    let n = steps.len();

    // One arc per pair, so a pair of nodes that talk to each other six times
    // does not make six neighbours.
    let mut forward: HashSet<(usize, usize)> = HashSet::new();
    let mut near: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(a, b) in edges {
        let (Some(&a), Some(&b)) = (slot.get(&a), slot.get(&b)) else {
            continue;
        };
        if a == b || !forward.insert((a, b)) {
            continue;
        }
        near[a].push(b);
        near[b].push(a);
    }

    let roots = pick_roots(
        &steps,
        &near,
        &forward,
        start.and_then(|s| slot.get(&s).copied()),
        direction,
    );
    let (parent, depth) = walk(&near, &roots);

    // Order children the way the flow reaches them: what a box does comes
    // before what is done to it when the story runs outward, and the reverse
    // when it runs inward. Ties break on id so two runs agree.
    let mut kids: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (s, p) in parent.iter().enumerate() {
        if let Some(p) = *p {
            kids[p].push(s);
        }
    }
    for list in kids.iter_mut() {
        list.sort_by_key(|&k| {
            let outward = forward.contains(&(parent[k].unwrap_or(k), k));
            let first = match direction {
                Direction::TopDown => !outward,
                Direction::BottomUp => outward,
            };
            (first, steps[k])
        });
    }

    // Size from the leaves up: a container is its children plus a band and
    // padding, so a box is never larger than what it actually holds.
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&s| (std::cmp::Reverse(depth[s]), steps[s]));
    let mut size: Vec<(f32, f32)> = vec![(LEAF_W, LEAF_H); n];
    let mut rows: Vec<Vec<Vec<usize>>> = vec![Vec::new(); n];
    for &s in &order {
        if kids[s].is_empty() {
            continue;
        }
        let mut packed: Vec<Vec<usize>> = Vec::new();
        let mut row: Vec<usize> = Vec::new();
        let mut row_w = 0.0f32;
        for &k in &kids[s] {
            let kw = size[k].0;
            if !row.is_empty() && row_w + GAP + kw > ROW_W {
                packed.push(std::mem::take(&mut row));
                row_w = 0.0;
            }
            row_w += if row.is_empty() { kw } else { GAP + kw };
            row.push(k);
        }
        if !row.is_empty() {
            packed.push(row);
        }
        let widest = packed
            .iter()
            .map(|r| r.iter().map(|&k| size[k].0).sum::<f32>() + GAP * (r.len() as f32 - 1.0))
            .fold(0.0f32, f32::max);
        let tall: f32 = packed
            .iter()
            .map(|r| r.iter().map(|&k| size[k].1).fold(0.0f32, f32::max))
            .sum::<f32>()
            + ROW_GAP * (packed.len() as f32 - 1.0);
        size[s] = (widest + PAD * 2.0, BAND_H + tall + PAD);
        rows[s] = packed;
    }

    // Place from the outside in. Children start below the band, left to
    // right, so reading order is the order the flow reaches them.
    let mut boxes: Vec<Box2> = vec![Box2::default(); n];
    let mut x = ORIGIN;
    for &root in &roots {
        place_at(root, x, ORIGIN, &rows, &size, &mut boxes);
        x += size[root].0 + ROOT_GAP;
    }

    // What the flow never reaches is drawn apart, below the story, in the
    // same reading order. It is not part of what happens, and the picture
    // says so by not putting it inside.
    let story_bottom = roots
        .iter()
        .map(|&r| boxes[r].bottom())
        .fold(0.0f32, f32::max);
    let mut apart: Vec<usize> = (0..n)
        .filter(|&s| parent[s].is_none() && !roots.contains(&s))
        .collect();
    apart.sort_by_key(|&s| steps[s]);
    let (mut ax, mut ay) = (ORIGIN, story_bottom + APART);
    for s in apart {
        if ax > ORIGIN && ax + LEAF_W > ORIGIN + ROW_W {
            ax = ORIGIN;
            ay += LEAF_H + GAP;
        }
        boxes[s] = Box2 {
            x: ax,
            y: ay,
            w: LEAF_W,
            h: LEAF_H,
        };
        ax += LEAF_W + GAP;
    }

    let mut out = Placement::empty();
    for (s, &node) in steps.iter().enumerate() {
        out.boxes.insert(node, boxes[s]);
        out.drawn.push(node);
        out.ranks.insert(node, depth[s]);
        if let Some(p) = parent[s] {
            out.parent.insert(node, steps[p]);
            out.distance.insert(node, depth[s]);
        }
    }
    // The roots are rank zero: the outermost box is the story itself.
    for &root in &roots {
        out.distance.insert(steps[root], 0);
    }
    out
}

/// Where the story starts. An explicit start wins, because a reader who
/// pointed at a box meant it. Otherwise the bundle's walk decides: the thing
/// a person does for top-down, the thing the system is made of for
/// bottom-up. A bundle with no walk still gets a picture, so the flow starts
/// where the arrows do: the boxes nothing points at, or, reading inward, the
/// boxes that point at nothing.
fn pick_roots(
    steps: &[u32],
    near: &[Vec<usize>],
    forward: &HashSet<(usize, usize)>,
    start: Option<usize>,
    direction: Direction,
) -> Vec<usize> {
    if let Some(s) = start {
        return vec![s];
    }
    let n = steps.len();
    let mut incoming = vec![false; n];
    let mut outgoing = vec![false; n];
    for &(a, b) in forward {
        outgoing[a] = true;
        incoming[b] = true;
    }
    let ends: Vec<usize> = (0..n)
        .filter(|&s| match direction {
            Direction::TopDown => !incoming[s],
            Direction::BottomUp => !outgoing[s],
        })
        .collect();
    // Every box has an arrow in and an arrow out: the flow is a loop, and
    // the only honest place to start a loop is anywhere. The first box in
    // id order is stable and the reader can see the cycle for what it is.
    if ends.is_empty() {
        return vec![(0..n).max_by_key(|&s| near[s].len()).unwrap_or(0)];
    }
    ends
}

/// Distance from the starts, undirected. The first box to reach another one
/// is its parent, which is what makes the tree read as a story rather than as
/// a shortest-path table: a box belongs to the nearest thing that needed it.
fn walk(near: &[Vec<usize>], roots: &[usize]) -> (Vec<Option<usize>>, Vec<u32>) {
    let n = near.len();
    let mut parent: Vec<Option<usize>> = vec![None; n];
    let mut depth: Vec<u32> = vec![0; n];
    let mut seen = vec![false; n];
    let mut queue: std::collections::VecDeque<usize> = std::collections::VecDeque::new();
    for &r in roots {
        seen[r] = true;
        queue.push_back(r);
    }
    while let Some(s) = queue.pop_front() {
        let mut next = near[s].clone();
        next.sort_unstable();
        for t in next {
            if !seen[t] {
                seen[t] = true;
                parent[t] = Some(s);
                depth[t] = depth[s] + 1;
                queue.push_back(t);
            }
        }
    }
    (parent, depth)
}

fn place_at(
    s: usize,
    x: f32,
    y: f32,
    rows: &[Vec<Vec<usize>>],
    size: &[(f32, f32)],
    boxes: &mut [Box2],
) {
    boxes[s] = Box2 {
        x,
        y,
        w: size[s].0,
        h: size[s].1,
    };
    let mut cy = y + BAND_H;
    for row in &rows[s] {
        let mut cx = x + PAD;
        for &k in row {
            place_at(k, cx, cy, rows, size, boxes);
            cx += size[k].0 + GAP;
        }
        cy += row.iter().map(|&k| size[k].1).fold(0.0f32, f32::max) + ROW_GAP;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_container_is_its_children_plus_a_band() {
        // Two leaves side by side inside one container.
        let size = [(LEAF_W, LEAF_H), (LEAF_W, LEAF_H), (0.0, 0.0)];
        let rows = vec![vec![], vec![], vec![vec![0, 1]]];
        let mut boxes = vec![Box2::default(); 3];
        let mut size = size;
        size[2] = (LEAF_W * 2.0 + GAP + PAD * 2.0, BAND_H + LEAF_H + PAD);
        place_at(2, 0.0, 0.0, &rows, &size, &mut boxes);
        assert_eq!(boxes[2].w, LEAF_W * 2.0 + GAP + PAD * 2.0);
        assert_eq!(boxes[0].x, PAD);
        assert_eq!(boxes[0].y, BAND_H);
        assert_eq!(boxes[1].x, PAD + LEAF_W + GAP);
    }
}
