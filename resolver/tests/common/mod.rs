// SPDX-License-Identifier: Apache-2.0
//! Helpers shared by the integration tests in this directory.
//!
//! Cargo builds every `tests/*.rs` as its OWN crate, so a helper defined in two test files is
//! two copies that can drift apart. Anything here was found defined, with identical
//! semantics, in two or more of them. A helper that merely LOOKS similar but behaves
//! differently stays in its file: merging those would be a behaviour change smuggled into a
//! refactor.
//!
//! Use it as `mod common;` and call `common::repo_root()` — fully-qualified, no module-top
//! `use`, the house style of this crate. Not a test file: Cargo does not discover
//! `tests/*/mod.rs` as a test target, so nothing here runs on its own.
//!
//! NOT LEGAL ADVICE.
//!
//! Revision History
//! - 2026-12-25: the typed catalog reader (`ControlKind`, `ControlDecl`, `DomainDecl`, `Catalog`,
//!   `catalog_of`) moves here from `snapp_face_contract.rs`, verbatim but for `pub` and a `&str`
//!   domain, because `control_vocabulary.rs` reads catalogs too. Two readers of one contract is
//!   the drift this file exists to prevent.

// Each test crate compiles this module separately and calls only a subset of it, so a helper
// that is unused in one crate is expected; without this, `clippy -D warnings` rejects it.
#![allow(dead_code)]

/// Repo root (the resolver crate's parent). Four test files used to compute this path
/// themselves, each with a different tail (`packs`, `conformance`, `docs/examples`, `snapp`).
pub fn repo_root() -> ::std::path::PathBuf {
  ::std::path::Path::new(::std::env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Schema `catalog.schema.json`: `kind` is REQUIRED and closed. It is required, not
/// defaulted, on purpose: a loader that defaults a missing kind turns an omission into an
/// assertion nobody wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ::serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlKind {
  Permit,
  Obligation,
  Prohibition,
}

/// One declared control. Every field the schema allows is named, so an unknown one is
/// refused (the schema sets `additionalProperties: false`). The facets no reader here
/// reads are carried as `toml::Value` so their PRESENCE is typed without restating them.
#[derive(Debug, ::serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ControlDecl {
  pub kind: ControlKind,
  pub title: ::std::string::String,
  pub description: ::std::option::Option<::std::string::String>,
  pub trigger: ::std::option::Option<::std::string::String>,
  pub mechanism: ::std::option::Option<::std::string::String>,
  pub deprecated: ::std::option::Option<::toml::Value>,
  pub superseded_by: ::std::option::Option<::toml::Value>,
  pub attestation_mode: ::std::option::Option<::toml::Value>,
  pub frameworks: ::std::option::Option<::toml::Value>,
  pub legal_basis_hint: ::std::option::Option<::toml::Value>,
  pub subject_rights: ::std::option::Option<::toml::Value>,
  pub verified_by: ::std::option::Option<::toml::Value>,
}

#[derive(Debug, ::serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DomainDecl {
  pub name: ::std::string::String,
  pub description: ::std::option::Option<::std::string::String>,
}

#[derive(Debug, ::serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
  pub domain: DomainDecl,
  pub control: ::std::collections::BTreeMap<::std::string::String, ControlDecl>,
}

/// `catalog/<domain>.catalog.toml`, read through the typed contract above. Panics, naming the
/// file, when it is absent or does not meet the contract: a domain without a catalog is the
/// finding, never a skipped case.
pub fn catalog_of(domain: &str) -> Catalog {
  let p = repo_root()
    .join("catalog")
    .join(::std::format!("{domain}.catalog.toml"));
  let raw = ::std::fs::read_to_string(&p).unwrap_or_else(|e| {
    ::std::panic!("a pack's domain needs a catalog, read {}: {e}", p.display())
  });
  ::toml::from_str(&raw)
    .unwrap_or_else(|e| ::std::panic!("{} does not meet the catalog contract: {e}", p.display()))
}
