// SPDX-License-Identifier: Apache-2.0
//! The governing-pack predicate, through the public crate surface: who answered a decision.
//!
//! Why this file exists: a decision that requires nothing looks, at the `required` set, exactly
//! like permission. What tells "the law permits this" from "nobody asked" is who answered, and
//! only the provenance carries that. Every gate that turns a decision into ALLOW asks this one
//! predicate, so each answer it gives is pinned here against the real adapters: the install
//! default, a fallback, a loaded pack, and a pack the counsel gate withholds.
//!
//! Every cell names its MUTANT: the one-line change to the source that must turn it red. A cell
//! no plausible mutant turns red pins nothing.
//!
//! Style note: FQ paths, no module-top `use` — the house style of this crate.
//!
//! NOT LEGAL ADVICE.
//!
//! Revision History
//! - 2026-12-25: authored with `PolicyProvenance::has_governing_pack`.

const DOMAIN: &str = "snapp_egress";
const SUBJECT: &str = "snapp_http";
const PROFILE: &str = "minimal";
const DENY: &str = "snapp_http_egress_denied";

fn ck(key: &str) -> ::r14n::ControlKey {
  ::r14n::ControlKey(::std::string::String::from(key))
}

fn query() -> ::r14n::RegulatoryQuery {
  ::r14n::RegulatoryQuery::new(
    DOMAIN,
    ::r14n::RegulatoryProfile(::std::string::String::from(PROFILE)),
    ::r14n::UNRESOLVED_JURISDICTION,
    SUBJECT,
    [ck(DENY)].into_iter().collect(),
  )
}

/// An as-configured pack whose `SUBJECT` row requires `controls`, with an optional review status.
fn pack(controls: &str, review: ::std::option::Option<&str>) -> ::std::string::String {
  let review = match review {
    ::std::option::Option::Some(status) => {
      ::std::format!("\n[meta.legal_review]\nstatus = \"{status}\"\n")
    }
    ::std::option::Option::None => ::std::string::String::new(),
  };
  ::std::format!(
    "[meta]\nstrictness = \"as_configured\"\n{review}\n\
     [subject.{SUBJECT}]\ncontrols = [{controls}]\n"
  )
}

/// The in-memory adapter holding one pack for `PROFILE`, or none.
fn adapter(
  text: ::std::option::Option<::std::string::String>,
) -> ::r14n::InMemoryRegulatoryPolicyAdapter {
  let packs = text
    .map(|text| (::std::format!("{PROFILE}/{DOMAIN}.r14n.toml"), text))
    .into_iter()
    .collect();
  ::r14n::InMemoryRegulatoryPolicyAdapter::new(packs, ::std::option::Option::None)
}

fn decide(port: &dyn ::r14n::RegulatoryPolicyPort) -> ::r14n::ControlDecision {
  port.required_controls(&query())
}

/// The in-memory adapter over one pack, behind the shared port the counsel gate wraps.
fn shared(text: ::std::string::String) -> ::r14n::DynRegulatoryPolicyPort {
  ::std::sync::Arc::new(adapter(::std::option::Option::Some(text)))
}

/// The pack that grants `SUBJECT` (an empty row), carrying `review`.
fn granting(review: ::std::option::Option<&str>) -> ::std::string::String {
  pack("", review)
}

/// Why: the install default is protective, not permissive; reading it as a governing pack would
/// turn the floor into consent.
/// Mutant: the predicate drops its source arm (`!self.fell_back` alone) — this cell goes red.
#[test]
fn the_install_default_does_not_govern() {
  let decision = decide(&::r14n::AggressiveDefaultPolicyAdapter);
  ::std::assert!(!decision.provenance.fell_back, "the install default is not a fallback");
  ::std::assert!(!decision.provenance.has_governing_pack());
}

/// Why: a fallback read no pack, so nothing governed; the floor is not a grant.
/// Mutant: the predicate drops its fallback arm (the source arm alone) — this cell goes red.
#[test]
fn a_fallback_does_not_govern() {
  let decision = decide(&adapter(::std::option::Option::None));
  ::std::assert!(decision.provenance.fell_back, "no pack is a fallback");
  ::std::assert!(!decision.provenance.has_governing_pack());
}

/// Why: a loaded pack answered, so the jurisdiction spoke, whether it said yes or no.
/// Mutant: the predicate returns `false` — this cell goes red.
#[test]
fn a_loaded_pack_governs() {
  let grants = decide(shared(granting(::std::option::Option::None)).as_ref());
  let refusing = pack(&::std::format!("\"{DENY}\""), ::std::option::Option::None);
  let refuses = decide(shared(refusing).as_ref());
  ::std::assert!(grants.required.is_empty(), "control: this pack grants the subject");
  ::std::assert!(refuses.required.contains(&ck(DENY)), "control: this pack refuses the subject");
  ::std::assert!(grants.provenance.has_governing_pack());
  ::std::assert!(refuses.provenance.has_governing_pack());
}

/// Why: a pack the counsel gate withholds is answered by the floor, so it governs nothing, even
/// though the wrapped adapter read it.
/// Mutant: the counsel gate builds its withheld decision with `fell_back = false` — this cell
/// goes red.
#[test]
fn a_pack_the_counsel_gate_withholds_does_not_govern() {
  let inner = shared(granting(::std::option::Option::Some("draft")));
  let read = decide(inner.as_ref());
  let gated = decide(&::r14n::CounselGatedRegulatoryPolicyAdapter::new(inner));
  ::std::assert!(read.provenance.has_governing_pack(), "the bare adapter governs a draft");
  ::std::assert!(!gated.provenance.has_governing_pack());
}

/// Why: a cleared pack passes the counsel gate unchanged, so it still governs through it.
/// Mutant: the counsel gate withholds every pack — this cell goes red.
#[test]
fn a_cleared_pack_governs_through_the_counsel_gate() {
  let inner = shared(granting(::std::option::Option::Some("approved")));
  let gated = decide(&::r14n::CounselGatedRegulatoryPolicyAdapter::new(inner));
  ::std::assert!(gated.provenance.has_governing_pack());
}
