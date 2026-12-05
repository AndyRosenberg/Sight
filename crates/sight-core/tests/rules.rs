//! Every rule the checker can report has a line in the contract, and every
//! line in the contract is a rule the checker can report.
//!
//! Both lists are read rather than typed: the codes come from the checker's
//! own source, the rows come from the table in `docs/agent-spec.md`. A new
//! code cannot ship undocumented, and a row cannot outlive the rule it
//! describes. Two hand-kept lists would agree on the day they were written
//! and drift on the day after.

use std::collections::BTreeSet;

const SOURCES: [&str; 3] = [
    include_str!("../src/check/mod.rs"),
    include_str!("../src/check/prose.rs"),
    include_str!("../src/lib.rs"),
];

const SPEC: &str = include_str!("../../../docs/agent-spec.md");

/// A code is a dotted, lowercase word: `node.id`, `edge.when_no_story`.
fn is_code(text: &str) -> bool {
    text.contains('.')
        && text.starts_with(|c: char| c.is_ascii_lowercase())
        && text.ends_with(|c: char| c.is_ascii_lowercase())
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c == '_' || c == '.')
}

/// The string literals on one line, in order.
fn literals(line: &str) -> Vec<&str> {
    line.split('"').skip(1).step_by(2).collect()
}

/// Codes the checker emits. It writes them two ways: as the first argument
/// to `Diagnostic::error` / `Diagnostic::warning`, which may sit on the next
/// line, and as a `code:` field.
fn emitted() -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for source in SOURCES {
        let mut look = 0;
        for line in source.lines() {
            if line.contains("Diagnostic::error(")
                || line.contains("Diagnostic::warning(")
                || line.contains("Diagnostic::warn(")
                || line.trim_start().starts_with("code:")
            {
                look = 3;
            }
            if look > 0 {
                look -= 1;
                if let Some(code) = literals(line).into_iter().find(|l| is_code(l)) {
                    out.insert(code.to_string());
                    look = 0;
                }
            }
        }
    }
    out
}

/// Codes the contract documents, read from the first cell of a table row.
fn documented() -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for line in SPEC.lines() {
        let Some(rest) = line.strip_prefix("| `") else {
            continue;
        };
        let Some((cell, _)) = rest.split_once('`') else {
            continue;
        };
        if is_code(cell) {
            out.insert(cell.to_string());
        }
    }
    out
}

#[test]
fn every_code_the_checker_emits_is_in_the_contract() {
    let emitted = emitted();
    assert!(
        emitted.len() > 50,
        "the checker emits a code on every complaint; found {}",
        emitted.len()
    );

    let documented = documented();
    let missing: Vec<&String> = emitted.difference(&documented).collect();
    assert!(
        missing.is_empty(),
        "the checker can report these codes and `docs/agent-spec.md` never names them: {missing:?}"
    );
}

#[test]
fn every_code_in_the_contract_is_emitted() {
    let emitted = emitted();
    let documented = documented();
    let stale: Vec<&String> = documented.difference(&emitted).collect();
    assert!(
        stale.is_empty(),
        "`docs/agent-spec.md` documents these codes and the checker cannot report them: {stale:?}"
    );
}
