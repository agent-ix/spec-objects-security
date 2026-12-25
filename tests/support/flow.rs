//! The fixture model of FR-064, its flow report from the real Quire, and the files
//! that the generator gives for it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

use agent_ix_flow_monitor::{Date, MonitorRule, Month, REQUEST_FILE, RULE_FILE, generate};
use serde_json::Value;

use super::{copy_tree, fixtures, module_args, own_name, quire, root, scratch};

pub const PROMPT: &str = "health-in-llm-prompt-or-tool-call";
pub const REGULATED: &str = "regulated-data-to-uncovered-processor";
pub const LOG: &str = "health-in-log";
pub const DISPLAY: &str = "health-display-unvalidated";
/// The rule of the fixture module.
pub const PURPOSE: &str = "health-display-for-treatment-only";
pub const RULES: [&str; 5] = [PROMPT, REGULATED, LOG, DISPLAY, PURPOSE];

pub fn flow_monitor(path: &str) -> PathBuf {
    fixtures().join("flow-monitor").join(path)
}

/// The flow report of a model, with this module read from `security` and the fixture
/// module beside it.
fn relations(security: &Path, model: &Path) -> String {
    let (passes, report) = flow_report(
        security,
        &[flow_monitor("module/example_purpose_rules")],
        &[("example-org/ward".to_owned(), model.to_path_buf())],
        false,
    );
    assert!(passes);
    report
}

/// Whether `quire relations --flow` passes for `repos`, each an `org/repo` with its
/// directory, and the report. This module is read from `security`, and the `more`
/// modules after it.
pub fn flow_report(
    security: &Path,
    more: &[PathBuf],
    repos: &[(String, PathBuf)],
    strict: bool,
) -> (bool, String) {
    let mut modules = module_args();
    modules.pop();
    let mut command = Command::new(quire());
    command
        .args(["relations", "--flow", "--json"])
        .args(strict.then_some("--strict"))
        .args(modules)
        .arg(security);
    for module in more {
        command.arg("--module").arg(module);
    }
    for (repo, directory) in repos {
        command
            .arg("--repo")
            .arg(format!("{repo}={}", directory.display()));
    }
    let output = command
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()));
    assert!(
        output.status.success() || strict,
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = String::from_utf8(output.stdout).expect("a report in UTF-8");
    (output.status.success(), report)
}

pub fn security() -> PathBuf {
    root().join(own_name().replace('-', "_"))
}

/// The flow report of the fixture model.
pub fn report() -> &'static str {
    static REPORT: LazyLock<String> =
        LazyLock::new(|| relations(&security(), &flow_monitor("model")));
    &REPORT
}

/// The report of the fixture model with one text of a document replaced.
pub fn report_of_changed_model(document: &str, from: &str, to: &str) -> String {
    let model = scratch(&format!("model-{document}"));
    copy_tree(&flow_monitor("model"), &model);
    let path = model.join("spec").join(document);
    let text = fs::read_to_string(&path).expect("a fixture");
    assert_eq!(text.matches(from).count(), 1, "{from} in {document}");
    fs::write(path, text.replace(from, to)).expect("write");
    relations(&security(), &model)
}

/// The report with the values `from` of one declared rule of this module changed
/// to `to` in its manifest.
pub fn report_of_changed_rule(rule: &str, from: &str, to: &str) -> String {
    let module = scratch(&format!("module-{rule}")).join(own_name().replace('-', "_"));
    copy_tree(&security(), &module);
    let path = module.join("manifest.yaml");
    let text = fs::read_to_string(&path).expect("the manifest");
    let (head, rest) = text
        .split_once(&format!("- name: {rule}\n"))
        .expect("the declared rule");
    assert!(rest.contains(from), "{from}");
    let text = format!("{head}- name: {rule}\n{}", rest.replacen(from, to, 1));
    fs::write(&path, text).expect("write the manifest");
    relations(&module, &flow_monitor("model"))
}

/// The report of the fixture model, edited as JSON.
pub fn edited(edit: impl FnOnce(&mut Value)) -> String {
    let mut report = serde_json::from_str(report()).expect("a JSON report");
    edit(&mut report);
    report.to_string()
}

/// The facts of one document in a report.
pub fn facts<'a>(report: &'a mut Value, archetype: &str, id: &str) -> &'a mut Value {
    report["facts"][archetype]
        .as_array_mut()
        .expect("facts")
        .iter_mut()
        .find(|document| document["id"] == id)
        .unwrap_or_else(|| panic!("no facts of {id}"))
}

pub fn day(year: i32, month: Month, day: u8) -> Date {
    Date::from_calendar_date(year, month, day).expect("a date")
}

/// The evaluation date of a test that is not about one. No control of the fixture
/// model states a validity.
pub fn on() -> Date {
    day(2026, Month::June, 1)
}

/// The report of the fixture model in which the control that pseudonymizes the
/// prompts of `SINK-PSEUDO` states `keys` too.
pub fn report_with_prompt_control(keys: &str) -> String {
    report_of_changed_model(
        "CTRL-PSEUDO-PROMPT.md",
        "object: control\n",
        &format!("object: control\n{keys}"),
    )
}

pub fn generated(report: &str, rule: &str) -> MonitorRule {
    generate(report, rule, on()).unwrap_or_else(|e| panic!("{rule}: {e}"))
}

/// The files in the repository for a rule.
pub fn committed(rule: &str) -> MonitorRule {
    let read = |file: &str| {
        let path = flow_monitor("rules").join(rule).join(file);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    };
    MonitorRule {
        rule: read(RULE_FILE),
        request: read(REQUEST_FILE),
    }
}
