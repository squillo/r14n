---
section: "r14n Specification"
subsection: "Control Catalogs"
name: "Control Catalog Module Index"
version: "1_0_0"
---

# r14n Specification Control Catalogs — Module Index

Deterministic declaration index for the typed Control Catalogs. Per the N Language Book,
`1. Introduction/1. Introduction.md` §1.1 "The Determinism Invariant": declaration order IS
load order, and **undeclared sibling files never load**.

**What these are.** One file per domain, each a `<ControlCatalog>` instance (the `catalog` keyword
document, `R14N_SPEC/R14N_SPEC_KEYWORDS/R14N_SPEC_KEYWORD_CATALOG_1_0_0.n.md`): a `domain` header and a
keyed `control` table. A file's name is its domain, and the instance inside it carries the same name,
which is how the emitted bundle is read: `catalogs.<domain>.ledger.<domain>`. The file is not re-exported
flat (`pub @use`), because every catalog's inner module is called `ledger` and a flat re-export would make
them collide; a reader reaches a catalog by path.

**Why this file exists.** Discovery is index-only, with no filesystem-walk fallback. A catalog on disk
that this index does not declare is compiled by nothing, so the bundle would carry no instance of it and
every gate would stay green. `tools/tests/snapp_drift_gate.rs` fails when a file and its declaration
disagree, in either direction.

**Which domains are typed today.** `data_retention` and `presence`. The other sixteen published catalogs are
still TOML under `/catalog`, and whether they move is RFC issue 7 ("retire the TOML Control
Catalog; the catalog is the typed Snapp"). Until that is approved, a typed catalog and its TOML are
two copies of one domain, and `resolver/tests/snapp_toml_parity.rs` is what keeps them equal. The only
key allowed on one side alone is one named in that test's `SNAPP_ONLY_CONTROLS`:
`data_retention.legal_hold_honored`, ruled Snapp-only (Scott, 2026-12-28). `presence` is a whole domain ruled
Snapp-only (Scott, 2026-12-29): it has NO published TOML, and the test that compares the two skips it by name
(`TYPED_ONLY_DOMAINS`) while pinning that the TOML stays absent.

Copyright 2026 Squillo, Inc. <legal@squillo.com>. These Snapp sources are licensed under
Apache-2.0 like the rest of this repository's code (see the repo `LICENSE`); N Lang itself — the
language, compiler, runtime, and Snapp tooling — is proprietary to Squillo, Inc.

> **⚠ NOT LEGAL ADVICE.** A Control Catalog declares that a control key EXISTS and what KIND of thing it
> is. It never states what any jurisdiction requires, and a complete catalog is not a compliant
> configuration.

---

## Module Declarations

New domains append at the END (last-position-additive); never reorder, never renumber.

```nlang
pub mod data_retention {};
pub mod presence {};
```

---

## References

- [../R14N_SPEC/R14N_SPEC_KEYWORDS/R14N_SPEC_KEYWORD_CATALOG_1_0_0.n.md](../R14N_SPEC/R14N_SPEC_KEYWORDS/R14N_SPEC_KEYWORD_CATALOG_1_0_0.n.md)
  — the `ControlCatalog` / `ControlTable` / `ControlDef` type blocks these files instantiate
- `catalog/*.catalog.toml` — the published TOML each typed catalog is compared with
