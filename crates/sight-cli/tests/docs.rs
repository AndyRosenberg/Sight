//! The contract and the binary are one promise, so they get one test.
//!
//! An agent reads `docs/agent-spec.md` and types what it says. A command in
//! that file which the binary does not have is not a documentation bug — it
//! is a broken instruction, and the agent finds out by failing. This test
//! reads the document the way an agent does and asks the binary whether each
//! word is real.

use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_sight");

/// Names the contract uses for features that have not landed. Every entry
/// here is a gap someone chose, and the test fails if one goes stale: once
/// the document stops naming it, the entry has to go.
const PLANNED: &[&str] = &[
    // Live mode. `docs/live.md` and ADR 0007 describe it; nothing implements
    // the socket yet, and the contract says so in step 4.
    "emit",
];

fn contract() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/agent-spec.md");
    std::fs::read_to_string(path).expect("docs/agent-spec.md is part of the repository")
}

/// Words with the punctuation a sentence puts around them taken off.
fn words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| {
            // A leading dot belongs to the word: `.sight` is a folder, and
            // trimming it would turn prose into a command nobody has.
            let start = w.trim_start_matches(|c: char| {
                !c.is_ascii_alphanumeric() && c != '-' && c != '_' && c != '.'
            });
            start
                .trim_end_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_')
                .to_string()
        })
        .filter(|w| !w.is_empty())
        .collect()
}

fn commands(text: &str) -> Vec<String> {
    let words = words(text);
    let mut out = Vec::new();
    for pair in words.windows(2) {
        let looks_like_verb = pair[1]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_lowercase());
        if pair[0] == "sight" && looks_like_verb {
            out.push(pair[1].clone());
        }
    }
    out.sort();
    out.dedup();
    out
}

fn flags(text: &str) -> Vec<String> {
    let mut out: Vec<String> = words(text)
        .into_iter()
        .filter_map(|w| w.strip_prefix("--").map(|f| f.to_string()))
        .filter(|f| !f.is_empty() && f.chars().all(|c| c.is_ascii_lowercase() || c == '-'))
        .collect();
    out.sort();
    out.dedup();
    out
}

fn run(args: &[&str]) -> String {
    let out = Command::new(BIN)
        .args(args)
        .output()
        .expect("the binary this test belongs to runs");
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn every_command_the_contract_names_exists() {
    let text = contract();
    let named = commands(&text);
    assert!(!named.is_empty(), "the contract names at least one command");

    for cmd in named {
        if PLANNED.contains(&cmd.as_str()) {
            continue;
        }
        let said = run(&[&cmd, "--path", "/nonexistent-bundle"]);
        assert!(
            !said.contains("unknown command"),
            "docs/agent-spec.md tells an agent to run `sight {cmd}`, and this binary does not have it"
        );
    }
}

#[test]
fn every_flag_the_contract_names_exists() {
    let text = contract();
    let named = flags(&text);
    assert!(!named.is_empty(), "the contract names at least one flag");

    for flag in named {
        let said = run(&[
            "check",
            &format!("--{flag}"),
            "--path",
            "/nonexistent-bundle",
        ]);
        assert!(
            !said.contains("unknown flag"),
            "docs/agent-spec.md names `--{flag}`, and `sight check` does not read it"
        );
    }
}

/// A name kept in `PLANNED` after the document dropped it is a comment that
/// has stopped being true. This keeps the ledger short.
#[test]
fn planned_names_are_still_mentioned() {
    let text = contract();
    for name in PLANNED {
        assert!(
            text.contains(name),
            "`{name}` is listed as planned, and docs/agent-spec.md no longer names it — remove the entry"
        );
    }
}
