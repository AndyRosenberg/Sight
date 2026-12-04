//! Flow: rank the nodes by how far the data has travelled.
//!
//! A picture of a program should answer "what happens next". That is a
//! direction, and a direction is a rank: the number of steps from the
//! beginning of the pipeline. Everything at rank 0 is where data enters,
//! rank 1 consumes it, and so on. Columns then read left to right as the
//! order of events, which is the one thing a grid of domains can never
//! show.
//!
//! Layered layout, four passes, no solver:
//!
//! 1. Break cycles. A dependency graph of a live system always has one —
//!    the loader reads the model, the model names the loader — and a
//!    ranking needs a DAG. Back edges are found by depth-first search and
//!    ignored for ranking only. They are still drawn, because a cycle is
//!    information, not an error.
//! 2. Rank by longest path. A node sits one column right of its furthest
//!    input, so an edge never points backwards and every path is as long
//!    as it really is.
//! 3. Order within a column by barycentre. Four sweeps, alternating
//!    direction, each column sorted by the average position of its
//!    neighbours. This is the cheapest crossing reduction that still
//!    settles, and it is stable: ties keep the id order.
//! 4. Place. A rank is a row, not a column: data enters at the top and the
//!    page is read downwards, which is the order prose is read in and the
//!    shape that fits a landscape window. Rows are centred against the
//!    widest one, so the picture reads as a shape rather than a staircase.

use std::collections::HashMap;

use crate::index::Index;

use super::{children_of, Box2, Placement};

pub const NODE_W: f32 = 208.0;
pub const NODE_H: f32 = 52.0;
/// Space between ranks, which is space between moments: tall enough for an
/// edge to be seen as a direction rather than as a line between neighbours.
pub const RANK_GAP: f32 = 68.0;
/// Space between two boxes in the same rank. They are alternatives at the
/// same moment, so they sit shoulder to shoulder.
pub const SIBLING_GAP: f32 = 28.0;
pub const ORIGIN: f32 = 48.0;
/// Sweeps of the barycentre heuristic. Two is visibly worse, six is not
/// visibly better, and this runs on every level change.
const SWEEPS: usize = 4;

pub fn place(idx: &Index, drawn: &[u32], edges: &[(u32, u32)], origin: Option<u32>) -> Placement {
    let children = children_of(idx, drawn);

    // A container has no step of its own: it is a folder. Drawing it in a
    // pipeline would put a filing cabinet in the middle of the data.
    let mut steps: Vec<u32> = drawn
        .iter()
        .copied()
        .filter(|node| !children.contains_key(node))
        .collect();
    steps.sort_by_key(|&i| idx.name(i).to_string());

    if steps.is_empty() {
        return Placement::empty();
    }

    let mut out = Placement {
        boxes: HashMap::with_capacity(steps.len()),
        children: HashMap::new(),
        drawn: steps.clone(),
        ranks: HashMap::new(),
        distance: HashMap::new(),
    };

    let index_of: HashMap<u32, usize> = steps
        .iter()
        .enumerate()
        .map(|(pos, &node)| (node, pos))
        .collect();
    let n = steps.len();

    // Only edges between two drawn steps can rank anything.
    let mut arcs: Vec<(usize, usize)> = Vec::with_capacity(edges.len());
    for &(src, dst) in edges {
        if let (Some(&a), Some(&b)) = (index_of.get(&src), index_of.get(&dst)) {
            if a != b {
                arcs.push((a, b));
            }
        }
    }
    arcs.sort_unstable();
    arcs.dedup();

    let back = back_edges(n, &arcs);
    let forward: Vec<(usize, usize)> = arcs
        .iter()
        .copied()
        .filter(|arc| !back.contains(arc))
        .collect();

    // A walk ranks by distance from where the reader started, not by how
    // long the longest path is. Both are "how far along", and they answer
    // different questions: the pipeline asks what happens next, the walk
    // asks what this click touches first.
    let mut walk: HashMap<u32, u32> = HashMap::new();
    let rank = match origin.and_then(|node| index_of.get(&node).copied()) {
        Some(start) => {
            let (rank, reached) = rank_by_distance(n, &arcs, start);
            for (pos, &node) in steps.iter().enumerate() {
                if let Some(hops) = reached[pos] {
                    walk.insert(node, hops);
                }
            }
            rank
        }
        None => rank_by_longest_path(n, &forward),
    };
    let columns = order_columns(n, &rank, &forward);
    let placed = position(&columns, n);

    for (pos, &node) in steps.iter().enumerate() {
        let area = placed[pos];
        out.boxes.insert(node, area);
        out.ranks.insert(node, rank[pos]);
    }
    out.distance = walk;
    out
}

/// Arcs that point back into the current search path. Ignored for ranking,
/// drawn like any other edge: a cycle in a dependency graph is a fact about
/// the system, and hiding it would make the picture lie.
fn back_edges(n: usize, arcs: &[(usize, usize)]) -> std::collections::HashSet<(usize, usize)> {
    let mut out: HashMap<usize, Vec<usize>> = HashMap::new();
    for &(a, b) in arcs {
        out.entry(a).or_default().push(b);
    }
    let mut state = vec![0u8; n]; // 0 unseen, 1 on the stack, 2 done
    let mut back = std::collections::HashSet::new();

    // Iterative, because a deep graph should not decide the stack size.
    for root in 0..n {
        if state[root] != 0 {
            continue;
        }
        let mut stack: Vec<(usize, usize)> = vec![(root, 0)];
        state[root] = 1;
        while let Some(&mut (node, ref mut cursor)) = stack.last_mut() {
            let kids = out.get(&node);
            let next = kids.and_then(|k| k.get(*cursor)).copied();
            match next {
                Some(child) => {
                    *cursor += 1;
                    match state[child] {
                        0 => {
                            state[child] = 1;
                            stack.push((child, 0));
                        }
                        1 => {
                            back.insert((node, child));
                        }
                        _ => {}
                    }
                }
                None => {
                    state[node] = 2;
                    stack.pop();
                }
            }
        }
    }
    back
}

/// Longest path from a source, so an edge never runs backwards and a node
/// sits one column past its furthest input rather than its nearest.
fn rank_by_longest_path(n: usize, forward: &[(usize, usize)]) -> Vec<u32> {
    let mut indegree = vec![0usize; n];
    let mut out: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(a, b) in forward {
        out[a].push(b);
        indegree[b] += 1;
    }

    let mut touched = vec![false; n];
    for &(a, b) in forward {
        touched[a] = true;
        touched[b] = true;
    }

    let mut rank = vec![0u32; n];
    let mut queue: std::collections::VecDeque<usize> =
        (0..n).filter(|i| indegree[*i] == 0).collect();
    while let Some(node) = queue.pop_front() {
        for &next in &out[node] {
            rank[next] = rank[next].max(rank[node] + 1);
            indegree[next] -= 1;
            if indegree[next] == 0 {
                queue.push_back(next);
            }
        }
    }

    // A node with no edges has no rank, and putting every such node in
    // column zero would read as "these all happen first". They sit in a
    // trailing column instead: present, not yet part of the pipeline.
    let deepest = rank.iter().copied().max().unwrap_or(0);
    for i in 0..n {
        if !touched[i] {
            rank[i] = deepest + 1;
        }
    }
    rank
}

/// Hops from the origin, ignoring direction.
///
/// The arrows still say which way the call goes; the rank says how far the
/// consequence has travelled. Direction is dropped because a click's
/// consequences run both ways — the handler calls a service, and the
/// service was called by the handler — and a rank that only followed
/// arrows would put half the story in a trailing column.
///
/// Anything the origin cannot reach is not part of the walk. It sits one
/// rank past the furthest thing that is, so it is visible and clearly
/// elsewhere rather than mixed in at rank zero.
fn rank_by_distance(
    n: usize,
    arcs: &[(usize, usize)],
    origin: usize,
) -> (Vec<u32>, Vec<Option<u32>>) {
    let mut near: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(a, b) in arcs {
        near[a].push(b);
        near[b].push(a);
    }

    let mut rank = vec![u32::MAX; n];
    rank[origin] = 0;
    let mut queue = std::collections::VecDeque::from([origin]);
    while let Some(node) = queue.pop_front() {
        for &next in &near[node] {
            if rank[next] == u32::MAX {
                rank[next] = rank[node] + 1;
                queue.push_back(next);
            }
        }
    }

    // The walk is the part that was reached. The rest is the wall: placed
    // one row past the furthest step, so it is visible and clearly not on
    // the way, but reported as `None` rather than as a distance, because
    // "four hops away" would be a lie about a node with no path at all.
    let farthest = rank
        .iter()
        .copied()
        .filter(|r| *r != u32::MAX)
        .max()
        .unwrap_or(0);
    let reached: Vec<Option<u32>> = rank
        .iter()
        .map(|r| if *r == u32::MAX { None } else { Some(*r) })
        .collect();
    for r in rank.iter_mut() {
        if *r == u32::MAX {
            *r = farthest + 1;
        }
    }
    (rank, reached)
}

/// Columns of node positions, ordered to keep neighbours near each other.
fn order_columns(n: usize, rank: &[u32], forward: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let depth = rank.iter().copied().max().unwrap_or(0) as usize + 1;
    let mut columns: Vec<Vec<usize>> = vec![Vec::new(); depth];
    for i in 0..n {
        columns[rank[i] as usize].push(i);
    }

    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut succs: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(a, b) in forward {
        preds[b].push(a);
        succs[a].push(b);
    }

    // Position of each node in its column, updated after every sort.
    let mut pos = vec![0f32; n];
    for column in &columns {
        for (i, &node) in column.iter().enumerate() {
            pos[node] = i as f32;
        }
    }

    for sweep in 0..SWEEPS {
        let down = sweep % 2 == 0;
        let range: Vec<usize> = if down {
            (1..depth).collect()
        } else {
            (0..depth.saturating_sub(1)).rev().collect()
        };
        for r in range {
            let neighbours = |node: usize| -> &Vec<usize> {
                if down {
                    &preds[node]
                } else {
                    &succs[node]
                }
            };
            let mut keyed: Vec<(f32, usize, usize)> = columns[r]
                .iter()
                .map(|&node| {
                    let near = neighbours(node);
                    let key = if near.is_empty() {
                        pos[node]
                    } else {
                        near.iter().map(|&k| pos[k]).sum::<f32>() / near.len() as f32
                    };
                    (key, node, r)
                })
                .collect();
            keyed.sort_by(|a, b| {
                a.0.partial_cmp(&b.0)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then(a.1.cmp(&b.1))
            });
            columns[r] = keyed.into_iter().map(|(_, node, _)| node).collect();
            for (i, &node) in columns[r].iter().enumerate() {
                pos[node] = i as f32;
            }
        }
    }
    columns
}

/// Rows become boxes. Every rank is a horizontal band, centred against the
/// widest one so a narrow stage sits in the middle of the page.
fn position(columns: &[Vec<usize>], n: usize) -> Vec<Box2> {
    let mut out = vec![Box2::default(); n];
    let widest = columns
        .iter()
        .map(|c| c.len() as f32 * NODE_W + c.len().saturating_sub(1) as f32 * SIBLING_GAP)
        .fold(0.0f32, f32::max);

    for (r, rank) in columns.iter().enumerate() {
        let width = rank.len() as f32 * NODE_W + rank.len().saturating_sub(1) as f32 * SIBLING_GAP;
        let left = ORIGIN + (widest - width) / 2.0;
        for (i, &node) in rank.iter().enumerate() {
            out[node] = Box2 {
                x: left + i as f32 * (NODE_W + SIBLING_GAP),
                y: ORIGIN + r as f32 * (NODE_H + RANK_GAP),
                w: NODE_W,
                h: NODE_H,
            };
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::rank_by_distance;

    /// 0 → 1 → 2 → 3, plus 4, which nothing touches.
    fn chain() -> Vec<(usize, usize)> {
        vec![(0, 1), (1, 2), (2, 3)]
    }

    #[test]
    fn distance_counts_hops_both_ways() {
        // From 2: 1 and 3 are one hop, 0 is two, and 4 is nowhere.
        let (rank, reached) = rank_by_distance(5, &chain(), 2);
        assert_eq!(&rank[..4], &[2, 1, 0, 1]);
        assert_eq!(&reached[..4], &[Some(2), Some(1), Some(0), Some(1)]);
    }

    #[test]
    fn an_arrow_pointing_at_the_origin_is_still_one_hop() {
        // The same chain drawn backwards ranks the same, because a click's
        // consequences run in both directions.
        let backwards: Vec<(usize, usize)> = chain().iter().map(|&(a, b)| (b, a)).collect();
        assert_eq!(
            rank_by_distance(5, &backwards, 2).0,
            rank_by_distance(5, &chain(), 2).0
        );
    }

    #[test]
    fn what_the_origin_cannot_reach_sits_past_the_end() {
        // 4 is unreachable, so it goes one rank past the furthest thing
        // that is reachable. Rank zero would claim it happens first.
        let (rank, reached) = rank_by_distance(5, &chain(), 2);
        assert_eq!(rank[4], 3);
        // And it is not given a distance: "three hops away" would be a lie
        // about a node with no path at all.
        assert_eq!(reached[4], None);
    }

    #[test]
    fn the_origin_is_rank_zero() {
        assert_eq!(rank_by_distance(5, &chain(), 0).0[0], 0);
    }
}
