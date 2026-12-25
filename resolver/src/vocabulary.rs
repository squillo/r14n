// SPDX-License-Identifier: Apache-2.0
//! Typed control vocabulary: one module per domain, each the Rust spelling of a catalog.
//!
//! A gate asks the resolver its question by domain, subject and control key. Spelling those as
//! string literals at each call site is how two gates come to ask under two spellings and a
//! query matches no row. So each domain whose catalog this repository publishes gets one module
//! of consts here, and nowhere else.
//!
//! The catalog is the home and these consts derive from it: every module's `CONTROLS` is pinned
//! to EXACTLY the keys its `catalog/<domain>.catalog.toml` declares, in both directions, by
//! `tests/control_vocabulary.rs`. A key added to a catalog without its const, or a const naming
//! a key no catalog declares, is a red test, not a silent gap.
//!
//! SUBJECTS are not catalog vocabulary: they live in packs (spec §2), so the consts below are the
//! one spelling a gate uses to ask, and a pack's `[subject.<key>]` table is the stance.
//!
//! Style note: FQ paths, no module-top `use` — the house style of this crate.
//!
//! NOT LEGAL ADVICE. A control key names a required action, not what any jurisdiction requires.
//!
//! Revision History
//! - 2026-12-23: authored with `contact_import` and `snapp_egress`.

/// `contact_import`: the consent, opt-in, minimization and residency obligations an import of
/// contact records must satisfy, by where the records come from.
pub mod contact_import_controls {
  /// The domain, and the pack and catalog file stem.
  pub const DOMAIN: &str = "contact_import";
  /// Device-local address-book and file imports (no cloud egress).
  pub const SUBJECT_NATIVE_STORE: &str = "native_store";
  /// Contact data leaving the device for a cloud service.
  pub const SUBJECT_CLOUD_IMPORT: &str = "cloud_import";
  /// An organization's directory, synchronized.
  pub const SUBJECT_ORG_DIRECTORY_SYNC: &str = "org_directory_sync";
  pub const CTRL_CONTACT_PII_CONSENT: &str = "contact_pii_consent";
  pub const CTRL_EXPLICIT_OPT_IN: &str = "explicit_opt_in";
  pub const CTRL_DATA_MINIMIZATION: &str = "data_minimization";
  pub const CTRL_DISCOVERABILITY_OPT_IN: &str = "discoverability_opt_in";
  pub const CTRL_RESIDENCY_CHECK: &str = "residency_check";
  /// Every control key of the domain: exactly the catalog's.
  pub const CONTROLS: [&str; 5] = [
    CTRL_CONTACT_PII_CONSENT,
    CTRL_EXPLICIT_OPT_IN,
    CTRL_DATA_MINIMIZATION,
    CTRL_DISCOVERABILITY_OPT_IN,
    CTRL_RESIDENCY_CHECK,
  ];
}

/// `snapp_egress`: whether an application's outbound HTTP request may leave. One control for
/// every method; the method picks the SUBJECT, so a pack grants each method by its own row and a
/// method no row names is refused (under `as_configured` an absent subject requires the whole
/// universe, spec §5).
pub mod snapp_egress_controls {
  /// The domain, and the pack and catalog file stem.
  pub const DOMAIN: &str = "snapp_egress";
  /// The subject a GET asks under.
  pub const SUBJECT_SNAPP_HTTP: &str = "snapp_http";
  /// The subject a POST asks under.
  pub const SUBJECT_SNAPP_HTTP_POST: &str = "snapp_http_post";
  /// The subject a PUT asks under.
  pub const SUBJECT_SNAPP_HTTP_PUT: &str = "snapp_http_put";
  /// The subject a DELETE asks under.
  pub const SUBJECT_SNAPP_HTTP_DELETE: &str = "snapp_http_delete";
  /// The subject a PATCH asks under.
  pub const SUBJECT_SNAPP_HTTP_PATCH: &str = "snapp_http_patch";
  /// Every subject, in the order GET, POST, PUT, DELETE, PATCH.
  pub const SUBJECTS: [&str; 5] = [
    SUBJECT_SNAPP_HTTP,
    SUBJECT_SNAPP_HTTP_POST,
    SUBJECT_SNAPP_HTTP_PUT,
    SUBJECT_SNAPP_HTTP_DELETE,
    SUBJECT_SNAPP_HTTP_PATCH,
  ];
  /// The egress is refused while this control is required; a pack row that leaves it out of a
  /// subject's controls grants that subject.
  pub const CTRL_SNAPP_HTTP_EGRESS_DENIED: &str = "snapp_http_egress_denied";
  /// Every control key of the domain: exactly the catalog's.
  pub const CONTROLS: [&str; 1] = [CTRL_SNAPP_HTTP_EGRESS_DENIED];
}
