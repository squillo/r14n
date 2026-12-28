//! The typed Snapp source and the published TOML say the same thing, or this fails.
//!
//! `recording_consent` is the only domain this repository ships BOTH ways: as normative
//! TOML under `/packs`, and as typed N Lang in the baselines Snapp. Everywhere else the
//! two representations cover disjoint domains, so they cannot disagree — and cannot be
//! checked either. Here they can, which makes this pair the convergence proof for the
//! whole migration.
//!
//! Why a test and not a one-off comparison: a script that passed once is exactly the
//! shape that let ten Snapp packs sit uncompiled and the shipped packs go unresolved. The
//! comparison has to run on every push or it is a claim, not a check.
//!
//! It fails in BOTH directions by construction — the subject maps are compared whole, so
//! a subject added to either side alone turns this red and names it. That matters more
//! than it sounds: the failure mode is not two files drifting loudly, it is someone
//! editing the TOML a reviewer reads while the typed source a build consumes keeps the
//! old answer.
//!
//! What this does NOT prove: that the committed bundle is what the current Snapp sources
//! would emit. That needs the compiler, which is proprietary and cannot run on public
//! CI. The drift gate in `.github/scripts/` covers the rest of that seam; here the bundle
//! is taken as given and compared against the TOML.
//!
//! Style note: FQ paths, no module-top `use` — the house style of this crate.
//!
//! Revision History
//! - 2026-10-15: authored when recording_consent landed in the baselines Snapp.
//! - 2026-11-08: the bundles were re-emitted as `@com::squillo/r14n` and `@com::squillo/r14n_baselines` 0.1.0, so the files are `snapp/r14n@0.1.0.json` and `snapp/r14n_baselines@0.1.0.json`; this file's paths follow.
//! - 2026-12-28: typed Control Catalogs join the comparison (`data_retention` is the first). A catalog is checked against its published `<domain>.catalog.toml` key for key, and the only keys allowed on one side alone are NAMED in `SNAPP_ONLY_CONTROLS`.

mod common;

/// The emitted baselines bundle, keyed by pack name.
fn snapp_packs() -> ::serde_json::Value {
  let p = common::repo_root().join("snapp").join("r14n_baselines@0.1.0.json");
  let raw = ::std::fs::read_to_string(&p)
    .unwrap_or_else(|e| ::std::panic!("read {}: {e}", p.display()));
  let doc: ::serde_json::Value =
    ::serde_json::from_str(&raw).expect("baselines bundle is not valid JSON");
  doc["policies"].clone()
}

fn toml_pack(profile: &str) -> ::toml::Value {
  let p = common::repo_root()
    .join("packs")
    .join(profile)
    .join("recording_consent.r14n.toml");
  let raw = ::std::fs::read_to_string(&p)
    .unwrap_or_else(|e| ::std::panic!("read {}: {e}", p.display()));
  raw.parse::<::toml::Value>().expect("published pack is not valid TOML")
}

/// A control list in AUTHORED ORDER. Deliberately does NOT sort.
///
/// It used to. Sorting made this a set comparison, which could not see two copies of one
/// baseline listing the same controls in different sequences — and as of the N Lang Book's
/// `--format toml` definition (authoring Book, Binary Format §Export: `toml` emits the same
/// document as `json`, "rendered as TOML 1.0 in the `json` order"), that sequence is the
/// published artifact's byte order. Once a Toml exporter exists, an order divergence here is
/// a byte divergence in a shipped pack. Measured 2026-10-26: both pairs already agree in
/// sequence, so pinning order costs nothing and buys the guarantee.
fn ordered_strings(v: ::std::option::Option<&::serde_json::Value>) -> ::std::vec::Vec<::std::string::String> {
  v.and_then(|x| x.as_array())
    .map(|a| a.iter().filter_map(|s| s.as_str().map(::std::string::String::from)).collect())
    .unwrap_or_default()
}

/// N Lang emits a list either as a JSON array or as a `~N`-indexed object, depending on the
/// authoring form. Both mean the same ordered list, so comparisons normalize through here
/// rather than asserting on an encoding neither side chose deliberately.
fn denumber_values(v: &::serde_json::Value) -> ::std::vec::Vec<::serde_json::Value> {
  if let ::std::option::Option::Some(arr) = v.as_array() {
    return arr.clone();
  }
  if let ::std::option::Option::Some(map) = v.as_object() {
    let mut keyed: ::std::vec::Vec<(usize, ::serde_json::Value)> = map
      .iter()
      .filter_map(|(k, val)| k.strip_prefix('~')?.parse::<usize>().ok().map(|i| (i, val.clone())))
      .collect();
    keyed.sort_by_key(|(i, _)| *i);
    return keyed.into_iter().map(|(_, val)| val).collect();
  }
  ::std::vec::Vec::new()
}

/// `denumber_values` narrowed to strings, in authored order.
///
/// The ENCODING normalization in `denumber_values` stays — array vs `~N`-indexed object is a
/// representation neither side chose, and it restores order by index rather than discarding
/// it. What is gone is the alphabetical sort layered on top, which is an ORDER normalization
/// and a different claim entirely. See `ordered_strings`.
fn denumber(v: &::serde_json::Value) -> ::std::vec::Vec<::std::string::String> {
  denumber_values(v)
    .iter()
    .filter_map(|x| x.as_str().map(::std::string::String::from))
    .collect()
}

/// The published TOML side of `ordered_strings`. TOML arrays are ordered, so this reads the
/// sequence as written.
fn ordered_toml_strings(v: ::std::option::Option<&::toml::Value>) -> ::std::vec::Vec<::std::string::String> {
  v.and_then(|x| x.as_array())
    .map(|a| a.iter().filter_map(|s| s.as_str().map(::std::string::String::from)).collect())
    .unwrap_or_default()
}

/// Compare one (snapp pack, published profile) pair on everything that changes a
/// resolved set: posture, floor, and the per-subject table.
fn assert_parity(pack_key: &str, profile: &str) {
  let packs = snapp_packs();
  let s = &packs[pack_key];
  ::std::assert!(
    !s.is_null(),
    "the baselines bundle has no pack {pack_key:?} — it was removed from the Snapp, or the \
     bundle was not re-emitted after it was added"
  );
  let t = toml_pack(profile);

  // Posture — the dial that decides WHICH table governs. Both sides nest it under `meta`
  // since 2026-10-15: the typed source was flattened (`strictness`, `legal_review_status`)
  // and the published TOML was not, so every comparison here needed a projection rule in
  // its head. Nesting the typed side removed the rule rather than encoding it.
  ::std::assert_eq!(
    s["meta"]["strictness"].as_str(),
    t["meta"]["strictness"].as_str(),
    "{pack_key}: strictness disagrees with packs/{profile}/recording_consent.r14n.toml"
  );

  // Review provenance — comparable for the first time now that the typed side nests it the
  // same way. A pack whose published form says counsel approved it while the typed source
  // says `draft` is the disagreement with the most consequence, because a consuming gate
  // decides whether the pack governs AT ALL from this field.
  ::std::assert_eq!(
    s["meta"]["legal_review"]["status"].as_str(),
    t["meta"]["legal_review"]["status"].as_str(),
    "{pack_key}: legal_review.status disagrees with packs/{profile}/ — one side claims a \
     different level of counsel review than the other"
  );

  // The floor. Both sides now spell it the SAME WAY — `legally_required { controls = [...] }`
  // in the typed source and `[legally_required] controls = [...]` in TOML — since the
  // framework type was renamed on 2026-10-16. This comparison used to carry a note that the
  // shapes "differ by serialization, so the CONTENT is compared, not the encoding". That note
  // is gone because the difference is gone: the only normalization left is sort order, which
  // neither side chose.
  ::std::assert_eq!(
    ordered_strings(s.get("legally_required").and_then(|v| v.get("controls"))),
    ordered_toml_strings(t.get("legally_required").and_then(|v| v.get("controls"))),
    "{pack_key}: the legally_required floor disagrees with packs/{profile}/"
  );

  // The per-subject table, compared WHOLE: a subject present on one side only is a
  // failure naming that subject, not a silent pass on the subjects that do match.
  // Both sides read `subject` — singular — for the same reason as the floor above.
  let s_subjects = s["subject"].as_object().cloned().unwrap_or_default();
  let t_subjects = t
    .get("subject")
    .and_then(|v| v.as_table())
    .cloned()
    .unwrap_or_default();

  let mut s_names: ::std::vec::Vec<&::std::string::String> = s_subjects.keys().collect();
  let mut t_names: ::std::vec::Vec<&::std::string::String> = t_subjects.keys().collect();
  s_names.sort();
  t_names.sort();
  ::std::assert_eq!(
    s_names, t_names,
    "{pack_key}: the SET of subjects disagrees with packs/{profile}/ — a subject was added \
     or removed on one side only"
  );

  for name in s_names {
    ::std::assert_eq!(
      ordered_strings(s_subjects[name].get("controls")),
      ordered_toml_strings(t_subjects[name].get("controls")),
      "{pack_key}: subject `{name}` has different controls than packs/{profile}/"
    );
  }
}

/// Why: the aggressive baseline is the fail-closed posture every fallback degrades to, so
/// a disagreement between its typed source and its published form is a disagreement about
/// what the safest answer IS. Compared on posture, floor, and all four subject rails.
#[test]
fn aggressive_recording_consent_agrees_across_both_representations() {
  assert_parity("RECORDING_CONSENT_AGGRESSIVE", "aggressive");
}

/// Why: the minimal baseline is the one an operator selects to relax, so its floor is the
/// last line of defence and the published TOML is what counsel reviews. If the typed
/// source carried a different floor, a build would enforce something counsel never read.
#[test]
fn minimal_recording_consent_agrees_across_both_representations() {
  assert_parity("RECORDING_CONSENT_MINIMAL", "minimal");
}

/// Why: `health_aggressive` is authored TWICE inside this repository — as a core-book
/// instance in the framework Snapp's smoke tests, and in the keyword form in baselines.
/// They had already drifted when this test was written: the baselines copy was missing the
/// `background` subject entirely. Under `aggressive` that changed no resolution, because
/// the posture requires the caller's whole universe regardless, which is exactly why it
/// survived unnoticed — a second source of truth whose disagreement is invisible at the
/// posture it is normally read at.
///
/// This compares the two emitted forms on the content that would differ under any other
/// posture. The serializations differ by construction (a row list with `~N` indices versus
/// a keyed map), so the shapes are normalized and the CONTROLS are compared.
#[test]
fn the_two_in_repo_copies_of_health_aggressive_agree() {
  let fw_raw = ::std::fs::read_to_string(common::repo_root().join("snapp").join("r14n@0.1.0.json"))
    .expect("framework bundle");
  let fw: ::serde_json::Value = ::serde_json::from_str(&fw_raw).expect("framework bundle JSON");
  // The engine exports a module tree: a smoke-test pack lives under its own file.
  let a = &fw["smoke_tests"]["policies__health_aggressive"]["packs"]["health_aggressive"];
  let packs = snapp_packs();
  let b = &packs["HEALTH_AGGRESSIVE"];
  ::std::assert!(!a.is_null() && !b.is_null(), "both copies must be present to compare");

  ::std::assert_eq!(
    a["meta"]["strictness"].as_str(),
    b["meta"]["strictness"].as_str(),
    "strictness disagrees"
  );
  // `legally_required` is a `ControlList` — `{ controls: [..] }` — so the list is one level down.
  // Read a level up, both sides came back empty and this compared nothing; pin that it did not.
  let (a_floor, b_floor) = (denumber(&a["legally_required"]["controls"]), denumber(&b["legally_required"]["controls"]));
  ::std::assert!(!a_floor.is_empty(), "the smoke-test copy's floor read back empty — the path moved");
  ::std::assert_eq!(
    a_floor, b_floor,
    "the floor disagrees between the smoke-test copy and the baselines copy"
  );

  // Both copies carry `subject` as a table keyed by subject name, each row a `ControlList`.
  let subjects = |pack: &::serde_json::Value| {
    let mut rows: ::std::vec::Vec<(::std::string::String, ::std::vec::Vec<::std::string::String>)> = pack["subject"]
      .as_object()
      .map(|m| m.iter().map(|(k, v)| (k.clone(), denumber(&v["controls"]))).collect())
      .unwrap_or_default();
    rows.sort();
    rows
  };
  let (a_subjects, b_subjects) = (subjects(a), subjects(b));
  ::std::assert!(!a_subjects.is_empty(), "the framework's copy carries no subject rows — the table moved");

  ::std::assert_eq!(
    a_subjects, b_subjects,
    "the two in-repo copies of health_aggressive disagree about their subject table — one \
     was edited without the other"
  );
}

/// Why: parity between two representations is worth nothing if the floor itself is empty
/// — both sides would agree on a pack that fails closed and governs nothing. This pins
/// the property the council audit filed as blocker-class, on the typed side specifically,
/// since the TOML side is already covered by the shipped-packs suite.
#[test]
fn the_typed_minimal_floor_is_not_empty() {
  let packs = snapp_packs();
  let floor = ordered_strings(packs["RECORDING_CONSENT_MINIMAL"].get("legally_required").and_then(|v| v.get("controls")));
  ::std::assert!(
    !floor.is_empty(),
    "a minimal pack with an empty floor does not require nothing — it fails closed to the \
     caller's entire universe and discards the pack whole"
  );
}

// ── Typed Control Catalogs against their published TOML ─────────────────────────────────────

/// Controls a typed catalog declares that its published TOML does NOT, by ruling. Scott, 2026-12-28:
/// `data_retention.legal_hold_honored` is "Snapp row only, no TOML anywhere", because the catalog is
/// moving to the typed Snapp (RFC issue 7) and a new key should not be written into the form being
/// retired. Every entry is a deliberate divergence; an entry that reaches the TOML too is deleted here,
/// and `a_snapp_only_control_is_in_no_published_catalog` fails until it is.
const SNAPP_ONLY_CONTROLS: &[(&str, &str)] = &[("data_retention", "legal_hold_honored")];

/// The typed catalogs in the framework bundle, by domain: `catalogs.<domain>.ledger.<domain>`.
fn typed_catalogs() -> ::std::collections::BTreeMap<::std::string::String, ::serde_json::Value> {
  let p = common::repo_root().join("snapp").join("r14n@0.1.0.json");
  let raw = ::std::fs::read_to_string(&p)
    .unwrap_or_else(|e| ::std::panic!("read {}: {e}", p.display()));
  let doc: ::serde_json::Value =
    ::serde_json::from_str(&raw).expect("framework bundle is not valid JSON");
  doc["catalogs"]
    .as_object()
    .unwrap_or_else(|| ::std::panic!("the framework bundle has no `catalogs` module: no typed catalog is emitted"))
    .iter()
    .map(|(stem, module)| (stem.clone(), module["ledger"][stem].clone()))
    .collect()
}

fn toml_catalog(domain: &str) -> ::toml::Value {
  let p = common::repo_root().join("catalog").join(::std::format!("{domain}.catalog.toml"));
  let raw = ::std::fs::read_to_string(&p)
    .unwrap_or_else(|e| ::std::panic!("read {}: {e}", p.display()));
  raw.parse::<::toml::Value>().expect("published catalog is not valid TOML")
}

/// A TOML scalar as the string the emitted JSON carries: a date reads as its ISO text on both sides.
fn toml_text(v: &::toml::Value) -> ::std::string::String {
  match v {
    ::toml::Value::String(s) => s.clone(),
    other => other.to_string(),
  }
}

/// Why: a domain declared twice, once as the TOML a reviewer reads and once as the typed source a build
/// consumes, is the drift this file exists to catch. Every shared control must agree on every field it
/// carries (kind, title, description, deprecation and successors), the domain header must agree, and
/// the only control on one side alone is one NAMED in `SNAPP_ONLY_CONTROLS`. Fails in both directions.
#[test]
fn every_typed_catalog_agrees_with_its_published_toml_except_the_named_snapp_only_controls() {
  let typed = typed_catalogs();
  ::std::assert!(typed.contains_key("data_retention"), "data_retention must be a typed catalog: {:?}", typed.keys());
  for (domain, ledger) in &typed {
    let published = toml_catalog(domain);
    ::std::assert_eq!(ledger["domain"]["name"].as_str(), ::std::option::Option::Some(domain.as_str()), "{domain}: the typed domain name must be the module's own name");
    ::std::assert_eq!(
      ledger["domain"]["description"].as_str(),
      published["domain"]["description"].as_str(),
      "{domain}: the domain description differs between the typed and the published catalog"
    );
    let typed_controls = ledger["control"].as_object().expect("typed catalog has no control table");
    let published_controls = published["control"].as_table().expect("published catalog has no control table");
    let only_typed: ::std::vec::Vec<&str> = typed_controls
      .keys()
      .map(|k| k.as_str())
      .filter(|k| !published_controls.contains_key(*k))
      .collect();
    let declared_only: ::std::vec::Vec<&str> = SNAPP_ONLY_CONTROLS
      .iter()
      .filter(|(d, _)| d == domain)
      .map(|(_, k)| *k)
      .collect();
    ::std::assert_eq!(only_typed, declared_only, "{domain}: the controls declared by the typed catalog alone must be exactly the named Snapp-only ones");
    let only_published: ::std::vec::Vec<&str> = published_controls
      .keys()
      .map(|k| k.as_str())
      .filter(|k| !typed_controls.contains_key(*k))
      .collect();
    ::std::assert!(only_published.is_empty(), "{domain}: the typed catalog is missing published controls {only_published:?}");
    for (key, row) in published_controls {
      let typed_row = &typed_controls[key];
      let typed_fields: ::std::collections::BTreeSet<&str> =
        typed_row.as_object().expect("typed control is not an object").keys().map(|k| k.as_str()).collect();
      let published_fields: ::std::collections::BTreeSet<&str> =
        row.as_table().expect("published control is not a table").keys().map(|k| k.as_str()).collect();
      ::std::assert_eq!(typed_fields, published_fields, "{domain}.{key}: the typed control carries different fields than the published one");
      for (field, published_value) in row.as_table().unwrap() {
        let typed_value = &typed_row[field.as_str()];
        match published_value {
          ::toml::Value::Array(items) => {
            let typed_items: ::std::vec::Vec<::std::string::String> = typed_value
              .as_array()
              .unwrap_or_else(|| ::std::panic!("{domain}.{key}.{field}: the typed value is not an array"))
              .iter()
              .map(|v| v.as_str().unwrap_or_default().to_string())
              .collect();
            let published_items: ::std::vec::Vec<::std::string::String> = items.iter().map(toml_text).collect();
            ::std::assert_eq!(typed_items, published_items, "{domain}.{key}.{field} differs (order matters)");
          }
          other => ::std::assert_eq!(typed_value.as_str(), ::std::option::Option::Some(toml_text(other).as_str()), "{domain}.{key}.{field} differs"),
        }
      }
    }
  }
}

/// Why: "Snapp row only, no TOML anywhere" is a ruling about a FILE, so it is pinned on the files: a
/// control named in `SNAPP_ONLY_CONTROLS` must be absent from every published catalog and present in
/// its typed one. This is the negative arm of the parity test above, without which an accidental TOML
/// copy would be an unnoticed second source of truth for a key the typed Snapp is meant to own alone.
#[test]
fn a_snapp_only_control_is_in_no_published_catalog() {
  let typed = typed_catalogs();
  for (domain, key) in SNAPP_ONLY_CONTROLS {
    ::std::assert!(typed[*domain]["control"][*key].is_object(), "{domain}.{key} is not declared by the typed catalog");
    for entry in ::std::fs::read_dir(common::repo_root().join("catalog")).expect("read catalog/") {
      let path = entry.expect("dir entry").path();
      if path.extension().and_then(|e| e.to_str()) != ::std::option::Option::Some("toml") {
        continue;
      }
      let raw = ::std::fs::read_to_string(&path).expect("read catalog file");
      ::std::assert!(!raw.contains(key), "{} names {key}, which is ruled Snapp-only", path.display());
    }
  }
}

/// Why: the hold key's words are Scott's, approved verbatim (r14n chain seq 444, 2026-12-28), and they carry
/// the two promises a gate needs: a hold outranks BOTH erasure on request and a lapsed retention bound, and
/// the control encodes no matter, party or duration. A paraphrase that dropped either would still compile
/// and would change what the control asserts. Pinned on the kind, the title and the two load-bearing clauses.
#[test]
fn the_legal_hold_control_keeps_its_approved_words() {
  let hold = &typed_catalogs()["data_retention"]["control"]["legal_hold_honored"];
  ::std::assert_eq!(hold["kind"].as_str(), ::std::option::Option::Some("obligation"));
  ::std::assert_eq!(hold["title"].as_str(), ::std::option::Option::Some("Legal hold honored"));
  let description = hold["description"].as_str().expect("the hold control has no description");
  for clause in [
    "neither erasure on request nor a lapsed retention bound deletes them",
    "the person asking is told a hold exists, never its reason",
    "lives in the enforcing layer's configuration",
    "encodes no matter, party or duration",
  ] {
    ::std::assert!(description.contains(clause), "the hold control's description lost the clause {clause:?}");
  }
}
