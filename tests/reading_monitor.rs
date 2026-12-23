//! FR-067: the rule about a cold store, run with the real `fsl monitor` over the
//! example streams of readings. `FSL_BIN` must name the `fsl` executable
//! (`make monitor-integration`). Nothing here evaluates the rule.

mod support;

use agent_ix_monitoring_contracts::{READING_EXAMPLES, READING_REQUEST, READING_RULE};
use ix_trace_rs::trace;
use serde_json::Value;
use support::fsl;
use support::monitoring::{READING_EVENT, validator};
use support::session::{Contract, Event};

#[test]
#[trace("FR-062-AC-4", "FR-067-AC-3")]
fn the_recorded_verdicts_of_the_examples_of_readings_are_those_of_the_monitor() {
    let events = validator(READING_EVENT);
    let files = [
        ("rule.fsl", READING_RULE),
        ("request.json", READING_REQUEST),
    ];
    let request: Value = serde_json::from_str(READING_REQUEST).expect("a request");
    let clause = &request["request"]["clauses"][0]["name"];
    for example in READING_EXAMPLES {
        let name = example.name;
        let verdict = |window: &[&Event]| {
            let dir = fsl::sandbox(&files, &fsl::window_log(window));
            let run = fsl::monitor(&dir, "request.json");
            let refused = run.summary["refused"] != 0;
            if !refused {
                assert_eq!(run.summary["records"], window.len() + 1, "{name}");
            }
            assert_eq!(
                refused,
                name == "missing-value" && window.len() == 3,
                "{name}: {run:?}"
            );
            assert_eq!(&run.clause()["clause"], clause, "{name}");
            let passes = run.clause()["category"] == "success";
            assert_eq!(run.exit, Some(if passes { 0 } else { 10 }), "{name}");
            fsl::verdict(&run, window, passes && !refused)
        };
        let found = fsl::verdicts(&events, example, &Contract::Reading, verdict);
        assert_eq!(found, example.verdicts, "{name}");
    }
}
