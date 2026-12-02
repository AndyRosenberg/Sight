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

/// Forms of "be". A passive verb is one of these plus a past participle.
const BE: [&str; 9] = [
    "is", "are", "was", "were", "be", "been", "being", "am", "isn't",
];

/// Participles worth naming an actor for.
///
/// The list is short on purpose. "The flag is set" is a state a reader can
/// use; "the mail is queued" hides the one fact that makes the sentence
/// worth writing. Only verbs whose actor is a real part of the system are
/// listed, and irregular participles are spelled out because a rule that
/// only sees `-ed` misses half of English.
const ACTIONS: [&str; 46] = [
    "queued",
    "sent",
    "written",
    "created",
    "stored",
    "called",
    "loaded",
    "read",
    "built",
    "generated",
    "rendered",
    "dropped",
    "kept",
    "found",
    "shown",
    "taken",
    "given",
    "made",
    "held",
    "drawn",
    "left",
    "told",
    "done",
    "known",
    "thrown",
    "brought",
    "caught",
    "chosen",
    "spoken",
    "broken",
    "hidden",
    "forgotten",
    "won",
    "lost",
    "met",
    "paid",
    "sold",
    "taught",
    "thought",
    "understood",
    "begun",
    "cut",
    "let",
    "hit",
    "shut",
    "split",
];

/// Passive voice, where the actor is the answer.
///
/// A reader of a story is asking who does what. "The mail is queued after the
/// transaction commits" answers "when" and hides "who", so the sentence has
/// to be read twice and the second reading is a guess. The fix is the same
/// every time: put the actor in front. "The controller queues the mail after
/// the transaction commits."
///
/// A participle followed by "by" is passive beyond argument and is an error.
/// A participle without one is a warning, because "the flow is closed" is a
/// state and "the flow is closed by the owner" is not.
pub fn passive(file: &Path, text: &str, out: &mut Vec<Diagnostic>) {
    // A heading is a label, not a sentence, and "What is left" is not a
    // sentence anyone is meant to act on.
    let body: String = strip_code(text)
        .lines()
        .filter(|l| !l.trim_start().starts_with('#') && !l.trim_start().starts_with('|'))
        .collect::<Vec<_>>()
        .join("\n");
    for sentence in sentences(&body) {
        let words = tokens(&sentence);
        for i in 0..words.len().saturating_sub(1) {
            if !BE.contains(&words[i].as_str()) {
                continue;
            }
            // "is also queued" is still the same verb.
            let mut j = i + 1;
            while j < words.len() && words[j].ends_with("ly") {
                j += 1;
            }
            let Some(verb) = words.get(j) else { continue };
            if !ACTIONS.contains(&verb.as_str()) {
                continue;
            }
            let by = words.get(j + 1).map(String::as_str) == Some("by");
            let snippet: String = sentence.trim().chars().take(90).collect();
            if by {
                out.push(Diagnostic::error(
                    "prose.passive",
                    Some(file.to_path_buf()),
                    format!("`{snippet}` names the actor last; put it in front of the verb"),
                ));
            } else {
                out.push(Diagnostic::warning(
                    "prose.passive",
                    Some(file.to_path_buf()),
                    format!("`{snippet}` hides who acts; name the actor"),
                ));
            }
            break;
        }
    }
}

/// Sentences, split on the marks that end one. A code span is stripped
/// first, so an identifier with a full stop inside it does not split.
fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        if matches!(ch, '.' | '?' | '!' | '\n') {
            let trimmed = current.trim();
            if !trimmed.is_empty() {
                out.push(trimmed.to_string());
            }
            current.clear();
        } else {
            current.push(ch);
        }
    }
    let trimmed = current.trim();
    if !trimmed.is_empty() {
        out.push(trimmed.to_string());
    }
    out
}

fn tokens(sentence: &str) -> Vec<String> {
    sentence
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase().replace('\'', ""))
        .collect()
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

    passive(file, text, out);

    for line in text.lines() {
        let trimmed = line.trim_start();
        let is_bullet =
            trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ");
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

/// Openings that put the answer second.
///
/// A story is read once, by someone deciding whether to keep reading. The
/// first sentence is the whole budget for that decision, so it has to carry
/// the claim rather than the context. Every formula below could open any
/// other document in the repository, which is the test: if the sentence
/// would survive a copy-paste into a different file, it is not the lede.
pub const BURIED: [&str; 12] = [
    "this module",
    "this file",
    "this node",
    "this crate",
    "this document",
    "this section",
    "the purpose of",
    "the goal of",
    "in this",
    "here we",
    "as codebases grow",
    "when working with",
];

/// The first sentence has to be the claim.
///
/// Two failures are mechanical. Opening with a formula that could open
/// anything buries the lede. Opening with a restatement of the summary
/// wastes it, because the summary is already on screen above the story —
/// the reader has read it, and the first line is the only one they are
/// guaranteed to read twice.
pub fn lede(file: &Path, text: &str, summary: Option<&str>, out: &mut Vec<Diagnostic>) {
    let stripped = strip_code(text);
    let Some(first) = first_sentence(&stripped) else {
        return;
    };
    let lower = first.to_lowercase();

    for formula in BURIED {
        if lower.starts_with(formula) {
            out.push(Diagnostic::error(
                "prose.buries",
                Some(file.to_path_buf()),
                format!("opens with `{formula}` — the claim belongs in the first sentence"),
            ));
        }
    }

    if let Some(summary) = summary {
        let overlap = overlap_ratio(&first, summary);
        if overlap >= 0.6 {
            out.push(Diagnostic::warning(
                "prose.restates",
                Some(file.to_path_buf()),
                format!(
                    "first sentence repeats the summary ({:.0}% of its words) — start after it",
                    overlap * 100.0
                ),
            ));
        }
    }
}

/// Up to the first full stop, question mark, or exclamation, whichever
/// comes first. Abbreviations are rare enough in a lede to ignore.
fn first_sentence(text: &str) -> Option<String> {
    let mut out = String::new();
    for ch in text.trim_start().chars() {
        if matches!(ch, '.' | '?' | '!') {
            break;
        }
        if ch == '\n' {
            if !out.trim().is_empty() {
                break;
            }
            continue;
        }
        out.push(ch);
    }
    let trimmed = out.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Share of the shorter sentence's content words that appear in the longer.
fn overlap_ratio(a: &str, b: &str) -> f32 {
    let words = |s: &str| -> Vec<String> {
        s.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.len() > 3)
            .map(str::to_string)
            .collect()
    };
    let (wa, wb) = (words(a), words(b));
    // A three-word label is too short to be restated: the comparison would
    // be noise, and noise in a lint is how a lint gets ignored.
    if wa.is_empty() || wb.len() < 4 {
        return 0.0;
    }
    let hits = wa.iter().filter(|w| wb.contains(w)).count();
    (hits as f32 / wa.len().min(wb.len()) as f32).min(1.0)
}

/// A node story is a paragraph, not a page. Headings are how a story
/// turns into documentation, so they are refused rather than discouraged.
pub fn no_headings(file: &Path, text: &str, out: &mut Vec<Diagnostic>) {
    let stripped = strip_code(text);
    if stripped.lines().any(|l| l.trim_start().starts_with('#')) {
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
