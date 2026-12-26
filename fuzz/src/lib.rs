use ix_trace_rs::trace;
use serde_json::Value;

/// Whether an FSL summary contains the one generated clause result over the
/// complete log and records a decided category.
pub fn summary_checks_clause(summary: &Value, expected_name: &str, expected_records: u64) -> bool {
    summary.get("format").and_then(Value::as_str) == Some("filament.monitor-summary/1")
        && summary.get("refused").and_then(Value::as_u64) == Some(0)
        && summary.get("records").and_then(Value::as_u64) == Some(expected_records)
        && summary
            .get("clauses")
            .and_then(Value::as_array)
            .is_some_and(|clauses| {
                clauses.len() == 1
                    && clauses[0].get("clause").and_then(Value::as_str) == Some(expected_name)
                    && matches!(
                        clauses[0].get("category").and_then(Value::as_str),
                        Some("success" | "violation")
                    )
            })
}

#[trace("FR-064-AC-1")]
#[test]
fn a_complete_decided_clause_is_accepted() {
    let summary = serde_json::json!({
        "format": "filament.monitor-summary/1",
        "refused": 0,
        "records": 3,
        "clauses": [{ "clause": "HealthInLog_kinds_2", "category": "violation" }]
    });
    assert!(summary_checks_clause(&summary, "HealthInLog_kinds_2", 3));
}

#[trace("FR-064-AC-1")]
#[test]
fn a_summary_with_no_checked_clause_is_rejected() {
    let summary = serde_json::json!({
        "format": "filament.monitor-summary/1",
        "refused": 0,
        "records": 3,
        "clauses": []
    });
    assert!(!summary_checks_clause(&summary, "HealthInLog_kinds_2", 3));
}
