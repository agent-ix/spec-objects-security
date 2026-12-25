//! What the shipped manifest and schemas must state and must not state.
//!
//! The expected values are those of the requirement texts. The files are read
//! when the tests run, so an edited file is seen without a new build.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::monitoring::{BASE, read_json, validator};
use support::shipped::{
    closure, each_schema, locators, manifest, models, object_type, object_types, parse_yaml,
    strings, uses,
};
use support::{module_args, quire, root, scratch};

/// The ten graded vocabularies of FR-006, with their members.
const VOCABULARIES: [(&str, &str); 10] = [
    ("Severity", "none low medium high critical unknown"),
    (
        "Likelihood",
        "rare unlikely possible likely almost_certain unknown",
    ),
    ("Impact", "negligible minor moderate major severe unknown"),
    (
        "StrideCategory",
        "spoofing tampering repudiation information_disclosure denial_of_service \
         elevation_of_privilege unknown",
    ),
    (
        "ControlEffectiveness",
        "not_assessed ineffective partially_effective effective",
    ),
    (
        "FindingStatus",
        "open in_remediation remediated risk_accepted false_positive unknown",
    ),
    (
        "ConfidentialityLevel",
        "public internal confidential restricted unknown",
    ),
    ("TrustLevel", "untrusted semi_trusted trusted unknown"),
    (
        "SecretLifecycle",
        "proposed active rotating revoked compromised unknown",
    ),
    ("MfaFactorKind", "knowledge possession inherence unknown"),
];

/// The seven members of `Safeguard` in FR-025.
const SAFEGUARDS: &str = "encrypt-in-transit encrypt-at-rest anonymize pseudonymize \
                          obtain-consent restrict-region validate-before-display";

fn core_dir() -> PathBuf {
    root().join("node_modules/@agent-ix/semantic-core/generated/json-schema")
}

/// The base of the semantic-core schemas at the version `package.json` pins.
fn core_base() -> String {
    let package = read_json(&root().join("package.json"));
    let version = package["devDependencies"]["@agent-ix/semantic-core"]
        .as_str()
        .expect("semantic-core version");
    format!("https://schemas.agent-ix.org/semantic-core/{version}/")
}

/// The model is a closed `enum` of exactly `members`: it takes each of them and
/// nothing else.
fn assert_vocabulary(models: &BTreeMap<String, Value>, name: &str, members: &str) {
    let schema = &models[name];
    let members: Vec<&str> = members.split_whitespace().collect();
    let found = strings(&schema["enum"]);
    assert_eq!(schema["type"], "string", "{name}");
    assert_eq!(found.len(), members.len(), "{name}: {found:?}");
    assert_eq!(
        found.iter().collect::<BTreeSet<_>>(),
        members.iter().collect::<BTreeSet<_>>(),
        "{name}"
    );
    let validator = validator(name);
    for member in members {
        assert!(validator.is_valid(&json!(member)), "{name}: {member}");
        for other in [
            json!(member.to_uppercase()),
            json!(format!("{member} ")),
            json!([member]),
        ] {
            assert!(!validator.is_valid(&other), "{name} takes {other}");
        }
    }
    for other in [json!(""), json!("invented"), json!(null), json!(0)] {
        assert!(!validator.is_valid(&other), "{name} takes {other}");
    }
}

/// The words of a property or model name in lower case, and each of them
/// without a final `s`.
fn words(name: &str) -> BTreeSet<String> {
    let mut words = vec![String::new()];
    for letter in name.chars() {
        if !letter.is_alphanumeric() || letter.is_uppercase() {
            words.push(String::new());
        }
        if letter.is_alphanumeric() {
            let word = words.last_mut().expect("one word");
            word.extend(letter.to_lowercase());
        }
    }
    let single: Vec<String> = words
        .iter()
        .filter_map(|word| word.strip_suffix('s').map(str::to_owned))
        .collect();
    words.into_iter().chain(single).collect()
}

/// The properties of `name`, and of the models it references, whose name or
/// type has one of the `forbidden` words.
fn named_or_typed(models: &BTreeMap<String, Value>, name: &str, forbidden: &[&str]) -> Vec<String> {
    let is_forbidden = |text: &str| {
        let words = words(text);
        forbidden.iter().any(|word| words.contains(*word))
    };
    let mut found = Vec::new();
    for name in closure(models, name) {
        each_schema(&models[&name], &mut |at, schema| {
            let properties = schema.get("properties").and_then(Value::as_object);
            let keys = properties.into_iter().flat_map(|it| it.keys());
            let target = schema.get("$ref").and_then(Value::as_str);
            let model = target
                .and_then(|target| target.rsplit('/').next())
                .map(|file| file.trim_end_matches(".json"));
            for text in keys.map(String::as_str).chain(model) {
                if is_forbidden(text) {
                    found.push(format!("{name}.json#{at}: {text}"));
                }
            }
        });
    }
    found
}

fn is_open(schema: &Value) -> bool {
    schema["type"] == "object"
        && schema.get("additionalProperties").is_none()
        && schema.get("unevaluatedProperties").is_none()
}

// ---------------------------------------------------------------------------
// The manifest

#[test]
#[trace("FR-001-AC-1")]
fn the_manifest_is_whole_against_its_own_declarations() {
    let manifest = manifest();
    let models = models();
    let mut names = BTreeSet::new();
    for entry in object_types(&manifest) {
        let name = entry["name"].as_str().expect("an object type has a name");
        assert!(!name.trim().is_empty());
        assert!(names.insert(name), "{name} is declared twice");
        let data = entry["data_schema"]["schema"]
            .as_str()
            .unwrap_or_else(|| panic!("{name} declares no data_schema"));
        for file in [Some(data), entry["frontmatter_schema_ref"].as_str()]
            .into_iter()
            .flatten()
        {
            let model = file
                .strip_prefix("schemas/")
                .and_then(|file| file.strip_suffix(".json"));
            assert!(
                model.is_some_and(|model| models.contains_key(model)),
                "{name}: no {file}"
            );
        }
    }
    let exports = strings(&manifest["semantic"]["exports"]);
    assert_eq!(names, exports.into_iter().collect(), "exports");
    let lexicon = manifest["lexicon"].as_object().expect("lexicon");
    assert!(!lexicon.is_empty());
    for (term, entry) in lexicon {
        let keys: Vec<_> = entry.as_object().expect("a definition").keys().collect();
        assert_eq!(keys, ["definition"], "{term}");
        let definition = entry["definition"].as_str().unwrap_or_default();
        assert!(
            definition.split_whitespace().count() > 1,
            "{term} has no whole definition: {definition:?}"
        );
    }
    let covered = |list: &str, key: &str, check: &str, from: &str| {
        let rules = manifest["traceability"][list].as_array().expect("rules");
        rules
            .iter()
            .any(|rule| rule["check"] == check && (rule[key] == from || rule[key] == json!([from])))
    };
    assert!(
        covered(
            "flow_rules",
            "subject",
            "threat-without-treatment",
            "threat"
        ),
        "threat coverage is not declared"
    );
    assert!(
        covered("required_relations", "from", "untreated-risk", "risk"),
        "risk coverage is not declared"
    );
}

/// The frontmatter and the `##` sections of a skeleton, outside its fences.
fn skeleton_parts(text: &str) -> (Value, Vec<(String, String)>) {
    let rest = text.strip_prefix("---\n").expect("frontmatter");
    let (frontmatter, body) = rest.split_once("\n---\n").expect("end of frontmatter");
    let mut sections: Vec<(String, String)> = Vec::new();
    let mut fenced = false;
    for line in body.lines() {
        fenced ^= line.starts_with("```");
        if let Some(heading) = line.strip_prefix("## ").filter(|_| !fenced) {
            sections.push((heading.trim().to_owned(), String::new()));
        } else if let Some((_, content)) = sections.last_mut() {
            content.push_str(line);
        }
    }
    (parse_yaml(frontmatter), sections)
}

fn skeleton(name: &str) -> String {
    let path = root().join(format!("spec_objects_security/skeletons/{name}.md"));
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
#[trace("FR-001-AC-1")]
fn each_skeleton_carries_what_its_manifest_entry_declares_and_no_other_section() {
    let manifest = manifest();
    for entry in object_types(&manifest) {
        let name = entry["name"].as_str().expect("name");
        let text = skeleton(name);
        let (frontmatter, sections) = skeleton_parts(&text);
        assert!(
            frontmatter["type"] == name || frontmatter["object"] == name,
            "{name}: {} / {}",
            frontmatter["type"],
            frontmatter["object"]
        );
        let mut declared = BTreeSet::new();
        for (key, locator) in locators(entry) {
            let required = locator["required"].as_bool().expect("required");
            if locator["from"] == "frontmatter_field" {
                let value = strings(&locator["path"])
                    .iter()
                    .fold(&frontmatter, |value, step| &value[*step]);
                assert!(!required || !value.is_null(), "{name}: no {key}");
            } else {
                let heading = locator["after_heading"].as_str().expect("after_heading");
                declared.insert(heading);
                assert!(
                    !required || sections.iter().any(|(it, _)| it == heading),
                    "{name}: no section {heading}"
                );
            }
        }
        for (heading, content) in &sections {
            assert!(
                declared.contains(heading.as_str()),
                "{name}: the manifest declares no section {heading}"
            );
            assert!(!content.trim().is_empty(), "{name}: {heading} is empty");
        }
        let upper = text.to_uppercase();
        for placeholder in ["TODO", "TBD", "FIXME", "LOREM IPSUM"] {
            assert!(!upper.contains(placeholder), "{name}: {placeholder}");
        }
    }
}

/// `text` without one top-level frontmatter key.
fn without_key(text: &str, key: &str) -> String {
    let start = format!("{key}:");
    let mut dropping = false;
    let mut fences = 0;
    text.split_inclusive('\n')
        .filter(|line| {
            let fence = *line == "---\n";
            fences += usize::from(fence);
            if fences > 1 {
                return true;
            }
            // An indented line, a list item and a comment belong to the key above.
            if fence || !line.starts_with([' ', '-', '#']) {
                dropping = line.starts_with(&start);
            }
            !dropping
        })
        .collect()
}

/// `text` without one `##` section.
fn without_section(text: &str, heading: &str) -> String {
    let mut dropping = false;
    text.split_inclusive('\n')
        .filter(|line| {
            if let Some(found) = line.strip_prefix("## ") {
                dropping = found.trim() == heading;
            }
            !dropping
        })
        .collect()
}

#[test]
#[trace("FR-001-AC-1")]
fn a_skeleton_without_one_required_part_is_refused() {
    let manifest = manifest();
    let dir = scratch("mutated-skeletons");
    let mut accepted = Vec::new();
    for entry in object_types(&manifest) {
        let name = entry["name"].as_str().expect("name");
        let text = skeleton(name);
        // One part per type, and not a key that every type has.
        let (key, locator) = locators(entry)
            .iter()
            .rfind(|(key, locator)| {
                locator["required"] == true && !["id", "type"].contains(&key.as_str())
            })
            .unwrap_or_else(|| panic!("{name} requires nothing of its own"));
        let changed = match locator["after_heading"].as_str() {
            Some(heading) => without_section(&text, heading),
            None => without_key(&text, strings(&locator["path"])[0]),
        };
        assert_ne!(changed, text, "{name}: {key} was not removed");
        let path = dir.join(format!("{name}.md"));
        fs::write(&path, changed).expect("write skeleton");
        let output = Command::new(quire())
            .arg("validate")
            .args(module_args())
            .arg(&path)
            .output()
            .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()));
        if output.status.success() {
            accepted.push(format!("{name} without {key}"));
        }
    }
    fs::remove_dir_all(dir).expect("remove skeletons");
    assert!(accepted.is_empty(), "accepted: {accepted:?}");
}

#[test]
#[trace("FR-012-AC-1")]
fn a_vulnerability_affects_three_kinds_and_a_soup_record_declares_no_link() {
    let manifest = manifest();
    let affects = &object_type(&manifest, "vulnerability")["allowed_links"]["affects"];
    assert_eq!(affects, &json!(["asset", "attack_surface", "soup_record"]));
    let soup = object_type(&manifest, "soup_record");
    assert!(soup.get("allowed_links").is_none());
}

#[test]
#[trace("FR-007-AC-1")]
fn a_control_mitigates_five_kinds() {
    let manifest = manifest();
    let mitigates = &object_type(&manifest, "control")["allowed_links"]["mitigates"];
    assert_eq!(
        mitigates,
        &json!(["threat", "risk", "vulnerability", "hazard", "failure_mode"])
    );
}

#[test]
#[trace("FR-009-AC-1", "FR-032-AC-7")]
fn the_soup_record_and_the_anomaly_are_exported_with_their_schemas() {
    let manifest = manifest();
    let models = models();
    let exports = strings(&manifest["semantic"]["exports"]);
    for (name, model) in [("soup_record", "SoupRecord"), ("anomaly", "AnomalyRecord")] {
        assert!(exports.contains(&name), "{name}");
        assert_eq!(
            object_type(&manifest, name)["data_schema"]["schema"],
            format!("schemas/{model}.json")
        );
        assert!(models.contains_key(model), "{model}");
        skeleton(name);
    }
}

#[test]
#[trace("FR-029-AC-3")]
fn the_option_type_of_a_control_is_an_optional_frontmatter_key() {
    assert_eq!(
        locators(object_type(&manifest(), "control"))["option_type"],
        json!({ "from": "frontmatter_field", "path": ["option_type"], "required": false })
    );
}

#[test]
#[trace("FR-014-AC-6", "FR-014-AC-7")]
fn control_mappings_and_effectiveness_are_optional_sections() {
    let manifest = manifest();
    assert!(strings(&manifest["semantic"]["mappings"]).contains(&"record-sections"));
    let locators = locators(object_type(&manifest, "control"));
    for key in ["mappings", "effectiveness"] {
        assert_eq!(locators[key]["required"], false, "{key}");
    }
}

/// Whether `value` holds the text `wanted` as a key or as a string.
fn mentions(value: &Value, wanted: &str) -> bool {
    match value {
        Value::String(text) => text == wanted,
        Value::Array(items) => items.iter().any(|item| mentions(item, wanted)),
        Value::Object(entries) => entries
            .iter()
            .any(|(key, value)| key == wanted || mentions(value, wanted)),
        _ => false,
    }
}

#[test]
#[trace("FR-029-AC-4")]
fn no_rule_and_no_relation_reads_the_option_type() {
    let manifest = manifest();
    let trace = &manifest["traceability"];
    assert!(mentions(trace, "safeguards"), "the search finds a field");
    assert!(!mentions(trace, "option_type"));
    assert!(!mentions(&manifest["edge_types"], "option_type"));
    for entry in object_types(&manifest) {
        let links = &entry["allowed_links"];
        assert!(!mentions(links, "option_type"), "{}", entry["name"]);
    }
}

// ---------------------------------------------------------------------------
// The schemas

#[test]
#[trace("FR-002-AC-2")]
fn each_schema_declares_the_dialect_and_the_id_of_its_file() {
    let dialect = "https://json-schema.org/draft/2020-12/schema";
    let base = "https://schemas.agent-ix.org/agent-ix/spec-objects-security/";
    for (name, schema) in models() {
        assert_eq!(schema["$schema"], dialect, "{name}");
        assert_eq!(schema["$id"], format!("{base}{name}.json"));
    }
}

#[test]
#[trace("FR-002-AC-3")]
fn each_reference_resolves_to_a_sibling_or_to_semantic_core() {
    let models = models();
    let core = core_base();
    let mut seen = BTreeSet::new();
    for (name, schema) in &models {
        each_schema(schema, &mut |at, schema| {
            let Some(target) = schema.get("$ref") else {
                return;
            };
            let target = target.as_str().expect("$ref");
            let resolved = if let Some(file) = target.strip_prefix(BASE) {
                seen.insert("sibling");
                file.strip_suffix(".json")
                    .is_some_and(|model| models.contains_key(model))
            } else if let Some(file) = target.strip_prefix(&core) {
                seen.insert("semantic-core");
                !file.contains('/') && core_dir().join(file).is_file()
            } else {
                false
            };
            assert!(resolved, "{name}.json#{at}: {target}");
        });
    }
    assert_eq!(seen.len(), 2, "both kinds of reference occur: {seen:?}");
}

#[test]
#[trace("FR-004-AC-13", "FR-004-CON-1")]
fn the_grammar_comes_from_semantic_core_and_is_not_declared_again() {
    let models = models();
    let core = core_base();
    let mut kernel = 0;
    for entry in fs::read_dir(core_dir()).expect("semantic-core; run `make install`") {
        let path = entry.expect("entry").path();
        let name = path.file_stem().expect("stem").to_string_lossy();
        assert!(!models.contains_key(&*name), "{name} is declared again");
        kernel += 1;
    }
    assert!(kernel > 0, "semantic-core has no model");
    let grammar = [
        ("clauses", "ClauseRef"),
        ("fields", "FieldDecl"),
        ("operations", "OperationDecl"),
        ("relations", "RelationDecl"),
    ];
    let mut used = BTreeSet::new();
    for (name, schema) in &models {
        for (key, model) in grammar {
            let member = &schema["properties"][key];
            if member.is_null() {
                continue;
            }
            // An audit question names clauses of standards (FR-073), not the
            // clause grammar of a declaration record.
            let item = if (name.as_str(), key) == ("AuditQuestionV1", "clauses") {
                json!({ "$ref": format!("{BASE}ControlMapping.json") })
            } else {
                json!({ "$ref": format!("{core}{model}.json") })
            };
            assert_eq!(member["type"], "array", "{name}: {key}");
            assert_eq!(member["items"], item, "{name}: {key}");
            if item["$ref"]
                .as_str()
                .is_some_and(|it| it.starts_with(&core))
            {
                used.insert(key);
            }
        }
    }
    assert_eq!(used.len(), grammar.len(), "each grammar item is used");
}

#[test]
#[trace("FR-006-AC-1", "FR-006-AC-6")]
fn the_ten_vocabularies_are_closed_and_state_what_nobody_assessed() {
    let models = models();
    for (name, members) in VOCABULARIES {
        assert_vocabulary(&models, name, members);
        let found = strings(&models[name]["enum"]);
        match name {
            "ControlEffectiveness" => assert_eq!(found[0], "not_assessed"),
            "TrustLevel" => assert_eq!(found[0], "untrusted"),
            _ => assert!(found.contains(&"unknown"), "{name}"),
        }
    }
}

/// The other half of FR-026-AC-7, the extracted record, is tested in
/// `records.rs`.
#[test]
#[trace(
    "FR-006-AC-3",
    "FR-010-AC-4",
    "FR-022-AC-8",
    "FR-026-AC-7",
    "NFR-004-M-1",
    "NFR-005-M-1"
)]
fn no_schema_supplies_a_default() {
    let models = models();
    // This model has a property of that name. It is not the keyword.
    assert!(models["DefaultedField"]["properties"]["default"].is_object());
    for name in models.keys() {
        assert_eq!(uses(&models, name, "default"), [""; 0]);
    }
}

#[test]
fn a_keyword_of_a_schema_is_told_from_a_property_of_the_same_name() {
    let schema = json!({
        "type": "object",
        "properties": { "default": { "type": "string" }, "a": { "items": { "default": 1 } } },
    });
    let models = BTreeMap::from([("Model".to_owned(), schema)]);
    assert_eq!(
        uses(&models, "Model", "default"),
        ["Model.json#/properties/a/items"]
    );
}

#[test]
#[trace("FR-006-CON-2")]
fn the_refusal_of_a_default_is_an_item_rule_of_each_declaration() {
    let defaulted = json!({ "not": { "$ref": format!("{BASE}DefaultedField.json") } });
    let mut places = [
        ("fields", "/properties/fields/items", 0),
        (
            "operations",
            "/properties/operations/items/properties/params/items",
            0,
        ),
    ];
    for (name, schema) in models() {
        for (key, pointer, count) in &mut places {
            if schema["properties"].get(*key).is_none() {
                continue;
            }
            let rules = schema["allOf"].as_array().expect("allOf");
            let refusals = rules
                .iter()
                .filter(|rule| rule.pointer(pointer) == Some(&defaulted))
                .count();
            assert_eq!(refusals, 1, "{name}: {key}");
            *count += 1;
        }
    }
    // The source states each of them as such a rule.
    let source = fs::read_to_string(root().join("typespec/main.tsp")).expect("source");
    let source: String = source.split_whitespace().collect();
    for (list, (key, _, count)) in ["fields", "params"].iter().zip(places) {
        let rule = format!("{list}:#{{items:#{{not:#{{`$ref`:\"DefaultedField.json\"}}}}}}");
        assert!(count > 0, "no schema has {key}");
        assert_eq!(source.matches(&rule).count(), count, "{rule}");
    }
}

#[test]
#[trace("FR-010-CON-1")]
fn the_support_status_is_closed_and_has_an_unassessed_member() {
    let members = "supported community_supported unsupported unknown";
    assert_vocabulary(&models(), "SoupSupportStatus", members);
}

#[test]
#[trace("FR-015-AC-3")]
fn a_control_mapping_has_a_set_and_a_clause_only() {
    let models = models();
    let properties = models["ControlMapping"]["properties"].as_object();
    let names: Vec<_> = properties.expect("properties").keys().collect();
    assert_eq!(names, ["clause", "set"]);
}

#[test]
#[trace("FR-024-AC-8")]
fn the_trust_level_is_required_in_an_open_frontmatter_schema() {
    let models = models();
    let schema = &models["TrustBoundaryFrontmatter"];
    assert!(is_open(schema));
    assert_eq!(schema["required"], json!(["trust_level"]));
    assert_eq!(
        schema["properties"]["trust_level"]["enum"],
        models["TrustLevel"]["enum"]
    );
    assert_eq!(
        object_type(&manifest(), "trust_boundary")["frontmatter_schema_ref"],
        "schemas/TrustBoundaryFrontmatter.json"
    );
}

#[test]
#[trace("FR-025-AC-8")]
fn a_control_states_one_or_more_of_seven_safeguards_once() {
    let models = models();
    assert_vocabulary(&models, "Safeguard", SAFEGUARDS);
    for model in ["Control", "ControlFrontmatter"] {
        let safeguards = &models[model]["properties"]["safeguards"];
        assert!(safeguards.is_object(), "{model}");
        assert!(safeguards.get("default").is_none(), "{model}");
    }
    let frontmatter = validator("ControlFrontmatter");
    assert!(frontmatter.is_valid(&json!({ "title": "no safeguard" })));
    let takes = |value: &Value| frontmatter.is_valid(&json!({ "safeguards": value }));
    let all: Vec<&str> = SAFEGUARDS.split_whitespace().collect();
    assert!(takes(&json!(["encrypt-in-transit"])));
    assert!(takes(&json!(all)));
    for refused in [
        json!(["shield"]),
        json!(["remove-from-sink"]),
        json!(["obtain-processor-agreement"]),
        json!([]),
        json!(["anonymize", "anonymize"]),
        json!("anonymize"),
    ] {
        assert!(!takes(&refused), "{refused}");
    }
}

/// The members a frontmatter schema allows for `field`, itself or per item.
fn allowed<'a>(schema: &'a Value, field: &str) -> Option<Vec<&'a str>> {
    let property = &schema["properties"][field];
    [&property["enum"], &property["items"]["enum"]]
        .into_iter()
        .find(|members| members.is_array())
        .map(strings)
}

/// `[place, archetype, field, value]` of each value that a flow rule reads or
/// a remediation writes. A condition with an empty path reads the subject.
fn rule_values(manifest: &Value) -> Vec<[&str; 4]> {
    let mut found = Vec::new();
    let trace = &manifest["traceability"];
    for rule in trace["flow_rules"].as_array().expect("flow_rules") {
        let place = rule["name"].as_str().expect("name");
        let conditions = ["match", "unless_any"]
            .iter()
            .filter_map(|part| rule[part].as_array())
            .flatten();
        for condition in conditions.filter(|condition| condition["any_of"].is_array()) {
            let field = condition["field"].as_str().expect("field");
            let paths = condition["any_path"]
                .as_array()
                .map_or_else(|| vec![&condition["path"]], |paths| paths.iter().collect());
            for path in paths {
                let last = path.as_array().expect("path").last();
                for kind in strings(last.map_or(&rule["subject"], |step| &step["to"])) {
                    for value in strings(&condition["any_of"]) {
                        found.push([place, kind, field, value]);
                    }
                }
            }
        }
    }
    for remediation in trace["remediations"].as_array().expect("remediations") {
        let adds = &remediation["adds"];
        if adds.is_object() {
            found.push(
                [
                    &remediation["name"],
                    &adds["from"],
                    &adds["field"],
                    &adds["value"],
                ]
                .map(|part| part.as_str().expect("a remediation names its parts")),
            );
        }
    }
    found
}

#[test]
#[trace("FR-025-AC-11")]
fn each_value_a_flow_rule_or_a_remediation_names_is_a_member_of_its_field() {
    let models = models();
    let manifest = manifest();
    for (kind, model, field, member) in [
        ("control", "ControlFrontmatter", "safeguards", "Safeguard"),
        (
            "data_classification",
            "DataClassificationFrontmatter",
            "regulated_categories",
            "RegulatedDataCategory",
        ),
    ] {
        let schema = &models[model];
        let list = &schema["properties"][field];
        assert!(is_open(schema), "{model}");
        assert_eq!(list["type"], "array", "{model}");
        assert_eq!(list["items"]["enum"], models[member]["enum"], "{model}");
        assert_eq!(
            object_type(&manifest, kind)["frontmatter_schema_ref"],
            format!("schemas/{model}.json")
        );
    }

    let mut checked = BTreeSet::new();
    for [place, kind, field, value] in rule_values(&manifest) {
        // Another module declares the sink.
        if kind == "data_sink" {
            continue;
        }
        // A control's `status` is free text: the rule reads one word of it.
        if (kind, field) == ("control", "status") {
            continue;
        }
        let file = object_type(&manifest, kind)["frontmatter_schema_ref"]
            .as_str()
            .unwrap_or_else(|| panic!("{place}: {kind} has no frontmatter schema"));
        let model = file
            .trim_start_matches("schemas/")
            .trim_end_matches(".json");
        let members = allowed(&models[model], field)
            .unwrap_or_else(|| panic!("{place}: {model} has no members for {field}"));
        assert!(members.contains(&value), "{place}: {kind}.{field} {value}");
        checked.insert(format!("{kind}.{field}"));
    }
    let expected = [
        "control.safeguards",
        "data_classification.regulated_categories",
        "risk.decision",
        "trust_boundary.trust_level",
    ];
    assert_eq!(checked, expected.map(str::to_owned).into());
}

#[test]
#[trace("FR-026-AC-10")]
fn a_threat_model_is_exported_and_is_never_empty() {
    let manifest = manifest();
    assert!(strings(&manifest["semantic"]["exports"]).contains(&"threat_model"));
    assert_eq!(uses(&models(), "ThreatModel", "default"), [""; 0]);
    assert!(!validator("ThreatModel").is_valid(&json!({})));
    let output = Command::new(quire())
        .arg("validate")
        .args(module_args())
        .arg(root().join("spec_objects_security/skeletons/threat_model.md"))
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()));
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
#[trace("FR-029-AC-1")]
fn a_control_may_state_one_of_three_option_types() {
    let models = models();
    assert_vocabulary(
        &models,
        "ControlOptionType",
        "design protective information",
    );
    assert_eq!(
        models["Control"]["properties"]["option_type"],
        json!({ "$ref": format!("{BASE}ControlOptionType.json") })
    );
    assert_eq!(
        models["ControlFrontmatter"]["properties"]["option_type"],
        json!({ "type": "string", "enum": models["ControlOptionType"]["enum"] })
    );
    for model in ["Control", "ControlFrontmatter"] {
        each_schema(&models[model], &mut |at, schema| {
            let required = schema.get("required").map(strings).unwrap_or_default();
            assert!(!required.contains(&"option_type"), "{model}#{at}");
        });
    }
}

// ---------------------------------------------------------------------------
// No score, no rating and no value that nobody wrote

#[test]
#[trace("NFR-001-AC-1", "NFR-001-M-1")]
fn a_soup_record_has_no_place_for_a_score() {
    let models = models();
    let score = ["score", "rating", "class", "tier", "level"];
    assert_eq!(named_or_typed(&models, "SoupRecord", &score), [""; 0]);
    // The search finds such a property where there is one.
    assert!(!named_or_typed(&models, "TrustBoundaryFrontmatter", &score).is_empty());
    let reached = closure(&models, "SoupRecord");
    for graded in ["Severity", "Likelihood", "Impact"] {
        assert!(!reached.contains(graded), "SoupRecord uses {graded}");
        for name in &reached {
            each_schema(&models[name], &mut |at, schema| {
                let repeated = schema.get("enum") == Some(&models[graded]["enum"]);
                assert!(!repeated, "{name}.json#{at} repeats {graded}");
            });
        }
    }
}

#[test]
#[trace("NFR-003-AC-1", "NFR-003-M-1")]
fn a_mapping_and_an_exclusion_have_no_place_for_a_status() {
    let models = models();
    let computed = [
        "coverage",
        "compliance",
        "score",
        "percentage",
        "rating",
        "status",
    ];
    for model in ["ControlMapping", "ScopeExclusion"] {
        assert_eq!(named_or_typed(&models, model, &computed), [""; 0]);
    }
    assert!(!named_or_typed(&models, "SoupRecord", &computed).is_empty());
}

/// Whether a locator refuses a value or supplies one, beyond where it reads.
fn constrains(locator: &Value) -> bool {
    let reads = ["after_heading", "from", "language", "path", "required"];
    let mut keys = locator.as_object().expect("locator").keys();
    keys.any(|key| !reads.contains(&key.as_str()))
}

#[test]
#[trace("NFR-004-AC-1")]
fn categories_and_level_have_one_authored_source_each() {
    let manifest = manifest();
    let locators = locators(object_type(&manifest, "data_classification"));
    assert_eq!(
        locators["regulatedCategories"],
        json!({ "from": "frontmatter_field", "path": ["regulated_categories"], "required": false })
    );
    assert_eq!(
        locators["properties"],
        json!({ "from": "section_body", "after_heading": "Properties", "required": false })
    );
    for (key, locator) in locators {
        assert!(!constrains(locator), "{key}");
        assert!(!["level", "regulated_categories"].contains(&key.as_str()));
        assert!(!mentions(&locator["path"], "level"), "{key}");
        assert!(
            key == "regulatedCategories" || !mentions(&locator["path"], "regulated_categories"),
            "{key}"
        );
        assert!(
            key == "properties" || locator["after_heading"] != "Properties",
            "{key}"
        );
    }
    assert_eq!(uses(&models(), "DataClassification", "default"), [""; 0]);
}

#[test]
#[trace("NFR-005-AC-1")]
fn no_judgment_of_a_person_has_a_default_or_an_asserted_value() {
    let models = models();
    for model in ["ThreatModel", "Threat", "Risk"] {
        assert_eq!(uses(&models, model, "default"), [""; 0]);
    }
    let judgments = [
        "method",
        "reviewed_by",
        "decision",
        "decided_by",
        "likelihood",
        "impact",
    ];
    let manifest = manifest();
    let mut seen = BTreeSet::new();
    for entry in object_types(&manifest) {
        // The decision about an excluded clause is another field (FR-016).
        if entry["name"] == "scope_exclusion" {
            continue;
        }
        for (key, locator) in locators(entry) {
            if judgments.contains(&key.as_str()) {
                seen.insert(key.as_str());
                assert!(!constrains(locator), "{}: {key}", entry["name"]);
            }
        }
    }
    assert_eq!(seen.len(), judgments.len(), "each is read: {seen:?}");
}
