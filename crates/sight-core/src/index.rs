//! The columnar index.
//!
//! A node is a handful of small integers into a shared string arena, not a
//! struct full of `String`s. That is what makes a slice cheap to build and
//! cheap to send: the geometry is typed arrays, and the labels are one
//! contiguous blob that the client interns once.
//!
//! The index is derived. It never disagrees with the bundle because it is
//! rebuilt from the bundle, and deleting it costs one rebuild.

use std::collections::HashMap;
use std::ops::Range;

use crate::model::{Edge, NodeKind, Workspace};

/// One shared byte blob. Offsets are stable for the life of the index.
#[derive(Debug, Default, Clone)]
pub struct Arena {
    bytes: Vec<u8>,
    index: HashMap<String, u32>,
}

impl Arena {
    pub fn intern(&mut self, s: &str) -> u32 {
        if let Some(&off) = self.index.get(s) {
            return off;
        }
        let off = self.bytes.len() as u32;
        self.bytes.extend_from_slice(s.as_bytes());
        // NUL-terminated so `get` never has to store a length per string.
        self.bytes.push(0);
        self.index.insert(s.to_string(), off);
        off
    }

    pub fn get(&self, off: u32) -> &str {
        let start = off as usize;
        let end = self.bytes[start..]
            .iter()
            .position(|&b| b == 0)
            .map(|p| start + p)
            .unwrap_or(self.bytes.len());
        std::str::from_utf8(&self.bytes[start..end]).unwrap_or("")
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EdgeRec {
    pub src: u32,
    pub dst: u32,
    pub kind: u8,
    /// Interned condition, empty when the edge is unconditional.
    pub when: u32,
    /// 0 for none, 1 for `one`, 2 for `many`. A byte rather than an enum
    /// because it rides on every edge and is only ever read to draw.
    pub cardinality: u8,
    pub optional: bool,
    /// Whether prose exists for this arrow. A reader has to know an edge is
    /// openable before clicking it, and asking the filesystem per edge would
    /// make drawing a map cost a stat per line.
    pub has_story: bool,
}

impl EdgeRec {
    pub fn cardinality(&self) -> Option<crate::model::Cardinality> {
        match self.cardinality {
            1 => Some(crate::model::Cardinality::One),
            2 => Some(crate::model::Cardinality::Many),
            _ => None,
        }
    }
}

/// A node's numbers. Everything a view needs to place it, and nothing else.
#[derive(Debug, Clone, Copy, Default)]
pub struct NodeRec {
    pub id: u32,
    pub title: u32,
    pub summary: u32,
    pub kind: u8,
    pub depth: u8,
    /// `u32::MAX` when the node has no node ancestor.
    pub parent: u32,
    /// The primary anchor's path, interned. Empty string when there is none.
    pub path: u32,
}

pub const NO_PARENT: u32 = u32::MAX;

#[derive(Debug, Default, Clone)]
pub struct Index {
    pub arena: Arena,
    pub nodes: Vec<NodeRec>,
    pub edges: Vec<EdgeRec>,
    /// Node indices sorted by (depth, kind rank, id).
    pub order: Vec<u32>,
    /// `(depth, range into order)` for depths 1..=max.
    pub depth_ranges: Vec<(u8, Range<u32>)>,
    /// kind code -> node indices, sorted by id.
    pub by_kind: Vec<Vec<u32>>,
    /// edge kind name -> code.
    pub edge_kinds: Vec<String>,
    pub max_depth: u8,
}

impl Index {
    pub fn build(ws: &Workspace) -> Index {
        let mut idx = Index {
            edge_kinds: ws.vocabulary.edge_kinds.clone(),
            ..Index::default()
        };
        for kind in NodeKind::ALL {
            idx.edge_kinds.push(kind.as_str().to_string());
        }

        // Node order is (depth, kind rank, id) so that a level is a
        // contiguous range and ties break deterministically.
        let mut sorted: Vec<&crate::model::Node> = ws.nodes.iter().collect();
        sorted.sort_by(|a, b| {
            a.depth
                .cmp(&b.depth)
                .then(a.kind.rank().cmp(&b.kind.rank()))
                .then(a.id.cmp(&b.id))
        });

        let mut slot: HashMap<&str, u32> = HashMap::with_capacity(sorted.len());
        for (i, node) in sorted.iter().enumerate() {
            slot.insert(node.id.as_str(), i as u32);
        }

        idx.by_kind = vec![Vec::new(); NodeKind::ALL.len()];
        for (i, node) in sorted.iter().enumerate() {
            let id = idx.arena.intern(&node.id);
            let title = idx.arena.intern(&node.title);
            let summary = idx.arena.intern(&node.summary);
            let path = idx.arena.intern(
                &node
                    .anchors
                    .first()
                    .map(|a| a.path.display().to_string())
                    .unwrap_or_default(),
            );
            idx.nodes.push(NodeRec {
                id,
                title,
                summary,
                kind: node.kind.code(),
                depth: node.depth,
                parent: node
                    .parent
                    .as_deref()
                    .and_then(|p| slot.get(p).copied())
                    .unwrap_or(NO_PARENT),
                path,
            });
            idx.by_kind[node.kind.code() as usize].push(i as u32);
            idx.max_depth = idx.max_depth.max(node.depth);
        }

        // Depth ranges are a scan over `order`, which is already depth-sorted.
        idx.order = (0..idx.nodes.len() as u32).collect();
        let mut start = 0u32;
        let mut depth = idx.nodes.first().map(|n| n.depth).unwrap_or(0);
        for i in 0..=idx.nodes.len() {
            let next_depth = idx.nodes.get(i).map(|n| n.depth);
            if next_depth != Some(depth) {
                idx.depth_ranges.push((depth, start..i as u32));
                start = i as u32;
                if let Some(d) = next_depth {
                    depth = d;
                }
            }
        }

        // Edges, from both feature maps and domain maps, deduplicated.
        let mut seen = std::collections::HashSet::new();
        let mut push = |e: &Edge, idx: &mut Index| {
            let (Some(&src), Some(&dst)) = (slot.get(e.from.as_str()), slot.get(e.to.as_str()))
            else {
                return;
            };
            if src == dst {
                return;
            }
            if !seen.insert((src, dst, e.kind.as_str().to_string())) {
                return;
            }
            let kind = idx
                .edge_kinds
                .iter()
                .position(|k| k == &e.kind)
                .unwrap_or(0) as u8;
            let when = match e.when.as_deref() {
                Some(cond) if !cond.is_empty() => idx.arena.intern(cond),
                _ => idx.arena.intern(""),
            };
            let cardinality = match e.cardinality.as_deref() {
                Some("one") => 1,
                Some("many") => 2,
                _ => 0,
            };
            idx.edges.push(EdgeRec {
                src,
                dst,
                kind,
                when,
                cardinality,
                optional: e.optional.unwrap_or(false),
                has_story: e.story.is_some(),
            });
        };

        for node in &ws.nodes {
            if let Some(map) = &node.map {
                for e in &map.edges {
                    push(e, &mut idx);
                }
            }
        }
        for feature in &ws.features {
            if let Some(map) = &feature.map {
                for e in &map.edges {
                    push(e, &mut idx);
                }
            }
        }

        idx
    }

    pub fn name(&self, i: u32) -> &str {
        self.arena.get(self.nodes[i as usize].id)
    }

    pub fn title(&self, i: u32) -> &str {
        self.arena.get(self.nodes[i as usize].title)
    }

    pub fn path(&self, i: u32) -> &str {
        self.arena.get(self.nodes[i as usize].path)
    }

    pub fn summary(&self, i: u32) -> &str {
        self.arena.get(self.nodes[i as usize].summary)
    }

    pub fn kind(&self, i: u32) -> NodeKind {
        NodeKind::ALL[self.nodes[i as usize].kind as usize]
    }

    /// The condition on an edge, empty when there is none.
    pub fn edge_when(&self, e: &EdgeRec) -> &str {
        self.arena.get(e.when)
    }

    pub fn edge_kind_name(&self, code: u8) -> &str {
        self.edge_kinds
            .get(code as usize)
            .map(String::as_str)
            .unwrap_or("calls")
    }

    /// Look up a node by id. Linear over the arena, which is fine because
    /// ids are interned once and compared as bytes.
    /// Indices of the nodes whose parent is `i`, in index order.
    pub fn children(&self, i: u32) -> Option<Vec<u32>> {
        let kids: Vec<u32> = (0..self.nodes.len() as u32)
            .filter(|&j| self.nodes[j as usize].parent == i)
            .collect();
        if kids.is_empty() {
            None
        } else {
            Some(kids)
        }
    }

    pub fn find(&self, id: &str) -> Option<u32> {
        let target = id.as_bytes();
        (0..self.nodes.len() as u32).find(|&i| {
            let n = &self.nodes[i as usize];
            let bytes = self.arena.get(n.id).as_bytes();
            bytes == target
        })
    }

    /// Every node at or above `level`, in `order`.
    pub fn up_to_level(&self, level: u8) -> &[u32] {
        let end = self
            .depth_ranges
            .iter()
            .take_while(|(d, _)| *d <= level)
            .map(|(_, r)| r.end)
            .max()
            .unwrap_or(0);
        &self.order[..end as usize]
    }
}
