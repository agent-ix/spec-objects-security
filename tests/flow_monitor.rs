//! FR-064 and FR-067: what the generator `agent-ix-flow-monitor` writes and refuses, and
//! what the crate reads out of `watches` lines. The flow report is the one that the real
//! Quire gives for `tests/fixtures/flow-monitor/`. What `fsl monitor` makes of the
//! generated rules is in `tests/sink_monitor.rs`.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use agent_ix_flow_monitor::{
    CATEGORIES, Date, ErrorCode, KINDS, Month, REQUEST_FILE, RULE_FILE, check, generate, kinds,
    reading_watches_forms, watches, watches_line,
};
use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::flow::{
    DISPLAY, LOG, PROMPT, PURPOSE, REGULATED, RULES, committed, day, edited, facts, flow_monitor,
    generated, on, report, report_with_prompt_control,
};
use support::monitoring::{BASE, schemas};
use support::root;

/// Whether a file is a rule about data sinks or a request for one.
fn is_of_a_sink_rule(path: &Path) -> bool {
    let marks: &[&str] = match path.extension().and_then(|it| it.to_str()) {
        Some("fsl") => &["SinkObservation"],
        Some("json") => &["native-monitor/1", "_kinds_"],
        _ => return false,
    };
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    marks.iter().all(|mark| text.contains(mark))
}

/// Every file in the repository that is a rule about data sinks or a request for one.
fn files_of_sink_rules() -> BTreeSet<PathBuf> {
    // What is installed or built, and other worktrees.
    const FOREIGN: [&str; 4] = [".git", ".worktrees", "node_modules", "target"];
    let mut found = BTreeSet::new();
    let mut open = vec![root()];
    while let Some(directory) = open.pop() {
        for entry in fs::read_dir(&directory).expect("a directory") {
            let path = entry.expect("an entry").path();
            let is_foreign = path
                .file_name()
                .is_some_and(|name| FOREIGN.iter().any(|foreign| name == *foreign));
            if path.is_dir() {
                if !path.is_symlink() && !is_foreign {
                    open.push(path);
                }
            } else if is_of_a_sink_rule(&path) {
                found.insert(path);
            }
        }
    }
    found
}

#[test]
#[trace("FR-064-AC-1", "NFR-007-M-1", "NFR-008-M-1")]
fn every_generated_file_in_the_repository_is_what_the_generator_gives_now() {
    let expected = RULES.iter().flat_map(|rule| {
        let directory = flow_monitor("rules").join(rule);
        [RULE_FILE, REQUEST_FILE].map(|file| directory.join(file))
    });
    assert_eq!(files_of_sink_rules(), expected.collect());
    for rule in RULES {
        let now = generated(report(), rule);
        if now != committed(rule) {
            let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
                .join("generated")
                .join(rule);
            fs::create_dir_all(&dir).expect("create a directory");
            fs::write(dir.join(RULE_FILE), now.rule).expect("write the rule");
            fs::write(dir.join(REQUEST_FILE), now.request).expect("write the request");
            panic!("{rule} differs from what is in {}", dir.display());
        }
    }
}

/// The report with one declared rule edited as JSON.
fn with_rule(rule: &str, edit: impl FnOnce(&mut Value)) -> String {
    edited(|report| edit(rule_of(report, rule)))
}

fn rule_of<'a>(report: &'a mut Value, rule: &str) -> &'a mut Value {
    report["rules"]
        .as_array_mut()
        .expect("rules")
        .iter_mut()
        .find(|it| it["name"] == rule)
        .expect("the rule")
}

fn step(edge: &str, direction: &str, to: &str) -> Value {
    json!({"edge": edge, "direction": direction, "to": [to]})
}

/// A condition on a field of the sink itself.
fn own(field: &str, values: &[&str]) -> Value {
    json!({"path": [], "field": field, "any_of": values})
}

fn categories(values: &[&str]) -> Value {
    json!({
        "any_path": [
            [
                step("delivers_to", "incoming", "connection"),
                step("carries", "outgoing", "data_classification"),
            ],
            [step("carries", "outgoing", "data_classification")],
        ],
        "field": "regulated_categories",
        "any_of": values,
    })
}

fn safeguards(values: &[&str]) -> Value {
    json!({
        "path": [step("protects", "incoming", "control")],
        "field": "safeguards",
        "any_of": values,
    })
}

/// The report with a rule that has the condition as the second one of `match` or as
/// the only one of `unless_any`.
fn with_condition(side: &str, condition: &Value) -> String {
    with_rule(PROMPT, |rule| {
        rule["match"] = json!([categories(&["health"])]);
        rule["unless_any"] = json!([]);
        rule[side]
            .as_array_mut()
            .expect("a list")
            .push(condition.clone());
    })
}

fn place(side: &str) -> &str {
    match side {
        "match" => "match[1]",
        _ => "unless_any[0]",
    }
}

/// `text` gives no rule, for this cause, and the message names each of `names`.
#[track_caller]
fn assert_refused(report: &str, rule: &str, code: ErrorCode, names: &[&str]) {
    let error = generate(report, rule, on()).expect_err(&format!("{rule} with {names:?}"));
    assert_eq!(error.code(), code, "{error}");
    for name in names {
        assert!(error.to_string().contains(name), "no {name:?} in {error}");
    }
    let compared = check(report, rule, on(), None, None).expect_err("the same refusal");
    assert_eq!(compared, error);
}

#[test]
#[trace("FR-064-AC-3")]
fn the_mapping_table_decides_where_a_condition_can_stand() {
    // The condition, then where it can stand: in `match`, in `unless_any`.
    let table = [
        (own("kind", &["log"]), true, false),
        (categories(&["personal"]), true, false),
        (own("purpose", &["treatment"]), false, true),
        (
            own("processor_agreement", &["not_covered", "unknown"]),
            true,
            false,
        ),
        (own("processor_agreement", &["unknown"]), true, false),
        (own("processor_agreement", &["covered"]), false, true),
        (safeguards(&["anonymize"]), false, true),
    ];
    for (condition, in_match, in_unless) in table {
        for (side, allowed) in [("match", in_match), ("unless_any", in_unless)] {
            let report = with_condition(side, &condition);
            let field = condition["field"].as_str().expect("a field");
            if allowed {
                let rule = generated(&report, PROMPT).rule;
                let values: Vec<&str> = condition["any_of"]
                    .as_array()
                    .expect("values")
                    .iter()
                    .filter_map(Value::as_str)
                    .collect();
                let values = values.join(", ");
                let comment = format!("field {field} any_of [{values}]\n");
                let held = rule.lines().any(|line| {
                    line.starts_with(&format!("  // {} ", place(side)))
                        && format!("{line}\n").ends_with(&comment)
                });
                assert!(held, "{side} {field}: {rule}");
            } else {
                let names = [place(side), field];
                assert_refused(&report, PROMPT, ErrorCode::Condition, &names);
            }
        }
    }
}

#[test]
#[trace("FR-064-AC-3", "FR-064-AC-6")]
fn a_condition_that_the_table_does_not_list_is_refused_by_name() {
    let other = |condition: Value, field: &str, value: Value| {
        let mut condition = condition;
        condition[field] = value;
        condition
    };
    let without_values = |predicate: &str| {
        let mut condition = json!({"path": [], "field": "purpose"});
        condition[predicate] = json!(true);
        condition
    };
    let data = categories(&["health"]);
    let both = data["any_path"].as_array().expect("two paths").clone();
    let single =
        |path: &Value| json!({"path": path, "field": "regulated_categories", "any_of": ["health"]});
    let listed = safeguards(&["anonymize"]);
    let step_with = |step: Value| other(listed.clone(), "path", json!([step]));
    let refused = [
        without_values("present"),
        without_values("absent"),
        json!({"path": [], "field": "purpose"}),
        // A second predicate beside the values.
        other(own("purpose", &["treatment"]), "absent", json!(true)),
        other(own("purpose", &["treatment"]), "present", json!(true)),
        own("purpose", &[]),
        // One data path alone, in both forms, and one path that is there twice.
        other(data.clone(), "any_path", json!([both[0]])),
        other(data.clone(), "any_path", json!([both[1]])),
        other(data.clone(), "any_path", json!([both[1], both[1]])),
        single(&both[0]),
        single(&both[1]),
        // A field that no row has, and a listed field with another path.
        own("region", &["eu"]),
        other(
            own("kind", &["log"]),
            "path",
            json!([step("carries", "outgoing", "data_classification")]),
        ),
        other(
            own("processor_agreement", &["unknown"]),
            "path",
            json!([step("carries", "outgoing", "data_classification")]),
        ),
        own("safeguards", &["anonymize"]),
        other(
            own("purpose", &["treatment"]),
            "path",
            json!([step("carries", "outgoing", "data_classification")]),
        ),
        other(own("purpose", &["treatment"]), "path", Value::Null),
        step_with(step("protects", "outgoing", "control")),
        step_with(step("mitigates", "incoming", "control")),
        step_with(step("protects", "incoming", "threat")),
        step_with(json!({
            "edge": "protects",
            "direction": "incoming",
            "to": ["control", "threat"],
        })),
    ];
    for condition in refused {
        let field = condition["field"].as_str().expect("a field").to_owned();
        for side in ["match", "unless_any"] {
            let report = with_condition(side, &condition);
            let names = [place(side), &field];
            assert_refused(&report, PROMPT, ErrorCode::Condition, &names);
        }
    }

    let paths = json!([both[1], both[0]]);
    let reversed = with_condition("match", &other(data, "any_path", paths));
    generated(&reversed, PROMPT);
}

#[test]
#[trace("FR-064-AC-3", "FR-064-AC-6")]
fn a_rule_has_one_kind_condition_at_most_and_the_sink_as_its_subject() {
    let two = with_rule(PROMPT, |rule| {
        rule["match"] = json!([
            own("kind", &["llm_prompt"]),
            categories(&["health"]),
            own("kind", &["tool_call"]),
        ]);
    });
    assert_refused(&two, PROMPT, ErrorCode::Condition, &["match[2]", "kind"]);

    let none = with_rule(PROMPT, |rule| rule["match"] = json!([]));
    assert_refused(&none, PROMPT, ErrorCode::Condition, &[PROMPT, "match"]);

    for subject in [
        json!(["connection"]),
        json!(["data_sink", "connection"]),
        json!([]),
    ] {
        let report = with_rule(PROMPT, |rule| rule["subject"] = subject);
        assert_refused(&report, PROMPT, ErrorCode::Subject, &["subject", PROMPT]);
    }
}

#[test]
#[trace("FR-056-AC-3", "FR-059-AC-1")]
fn four_of_the_six_starter_rules_can_be_generated() {
    for (rule, clause) in [
        (
            REGULATED,
            "RegulatedDataToUncoveredProcessor_kinds_12345678",
        ),
        (PROMPT, "HealthInLlmPromptOrToolCall_kinds_56"),
        (LOG, "HealthInLog_kinds_2"),
        (DISPLAY, "HealthDisplayUnvalidated_kinds_1"),
    ] {
        let files = generated(report(), rule);
        assert!(files.rule.contains(&format!("\ntemporal {clause} using ")));
        let request: Value = serde_json::from_str(&files.request).expect("a JSON request");
        let request = &request["request"];
        assert_eq!(request["program"]["source"]["identity"], rule);
        assert_eq!(request["clauses"], json!([{"name": clause}]));
    }
    for rule in [
        "health-across-untrusted-boundary",
        "personal-across-untrusted-boundary",
    ] {
        assert_refused(report(), rule, ErrorCode::Subject, &[rule, "connection"]);
    }
}

fn list<'a>(report: &'a mut Value, archetype: &str) -> &'a mut Vec<Value> {
    report["facts"][archetype].as_array_mut().expect("facts")
}

/// Sets a field of one document, or takes it away.
fn field(archetype: &str, id: &str, field: &str, value: Option<&str>) -> String {
    edited(|report| {
        let fields = facts(report, archetype, id)["fields"]
            .as_object_mut()
            .expect("fields");
        match value {
            Some(value) => fields.insert(field.to_owned(), json!(value)),
            None => fields.remove(field),
        };
    })
}

#[test]
#[trace("FR-064-AC-6")]
fn a_report_that_is_no_flow_report_or_has_not_one_such_rule_is_refused() {
    let code = ErrorCode::Report;
    assert_refused("", PROMPT, code, &["quire.flow-report/v1"]);
    assert_refused("{}", PROMPT, code, &["quire.flow-report/v1", "schema"]);
    let next = edited(|report| report["schema"] = json!("quire.flow-report/v2"));
    assert_refused(&next, PROMPT, code, &["quire.flow-report/v2"]);
    // A member that this reader does not know could change what a rule means.
    let unknown = with_rule(PROMPT, |rule| rule["all_of"] = json!([]));
    assert_refused(&unknown, PROMPT, code, &["all_of"]);
    let predicate = with_rule(PROMPT, |rule| rule["match"][0]["none_of"] = json!(["log"]));
    assert_refused(&predicate, PROMPT, code, &["none_of"]);

    assert_refused(report(), "no-such-rule", ErrorCode::Rule, &["no-such-rule"]);
    let twice = edited(|report| {
        let rule = rule_of(report, PROMPT).clone();
        report["rules"].as_array_mut().expect("rules").push(rule);
    });
    assert_refused(&twice, PROMPT, ErrorCode::Rule, &[PROMPT]);
}

#[test]
#[trace("FR-064-AC-6")]
fn a_report_with_other_kinds_or_categories_than_a_sink_event_is_refused() {
    for (archetype, field) in [
        ("data_sink", "kind"),
        ("data_classification", "regulated_categories"),
    ] {
        let name = format!("{archetype}.{field}");
        let change = |edit: fn(&mut Vec<Value>)| {
            edited(|report| {
                edit(
                    report["vocabularies"][archetype][field]
                        .as_array_mut()
                        .expect("values"),
                );
            })
        };
        for report in [
            change(|values| values.swap(0, 1)),
            change(|values| values.push(json!("another"))),
            change(|values| {
                values.pop();
            }),
        ] {
            assert_refused(&report, PROMPT, ErrorCode::Vocabulary, &[&name]);
        }
    }
    for (archetype, field) in [
        ("data_sink", "kind"),
        ("data_sink", "processor_agreement"),
        ("control", "safeguards"),
    ] {
        let gone = edited(|report| {
            let fields = report["vocabularies"][archetype].as_object_mut();
            fields.expect("fields").remove(field);
        });
        let name = format!("{archetype}.{field}");
        assert_refused(&gone, PROMPT, ErrorCode::Vocabulary, &[&name]);
    }
}

#[test]
#[trace("FR-064-AC-6")]
fn an_id_that_two_sinks_or_two_controls_have_is_refused() {
    for (archetype, id) in [("data_sink", "SINK-DRAFT"), ("control", "CTRL-ANON")] {
        for repo in ["example-org/ward", "example-org/clinic"] {
            let report = edited(|report| {
                let mut other = facts(report, archetype, id).clone();
                other["repo"] = json!(repo);
                list(report, archetype).push(other);
            });
            // Also for a rule that reads no agreement and no safeguard.
            for rule in [PROMPT, PURPOSE] {
                assert_refused(&report, rule, ErrorCode::RepeatedId, &[archetype, id]);
            }
        }
    }
}

#[test]
#[trace("FR-064-AC-6")]
fn a_document_without_a_value_that_the_rule_needs_is_refused_by_name() {
    let refused = [
        field("data_sink", "SINK-LOCAL", "kind", None),
        field("data_sink", "SINK-LOCAL", "processor_agreement", None),
        // Spelled in another way than in the vocabulary.
        field("data_sink", "SINK-LOCAL", "kind", Some("LLM_PROMPT")),
        field(
            "data_sink",
            "SINK-LOCAL",
            "processor_agreement",
            Some("Not_applicable"),
        ),
        // The word for no processor.
        field("data_sink", "SINK-LOCAL", "processor", Some("none")),
        field("data_sink", "SINK-LOCAL", "processor", Some("None")),
        field("data_sink", "SINK-LOCAL", "processor", Some("NONE")),
        // `covered`, by nobody.
        field(
            "data_sink",
            "SINK-LOCAL",
            "processor_agreement",
            Some("covered"),
        ),
        edited(|report| {
            facts(report, "data_sink", "SINK-LOCAL")["fields"]["kind"] = json!(["llm_prompt"]);
        }),
    ];
    for report in refused {
        assert_refused(&report, PROMPT, ErrorCode::Document, &["SINK-LOCAL"]);
    }

    let unknown = field("control", "CTRL-ANON", "safeguards", Some("Anonymize"));
    let names = ["CTRL-ANON", "Anonymize"];
    assert_refused(&unknown, PROMPT, ErrorCode::Document, &names);
    let gone = edited(|report| list(report, "control").retain(|it| it["id"] != "CTRL-ANON"));
    let names = ["SINK-STATISTICS", "CTRL-ANON"];
    assert_refused(&gone, PROMPT, ErrorCode::Document, &names);
}

#[test]
#[trace("FR-064-AC-6")]
fn a_value_in_another_spelling_is_refused_for_every_rule() {
    // Also for a rule that does not read the field.
    for (archetype, id, name, value) in [
        ("data_sink", "SINK-LOCAL", "kind", "LLM_PROMPT"),
        (
            "data_sink",
            "SINK-LOCAL",
            "processor_agreement",
            "Not_applicable",
        ),
        ("control", "CTRL-ANON", "safeguards", "Anonymize"),
    ] {
        let report = field(archetype, id, name, Some(value));
        for rule in RULES {
            assert_refused(&report, rule, ErrorCode::Document, &[id, name, value]);
        }
    }
    let one_of_two = edited(|report| {
        facts(report, "control", "CTRL-ANON")["fields"]["safeguards"] =
            json!(["anonymize", "Pseudonymize"]);
    });
    let names = ["CTRL-ANON", "Pseudonymize"];
    assert_refused(&one_of_two, PURPOSE, ErrorCode::Document, &names);
}

#[test]
#[trace("FR-064-AC-6")]
fn only_a_rule_about_agreements_needs_the_processors() {
    let hidden = edited(|report| {
        let rules = report["rules"].as_array_mut().expect("rules");
        rules.retain(|rule| rule["name"] != "dossier-data-sink-facts");
    });
    let named_none = field("data_sink", "SINK-LOCAL", "processor", Some("none"));
    let covered = field("data_sink", "SINK-ASSIST", "processor", None);
    for rule in [PROMPT, REGULATED] {
        assert_refused(&hidden, rule, ErrorCode::Report, &["processor"]);
        assert_refused(&named_none, rule, ErrorCode::Document, &["SINK-LOCAL"]);
        assert_refused(&covered, rule, ErrorCode::Document, &["SINK-ASSIST"]);
    }
    for rule in [LOG, DISPLAY, PURPOSE] {
        for report in [&hidden, &named_none, &covered] {
            assert_eq!(generated(report, rule), committed(rule), "{rule}");
        }
    }
}

#[test]
#[trace("FR-064-AC-6")]
fn a_value_of_a_rule_that_the_report_does_not_know_is_refused() {
    let conditions = [
        ("match", own("kind", &["llm_prompt", "LLM_PROMPT"])),
        ("match", categories(&["Health"])),
        ("match", own("processor_agreement", &["unknown", "none"])),
        ("unless_any", safeguards(&["Pseudonymize"])),
    ];
    for (side, condition) in conditions {
        let values = condition["any_of"].as_array().expect("values");
        let value = values.last().and_then(Value::as_str).expect("a value");
        let field = condition["field"].as_str().expect("a field");
        let report = with_condition(side, &condition);
        let names = [place(side), value, field];
        assert_refused(&report, PROMPT, ErrorCode::Vocabulary, &names);
    }
}

/// The report with another name for the prompt rule.
fn renamed(name: &str) -> String {
    with_rule(PROMPT, |rule| rule["name"] = json!(name))
}

/// The report with another id for a document, also in the edges to it.
fn with_id(archetype: &str, id: &str, new: &str) -> String {
    edited(|report| {
        facts(report, archetype, id)["id"] = json!(new);
        for sink in list(report, "data_sink") {
            for edge in sink["edges"].as_array_mut().expect("edges") {
                if edge["target"]["id"] == id {
                    edge["target"]["id"] = json!(new);
                }
            }
        }
    })
}

/// Each place in a report from which a text goes into a rule file, with `text` in it.
fn reports_with(text: &str) -> [(&'static str, String); 4] {
    [
        ("a sink id", with_id("data_sink", "SINK-DRAFT", text)),
        ("a control id", with_id("control", "CTRL-ANON", text)),
        (
            "a processor",
            field("data_sink", "SINK-DRAFT", "processor", Some(text)),
        ),
        (
            "a purpose",
            with_condition("unless_any", &own("purpose", &[text])),
        ),
    ]
}

#[test]
#[trace("FR-064-AC-6", "FR-064-AC-7")]
fn a_text_that_could_become_part_of_the_rule_is_refused() {
    let long = "a".repeat(129);
    for text in [
        "",
        &long,
        "a\"b",
        "a\nb",
        "a\rb",
        "a\\b",
        "a b",
        "a\u{e9}b",
        "a\u{2028}b",
        "a\0b",
        "a]b",
        "a@b",
    ] {
        let shown = format!("{text:?}");
        for (what, report) in reports_with(text) {
            let error = generate(&report, PROMPT, on()).expect_err(&format!("{what} {shown}"));
            assert_eq!(error.code(), ErrorCode::UnsafeText, "{what}: {error}");
            assert!(error.to_string().contains(&shown), "{what}: {error}");
        }
        assert_refused(&renamed(text), text, ErrorCode::UnsafeText, &[&shown]);
    }
    let longest = "a".repeat(128);
    for text in [longest.as_str(), "ix://acme/p", "A.b_C:9-d"] {
        for (what, report) in reports_with(text) {
            let rule = generate(&report, PROMPT, on()).unwrap_or_else(|e| panic!("{what}: {e}"));
            // The rule names no control.
            let is_held = rule.rule.contains(&format!("\"{text}\""));
            assert!(is_held || what == "a control id", "{what} {text}");
        }
    }
}

#[test]
#[trace("FR-064-AC-6")]
fn a_rule_name_that_cannot_name_a_clause_is_refused() {
    for name in ["1-rule", "-rule", "_rule", "rule-", "rule/"] {
        assert_refused(&renamed(name), name, ErrorCode::RuleName, &[name]);
    }
    // `_kinds_56` has 9 characters, and a clause name may have 64.
    let longest = "a".repeat(55);
    generated(&renamed(&longest), &longest);
    let longer = "a".repeat(56);
    let clause = format!("A{}_kinds_56", "a".repeat(55));
    assert_refused(&renamed(&longer), &longer, ErrorCode::RuleName, &[&clause]);
}

#[test]
#[trace("FR-064-AC-8")]
fn the_order_of_the_facts_does_not_change_a_rule() {
    let reversed = edited(|report| {
        for documents in report["facts"].as_object_mut().expect("facts").values_mut() {
            let documents = documents.as_array_mut().expect("documents");
            documents.reverse();
            for document in documents {
                document["edges"].as_array_mut().expect("edges").reverse();
            }
        }
    });
    assert_ne!(
        serde_json::from_str::<Value>(&reversed).expect("a report"),
        serde_json::from_str::<Value>(report()).expect("a report")
    );
    for rule in RULES {
        let first = generated(report(), rule);
        assert_eq!(generated(report(), rule), first);
        assert_eq!(generated(&reversed, rule), first);
    }
}

#[test]
#[trace("FR-064-AC-9")]
fn a_clause_name_states_the_kinds_of_its_rule() {
    let clause = |rule: &str| {
        let request: Value =
            serde_json::from_str(&generated(report(), rule).request).expect("a JSON request");
        request["request"]["clauses"][0]["name"]
            .as_str()
            .expect("a clause")
            .to_owned()
    };
    assert_eq!(clause(PROMPT), "HealthInLlmPromptOrToolCall_kinds_56");
    assert_eq!(kinds(&clause(PROMPT)), Some(vec![5, 6]));
    assert_eq!(kinds(&clause(REGULATED)), Some((1..=8).collect()));
    assert_eq!(kinds("One_kinds_56_kinds_2"), Some(vec![2]));
    for name in ["HealthInLlmPromptOrToolCall", "", "Kinds_56"] {
        assert_eq!(kinds(name), None, "{name}");
    }
    for ending in ["", "0", "9", "65", "55", "5_6", "56x"] {
        assert_eq!(kinds(&format!("Rule_kinds_{ending}")), None, "{ending:?}");
    }
}

#[test]
#[trace("FR-064-AC-11")]
fn a_comparison_names_each_file_that_differs() {
    let files = generated(report(), PROMPT);
    let (rule, request) = (files.rule.as_bytes(), files.request.as_bytes());
    let compare = |rule, request| check(report(), PROMPT, on(), rule, request).expect("a rule");
    let nothing: [&str; 0] = [];
    assert_eq!(compare(Some(rule), Some(request)), nothing);

    let changed = |file: &[u8]| {
        let mut file = file.to_vec();
        let last = file.last_mut().expect("a byte");
        *last ^= 1;
        file
    };
    let (other_rule, other_request) = (changed(rule), changed(request));
    assert_eq!(compare(Some(&other_rule), Some(request)), [RULE_FILE]);
    assert_eq!(compare(Some(rule), Some(&other_request)), [REQUEST_FILE]);
    assert_eq!(compare(None, Some(request)), [RULE_FILE]);
    assert_eq!(compare(Some(rule), None), [REQUEST_FILE]);
    assert_eq!(compare(Some(b"\xff"), None), [RULE_FILE, REQUEST_FILE]);
    // A hand edit that only adds to a file, or takes from its end.
    for (file, name, other) in [(rule, RULE_FILE, request), (request, REQUEST_FILE, rule)] {
        let added = [file, b"\n".as_slice()].concat();
        for edited in [added.as_slice(), &file[..file.len() - 1], b""] {
            let (rule, request) = match name {
                RULE_FILE => (edited, other),
                _ => (other, edited),
            };
            let found = check(report(), PROMPT, on(), Some(rule), Some(request)).expect("a rule");
            assert_eq!(found, [name]);
        }
    }

    let withdrawn = field(
        "data_sink",
        "SINK-ASSIST",
        "processor_agreement",
        Some("not_covered"),
    );
    let found = check(&withdrawn, PROMPT, on(), Some(rule), Some(request)).expect("a rule");
    assert_eq!(found, [RULE_FILE]);
}

#[test]
#[trace("FR-063-AC-5")]
fn the_numbers_of_an_event_follow_the_lists_of_the_model() {
    let report: Value = serde_json::from_str(report()).expect("a JSON report");
    let vocabulary = |archetype: &str, field: &str| &report["vocabularies"][archetype][field];
    assert_eq!(*vocabulary("data_sink", "kind"), json!(KINDS));
    let of_model = vocabulary("data_classification", "regulated_categories");
    assert_eq!(*of_model, json!(CATEGORIES));

    let schemas: BTreeMap<String, Value> = schemas();
    let schema = |name: &str| &schemas[&format!("{BASE}{name}.json")];
    let values = |schema: &Value| -> Vec<String> {
        schema["properties"]["integer"]["anyOf"]
            .as_array()
            .expect("a closed list")
            .iter()
            .filter_map(|value| Some(value["const"].as_str()?.to_owned()))
            .collect()
    };
    let numbers = |range: std::ops::Range<usize>| -> Vec<String> {
        range.map(|number| number.to_string()).collect()
    };
    // 0 is the window close.
    let of_event = values(schema("SinkObservationKind"));
    assert_eq!(of_event, numbers(0..KINDS.len() + 1));
    let of_event = values(schema("SinkObservationCategory"));
    assert_eq!(of_event, numbers(0..CATEGORIES.len()));
    assert_eq!(schema("SinkWriteCountsV1")["required"], json!(KINDS));

    // The texts that tell a source and a reader of the rule which number is which.
    let listed = |names: &[&str], first: usize| -> Vec<String> {
        (first..)
            .zip(names)
            .map(|(number, name)| format!("{number} {name}"))
            .collect()
    };
    let words = |text: &str| -> String {
        let text = text.replace("//", " ");
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    let description = |name: &str| words(schema(name)["description"].as_str().expect("a text"));
    let rule = words(&committed(PROMPT).rule);
    for (name, names, first) in [
        ("SinkObservationKind", &KINDS[..], 1),
        ("SinkObservationCategory", &CATEGORIES[..], 0),
    ] {
        let listed = listed(names, first).join(", ");
        assert!(description(name).contains(&listed), "{name}: {listed}");
        assert!(rule.contains(&listed), "{listed}");
    }
}

/// The lines of a rule file that state what a clause watches.
fn watches_lines(rule: &str) -> Vec<&str> {
    let is_one = |line: &&str| line.starts_with("// watches ");
    rule.lines().filter(is_one).collect()
}

#[test]
#[trace("FR-064-AC-16")]
fn a_generated_rule_states_the_categories_of_each_condition() {
    for rule in RULES {
        let categories = if rule == REGULATED {
            "health|personal"
        } else {
            "health"
        };
        let files = generated(report(), rule);
        let request: Value = serde_json::from_str(&files.request).expect("a JSON request");
        let clause = request["request"]["clauses"][0]["name"]
            .as_str()
            .expect("a clause");
        assert_eq!(
            watches_lines(&files.rule),
            [format!("// watches {clause}: categories {categories}")]
        );
    }

    // The declared order and a repeated value do not show.
    let twice = with_condition("match", &categories(&["personal", "health", "personal"]));
    let of_prompt = "// watches HealthInLlmPromptOrToolCall_kinds_12345678: ";
    assert_eq!(
        watches_lines(&generated(&twice, PROMPT).rule),
        [
            format!("{of_prompt}categories health"),
            format!("{of_prompt}categories health|personal"),
        ]
    );
    let of_kind = with_rule(PROMPT, |rule| {
        rule["match"] = json!([own("kind", &["llm_prompt"])]);
        rule["unless_any"] = json!([]);
    });
    assert_eq!(
        watches_lines(&generated(&of_kind, PROMPT).rule),
        ["// watches HealthInLlmPromptOrToolCall_kinds_5: any category"]
    );
}

#[test]
#[trace("FR-064-AC-17")]
fn an_event_is_watched_when_it_meets_every_line_of_the_clause() {
    let is_watched = |rule: &str, categories: &[&str]| {
        watches(rule, "Rule")
            .expect("well-formed lines")
            .expect("a line for the clause")
            .is_watched(categories)
    };
    let either = "// watches Other: categories financial\n  // watches Rule: categories health|personal\r\ntemporal Rule\n";
    assert!(is_watched(either, &["health"]));
    assert!(is_watched(either, &["personal"]));
    assert!(is_watched(either, &["financial", "personal", "health"]));
    for categories in [&["financial"][..], &[], &[""]] {
        assert!(!is_watched(either, categories), "{categories:?}");
    }

    let both = "// watches Rule: categories health\n// watches Rule: any category\n// watches Rule: categories personal\n";
    assert!(is_watched(both, &["personal", "health"]));
    assert!(!is_watched(both, &["health"]));
    assert!(!is_watched(both, &["personal"]));

    let any = "// watches Rule: any category\n";
    assert!(is_watched(any, &[]));
    assert!(is_watched(any, &["financial"]));

    for rule in [
        "",
        "// watches Rule_2: any category\n",
        // The word is not the first one, or is only a part of it.
        "// This rule watches Rule: any category\n",
        "// watchesRule: any category\n",
        "// watches_of Rule: any category\n",
        "// // watches Rule: any category\n",
        "temporal watches Rule\n",
    ] {
        assert_eq!(watches(rule, "Rule"), Ok(None), "{rule:?}");
        // Beside a good line they change nothing.
        let beside = format!("{rule}// watches Rule: categories health\n");
        assert!(is_watched(&beside, &["health"]), "{rule:?}");
        assert!(!is_watched(&beside, &["personal"]), "{rule:?}");
    }
}

#[test]
#[trace("FR-064-AC-17")]
fn a_damaged_watches_line_is_an_error_for_every_clause() {
    for line in [
        "// watches Rule: categories Health",
        "// watches Rule: categories health|health",
        "// watches Rule: categories health|",
        "// watches Rule: categories ",
        "// watches Rule: categories",
        "// watches Rule: categories health, personal",
        "// watches Rule: any",
        "// watches Rule: any category of data",
        "// watches Rule: health",
        "// watches Rule any category",
        "// watches Rule:any category",
        "// watches : any category",
        "// watches the door: any category",
        "// watches Rule,Other: categories health",
        "// watches",
        "//watches Rule: categories personal",
        "//  watches Rule: categories personal",
        "//\twatches Rule: categories personal",
        "/// watches Rule: categories personal",
        "// Watches Rule: categories personal",
    ] {
        let rule = format!("// watches Rule: any category\n{line}\n");
        for clause in ["Rule", "Other"] {
            let error = watches(&rule, clause).expect_err(line);
            assert_eq!(error.code(), ErrorCode::Watches, "{line}");
            assert!(error.to_string().contains("line 2 "), "{error}");
        }
    }
}

#[test]
#[trace("FR-067-AC-6")]
fn a_reading_is_watched_when_it_meets_every_line_of_the_clause() {
    let lines = |rule: &str| {
        watches(rule, "Rule")
            .expect("well-formed lines")
            .expect("a line for the clause")
    };
    // What a rule asks of a reading with these integers. `alarm` is no integer.
    let is_watched = |rule: &str, values: &[(&str, i64)]| {
        lines(rule).is_reading_watched(|name| {
            let found = values.iter().find(|(known, _)| *known == name);
            found.map(|(_, integer)| *integer)
        })
    };
    let warm = "// watches Rule: readings with temperature_c at least 8\n";
    for (integer, expected) in [(-8, false), (7, false), (8, true), (9, true)] {
        let values = [("temperature_c", integer), ("door", 8)];
        assert_eq!(is_watched(warm, &values), expected, "{integer}");
    }
    assert!(!is_watched(warm, &[("door", 9)]));
    assert!(!is_watched(warm, &[]));

    let both = format!("{warm}// watches Rule: readings with door at least -1\n");
    let both = format!("// watches Rule: any reading\n{both}");
    assert!(is_watched(&both, &[("temperature_c", 8), ("door", -1)]));
    assert!(!is_watched(&both, &[("temperature_c", 8), ("door", -2)]));
    assert!(!is_watched(&both, &[("temperature_c", 7), ("door", -1)]));

    let any = "// watches Rule: any reading\n";
    assert!(is_watched(any, &[]));
    assert!(is_watched(any, &[("temperature_c", -20)]));

    // Neither kind of line is about the events of the other.
    for rule in [warm, any] {
        let lines = lines(rule);
        assert!(lines.is_about_readings(), "{rule}");
        assert!(!lines.is_watched(&[]), "{rule}");
        assert!(!lines.is_watched(&CATEGORIES), "{rule}");
    }
    for rule in [
        "// watches Rule: any category\n",
        "// watches Rule: categories health\n",
    ] {
        assert!(!lines(rule).is_about_readings(), "{rule}");
        assert!(!is_watched(rule, &[("temperature_c", 9)]), "{rule}");
        assert!(!is_watched(rule, &[]), "{rule}");
    }
    let of_other = "// watches Other: any category\n// watches Rule: any reading\n";
    assert!(lines(of_other).is_about_readings());

    for limit in ["0", "9007199254740991", "-9007199254740991"] {
        let rule = format!("// watches Rule: readings with a at least {limit}\n");
        let limit: i64 = limit.parse().expect("an integer");
        assert!(is_watched(&rule, &[("a", limit)]), "{rule}");
        assert!(!is_watched(&rule, &[("a", limit - 1)]), "{rule}");
    }
}

#[test]
#[trace("FR-067-AC-6")]
fn a_damaged_line_about_readings_is_an_error_for_every_clause() {
    let long = format!("readings with {} at least 8", "a".repeat(65));
    for stated in [
        "any readings",
        "reading",
        "readings",
        "readings with",
        "readings with temperature_c",
        "readings with temperature_c at most 8",
        "readings with temperature_c above 8",
        "readings with temperature_c at least",
        "readings with temperature_c at least ",
        "readings with temperature_c at least 8.5",
        "readings with temperature_c at least 8.0",
        "readings with temperature_c at least 08",
        "readings with temperature_c at least +8",
        "readings with temperature_c at least -0",
        "readings with temperature_c at least 8 ",
        "readings with temperature_c  at least 8",
        "readings with temperature_c at least 9007199254740992",
        "readings with temperature_c at least -9007199254740992",
        "readings with temperature_c at least 99999999999999999999",
        "readings with temperature_c at least 8|door at least 1",
        "readings with Temperature at least 8",
        "readings with 1st at least 8",
        "readings with _a at least 8",
        "readings with kind at least 1",
        "readings with  at least 8",
        "reading with temperature_c at least 8",
        long.as_str(),
    ] {
        let rule = format!("// watches Rule: any reading\n// watches Rule: {stated}\n");
        for clause in ["Rule", "Other"] {
            let error = watches(&rule, clause).expect_err(stated);
            assert_eq!(error.code(), ErrorCode::Watches, "{stated}");
            assert!(error.to_string().contains("line 2 "), "{error}");
            for form in reading_watches_forms("<clause>") {
                assert!(error.to_string().contains(&form), "{error}");
            }
        }
    }

    let of_readings = ["any reading", "readings with temperature_c at least 8"];
    for reading in of_readings {
        for other in ["any category", "categories health"] {
            for (first, second) in [(reading, other), (other, reading)] {
                let rule = format!(
                    "// watches Rule: {first}\n// watches Other: any reading\n// watches Rule: {second}\n"
                );
                for clause in ["Rule", "Other", "Third"] {
                    let error = watches(&rule, clause).expect_err(&rule);
                    assert_eq!(error.code(), ErrorCode::Watches, "{rule}");
                    assert!(error.to_string().contains("line 3 "), "{error}");
                }
            }
        }
    }
}

#[test]
#[trace("FR-067-AC-6")]
fn the_forms_of_a_line_about_readings_are_read_back() {
    let [any, with] = reading_watches_forms("Rule");
    assert_eq!(any, "// watches Rule: any reading");
    assert!(watches(&with, "Rule").is_err(), "{with} is to be completed");
    let with = with.replace("<value>", "door").replace("<integer>", "1");
    assert_eq!(with, "// watches Rule: readings with door at least 1");
    for line in [any, with] {
        let read = watches(&line, "Rule").expect("a good line");
        let read = read.expect("a line for the clause");
        assert!(read.is_about_readings(), "{line}");
        assert!(read.is_reading_watched(|_| Some(1)), "{line}");
    }
}

#[test]
#[trace("FR-064-AC-18")]
fn the_line_for_a_clause_is_the_one_that_the_generator_writes() {
    for rule in RULES {
        let categories: &[&str] = if rule == REGULATED {
            &["personal", "health", "personal"]
        } else {
            &["health"]
        };
        let files = generated(report(), rule);
        let request: Value = serde_json::from_str(&files.request).expect("a JSON request");
        let clause = request["request"]["clauses"][0]["name"]
            .as_str()
            .expect("a clause");
        let line = watches_line(clause, categories).expect("a clause and its categories");
        assert_eq!(watches_lines(&files.rule), [line]);
    }

    let any = watches_line("Rule", &[]).expect("a clause");
    assert_eq!(any, "// watches Rule: any category");
    let of_any = watches(&any, "Rule").expect("a good line").expect("a line");
    assert!(of_any.is_watched(&[]));
    for category in CATEGORIES {
        let line = watches_line("Rule", &[category]).expect("a known category");
        let read = watches(&line, "Rule")
            .expect("a good line")
            .expect("a line");
        for other in CATEGORIES {
            assert_eq!(read.is_watched(&[other]), other == category, "{line}");
        }
    }

    for (clause, category) in [
        ("Rule", "Health"),
        ("Rule", ""),
        ("", "health"),
        ("A B", "health"),
    ] {
        let error = watches_line(clause, &[category]).expect_err(clause);
        assert_eq!(error.code(), ErrorCode::Watches, "{clause:?} {category:?}");
    }
}

/// Whether the rule about prompts, generated on `on`, holds the pseudonymize
/// safeguard of `SINK-PSEUDO`. The other sink with it stays in every case.
#[track_caller]
fn pseudonymizes(report: &str, on: Date) -> bool {
    let rule = generate(report, PROMPT, on).expect("a rule").rule;
    let both = rule.contains(r#"set["SINK-AUDIT-LOG", "SINK-PSEUDO"]"#);
    let other = rule.contains(r#"set["SINK-AUDIT-LOG"]"#);
    assert!(both != other, "{rule}");
    both
}

#[test]
#[trace("FR-064-AC-19")]
fn a_control_gives_a_safeguard_only_on_a_day_on_which_it_is_in_force() {
    let report = report_with_prompt_control(
        "status: approved\n\
         validity_interval: {start: \"2026-03-01T00:00:00Z\", end: \"2026-09-01T00:00:00Z\"}\n",
    );
    let parsed: Value = serde_json::from_str(&report).expect("a JSON report");
    let rules = parsed["rules"].as_array().expect("rules");
    let prompt = rules.iter().find(|rule| rule["name"] == PROMPT);
    assert_eq!(
        prompt.expect("the rule")["unless_any"][0]["path"][0]["require"],
        json!([
            {"field": "status", "none_of": ["rejected"]},
            {"field": "validity_interval", "in_effect": true},
        ])
    );
    for (on, in_force) in [
        (day(2026, Month::February, 28), false),
        (day(2026, Month::March, 1), true),
        (day(2026, Month::August, 31), true),
        (day(2026, Month::September, 1), false),
    ] {
        assert_eq!(pseudonymizes(&report, on), in_force, "{on}");
    }
}

#[test]
/// Provenance: PLAT-2701.
#[trace("FR-064-AC-19")]
fn a_control_that_does_not_protect_the_sink_gives_no_safeguard() {
    let mut report: Value =
        serde_json::from_str(&report_with_prompt_control("safeguards: [pseudonymize]\n"))
            .expect("a JSON report");
    let edges = facts(&mut report, "data_sink", "SINK-PSEUDO")["edges"]
        .as_array_mut()
        .expect("sink edges");
    let edge = edges
        .iter_mut()
        .find(|edge| edge["target"]["id"] == "CTRL-PSEUDO-PROMPT")
        .expect("the prompt control edge");
    edge["direction"] = json!("outgoing");

    assert!(!pseudonymizes(&report.to_string(), on()));
}

#[test]
/// Provenance: PLAT-2701.
#[trace("FR-064-AC-19")]
fn a_rejected_or_unreadable_control_gives_no_safeguard() {
    let rejected = report_with_prompt_control("status: Rejected\n");
    assert!(!pseudonymizes(&rejected, on()));

    let stated = |name: &str, value: Value| {
        edited(|report| facts(report, "control", "CTRL-PSEUDO-PROMPT")["fields"][name] = value)
    };
    let interval = |value| stated("validity_interval", value);
    for (report, in_force) in [
        (stated("status", json!("approved")), true),
        (stated("status", json!(" REJECTED ")), false),
        (stated("status", json!(["approved", "rejected"])), false),
        (stated("status", json!([])), false),
        (stated("status", json!(null)), false),
        (stated("status", json!("")), false),
        (interval(json!({"start": "2026-06-01"})), true),
        (
            interval(json!({"start": "2026-06-01T00:00:00+01:00"})),
            true,
        ),
        (
            interval(json!({"start": "2026-06-01T00:00:00-01:00"})),
            false,
        ),
        (
            interval(json!({"start": "2026-01-01", "end": "2026-06-02"})),
            true,
        ),
        (
            interval(json!({"start": "2026-01-01", "end": "2026-06-01T23:59:59Z"})),
            false,
        ),
        (interval(json!({"end": "2027-01-01"})), false),
        (
            interval(json!({"start": "2027-01-01", "end": "2026-01-01"})),
            false,
        ),
        (
            interval(json!({"start": "2026-01-01", "until": "2027-01-01"})),
            false,
        ),
        (interval(json!({"start": "2026-01-01 00:00:00Z"})), false),
        (interval(json!({"start": "soon"})), false),
        (interval(json!("2026-01-01")), false),
    ] {
        assert_eq!(pseudonymizes(&report, on()), in_force, "{report}");
    }
}

/// Each condition takes safeguards from the controls that pass its own tests, and a
/// write is allowed when one condition allows it.
#[test]
#[trace("FR-064-AC-19")]
fn each_condition_applies_its_own_tests() {
    let rejected = report_with_prompt_control("status: rejected\n");
    let mut report: Value = serde_json::from_str(&rejected).expect("a JSON report");
    let conditions = rule_of(&mut report, PROMPT)["unless_any"]
        .as_array_mut()
        .expect("conditions");
    conditions.push(safeguards(&["pseudonymize"]));
    assert!(pseudonymizes(&report.to_string(), on()));
}

#[test]
#[trace("FR-064-AC-20")]
fn a_test_that_the_generator_cannot_apply_is_refused() {
    let report = with_rule(PROMPT, |rule| {
        rule["match"][1]["any_path"][1][0]["require"] =
            json!([{"field": "status", "none_of": ["rejected"]}]);
    });
    let names = ["match[1]", "regulated_categories", "require"];
    assert_refused(&report, PROMPT, ErrorCode::Condition, &names);
    for test in [
        json!({"field": "status"}),
        json!({"field": "status", "none_of": []}),
        json!({"field": "status", "in_effect": false}),
        json!({"field": "status", "none_of": ["rejected"], "in_effect": true}),
        json!({"field": "status", "one_of": ["approved"]}),
    ] {
        let report = with_rule(PROMPT, |rule| {
            rule["unless_any"][0]["path"][0]["require"] = json!([test]);
        });
        assert_refused(&report, PROMPT, ErrorCode::Report, &[]);
    }
}
