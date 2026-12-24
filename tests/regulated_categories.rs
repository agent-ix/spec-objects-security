//! FR-023 and FR-025: what Quire reports about a data classification that does not
//! state its regulated-data categories, over the model in `tests/fixtures/flow-monitor/`.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use ix_trace_rs::trace;
use saphyr::{LoadableYamlNode, Yaml};
use serde_json::Value;
use support::flow::{DISPLAY, LOG, PROMPT, REGULATED, flow_monitor, flow_report, report, security};
use support::{copy_tree, module_args, scratch};

const NOT_STATED: &str = "classification-categories-not-stated";
const CATEGORIES: &str = "regulated_categories: [";
/// The starter rules that deny a sink of the model for its regulated data.
const REGULATED_DATA: [&str; 4] = [PROMPT, REGULATED, LOG, DISPLAY];

/// Whether the model passes under `--strict`, and its report, with the categories of each
/// classification replaced by `line`.
fn report_with_categories(name: &str, line: &str) -> (bool, Value) {
    let model = scratch(name);
    copy_tree(&flow_monitor("model"), &model);
    for class in ["CLASS-CONTACT", "CLASS-HEALTH", "CLASS-INVOICE"] {
        let path = model.join(format!("spec/{class}.md"));
        let text = fs::read_to_string(&path).expect("a classification");
        assert_eq!(text.matches(CATEGORIES).count(), 1, "{class}");
        let lines = text.lines().map(|old| match old.strip_prefix(CATEGORIES) {
            Some(_) => line,
            None => old,
        });
        let text: String = lines.map(|line| format!("{line}\n")).collect();
        fs::write(path, text).expect("write a classification");
    }
    let repo = ("example-org/ward".to_owned(), model.clone());
    let (passes, report) = flow_report(&security(), &[], &[repo], true);
    let _ = fs::remove_dir_all(&model);
    (
        passes,
        serde_json::from_str(&report).expect("a JSON report"),
    )
}

/// The denials of `rules`: each subject with the connections and sinks it matched.
fn denied(report: &Value, rules: &[&str]) -> BTreeMap<String, BTreeSet<String>> {
    let id = |document: &Value| document["id"].as_str().expect("an id").to_owned();
    report["denials"]
        .as_array()
        .expect("denials")
        .iter()
        .filter(|denial| rules.iter().any(|rule| denial["rule"] == *rule))
        .map(|denial| {
            let carriers = ["connection", "data_sink"]
                .iter()
                .filter_map(|kind| denial["matched"][kind].as_array())
                .flatten()
                .map(id)
                .collect();
            (id(&denial["subject"]), carriers)
        })
        .collect()
}

#[test]
#[trace("FR-025-AC-15", "FR-025-AC-16")]
fn a_carried_classification_that_states_no_categories_is_reported() {
    let stated: Value = serde_json::from_str(report()).expect("a JSON report");
    assert!(denied(&stated, &[NOT_STATED]).is_empty());
    assert!(!denied(&stated, &REGULATED_DATA).is_empty());

    // Without the lines the rules about regulated data are silent.
    let (passes, silent) = report_with_categories("categories-not-stated", "");
    assert!(denied(&silent, &REGULATED_DATA).is_empty());
    assert!(!passes);
    let found = denied(&silent, &[NOT_STATED]);
    let classes: Vec<&str> = found.keys().map(String::as_str).collect();
    assert_eq!(classes, ["CLASS-CONTACT", "CLASS-HEALTH", "CLASS-INVOICE"]);
    assert_eq!(
        found["CLASS-CONTACT"],
        BTreeSet::from(["SINK-STATISTICS".to_owned()])
    );
    assert_eq!(
        found["CLASS-INVOICE"],
        BTreeSet::from(["SINK-INVOICE".to_owned()])
    );
    // A connection carries this class too.
    assert!(found["CLASS-HEALTH"].contains("CONN-LOG"), "{found:?}");
    assert!(found["CLASS-HEALTH"].contains("SINK-DRAFT"), "{found:?}");

    let (none_passes, none) =
        report_with_categories("categories-none", "no_regulated_categories: true");
    assert!(denied(&none, &REGULATED_DATA).is_empty());
    assert!(denied(&none, &[NOT_STATED]).is_empty());
    assert!(none_passes, "{none:#}");
}

/// The kinds of `manifest` whose documents may carry a data classification.
fn carriers(manifest: &Path) -> BTreeSet<String> {
    let text = fs::read_to_string(manifest).expect("a manifest");
    let documents = Yaml::load_from_str(&text).expect("a YAML manifest");
    let Some(types) = documents[0]
        .as_mapping_get("object_types")
        .and_then(Yaml::as_vec)
    else {
        return BTreeSet::new();
    };
    types
        .iter()
        .filter(|kind| {
            kind.as_mapping_get("allowed_links")
                .and_then(|links| links.as_mapping_get("carries"))
                .and_then(Yaml::as_vec)
                .is_some_and(|to| {
                    to.iter()
                        .any(|to| to.as_str() == Some("data_classification"))
                })
        })
        .map(|kind| kind["name"].as_str().expect("a name").to_owned())
        .collect()
}

#[test]
#[trace("FR-025-AC-17")]
fn the_rule_reads_each_kind_that_can_carry_a_classification() {
    let of_modules: BTreeSet<String> = module_args()
        .iter()
        .filter(|arg| *arg != "--module")
        .flat_map(|module| carriers(&PathBuf::from(module).join("manifest.yaml")))
        .collect();
    let report: Value = serde_json::from_str(report()).expect("a JSON report");
    let rule = report["rules"]
        .as_array()
        .expect("rules")
        .iter()
        .find(|rule| rule["name"] == NOT_STATED)
        .expect("the rule");
    let of_rule: BTreeSet<String> = rule["match"][0]["path"][0]["to"]
        .as_array()
        .expect("the kinds")
        .iter()
        .map(|kind| kind.as_str().expect("a kind").to_owned())
        .collect();
    assert_eq!(of_rule, of_modules);
}
