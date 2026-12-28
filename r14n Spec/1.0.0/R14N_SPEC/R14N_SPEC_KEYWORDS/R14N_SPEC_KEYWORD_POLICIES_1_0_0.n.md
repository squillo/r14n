---
section: "r14n Specification"
subsection: "Reserved Block Predicate Keywords"
name: "policies"
version: "1_0_0"
---

```nlang
@name: "r14n_policies"
@author: "Scott Wyatt <legal@squillo.com>"
@license: "SEE LICENSE IN LICENSE"
```

# r14n Specification: Reserved Block Predicate Keywords: `policies` [DRAFT 1_0_0]

The keywords "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT RECOMMENDED", "MAY", and "OPTIONAL" in this document are to be interpreted as described in BCP 14 RFC2119 RFC8174 when, and only when, they appear in all capitals.

N Language Spec reserved block keyword `policies` is part of the r14n Grammar. Any N Lang Parser/Interpreter that speaks the r14n framework should implement this keyword in accordance with its Draft version.

> **NOT LEGAL ADVICE** — see `R14N.n.md`. A pack is a control-prescription resolved fail-closed, never a statement of law.

---

## Summary

This document covers the reserved predicate keyword `policies`. A `PolicyPack` is a complete regulatory control-prescription in miniature — it declares the strictness dial, a per-`subject` required-control table, and a `legally_required` floor for a single `(profile × domain)`. One keyword block expresses all of it at author time; `R14N.n` fills in everything omitted. The same keyword declares NEW packs and REFINES existing ones — ledger position decides. A base entry is the floor; the same keyword in a Snapp contributor document is a **tighten-only** overlay.

---

## What is a Policy Pack?

A Policy Pack is a typed N Lang document declaring the required compliance controls for one `(profile × domain)`, resolved against a `subject` facet. The consuming resolver (`RegulatoryPolicyPort`, the Squillo OS regulatory-policy engine) folds the pack's ledger into an effective decision and BLOCKs a capability whose declared controls do not satisfy the pack — fail-closed.

**How Policy Packs Work:**
1. **Domain + Profile**: the domain (`health`, `smart_home`, `recording_consent`, …) is NOT a field of the pack. RLPS §2.2 puts it in the PATH — on disk a pack is `<domain>.r14n.toml` under its profile directory, and in an emitted bundle the pack's declaration name is its key. Carrying it in the body too made the emitted node fail the published schema, which forbids unknown top-level keys, for data every reader already had. `strictness` is the dial (`aggressive` / `as_configured` / `minimal`).
2. **Subject Table**: `subject` is the per-facet required-control table. The keyword form emits it as a KEYED MAP (`subject { read { controls = [...] } }`), which is exactly the published pack schema's `subject` object-of-`control_list` — singular and map-shaped on purpose, so the emitted bytes need no projection to validate. The row name is the facet (`read`, `write`, `control`, …); `controls` is the required opaque control keys for that facet.
3. **Legally-Required Floor**: `legally_required` is the control list enforced under `minimal` strictness / when no subject row matches.
4. **Defaults**: `strictness` and `legal_review_status` are inherited from `R14N.n` when omitted.
5. **Fold Position**: base declaration vs tighten-only overlay is decided by ledger position, not syntax.

**Strictness semantics** (shared with the Squillo OS consumer, which reads the same model over a different transport):
- `aggressive` — the caller's FULL declared control universe is required regardless of the subject table (fail-closed install default; the resolver degrades to exactly this when no pack matches).
- `as_configured` — the per-`subject` table is honored exactly.
- `minimal` — only the `legally_required` floor is enforced; the subject table is documentary. USE WITH CARE.

---

## Object Blocks

The keyword and its types are defined as follows. Per the N Language Book, `3. Reference/8. Items/8. Blocks, Props.md`: a `blocks` definition with `props` is a complete type; block references use `type = <T>`; closed string sets use `values`; a list-of-blocks prop uses `atom = list` + `items { type = <T> }`; `min_items` bounds a list; a keyed table is a block whose prop is a regex pattern (`SubjectTable`).

```nlang
pub blocks "policies" {
  atom        = list
  description = "{Policies} Object Block — regulatory policy pack ledger"
  blocks * {
    type = <PolicyPack>
  }
}

pub blocks "PolicyPack" {
  atom        = list
  description = "{PolicyPack} Object Block — one (profile × domain) control-prescription"

  props {
    id? {
      atom        = str
      format      = "^[a-z][a-z0-9_]{0,63}$"
      description = "OPTIONAL pack id. On disk the profile and domain ARE the path, and in an emitted bundle the pack's declaration name is its key — so an id is only useful when a reader needs a stable handle that is neither."
      priority    = 1
    }
    meta {
      type        = <PackMeta>
      description = "Posture + review provenance. NESTED rather than flattened so the typed source mirrors the published pack's `[meta]` / `[meta.legal_review]` tables: a flat `legal_review_status` cannot round-trip to `[meta.legal_review] status` without a projection rule, and a projection rule is a place for the two to disagree."
      priority    = 3
    }
    subject? {
      type        = <SubjectTable>
      description = "Per-subject required-control table, keyed by subject. SINGULAR to match the published pack schema, whose `subject` is an object of `control_list`. OPTIONAL there and here: a pack with only a `legally_required` floor is complete."
      priority    = 7
    }
    legally_required {
      type        = <ControlList>
      description = "Controls required under minimal strictness / when no subject row matches. WRAPPED in a ControlList rather than a bare list so the emitted bytes match the published pack's `[legally_required] controls = [...]` table and validate against schema/pack.schema.json, whose `legally_required` is a `$ref` to `control_list`. A bare list emitted a bare array, and the gap between the two is what a consumer had to project around."
      priority    = 8
    }
    prohibited? {
      type        = <ControlList>
      description = "Controls this profile FORBIDS — the data-minimization guard input: no posture may ADD a control listed here, and a resolver subtracts it from every resolved set. MUST NOT intersect legally_required (a pack that both requires and forbids a control is not satisfiable). OPTIONAL: an absent list forbids nothing, which is why it is not the same as an empty one in review."
      priority    = 9
    }
  }
}

pub blocks "PackMeta" {
  atom        = list
  description = "{PackMeta} Object Block — the pack's posture and its review provenance"

  props {
    strictness {
      atom     = str
      values   = ["aggressive", "as_configured", "minimal"]
      default  = "aggressive"
      priority = 1
    }
    description? {
      atom        = str
      description = "Human-readable pack description. Named `description` to match the published pack's `[meta] description`: this field was called `summary` here until 2026-10-15, which meant the typed source and the artifact a reviewer reads used different names for the same sentence."
      priority    = 2
    }
    legal_review {
      type        = <LegalReview>
      description = "Who reviewed this pack and how far that review went"
      priority    = 3
    }
    // ── The temporal envelope. OPTIONAL, and absent means UNBOUNDED, not expired. ──
    //
    // These are load-bearing: a resolver that is given a decision date and finds it
    // outside this window fails closed, because no in-effect pack governs. A typed pack
    // could not express the window at all until 2026-10-15, so a pack authored here could
    // not be time-bounded even though the published schema and the resolver both support
    // it — and an author who needed that had to leave the typed path.
    effective_from? {
      atom        = date
      description = "ISO-8601 (YYYY-MM-DD) date this pack's text takes effect. A decision date before this means no in-effect pack governs."
      priority    = 4
    }
    effective_until? {
      atom        = date
      description = "ISO-8601 (YYYY-MM-DD) date this pack's text stops being in effect. A decision date after this means no in-effect pack governs."
      priority    = 5
    }
    last_reviewed_against_guidance? {
      atom        = date
      description = "Interpretation-currency date — when this pack was last read against case law and regulator guidance, which is NOT the same as the statute's effective date. REQUIRED by the published schema once `legal_review.status` is `approved`: an approval nobody can age is indistinguishable from one that never expires."
      priority    = 6
    }
    inherits? {
      atom        = str
      description = "Parent profile this pack delta-inherits from, as a `/`-delimited profile tag. Declaring it does not make a resolver honour it — progressive-truncation negotiation and delta-merge are specified but unimplemented in the reference resolver, so treat this as authored-ahead."
      priority    = 7
    }
  }
}

pub blocks "LegalReview" {
  atom        = list
  description = "{LegalReview} Object Block — counsel-review provenance for one pack"

  props {
    status {
      atom     = str
      // `approved` was ABSENT from this closed set until 2026-10-15, while the published
      // pack schema carried all four. A typed pack therefore could not say the one thing a
      // counsel gate exists to recognise — a consuming gate governs only when the status is
      // `approved` or `not_required`, so a pack authored here could never reach the cleared
      // state at all. The typed path must be able to express everything the published schema
      // allows, or authors quietly drop back to hand-written artifacts to say it.
      values   = ["draft", "requires_signoff", "approved", "not_required"]
      default  = "not_required"
      priority = 1
    }
    counsel? {
      atom        = str
      description = "Reviewing counsel of record (\"TBD\" until assigned); REQUIRED before a real-jurisdiction pack ships"
      priority    = 2
    }
    reviewed? {
      atom        = date
      description = "ISO-8601 (YYYY-MM-DD) date the pack was last reviewed. A quoted YYYY-MM-DD literal is shape-typed `date`, not `str`. An `approved` real-jurisdiction pack must state this: an approval with no date cannot be aged, and a review nobody can age is indistinguishable from a review that never expires."
      priority    = 3
    }
  }
}

pub blocks "SubjectTable" {
  atom        = list
  description = "{SubjectTable} Object Block — gate subject keys to their required controls, keyed by the subject itself"

  props {
    // The subject key IS the prop name (capability facet: read, write, control, …), so
    // its shape is enforced by a REGEX PROP PATTERN with no wildcard arm, as ControlTable.
    /^[a-z][a-z0-9_]{0,63}$/ {
      type        = <ControlList>
      description = "One subject's required controls. An EMPTY list means the subject is contemplated and requires nothing."
    }
  }
}

pub blocks "ControlList" {
  atom        = list
  description = "{ControlList} Object Block — a named list of control keys, as a TABLE"

  props {
    controls {
      atom        = list
      items       { atom = str }
      description = "Opaque control keys. EMPTY IS MEANINGFUL and is not the same as absent: an empty list under `prohibited` forbids nothing explicitly, where an absent `prohibited` was never reviewed. The resolver's reader carries a serde default for exactly this reason."
    }
  }
}
```

### Fixed Fields — `PolicyPack`

Corrected 2026-12-28. This table and the Desugar Reference below described the form the types had BEFORE
the 2026-10-15 to 2026-12-13 changes (a flat `summary` / `legal_review_status`, a `domain`, a list of
`subjects` rows, a bare `legally_required` list). A pack written to that form is not a `PolicyPack`. What
follows is the type declared above; the form it takes in source is measured in the baselines Snapp.

| Field | Type | Default (from R14N.n) | Description |
|---|---|---|---|
| `id` | `string?` | — | OPTIONAL stable handle; `^[a-z][a-z0-9_]{0,63}$`. Not the domain: the domain is the path on disk and the declaration name in a bundle |
| `meta` | `PackMeta` | — | REQUIRED: `strictness` (closed: `aggressive`, `as_configured`, `minimal`; default `aggressive`), `description?`, `legal_review` |
| `meta.legal_review` | `LegalReview` | — | REQUIRED: `status` (closed: `draft`, `requires_signoff`, `approved`, `not_required`; default `not_required`), `counsel?`, `reviewed?` (a date) |
| `subject` | `SubjectTable?` | — | OPTIONAL: rows keyed by subject, `^[a-z][a-z0-9_]{0,63}$`, each a `ControlList` |
| `legally_required` | `ControlList` | — | REQUIRED: floor controls (minimal / no-match), as `{ controls = [...] }`, never a bare list |
| `prohibited` | `ControlList?` | — | OPTIONAL: controls the profile forbids |

The type is closed: a field it does not declare (`domain`, `subjects`, `summary`, `strictness` at the top
level) is refused. The plural `subjects` is pinned by `policy_pack_rejects_the_pre_rename_plural_subjects`.

### Fixed Fields — a `subject` row (`ControlList`)

| Field | Type | Description |
|---|---|---|
| `controls` | `list<string>` | REQUIRED: required control keys; may be empty (an empty list says "contemplated, requires nothing") |

---

## Desugar Reference

Two spellings of one pack compile today, and both are measured: the **keyword form** below is how the
baselines Snapp authors its packs (`baselines/1.0.0/lib.n.md`), and the **core-book form** is how the
framework's smoke tests do (`smoke_tests/policies__*.n`). Measured 2026-12-28 on
`nlang 0.1.0-dev (7b7df75ef 2026-12-15)`: baselines 26 of 26 and the framework 86 of 86 pass, and the
bundle carries each pack, the keyword form under `policies.<NAME>` and the core-book form under
`smoke_tests.<file>.packs.<name>`. (The earlier text here said keyword-to-wire desugaring was "NOT yet in
the toolchain". A keyword-form pack now compiles and exports; the claim is withdrawn.)

**Keyword form** (baselines; the dependency is the framework `.nbin`, never a `.json`, COMP-059):
```nlang,ignore
@deps "r14n@0.1.0" {
  use { $::* }
  from      = "../../snapp/r14n@0.1.0.nbin"
  integrity = "sha256-<hash of that .nbin>"
}

policies "HEALTH_AGGRESSIVE" {
  meta {
    strictness  = "aggressive"
    description = "Fail-closed baseline — the full HealthKit control universe."
    legal_review { status = "not_required" }
  }
  subject {
    read  { controls = ["consent_prompt", "usage_description", "on_device_only", "read_scope_limit"] }
    write { controls = ["consent_prompt", "usage_description", "on_device_only", "audit_log"] }
  }
  legally_required { controls = ["consent_prompt", "usage_description", "on_device_only", "read_scope_limit", "audit_log"] }
}
```

**Core-book form** (smoke tests; the holding module is `packs`, never `policies`, because a consumer that
imports `$::*` pulls the `policies` block into scope and `mod policies` would put a module and a type at one
address, COMP-447):
```nlang,ignore
mod packs {
  health_aggressive: <PolicyPack> {
    id: "health"
    meta: {
      strictness: "aggressive"
      description: "Fail-closed baseline — the full HealthKit control universe."
      legal_review: { status: "not_required" }
    }
    subject: {
      read:  { controls: ["consent_prompt", "usage_description", "on_device_only", "read_scope_limit"] }
      write: { controls: ["consent_prompt", "usage_description", "on_device_only", "audit_log"] }
    }
    legally_required: { controls: ["consent_prompt", "usage_description", "on_device_only", "read_scope_limit", "audit_log"] }
  }
}
```

---

## References

- [R14N.n.md](../R14N.n.md) — global defaults document
- [mod.n.md](mod.n.md) — keyword index
- r14n `spec/RLPS-v0.1.md` — the Regulatory Localization Pack Specification
- N Language Book `3. Reference/8. Items/8. Blocks, Props.md` — blocks / props / values / items / min_items
- N Language Book `3. Reference/8. Items/15. External Snapps.md` — `@deps` + integrity + `use: ["$::*"]`
- Consuming OS twin: the Squillo OS regulatory-policy engine (`RegulatoryPolicyPort`) — fail-closed resolver
