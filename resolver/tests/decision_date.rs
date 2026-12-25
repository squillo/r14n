// SPDX-License-Identifier: Apache-2.0
//! What a query WITHOUT a decision date gets, pinned through the public crate surface.
//!
//! Why this file exists: `as_of` is optional, and an embedding that supplies none must get
//! exactly the behavior it got before dates existed. Two date-gated steps decide differently
//! without one: the effective-envelope check (spec §7, text-in-effect), which is skipped, and the
//! trust root (spec §6), which trusts no key. The envelope's opt-out for an IN-RANGE question is
//! pinned in the crate (`pack_outside_effective_envelope_fails_closed`); the two cells here pin
//! what that test does not reach. A merge that moved either step outside its `as_of` guard, or
//! filled a missing date from a clock, would change every dateless caller at once.
//!
//! Style note: FQ paths, no module-top `use` — the house style of this crate.
//!
//! NOT LEGAL ADVICE.
//!
//! Revision History
//! - 2026-12-25: authored.

const DOMAIN: &str = "recording_consent";
const AS_OF: &str = "2026-12-23";

fn ck(key: &str) -> ::r14n::ControlKey {
  ::r14n::ControlKey(::std::string::String::from(key))
}

fn query(as_of: ::std::option::Option<&str>) -> ::r14n::RegulatoryQuery {
  ::r14n::RegulatoryQuery {
    domain: ::std::string::String::from(DOMAIN),
    profile: ::r14n::RegulatoryProfile(::std::string::String::from("prof")),
    jurisdiction: ::std::string::String::from("all_party"),
    subject: ::std::string::String::from("telepresence"),
    universe: ["all_party_consent", "signal_notice"].into_iter().map(ck).collect(),
    as_of: as_of.map(::std::string::String::from),
    attribution_source: ::std::option::Option::None,
    per_domain_posture_overrides: ::std::collections::BTreeMap::new(),
    gpc_signal: false,
    ieee7012_no_recording: false,
  }
}

fn adapter(meta_extra: &str, trust: ::r14n::TrustRoot) -> (::tempfile::TempDir, ::r14n::TomlRegulatoryPolicyAdapter) {
  let tmp = ::tempfile::tempdir().expect("tmp");
  let dir = tmp.path().join("prof");
  ::std::fs::create_dir_all(&dir).expect("mkdir");
  ::std::fs::write(
    dir.join(::std::format!("{DOMAIN}.r14n.toml")),
    ::std::format!(
      "[meta]\nstrictness = \"as_configured\"\n{meta_extra}\n[subject.telepresence]\ncontrols = [\"signal_notice\"]\n"
    ),
  )
  .expect("write pack");
  let a = ::r14n::TomlRegulatoryPolicyAdapter::new(tmp.path().to_path_buf(), ::std::option::Option::None)
    .with_trust_root(trust);
  (tmp, a)
}

/// Why: spec §7. Without a decision date the envelope is not read at all, so even a bound that is
/// not a date does not withhold the pack; the caller who supplies a date gets the fail-closed
/// refusal. Control: the same pack with a date falls back on the unreadable bound.
/// Mutant: the envelope-readability check moves out of the `if let Some(as_of)` guard; the
/// dateless query falls back.
#[test]
fn without_a_decision_date_an_unreadable_envelope_is_not_read() {
  let (_tmp, a) = adapter("effective_from = \"someday\"\n", ::r14n::TrustRoot::default());
  let dated = ::r14n::RegulatoryPolicyPort::required_controls(&a, &query(::std::option::Option::Some(AS_OF)));
  ::std::assert!(dated.provenance.fell_back, "control: a dated query refuses the unreadable bound");
  let d = ::r14n::RegulatoryPolicyPort::required_controls(&a, &query(::std::option::Option::None));
  ::std::assert!(!d.provenance.fell_back, "a dateless query read the envelope");
  ::std::assert_eq!(d.required, [ck("signal_notice")].into_iter().collect());
}

/// Why: spec §6. A key's validity is a question about a DATE; with none, no key is trusted and
/// provenance is not verified, whatever the directory holds. Control: the same signed pack under
/// the same directory is verified once the date is supplied.
/// Mutant: a missing `as_of` is filled from the system clock before the key status is read; the
/// dateless query is verified.
#[test]
fn without_a_decision_date_no_key_is_trusted() {
  let trust = ::r14n::TrustRoot {
    directory: ::std::option::Option::Some(::r14n::ReviewerDirectory {
      keys: ::std::vec![::r14n::ReviewerKey {
        key_id: ::std::string::String::from("k"),
        jurisdiction: ::std::option::Option::None,
        valid_from: ::std::option::Option::Some(::std::string::String::from("2020-01-01")),
        valid_until: ::std::option::Option::None,
        revocation: ::std::option::Option::None,
      }],
    }),
    signatures_verified: true,
  };
  let (_tmp, a) = adapter("\n[meta.legal_review]\nstatus = \"approved\"\nsignature_key_id = \"k\"\n", trust);
  let dated = ::r14n::RegulatoryPolicyPort::required_controls(&a, &query(::std::option::Option::Some(AS_OF)));
  ::std::assert!(dated.provenance.provenance_verified, "control: a dated query trusts the key");
  let d = ::r14n::RegulatoryPolicyPort::required_controls(&a, &query(::std::option::Option::None));
  ::std::assert!(!d.provenance.provenance_verified, "a dateless query trusted a key");
  ::std::assert!(!d.provenance.fell_back, "the pack still governs; it is unattested, not withheld");
}
