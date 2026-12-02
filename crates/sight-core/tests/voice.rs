//! The voice rules, as tests. A checker that is only ever exercised by hand
//! drifts the first time someone edits its word list.

use sight_core::check::prose;
use std::path::PathBuf;

fn findings(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    prose::passive(&PathBuf::from("story.md"), text, &mut out);
    out.into_iter()
        .map(|d| (d.code.to_string(), d.message))
        .collect()
}

#[test]
fn a_named_actor_passes() {
    for text in [
        "The notifier queues the mail after we commit the transaction.",
        "The controller drops an empty row before the insert.",
        "The page writes the draft on every change.",
        "A patch carries the hash the agent built it against.",
        // A state is not an action. The actor list is what keeps the rule
        // from firing on every sentence with a `be` in it.
        "The buffer is empty and the pane is still open.",
        "Depth is a number, and it is small.",
    ] {
        assert!(findings(text).is_empty(), "should pass: {text}");
    }
}

#[test]
fn an_actor_at_the_end_is_an_error() {
    let hits = findings("The mail is queued by the notifier after the commit.");
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!(hits[0].0, "prose.passive");
    assert!(hits[0].1.contains("names the actor last"), "{}", hits[0].1);
}

#[test]
fn a_missing_actor_is_a_warning() {
    let hits = findings("The mail is queued after the transaction commits.");
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!(hits[0].1.contains("hides who acts"), "{}", hits[0].1);
}

#[test]
fn an_adverb_does_not_hide_the_participle() {
    let hits = findings("The row is quietly dropped when the form submits.");
    assert_eq!(hits.len(), 1, "{hits:?}");
}

#[test]
fn irregular_participles_are_caught() {
    // A rule that only knows `-ed` misses the sentences people actually write.
    for text in [
        "The answer is written before the test runs.",
        "The count is sent in the response body.",
        "The list was built from the participants.",
        "The team was told by the notifier.",
    ] {
        assert_eq!(findings(text).len(), 1, "should fail: {text}");
    }
}

#[test]
fn a_heading_is_a_label_not_a_sentence() {
    assert!(findings("## What is stored").is_empty());
    assert!(findings("| is | stored |").is_empty());
}

#[test]
fn code_spans_are_not_prose() {
    assert!(findings("The flag is `is_stored` and nothing else.").is_empty());
}

#[test]
fn one_finding_per_sentence() {
    // Two sentences, two findings. One sentence with two passive clauses
    // reports once, because the rewrite fixes both at the same time.
    let hits = findings("It is written by the loader. It is read by the check.");
    assert_eq!(hits.len(), 2, "one per sentence: {hits:?}");
    let one = findings("It is written by the loader and it is read by the check.");
    assert_eq!(one.len(), 1, "one per sentence: {one:?}");
}
