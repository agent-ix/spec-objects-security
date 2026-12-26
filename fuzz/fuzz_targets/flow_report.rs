#![no_main]

use std::fs;
use std::process::Command;

use agent_ix_flow_monitor::{Date, Month, REQUEST_FILE, RULE_FILE, generate};
use libfuzzer_sys::fuzz_target;
use serde_json::Value;

// Trace: FR-064-AC-1. For every rule the generator accepts, FSL must accept its
// generated rule and request as a real monitor invocation.
fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let Ok(report) = serde_json::from_str::<Value>(text) else {
        return;
    };
    let Some(rules) = report.get("rules").and_then(Value::as_array) else {
        return;
    };
    let on = Date::from_calendar_date(2026, Month::June, 1).expect("a valid fuzz date");
    for rule in rules {
        let Some(name) = rule.get("name").and_then(Value::as_str) else {
            continue;
        };
        let Ok(generated) = generate(text, name, on) else {
            continue;
        };
        assert_fsl_accepts(&generated.rule, &generated.request);
    }
});

fn assert_fsl_accepts(rule: &str, request: &str) {
    let directory = tempfile::tempdir().expect("create FSL sandbox");
    fs::write(directory.path().join(RULE_FILE), rule).expect("write generated rule");
    fs::write(directory.path().join(REQUEST_FILE), request).expect("write generated request");
    fs::write(directory.path().join("log.jsonl"), "{\"end\":true}\n").expect("write monitor log");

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
        }),
        "FSL did not accept the generated rule: exit {:?}; stdout {stdout}; stderr {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
}
