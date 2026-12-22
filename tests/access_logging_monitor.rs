//! Exercise the shipped FSL rule with the real offline monitor CLI.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

static NEXT_LOG: AtomicUsize = AtomicUsize::new(0);

fn fsl() -> PathBuf {
    env::var_os("FSL_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("FSL_BIN must name the fsl executable"))
}

fn observation(kind: i64, actor: &str, item: &str, classification: &str) -> Value {
    json!({"observation":{"sample":{
        "kind":{"integer":kind.to_string()},
        "actor":{"kind":"string","text":actor},
        "item":{"kind":"string","text":item},
        "action":{"kind":"string","text":"read"},
        "classification":{"kind":"string","text":classification}
    }},"stamp":"0"})
}

fn close() -> Value {
    json!({"observation":{"sample":{
        "kind":{"integer":"2"},
        "actor":{"kind":"string","text":""},
        "item":{"kind":"string","text":""},
        "action":{"kind":"string","text":""},
        "classification":{"kind":"string","text":""}
    }},"stamp":"1"})
}

fn fixture(name: &str) -> Vec<Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("spec_objects_security/monitors/access_logging/fixtures")
        .join(name);
    fs::read_to_string(path)
        .expect("read fixture log")
        .lines()
        .map(|line| serde_json::from_str(line).expect("fixture line must be JSON"))
        .collect()
}

fn run(lines: &[Value]) -> Output {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("spec_objects_security/monitors/access_logging");
    let log = lines
        .iter()
        .map(Value::to_string)
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let sequence = NEXT_LOG.fetch_add(1, Ordering::Relaxed);
    let path = env::temp_dir().join(format!(
        "access-monitor-{}-{sequence}.jsonl",
        std::process::id()
    ));
    fs::write(&path, log).expect("write fixture log");
    let output = Command::new(fsl())
        .current_dir(dir)
        .args(["monitor", "request.json", "--input"])
        .arg(&path)
        .args(["--format", "json"])
        .output()
        .expect("run fsl monitor");
    let _ = fs::remove_file(path);
    output
}

fn summary(output: &Output) -> Value {
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["format"] == "filament.monitor-summary/1")
        .unwrap_or_else(|| {
            panic!(
                "missing monitor summary: {text}\n{}",
                String::from_utf8_lossy(&output.stderr)
            )
        })
}

fn reader_accepts(lines: &[Value]) -> bool {
    if !lines
        .last()
        .is_some_and(|line| line == &json!({"end":true}))
    {
        return false;
    }
    lines.iter().take(lines.len() - 1).all(|line| {
        let Some(observation) = line.get("observation") else {
            return false;
        };
        let Some(sample) = observation.get("sample") else {
            return false;
        };
        let Some(kind) = sample.get("kind").and_then(|kind| kind.get("integer")) else {
            return false;
        };
        line.as_object().is_some_and(|fields| fields.len() == 1)
            && observation
                .as_object()
                .is_some_and(|fields| fields.len() == 2)
            && observation.get("stamp").and_then(Value::as_str).is_some()
            && sample.as_object().is_some_and(|fields| {
                fields.len() == 5
                    && ["actor", "item", "action", "classification"]
                        .iter()
                        .all(|field| {
                            sample.get(field).is_some_and(|value| {
                                value["kind"] == "string" && value["text"].is_string()
                            })
                        })
            })
            && kind
                .as_str()
                .and_then(|value| value.parse::<i64>().ok())
                .is_some()
    })
}

fn pass(lines: &[Value], output: &Output) -> bool {
    if !reader_accepts(lines) || !output.status.success() {
        return false;
    }
    let summary = summary(output);
    summary["refused"] == 0
        && summary["records"] == lines.len()
        && summary["clauses"][0]["category"] == "success"
}

#[test]
fn success_requires_a_complete_accepted_log_and_zero_refusals() {
    let valid = fixture("success.jsonl");
    let output = run(&valid);
    assert!(output.status.success());
    assert!(pass(&valid, &output));

    let unknown = fixture("unknown-kind.jsonl");
    let output = run(&unknown);
    assert!(
        output.status.success(),
        "refusal must not be inferred from exit code"
    );
    assert_eq!(summary(&output)["refused"], 1);
    assert!(!pass(&unknown, &output));
}

#[test]
fn reader_rejects_non_observation_lines_and_pass_rejects_missing_end_or_count_mismatch() {
    let extra = vec![
        observation(0, "u1", "r1", "health"),
        json!({"checkpoint":"side-effect.json"}),
        json!({"end":true}),
    ];
    assert!(!reader_accepts(&extra));

    let cut = vec![
        observation(0, "u1", "r1", "health"),
        observation(1, "u1", "r1", ""),
        close(),
    ];
    let output = run(&cut);
    assert!(output.status.success());
    assert!(!pass(&cut, &output));

    let two_ends = vec![
        observation(0, "u1", "r1", "health"),
        observation(1, "u1", "r1", ""),
        close(),
        json!({"end":true}),
        json!({"end":true}),
    ];
    let output = run(&two_ends);
    assert!(output.status.success());
    assert!(!pass(&two_ends, &output));
}

#[test]
fn watched_access_without_a_matching_audit_violates_at_window_close() {
    let log = vec![
        observation(0, "u1", "r1", "health"),
        close(),
        json!({"end":true}),
    ];
    let output = run(&log);
    assert_eq!(output.status.code(), Some(10));
    let summary = summary(&output);
    assert_eq!(summary["clauses"][0]["category"], "violation");
    assert_eq!(summary["clauses"][0]["settlement"]["position"], "0");
    assert_eq!(summary["clauses"][0]["settlement"]["horizon"], "1");
    assert!(!pass(&log, &output));
}

#[test]
fn wrong_actor_and_item_violate_while_unwatched_access_succeeds() {
    let wrong_actor = vec![
        observation(0, "u1", "r1", "health"),
        observation(1, "u2", "r1", ""),
        close(),
        json!({"end":true}),
    ];
    let output = run(&wrong_actor);
    assert_eq!(output.status.code(), Some(10));
    assert_eq!(summary(&output)["clauses"][0]["category"], "violation");
    assert_eq!(
        summary(&output)["clauses"][0]["settlement"]["position"],
        "0"
    );

    let wrong_item = vec![
        observation(0, "u1", "r1", "health"),
        observation(1, "u1", "r2", ""),
        close(),
        json!({"end":true}),
    ];
    let output = run(&wrong_item);
    assert_eq!(output.status.code(), Some(10));
    assert_eq!(summary(&output)["clauses"][0]["category"], "violation");

    let unwatched = vec![
        observation(0, "u1", "r1", "financial"),
        close(),
        json!({"end":true}),
    ];
    let output = run(&unwatched);
    assert!(output.status.success());
    assert_eq!(summary(&output)["clauses"][0]["category"], "success");
    assert!(pass(&unwatched, &output));
}

#[test]
fn unmatched_access_at_eof_is_pending_and_not_a_pass() {
    let log = vec![observation(0, "u1", "r1", "health"), json!({"end":true})];
    let output = run(&log);
    assert!(output.status.success());
    assert_eq!(summary(&output)["clauses"][0]["category"], "pending");
    assert!(!pass(&log, &output));
}
