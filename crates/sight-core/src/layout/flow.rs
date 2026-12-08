//! Flow: the story of what happens, drawn as a flowchart.
//!
//! A reader arrives with one question — what happens when someone does this —
//! and the only thing that answers it is a chain they can trace. So the
//! picture is a chain: the place the story starts at the top, everything it
//! touches in the row below, everything *that* touches below that, and an
//! arrow for every relation, including the ones a folder tree would have
//! turned into nesting. Nesting was the earlier answer and it was wrong: a
//! box drawn inside a box has no arrow between them, so the one thing a
//! reader came to do — follow the flow from the click to the end — stopped at
//! the first boundary.
//!
//! Rank comes from distance, not from importance. Start at the place the
//! story starts, take one step along every relation, and a box's row is how
//! far the story had to travel to reach it. Two boxes in one row are two
//! things happening at the same stage, which is exactly what a reader
//! comparing them wants to see.
//!
//! Two directions read the same chain. Top-down starts at the thing a person
//! does and follows the consequences down the page; bottom-up starts at the
//! work the system does and follows what leads to it. Neither is more true;
//! the caller says which one it asked for.
//!
//! Nothing is dropped. A node the flow never reaches is still part of the
//! system, so it is drawn apart from the chain and dimmed. A flow that
//! deletes the rest of the system teaches a reader that the system is
//! smaller than it is.

use std::collections::{HashMap, HashSet, VecDeque};

use crate::index::Index;

use super::{children_of, Box2, Direction, Placement};

/// The smallest box that reads at a glance. Below this a title wraps and the
/// picture stops being skimmable, which is the one thing it is for.
pub const LEAF_W: f32 = 208.0;
pub const LEAF_H: f32 = 72.0;
/// Space between two boxes in one row.
pub const GAP: f32 = 22.0;
/// Space between two rows. Wider than the gap between boxes, because the
/// arrows that cross it are what a reader follows, and an arrow with no room
/// to be seen is a line that ends.
pub const ROW_GAP: f32 = 92.0;
/// The least room one wire needs to be followed: enough to see it, and
/// enough for the word that says what it does.
pub const WIRE_LANE: f32 = 26.0;
/// How many boxes one stage may put side by side. A stage wider than this is
/// wider than the pane, and a picture that has to be panned to be read is a
/// picture that has not been laid out. The lines of a split stage sit closer
/// together than two stages do, because they are one stage.
pub const PER_ROW: usize = 3;
/// The gap between two lines of the same stage.
pub const TIGHT: f32 = 40.0;
/// Distance from the top-left of the picture to the first box.
pub const ORIGIN: f32 = 48.0;
/// Space between the story and the boxes that are not in it.
pub const APART: f32 = 72.0;

pub fn place(
    idx: &Index,
    drawn: &[u32],
    edges: &[(u32, u32)],
    start: Option<u32>,
    direction: Direction,
    cast: Option<&std::collections::HashSet<String>>,
) -> Placement {
    // A folder is not a step. At the level a reader asked for, a node whose
    // children are also drawn is the filing system, and the flow is what
    // happens between the things filed. Dropping it is not nesting: nothing
    // is drawn inside anything, and every relation between the steps that
    // remain is still an arrow.
    let folders = children_of(idx, drawn);
    let mut steps: Vec<u32> = drawn
        .iter()
        .copied()
        .filter(|n| !folders.contains_key(n))
        .collect();
    steps.sort_by_key(|&i| idx.name(i).to_string());
    if steps.is_empty() {
        return Placement::empty();
    }

    let slot: HashMap<u32, usize> = steps.iter().enumerate().map(|(s, &n)| (n, s)).collect();
    let n = steps.len();

    // One arc per ordered pair: two nodes that talk to each other six times
    // are still one step apart.
    let mut forward: HashSet<(usize, usize)> = HashSet::new();
    for &(a, b) in edges {
        let (Some(&a), Some(&b)) = (slot.get(&a), slot.get(&b)) else {
            continue;
        };
        if a != b {
            forward.insert((a, b));
        }
    }
    // The arrows the reader follows. Bottom-up reads the same relations
    // backwards, so the chain is the same chain with the same arrows on it.
    let flow: Vec<(usize, usize)> = match direction {
        Direction::TopDown => forward.iter().copied().collect(),
        Direction::BottomUp => forward.iter().map(|&(a, b)| (b, a)).collect(),
    };
    let mut flow = flow;
    flow.sort_unstable();

    let mut out: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut into: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(a, b) in &flow {
        out[a].push(b);
        into[b].push(a);
    }

    let roots = pick_roots(&out, &into, start.and_then(|s| slot.get(&s).copied()));
    let mut depth = layers(&out, &roots, n);
    // With no story chosen, the flow is the whole system. A group that talks
    // only to itself is not off the path — it is another path — so it seeds
    // itself and the walk continues. Without this, opening a domain whose
    // parts happen not to point at each other in one line draws half of them
    // pale, as if they were not part of what the reader opened.
    //
    // A chosen story keeps its islands apart: there "not on this path" is a
    // fact about the story rather than a gap in the picture.
    if start.is_none() {
        while depth.iter().any(|d| d.is_none()) {
            let mut seeds: Vec<usize> = (0..n)
                .filter(|&s| depth[s].is_none() && into[s].is_empty())
                .collect();
            if seeds.is_empty() {
                // A cycle with no way in has no root, so the first unvisited
                // box is as good a start as any — the rule `pick_roots` uses.
                seeds.extend((0..n).find(|&s| depth[s].is_none()));
            }
            if seeds.is_empty() {
                break;
            }
            let fresh = layers(&out, &seeds, n);
            for s in 0..n {
                if depth[s].is_none() {
                    depth[s] = fresh[s];
                }
            }
        }
    }

    // A row is a hop forward from where the story starts, and the start is
    // always the top row. Nothing is drawn above it: a box that points *at*
    // the start happens elsewhere, at another time, and drawing it above
    // would make the page read upwards while the arrows point down.
    let mut rank: Vec<Option<u32>> = depth.clone();
    let named: Vec<&str> = steps.iter().map(|&i| idx.name(i)).collect();
    split_by_importance(&named, cast, &mut rank);

    // Rows in order. A row is a stage of the story, so its boxes are ordered
    // by where the row above points: two boxes that share a predecessor sit
    // under it, which is what keeps the arrows short enough to follow.
    let mut rows: Vec<Vec<usize>> = Vec::new();
    for (s, &r) in rank.iter().enumerate() {
        let Some(r) = r else { continue };
        let r = r as usize;
        if rows.len() <= r {
            rows.resize(r + 1, Vec::new());
        }
        rows[r].push(s);
    }
    for row in rows.iter_mut() {
        row.sort_unstable();
    }
    order_rows(&mut rows, &into, &out);
    let roots: Vec<String> = steps
        .iter()
        .map(|&i| idx.name(i).split('.').next().unwrap_or("").to_string())
        .collect();
    cluster_rows(&roots, &mut rows);

    // A stage wider than the pane is split into lines. They are still one
    // stage — nothing about the story changed — so they sit close together,
    // and only the last line of a stage is followed by a full band.
    let mut vrows: Vec<Vec<usize>> = Vec::with_capacity(rows.len());
    let mut tight: Vec<bool> = Vec::with_capacity(rows.len());
    for row in rows {
        let chunks: Vec<Vec<usize>> = row.chunks(PER_ROW).map(|c| c.to_vec()).collect();
        let last = chunks.len().saturating_sub(1);
        for (i, chunk) in chunks.into_iter().enumerate() {
            vrows.push(chunk);
            tight.push(i < last);
        }
    }
    let rows = vrows;
    let mut at: Vec<usize> = vec![usize::MAX; n];
    for (r, row) in rows.iter().enumerate() {
        for &s in row {
            at[s] = r;
        }
    }

    // Place. Each row is centred on the widest row, so the chain runs down
    // the middle of the page instead of drifting right.
    let width = |row: &Vec<usize>| {
        row.iter().map(|_| LEAF_W).sum::<f32>() + GAP * (row.len().max(1) as f32 - 1.0)
    };
    let widest = rows.iter().map(width).fold(0.0f32, f32::max);

    // A band is as tall as the traffic through it. Four wires crossing in the
    // same ninety pixels are four wires a reader cannot tell apart, and the
    // condition written on one of them has nowhere to sit. Counting the wires
    // that cross each boundary costs one pass and buys the picture its air.
    let mut traffic = vec![0usize; rows.len()];
    for &(a, b) in &flow {
        let (ra, rb) = (at[a], at[b]);
        if ra == usize::MAX || rb == usize::MAX {
            continue;
        }
        let (lo, hi) = (ra.min(rb), ra.max(rb));
        if lo == hi {
            traffic[lo] += 1;
        } else {
            for lane in &mut traffic[lo..hi] {
                *lane += 1;
            }
        }
    }
    let band = |row: usize| {
        let wires = traffic.get(row).copied().unwrap_or(0) as f32;
        let room = ROW_GAP.max(WIRE_LANE * wires + 28.0);
        if tight.get(row).copied().unwrap_or(false) {
            TIGHT.min(room)
        } else {
            room
        }
    };

    let mut boxes: Vec<Box2> = vec![Box2::default(); n];
    let mut y = ORIGIN;
    for (r, row) in rows.iter().enumerate() {
        let mut x = ORIGIN + (widest - width(row)) / 2.0;
        for &s in row {
            boxes[s] = Box2 {
                x,
                y,
                w: LEAF_W,
                h: LEAF_H,
            };
            x += LEAF_W + GAP;
        }
        y += LEAF_H + band(r);
    }

    // What the flow never reaches is drawn apart, below the chain, in id
    // order. It is not part of what happens, and the picture says so by not
    // putting it in a row.
    let story_bottom = y - band(rows.len().saturating_sub(1));
    let mut apart: Vec<usize> = (0..n).filter(|&s| rank[s].is_none()).collect();
    apart.sort_unstable();
    let (mut ax, mut ay) = (ORIGIN, story_bottom + APART);
    for s in apart {
        if ax > ORIGIN && ax + LEAF_W > ORIGIN + widest {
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
        if let Some(r) = rank[s] {
            out.ranks.insert(node, r);
            // Distance is hops, not rows: a reader asking "how far from the
            // click" wants a number that does not depend on where the page
            // put the first row.
            out.distance.insert(node, depth[s].unwrap_or(0));
        }
    }
    out
}

/// Push everything the story does not name below everything it does.
///
/// A reading says which parts of the system it is about, and the rest of the
/// system does not stop existing: it is context, dimmed and clickable, but it
/// should not be what meets the eye. So the story keeps its ladder, in time,
/// and the context gets its own ladder starting at the row after the story's
/// last one. Same arrows, same distances, only the ordering of importance,
/// which is the one thing a reader cannot recover from a picture afterwards.
fn split_by_importance(
    named: &[&str],
    cast: Option<&std::collections::HashSet<String>>,
    rank: &mut [Option<u32>],
) {
    let Some(set) = cast else { return };
    let marks = named
        .iter()
        .map(|&name| set.contains(name))
        .collect::<Vec<bool>>();
    // A row is a moment, so the story's rows are renumbered to be
    // consecutive: leaving the gaps the context left behind would put empty
    // height in the middle of the story, and a blank strip reads as a step
    // with nothing in it.
    let mut story: Vec<u32> = marks
        .iter()
        .zip(rank.iter())
        .filter(|(s, r)| **s && r.is_some())
        .map(|(_, r)| r.unwrap())
        .collect();
    story.sort_unstable();
    story.dedup();
    let first_ctx = marks
        .iter()
        .zip(rank.iter())
        .filter(|(s, r)| !**s && r.is_some())
        .map(|(_, r)| r.unwrap())
        .min();
    // One side of the split missing means there is nothing to move: either
    // the reading names everything, or it names nothing that is drawn.
    let (Some(first), true) = (first_ctx, !story.is_empty() && story.len() < marks.len()) else {
        return;
    };
    let rows: HashMap<u32, u32> = story
        .iter()
        .enumerate()
        .map(|(i, &r)| (r, i as u32))
        .collect();
    let next = story.len() as u32;
    for s in 0..marks.len() {
        let Some(d) = rank[s] else { continue };
        rank[s] = Some(if marks[s] {
            rows[&d]
        } else {
            next + (d - first)
        });
    }
}

/// Where the story starts. An explicit start wins, because a reader who
/// pointed at a box meant it. Otherwise the chain starts where the arrows
/// do: the boxes nothing points at. A bundle where every box has an arrow
/// in is a loop, and the only honest place to start a loop is anywhere; the
/// box with the most relations is the least arbitrary anywhere.
fn pick_roots(out: &[Vec<usize>], into: &[Vec<usize>], start: Option<usize>) -> Vec<usize> {
    if let Some(s) = start {
        return vec![s];
    }
    let ends: Vec<usize> = (0..into.len()).filter(|&s| into[s].is_empty()).collect();
    if ends.is_empty() {
        return vec![(0..into.len())
            .max_by_key(|&s| out[s].len() + into[s].len())
            .unwrap_or(0)];
    }
    ends
}

/// How far the story travels to reach each box, in either direction. Breadth
/// first outward, so a box sits one row under the first thing that needed
/// it; and breadth first inward, so a box that leads to the start sits one
/// row above. Both are hops from the same place, and the page reads down
/// whichever way they fall.
fn layers(out: &[Vec<usize>], roots: &[usize], n: usize) -> Vec<Option<u32>> {
    let mut depth: Vec<Option<u32>> = vec![None; n];
    let mut queue: VecDeque<usize> = VecDeque::new();
    for &r in roots {
        depth[r] = Some(0);
        queue.push_back(r);
    }
    while let Some(s) = queue.pop_front() {
        let here = depth[s].unwrap_or(0);
        for &t in &out[s] {
            if depth[t].is_none() {
                depth[t] = Some(here + 1);
                queue.push_back(t);
            }
        }
    }
    depth
}

/// Group each row by domain, keeping the groups where the barycentre put
/// them. A busy page is not unreadable because there are many boxes; it is
/// unreadable because the colours are scrambled, so three arrows leaving a
/// domain go to three different ends of it and a reader has to follow each
/// one to find out where they went. Put a domain's boxes next to each other
/// and the same three arrows land side by side in one place.
///
/// This is colour doing the work instead of rectangles: the domain still
/// only means what it means, and nothing is drawn around anything.
fn cluster_rows(roots: &[String], rows: &mut [Vec<usize>]) {
    for row in rows.iter_mut() {
        if row.len() < 3 {
            continue;
        }
        // A group sits where its members already were, so clustering pulls
        // colours together without moving a group away from what it connects
        // to.
        let mut sum: HashMap<&str, (f32, u32)> = HashMap::new();
        for (i, &s) in row.iter().enumerate() {
            let entry = sum.entry(roots[s].as_str()).or_insert((0.0, 0));
            entry.0 += i as f32;
            entry.1 += 1;
        }
        let mean: HashMap<&str, f32> = sum
            .into_iter()
            .map(|(key, (s, n))| (key, s / n.max(1) as f32))
            .collect();
        let mut keyed: Vec<(f32, &str, usize)> = row
            .iter()
            .map(|&s| (mean[roots[s].as_str()], roots[s].as_str(), s))
            .collect();
        keyed.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(b.1)).then(a.2.cmp(&b.2)));
        *row = keyed.into_iter().map(|(_, _, s)| s).collect();
    }
}

/// Two passes of barycentre ordering: each box moves to the average position
/// of the things that point at it, then of the things it points at. One pass
/// fixes most crossings and two is where the picture stops changing; a
/// solver would be a second layout algorithm to keep in step with this one.
fn order_rows(rows: &mut [Vec<usize>], into: &[Vec<usize>], out: &[Vec<usize>]) {
    let mut at: HashMap<usize, f32> = HashMap::new();
    for row in rows.iter() {
        for (i, &s) in row.iter().enumerate() {
            at.insert(s, i as f32);
        }
    }
    for pass in 0..2 {
        let near = if pass == 0 { into } else { out };
        for row in rows.iter_mut() {
            let mut keyed: Vec<(f32, usize)> = row
                .iter()
                .map(|&s| {
                    let list = &near[s];
                    let mean = if list.is_empty() {
                        at.get(&s).copied().unwrap_or(0.0)
                    } else {
                        list.iter().filter_map(|t| at.get(t).copied()).sum::<f32>()
                            / list.len() as f32
                    };
                    (mean, s)
                })
                .collect();
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            *row = keyed.into_iter().map(|(_, s)| s).collect();
            for (i, &s) in row.iter().enumerate() {
                at.insert(s, i as f32);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A chain of three: one arrow each, so the rows are one box each.
    #[test]
    fn a_chain_is_one_box_per_row() {
        let out = vec![vec![1], vec![2], vec![]];
        let depth = layers(&out, &[0], 3);
        assert_eq!(depth, vec![Some(0), Some(1), Some(2)]);
    }

    /// Two consequences of one step land in the same row, because they
    /// happen at the same stage and a reader comparing them wants that.
    #[test]
    fn two_consequences_share_a_row() {
        let out = vec![vec![1, 2], vec![], vec![]];
        let depth = layers(&out, &[0], 3);
        assert_eq!(depth, vec![Some(0), Some(1), Some(1)]);
    }

    /// A box that points *at* the start is not above it. It happens at
    /// another time and somewhere else, so the story does not put it in a
    /// row: the start is the top row and the page reads downwards.
    #[test]
    fn a_caller_is_not_above_the_start() {
        let out = vec![vec![1], vec![]];
        let depth = layers(&out, &[1], 2);
        assert_eq!(depth, vec![None, Some(0)]);
    }

    /// The story is what the reading names, and the rest of the system goes
    /// below it rather than between its rows.
    #[test]
    fn what_the_story_does_not_name_goes_below() {
        // api.one -> db.two -> api.three -> api.four, with the middle step
        // left out of the reading. One ladder puts it in the middle; the
        // reading puts it after the story is over.
        let cast = ["api.one", "api.three", "api.four"]
            .iter()
            .map(|s| s.to_string())
            .collect::<std::collections::HashSet<_>>();
        let mut plain = vec![Some(0), Some(1), Some(2), Some(3)];
        split_by_importance(
            &["api.one", "db.two", "api.three", "api.four"],
            None,
            &mut plain,
        );
        assert_eq!(plain, vec![Some(0), Some(1), Some(2), Some(3)]);
        let mut ranked = vec![Some(0), Some(1), Some(2), Some(3)];
        split_by_importance(
            &["api.one", "db.two", "api.three", "api.four"],
            Some(&cast),
            &mut ranked,
        );
        assert_eq!(ranked, vec![Some(0), Some(3), Some(1), Some(2)]);
    }

    /// A box nothing points at and nothing points from is not in the story.
    #[test]
    fn an_unreached_box_has_no_row() {
        let out = vec![vec![1], vec![], vec![]];
        let depth = layers(&out, &[0], 3);
        assert_eq!(depth[2], None);
    }
}
