// SPDX-License-Identifier: Apache-2.0
//! The union surface: what this crate gains when a second, diverged copy of its engine is absorbed
//! into it, pinned through the public crate surface.
//!
//! Why this file exists: absorbing a diverged twin is a list of rulings, one per differing line.
//! Where the absorbed side's line WON, this crate gains it, and the embedding application that
//! used to own the twin depends on getting it from here byte for byte: its serde shapes, its
//! constructors, its defaults. Each of those is one cell below, so the absorbed shape cannot drift
//! back apart from the one it now depends on. The lines THIS crate's side won are pinned where they
//! already live, in the crate's own tests.
//!
//! Every cell names its MUTANT: the one-line change to the source that must turn it red.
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

fn universe() -> ::std::collections::BTreeSet<::r14n::ControlKey> {
  ["all_party_consent", "signal_notice"].into_iter().map(ck).collect()
}

fn query(profile: &str, as_of: ::std::option::Option<&str>) -> ::r14n::RegulatoryQuery {
  ::r14n::RegulatoryQuery {
    as_of: as_of.map(::std::string::String::from),
    ..::r14n::RegulatoryQuery::new(
      DOMAIN,
      ::r14n::RegulatoryProfile(::std::string::String::from(profile)),
      "all_party",
      "telepresence",
      universe(),
    )
  }
}

/// One TOML pack at `<root>/<profile>/recording_consent.r14n.toml`, resolved by the TOML adapter.
fn resolve_pack(text: &str, trust: ::r14n::TrustRoot, as_of: ::std::option::Option<&str>) -> ::r14n::ControlDecision {
  let tmp = ::tempfile::tempdir().expect("tmp");
  let dir = tmp.path().join("prof");
  ::std::fs::create_dir_all(&dir).expect("mkdir");
  ::std::fs::write(dir.join(::std::format!("{DOMAIN}.r14n.toml")), text).expect("write pack");
  let a = ::r14n::TomlRegulatoryPolicyAdapter::new(tmp.path().to_path_buf(), ::std::option::Option::None)
    .with_trust_root(trust);
  ::r14n::RegulatoryPolicyPort::required_controls(&a, &query("prof", as_of))
}

/// Why: a control key is long-lived audit evidence and crosses every serialized boundary as the
/// bare key, never wrapped, so a receipt and a pack spell it the same way.
/// Mutant: `ControlKey` serializes as a struct (a named field instead of the newtype).
#[test]
fn a_control_key_serializes_as_its_bare_key() {
  ::std::assert_eq!(::serde_json::to_string(&ck("signal_notice")).expect("serialize"), "\"signal_notice\"");
  ::std::assert_eq!(
    ::serde_json::from_str::<::r14n::ControlKey>("\"signal_notice\"").expect("parse"),
    ck("signal_notice")
  );
}

/// Why: spec §3. A posture crosses a serialized boundary in the same word a pack declares it in
/// and a receipt reports it in (`as_str`), so the three never disagree on which posture governed.
/// Mutant: `rename_all = "snake_case"` is dropped from `Strictness`; `AsConfigured` serializes as
/// `"AsConfigured"`.
#[test]
fn strictness_serializes_as_its_own_wire_word() {
  for s in [::r14n::Strictness::Aggressive, ::r14n::Strictness::AsConfigured, ::r14n::Strictness::Minimal] {
    let wire = ::serde_json::to_string(&s).expect("serialize");
    ::std::assert_eq!(wire, ::std::format!("\"{}\"", s.as_str()));
    ::std::assert_eq!(::serde_json::from_str::<::r14n::Strictness>(&wire).expect("parse"), s);
    ::std::assert_eq!(::r14n::Strictness::parse(s.as_str()), s);
  }
}

/// Why: an embedding holds the port as a shared trait object inside its own `#[derive(Debug)]`
/// structs. One `Debug` on the trait object makes every such derive compile, and it prints an
/// opaque tag: a policy resolver has no state worth printing and nothing it should leak.
/// Mutant: the impl prints the adapter's root or trust root.
#[test]
fn a_shared_port_prints_an_opaque_tag() {
  #[derive(Debug)]
  struct Host {
    port: ::std::option::Option<::r14n::DynRegulatoryPolicyPort>,
  }
  let port: ::r14n::DynRegulatoryPolicyPort = ::std::sync::Arc::new(::r14n::AggressiveDefaultPolicyAdapter);
  ::std::assert_eq!(::std::format!("{port:?}"), "<dyn RegulatoryPolicyPort>");
  let host = Host { port: ::std::option::Option::Some(port) };
  ::std::assert_eq!(::std::format!("{host:?}"), "Host { port: Some(<dyn RegulatoryPolicyPort>) }");
  // Read the field once by hand: a derived `Debug` does not count as a read for dead-code analysis.
  ::std::assert!(host.port.is_some());
}

/// Why: the default layer is configured data, not a hardcoded profile. A query that names the
/// alias is answered by the configured layer, a query that names any other profile is untouched
/// (and not copied), and a layer configured AS the alias never stands in for itself.
/// Mutant: `resolve_default_layer_pack` returns `profile` unconditionally; or
/// `resolve_default_layer_profile` returns `Cow::Owned` for an untouched query.
#[test]
fn the_default_layer_alias_resolves_to_the_configured_layer_and_nothing_else_moves() {
  ::std::assert_eq!(::r14n::RegulatoryProfile::DEFAULT_LAYER_ALIAS, "default");
  ::std::assert_eq!(::r14n::RegulatoryProfile::DEFAULT_LAYER_PROFILE, "minimal");
  let alias = ::r14n::RegulatoryProfile::default_layer_alias();
  let layer = ::r14n::RegulatoryProfile::default_layer();
  ::std::assert!(alias.is_default_layer_alias() && !layer.is_default_layer_alias());
  ::std::assert_eq!(::r14n::resolve_default_layer_pack(&alias, &layer), &layer);
  let other = ::r14n::RegulatoryProfile(::std::string::String::from("eu"));
  ::std::assert_eq!(::r14n::resolve_default_layer_pack(&other, &layer), &other);
  ::std::assert_eq!(::r14n::resolve_default_layer_pack(&alias, &alias), &alias);
  let asked = query(::r14n::RegulatoryProfile::DEFAULT_LAYER_ALIAS, ::std::option::Option::None);
  let resolved = ::r14n::resolve_default_layer_profile(&asked, &layer);
  ::std::assert!(::std::matches!(resolved, ::std::borrow::Cow::Owned(_)));
  ::std::assert_eq!(resolved.profile, layer);
  ::std::assert_eq!(resolved.subject, asked.subject, "only the profile moves");
  let untouched = query("eu", ::std::option::Option::None);
  ::std::assert!(::std::matches!(
    ::r14n::resolve_default_layer_profile(&untouched, &layer),
    ::std::borrow::Cow::Borrowed(_)
  ));
  ::std::assert_eq!(::serde_json::to_string(&layer).expect("serialize"), "\"minimal\"");
}

/// Why: a query whose jurisdiction could not be attributed names it with ONE sentinel, so every
/// caller asks the same unattributed question (spec §4.1 makes attribution an input).
/// Mutant: the sentinel's spelling changes.
#[test]
fn the_unresolved_jurisdiction_has_one_spelling() {
  ::std::assert_eq!(::r14n::UNRESOLVED_JURISDICTION, "unknown");
}

/// Why: `new` is the five facts every caller has, and every other field takes the value that
/// leaves a decision exactly as it was before that field existed: no decision date, no attribution
/// source, no per-domain override, no escalation. Control: the result equals the explicit literal
/// over `Default`.
/// Mutant: `new` sets `gpc_signal: true` (every query escalates), or swaps subject and jurisdiction.
#[test]
fn a_query_from_new_is_the_five_facts_over_the_default() {
  let q = ::r14n::RegulatoryQuery::new(
    DOMAIN,
    ::r14n::RegulatoryProfile(::std::string::String::from("prof")),
    "all_party",
    "telepresence",
    universe(),
  );
  let literal = ::r14n::RegulatoryQuery {
    domain: ::std::string::String::from(DOMAIN),
    profile: ::r14n::RegulatoryProfile(::std::string::String::from("prof")),
    jurisdiction: ::std::string::String::from("all_party"),
    subject: ::std::string::String::from("telepresence"),
    universe: universe(),
    ..<::r14n::RegulatoryQuery as ::std::default::Default>::default()
  };
  ::std::assert_eq!(::std::format!("{q:?}"), ::std::format!("{literal:?}"));
  ::std::assert!(!q.escalates());
  ::std::assert_eq!(q.as_of, ::std::option::Option::None);
  ::std::assert_eq!(q.attribution_source, ::std::option::Option::None);
  ::std::assert!(q.per_domain_posture_overrides.is_empty());
}

/// Why: the union fields default to "nothing known" on every decision that read no pack: no
/// scope, no resolved jurisdiction, not advisory, no envelope. Both builders are pinned: the
/// fallback after a missing pack and the aggressive default.
/// Mutant: the fallback builder sets `advisory_only: true`.
#[test]
fn a_decision_that_read_no_pack_carries_the_empty_union_fields() {
  let tmp = ::tempfile::tempdir().expect("tmp");
  let missing = ::r14n::TomlRegulatoryPolicyAdapter::new(tmp.path().to_path_buf(), ::std::option::Option::None);
  let q = query("absent", ::std::option::Option::None);
  let fallback = ::r14n::RegulatoryPolicyPort::required_controls(&missing, &q);
  let aggressive = ::r14n::RegulatoryPolicyPort::required_controls(&::r14n::AggressiveDefaultPolicyAdapter, &q);
  for p in [&fallback.provenance, &aggressive.provenance] {
    ::std::assert_eq!(p.org_id, ::std::option::Option::None);
    ::std::assert_eq!(p.vault_id, ::std::option::Option::None);
    ::std::assert_eq!(p.jurisdiction_resolved, ::std::option::Option::None);
    ::std::assert!(!p.advisory_only);
    ::std::assert_eq!(p.effective_from, ::std::option::Option::None);
    ::std::assert_eq!(p.effective_until, ::std::option::Option::None);
  }
}

/// Why: spec §6 and §7. A pack's advisory flag and its effective-date envelope travel into the
/// decision's provenance, so a receipt can say the decision was advisory and which text was in
/// effect. Scope is never filled here: the resolver does not decide on it.
/// Mutant: the engine stops reading `meta.advisory_only` (the field parses but is dropped).
#[test]
fn a_pack_carries_its_advisory_flag_and_envelope_into_provenance() {
  let d = resolve_pack(
    "[meta]\nstrictness = \"as_configured\"\nadvisory_only = true\neffective_from = \"2026-01-01\"\n\
     effective_until = \"2027-01-01\"\n\n[subject.telepresence]\ncontrols = [\"signal_notice\"]\n",
    ::r14n::TrustRoot::default(),
    ::std::option::Option::Some(AS_OF),
  );
  ::std::assert!(!d.provenance.fell_back, "control: the in-window pack governs");
  ::std::assert!(d.provenance.advisory_only);
  ::std::assert_eq!(d.provenance.effective_from.as_deref(), ::std::option::Option::Some("2026-01-01"));
  ::std::assert_eq!(d.provenance.effective_until.as_deref(), ::std::option::Option::Some("2027-01-01"));
  ::std::assert_eq!(d.provenance.org_id, ::std::option::Option::None);
  ::std::assert_eq!(d.provenance.vault_id, ::std::option::Option::None);
}

/// Why: spec §4.2. `permit` builds the plain permit an embedding's own adapters return: the given
/// required set, nothing forbidden, no deontic conflict, so no caller spells the deontic fields
/// by hand.
/// Mutant: `permit` sets `verdict: Verdict::Block`, or copies `required` into `prohibited`.
#[test]
fn permit_is_a_permit_with_nothing_forbidden_and_no_conflict() {
  let provenance = ::r14n::RegulatoryPolicyPort::required_controls(
    &::r14n::AggressiveDefaultPolicyAdapter,
    &query("prof", ::std::option::Option::None),
  )
  .provenance;
  let built = ::r14n::ControlDecision::permit(universe(), provenance.clone());
  let literal = ::r14n::ControlDecision {
    verdict: ::r14n::Verdict::Permit,
    required: universe(),
    prohibited: ::std::collections::BTreeSet::new(),
    conflicts: ::std::vec::Vec::new(),
    provenance,
  };
  ::std::assert_eq!(built, literal);
}

