//! The values that a document may and may not state, as the requirements name
//! them. Each case is one edit of a valid document of the corpus. All cases of
//! a document go into one copy of the corpus, each under its own id, so that
//! Quire reads the corpus once for them.

mod support;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{
    copy_tree, corpus_findings, extract_semantic, fixtures, members, module_args, quire, root,
    scratch, validate,
};

/// A document of the valid corpus.
fn valid(document: &str) -> String {
    let path = fixtures().join("valid/security/spec").join(document);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// `text` with the only occurrence of `from` replaced.
fn replace(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from:?} in {text}");
    text.replacen(from, to, 1)
}

/// `text` with more lines at the end of its frontmatter.
fn add(text: &str, lines: &str) -> String {
    let (head, body) = text.split_once("\n---\n").expect("frontmatter");
    format!("{head}\n{lines}\n---\n{body}")
}

/// `text` without one top-level frontmatter key and its nested lines.
fn drop_key(text: &str, key: &str) -> String {
    let (head, body) = text.split_once("\n---\n").expect("frontmatter");
    let mut dropping = false;
    let mut found = 0;
    let kept: Vec<&str> = head
        .lines()
        .filter(|line| {
            if !line.starts_with([' ', '-', '#']) || *line == "---" {
                dropping = line.split_once(':').is_some_and(|(name, _)| name == key);
                found += usize::from(dropping);
            }
            !dropping
        })
        .collect();
    assert_eq!(found, 1, "one key {key}");
    format!("{}\n---\n{body}", kept.join("\n"))
}

/// `text` without one `##` section.
fn drop_section(text: &str, heading: &str) -> String {
    let start = format!("\n## {heading}\n");
    let (head, rest) = text
        .split_once(&start)
        .unwrap_or_else(|| panic!("no section {heading}"));
    let tail = rest.find("\n## ").map_or("", |at| &rest[at..]);
    format!("{head}\n{tail}")
}

/// `text` with another body for one `##` section.
fn set_section(text: &str, heading: &str, body: &str) -> String {
    let start = format!("\n## {heading}\n");
    let (head, rest) = text
        .split_once(&start)
        .unwrap_or_else(|| panic!("no section {heading}"));
    let tail = rest.find("\n## ").map_or("", |at| &rest[at..]);
    format!("{head}{start}\n{body}\n{tail}")
}

/// One edit of a document, and the texts that its findings must contain. A case
/// with no such text is a document that Quire accepts.
type Case<'a> = (&'a str, String, &'a [&'a str]);

/// A case in the corpus, and what Quire said about it.
struct Document {
    label: String,
    path: String,
    findings: Vec<String>,
}

/// A corpus that holds the cases of one document.
struct Corpus {
    root: PathBuf,
    documents: Vec<Document>,
}

impl Corpus {
    /// Validate the cases, and check the findings of each and of nothing else.
    fn check(source: &str, cases: &[Case]) -> Self {
        let original = valid(source);
        let id = original
            .lines()
            .find_map(|line| line.strip_prefix("id: "))
            .expect("an id");
        let stem = source.strip_suffix(".md").expect("a Markdown document");
        let root = scratch(&format!("values-{}", stem.replace('/', "-")));
        copy_tree(&fixtures().join("valid"), &root);
        let mut documents = Vec::new();
        for (number, (label, text, _)) in cases.iter().enumerate() {
            let document = format!("security/spec/{stem}-case{number}.md");
            let text = text.replace(id, &format!("{id}-CASE{number}"));
            fs::write(root.join(&document), text).expect("write a case");
            documents.push(Document {
                label: (*label).to_string(),
                path: document,
                findings: Vec::new(),
            });
        }
        let mut findings = corpus_findings(&validate(&root).lines, &root);
        // A copy declares the same type names as the document it was copied from.
        findings.retain(|line| !line.contains("semantic.ambiguous-type"));
        for ((label, _, expected), document) in cases.iter().zip(&mut documents) {
            let path = root.join(&document.path).display().to_string();
            let (own, others) = findings.into_iter().partition(|line| line.contains(&path));
            findings = others;
            let own: Vec<String> = own;
            assert_eq!(
                own.is_empty(),
                expected.is_empty(),
                "{source}, {label}: {own:#?}"
            );
            for part in *expected {
                assert!(
                    own.iter().any(|line| line.contains(part)),
                    "{source}, {label}: no {part:?} in {own:#?}"
                );
            }
            document.findings = own;
        }
        assert!(findings.is_empty(), "{source}: {findings:#?}");
        Self { root, documents }
    }

    fn document(&self, label: &str) -> &Document {
        let found = self
            .documents
            .iter()
            .find(|document| document.label == label);
        found.unwrap_or_else(|| panic!("no case {label}"))
    }

    fn semantic(&self, label: &str) -> Value {
        extract_semantic(&self.root, &self.document(label).path)
    }

    /// The record of an accepted case.
    fn record(&self, label: &str) -> Value {
        let semantic = self.semantic(label);
        assert_eq!(semantic["diagnostics"], json!([]), "{label}: {semantic}");
        semantic["record"].clone()
    }

    /// The diagnostics of a case that `quire extract --semantic` refuses, as
    /// `(kind, message)` pairs. It fails when a record is printed.
    fn refused(&self, label: &str) -> Vec<(String, String)> {
        let path = self.root.join(&self.document(label).path);
        let mut command = Command::new(quire());
        command
            .args(["--diagnostics-format", "json", "extract"])
            .arg(path)
            .arg("--semantic")
            .args(module_args());
        for (repo, dir) in members() {
            command
                .arg("--repo")
                .arg(format!("{repo}={}", self.root.join(dir).display()));
        }
        let output = command.output().expect("run quire extract");
        let printed = String::from_utf8_lossy(&output.stdout);
        let said = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(3), "{label}: {said}");
        assert_eq!(printed, "", "{label}: no record of a refused document");
        said.lines()
            .map(|line| {
                let value: Value = serde_json::from_str(line).expect("a JSON diagnostic");
                let text = |key: &str| value[key].as_str().expect("a string").to_string();
                (text("kind"), text("message"))
            })
            .collect()
    }
}

/// Whether one diagnostic has this kind and holds this text.
fn has(diagnostics: &[(String, String)], kind: &str, part: &str) -> bool {
    diagnostics
        .iter()
        .any(|(found, message)| found == kind && message.contains(part))
}

/// The number, counted from 1, of the only line of `text` that is `line`.
fn line_of(text: &str, line: &str) -> usize {
    let mut found = text.lines().enumerate().filter(|(_, held)| *held == line);
    let (at, _) = found.next().unwrap_or_else(|| panic!("no line {line:?}"));
    assert!(found.next().is_none(), "two lines {line:?}");
    at + 1
}

impl Drop for Corpus {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn without(record: &Value, key: &str) -> Value {
    let mut record = record.clone();
    let removed = record.as_object_mut().expect("a record").remove(key);
    assert!(removed.is_some(), "no {key}");
    record
}

#[test]
#[trace("FR-005-AC-10", "FR-054-AC-2", "FR-054-AC-4")]
fn an_authorization_policy_states_seven_keys_two_paths_and_a_purpose() {
    let good = valid("authorization_policy.md");
    let policy = "policy_file: policies/example.cedar\n";
    let schema = "schema_file: schemas/example.cedarschema\n";
    let corpus = Corpus::check(
        "authorization_policy.md",
        &[
            ("complete", good.clone(), &[]),
            ("no id", drop_key(&good, "id"), &["\"id\" is a required"]),
            (
                "no title",
                drop_key(&good, "title"),
                &["\"title\" is a required"],
            ),
            (
                "no type",
                drop_key(&good, "type"),
                &["\"type\" is a required"],
            ),
            (
                "no object",
                drop_key(&good, "object"),
                &["\"object\" is a required"],
            ),
            (
                "no policy language",
                drop_key(&good, "policy_language"),
                &["\"policy_language\" is a required"],
            ),
            (
                "no policy file",
                drop_key(&good, "policy_file"),
                &["\"policy_file\" is a required"],
            ),
            (
                "no schema file",
                drop_key(&good, "schema_file"),
                &["\"schema_file\" is a required"],
            ),
            (
                "no purpose",
                drop_section(&good, "Purpose"),
                &["required 'purpose' (section_body(Purpose)) is missing"],
            ),
            (
                "blank purpose",
                set_section(&good, "Purpose", ""),
                &["required 'purpose' (section_body(Purpose)) is empty"],
            ),
            (
                "purpose of spaces",
                set_section(&good, "Purpose", "   \t"),
                &["required 'purpose' (section_body(Purpose)) is empty"],
            ),
            (
                "a JSON schema file",
                replace(
                    &good,
                    schema,
                    "schema_file: schemas/example.cedarschema.json\n",
                ),
                &[],
            ),
            (
                "a list of policy files",
                replace(&good, policy, "policy_file: [policies/example.cedar]\n"),
                &["is not of type \"string\" (at policy_file)"],
            ),
            (
                "a list of schema files",
                replace(
                    &good,
                    schema,
                    "schema_file: [schemas/example.cedarschema]\n",
                ),
                &["is not of type \"string\" (at schema_file)"],
            ),
            (
                "an empty policy file",
                replace(&good, policy, "policy_file: \"\"\n"),
                &["(at policy_file)"],
            ),
            (
                "an empty schema file",
                replace(&good, schema, "schema_file: \"\"\n"),
                &["(at schema_file)"],
            ),
            (
                "another policy suffix",
                replace(&good, policy, "policy_file: policies/example.txt\n"),
                &["does not match", "(at policy_file)"],
            ),
            (
                "another schema suffix",
                replace(&good, schema, "schema_file: schemas/example.json\n"),
                &["does not match", "(at schema_file)"],
            ),
        ],
    );
    let record = corpus.record("complete");
    assert_eq!(record["policy_language"], "cedar");
    assert_eq!(record["policy_file"], "policies/example.cedar");
    assert_eq!(record["schema_file"], "schemas/example.cedarschema");
    assert!(!record.to_string().contains("POLICY_SOURCE_ONLY"));
}

#[test]
#[trace("FR-054-AC-15", "FR-054-AC-16")]
fn a_planned_authorization_policy_names_no_policy_file() {
    let good = valid("authorization_policy.md");
    let policy = "policy_file: policies/example.cedar\n";
    let bindings = {
        let start = good.find("question_trace_bindings:").expect("bindings");
        let end = good.find("relationships:").expect("relationships");
        good[start..end].to_string()
    };
    let planned = replace(
        &replace(&good, policy, "policy_state: planned\n"),
        &bindings,
        "",
    );
    let entities = {
        let start = good.find("cedar_entities:").expect("entities");
        let end = good.find("question_trace_bindings:").expect("bindings");
        good[start..end].to_string()
    };
    let bare = replace(&drop_key(&planned, "schema_file"), &entities, "");
    let corpus = Corpus::check(
        "authorization_policy.md",
        &[
            ("planned with a schema", planned.clone(), &[]),
            ("planned", bare.clone(), &[]),
            (
                "neither planned nor written",
                drop_key(&bare, "policy_state"),
                &[
                    "\"policy_file\" is a required",
                    "\"schema_file\" is a required",
                ],
            ),
            (
                "planned with a policy file",
                replace(
                    &planned,
                    "policy_state: planned\n",
                    &format!("policy_state: planned\n{policy}"),
                ),
                &["(at policy_file)"],
            ),
            (
                "planned with bindings",
                replace(
                    &planned,
                    "relationships:",
                    &format!("{bindings}relationships:"),
                ),
                &["(at question_trace_bindings)"],
            ),
            (
                "another state",
                replace(&good, policy, &format!("policy_state: draft\n{policy}")),
                &["(at policy_state)"],
            ),
        ],
    );
    let with_schema = corpus.record("planned with a schema");
    assert_eq!(with_schema["schema_file"], "schemas/example.cedarschema");
    assert!(with_schema["cedar_entities"].is_object(), "{with_schema}");
    let record = corpus.record("planned");
    assert_eq!(record["policy_state"], "planned");
    assert!(record.get("policy_file").is_none(), "{record}");
}

#[test]
#[trace("FR-027-AC-6")]
fn a_risk_is_decided_by_a_person_or_not_decided() {
    let good = valid("risks/RISK-ACCEPTED.md");
    let by = "decided_by: \"C. Person\"";
    let undecided = replace(&good, "decision: accepted", "decision: undecided");
    Corpus::check(
        "risks/RISK-ACCEPTED.md",
        &[
            ("accepted by a person", good.clone(), &[]),
            (
                "accepted by nobody",
                drop_key(&good, "decided_by"),
                &["decided_by"],
            ),
            (
                "accepted by an empty name",
                replace(&good, by, "decided_by: \"\""),
                &["decided_by"],
            ),
            ("no decision", drop_key(&good, "decision"), &["decision"]),
            (
                "undecided",
                drop_key(&undecided, "decided_by"),
                // FR-027: a risk that nobody decided needs a treatment.
                &["[untreated-risk]"],
            ),
            ("undecided by a person", undecided.clone(), &["decided_by"]),
            (
                "maybe",
                replace(&good, "decision: accepted", "decision: maybe"),
                &["\"maybe\""],
            ),
        ],
    );
}

#[test]
#[trace("FR-028-AC-3")]
fn a_controller_states_what_a_processor_does_not() {
    let good = valid("processing_activity.md");
    Corpus::check(
        "processing_activity.md",
        &[
            ("complete", good.clone(), &[]),
            (
                "no retention",
                drop_key(&good, "retention"),
                &["\"retention\" is a required"],
            ),
            (
                "no purposes",
                drop_key(&good, "purposes"),
                &["\"purposes\" is a required"],
            ),
            (
                "no data subjects",
                drop_key(&good, "data_subject_categories"),
                &["\"data_subject_categories\" is a required"],
            ),
        ],
    );
    let good = valid("model/PA-002.md");
    let list = "controller:\n  - \"Example Services Ltd; privacy@example.invalid\"";
    Corpus::check(
        "model/PA-002.md",
        &[
            ("complete", good.clone(), &[]),
            (
                "no processor",
                drop_key(&good, "processor"),
                &["\"processor\" is a required"],
            ),
            (
                "no controller in the list",
                replace(&good, list, "controller: []"),
                &["(at controller)"],
            ),
        ],
    );
}

#[test]
#[trace(
    "FR-026-AC-1",
    "FR-026-AC-2",
    "FR-026-AC-3",
    "FR-026-AC-4",
    "FR-026-AC-6"
)]
fn a_threat_model_states_its_method_its_reviewer_and_its_limits() {
    let models = support::shipped::models();
    assert_eq!(
        models["ThreatModelMethod"]["enum"],
        json!(["stride_per_element", "stride_per_interaction"])
    );
    let good = replace(
        &valid("threat_model.md"),
        "method: stride_per_interaction",
        "method: stride_per_element",
    );
    let by = "reviewed_by: \"A. Person\"";
    let scopes = "  - target: CONN-001\n    type: scopes\n  - target: part_api\n    type: scopes\n  - target: BOUND-001\n    type: scopes\n";
    let sink = format!("{scopes}  - target: SINK-LLM-COVERED\n    type: scopes\n");
    Corpus::check(
        "threat_model.md",
        &[
            ("complete", good.clone(), &[]),
            ("four kinds in scope", replace(&good, scopes, &sink), &[]),
            (
                "nothing in scope",
                replace(&good, scopes, ""),
                &["[threat-model-scopes-nothing]"],
            ),
            (
                "another method",
                replace(&good, "method: stride_per_element", "method: guesswork"),
                &["at method: \"guesswork\""],
            ),
            (
                "no reviewer",
                drop_key(&good, "reviewed_by"),
                &["reviewed_by"],
            ),
            (
                "an empty reviewer",
                replace(&good, by, "reviewed_by: \"\""),
                &["reviewed_by"],
            ),
            (
                "no assumptions",
                drop_section(&good, "Assumptions"),
                &["(section_body(Assumptions)) is missing"],
            ),
            (
                "nothing out of scope",
                set_section(&good, "Out of scope", ""),
                &["(section_body(Out of scope)) is empty"],
            ),
        ],
    );
}

#[test]
#[trace("FR-032-AC-1", "FR-032-AC-2", "FR-032-AC-3", "FR-032-AC-4")]
fn a_vulnerability_document_states_its_lifecycle_or_leaves_it_out() {
    let good = valid("threats/VULN-LIFECYCLE.md");
    let lifecycle = [
        "status",
        "disposition",
        "disposition_by",
        "discovered_at",
        "disclosed_at",
        "fixed_at",
    ];
    let bare = lifecycle
        .iter()
        .fold(good.clone(), |text, key| drop_key(&text, key));
    let set = |key: &str, value: &str| add(&drop_key(&good, key), &format!("{key}: {value}"));
    let corpus = Corpus::check(
        "threats/VULN-LIFECYCLE.md",
        &[
            ("complete", good.clone(), &[]),
            ("bare", bare, &[]),
            (
                "an accepted status",
                set("status", "risk_accepted"),
                &["status"],
            ),
            (
                "disposed by nobody",
                drop_key(&good, "disposition_by"),
                &["disposition_by"],
            ),
            (
                "disposed by a blank",
                set("disposition_by", "\" \""),
                &["disposition_by"],
            ),
            (
                "a blank disposition",
                set("disposition", "\" \""),
                &["disposition"],
            ),
            (
                "no such day",
                set("fixed_at", "\"2027-02-29\""),
                &["fixed_at"],
            ),
            (
                "another form",
                set("discovered_at", "\"24 Nov 2026\""),
                &["discovered_at"],
            ),
            (
                "a time",
                set("disclosed_at", "\"2026-11-24T00:00:00Z\""),
                &["disclosed_at"],
            ),
        ],
    );
    let (complete, bare) = (corpus.record("complete"), corpus.record("bare"));
    for key in lifecycle {
        assert!(complete.get(key).is_some(), "{key}");
        assert!(bare.get(key).is_none(), "{key}: {bare}");
    }
    assert_eq!(complete["severity"], "low");
    let rest = lifecycle
        .iter()
        .fold(complete, |record, key| without(&record, key));
    assert_eq!(rest, bare, "nothing else changes");
}

#[test]
#[trace("FR-014-AC-3", "FR-014-AC-4", "FR-014-AC-5", "FR-015-AC-2")]
fn a_control_maps_two_columns_and_states_a_known_effectiveness() {
    let good = valid("control.md");
    let template = root().join("spec_objects_security/templates/control.md");
    let template = fs::read_to_string(template).expect("the shipped template");
    let effective = replace(&good, "`not_assessed`\n", "`effective`\n");
    let row = "| example.invalid/std@1 | EX-2 |";
    let third = {
        let text = replace(
            &good,
            "| Set | Clause |\n|---|---|",
            "| Set | Clause | Title |\n|---|---|---|",
        );
        let text = replace(&text, "| EX-1 |", "| EX-1 | THIRD_COLUMN_ONE |");
        replace(&text, "| EX-2 |", "| EX-2 | THIRD_COLUMN_TWO |")
    };
    let header = line_of(&third, "| Set | Clause | Title |");
    let corpus = Corpus::check(
        "control.md",
        &[
            // Strict validation does not check its `ocl` clause fences.
            (
                "template",
                template.clone(),
                &["semantic.clause-language-unchecked"],
            ),
            ("not assessed", good.clone(), &[]),
            ("effective", effective.clone(), &[]),
            (
                "neither section",
                drop_section(&drop_section(&good, "Mappings"), "Effectiveness"),
                &[],
            ),
            (
                "a set with no authority",
                replace(&effective, row, "| std@1 | EX-2 |"),
                &["semantic.record-invalid", "mappings"],
            ),
            (
                "an unknown effectiveness",
                replace(&good, "`not_assessed`\n", "`bogus`\n"),
                &["semantic.record-invalid", "at effectiveness: \"bogus\""],
            ),
            (
                "a third column",
                third,
                &["semantic.invalid-model-cell", "`Title`"],
            ),
        ],
    );
    let section = template
        .split("\n## ")
        .find(|text| text.starts_with("Mappings\n"));
    let lines: Vec<&str> = section
        .expect("a Mappings section")
        .lines()
        .skip(1)
        .filter(|line| !line.is_empty())
        .collect();
    assert_eq!(lines[0], "| Set | Clause |");
    assert!(lines.iter().all(|line| line.starts_with('|')), "{lines:?}");
    assert_eq!(
        corpus.semantic("template")["record"]["effectiveness"],
        "not_assessed"
    );
    assert_eq!(
        corpus.record("not assessed")["effectiveness"],
        "not_assessed"
    );
    let record = corpus.record("effective");
    assert_eq!(record["effectiveness"], "effective");
    assert_eq!(record["mappings"].as_array().map(Vec::len), Some(2));
    let bare = corpus.record("neither section");
    for key in ["mappings", "effectiveness"] {
        assert!(bare.get(key).is_none(), "{key}: {bare}");
    }
    let code = "semantic.invalid-model-cell";
    let unmatched = "header `Title` matches no property of the record key";
    let found = &corpus.document("a third column").findings;
    let at = format!("line {header}: {code}");
    assert!(
        found.iter().any(|line| !line.starts_with("warning: ")
            && line.contains(&at)
            && line.contains(unmatched)
            && line.ends_with("[semantic]")),
        "{found:#?}"
    );
    let diagnostics = corpus.refused("a third column");
    let at = format!("at line {header}: {unmatched}");
    assert!(has(&diagnostics, code, &at), "{diagnostics:#?}");
    let said = format!("{found:?}{diagnostics:?}");
    assert!(!said.contains("THIRD_COLUMN"), "{said}");
}

#[test]
#[trace("FR-024-AC-7")]
fn a_trust_level_comes_from_the_frontmatter_and_not_from_the_properties_row() {
    let good = valid("trust_boundary.md");
    let row = "| trust_level | String |";
    let without_key = drop_key(&good, "trust_level");
    let (_, body) = good.split_once("\n---\n").expect("frontmatter");
    assert!(without_key.contains(row) && body.contains(row));
    let corpus = Corpus::check(
        "trust_boundary.md",
        &[
            ("as shipped", good.clone(), &[]),
            (
                "no trust level key",
                without_key,
                &["\"trust_level\" is a required property"],
            ),
            ("no frontmatter", body.to_string(), &["[no-frontmatter]"]),
        ],
    );
    assert_eq!(corpus.record("as shipped")["trust_level"], "untrusted");
    let diagnostics = corpus.refused("no trust level key");
    let missing = "required DSL key 'trust_level' (locator: frontmatter_field(trust_level))";
    assert!(has(&diagnostics, "QuireError", missing), "{diagnostics:#?}");
    let diagnostics = corpus.refused("no frontmatter");
    let missing = "missing required 'type'";
    assert!(has(&diagnostics, "QuireError", missing), "{diagnostics:#?}");
    // A bundle only warns of a file with no frontmatter. `quire validate` of
    // the file itself fails.
    let status = Command::new(quire())
        .arg("validate")
        .arg(corpus.root.join(&corpus.document("no frontmatter").path))
        .args(module_args())
        .status()
        .expect("run quire validate");
    assert_eq!(status.code(), Some(3));
}

#[test]
#[trace("FR-023-AC-8", "FR-023-AC-9", "FR-023-AC-10")]
fn regulated_categories_come_from_the_frontmatter_only() {
    let good = valid("data_classification.md");
    let health = replace(
        &good,
        "regulated_categories: [health, personal]",
        "regulated_categories: [health]",
    );
    let section = "\n## Regulated Categories\n\n- financial\n\n## Properties\n";
    let both = replace(&health, "\n## Properties\n", section);
    let only = drop_key(&both, "regulated_categories");
    let code = "semantic.feature-not-extractable";
    let corpus = Corpus::check(
        "data_classification.md",
        &[
            ("as shipped", good.clone(), &[]),
            ("section and key", both, &[code]),
            ("section only", only, &[code]),
        ],
    );
    assert_eq!(
        corpus.record("as shipped")["regulatedCategories"],
        json!(["health", "personal"])
    );
    let warned = &corpus.document("section and key").findings;
    assert!(
        warned.iter().all(|line| line.starts_with("warning: ")),
        "{warned:#?}"
    );
    let refused = &corpus.document("section only").findings;
    let from = "record key `regulatedCategories` is read from frontmatter, not from a section";
    assert!(
        refused.iter().any(|line| !line.starts_with("warning: ")
            && line.contains(code)
            && line.contains(from)),
        "{refused:#?}"
    );
    let diagnostics = corpus.refused("section only");
    assert!(has(&diagnostics, code, from), "{diagnostics:#?}");
    let semantic = corpus.semantic("section and key");
    assert_eq!(
        semantic["record"]["regulatedCategories"],
        json!(["health"]),
        "{semantic}"
    );
}

#[test]
#[trace(
    "FR-009-AC-4",
    "FR-009-AC-5",
    "FR-009-AC-6",
    "FR-009-AC-7",
    "FR-010-AC-1",
    "FR-010-AC-2",
    "FR-010-AC-3",
    "FR-011-AC-1",
    "FR-011-AC-3",
    "FR-011-AC-5",
    "FR-012-AC-4"
)]
fn a_soup_document_states_facts_and_no_judgment() {
    let good = valid("soup/SOUP-010.md");
    let fact = "license_fact_ref: ix://example-org/security-kb/SOUP-012";
    let findings = "finding_refs:\n  - ix://example-org/security-kb/FIND-001";
    let until = |value: &str| {
        replace(
            &good,
            "end_of_support: 2027-06-30",
            &format!("end_of_support: {value}"),
        )
    };
    let status = |value: &str| {
        replace(
            &good,
            "support_status: community_supported",
            &format!("support_status: {value}"),
        )
    };
    let disposition = |value: &str| {
        let bare = drop_key(&good, "disposition_clause");
        add(&bare, &format!("disposition_clause: {value}"))
    };
    let bare = drop_key(&good, "known_anomalies");
    let mut cases: Vec<Case> = vec![
        ("complete", good.clone(), &[]),
        ("no supplier", drop_key(&good, "supplier"), &[]),
        ("a license", add(&good, "license: MIT"), &[]),
        ("a license fact", add(&good, fact), &[]),
        (
            "a license twice",
            add(&good, &format!("license: MIT\n{fact}")),
            &["license_fact_ref"],
        ),
        (
            "references",
            add(&good, &format!("{findings}\n{fact}")),
            &[],
        ),
        (
            "text of a finding",
            add(&good, "finding_text: \"A finding.\""),
            &["finding_text"],
        ),
        ("support unknown", status("unknown"), &[]),
        ("support invented", status("abandoned"), &["support_status"]),
        ("no known anomaly", add(&bare, "known_anomalies: []"), &[]),
        ("anomalies not stated", bare, &[]),
        ("end unknown", until("unknown"), &[]),
        ("end soon", until("soon"), &["end_of_support"]),
        ("end empty", until("\"\""), &["end_of_support"]),
        ("no disposition", drop_key(&good, "disposition_clause"), &[]),
        (
            "an empty disposition",
            disposition("\"\""),
            &["disposition_clause"],
        ),
        (
            "a blank disposition",
            disposition("\"  \""),
            &["disposition_clause"],
        ),
        ("another component", replace(&good, "@2.3.1", "@2.3.2"), &[]),
    ];
    let forbidden = [
        ("digest", "digest: \"sha256:0000\""),
        ("decision", "decision: accepted"),
        ("rationale", "rationale: \"A reason.\""),
        ("approvalRef", "approvalRef: APPROVAL-001"),
        ("attestation", "attestation: {by: \"A. Person\"}"),
        ("approver", "approver: \"A. Person\""),
        ("expires", "expires: 2027-01-01"),
        ("severity", "severity: high"),
        ("cve_id", "cve_id: CVE-2026-12345"),
        ("advisories", "advisories: [CVE-2026-12345]"),
    ];
    let names: Vec<[&str; 1]> = forbidden.iter().map(|(key, _)| [*key]).collect();
    for ((key, line), name) in forbidden.iter().zip(&names) {
        cases.push((key, add(&good, line), name));
    }
    let corpus = Corpus::check("soup/SOUP-010.md", &cases);

    let complete = corpus.record("complete");
    assert_eq!(complete["supplier"], "unknown");
    assert_eq!(corpus.record("no supplier"), without(&complete, "supplier"));
    assert_eq!(
        corpus.record("no disposition"),
        without(&complete, "disposition_clause")
    );
    assert_eq!(
        corpus.record("no known anomaly")["known_anomalies"],
        json!([])
    );
    assert_eq!(
        corpus.record("anomalies not stated"),
        without(&complete, "known_anomalies")
    );
}

#[test]
#[trace("FR-010-AC-7")]
fn an_anomaly_of_a_component_states_one_of_four_origins_or_none() {
    let good = valid("soup/SOUP-010.md");
    let statement = "  - statement: \"Rejects inputs over 16 MiB without an error code.\"\n";
    let of = |origin: &str| {
        replace(
            &good,
            statement,
            &format!("{statement}    origin: {origin}\n"),
        )
    };
    let origins = ["internal-test", "field", "complaint", "soup-advisory"];
    let mut cases: Vec<Case> = vec![
        ("no origin", good.clone(), &[]),
        ("another origin", of("rumour"), &["origin"]),
    ];
    for origin in origins {
        cases.push((origin, of(origin), &[]));
    }
    let corpus = Corpus::check("soup/SOUP-010.md", &cases);
    for origin in origins {
        assert_eq!(
            corpus.record(origin)["known_anomalies"][0]["origin"],
            origin
        );
    }
    let anomaly = corpus.record("no origin")["known_anomalies"][0].clone();
    assert!(anomaly["statement"].is_string(), "{anomaly}");
    assert!(anomaly.get("origin").is_none(), "{anomaly}");
}

#[test]
#[trace("FR-022-AC-1", "FR-022-AC-3", "FR-022-AC-5")]
fn a_vex_statement_names_its_reason_its_assessor_and_its_date() {
    let good = valid("soup/SOUP-013.md");
    let bare = drop_key(&good, "vex_statements");
    let statement = |lines: &str| {
        add(
            &bare,
            &format!("vex_statements:\n  - advisory: CVE-2026-1\n{lines}"),
        )
    };
    let of = |reason: &str| {
        statement(&format!(
            "    status: not_affected\n{reason}    assessed_by: Ada Example\n    assessed_at: \"2026-11-25\""
        ))
    };
    let assessed = |lines: &str| statement(&format!("    status: fixed\n{lines}"));
    let by = "    assessed_by: Ada Example\n";
    let at = "    assessed_at: \"2026-11-25\"";
    let mut cases: Vec<Case> = vec![
        ("absent", bare.clone(), &[]),
        ("empty", add(&bare, "vex_statements: []"), &[]),
        ("no reason", of(""), &["justification"]),
        (
            "another reason",
            of("    justification: not_important\n"),
            &["justification"],
        ),
        ("assessed", assessed(&format!("{by}{at}")), &[]),
        ("no assessor", assessed(at), &["assessed_by"]),
        (
            "a blank assessor",
            assessed(&format!("    assessed_by: \" \"\n{at}")),
            &["assessed_by"],
        ),
        ("no date", assessed(by.trim_end()), &["assessed_at"]),
        (
            "a malformed date",
            assessed(&format!("{by}    assessed_at: \"25/11/2026\"")),
            &["assessed_at"],
        ),
        (
            "an impossible date",
            assessed(&format!("{by}    assessed_at: \"2026-02-30\"")),
            &["assessed_at"],
        ),
    ];
    for reason in [
        "component_not_present",
        "vulnerable_code_not_present",
        "vulnerable_code_not_in_execute_path",
        "vulnerable_code_cannot_be_controlled_by_adversary",
        "inline_mitigations_already_exist",
    ] {
        cases.push((reason, of(&format!("    justification: {reason}\n")), &[]));
    }
    let corpus = Corpus::check("soup/SOUP-013.md", &cases);
    assert!(corpus.record("absent").get("vex_statements").is_none());
    assert_eq!(corpus.record("empty")["vex_statements"], json!([]));
}

const PLAN_SECTIONS: [&str; 6] = [
    "Scope",
    "Intake and Acknowledgement",
    "Assessment",
    "Coordination and Disclosure",
    "Corrective Action and Release",
    "Communication",
];

/// The record that Quire extracts from one document alone, if it gives one.
fn extract_alone(name: &str, text: &str) -> Option<Value> {
    let dir = scratch(name);
    let path = dir.join("VMP-001.md");
    fs::write(&path, text).expect("write the plan");
    let output = Command::new(quire())
        .args(["--diagnostics-format", "json", "extract"])
        .arg(&path)
        .args(module_args())
        .output()
        .expect("run quire extract");
    let _ = fs::remove_dir_all(dir);
    output
        .status
        .success()
        .then(|| serde_json::from_slice(&output.stdout).expect("JSON"))
}

/// Each section that is not there gives one finding, and nothing else does.
#[test]
#[trace("FR-031-AC-1", "FR-031-AC-2", "FR-031-AC-3", "FR-031-AC-6")]
fn a_plan_has_six_sections_and_each_missing_one_is_a_finding() {
    let good = valid("VMP-001.md");
    let bare = PLAN_SECTIONS
        .iter()
        .fold(good.clone(), |text, name| drop_section(&text, name));
    let missing: Vec<String> = PLAN_SECTIONS
        .iter()
        .map(|name| format!("(section_body({name})) is missing"))
        .collect();
    let every: Vec<&str> = missing.iter().map(String::as_str).collect();
    let mut cases: Vec<Case> = vec![("complete", good.clone(), &[]), ("none", bare, &every)];
    let single: Vec<[&str; 1]> = every.iter().map(|text| [*text]).collect();
    for (name, expected) in PLAN_SECTIONS.iter().zip(&single) {
        cases.push((name, drop_section(&good, name), expected));
    }
    let corpus = Corpus::check("VMP-001.md", &cases);
    let manifest = support::shipped::manifest();
    let artifacts = manifest["artifact_types"].as_array().expect("artifacts");
    let plan = artifacts
        .iter()
        .find(|artifact| artifact["name"] == "vulnerability_management_plan")
        .expect("the plan is an artifact type");
    let sections: Vec<&str> = support::shipped::locators(plan)
        .values()
        .filter(|locator| locator["from"] == "section_body" && locator["required"] == true)
        .filter_map(|locator| locator["after_heading"].as_str())
        .collect();
    assert_eq!(sections.len(), PLAN_SECTIONS.len());
    assert!(PLAN_SECTIONS.iter().all(|name| sections.contains(name)));

    let findings = |label: &str| corpus.document(label).findings.len();
    assert_eq!(findings("none"), PLAN_SECTIONS.len());

    let key = |name: &str| name.to_lowercase().replace(' ', "_");
    let complete = extract_alone("plan-complete", &good).expect("a record of the plan");
    let record = &complete["extraction"]["records"][0];
    for name in PLAN_SECTIONS {
        assert_eq!(findings(name), 1, "{name}");
        let (_, rest) = good
            .split_once(&format!("\n## {name}\n"))
            .expect("the section");
        let body = rest.split("\n## ").next().expect("a section body");
        assert_eq!(record[key(name)], body.trim(), "{name}");
        let partial = extract_alone("plan-partial", &drop_section(&good, name));
        let stated = partial.map(|report| report["extraction"]["records"][0][key(name)].clone());
        assert!(stated.is_none_or(|value| value.is_null()), "{name}");
    }
}

/// The plan names records that are nowhere. Quire reads the document alone.
#[test]
#[trace("FR-031-AC-4", "FR-031-AC-5")]
fn a_plan_read_alone_neither_resolves_nor_invents_a_record() {
    let good = valid("VMP-001.md");
    let absent = replace(&good, "/VULN-001", "/VULN-404");
    let absent = replace(&absent, "/SOUP-001", "/SOUP-404");
    let dir = scratch("plan-alone");
    let path = dir.join("VMP-001.md");
    fs::write(&path, &absent).expect("write the plan");
    let output = Command::new(quire())
        .arg("validate")
        .args(module_args())
        .arg(&path)
        .output()
        .expect("run quire validate");
    let _ = fs::remove_dir_all(dir);
    assert!(output.status.success(), "{output:?}");

    let report = extract_alone("plan-absent", &absent).expect("a record of the plan");
    let records = report["extraction"]["records"].as_array().expect("records");
    assert_eq!(records.len(), 1, "{report}");
    let mut stated: Vec<&str> = records[0]
        .as_object()
        .expect("a record")
        .keys()
        .map(String::as_str)
        .collect();
    stated.sort_unstable();
    assert_eq!(
        stated,
        [
            "assessment",
            "communication",
            "coordination_and_disclosure",
            "corrective_action_and_release",
            "id",
            "intake_and_acknowledgement",
            "scope",
            "title",
            "type",
        ]
    );
    let mut targets: Vec<&str> = report["edges"]
        .as_array()
        .expect("edges")
        .iter()
        .filter_map(|edge| edge["target"].as_str())
        .collect();
    targets.sort_unstable();
    assert_eq!(targets, ["SOUP-404", "VULN-404"]);
}

#[test]
#[trace("FR-004-AC-12")]
fn a_type_that_is_not_declared_is_reported_and_kept_as_unresolved() {
    let good = valid("asset.md");
    let row = good
        .lines()
        .find(|line| line.starts_with("| ") && line.contains("| UUID |"))
        .expect("an identity row");
    let mystery = good.replacen(row, &row.replace("| UUID |", "| Mystery |"), 1);
    let corpus = Corpus::check(
        "asset.md",
        &[(
            "a type of nowhere",
            mystery,
            &["semantic.unresolved-type", "Mystery"],
        )],
    );
    let semantic = corpus.semantic("a type of nowhere");
    let codes: Vec<&Value> = semantic["diagnostics"]
        .as_array()
        .expect("diagnostics")
        .iter()
        .map(|diagnostic| &diagnostic["code"])
        .collect();
    assert_eq!(codes, ["semantic.unresolved-type"], "{semantic}");

    let asset = support::monitoring::validator("Asset");
    let of = |target: &str| {
        json!({ "fields": [{
            "name": "id",
            "identity": true,
            "type": { "target": { "kind": "SemanticId", "value": target } },
        }] })
    };
    assert!(asset.is_valid(&of(
        "ix://agent-ix/spec-objects-security/unresolved/Mystery"
    )));
    assert!(!asset.is_valid(&of("Mystery")));
}
