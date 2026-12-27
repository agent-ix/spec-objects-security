//! The scope a clause pack states (FR-065): each id of its source is a clause
//! of the pack or a stated omission.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use ix_trace_rs::trace;
use jsonschema::Validator;
use saphyr::{LoadableYamlNode, Yaml};
use serde_json::{Value, json};
use support::monitoring::validator;
use support::{quire, root, scratch};

const MODULE: &str = "spec_objects_security";

/// The clause set files the manifest declares, as `clauses/<name>.json`.
fn declared() -> Vec<String> {
    let manifest = fs::read_to_string(root().join(MODULE).join("manifest.yaml")).expect("manifest");
    let docs = Yaml::load_from_str(&manifest).expect("manifest YAML");
    docs[0]["clause_sets"]
        .as_sequence()
        .expect("clause_sets")
        .iter()
        .map(|entry| entry.as_str().expect("clause set path").to_owned())
        .collect()
}

fn pack(path: &str) -> Value {
    let text = fs::read_to_string(root().join(MODULE).join(path)).expect("clause set");
    serde_json::from_str(&text).expect("clause set JSON")
}

/// The ids of the source of a pack, from the test data file of the same name.
fn source_ids(path: &str) -> BTreeSet<String> {
    let name = Path::new(path)
        .file_stem()
        .expect("clause set file name")
        .to_string_lossy();
    let file = root().join(format!("tests/data/clause-source-ids/{name}.txt"));
    let text = fs::read_to_string(&file)
        .unwrap_or_else(|error| panic!("source ids {}: {error}", file.display()));
    let mut ids = BTreeSet::new();
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        assert!(ids.insert(line.to_owned()), "{path}: {line} listed twice");
    }
    ids
}

/// Every difference between a pack with its stated omissions and the ids of its
/// source. Empty when each id is accounted for once.
fn unaccounted(set: &Value, source: &BTreeSet<String>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut findings = Vec::new();
    let clauses = set["clauses"].as_array().expect("clauses");
    let held: BTreeSet<&str> = clauses
        .iter()
        .map(|clause| clause["id"].as_str().expect("clause id"))
        .collect();
    let omissions = set["scope"]["omissions"]
        .as_array()
        .map_or(&[][..], Vec::as_slice);
    let omitted = omissions.iter().flat_map(|omission| {
        omission["ids"]
            .as_array()
            .expect("omitted ids")
            .iter()
            .map(|id| id.as_str().expect("omitted id"))
    });
    for id in clauses
        .iter()
        .map(|clause| clause["id"].as_str().expect("clause id"))
        .chain(omitted)
    {
        if !seen.insert(id.to_owned()) {
            findings.push(format!("{id} is accounted for twice"));
        }
    }
    findings.extend(
        source
            .difference(&seen)
            .map(|id| format!("{id} is neither a clause nor omitted")),
    );
    findings.extend(
        seen.difference(source)
            .map(|id| format!("{id} is no id of the source")),
    );
    for holder in omissions
        .iter()
        .filter_map(|omission| omission["heldBy"].as_array())
        .flatten()
    {
        let holder = holder.as_str().expect("holding clause");
        if !held.contains(holder) {
            findings.push(format!("heldBy names {holder}, which is no clause"));
        }
    }
    findings
}

fn assert_accounted(path: &str) {
    let set = pack(path);
    let source = source_ids(path);
    let findings = unaccounted(&set, &source);
    assert!(findings.is_empty(), "{path}:\n{}", findings.join("\n"));
    assert_eq!(
        set["scope"]["comparison"]["sourceIds"],
        json!(source.len()),
        "{path}: sourceIds"
    );
}

#[trace("FR-065-AC-2", "FR-049-AC-1")]
#[test]
fn nerc_pack_accounts_for_every_id_of_its_source() {
    assert_accounted("clauses/nerc-cip-software-2026.json");
}

#[trace("FR-065-AC-2", "FR-071-AC-1")]
#[test]
fn nerc_access_pack_accounts_for_every_id_of_its_source() {
    assert_accounted("clauses/nerc-cip-access-logging-2026.json");
}

#[trace("FR-065-AC-1", "FR-065-AC-2")]
#[test]
fn nerc_recovery_pack_accounts_for_every_id_of_its_source() {
    assert_accounted("clauses/nerc-cip-recovery-6.json");
}

#[trace("FR-065-AC-2", "FR-040-AC-2")]
#[test]
fn cra_pack_accounts_for_every_id_of_its_source() {
    assert_accounted("clauses/eu-cra-2024-2847.json");
}

#[trace("FR-065-AC-2", "FR-043-AC-1")]
#[test]
fn nis2_pack_accounts_for_every_id_of_its_source() {
    assert_accounted("clauses/nis2-2024-2690.json");
}

#[trace("FR-065-AC-2")]
#[test]
fn sp800_53_pack_accounts_for_every_id_of_its_source() {
    assert_accounted("clauses/nist-sp800-53-5.2.0.json");
}

#[trace("FR-065-AC-2")]
#[test]
fn csf_pack_accounts_for_every_id_of_its_source() {
    assert_accounted("clauses/nist-csf-2.0.json");
}

#[trace("FR-065-AC-2")]
#[test]
fn ssdf_pack_accounts_for_every_id_of_its_source() {
    assert_accounted("clauses/nist-ssdf-1.1.json");
}

#[trace("FR-065-AC-2")]
#[test]
fn asvs_pack_accounts_for_every_id_of_its_source() {
    assert_accounted("clauses/owasp-asvs-5.0.0.json");
}

#[trace("FR-065-AC-2")]
#[test]
fn attestation_pack_accounts_for_every_id_of_its_source() {
    assert_accounted("clauses/cisa-ssd-attestation-1.0.json");
}

#[trace("FR-065-AC-2", "FR-069-AC-1")]
#[test]
fn cmmc_pack_accounts_for_every_id_of_its_source() {
    assert_accounted("clauses/dod-cmmc-level-2.json");
}

/// The tests above name ten packs. An eleventh needs its own test and list.
#[trace("FR-065-AC-2")]
#[test]
fn every_declared_pack_has_a_list_of_source_ids_and_a_silent_gap_is_found() {
    let declared = declared();
    assert_eq!(declared.len(), 10, "{declared:?}");
    for path in &declared {
        let source = source_ids(path);
        let mut set = pack(path);
        let clauses = set["clauses"].as_array_mut().expect("clauses");
        let removed = clauses.pop().expect("a clause");
        let removed = removed["id"].as_str().expect("clause id");
        assert!(
            unaccounted(&set, &source)
                .contains(&format!("{removed} is neither a clause nor omitted")),
            "{path}: {removed} removed without a finding"
        );
    }
}

fn scope_schema() -> Validator {
    validator("ClausePackScopeV1")
}

#[trace("FR-065-AC-1", "FR-065-AC-4")]
#[test]
fn every_declared_pack_states_a_valid_scope_and_no_independent_comparison() {
    let schema = scope_schema();
    for path in declared() {
        let scope = &pack(&path)["scope"];
        let errors: Vec<_> = schema
            .iter_errors(scope)
            .map(|error| format!("{}: {error}", error.instance_path()))
            .collect();
        assert!(errors.is_empty(), "{path}: {errors:?}");
        assert_eq!(
            scope["comparison"]["status"], "compared_by_maintainer",
            "{path}: README gives the packs as not independently verified"
        );
    }
}

/// The controls that hold the content of each withdrawn id of SP 800-53, from
/// the links of the OSCAL catalog. A family stands for its controls.
fn successors(clauses: &BTreeSet<String>) -> BTreeMap<String, BTreeSet<String>> {
    let file = root().join("tests/data/clause-source-successors/nist-sp800-53-5.2.0.txt");
    let text = fs::read_to_string(&file)
        .unwrap_or_else(|error| panic!("successors {}: {error}", file.display()));
    let mut successors = BTreeMap::new();
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let mut fields = line.split(' ');
        let withdrawn = fields.next().expect("withdrawn id").to_owned();
        let mut holders = BTreeSet::new();
        for target in fields {
            if target.contains('-') {
                holders.insert(target.to_owned());
            } else {
                let family = format!("{target}-");
                let controls = clauses
                    .iter()
                    .filter(|id| id.starts_with(&family) && !id.contains('('));
                holders.extend(controls.cloned());
            }
        }
        let earlier = successors.insert(withdrawn, holders);
        assert!(earlier.is_none(), "{line}: listed twice");
    }
    successors
}

#[trace("FR-065-AC-2")]
#[test]
fn withdrawn_controls_name_the_controls_that_hold_their_content() {
    let set = pack("clauses/nist-sp800-53-5.2.0.json");
    let strings = |list: &Value| -> BTreeSet<String> {
        let list = list.as_array().map_or(&[][..], Vec::as_slice);
        list.iter()
            .map(|id| id.as_str().expect("id").to_owned())
            .collect()
    };
    let clauses = set["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .map(|clause| clause["id"].as_str().expect("clause id").to_owned())
        .collect();
    let mut stated = BTreeMap::new();
    for omission in set["scope"]["omissions"].as_array().expect("omissions") {
        let holders = strings(&omission["heldBy"]);
        let reason = omission["reason"].as_str().expect("reason");
        assert_eq!(
            holders.is_empty(),
            reason.contains("names no replacement"),
            "{reason}"
        );
        for id in strings(&omission["ids"]) {
            stated.insert(id, holders.clone());
        }
    }
    let expected = successors(&clauses);
    assert_eq!(expected.len(), 182);
    assert_eq!(expected["SA-12"].len(), 12, "the controls of the family SR");
    assert_eq!(stated, expected);
}

fn title(set: &Value, id: &str) -> String {
    let clauses = set["clauses"].as_array().expect("clauses");
    let clause = clauses
        .iter()
        .find(|clause| clause["id"] == id)
        .unwrap_or_else(|| panic!("{id} is no clause"));
    clause["title"].as_str().expect("title").to_owned()
}

fn reason(set: &Value, id: &str) -> String {
    let omissions = set["scope"]["omissions"].as_array().expect("omissions");
    let omission = omissions
        .iter()
        .find(|omission| {
            let ids = omission["ids"].as_array().expect("omitted ids");
            ids.iter().any(|omitted| omitted == id)
        })
        .unwrap_or_else(|| panic!("{id} is not omitted"));
    omission["reason"].as_str().expect("reason").to_owned()
}

#[trace("FR-065-AC-6")]
#[test]
fn eu_packs_state_the_conditions_that_their_clauses_do_not_apply() {
    let cra = pack("clauses/eu-cra-2024-2847.json");
    let nis2 = pack("clauses/nis2-2024-2690.json");
    let selection = |set: &Value| {
        set["scope"]["selection"]
            .as_str()
            .expect("selection")
            .to_owned()
    };
    let mut missing = Vec::new();
    for (id, text, conditions) in [
        (
            "CRA selection",
            selection(&cra),
            &[
                "whether the Regulation applies to the product",
                "risk assessment decides which points of Annex I Part I(2) apply",
            ][..],
        ),
        (
            "CRA Article 4",
            reason(&cra, "Art4"),
            &[
                "visible sign",
                "limited test period",
                "does not cover safety components",
            ],
        ),
        (
            "CRA Article 11",
            reason(&cra, "Art11"),
            &["Regulation (EU) 2023/988", "binds a manufacturer"],
        ),
        (
            "CRA Article 13(11)",
            reason(&cra, "Art13(11)"),
            &["must clearly inform users"],
        ),
        (
            "CRA Article 17(2)",
            reason(&cra, "Art17"),
            &["may require the manufacturer to inform the public"],
        ),
        (
            "CRA Article 47",
            reason(&cra, "Art47"),
            &["requires the manufacturer to take corrective measures"],
        ),
        (
            "CRA Article 52",
            reason(&cra, "Art52"),
            &["Regulation (EU) 2019/1020", "cooperate"],
        ),
        (
            "CRA Article 56",
            reason(&cra, "Art56"),
            &["ENISA", "withdraw or recall"],
        ),
        (
            "CRA Article 23",
            reason(&cra, "Art23"),
            &["on request", "economic operators"],
        ),
        (
            "CRA Article 13(25)",
            reason(&cra, "Art13(25)"),
            &["may ask a manufacturer for its software bill of materials"],
        ),
        (
            "CRA Article 22",
            reason(&cra, "Art22"),
            &["for the part that the modification affects"],
        ),
        (
            "CRA Article 13(15)",
            title(&cra, "Art13(15)"),
            &["packaging", "document"],
        ),
        (
            "CRA Article 13(17)",
            title(&cra, "Art13(17)"),
            &["single point of contact"],
        ),
        ("CRA Article 13(21)", title(&cra, "Art13(21)"), &["process"]),
        (
            "CRA Article 13(22)",
            title(&cra, "Art13(22)"),
            &["On reasoned request"],
        ),
        (
            "CRA Article 14(5)",
            title(&cra, "Art14(5)"),
            &["either stated test"],
        ),
        (
            "CRA Article 28(2)",
            title(&cra, "Art28(2)"),
            &["form", "content"],
        ),
        (
            "CRA Article 28(3)",
            title(&cra, "Art28(3)"),
            &["One declaration", "naming"],
        ),
        (
            "CRA Article 31(1)",
            title(&cra, "Art31(1)"),
            &["at least Annex VII"],
        ),
        (
            "CRA Article 31(2)",
            title(&cra, "Art31(2)"),
            &["before market"],
        ),
        (
            "CRA Article 31(3)",
            title(&cra, "Art31(3)"),
            &["Article 12", "32(5a)", "other Union acts"],
        ),
        (
            "CRA Article 31(4)",
            title(&cra, "Art31(4)"),
            &["correspondence", "State language or"],
        ),
        (
            "CRA Article 32(1)",
            title(&cra, "Art32(1)"),
            &["allowed procedure"],
        ),
        ("CRA Article 32(4)", title(&cra, "Art32(4)"), &["else"]),
        ("CRA Annex V.7", title(&cra, "Annex-V.7"), &["procedure"]),
        (
            "CRA Annex VII.2(a)",
            title(&cra, "Annex-VII.2(a)"),
            &["development"],
        ),
        (
            "CRA Annex VII.2(b)",
            title(&cra, "Annex-VII.2(b)"),
            &["Vulnerability handling"],
        ),
        ("CRA Annex VII.5", title(&cra, "Annex-VII.5"), &["schemes"]),
        (
            "Regulation 2024/2690 Annex heading 2",
            title(&nis2, "2690.Annex.2"),
            &["compliance", "independent"],
        ),
        (
            "Regulation 2024/2690 Annex heading 4",
            title(&nis2, "2690.Annex.4"),
            &["redundancy"],
        ),
        (
            "Regulation 2024/2690 Annex heading 5",
            title(&nis2, "2690.Annex.5"),
            &["policy", "contract terms", "register", "direct suppliers"],
        ),
        (
            "Regulation 2024/2690 Annex heading 6",
            title(&nis2, "2690.Annex.6"),
            &["testing", "segmentation", "malicious"],
        ),
        (
            "Regulation 2024/2690 Annex heading 9",
            title(&nis2, "2690.Annex.9"),
            &["cryptography policy"],
        ),
        (
            "Regulation 2024/2690 Annex heading 10",
            title(&nis2, "2690.Annex.10"),
            &[
                "direct suppliers and service providers",
                "background",
                "disciplinary process",
            ],
        ),
        (
            "Regulation 2024/2690 Annex heading 12",
            title(&nis2, "2690.Annex.12"),
            &["removable media", "employment ends"],
        ),
        (
            "NIS2 selection",
            selection(&nis2),
            &[
                "through the national law",
                "only to the services in its Article 1",
            ],
        ),
        (
            "Regulation 2024/2690 Article 2",
            reason(&nis2, "2690.Art2"),
            &["binds only the providers in Article 1 of the Regulation"],
        ),
        (
            "NIS2 Article 23(7)",
            reason(&nis2, "23.7"),
            &["may require the entity to inform the public"],
        ),
    ] {
        for condition in conditions {
            if !text.contains(condition) {
                missing.push(format!("{id}: {condition}: {text}"));
            }
        }
    }
    // Articles 5 to 14 also hold criteria without a number, such as malicious access.
    for article in 5..=14 {
        let id = format!("2690.Art{article}");
        let text = title(&nis2, &id);
        if !text.contains("significance criteria") {
            missing.push(format!("{id}: significance criteria: {text}"));
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

/// `base` with the members of `change`; a null member is removed.
fn changed(base: &Value, change: &Value) -> Value {
    let mut out = base.clone();
    let members = out.as_object_mut().expect("object");
    for (name, value) in change.as_object().expect("change") {
        if value.is_null() {
            members.remove(name);
        } else {
            members.insert(name.clone(), value.clone());
        }
    }
    out
}

#[trace("FR-065-AC-3")]
#[test]
fn scope_schema_keeps_the_three_comparison_states_apart() {
    let schema = scope_schema();
    let not_compared = json!({"status": "not_compared", "reason": "No edition was at hand."});
    let by_maintainer = json!({
        "status": "compared_by_maintainer",
        "edition": "Example standard, edition 1",
        "method": "Clause ids only",
        "date": "2026-12-22",
        "comparedBy": "AI agent",
        "sourceIds": 2
    });
    let independently = changed(
        &by_maintainer,
        &json!({"status": "compared_independently", "record": "Example record 1"}),
    );
    let none_in_a_name = changed(&independently, &json!({"record": "Nonesuch archive 1"}));
    let omission = json!({"what": "Clause 2", "ids": ["2"], "reason": "Outside the selection."});
    let scope = |omission: &Value, comparison: &Value| {
        json!({
            "schema": "clause-pack-scope/v1",
            "selection": "Clause 1",
            "omissions": [omission],
            "comparison": comparison
        })
    };
    for comparison in [
        &not_compared,
        &by_maintainer,
        &independently,
        &none_in_a_name,
    ] {
        assert!(
            schema.is_valid(&scope(&omission, comparison)),
            "{comparison}"
        );
    }
    let mut refused = vec![
        changed(&not_compared, &json!({"edition": "Edition 1"})),
        changed(&not_compared, &json!({"date": "2026-12-22"})),
        changed(&not_compared, &json!({"sourceIds": 2})),
        changed(&not_compared, &json!({"reason": " "})),
        changed(&not_compared, &json!({"status": "compared"})),
        changed(&by_maintainer, &json!({"record": "Example record 1"})),
        changed(&by_maintainer, &json!({"comparedBy": " "})),
        changed(&by_maintainer, &json!({"date": "22 December 2026"})),
        changed(&by_maintainer, &json!({"sourceIds": 0})),
    ];
    for member in ["edition", "method", "date", "comparedBy", "sourceIds"] {
        refused.push(changed(&by_maintainer, &json!({ member: null })));
        refused.push(changed(&independently, &json!({ member: null })));
    }
    refused.push(changed(&independently, &json!({"record": null})));
    for record in ["", " ", "none", "None", " NONE. "] {
        refused.push(changed(&independently, &json!({ "record": record })));
    }
    for comparison in &refused {
        assert!(
            !schema.is_valid(&scope(&omission, comparison)),
            "{comparison}"
        );
    }
    for change in [
        json!({"ids": []}),
        json!({"ids": null}),
        json!({"reason": null}),
        json!({"reason": " "}),
        json!({"what": null}),
        json!({"heldBy": []}),
        json!({"note": "unknown member"}),
    ] {
        let omission = changed(&omission, &change);
        assert!(
            !schema.is_valid(&scope(&omission, &by_maintainer)),
            "{omission}"
        );
    }
    let valid = scope(&omission, &by_maintainer);
    for change in [
        json!({"schema": "clause-pack-scope/v2"}),
        json!({"selection": " "}),
        json!({"omissions": null}),
        json!({"comparison": null}),
        json!({"verified": true}),
    ] {
        assert!(!schema.is_valid(&changed(&valid, &change)), "{change}");
    }
}

/// Outcomes of every declared pack in a module that holds only the packs.
fn outcomes(name: &str, with_scope: bool) -> BTreeMap<String, Value> {
    let module = scratch(name);
    fs::create_dir_all(module.join("clauses")).expect("clauses directory");
    let mut listing = String::new();
    let mut keys = Vec::new();
    for path in declared() {
        let mut set = pack(&path);
        let scope = set.as_object_mut().expect("clause set").remove("scope");
        assert!(scope.is_some(), "{path} has no scope");
        if with_scope {
            set["scope"] = scope.expect("scope");
        }
        fs::write(module.join(&path), set.to_string()).expect("write clause set");
        listing.push_str(&format!("- {path}\n"));
        keys.push(
            ["authority", "id", "version"]
                .map(|key| set[key].as_str().expect("clause set key").to_owned()),
        );
    }
    fs::write(
        module.join("manifest.yaml"),
        format!(
            "manifest_version: 1.0.0\nname: scope-fixture\nversion: 0.0.1\nclause_sets:\n{listing}"
        ),
    )
    .expect("manifest");
    let out = keys
        .into_iter()
        .map(|[authority, id, version]| {
            let output = Command::new(quire())
                .args(["clauses", "evaluate", "--module"])
                .arg(&module)
                .args(["--authority", &authority, "--set", &id])
                .args(["--version", &version, "--json"])
                .output()
                .expect("evaluate clauses");
            assert!(
                output.status.success(),
                "{id}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            let report = serde_json::from_slice(&output.stdout).expect("binding report");
            (id, report)
        })
        .collect();
    fs::remove_dir_all(module).expect("remove scratch module");
    out
}

#[trace("FR-065-AC-5")]
#[test]
fn scope_leaves_the_clause_outcomes_unchanged() {
    let with = outcomes("scope-with", true);
    assert_eq!(with.len(), 10);
    assert_eq!(with, outcomes("scope-without", false));
}

/// The last release in the test data, and its clause titles by set key and id.
fn released_titles() -> (String, BTreeMap<String, BTreeMap<String, String>>) {
    let text = fs::read_to_string(root().join("tests/data/released-clause-titles.tsv"))
        .expect("released titles");
    let release = text
        .lines()
        .find_map(|line| line.strip_prefix("# Release: "))
        .expect("release of the titles")
        .to_owned();
    let mut sets: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<&str> = line.split('\t').collect();
        let [key, id, title] = fields[..] else {
            panic!("three columns: {line:?}");
        };
        let titles = sets.entry(key.to_owned()).or_default();
        let earlier = titles.insert(id.to_owned(), title.to_owned());
        assert!(earlier.is_none(), "{key} {id} listed twice");
    }
    (release, sets)
}

/// The clauses that the README lists as retitled after `release`, as `<set key> <id>`.
fn listed_corrections(readme: &str, release: &str) -> Vec<String> {
    let section = readme
        .split_once("\n### Clauses with a corrected title\n")
        .expect("README section on corrected titles")
        .1;
    let section = section.split("\n#").next().expect("section text");
    let mut listed = Vec::new();
    for line in section.lines().filter(|line| line.starts_with("| after ")) {
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        let [since, key, ids] = cells[..] else {
            panic!("three cells: {line}");
        };
        if since == format!("after {release}") {
            let key = key.trim_matches('`');
            listed.extend(
                ids.split(", ")
                    .map(|id| format!("{key} {}", id.trim_matches('`'))),
            );
        }
    }
    listed.sort();
    listed
}

/// The clauses whose title differs from the release under the same set version. A set
/// with a new version is not compared: facts recorded under the old one do not count.
fn corrected_titles(released: &BTreeMap<String, BTreeMap<String, String>>) -> Vec<String> {
    let mut corrected = Vec::new();
    for path in declared() {
        let set = pack(&path);
        let [authority, id, version] =
            ["authority", "id", "version"].map(|key| set[key].as_str().expect("clause set key"));
        let key = format!("{authority}/{id}@{version}");
        let Some(titles) = released.get(&key) else {
            continue;
        };
        for clause in set["clauses"].as_array().expect("clauses") {
            let id = clause["id"].as_str().expect("clause id");
            let title = clause["title"].as_str().unwrap_or_default();
            if titles.get(id).is_some_and(|before| before != title) {
                corrected.push(format!("{key} {id}"));
            }
        }
    }
    corrected.sort();
    corrected
}

#[trace("FR-065-AC-7")]
#[test]
fn readme_lists_exactly_the_clauses_with_a_corrected_title() {
    let (release, released) = released_titles();
    let readme = fs::read_to_string(root().join("README.md")).expect("README");
    let listed = listed_corrections(&readme, &release);
    let corrected = corrected_titles(&released);
    let missing: Vec<_> = corrected.iter().filter(|c| !listed.contains(c)).collect();
    let unchanged: Vec<_> = listed.iter().filter(|c| !corrected.contains(c)).collect();
    assert!(
        missing.is_empty() && unchanged.is_empty(),
        "not in the README: {missing:?}\nin the README without a changed title: {unchanged:?}"
    );
    assert_eq!(listed, corrected, "a clause is listed twice");
}
