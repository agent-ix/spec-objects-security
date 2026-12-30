//! The relation and flow rules of the module over small changes of the valid
//! corpus: how many findings a rule gives, which document each names, and what
//! takes the finding away.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use ix_trace_rs::trace;
use quire_rs::traceability::EvaluationDate;
use quire_rs::{BundlePosture, Registry, validate_bundle_at};
use serde_json::{Value, json};
use support::shipped::{manifest, models, object_type, strings};
use support::{
    copy_tree, corpus_findings, files, fixtures, members, module_args, quire, root, scratch,
    validate,
};

const STARTER: [&str; 6] = [
    "health-across-untrusted-boundary",
    "personal-across-untrusted-boundary",
    "regulated-data-to-uncovered-processor",
    "health-in-llm-prompt-or-tool-call",
    "health-in-log",
    "health-display-unvalidated",
];
const THREAT_MODEL: [&str; 3] = [
    "crossing-without-threat",
    "classified-sink-without-threat",
    "threat-without-treatment",
];

/// A corpus of its own that a test changes.
struct Corpus {
    root: PathBuf,
    members: Vec<(String, String)>,
}

impl Corpus {
    /// The valid corpus with some invalid cases laid over it.
    fn with(name: &str, cases: &[&str]) -> Self {
        let root = scratch(&format!("relations-{name}"));
        copy_tree(&fixtures().join("valid"), &root);
        for case in cases {
            copy_tree(&fixtures().join("invalid").join(case), &root);
        }
        let _ = fs::remove_file(root.join("expected-diagnostic.txt"));
        Self {
            root,
            members: members(),
        }
    }

    /// Only the named documents of the valid corpus.
    fn of(name: &str, documents: &[&str]) -> Self {
        let root = scratch(&format!("relations-{name}"));
        let corpus = Self {
            root,
            members: vec![("example-org/security-kb".into(), "security".into())],
        };
        for document in documents {
            corpus.write(document, &valid(document));
        }
        corpus
    }

    fn path(&self, document: &str) -> PathBuf {
        self.root.join("security/spec").join(document)
    }

    fn write(&self, document: &str, text: &str) {
        let path = self.path(document);
        fs::create_dir_all(path.parent().expect("a directory")).expect("create it");
        fs::write(path, text).expect("write a document");
    }

    fn read(&self, document: &str) -> String {
        let path = self.path(document);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    fn edit(&self, document: &str, from: &str, to: &str) {
        self.write(document, &replace(&self.read(document), from, to));
    }

    /// A new control that states one safeguard and has one edge.
    fn control(&self, id: &str, safeguard: &str, verb: &str, target: &str) {
        let text = valid("controls/CTRL-PSEUDO.md").replace("CTRL-PSEUDO", id);
        let text = replace(
            &text,
            "safeguards: [pseudonymize]",
            &format!("safeguards: [{safeguard}]"),
        );
        let text = replace(&text, "target: SINK-LOG", &format!("target: {target}"));
        let text = replace(&text, "type: protects", &format!("type: {verb}"));
        self.write(&format!("controls/{id}.md"), &text);
    }

    /// A new threat to one element.
    fn threat(&self, id: &str, target: &str) {
        let text = valid("threats/THREAT-SINK.md").replace("THREAT-SINK", id);
        let text = replace(
            &text,
            "target: SINK-LLM-COVERED",
            &format!("target: {target}"),
        );
        self.write(&format!("threats/{id}.md"), &text);
    }

    /// A new risk that arises from one threat.
    fn risk(&self, id: &str, threat: &str, decision: &str) {
        let text = valid("risks/RISK-ACCEPTED.md").replace("RISK-ACCEPTED", id);
        let text = replace(&text, "target: THREAT-SINK", &format!("target: {threat}"));
        let text = replace(
            &text,
            "decision: accepted",
            &format!("decision: {decision}"),
        );
        let text = if decision == "undecided" {
            replace(&text, "decided_by: \"C. Person\"\n", "")
        } else {
            text
        };
        self.write(&format!("risks/{id}.md"), &text);
    }

    fn run(&self, command: &[&str], more: &[&str]) -> Output {
        self.run_with(command, more, &module_args())
    }

    fn run_with(&self, command: &[&str], more: &[&str], modules: &[String]) -> Output {
        let mut quire = Command::new(quire());
        quire.args(command).args(more).args(modules);
        for (repo, dir) in &self.members {
            let dir = self.root.join(dir);
            quire.arg("--repo").arg(format!("{repo}={}", dir.display()));
        }
        quire.output().expect("run quire")
    }

    fn json(&self, command: &[&str]) -> Value {
        let output = self.run(command, &[]);
        assert!(output.status.success(), "{}", said(&output));
        serde_json::from_slice(&output.stdout).expect("a JSON report")
    }

    /// The flow report. A denial of error severity makes Quire exit with a failure.
    fn flow(&self) -> Value {
        let output = self.run(&["relations", "--flow", "--json"], &[]);
        let report: Value = serde_json::from_slice(&output.stdout)
            .unwrap_or_else(|why| panic!("{why}: {}", said(&output)));
        let errors = denials(&report)
            .iter()
            .any(|denial| denial["severity"] == "error");
        assert_eq!(!output.status.success(), errors, "{}", said(&output));
        report
    }

    /// The findings of `quire validate --okf` that carry one check.
    fn findings(&self, check: &str) -> Vec<String> {
        tagged(self, &self.run(&["validate", "--okf"], &[]), check)
    }
}

impl Drop for Corpus {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn valid(document: &str) -> String {
    let path = fixtures().join("valid/security/spec").join(document);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn replace(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from:?} in {text}");
    text.replacen(from, to, 1)
}

fn said(output: &Output) -> String {
    format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn tagged(corpus: &Corpus, output: &Output, check: &str) -> Vec<String> {
    let lines: Vec<String> = said(output).lines().map(str::to_string).collect();
    let tag = format!("[{check}]");
    corpus_findings(&lines, &corpus.root)
        .into_iter()
        .filter(|line| line.trim_end().ends_with(&tag))
        .collect()
}

/// The ids of the subjects that a report denies under one check.
fn denied(report: &Value, check: &str) -> Vec<String> {
    let mut subjects: Vec<String> = denials(report)
        .iter()
        .filter(|denial| denial["check"] == check)
        .map(|denial| denial["subject"]["id"].as_str().expect("an id").to_string())
        .collect();
    subjects.sort();
    subjects
}

fn denials(report: &Value) -> &Vec<Value> {
    report["denials"].as_array().expect("denials")
}

fn denial<'a>(report: &'a Value, check: &str) -> &'a Value {
    denials(report)
        .iter()
        .find(|denial| denial["check"] == check)
        .unwrap_or_else(|| panic!("no denial under {check}"))
}

fn rules(manifest: &Value) -> Vec<&Value> {
    let rules = manifest["traceability"]["flow_rules"].as_array();
    rules.expect("flow rules").iter().collect()
}

fn rule<'a>(manifest: &'a Value, name: &str) -> &'a Value {
    let found = rules(manifest)
        .into_iter()
        .find(|rule| rule["name"] == name);
    found.unwrap_or_else(|| panic!("no rule {name}"))
}

fn relation<'a>(manifest: &'a Value, name: &str) -> &'a Value {
    manifest["traceability"]["required_relations"]
        .as_array()
        .expect("required relations")
        .iter()
        .find(|relation| relation["name"] == name)
        .unwrap_or_else(|| panic!("no relation {name}"))
}

fn remediations(manifest: &Value) -> &Vec<Value> {
    let list = manifest["traceability"]["remediations"].as_array();
    list.expect("remediations")
}

fn names(list: &[Value]) -> Vec<&str> {
    list.iter()
        .map(|entry| entry["name"].as_str().expect("a name"))
        .collect()
}

/// The conditions of a rule, both those that must hold and those that excuse.
fn conditions(rule: &Value) -> Vec<&Value> {
    ["match", "unless_any"]
        .iter()
        .filter_map(|key| rule[*key].as_array())
        .flatten()
        .collect()
}

#[test]
#[trace("FR-025-AC-1", "FR-025-AC-2")]
fn health_data_over_an_untrusted_boundary_is_one_denial_that_names_its_parts() {
    let corpus = Corpus::with("health", &["flow-health-across-untrusted-boundary"]);
    let report = corpus.flow();
    let check = STARTER[0];
    assert_eq!(denied(&report, check), ["CONN-HEALTH"]);
    let denial = denial(&report, check);
    let matched = |kind: &str| denial["matched"][kind][0]["id"].clone();
    assert_eq!(matched("data_classification"), "RC-003");
    assert_eq!(matched("trust_boundary"), "BOUND-001");
    let offered = denial["remediations"].as_array().expect("remediations");
    assert_eq!(names(offered), ["encrypt-in-transit"]);

    corpus.control("CTRL-FIX", "encrypt-in-transit", "protects", "CONN-HEALTH");
    assert_eq!(denials(&corpus.flow()).len(), 0);
}

/// Each remediation that a denial offers is applied, one at a time.
#[test]
#[trace("FR-025-AC-5")]
fn each_starter_rule_denies_one_subject_until_an_offered_remediation_is_applied() {
    let passing = Corpus::with("pass", &[]).flow();
    for (check, case, document, subject) in [
        (
            STARTER[0],
            "flow-health-across-untrusted-boundary",
            "model/CONN-HEALTH.md",
            "CONN-HEALTH",
        ),
        (
            STARTER[1],
            "flow-personal-across-untrusted-boundary",
            "model/CONN-PERSONAL.md",
            "CONN-PERSONAL",
        ),
        (
            STARTER[2],
            "flow-regulated-data-to-uncovered-processor",
            "sinks/SINK-NEW-EXPORT.md",
            "SINK-NEW-EXPORT",
        ),
        (
            STARTER[3],
            "flow-health-in-llm-prompt",
            "sinks/SINK-NEW-LLM.md",
            "SINK-NEW-LLM",
        ),
        (
            STARTER[4],
            "flow-health-in-log",
            "sinks/SINK-NEW-LOG.md",
            "SINK-NEW-LOG",
        ),
        (
            STARTER[5],
            "flow-health-display-unvalidated",
            "sinks/SINK-NEW-UI.md",
            "SINK-NEW-UI",
        ),
    ] {
        assert_eq!(
            denied(&passing, check),
            [""; 0],
            "{check} on the valid corpus"
        );
        let failing = Corpus::with(check, &[case]);
        let report = failing.flow();
        assert_eq!(denied(&report, check), [subject], "{check}");
        let offered = denial(&report, check)["remediations"]
            .as_array()
            .expect("remediations");
        assert!(!offered.is_empty(), "{check}");
        let original = failing.read(document);
        for remediation in offered {
            let name = remediation["name"].as_str().expect("a name");
            let change = &remediation["change"];
            if let Some(added) = change.get("adds") {
                let value = added["value"].as_str().expect("a safeguard");
                failing.control("CTRL-FIX", value, "protects", subject);
            } else {
                assert_eq!(change["sets"]["field"], "processor_agreement", "{name}");
                failing.write(
                    document,
                    &replace(
                        &original,
                        "processor_agreement: not_covered",
                        "processor_agreement: covered",
                    ),
                );
            }
            assert_eq!(denied(&failing.flow(), check), [""; 0], "{check}, {name}");
            failing.write(document, &original);
            let _ = fs::remove_file(failing.path("controls/CTRL-FIX.md"));
        }
    }
}

/// A connection that brings `classification` to a sink.
fn feed(corpus: &Corpus, classification: &str, sink: &str) {
    let text = valid("model/CONN-STORE.md").replace("CONN-STORE", "CONN-FEED");
    let text = replace(
        &text,
        "target: RC-002",
        &format!("target: {classification}"),
    );
    let text = replace(&text, "target: SINK-DB", &format!("target: {sink}"));
    corpus.write("model/CONN-FEED.md", &text);
}

#[test]
#[trace("FR-025-AC-3", "FR-025-AC-4", "FR-025-AC-13")]
fn a_sink_is_judged_by_what_reaches_it_and_by_its_agreement() {
    let both = [STARTER[2], STARTER[3]];
    let prompt = Corpus::with("prompt", &["flow-health-in-llm-prompt"]);
    let document = "sinks/SINK-NEW-LLM.md";
    let report = prompt.flow();
    for check in both {
        assert_eq!(denied(&report, check), ["SINK-NEW-LLM"], "{check}");
    }
    let carries = "relationships:\n  - target: RC-003\n    type: carries\n";
    prompt.edit(document, carries, "");
    assert_eq!(denials(&prompt.flow()).len(), 0, "nothing reaches the sink");
    feed(&prompt, "RC-003", "SINK-NEW-LLM");
    let report = prompt.flow();
    for check in both {
        assert_eq!(
            denied(&report, check),
            ["SINK-NEW-LLM"],
            "{check}, by a connection"
        );
    }
    prompt.edit(document, "not_covered", "unknown");
    assert_eq!(denied(&prompt.flow(), STARTER[3]), ["SINK-NEW-LLM"]);
    prompt.edit(
        document,
        "processor_agreement: unknown",
        "processor_agreement: covered",
    );
    assert_eq!(denied(&prompt.flow(), STARTER[3]), [""; 0]);
    let log = Corpus::with("log", &["flow-health-in-log"]);
    let document = "sinks/SINK-NEW-LOG.md";
    log.edit(document, "target: RC-003", "target: RC-PERSONAL");
    let text = log.read(document);
    let stated = text
        .lines()
        .find(|line| line.starts_with("processor_agreement: "))
        .expect("an agreement");
    log.write(
        document,
        &replace(&text, stated, "processor_agreement: covered"),
    );
    assert_eq!(
        denials(&log.flow()).len(),
        0,
        "personal data under an agreement"
    );
    log.write(
        document,
        &replace(&text, stated, "processor_agreement: not_covered"),
    );
    let report = log.flow();
    assert_eq!(denied(&report, STARTER[2]), ["SINK-NEW-LOG"]);
    assert_eq!(denied(&report, STARTER[4]), [""; 0]);
}

/// A corpus with a crossing, a classification and a threat model, in which no
/// connection carries a classification and there is no sink and no threat.
#[test]
#[trace("FR-025-AC-6", "FR-027-AC-5")]
fn a_model_without_data_flow_gives_no_finding() {
    let corpus = Corpus::of(
        "no-flow",
        &[
            "trust_boundary.md",
            "classifications/valid-health-without-personal.md",
            "model/part_api.md",
        ],
    );
    let model = valid("threats/TM-002.md");
    let considers = "  - target: THREAT-SINK\n    type: considers\n";
    let model = replace(&model, considers, "");
    corpus.write(
        "TM.md",
        &replace(&model, "target: SINK-LLM-COVERED", "target: part_api"),
    );
    assert_eq!(denials(&corpus.flow()).len(), 0);
    let connection = valid("model/CONN-001.md");
    let carries = "  - target: CLASS-001\n    type: carries\n";
    corpus.write("model/CONN-001.md", &replace(&connection, carries, ""));
    let report = corpus.flow();
    for check in STARTER {
        assert_eq!(denied(&report, check), [""; 0], "{check}");
    }
}

/// `quire validate --okf` with a copy of this module that has one change.
fn validate_changed(name: &str, from: &str, to: &str) -> Output {
    let own = PathBuf::from(module_args().pop().expect("this module"));
    let dir = scratch(&format!("changed-{name}"));
    let copy = dir.join(own.file_name().expect("a name"));
    copy_tree(&own, &copy);
    let path = copy.join("manifest.yaml");
    let text = fs::read_to_string(&path).expect("the manifest");
    assert!(text.contains(from), "{from}");
    fs::write(&path, text.replacen(from, to, 1)).expect("write the manifest");
    let mut modules = module_args();
    modules.pop();
    modules.push(copy.display().to_string());
    let output = Corpus::with(name, &[]).run_with(&["validate", "--okf"], &[], &modules);
    let _ = fs::remove_dir_all(dir);
    output
}

fn assert_not_loaded(name: &str, from: &str, to: &str, parts: &[&str]) {
    let output = validate_changed(name, from, to);
    let said = said(&output);
    assert!(!output.status.success(), "{name}: {said}");
    assert!(
        said.lines().any(|line| {
            !line.starts_with("warning:") && parts.iter().all(|part| line.contains(part))
        }),
        "{name}: no line with {parts:?} in {said}"
    );
}

#[test]
#[trace("FR-025-AC-7", "FR-026-AC-9")]
fn a_rule_a_remediation_or_a_verb_that_is_not_known_is_an_error() {
    let same = validate_changed("same", "flow_rules:", "flow_rules:");
    assert!(same.status.success(), "{}", said(&same));
    assert_not_loaded(
        "category",
        "any_of: [health]",
        "any_of: [medical]",
        &["health-across-untrusted-boundary", "'medical'"],
    );
    assert_not_loaded(
        "safeguard",
        "value: encrypt-in-transit}",
        "value: encrypt-in-transt}",
        &[
            "remediations entry 'encrypt-in-transit'",
            "'encrypt-in-transt'",
        ],
    );
    let text = fs::read_to_string(root().join("spec_objects_security/manifest.yaml"));
    let text = text.expect("the manifest");
    for verb in ["scopes", "considers"] {
        let line = text
            .lines()
            .find(|line| line.starts_with(&format!("  {verb}: ")))
            .expect("the declared verb");
        let quoted = format!("'{verb}'");
        assert_not_loaded(
            verb,
            &format!("{line}\n"),
            "",
            &["unknown edge verb", &quoted],
        );
    }
}

#[test]
#[trace("FR-025-AC-9")]
fn a_control_may_protect_a_connection_or_a_sink() {
    let manifest = manifest();
    let control = object_type(&manifest, "control");
    let protects = strings(&control["allowed_links"]["protects"]);
    for kind in ["connection", "data_sink"] {
        assert!(protects.contains(&kind), "{kind}");
    }
    let locator = &support::shipped::locators(control)["safeguards"];
    assert_eq!(locator["required"], false);
    assert!(locator.get("multiple").is_none_or(|many| many == false));
    let template = root().join("spec_objects_security/templates/control.md");
    let template = fs::read_to_string(template).expect("the template");
    assert!(
        template
            .lines()
            .any(|line| line.starts_with("safeguards: ["))
    );

    let corpus = Corpus::with("protects", &[]);
    corpus.control(
        "CTRL-CONNECTION",
        "encrypt-in-transit",
        "protects",
        "CONN-001",
    );
    corpus.control("CTRL-SINK", "pseudonymize", "protects", "SINK-LOG");
    let output = corpus.run(&["validate", "--okf"], &[]);
    assert!(output.status.success(), "{}", said(&output));
    assert!(!said(&output).contains("CTRL-"), "{}", said(&output));
}

#[test]
#[trace("FR-025-AC-10", "FR-025-AC-12")]
fn each_starter_rule_names_remediations_that_would_excuse_it() {
    let (manifest, models) = (manifest(), models());
    let safeguards = strings(&models["Safeguard"]["enum"]);
    assert_eq!(safeguards.len(), 7);
    let list = remediations(&manifest);
    let mut expected = safeguards.clone();
    expected.extend(["obtain-processor-agreement", "remove-from-sink"]);
    assert_eq!(names(list), expected);
    for (remediation, value) in list.iter().zip(&safeguards) {
        let adds = json!({
            "edge": "protects",
            "direction": "incoming",
            "from": "control",
            "field": "safeguards",
            "value": value,
        });
        assert_eq!(remediation["adds"], adds);
    }
    let sets = json!({ "field": "processor_agreement", "value": "covered" });
    assert_eq!(list[7]["sets"], sets);
    let removes = json!({ "edge": "delivers_to", "direction": "incoming" });
    assert_eq!(list[8]["removes"], removes);

    for name in STARTER {
        let rule = rule(&manifest, name);
        assert_eq!(rule["check"], name);
        let rationale = rule["rationale"].as_str().expect("a rationale");
        assert!(!rationale.trim().is_empty(), "{name}");
        let excuses = rule["unless_any"].as_array().expect("excuses");
        for offered in strings(&rule["remediations"]) {
            let remediation = list
                .iter()
                .find(|entry| entry["name"] == offered)
                .unwrap_or_else(|| panic!("{name}: no remediation {offered}"));
            let (change, steps) = match remediation.get("adds") {
                Some(adds) => (adds, 1),
                None => (&remediation["sets"], 0),
            };
            assert!(change.is_object(), "{name}: {offered}");
            let excused = excuses.iter().any(|excuse| {
                let path = excuse["path"].as_array().expect("a path");
                path.len() == steps
                    && excuse["field"] == change["field"]
                    && strings(&excuse["any_of"])
                        .contains(&change["value"].as_str().expect("a value"))
                    && path.iter().all(|step| {
                        step["edge"] == change["edge"]
                            && step["direction"] == change["direction"]
                            && step["to"] == json!([change["from"]])
                    })
            });
            assert!(excused, "{name}: {offered}");
        }
    }
}

#[test]
#[trace("FR-027-AC-1", "NFR-005-AC-2")]
fn a_scoped_crossing_of_classified_data_needs_a_threat_to_itself() {
    let check = THREAT_MODEL[0];
    let case = "threat-model-crossing-without-threat";
    let document = "model/CONN-UNTHREATENED.md";
    let corpus = Corpus::with("crossing", &[case]);
    let report = corpus.flow();
    assert_eq!(denied(&report, check), ["CONN-UNTHREATENED"]);
    for other in &THREAT_MODEL[1..] {
        assert_eq!(denied(&report, other), [""; 0], "{other}");
    }
    // The module adds no record of its own.
    let ids = |report: &Value, kind: &str| -> BTreeSet<String> {
        let facts = report["facts"][kind].as_array();
        facts
            .unwrap_or_else(|| panic!("no facts of {kind}"))
            .iter()
            .map(|fact| fact["id"].as_str().expect("an id").to_string())
            .collect()
    };
    let before = Corpus::with("no-crossing", &[]).flow();
    for kind in ["threat", "risk"] {
        assert_eq!(ids(&report, kind), ids(&before, kind), "{kind}");
    }
    let considers = |report: &Value| report["facts"].to_string().matches("\"considers\"").count();
    assert_eq!(considers(&report), considers(&before));

    corpus.threat("THREAT-BOUNDARY", "BOUND-001");
    assert_eq!(denied(&corpus.flow(), check), ["CONN-UNTHREATENED"]);
    corpus.threat("THREAT-CROSSING", "CONN-UNTHREATENED");
    assert_eq!(denied(&corpus.flow(), check), [""; 0]);

    let corpus = Corpus::with("no-boundary", &[case]);
    let original = corpus.read(document);
    for part in [
        "  - target: BOUND-001\n    type: crosses\n",
        "  - target: RC-002\n    type: carries\n",
    ] {
        corpus.write(document, &replace(&original, part, ""));
        assert_eq!(denied(&corpus.flow(), check), [""; 0], "without {part}");
    }
}

#[test]
#[trace("FR-027-AC-2")]
fn a_scoped_sink_of_classified_data_needs_a_threat() {
    let check = THREAT_MODEL[1];
    for (case, subject) in [
        ("threat-model-classified-sink-via-connection", "SINK-DB"),
        ("threat-model-classified-sink-without-threat", "SINK-LOG"),
    ] {
        let corpus = Corpus::with(case, &[case]);
        assert_eq!(denied(&corpus.flow(), check), [subject], "{case}");
        corpus.threat("THREAT-NEW", subject);
        assert_eq!(denied(&corpus.flow(), check), [""; 0], "{case}");
    }
}

#[test]
#[trace("FR-027-AC-3", "FR-027-AC-4")]
fn a_considered_threat_needs_a_control_or_an_accepted_risk() {
    let check = THREAT_MODEL[2];
    let subject = "THREAT-UNASSESSED";
    let corpus = Corpus::with("treatment", &["threat-model-threat-without-treatment"]);
    assert_eq!(denied(&corpus.flow(), check), [subject]);
    for (decision, expected) in [
        ("undecided", &[subject][..]),
        ("not_accepted", &[subject]),
        ("accepted", &[]),
    ] {
        corpus.risk("RISK-NEW", subject, decision);
        assert_eq!(denied(&corpus.flow(), check), expected, "{decision}");
    }
    fs::remove_file(corpus.path("risks/RISK-NEW.md")).expect("remove the risk");
    corpus.control("CTRL-NEW", "pseudonymize", "mitigates", subject);
    assert_eq!(denied(&corpus.flow(), check), [""; 0]);
}

#[test]
#[trace("FR-027-AC-5")]
fn without_a_threat_model_no_threat_model_check_speaks() {
    let corpus = Corpus::with(
        "no-threat-model",
        &[
            "threat-model-crossing-without-threat",
            "threat-model-classified-sink-without-threat",
            "threat-model-threat-without-treatment",
        ],
    );
    let report = corpus.flow();
    for check in THREAT_MODEL {
        assert_eq!(denied(&report, check).len(), 1, "{check}");
    }
    let mut removed = 0;
    for path in files(&corpus.root) {
        let path = corpus.root.join(path);
        let text = fs::read(&path).expect("a file");
        if String::from_utf8_lossy(&text).contains("\ntype: threat_model\n") {
            fs::remove_file(path).expect("remove a threat model");
            removed += 1;
        }
    }
    assert!(removed > 3, "{removed}");
    let report = corpus.flow();
    for check in THREAT_MODEL {
        assert_eq!(denied(&report, check), [""; 0], "{check}");
    }
}

#[test]
#[trace("FR-026-AC-5", "FR-027-AC-7")]
fn a_threat_and_a_threat_model_link_to_their_own_kinds_only() {
    let kinds = [
        "asset",
        "attack_surface",
        "connection",
        "data_sink",
        "trust_boundary",
        "assessable",
    ];
    let manifest = manifest();
    let threatens = &object_type(&manifest, "threat")["allowed_links"]["threatens"];
    assert_eq!(threatens, &json!(kinds));

    let corpus = Corpus::with("links", &[]);
    for (number, target) in ["ASSET-001", "SURF-001", "CONN-001", "SINK-LOG", "BOUND-001"]
        .iter()
        .enumerate()
    {
        corpus.threat(&format!("THREAT-GOOD{number}"), target);
    }
    corpus.threat("THREAT-BAD", "RISK-001");
    let model = valid("threats/TM-002.md");
    let considers = "  - target: THREAT-SINK\n    type: considers\n";
    let scopes = "  - target: SINK-LLM-COVERED\n    type: scopes\n";
    let good = replace(&model, considers, "").replace("TM-002", "TM-GOOD");
    corpus.write("threats/TM-GOOD.md", &good);
    let bad = replace(
        &model,
        considers,
        "  - target: CTRL-001\n    type: considers\n",
    );
    let bad = replace(&bad, scopes, "  - target: RISK-001\n    type: scopes\n");
    corpus.write("threats/TM-BAD.md", &bad.replace("TM-002", "TM-BAD"));

    let output = corpus.run(&["validate", "--okf"], &[]);
    let refused = tagged(&corpus, &output, "disallowed-edge-target");
    let expected = [
        ("THREAT-BAD.md", "'threatens'", "'risk'"),
        ("TM-BAD.md", "'scopes'", "'risk'"),
        ("TM-BAD.md", "'considers'", "'control'"),
    ];
    assert_eq!(refused.len(), expected.len(), "{refused:#?}");
    for (document, verb, kind) in expected {
        assert!(
            refused.iter().any(|line| [document, verb, kind]
                .iter()
                .all(|part| line.contains(part))),
            "{document} {verb} {kind}: {refused:#?}"
        );
    }
    assert!(!said(&output).contains("GOOD"), "{}", said(&output));
}

#[test]
#[trace("FR-027-AC-8")]
fn the_threat_model_rules_say_why_and_offer_no_remediation() {
    let (manifest, models) = (manifest(), models());
    assert_eq!(remediations(&manifest).len(), 9);
    for name in THREAT_MODEL {
        let rule = rule(&manifest, name);
        assert_eq!(rule["check"], name);
        assert!(
            !rule["rationale"]
                .as_str()
                .expect("a rationale")
                .trim()
                .is_empty()
        );
        assert!(rule.get("remediations").is_none(), "{name}");
        let severity = &manifest["grammar_severity"][format!("trace:{name}")];
        assert_eq!(severity, "error", "{name}");
        for condition in conditions(rule) {
            if condition.get("present").is_some() {
                assert_eq!(condition["field"], "id", "{name}: {condition}");
            } else {
                assert_eq!(condition["field"], "decision", "{name}: {condition}");
                let members = strings(&models["RiskDecision"]["enum"]);
                for value in strings(&condition["any_of"]) {
                    assert!(members.contains(&value), "{name}: {value}");
                }
            }
        }
    }
    assert_eq!(strings(&models["RiskDecision"]["enum"]).len(), 3);
    for key in ["decision", "decided_by"] {
        let property = &models["Risk"]["properties"][key];
        assert!(property.is_object(), "{key}");
        assert!(property.get("default").is_none(), "{key}");
    }
}

#[test]
#[trace("FR-027-AC-10")]
fn an_accepted_risk_needs_no_treatment_and_any_other_does() {
    let manifest = manifest();
    let relations = manifest["traceability"]["required_relations"].as_array();
    assert!(!names(relations.expect("relations")).contains(&"threat-has-control"));
    let corpus = Corpus::with("untreated", &["threat-model-threat-without-treatment"]);
    for (decision, expected) in [("accepted", 0), ("undecided", 1), ("not_accepted", 1)] {
        corpus.risk("RISK-NEW", "THREAT-UNASSESSED", decision);
        let output = corpus.run(&["validate", "--okf"], &[]);
        assert!(!said(&output).contains("uncontrolled-threat"), "{decision}");
        let untreated = tagged(&corpus, &output, "untreated-risk");
        assert_eq!(untreated.len(), expected, "{decision}: {untreated:#?}");
        assert!(
            untreated.iter().all(|line| line.contains("'RISK-NEW'")),
            "{untreated:#?}"
        );
    }
}

#[test]
#[trace("NFR-005-AC-3")]
fn no_rule_reads_a_likelihood_and_no_report_holds_a_score() {
    let case = Corpus::with("no-decision", &["risk-without-decision"]);
    let output = case.run(&["validate", "--okf", "--strict"], &[]);
    assert!(!output.status.success());
    let stated = said(&output);
    assert!(
        stated.contains("required 'decision' (frontmatter_field(decision)) is missing"),
        "{stated}"
    );

    let manifest = manifest();
    for rule in rules(&manifest) {
        for condition in conditions(rule) {
            let field = condition["field"].as_str().expect("a field");
            assert!(!["likelihood", "impact"].contains(&field), "{rule}");
        }
    }
    let corpus = Corpus::with("score", &[]);
    let reports = [corpus.flow(), corpus.json(&["relations", "--json"])];
    for report in &reports {
        let text = report.to_string();
        assert!(text.contains("RISK-001"), "a risk is in the report");
        for word in ["score", "likelihood", "impact"] {
            assert!(!text.contains(&format!("{word}\":")), "{word}");
        }
    }
}

#[test]
#[trace("FR-028-AC-5")]
fn an_activity_scopes_a_connection_a_sink_or_a_part() {
    let check = "processing-activity-scopes-nothing";
    let corpus = Corpus::with("activity", &[check]);
    let found = corpus.findings(check);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].starts_with("warning: "), "{found:#?}");
    for part in ["processing_activity.md", "'PA-001'"] {
        assert!(found[0].contains(part), "{found:#?}");
    }
    let activity = valid("processing_activity.md");
    for target in ["CONN-001", "SINK-LOG", "part_api"] {
        corpus.write(
            "processing_activity.md",
            &replace(&activity, "target: CONN-001", &format!("target: {target}")),
        );
        let output = corpus.run(&["validate", "--okf"], &[]);
        assert!(output.status.success(), "{target}: {}", said(&output));
        assert!(
            !said(&output).contains("processing_activity.md"),
            "{target}"
        );
    }
}

#[test]
#[trace("FR-008-AC-1", "FR-008-AC-2", "FR-008-AC-5", "FR-008-AC-6")]
fn a_security_requirement_that_mitigates_nothing_is_one_warning() {
    let check = "unjustified-security-nfr";
    let corpus = Corpus::with("nfr", &["nfr-security-without-mitigates"]);
    let output = corpus.run(&["validate", "--okf"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", said(&output));
    let found = tagged(&corpus, &output, check);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("'NFR-001'") && found[0].contains("'security'"),
        "{found:#?}"
    );

    let strict = corpus.run(&["validate", "--okf"], &["--strict"]);
    assert_eq!(strict.status.code(), Some(3), "{}", said(&strict));
    let found = tagged(&corpus, &strict, check);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].starts_with("warning: "), "{found:#?}");

    let severity = format!("trace:{check}=error");
    let promoted = corpus.run(&["validate", "--okf"], &["--severity", &severity]);
    assert!(!promoted.status.success(), "{}", said(&promoted));
    let found = tagged(&corpus, &promoted, check);
    assert!(
        found.len() == 1 && !found[0].starts_with("warning: "),
        "{found:#?}"
    );

    let manifest = manifest();
    let declared = json!({
        "name": "security-nfr-has-mitigation-target",
        "from": "NFR",
        "where": { "field": "quality_attribute", "values": ["security"] },
        "edges": ["mitigates"],
        "to": ["threat", "risk"],
        "direction": "outgoing",
        "check": check,
    });
    assert_eq!(
        relation(&manifest, "security-nfr-has-mitigation-target"),
        &declared
    );
    assert_eq!(relation(&manifest, "risk-has-treatment")["to"], json!([]));
}

/// The edges that Quire extracts from a document of the corpus.
fn edges(corpus: &Corpus, document: &str) -> Vec<Value> {
    let path = corpus.path(document).display().to_string();
    let report = corpus.json(&["extract", &path, "--semantic"]);
    report["edges"].as_array().expect("edges").clone()
}

/// The component record with or without a `serves` key and a link in its text.
fn component(serves: bool, link: bool) -> String {
    let good = valid("soup_record.md");
    let key = "serves:\n  - ix://example-org/security-kb/FR-001\n";
    let text = "The token API uses this client; it serves\n[FR-001](ix://example-org/security-kb/FR-001).\n";
    let good = if serves {
        good
    } else {
        replace(&good, key, "")
    };
    if link { good } else { replace(&good, text, "") }
}

/// How a component states the requirement that it serves.
#[derive(Clone, Copy, Debug)]
enum Stated {
    Key,
    Link,
}

/// The component record that states one target, in `serves` only or in a link only.
fn serving(stated: Stated, target: &str) -> String {
    let text = match stated {
        Stated::Key => component(true, false),
        Stated::Link => component(false, true),
    };
    replace(&text, "ix://example-org/security-kb/FR-001", target)
}

#[test]
#[trace("FR-013-AC-1", "FR-013-AC-2")]
fn a_component_that_serves_nothing_is_one_finding() {
    let manifest = manifest();
    assert!(
        object_type(&manifest, "soup_record")
            .get("allowed_links")
            .is_none()
    );
    assert_eq!(
        object_type(&manifest, "soup_record")["body_extraction"]["emit_edges"],
        json!([{
            "type": "references",
            "target": {"from": "frontmatter_field", "path": ["serves"], "required": false},
        }])
    );
    let relation = relation(&manifest, "soup-record-serves-requirement");
    for (key, value) in [
        ("from", json!("soup_record")),
        ("edges", json!(["references"])),
        ("to", json!(["FR", "NFR", "StR"])),
        ("direction", json!("outgoing")),
        ("check", json!("soup-serves-no-requirement")),
    ] {
        assert_eq!(relation[key], value, "{key}");
    }
    let corpus = Corpus::with("serves", &[]);
    corpus.write("soup_record.md", &component(false, false));
    let check = "soup-serves-no-requirement";
    let output = corpus.run(&["validate", "--okf"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", said(&output));
    let found = tagged(&corpus, &output, check);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("'SOUP-001'"), "{found:#?}");
}

#[test]
#[trace("FR-013-AC-3")]
fn the_serves_key_alone_satisfies_the_relation() {
    let check = "soup-serves-no-requirement";
    let corpus = Corpus::with("serves-only", &[]);
    for target in [
        "ix://example-org/security-kb/FR-001",
        "ix://example-org/security-kb/NFR-001",
    ] {
        corpus.write("soup_record.md", &serving(Stated::Key, target));
        assert_eq!(corpus.findings(check), [""; 0], "{target}");
    }
}

#[test]
#[trace("FR-013-AC-6")]
fn the_serves_key_is_listed_by_quire_extract() {
    let template = root().join("spec_objects_security/templates/soup_record.md");
    let template = fs::read_to_string(template).expect("the template");
    assert!(!template.lines().any(|line| line.starts_with("serves:")));

    let corpus = Corpus::with("serves-extract", &[]);
    corpus.write(
        "soup_record.md",
        &serving(Stated::Key, "ix://example-org/security-kb/FR-001"),
    );
    let edges = edges(&corpus, "soup_record.md");
    assert!(
        edges.contains(&json!({"type": "references", "target": "FR-001"})),
        "{edges:?}"
    );
}

/// `serves` alone gives the same number of findings as a link alone.
#[test]
#[trace("FR-013-AC-4", "FR-013-AC-7")]
fn the_serves_key_counts_for_a_requirement_that_is_loaded() {
    let check = "soup-serves-no-requirement";
    let corpus = Corpus::with("serves-target", &[]);
    for (target, count) in [
        ("ix://example-org/shared-kb/FR-100", 0),
        ("ix://example-org/shared-kb/FR-101", 0),
        ("ix://example-org/security-kb/NFR-001", 0),
        ("ix://example-org/security-kb/THREAT-001", 1),
        ("ix://example-org/security-kb/FR-404", 1),
    ] {
        for stated in [Stated::Link, Stated::Key] {
            corpus.write("soup_record.md", &serving(stated, target));
            let found = corpus.findings(check);
            assert_eq!(found.len(), count, "{stated:?} {target}: {found:#?}");
        }
    }
}

/// The rows of one relation, as `id` and `state`, with the ids that satisfy it.
fn rows(report: &Value, name: &str) -> Vec<(String, String, Vec<String>)> {
    let relation = report["relations"]
        .as_array()
        .expect("relations")
        .iter()
        .find(|relation| relation["name"] == name)
        .unwrap_or_else(|| panic!("no relation {name}"));
    let id = |value: &Value| value["id"].as_str().expect("an id").to_string();
    let mut rows: Vec<_> = relation["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .map(|row| {
            let linked = row["linked"].as_array().expect("linked");
            let state = row["state"].as_str().expect("a state").to_string();
            (id(&row["document"]), state, linked.iter().map(id).collect())
        })
        .collect();
    rows.sort();
    rows
}

fn row(report: &Value, relation: &str, id: &str) -> (String, Vec<String>) {
    rows(report, relation)
        .into_iter()
        .find(|row| row.0 == id)
        .map(|(_, state, linked)| (state, linked))
        .unwrap_or_else(|| panic!("no row of {id} in {relation}"))
}

const FR_ROWS: &str = "fr-has-soup-requirements";
const NFR_ROWS: &str = "nfr-has-soup-requirements";
const FR_CHECK: &str = "fr-without-soup-requirements";
const NFR_CHECK: &str = "nfr-without-soup-requirements";

fn covered(by: &str) -> (String, Vec<String>) {
    ("covered".into(), vec![by.into()])
}

fn uncovered() -> (String, Vec<String>) {
    ("uncovered".into(), Vec::new())
}

#[test]
#[trace("FR-030-AC-1", "FR-030-AC-7", "FR-030-AC-11")]
fn two_relations_ask_for_requirements_on_a_component() {
    let manifest = manifest();
    let verb = &manifest["edge_types"]["soup_requirement_for"];
    assert_eq!(verb["inverse"], "has_soup_requirement");
    assert_eq!(verb["category"], "traceability");
    for (name, from, check) in [(FR_ROWS, "FR", FR_CHECK), (NFR_ROWS, "NFR", NFR_CHECK)] {
        let expected = json!({
            "name": name,
            "from": from,
            "edges": ["soup_requirement_for"],
            "to": ["FR", "NFR"],
            "direction": "incoming",
            "check": check,
            "when_any": [
                { "verb": "references", "direction": "incoming", "other": ["soup_record"] }
            ],
        });
        assert_eq!(relation(&manifest, name), &expected);
    }
    let design = &manifest["traceability"]["design_relations"];
    assert_eq!(design, &json!([FR_ROWS, NFR_ROWS]));
    relation(&manifest, "soup-record-serves-requirement");
    assert!(
        object_type(&manifest, "soup_record")
            .get("allowed_links")
            .is_none()
    );
}

/// The components of the valid corpus serve FR-001, FR-004, FR-100 and NFR-004.
#[test]
#[trace("FR-030-AC-2", "FR-030-AC-3", "FR-030-AC-4", "FR-030-AC-5")]
fn a_served_functional_requirement_needs_a_statement_on_its_component() {
    let corpus = Corpus::with("fr", &["soup-requirements-fr-uncovered"]);
    let relations = ["relations", "--json"];
    let report = corpus.json(&relations);
    let ids =
        |name: &str| -> Vec<String> { rows(&report, name).into_iter().map(|row| row.0).collect() };
    assert_eq!(ids(FR_ROWS), ["FR-001", "FR-004", "FR-100"], "served only");
    assert_eq!(ids(NFR_ROWS), ["NFR-004"], "served only");
    assert_eq!(row(&report, FR_ROWS, "FR-001"), uncovered());
    let found = corpus.findings(FR_CHECK);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("'FR-001'"), "{found:#?}");

    // Other edges, and an edge from a document of another kind, say nothing.
    let other = "requirements/FR-005.md";
    let plain = corpus.read(other);
    let edge = |verb: &str| {
        let line = "\ntype: FR\n";
        let target = "ix://example-org/security-kb/FR-001";
        let more = format!("{line}relationships:\n  - target: {target}\n    type: {verb}\n");
        replace(&plain, line, &more)
    };
    for verb in ["references", "satisfies"] {
        corpus.write(other, &edge(verb));
        let report = corpus.json(&relations);
        assert_eq!(row(&report, FR_ROWS, "FR-001"), uncovered(), "{verb}");
    }
    corpus.write(other, &plain);
    let decision = corpus.read("requirements/ADR-001.md");
    let first = "- target: ix://example-org/security-kb/FR-001\n  type: realizes_requirement\n";
    let more = format!(
        "{first}- target: ix://example-org/security-kb/FR-001\n  type: soup_requirement_for\n"
    );
    corpus.write("requirements/ADR-001.md", &replace(&decision, first, &more));
    let report = corpus.json(&relations);
    assert_eq!(row(&report, FR_ROWS, "FR-001"), uncovered(), "another kind");
    corpus.write("requirements/ADR-001.md", &decision);

    // A statement by an FR, by an NFR, and by the served requirement itself.
    corpus.write(other, &edge("soup_requirement_for"));
    let report = corpus.json(&relations);
    assert_eq!(row(&report, FR_ROWS, "FR-001"), covered("FR-005"));
    assert_eq!(corpus.findings(FR_CHECK), [""; 0]);
    corpus.write(other, &plain);

    let target = "  - target: ix://example-org/security-kb/THREAT-001\n    type: mitigates\n";
    let statement =
        "  - target: ix://example-org/security-kb/FR-001\n    type: soup_requirement_for\n";
    let nfr = corpus.read("requirements/NFR-001.md");
    corpus.write(
        "requirements/NFR-001.md",
        &replace(&nfr, target, &format!("{target}{statement}")),
    );
    let report = corpus.json(&relations);
    assert_eq!(row(&report, FR_ROWS, "FR-001"), covered("NFR-001"));
    corpus.write("requirements/NFR-001.md", &nfr);

    let inverse = "\ntype: FR\nrelationships:\n  - target: ix://example-org/security-kb/FR-005\n    type: has_soup_requirement\n";
    corpus.edit("requirements/FR-001.md", "\ntype: FR\n", inverse);
    let report = corpus.json(&relations);
    assert_eq!(row(&report, FR_ROWS, "FR-001"), covered("FR-005"));
    let output = corpus.run(&["validate", "--okf"], &[]);
    assert_eq!(tagged(&corpus, &output, FR_CHECK), [""; 0]);
    assert_eq!(tagged(&corpus, &output, "disallowed-edge-type"), [""; 0]);
}

#[test]
#[trace("FR-030-AC-10")]
fn a_link_in_the_text_of_a_component_asks_for_a_statement_too() {
    let corpus = Corpus::with("link", &[]);
    let listed = "[FR-001](ix://example-org/security-kb/FR-001)";
    let other = "[FR-003](ix://example-org/security-kb/FR-003)";
    let text = component(true, true).replace(listed, other);
    assert!(text.contains(other) && !text.contains("  - ix://example-org/security-kb/FR-003"));
    corpus.write("soup_record.md", &text);
    let report = corpus.json(&["relations", "--json"]);
    assert_eq!(row(&report, FR_ROWS, "FR-003"), uncovered());
}

/// `serves` alone puts a requirement in scope, as a link alone does.
#[test]
#[trace("FR-030-AC-2", "FR-030-AC-9")]
fn the_serves_key_alone_asks_for_a_statement() {
    for (repo, id, relation, check) in [
        ("security-kb", "FR-003", FR_ROWS, FR_CHECK),
        ("security-kb", "NFR-001", NFR_ROWS, NFR_CHECK),
        ("shared-kb", "FR-101", FR_ROWS, FR_CHECK),
    ] {
        let corpus = Corpus::with(&format!("serves-only-{id}"), &[]);
        let quoted = format!("'{id}'");
        let named = || {
            let found = corpus.findings(check);
            found.iter().filter(|line| line.contains(&quoted)).count()
        };
        assert_eq!(named(), 0, "{id} before");
        let target = format!("ix://example-org/{repo}/{id}");
        let mut by_link = None;
        for stated in [Stated::Link, Stated::Key] {
            corpus.write("soup_record.md", &serving(stated, &target));
            let report = corpus.json(&["relations", "--json"]);
            let state = row(&report, relation, id);
            assert_eq!(state, uncovered(), "{stated:?} {id}");
            assert_eq!(named(), 1, "{stated:?} {id}");
            let read = (corpus.findings(check), rows(&report, relation));
            assert_eq!(by_link.get_or_insert_with(|| read.clone()), &read, "{id}");
        }
    }
}

#[test]
#[trace("FR-030-AC-11")]
fn the_design_matrix_appends_soup_relations_after_architecture() {
    let corpus = Corpus::with("design-matrix", &["soup-requirements-fr-uncovered"]);
    let available = module_args();
    let registry_modules: Vec<&Path> = available
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| Path::new(&pair[1]))
        .collect();
    let registry = Registry::load_module_set(&registry_modules).expect("load the modules");
    assert_eq!(
        registry
            .traceability()
            .expect("the modules have traceability")
            .design_relations,
        [
            "fr-has-design-element",
            "nfr-has-design-element",
            "fr-has-segregation",
            "nfr-has-segregation",
            FR_ROWS,
            NFR_ROWS,
        ],
        "the joined design sections follow the declared relation order"
    );

    let mut modules = Vec::new();
    for pair in available.as_chunks::<2>().0 {
        if pair[1].ends_with("spec-objects-architecture") {
            modules.extend(pair.iter().cloned());
        }
    }
    assert_eq!(modules.len(), 2, "the architecture module is installed");
    modules.extend([
        "--module".to_string(),
        root().join("spec_objects_security").display().to_string(),
    ]);

    let output = corpus.run_with(
        &[
            "--diagnostics-format",
            "json",
            "matrix",
            "--format",
            "json",
            "--strict",
        ],
        &[],
        &modules,
    );
    assert_eq!(output.status.code(), Some(1), "{}", said(&output));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.lines().any(|line| {
            line.contains("security-kb")
                && line.contains("FR-001")
                && line.contains("fr-without-soup-requirements")
        }),
        "{stderr}"
    );

    let report: Value = serde_json::from_slice(&output.stdout).expect("a design matrix");
    let entries = report["coverage_matrix"]["entries"]
        .as_array()
        .expect("matrix entries");
    let design = |id: &str| {
        entries
            .iter()
            .find(|entry| entry["repo"] == "example-org/security-kb" && entry["id"] == id)
            .unwrap_or_else(|| panic!("no security-kb {id} matrix entry"))["design"]
            .as_array()
            .unwrap_or_else(|| panic!("no design blocks for {id}"))
            .iter()
            .collect::<Vec<_>>()
    };
    let fr = design("FR-001");
    assert_eq!(
        fr.iter()
            .map(|block| block["relation"].as_str().expect("relation name"))
            .collect::<Vec<_>>(),
        ["fr-has-design-element", "fr-has-soup-requirements"]
    );
    assert_eq!(fr[1]["state"], "uncovered");

    let nfr = design("NFR-004");
    assert_eq!(
        nfr.iter()
            .map(|block| block["relation"].as_str().expect("relation name"))
            .collect::<Vec<_>>(),
        ["nfr-has-design-element", "nfr-has-soup-requirements"]
    );

    let outside_names = design("FR-003");
    let outside_names = outside_names
        .iter()
        .map(|block| block["relation"].as_str().expect("relation name"))
        .collect::<Vec<_>>();
    assert_eq!(
        outside_names,
        ["fr-has-design-element", "fr-has-segregation"]
    );
}

#[test]
#[trace("FR-030-AC-9")]
fn a_served_quality_requirement_needs_a_statement_too() {
    let corpus = Corpus::with("nfr-soup", &["soup-requirements-nfr-uncovered"]);
    let relations = ["relations", "--json"];
    let report = corpus.json(&relations);
    assert_eq!(row(&report, NFR_ROWS, "NFR-004"), uncovered());
    let found = corpus.findings(NFR_CHECK);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("'NFR-004'"), "{found:#?}");

    for (level, success, count) in [("error", false, 1), ("off", true, 0)] {
        let severity = format!("trace:{NFR_CHECK}={level}");
        let output = corpus.run(&["validate", "--okf"], &["--severity", &severity]);
        assert_eq!(
            output.status.success(),
            success,
            "{level}: {}",
            said(&output)
        );
        assert_eq!(tagged(&corpus, &output, NFR_CHECK).len(), count, "{level}");
    }

    let line = "\ntype: FR\n";
    let target = "ix://example-org/security-kb/NFR-004";
    let more =
        format!("{line}relationships:\n  - target: {target}\n    type: soup_requirement_for\n");
    let plain = corpus.read("requirements/FR-005.md");
    corpus.write("requirements/FR-005.md", &replace(&plain, line, &more));
    assert_eq!(
        row(&corpus.json(&relations), NFR_ROWS, "NFR-004"),
        covered("FR-005")
    );
    assert_eq!(corpus.findings(NFR_CHECK), [""; 0]);
    corpus.write("requirements/FR-005.md", &plain);

    let mitigates = "  - target: ix://example-org/security-kb/RISK-001\n    type: mitigates\n";
    let statement = format!("{mitigates}  - target: {target}\n    type: soup_requirement_for\n");
    corpus.edit("requirements/NFR-002.md", mitigates, &statement);
    assert_eq!(
        row(&corpus.json(&relations), NFR_ROWS, "NFR-004"),
        covered("NFR-002")
    );
    assert_eq!(corpus.findings(NFR_CHECK), [""; 0]);
}

/// The record of one document in the facts of a flow report.
fn fact<'a>(report: &'a Value, archetype: &str, id: &str) -> &'a Value {
    let facts = report["facts"][archetype].as_array();
    facts
        .unwrap_or_else(|| panic!("no facts of {archetype}"))
        .iter()
        .find(|fact| fact["id"] == id)
        .unwrap_or_else(|| panic!("no fact of {id}"))
}

fn edge_targets<'a>(fact: &'a Value, edge: &str) -> Vec<&'a str> {
    let edges = fact["edges"].as_array().expect("edges").iter();
    edges
        .filter(|it| it["edge"] == edge)
        .map(|it| it["target"]["id"].as_str().expect("a target"))
        .collect()
}

/// A program that records the processing reads these values from the report, so
/// a value that no rule asks for would be lost to it. The expected values are the
/// ones that the documents state.
#[test]
#[trace("FR-028-AC-9")]
fn the_flow_report_holds_each_authored_value_of_an_activity_and_a_sink() {
    let corpus = Corpus::with("facts", &[]);
    let processor = "---\nid: PA-PROC\ntitle: ProcessorActivity\ntype: processing_activity\n\
        object: processing_activity\nrole: processor\n\
        processor: \"Example Hosting; dpo@example.invalid\"\n\
        controller:\n  - \"Example Clinic; privacy@example.invalid\"\n\
        joint_controllers:\n  - \"Example Lab; privacy@example.invalid\"\n\
        representative: \"Example Representative; eu@example.invalid\"\n\
        dpo_contact: \"officer@example.invalid\"\nhome_regions: [eu, US]\n\
        relationships:\n  - target: SINK-LOG\n    type: scopes\n---\n\
        # [PA-PROC] Processor activity\n\nAuthored by a person.\n";
    corpus.write("processing_processor.md", processor);
    let report = corpus.flow();

    let controller = fact(&report, "processing_activity", "PA-001");
    let fields = &controller["fields"];
    assert_eq!(fields["role"], "controller");
    assert_eq!(
        fields["controller"],
        "Example Services Ltd; privacy@example.invalid"
    );
    assert_eq!(
        fields["purposes"],
        json!(["Respond to customer support requests"])
    );
    assert_eq!(fields["data_subject_categories"], json!(["Customers"]));
    assert_eq!(
        fields["retention"],
        "Support records are retained for the documented support period."
    );
    assert_eq!(fields["home_regions"], json!(["eu"]));
    assert_eq!(edge_targets(controller, "scopes"), ["CONN-001"]);

    let processor = fact(&report, "processing_activity", "PA-PROC");
    let fields = &processor["fields"];
    assert_eq!(fields["role"], "processor");
    assert_eq!(fields["processor"], "Example Hosting; dpo@example.invalid");
    assert_eq!(
        fields["controller"],
        json!(["Example Clinic; privacy@example.invalid"])
    );
    assert_eq!(
        fields["joint_controllers"],
        json!(["Example Lab; privacy@example.invalid"])
    );
    assert_eq!(
        fields["representative"],
        "Example Representative; eu@example.invalid"
    );
    assert_eq!(fields["dpo_contact"], "officer@example.invalid");
    assert_eq!(fields["home_regions"], json!(["eu", "US"]));
    assert_eq!(edge_targets(processor, "scopes"), ["SINK-LOG"]);
    for absent in ["purposes", "data_subject_categories", "retention"] {
        assert!(fields.get(absent).is_none(), "{absent}: {fields}");
    }

    let sink = &fact(&report, "data_sink", "SINK-LLM-COVERED")["fields"];
    assert_eq!(sink["processor"], "part_api");
    assert_eq!(sink["audience_roles"], json!(["support_agent"]));
    assert_eq!(sink["region"], json!(["eu"]));
    assert_eq!(sink["purpose"], json!(["answer-support-requests"]));
    let part = fact(&report, "part", "part_api");
    assert_eq!(edge_targets(part, "delivers_to"), ["SINK-LLM-COVERED"]);
    let class = fact(&report, "data_classification", "CLASS-001");
    assert_eq!(class["fields"]["title"], "DataRestricted");

    for denial in denials(&report) {
        let check = denial["check"].as_str().expect("a check");
        assert!(!check.starts_with("dossier-"), "{denial}");
    }
}

/// A minimal document with these frontmatter lines.
fn document(id: &str, kind: &str, lines: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: T{id}\ntype: {kind}\nobject: {kind}\n{lines}---\n\
         # [{id}] T{id}\n\nAuthored by a person.\n"
    )
}

fn links(links: &[(&str, &str)]) -> String {
    let rows = links
        .iter()
        .map(|(verb, target)| format!("  - target: {target}\n    type: {verb}\n"));
    format!("relationships:\n{}", rows.collect::<String>())
}

/// A rule that ignores one of its conditions denies a subject that differs from a
/// denied one in that condition only. Every combination of the values that the
/// rules read is one subject here, and the subjects that each check has to name are
/// written from the table of starter rules in FR-025.
#[test]
#[trace(
    "FR-025-AC-1",
    "FR-025-AC-2",
    "FR-025-AC-3",
    "FR-025-AC-4",
    "FR-025-AC-13"
)]
fn each_condition_of_a_starter_rule_decides_on_its_own() {
    let corpus = Corpus::of(
        "conditions",
        &[
            "classifications/valid-health-without-personal.md",
            "classifications/RC-PERSONAL.md",
            "classifications/valid-financial-only.md",
            "trust_boundary.md",
            "unassessed/BOUND-UNASSESSED.md",
        ],
    );
    corpus.write(
        "BOUND-TRUSTED.md",
        &document("BOUND-TRUSTED", "trust_boundary", "trust_level: trusted\n"),
    );
    let classes = [
        ("RC-003", "health"),
        ("RC-PERSONAL", "personal"),
        ("RC-002", "financial"),
    ];
    let mut expected: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    let mut deny = |check: &'static str, subject: &str| {
        expected
            .entry(check)
            .or_default()
            .insert(subject.to_string());
    };
    let guard = |id: &str, safeguard: &str, target: &str| {
        if safeguard != "none" {
            corpus.control(&format!("CTRL-{id}"), safeguard, "protects", target);
        }
    };
    let mut number = 0;

    for kind in ["llm_prompt", "tool_call", "log", "ui_screen", "database"] {
        for (class, category) in classes {
            for agreement in ["covered", "not_covered", "unknown", "not_applicable"] {
                for safeguard in [
                    "none",
                    "anonymize",
                    "pseudonymize",
                    "validate-before-display",
                ] {
                    number += 1;
                    let id = format!("SINK-{number}");
                    let fields = format!("kind: {kind}\nprocessor_agreement: {agreement}\n");
                    let body = fields + &links(&[("carries", class)]);
                    corpus.write(&format!("{id}.md"), &document(&id, "data_sink", &body));
                    guard(&id, safeguard, &id);
                    let health = category == "health";
                    let open = agreement == "not_covered" || agreement == "unknown";
                    if category != "financial" && open && safeguard != "anonymize" {
                        deny("regulated-data-to-uncovered-processor", &id);
                    }
                    let hidden = safeguard == "anonymize" || safeguard == "pseudonymize";
                    if (kind == "llm_prompt" || kind == "tool_call") && health && open && !hidden {
                        deny("health-in-llm-prompt-or-tool-call", &id);
                    }
                    if kind == "log" && health && safeguard != "pseudonymize" {
                        deny("health-in-log", &id);
                    }
                    if kind == "ui_screen" && health && safeguard != "validate-before-display" {
                        deny("health-display-unvalidated", &id);
                    }
                }
            }
        }
    }

    // The same rules when the data reaches the sink over a connection only.
    for (kind, check) in [
        ("llm_prompt", "health-in-llm-prompt-or-tool-call"),
        ("log", "health-in-log"),
        ("ui_screen", "health-display-unvalidated"),
    ] {
        let id = format!("SINK-FED-{kind}");
        let body = format!("kind: {kind}\nprocessor_agreement: not_covered\n");
        corpus.write(&format!("{id}.md"), &document(&id, "data_sink", &body));
        let feed = links(&[("carries", "RC-003"), ("delivers_to", &id)]);
        let connection = format!("CONN-FEED-{kind}");
        corpus.write(
            &format!("{connection}.md"),
            &document(&connection, "connection", &feed),
        );
        deny(check, &id);
        deny("regulated-data-to-uncovered-processor", &id);
    }

    for (boundary, level) in [
        ("BOUND-001", "untrusted"),
        ("BOUND-UNASSESSED", "unknown"),
        ("BOUND-TRUSTED", "trusted"),
    ] {
        for (class, category) in classes {
            for safeguard in ["none", "encrypt-in-transit", "encrypt-at-rest"] {
                number += 1;
                let id = format!("CONN-{number}");
                let body = links(&[("carries", class), ("crosses", boundary)]);
                corpus.write(&format!("{id}.md"), &document(&id, "connection", &body));
                guard(&id, safeguard, &id);
                if level != "trusted" && safeguard != "encrypt-in-transit" {
                    match category {
                        "health" => deny("health-across-untrusted-boundary", &id),
                        "personal" => deny("personal-across-untrusted-boundary", &id),
                        _ => {}
                    }
                }
            }
        }
    }

    for (id, tenant) in [("ASSET-TENANT", "tenant: acme\n"), ("ASSET-BARE", "")] {
        corpus.write(&format!("{id}.md"), &document(id, "asset", tenant));
    }
    for (id, asset) in [("PERM-TENANT", "ASSET-TENANT"), ("PERM-BARE", "ASSET-BARE")] {
        let body = links(&[("acts_on", asset)]);
        corpus.write(&format!("{id}.md"), &document(id, "permission", &body));
    }
    corpus.write("PERM-NONE.md", &document("PERM-NONE", "permission", ""));
    deny("permission-resource-without-tenant", "PERM-BARE");

    let report = corpus.flow();
    for (check, subjects) in &expected {
        let found: BTreeSet<String> = denied(&report, check).into_iter().collect();
        assert_eq!(&found, subjects, "{check}");
    }
    assert_eq!(expected.len(), 7, "{expected:?}");
}

/// The `risk` and `threat` findings of the corpus on one evaluation date,
/// taken from the engine itself so that the date can be fixed.
fn untreated_on(corpus: &Corpus, date: &str) -> (Vec<String>, Vec<String>, Vec<String>) {
    let args = module_args();
    let modules: Vec<&Path> = args.chunks(2).map(|pair| Path::new(&pair[1])).collect();
    let date: EvaluationDate = date.parse().expect("a date");
    let registry = Registry::load_module_set(&modules)
        .expect("load the modules")
        .with_evaluation_date(date);
    let report = validate_bundle_at(&corpus.root, &registry, BundlePosture::Okf);
    let all = || report.errors.iter().chain(&report.warnings);
    let about = |reason: &str, id: &str| -> Vec<String> {
        all()
            .filter(|finding| finding.reason == reason && finding.message.contains(id))
            .map(|finding| finding.message.clone())
            .collect()
    };
    let interval = all()
        .map(|finding| finding.message.clone())
        .filter(|message| message.contains("validity_interval"))
        .collect();
    (
        about("untreated-risk", "RISK-NEW"),
        about("threat-without-treatment", "THREAT-UNASSESSED"),
        interval,
    )
}

/// A risk and a threat, each with one control that states `keys`.
fn treated_by(name: &str, keys: &str) -> Corpus {
    let corpus = Corpus::with(name, &["threat-model-threat-without-treatment"]);
    corpus.risk("RISK-NEW", "THREAT-UNASSESSED", "undecided");
    for (id, target) in [
        ("CTRL-RISK", "RISK-NEW"),
        ("CTRL-THREAT", "THREAT-UNASSESSED"),
    ] {
        corpus.control(id, "pseudonymize", "mitigates", target);
        corpus.edit(
            &format!("controls/{id}.md"),
            "object: control\n",
            &format!("object: control\n{keys}"),
        );
    }
    corpus
}

const DATE: &str = "2026-06-15";

/// A rejected, expired or future control leaves its risk and threat untreated.
#[test]
#[trace("FR-080-AC-1", "FR-080-AC-2")]
fn a_control_not_in_force_treats_nothing() {
    let cases = [
        ("rejected", "status: Rejected\n"),
        (
            "expired",
            "validity_interval: {start: \"2025-01-01T00:00:00Z\", end: \"2026-01-01T00:00:00Z\"}\n",
        ),
        (
            "future",
            "validity_interval: {start: \"2027-01-01T00:00:00Z\"}\n",
        ),
    ];
    for (name, keys) in cases {
        let (risk, threat, _) = untreated_on(&treated_by(name, keys), DATE);
        for (found, control) in [(risk, "CTRL-RISK"), (threat, "CTRL-THREAT")] {
            assert_eq!(found.len(), 1, "{name}: {found:#?}");
            assert!(found[0].contains(control), "{name}: {found:#?}");
        }
    }
}

/// A control in force treats, also beside a rejected one.
#[test]
#[trace("FR-080-AC-3")]
fn a_control_in_force_treats_its_risk_and_threat() {
    let cases = [
        ("unstated", ""),
        (
            "approved",
            "status: approved\nvalidity_interval: {start: \"2026-01-01T00:00:00Z\", end: \"2027-01-01T00:00:00Z\"}\n",
        ),
    ];
    for (name, keys) in cases {
        let corpus = treated_by(name, keys);
        for (id, target) in [
            ("CTRL-OLD-RISK", "RISK-NEW"),
            ("CTRL-OLD-THREAT", "THREAT-UNASSESSED"),
        ] {
            corpus.control(id, "pseudonymize", "mitigates", target);
            corpus.edit(
                &format!("controls/{id}.md"),
                "object: control\n",
                "object: control\nstatus: rejected\n",
            );
        }
        let (risk, threat, interval) = untreated_on(&corpus, DATE);
        assert!(risk.is_empty(), "{name}: {risk:#?}");
        assert!(threat.is_empty(), "{name}: {threat:#?}");
        assert!(interval.is_empty(), "{name}: {interval:#?}");
    }
}

/// An interval of another shape is refused on the control.
#[test]
#[trace("FR-080-AC-4")]
fn a_malformed_validity_interval_is_refused() {
    let cases = [
        ("{start: \"2026-01-01T00:00:00Z\"}", false),
        ("{end: \"2027-01-01T00:00:00Z\"}", true),
        (
            "{start: \"2026-01-01T00:00:00Z\", until: \"2027-01-01T00:00:00Z\"}",
            true,
        ),
        ("{start: tomorrow}", true),
    ];
    for (index, (value, refused)) in cases.into_iter().enumerate() {
        let corpus = Corpus::with(&format!("shape-{index}"), &[]);
        corpus.control("CTRL-SHAPE", "pseudonymize", "protects", "SINK-LOG");
        corpus.edit(
            "controls/CTRL-SHAPE.md",
            "object: control\n",
            &format!("object: control\nvalidity_interval: {value}\n"),
        );
        let lines = validate(&corpus.root).lines;
        let found = lines.iter().any(|line| {
            line.contains("CTRL-SHAPE.md")
                && line.contains("semantic.record-invalid")
                && line.contains("validity_interval")
        });
        assert_eq!(found, refused, "{value}: {lines:#?}");
    }
}

/// Only a control in force clears a starter flow rule through `protects`.
#[test]
#[trace("FR-080-AC-5")]
fn a_control_not_in_force_clears_no_starter_flow_rule() {
    let states = [
        ("status: rejected\n", false),
        (
            "validity_interval: {start: \"2000-01-01T00:00:00Z\", end: \"2001-01-01T00:00:00Z\"}\n",
            false,
        ),
        (
            "validity_interval: {start: \"2999-01-01T00:00:00Z\"}\n",
            false,
        ),
        (
            "status: approved\nvalidity_interval: {start: \"2000-01-01T00:00:00Z\"}\n",
            true,
        ),
    ];
    let rules = [
        (
            "encrypt-in-transit",
            "flow-health-across-untrusted-boundary",
            "CONN-HEALTH",
        ),
        (
            "encrypt-in-transit",
            "flow-personal-across-untrusted-boundary",
            "CONN-PERSONAL",
        ),
        (
            "anonymize",
            "flow-regulated-data-to-uncovered-processor",
            "SINK-NEW-EXPORT",
        ),
        ("anonymize", "flow-health-in-llm-prompt", "SINK-NEW-LLM"),
        ("pseudonymize", "flow-health-in-log", "SINK-NEW-LOG"),
        (
            "validate-before-display",
            "flow-health-display-unvalidated",
            "SINK-NEW-UI",
        ),
    ];
    for (check, (safeguard, case, subject)) in STARTER.into_iter().zip(rules) {
        let corpus = Corpus::with(&format!("force-{check}"), &[case]);
        for (keys, clears) in states {
            corpus.control("CTRL-FIX", safeguard, "protects", subject);
            corpus.edit(
                "controls/CTRL-FIX.md",
                "object: control\n",
                &format!("object: control\n{keys}"),
            );
            let expected: &[&str] = if clears { &[] } else { &[subject] };
            assert_eq!(denied(&corpus.flow(), check), expected, "{check}: {keys}");
        }
    }
}
