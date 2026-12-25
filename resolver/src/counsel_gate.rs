// SPDX-License-Identifier: Apache-2.0
//! The counsel gate: WHEN a loaded pack is permitted to govern.
//!
//! A loaded pack is not by that fact a reviewed one. Any adapter governs every pack it can read,
//! so without this gate the only thing keeping a `draft` pack inert would be its absence from
//! disk, and a file that happens not to exist is not a guarantee. The gate makes the rule a
//! typed contract instead: a decorator over any [`crate::RegulatoryPolicyPort`] that lets a pack
//! govern only when it is counsel-cleared, and otherwise withholds it to the fail-closed floor
//! (spec §5) with a loud `<counsel-gated:…>` source.
//!
//! Counsel-cleared means one of two things, and nothing else:
//! - the pack's own `[meta.legal_review] status` is one of [`CLEARED_REVIEW_STATUSES`]; or
//! - its provenance is VERIFIED (spec §6): a signature checked by the caller's trust root AND a
//!   signing key the reviewer directory holds as trusted on the decision date. A signature that
//!   checks out under a revoked, expired, unknown or not-yet-valid key is not a clearance, and
//!   without a decision date no key is trusted at all (`KeyStatus::Unknown`).
//!
//! The status must be the pack's OWN. The merge drops a parent's review (spec §4.3, "trust is not
//! transitive across the inheritance chain"), so a child nobody reviewed is withheld even when its
//! parent was approved and signed.
//!
//! The mode is chosen by the composition root and passed in as a value. This crate reads no
//! environment and no settings: where the mode comes from is the embedding application's
//! business, and a resolver that consulted the process environment would decide differently
//! under the same inputs.
//!
//! Style note: FQ paths, no module-top `use` — the house style of this crate.
//!
//! NOT LEGAL ADVICE. A cleared pack is one a reviewer signed off on, not a finding that any
//! configuration is lawful.
//!
//! Revision History
//! - 2026-12-23: authored. The enforcement mode and the decorator join the reference resolver
//!   from the consuming OS, which keeps only where the mode is read from. The signature leg is
//!   this crate's trust-root rule (`provenance_verified`), not a bare "signature checked" bit.

/// When a loaded pack is permitted to govern. Resolved once by the composition root and applied
/// behind the sealed port, so no consumer re-decides it.
#[derive(
  ::std::clone::Clone,
  ::std::marker::Copy,
  ::std::fmt::Debug,
  ::std::cmp::PartialEq,
  ::std::cmp::Eq,
  ::std::default::Default,
  ::serde::Serialize,
  ::serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum RegulatoryEnforcementMode {
  /// The default: a loaded pack governs only when counsel-cleared; any other pack is withheld
  /// to the fail-closed floor. Wrap the port in [`CounselGatedRegulatoryPolicyAdapter`].
  #[default]
  CounselGated,
  /// Any loaded pack governs, cleared or not, so a beta program whose users consented to
  /// enforcement ahead of sign-off can exercise every gate. The composition root omits the
  /// decorator in this mode.
  Beta,
}

impl RegulatoryEnforcementMode {
  /// Both modes, in declaration order.
  pub const ALL: [Self; 2] = [Self::CounselGated, Self::Beta];

  /// The wire word: the same spelling serde writes.
  pub fn as_str(&self) -> &'static str {
    match self {
      Self::CounselGated => "counsel_gated",
      Self::Beta => "beta",
    }
  }

  /// Parse the wire word. Only the exact word for [`Self::Beta`] selects it; anything else, a
  /// near-miss in case or spacing included, is the fail-safe [`Self::CounselGated`]. An unknown
  /// value never turns enforcement on.
  pub fn from_wire(word: &str) -> Self {
    match word == Self::Beta.as_str() {
      true => Self::Beta,
      false => Self::CounselGated,
    }
  }
}

/// The `[meta.legal_review] status` values that clear a pack by themselves.
pub const CLEARED_REVIEW_STATUSES: [&str; 2] = ["approved", "not_required"];

/// The counsel gate as a sealed-port decorator. Wraps any port and post-filters its decisions:
/// a fallback passes through unchanged, a cleared pack governs unchanged, and any other pack is
/// withheld. The wrapped adapter is untouched, so a caller that holds it directly still sees
/// every loaded pack govern.
pub struct CounselGatedRegulatoryPolicyAdapter {
  inner: crate::DynRegulatoryPolicyPort,
}

impl CounselGatedRegulatoryPolicyAdapter {
  /// Wrap a port with the counsel gate.
  pub fn new(inner: crate::DynRegulatoryPolicyPort) -> Self {
    Self { inner }
  }
}

/// Cleared: the pack's own status clears it, or its provenance is verified (spec §6).
fn is_counsel_cleared(provenance: &crate::PolicyProvenance) -> bool {
  provenance.provenance_verified
    || provenance
      .legal_review_status
      .as_deref()
      .is_some_and(|status| CLEARED_REVIEW_STATUSES.contains(&status))
}

/// The gate on one resolved decision. A decision that already fell back read no governing pack,
/// so it passes through rather than being tagged twice.
pub(crate) fn counsel_gate_decision(
  decision: crate::ControlDecision,
  query: &crate::RegulatoryQuery,
) -> crate::ControlDecision {
  match decision.provenance.fell_back || is_counsel_cleared(&decision.provenance) {
    true => decision,
    false => crate::aggressive_over_universe(
      query,
      ::std::format!("<counsel-gated:{}>", decision.provenance.source),
      true,
    ),
  }
}

impl crate::__private_seal::RegulatoryPolicyPortSeal for CounselGatedRegulatoryPolicyAdapter {}

impl crate::RegulatoryPolicyPort for CounselGatedRegulatoryPolicyAdapter {
  fn required_controls(&self, query: &crate::RegulatoryQuery) -> crate::ControlDecision {
    counsel_gate_decision(self.inner.required_controls(query), query)
  }
}
