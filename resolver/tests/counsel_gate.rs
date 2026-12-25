// SPDX-License-Identifier: Apache-2.0
//! The counsel gate, through the public crate surface: which loaded packs may govern.
//!
//! Why this file exists: an adapter governs every pack it can read, `draft` included. The gate is
//! the typed rule that keeps an unreviewed pack inert, so each way a pack can clear it, and each
//! way a pack that looks cleared must not, is pinned here against the real TOML adapter.
//!
//! Every cell names its MUTANT: the one-line change to the source that must turn it red. A cell
//! no plausible mutant turns red pins nothing.
//!
//! Style note: FQ paths, no module-top `use` — the house style of this crate.
//!
//! NOT LEGAL ADVICE.
//!
//! Revision History
//! - 2026-12-25: authored with the enforcement mode and the decorator.

mod common;

const DOMAIN: &str = "recording_consent";
const SUBJECT: &str = "telepresence";
const AS_OF: &str = "2026-12-23";
const FOUNDER: &str = "founder";

fn ck(key: &str) -> ::r14n::ControlKey {
  ::r14n::ControlKey(::std::string::String::from(key))
}

fn universe() -> ::std::collections::BTreeSet<::r14n::ControlKey> {
  ["all_party_consent", "signal_notice"].into_iter().map(ck).collect()
}

/// What a governing pack below requires for `SUBJECT`.
fn governed() -> ::std::collections::BTreeSet<::r14n::ControlKey> {
  [ck("signal_notice")].into_iter().collect()
}

fn query(profile: &str, as_of: ::std::option::Option<&str>) -> ::r14n::RegulatoryQuery {
  ::r14n::RegulatoryQuery {
    domain: ::std::string::String::from(DOMAIN),
    profile: ::r14n::RegulatoryProfile(::std::string::String::from(profile)),
    jurisdiction: ::std::string::String::from("all_party"),
    subject: ::std::string::String::from(SUBJECT),
    universe: universe(),
    as_of: as_of.map(::std::string::String::from),
    attribution_source: ::std::option::Option::None,
    per_domain_posture_overrides: ::std::collections::BTreeMap::new(),
    gpc_signal: false,
    ieee7012_no_recording: false,
  }
}

/// `[meta.legal_review]` with `status`, signed by `FOUNDER` when `signed`.
fn review(status: &str, signed: bool) -> ::std::string::String {
  let key = match signed {
    true => ::std::format!("signature_key_id = \"{FOUNDER}\"\n"),
    false => ::std::string::String::new(),
  };
  ::std::format!("\n[meta.legal_review]\nstatus = \"{status}\"\n{key}")
}

/// An as-configured pack for `SUBJECT`, carrying `review` (empty for none).
fn pack(review: &str) -> ::std::string::String {
  ::std::format!(
    "[meta]\nstrictness = \"as_configured\"\n{review}\n[subject.{SUBJECT}]\ncontrols = [\"signal_notice\"]\n\n\
     [legally_required]\ncontrols = [\"all_party_consent\"]\n"
  )
}

fn write_pack(root: &::std::path::Path, profile: &str, text: &str) {
  let dir = root.join(profile);
  ::std::fs::create_dir_all(&dir).expect("mkdir");
  ::std::fs::write(dir.join(::std::format!("{DOMAIN}.r14n.toml")), text).expect("write pack");
}

fn founder_key() -> ::r14n::ReviewerKey {
  ::r14n::ReviewerKey {
    key_id: ::std::string::String::from(FOUNDER),
    jurisdiction: ::std::option::Option::None,
    valid_from: ::std::option::Option::Some(::std::string::String::from("2020-01-01")),
    valid_until: ::std::option::Option::None,
    revocation: ::std::option::Option::None,
  }
}

/// A root whose signature check PASSED, over a directory holding `keys`.
fn checked_root(keys: ::std::vec::Vec<::r14n::ReviewerKey>) -> ::r14n::TrustRoot {
  ::r14n::TrustRoot {
    directory: ::std::option::Option::Some(::r14n::ReviewerDirectory { keys }),
    signatures_verified: true,
  }
}

fn adapter(root: &::std::path::Path, trust: ::r14n::TrustRoot) -> ::r14n::DynRegulatoryPolicyPort {
  ::std::sync::Arc::new(
    ::r14n::TomlRegulatoryPolicyAdapter::new(root.to_path_buf(), ::std::option::Option::None)
      .with_trust_root(trust),
  )
}

fn gated(inner: ::r14n::DynRegulatoryPolicyPort) -> ::r14n::CounselGatedRegulatoryPolicyAdapter {
  ::r14n::CounselGatedRegulatoryPolicyAdapter::new(inner)
}

fn resolve(port: &dyn ::r14n::RegulatoryPolicyPort, q: &::r14n::RegulatoryQuery) -> ::r14n::ControlDecision {
  ::r14n::RegulatoryPolicyPort::required_controls(port, q)
}

/// Why: the gate exists because a loaded `draft` pack otherwise governs. Control: the bare
/// adapter the gate wraps still governs it, so the withholding is the gate's and not a read
/// failure.
/// Mutant: `is_counsel_cleared` returns `true`; the draft pack governs through the gate.
#[test]
fn the_gate_withholds_a_draft_pack_the_bare_adapter_governs() {
  let tmp = ::tempfile::tempdir().expect("tmp");
  write_pack(tmp.path(), "prof", &pack(&review("draft", false)));
  let bare = adapter(tmp.path(), ::r14n::TrustRoot::default());
  let q = query("prof", ::std::option::Option::None);
  let raw = resolve(&*bare, &q);
  ::std::assert!(!raw.provenance.fell_back, "control: the bare adapter governs a loaded draft pack");
  ::std::assert_eq!(raw.required, governed());
  let d = resolve(&gated(bare), &q);
  ::std::assert!(d.provenance.fell_back, "a draft pack governed through the gate");
  ::std::assert_eq!(d.required, q.universe, "withheld means the fail-closed floor");
  ::std::assert!(!d.provenance.provenance_verified);
}

/// Why: a pack's OWN status clears it when the status is `approved` or `not_required`, and no
/// other status does. The set is pinned word for word: a status added to it is a pack that
/// governs without anyone having cleared it.
/// Mutant: drop `"not_required"` from `CLEARED_REVIEW_STATUSES`, or add `"requires_signoff"`.
#[test]
fn only_an_approved_or_not_required_status_clears_a_pack_by_itself() {
  ::std::assert_eq!(::r14n::CLEARED_REVIEW_STATUSES, ["approved", "not_required"]);
  let cases = [("approved", true), ("not_required", true), ("requires_signoff", false), ("draft", false)];
  for (status, clears) in cases {
    let tmp = ::tempfile::tempdir().expect("tmp");
    write_pack(tmp.path(), "prof", &pack(&review(status, false)));
    let d = resolve(
      &gated(adapter(tmp.path(), ::r14n::TrustRoot::default())),
      &query("prof", ::std::option::Option::None),
    );
    ::std::assert_eq!(!d.provenance.fell_back, clears, "status {status:?}");
    if clears {
      ::std::assert_eq!(d.required, governed(), "status {status:?}");
      ::std::assert_eq!(d.provenance.legal_review_status.as_deref(), ::std::option::Option::Some(status));
    }
  }
}

/// Why: spec §6. A signature the caller's trust root checked, under a key the reviewer directory
/// holds as trusted on the decision date, is the counsel clearance: such a pack governs through
/// the gate even while its status text still reads `draft`.
/// Mutant: `is_counsel_cleared` stops reading `provenance_verified`; the signed draft is withheld.
#[test]
fn a_verified_founder_rooted_signature_clears_a_draft_pack() {
  let tmp = ::tempfile::tempdir().expect("tmp");
  write_pack(tmp.path(), "prof", &pack(&review("draft", true)));
  let bare = adapter(tmp.path(), checked_root(::std::vec![founder_key()]));
  let q = query("prof", ::std::option::Option::Some(AS_OF));
  let raw = resolve(&*bare, &q);
  ::std::assert!(raw.provenance.provenance_verified, "control: the trust root attests the pack");
  let d = resolve(&gated(bare), &q);
  ::std::assert!(!d.provenance.fell_back, "a verified, trusted signature was not a clearance");
  ::std::assert_eq!(d.required, governed());
  ::std::assert_eq!(d.provenance.legal_review_status.as_deref(), ::std::option::Option::Some("draft"));
}

/// Why: a passed signature check is not by itself a clearance. The key must be one the directory
/// trusts ON THE DECISION DATE: an unknown, revoked or expired key, no directory, or no decision
/// date at all each leave the pack unattested (spec §6, advisory-only), so a draft pack stays
/// withheld. In every case below the signature check itself passed.
/// Mutant: provenance verified on the signature check alone (`trust.signatures_verified`, without
/// `&& trust_status.is_trusted()`); every case clears.
#[test]
fn a_checked_signature_under_a_key_not_trusted_on_the_date_never_clears_the_gate() {
  let revoked = ::r14n::ReviewerKey {
    revocation: ::std::option::Option::Some(::r14n::Revocation {
      revoked_at: ::std::string::String::from("2026-06-01"),
      reason: ::std::option::Option::None,
    }),
    ..founder_key()
  };
  let expired = ::r14n::ReviewerKey {
    valid_until: ::std::option::Option::Some(::std::string::String::from("2026-01-01")),
    ..founder_key()
  };
  let stranger = ::r14n::ReviewerKey { key_id: ::std::string::String::from("someone_else"), ..founder_key() };
  let no_directory = ::r14n::TrustRoot { directory: ::std::option::Option::None, signatures_verified: true };
  let cases = [
    ("unknown key", checked_root(::std::vec![stranger]), ::std::option::Option::Some(AS_OF)),
    ("revoked key", checked_root(::std::vec![revoked]), ::std::option::Option::Some(AS_OF)),
    ("expired key", checked_root(::std::vec![expired]), ::std::option::Option::Some(AS_OF)),
    ("no directory", no_directory, ::std::option::Option::Some(AS_OF)),
    ("no decision date", checked_root(::std::vec![founder_key()]), ::std::option::Option::None),
  ];
  for (case, trust, as_of) in cases {
    let tmp = ::tempfile::tempdir().expect("tmp");
    write_pack(tmp.path(), "prof", &pack(&review("draft", true)));
    let bare = adapter(tmp.path(), trust);
    let q = query("prof", as_of);
    ::std::assert!(!resolve(&*bare, &q).provenance.provenance_verified, "{case}: attested");
    ::std::assert!(resolve(&gated(bare), &q).provenance.fell_back, "{case}: cleared the gate");
  }
}

/// Why: spec §4.3, "trust is not transitive across the inheritance chain". A child pack nobody
/// reviewed must not clear the gate on its approved, signed parent's review. The merge drops the
/// parent's `legal_review`; this pins what that buys at the gate. Control: a child carrying its
/// own approved review governs.
/// Mutant: the merge carries the parent's review forward when the child has none (the losing
/// line of the twin this crate absorbed); the unreviewed child clears.
#[test]
fn an_unreviewed_child_of_an_approved_signed_parent_is_withheld() {
  let child = |own_review: &str| {
    let tmp = ::tempfile::tempdir().expect("tmp");
    write_pack(tmp.path(), "par", &pack(&review("approved", true)));
    write_pack(
      tmp.path(),
      "prof",
      &::std::format!("[meta]\nstrictness = \"as_configured\"\ninherits = \"par\"\n{own_review}"),
    );
    let bare = adapter(tmp.path(), checked_root(::std::vec![founder_key()]));
    resolve(&gated(bare), &query("prof", ::std::option::Option::Some(AS_OF)))
  };
  let own = child(&review("approved", false));
  ::std::assert!(!own.provenance.fell_back, "control: a child with its own approved review governs");
  ::std::assert_eq!(own.required, governed(), "control: the child inherits the parent's subject table");
  let none = child("");
  ::std::assert!(none.provenance.fell_back, "an unreviewed child cleared the gate on its parent's review");
  ::std::assert_eq!(none.provenance.legal_review_status, ::std::option::Option::None);
}

/// Why: a decision that already fell back read no governing pack; the gate passes it through
/// as it is, so its source still names WHY it fell back rather than being tagged a second time.
/// Mutant: the gate withholds fallbacks too (drop the `fell_back ||` pass-through).
#[test]
fn a_fallback_passes_through_the_gate_unchanged() {
  let tmp = ::tempfile::tempdir().expect("tmp");
  let bare = adapter(tmp.path(), ::r14n::TrustRoot::default());
  let q = query("absent", ::std::option::Option::None);
  let raw = resolve(&*bare, &q);
  ::std::assert!(raw.provenance.fell_back, "control: no pack on disk falls back");
  ::std::assert_eq!(resolve(&gated(bare), &q), raw);
}

/// Why: the mode fails safe. Only the exact wire word selects `Beta`; a near-miss in case or
/// spacing, an empty value and an unknown one all stay `CounselGated`, so a typo never turns
/// enforcement on. The serde spelling and `as_str` are one vocabulary.
/// Mutant: `from_wire` compares case-insensitively; or `rename_all = "snake_case"` is dropped.
#[test]
fn the_mode_defaults_to_counsel_gated_and_only_the_exact_word_selects_beta() {
  let counsel = ::r14n::RegulatoryEnforcementMode::CounselGated;
  let beta = ::r14n::RegulatoryEnforcementMode::Beta;
  ::std::assert_eq!(<::r14n::RegulatoryEnforcementMode as ::std::default::Default>::default(), counsel);
  ::std::assert_eq!(::r14n::RegulatoryEnforcementMode::from_wire("beta"), beta);
  for word in ["BETA", "Beta", " beta", "beta ", "", "counsel_gated", "enforce"] {
    ::std::assert_eq!(::r14n::RegulatoryEnforcementMode::from_wire(word), counsel, "{word:?}");
  }
  for mode in ::r14n::RegulatoryEnforcementMode::ALL {
    let wire = ::serde_json::to_string(&mode).expect("serialize");
    ::std::assert_eq!(wire, ::std::format!("\"{}\"", mode.as_str()));
    ::std::assert_eq!(::r14n::RegulatoryEnforcementMode::from_wire(mode.as_str()), mode);
    ::std::assert_eq!(::serde_json::from_str::<::r14n::RegulatoryEnforcementMode>(&wire).expect("parse"), mode);
  }
}

/// The runtime environment reads a resolver source must not make.
const ENV_READS: [&str; 3] = ["env::var(", "env::var_os(", "env::vars("];

/// Every `ENV_READS` hit in `text`, as `path:line`.
fn env_reads(path: &str, text: &str) -> ::std::vec::Vec<::std::string::String> {
  text
    .lines()
    .enumerate()
    .filter(|(_, line)| ENV_READS.iter().any(|read| line.contains(read)))
    .map(|(n, _)| ::std::format!("{path}:{}", n + 1))
    .collect()
}

/// Why: the mode is passed in by the composition root. A resolver that read the process
/// environment would decide differently for the same query, pack and trust root, and a decision
/// receipt could not say why. Control: the scanner finds a read in a line that makes one, so an
/// empty result is a measurement and not a blind scan.
/// Mutant: a `from_env` that calls `::std::env::var` in any file under `resolver/src`.
#[test]
fn the_resolver_source_reads_no_environment() {
  ::std::assert_eq!(env_reads("control", "let m = ::std::env::var(\"X\");").len(), 1, "control");
  let mut pending = ::std::vec![common::repo_root().join("resolver").join("src")];
  let mut hits = ::std::vec::Vec::new();
  let mut scanned = 0_usize;
  while let ::std::option::Option::Some(dir) = pending.pop() {
    for entry in ::std::fs::read_dir(&dir).expect("read src dir") {
      let path = entry.expect("dir entry").path();
      match (path.is_dir(), path.extension().and_then(::std::ffi::OsStr::to_str)) {
        (true, _) => pending.push(path),
        (false, ::std::option::Option::Some("rs")) => {
          let text = ::std::fs::read_to_string(&path).expect("read source");
          hits.extend(env_reads(&path.display().to_string(), &text));
          scanned += 1;
        }
        (false, _) => {}
      }
    }
  }
  ::std::assert!(scanned >= 3, "scanned {scanned} sources; the walk did not reach the crate");
  ::std::assert!(hits.is_empty(), "the resolver reads the environment: {hits:?}");
}
