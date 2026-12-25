// SPDX-License-Identifier: Apache-2.0
//! The typed control vocabulary against the catalogs it derives from, and the egress subjects.
//!
//! Why this file exists: a domain's control keys have ONE home, its `catalog/<domain>.catalog.toml`,
//! and the resolver's consts are their Rust spelling. Two homes for one vocabulary drift: the copy
//! this crate absorbed had four `contact_import` controls while the catalog had grown a fifth. So
//! every consts module is pinned to exactly its catalog, in both directions, and the egress
//! subjects are pinned word for word, because a gate that asks under a subject no pack row names
//! is refused.
//!
//! Every cell names its MUTANT: the one-line change to the source that must turn it red.
//!
//! Style note: FQ paths, no module-top `use` — the house style of this crate.
//!
//! NOT LEGAL ADVICE.
//!
//! Revision History
//! - 2026-12-25: authored with `contact_import` and `snapp_egress`.

mod common;

/// The keys a domain's catalog declares.
fn declared(domain: &str) -> ::std::collections::BTreeSet<::std::string::String> {
  let catalog = common::catalog_of(domain);
  ::std::assert_eq!(catalog.domain.name, domain, "the catalog speaks for another domain");
  catalog.control.into_keys().collect()
}

fn keys(consts: &[&str]) -> ::std::collections::BTreeSet<::std::string::String> {
  consts.iter().map(|k| ::std::string::String::from(*k)).collect()
}

/// Why: invariant 10 and spec §2, a control key is long-lived audit evidence declared by its
/// catalog. The consts are exactly the catalog's keys, so a key the catalog adds without a const,
/// or a const naming a key no catalog declares, is red here.
/// Mutant: `CTRL_DISCOVERABILITY_OPT_IN` is dropped from `contact_import_controls::CONTROLS`
/// (the four controls the absorbed copy carried).
#[test]
fn the_contact_import_consts_are_exactly_its_catalog() {
  let consts = keys(&::r14n::contact_import_controls::CONTROLS);
  ::std::assert_eq!(consts.len(), ::r14n::contact_import_controls::CONTROLS.len(), "a const is listed twice");
  ::std::assert_eq!(consts, declared(::r14n::contact_import_controls::DOMAIN));
}

/// Why: as above, for `snapp_egress`. Its one control is a refusal that a pack row grants by
/// leaving it out, so it must be an obligation: a prohibition is subtracted from every resolved
/// set under every posture, and a refusal that can never be required never fires.
/// Mutant: the catalog declares the control `kind = "prohibition"`, or declares a second key.
#[test]
fn the_snapp_egress_consts_are_exactly_its_catalog_and_the_refusal_is_an_obligation() {
  let consts = keys(&::r14n::snapp_egress_controls::CONTROLS);
  ::std::assert_eq!(consts, declared(::r14n::snapp_egress_controls::DOMAIN));
  let catalog = common::catalog_of(::r14n::snapp_egress_controls::DOMAIN);
  let refusal = catalog
    .control
    .get(::r14n::snapp_egress_controls::CTRL_SNAPP_HTTP_EGRESS_DENIED)
    .expect("declared");
  ::std::assert_eq!(refusal.kind, common::ControlKind::Obligation);
}

/// Why: each HTTP method asks under its own subject, and GET keeps the subject it always asked
/// under, so an existing pack row for GET grants exactly what it granted before. Five methods,
/// five distinct subjects, spelled once.
/// Mutant: `SUBJECT_SNAPP_HTTP_POST` is spelled `"snapp_http"`; POST would ask GET's question.
#[test]
fn every_method_asks_its_own_subject_and_get_keeps_snapp_http() {
  ::std::assert_eq!(
    ::r14n::snapp_egress_controls::SUBJECTS,
    ["snapp_http", "snapp_http_post", "snapp_http_put", "snapp_http_delete", "snapp_http_patch"]
  );
  ::std::assert_eq!(::r14n::snapp_egress_controls::SUBJECTS[0], ::r14n::snapp_egress_controls::SUBJECT_SNAPP_HTTP);
  ::std::assert_eq!(keys(&::r14n::snapp_egress_controls::SUBJECTS).len(), 5, "two methods share a subject");
}

/// Why: spec §5. Under `as_configured` a subject the pack does not list requires the caller's whole
/// universe, so a pack whose only row grants GET refuses POST, PUT, DELETE and PATCH with no change
/// to the pack. Control: GET's own row grants it.
/// Mutant: the `as_configured` arm answers an absent subject with the empty set.
#[test]
fn a_pack_that_grants_only_get_refuses_every_other_method() {
  let egress = |k: &str| ::r14n::ControlKey(::std::string::String::from(k));
  let tmp = ::tempfile::tempdir().expect("tmp");
  let dir = tmp.path().join("minimal");
  ::std::fs::create_dir_all(&dir).expect("mkdir");
  ::std::fs::write(
    dir.join(::std::format!("{}.r14n.toml", ::r14n::snapp_egress_controls::DOMAIN)),
    ::std::format!(
      "[meta]\nstrictness = \"as_configured\"\n\n[subject.{}]\ncontrols = []\n",
      ::r14n::snapp_egress_controls::SUBJECT_SNAPP_HTTP
    ),
  )
  .expect("write pack");
  let a = ::r14n::TomlRegulatoryPolicyAdapter::new(tmp.path().to_path_buf(), ::std::option::Option::None);
  let universe: ::std::collections::BTreeSet<::r14n::ControlKey> =
    [egress(::r14n::snapp_egress_controls::CTRL_SNAPP_HTTP_EGRESS_DENIED)].into_iter().collect();
  let ask = |subject: &str| {
    let q = ::r14n::RegulatoryQuery {
      domain: ::std::string::String::from(::r14n::snapp_egress_controls::DOMAIN),
      profile: ::r14n::RegulatoryProfile(::std::string::String::from("minimal")),
      jurisdiction: ::std::string::String::from("all"),
      subject: ::std::string::String::from(subject),
      universe: universe.clone(),
      as_of: ::std::option::Option::None,
      attribution_source: ::std::option::Option::None,
      per_domain_posture_overrides: ::std::collections::BTreeMap::new(),
      gpc_signal: false,
      ieee7012_no_recording: false,
    };
    ::r14n::RegulatoryPolicyPort::required_controls(&a, &q)
  };
  let get = ask(::r14n::snapp_egress_controls::SUBJECT_SNAPP_HTTP);
  ::std::assert!(!get.provenance.fell_back && get.required.is_empty(), "control: the GET row grants GET");
  for subject in &::r14n::snapp_egress_controls::SUBJECTS[1..] {
    let d = ask(subject);
    ::std::assert!(!d.provenance.fell_back, "{subject}: the pack governs");
    ::std::assert_eq!(d.required, universe, "{subject} was granted by a pack that lists only GET");
  }
}
