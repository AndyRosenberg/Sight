//! The brief: what a coding agent needs, and nothing it can look up.
//!
//! An agent already has the repository, the diff, and the tests. What it
//! does not have is the shape we agreed on: which nodes this feature
//! touches, in what order, and what each one is for. That is the brief.
//!
//! It is Markdown on stdout so it can be piped, pasted into a prompt, or
//! read by a person. It is deliberately short — a brief that restates the
//! code is a brief the agent will skim.

use anyhow::{Context, Result};
use std::path::Path;

use crate::model::State;

pub fn brief(repo: &Path, feature_id: Option<&str>) -> Result<String> {
    let ws = crate::open(repo)?;
    let feature = match feature_id {
        Some(id) => ws
            .features
            .iter()
            .find(|f| f.id == id || f.id.ends_with(id))
            .with_context(|| format!("no feature `{id}`"))?,
        None => ws.features.first().context("this bundle has no features")?,
    };

    let mut out = String::new();
    out.push_str(&format!("# {}\n\n", feature.title));
    out.push_str(&format!(
        "Feature `{}` ({}, {}).\n\n",
        feature.id,
        feature.kind.as_str(),
        feature.status
    ));
    out.push_str("## Objective\n\n");
    out.push_str(feature.objective.trim());
    out.push_str("\n\n");

    let Some(map) = &feature.map else {
        out.push_str("This feature has no map yet, so there is no order to follow.\n");
        return Ok(out);
    };

    out.push_str("## What this changes\n\n");
    for entry in &map.nodes {
        let Some(node) = ws.nodes.iter().find(|n| n.id == entry.id) else {
            continue;
        };
        let mark = match entry.state {
            State::Added => "new",
            State::Changed => "changed",
            State::Removed => "removed",
            State::Unchanged => "unchanged",
        };
        out.push_str(&format!(
            "- **{}** — {} ({mark})\n",
            node.title, node.summary
        ));
        if let Some(beat) = &entry.beat {
            out.push_str(&format!("  - beat: {beat}\n"));
        }
        for anchor in &node.anchors {
            let selector = anchor
                .symbol
                .as_deref()
                .map(|s| format!("#{s}"))
                .unwrap_or_default();
            let planned = if anchor.planned { " (planned)" } else { "" };
            out.push_str(&format!(
                "  - `{}{selector}`{planned}\n",
                anchor.path.display()
            ));
        }
    }
    out.push('\n');

    if !map.edges.is_empty() {
        out.push_str("## How they connect\n\n");
        for edge in &map.edges {
            let label = edge
                .label
                .as_deref()
                .map(|l| format!(" — {l}"))
                .unwrap_or_default();
            out.push_str(&format!(
                "- {} → {} `{}`{label}\n",
                edge.from, edge.to, edge.kind
            ));
        }
        out.push('\n');
    }

    if feature.has_story {
        out.push_str(&format!(
            "The story is at `.sight/features/{}/story.md`; read it before changing behaviour, and rewrite it if this work changes the reason.\n\n",
            feature.id
        ));
    }

    out.push_str("## Rules\n\n");
    out.push_str("- One subject per folder, one concern per file.\n");
    out.push_str(&format!(
        "- A node story is at most {} words, no headings, no bullet lists.\n",
        ws.budgets.max_words_node
    ));
    out.push_str("- Anchors are `path#kind:Symbol`, never line numbers.\n");
    out.push_str("- Run `sight check` before you say you are done.\n");

    Ok(out)
}
