//! Prose rules.
//!
//! The narrative layer is the part a model writes, so it is the part that
//! drifts into filler. These checks are mechanical on purpose: a budget, a
//! phrase list, and a shape rule. They cannot tell whether a sentence is
//! good, only whether it is the kind of sentence that hides a missing
//! thought.

use std::path::{Path, PathBuf};

use crate::model::{Diagnostic, Severity};

/// Filler that signals the sentence would survive being deleted.
pub const BANNED: [&str; 10] = [
    "is responsible for",
    "ensures that",
    "robust",
    "seamless",
    "comprehensive",
    "leverage",
    "utilize",
    "under the hood",
    "at its core",
    "delve",
];

pub fn words(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Everything that applies to any prose file, at whatever budget.
pub fn prose(file: &Path, text: &str, budget: u32, out: &mut Vec<Diagnostic>) {
    let n = words(text);
    if n > budget as usize {
        out.push(Diagnostic::error(
            "prose.budget",
            Some(file.to_path_buf()),
            format!("{n} words exceeds budget {budget}"),
        ));
    }

    let lower = text.to_lowercase();
    for phrase in BANNED {
        if lower.contains(phrase) {
            out.push(Diagnostic::error(
                "prose.banned",
                Some(file.to_path_buf()),
                format!("banned phrase `{phrase}`"),
            ));
        }
    }

    for line in text.lines() {
        let trimmed = line.trim_start();
        let is_bullet = trimmed.starts_with("- ")
            || trimmed.starts_with("* ")
            || trimmed.starts_with("+ ");
        if is_bullet && !line.starts_with("  ") {
            let snippet: String = trimmed.chars().take(40).collect();
            out.push(Diagnostic::error(
                "prose.bullets",
                Some(file.to_path_buf()),
                format!("bullet list in prose: {snippet}"),
            ));
        }
    }
}

/// A node story is a paragraph, not a page. Headings are how a story
/// turns into documentation, so they are refused rather than discouraged.
pub fn no_headings(file: &Path, text: &str, out: &mut Vec<Diagnostic>) {
    let stripped = strip_code(text);
    if stripped
        .lines()
        .any(|l| l.trim_start().starts_with('#'))
    {
        out.push(Diagnostic::error(
            "prose.heading",
            Some(file.to_path_buf()),
            "heading in a node story",
        ));
    }
}

/// `[[link]]` must name a node or a feature. A dangling link is worse than
/// no link because it reads as though the target exists.
pub fn links(file: &Path, text: &str, known: &dyn Fn(&str) -> bool, out: &mut Vec<Diagnostic>) {
    let stripped = strip_code(text);
    for target in wikilinks(&stripped) {
        if !known(&target) {
            out.push(Diagnostic::error(
                "prose.link",
                Some(file.to_path_buf()),
                format!("unresolved [[{target}]]"),
            ));
        }
    }
}

/// Relative markdown links, checked against the file's own folder.
pub fn md_links(file: &Path, text: &str, out: &mut Vec<Diagnostic>) {
    let stripped = strip_code(text);
    for target in md_link_targets(&stripped) {
        if target.starts_with("http") || target.starts_with('#') {
            continue;
        }
        let base = file.parent().unwrap_or(Path::new("."));
        if !base.join(&target).exists() {
            out.push(Diagnostic::error(
                "docs.link",
                Some(file.to_path_buf()),
                format!("broken link `{target}`"),
            ));
        }
    }
}

/// Inline code is not prose: it may hold a phrase that would be banned in a
/// sentence, and a `#` inside a fence is not a heading.
fn strip_code(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut fenced = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let mut in_code = false;
        for ch in line.chars() {
            if ch == '`' {
                in_code = !in_code;
                continue;
            }
            if !in_code {
                out.push(ch);
            }
        }
        out.push('\n');
    }
    out
}

fn wikilinks(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b'[' && bytes[i + 1] == b'[' {
            if let Some(end) = text[i + 2..].find("]]") {
                let target = &text[i + 2..i + 2 + end];
                if !target.contains('[') && !target.is_empty() {
                    out.push(target.trim().to_string());
                }
                i = i + 2 + end + 2;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn md_link_targets(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b']' && bytes.get(i + 1) == Some(&b'(') {
            if let Some(end) = text[i + 2..].find(')') {
                let target = &text[i + 2..i + 2 + end];
                let target = target.split('#').next().unwrap_or("").trim();
                if target.ends_with(".md") {
                    out.push(target.to_string());
                }
                i = i + 2 + end + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Files under a folder with one extension, sorted, so output is stable.
pub fn sorted_files(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some(ext))
        .collect();
    out.sort();
    out
}

pub fn worst(diags: &[Diagnostic]) -> Option<Severity> {
    diags.iter().map(|d| d.severity).max()
}
