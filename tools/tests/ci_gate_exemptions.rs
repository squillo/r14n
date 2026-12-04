//! Tripwire for the sanitization gate's ONE known-dead commit exemption.
//!
//! The commit-message scan in `.github/workflows/gates.yml` walks FULL history on push. One commit
//! already in `main` carries a message that names an outside tool, and `main` is never
//! force-pushed, so that commit cannot be removed: left alone, every push to every branch fails
//! the required `sanitization` check, and a check that can never pass hides the next real failure.
//! The workflow therefore skips exactly that commit, BY FULL SHA, and prints a notice naming it on
//! every run.
//!
//! An allow-list is a place a quiet edit can widen a gate. These tests keep the list at exactly
//! one full-length SHA and keep the three message rules in the scan, so growing the list is a
//! reviewed edit to THIS file and never a one-line change in the workflow.
//!
//! Honest limit: nothing here EXECUTES the shell step. It reads the workflow as text. A behavioural
//! run of the scan against a scratch history is the stronger check and has not been written.
//!
//! NOT LEGAL ADVICE.

mod common;

/// The workflow that carries the commit-message scan, relative to the repository root.
const WORKFLOW: &str = ".github/workflows/gates.yml";

/// The single commit the scan skips, by full SHA.
const KNOWN_DEAD: &str = "a7812b642f75f8a70ed0b7b347b6969b3d759541";

/// Is `s` a full-length, lowercase-hex git object name? A prefix or an uppercase spelling is not.
fn is_full_sha(s: &str) -> bool {
  s.len() == 40 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The whitespace-separated entries of the first `known_dead="…"` assignment in `workflow`.
fn known_dead_entries(workflow: &str) -> ::std::vec::Vec<::std::string::String> {
  let key = "known_dead=\"";
  let start = workflow.find(key).expect("gates.yml assigns known_dead") + key.len();
  let end = start + workflow[start..].find('"').expect("known_dead closes its quote");
  workflow[start..end].split_whitespace().map(::std::string::String::from).collect()
}

/// Why: the exemption must stay ONE full SHA. A second entry, a prefix, or a different SHA is a
/// widened gate and must fail here so a reviewer sees it (AGENTS.md invariant 8).
#[test]
fn the_known_dead_list_is_exactly_the_one_pinned_full_sha() {
  let entries = known_dead_entries(&common::read(WORKFLOW));
  ::std::assert_eq!(entries, ::std::vec![::std::string::String::from(KNOWN_DEAD)]);
  ::std::assert!(entries.iter().all(|e| is_full_sha(e)), "every entry is a full lowercase SHA");
}

/// Why: negative arm for the test above. If `is_full_sha` accepted a prefix or an uppercase
/// spelling, the positive arm would pass vacuously on a list that skips more than one commit.
#[test]
fn is_full_sha_refuses_a_prefix_an_uppercase_spelling_and_non_hex() {
  ::std::assert!(is_full_sha(KNOWN_DEAD));
  ::std::assert!(!is_full_sha(&KNOWN_DEAD[..39]), "a 39-char prefix is not a SHA");
  ::std::assert!(!is_full_sha(&KNOWN_DEAD[..7]), "an abbreviated SHA matches more than one commit");
  ::std::assert!(!is_full_sha(&KNOWN_DEAD.to_uppercase()), "uppercase is a different spelling");
  ::std::assert!(!is_full_sha(&KNOWN_DEAD.replace('a', "g")), "a non-hex digit is not a SHA");
}

/// Why: a SECOND `known_dead=` assignment later in the step would silently override the first,
/// and `known_dead_entries` only reads the first. One assignment is the whole contract.
#[test]
fn known_dead_is_assigned_exactly_once() {
  ::std::assert_eq!(common::read(WORKFLOW).matches("known_dead=\"").count(), 1);
}

/// Why: the skip must be an EXACT membership test on the SHA, and it must run before any message
/// is read. A pattern match, or a skip placed after the rules, would exempt more than one commit.
#[test]
fn the_skip_is_exact_membership_and_precedes_every_message_rule() {
  let workflow = common::read(WORKFLOW);
  let membership = workflow.find("case \" $known_dead \" in").expect("the exact-membership case");
  let first_message_read = workflow.find("msg=\"$(git log -1").expect("the message read");
  ::std::assert!(membership < first_message_read, "the skip runs before the message is read");
  ::std::assert!(workflow.contains("*\" $sha \"*)"), "the arm matches the whole SHA between spaces");
}

/// Why: the exemption is only honest while it is VISIBLE. Every run must print a notice naming the
/// skipped commit, so the residue is never silent.
#[test]
fn every_run_names_the_skipped_commit_in_a_notice() {
  ::std::assert!(common::read(WORKFLOW).contains("::notice::commit $sha is KNOWN-DEAD"));
}

/// Why: guard against the exemption being "completed" by deleting a rule. The scan carries three
/// independent failures (a co-author other than Squillo Code, a non-standard attribution trailer,
/// an outside tool named in the message); each reports through `::error::commit $sha`.
#[test]
fn the_three_message_rules_survive_the_exemption() {
  ::std::assert!(common::read(WORKFLOW).matches("::error::commit $sha").count() >= 3);
}
