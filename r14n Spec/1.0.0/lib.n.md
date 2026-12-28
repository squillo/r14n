---
section: "r14n Specification"
name: "r14n Module Index"
---
# r14n Specification — Module Index

Deterministic declaration index for the r14n Specification Snapp root.
Per the N Language Book, `1. Introduction/1. Introduction.md` §1.1 "The Determinism Invariant":
`lib.n.md` / `mod.n.md` declaration order IS the file load order; undeclared
sibling files never load. This file replaces glob()-based discovery for the
r14n Snapp (mirrors the Taxa / Raconteur / Nimble gold-standard root index).

## Module Declarations

```nlang
pub mod R14N_SPEC {};
pub mod catalogs {};
mod smoke_tests {};
pub @use R14N_SPEC::* {}
```

`smoke_tests` is declared LAST and deliberately: the type definitions it instantiates must load
before the instances that exercise them (schema-before-instance, the same order
`smoke_tests/mod.n.md` documents). It was absent until 2026-10-15, which is why the emitted
bundle carried type definitions and zero pack instances — the packs on disk were compiled by
nothing.
