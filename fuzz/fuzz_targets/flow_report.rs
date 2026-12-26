#![no_main]

use std::fs;
use std::process::Command;

use agent_ix_flow_monitor::{Date, Month, REQUEST_FILE, RULE_FILE, generate};
use ix_trace_rs::implements;
use libfuzzer_sys::fuzz_target;
use serde_json::{Value, json};

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    check_report(text);
});

/// For a generated rule, FSL must evaluate one declared clause over an event.
#[implements("FR-064-AC-1")]
fn check_report(text: &str) {
    let on = Date::from_calendar_date(2026, Month::June, 1).expect("a valid fuzz date");
    let parsed = serde_json::from_str::<Value>(text).ok();
    let names: Vec<&str> = parsed
        .as_ref()
        .and_then(|report| report.get("rules"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|rule| rule.get("name").and_then(Value::as_str))
        .collect();

    if names.is_empty() {
        // Malformed and incomplete reports still reach the reader. A refusal is
        // the expected result unless this input actually defines a rule.
        let _ = generate(text, "health-in-log", on);
        return;
    }

    for name in names {
        if let Ok(generated) = generate(text, name, on) {
            assert_fsl_checks_a_clause(&generated.rule, &generated.request);
        }
    }
}

fn assert_fsl_checks_a_clause(rule: &str, request: &str) {
    let request: Value = serde_json::from_str(request).expect("generated request is JSON");
    let expected_name = request["request"]["clauses"][0]["name"]
        .as_str()
        .expect("generated request names its clause");
    let log = [
        json!({
            "observation": {"sample": {
                "kind": {"integer": "1"},
                "sink": {"kind": "string", "text": "sink-1"},
                "categories": {"set": []},
                "actor_role": {"kind": "string", "text": ""},
                "purpose": {"kind": "string", "text": ""},
                "provider": {"kind": "string", "text": ""},
                "region": {"kind": "string", "text": ""}
            }},
            "stamp": "0"
        }),
        json!({"end": true}),
    ]
    .into_iter()
    .map(|line| format!("{line}\n"))
    .collect::<String>();

    let directory = tempfile::tempdir().expect("create FSL sandbox");
    fs::write(directory.path().join(RULE_FILE), rule).expect("write generated rule");
    fs::write(directory.path().join(REQUEST_FILE), request.to_string())
        .expect("write generated request");
    fs::write(directory.path().join("log.jsonl"), &log).expect("write monitor log");

    let fsl = std::env::var_os("FSL_BIN").unwrap_or_else(|| "fsl".into());
    let output = Command::new(fsl)
        .current_dir(directory.path())
        .args([
            "monitor",
            REQUEST_FILE,
            "--input",
            "log.jsonl",
            "--format",
            "json",
        ])
        .output()
        .expect("run FSL; set FSL_BIN to the executable path");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let summary = stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .last();
    assert!(
        summary.as_ref().is_some_and(|value| {
            value.get("format").and_then(Value::as_str) == Some("filament.monitor-summary/1")
                && value.get("refused").and_then(Value::as_u64) == Some(0)
                && value.get("records").and_then(Value::as_u64) == Some(2)
                && value
                    .get("clauses")
                    .and_then(Value::as_array)
                    .is_some_and(|clauses| {
                        clauses.len() == 1
                            && clauses[0].get("name").and_then(Value::as_str) == Some(expected_name)
                            && clauses[0].get("category").and_then(Value::as_str).is_some()
                    })
        }),
        "FSL did not evaluate the generated clause: exit {:?}; stdout {}; stderr {}",
        output.status.code(),
        stdout,
        String::from_utf8_lossy(&output.stderr)
    );
}
