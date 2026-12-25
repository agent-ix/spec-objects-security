//! FR-064: the rules that the generator gives for `tests/fixtures/flow-monitor/`,
//! run with the real `fsl monitor` over writes to data sinks. `FSL_BIN` must name
//! the `fsl` executable (`make monitor-integration`).
//!
//! The verdict on a write is the monitor's, and what the model denies is in the flow
//! report of the real Quire. Nothing here evaluates a rule.

mod support;

use agent_ix_flow_monitor::{KINDS, MonitorRule, REQUEST_FILE, RULE_FILE, check};
use agent_ix_monitoring_contracts::{SINK_EXAMPLES, SinkExample, Verdict, WindowVerdict};
use ix_trace_rs::trace;
use jsonschema::Validator;
use serde_json::{Value, json};
use support::flow::{
    DISPLAY, LOG, PROMPT, PURPOSE, REGULATED, RULES, committed, edited, generated, on, report,
    report_of_changed_model, report_of_changed_rule, report_with_prompt_control,
};
use support::fsl::{self, Run};
use support::monitoring::{SINK_EVENT, sink_contract, sink_example, validator};
use support::session::Event;

const UI_SCREEN: usize = 1;
const LOG_KIND: usize = 2;
const LLM_PROMPT: usize = 5;
const TOOL_CALL: usize = 6;
const HEALTH: &[u8] = &[0];
const PERSONAL: &[u8] = &[1];
const FINANCIAL: &[u8] = &[2];

/// What a source states about one write.
#[derive(Clone, Copy, Debug)]
struct Write<'a> {
    kind: usize,
    sink: &'a str,
    categories: &'a [u8],
    actor_role: &'a str,
    purpose: &'a str,
    provider: &'a str,
}

/// A write of health data to a prompt or tool call.
const fn health<'a>(kind: usize, sink: &'a str, provider: &'a str) -> Write<'a> {
    Write {
        kind,
        sink,
        categories: HEALTH,
        actor_role: "",
        purpose: "",
        provider,
    }
}

/// A write of health data to a screen for a purpose, without a processor.
const fn shown<'a>(sink: &'a str, actor_role: &'a str, purpose: &'a str) -> Write<'a> {
    Write {
        actor_role,
        purpose,
        ..health(UI_SCREEN, sink, "none")
    }
}

const CLOSE: Write<'static> = Write {
    categories: &[],
    ..health(0, "", "")
};

fn observation(write: &Write<'_>) -> Value {
    let text = |value: &str| json!({"kind": "string", "text": value});
    let categories: Vec<Value> = write
        .categories
        .iter()
        .map(|category| json!({"integer": category.to_string()}))
        .collect();
    json!({"sample": {
        "kind": {"integer": write.kind.to_string()},
        "sink": text(write.sink),
        "categories": {"set": categories},
        "actor_role": text(write.actor_role),
        "purpose": text(write.purpose),
        "provider": text(write.provider),
        "region": text(""),
    }})
}

/// The log of a window with these observations: they, the close and the end line.
fn log_of(observations: Vec<Value>) -> Vec<String> {
    observations
        .into_iter()
        .chain([observation(&CLOSE)])
        .enumerate()
        .map(|(stamp, observation)| json!({"observation": observation, "stamp": stamp.to_string()}))
        .chain([json!({"end": true})])
        .map(|line| line.to_string())
        .collect()
}

fn run(files: &MonitorRule, log: &[String]) -> Run {
    let files = [
        (RULE_FILE, files.rule.as_str()),
        (REQUEST_FILE, files.request.as_str()),
    ];
    fsl::monitor(&fsl::sandbox(&files, log), REQUEST_FILE)
}

/// The two results that a run can settle (FR-059).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Settled {
    Violation,
    NonViolation,
}
use Settled::{NonViolation, Violation};

/// What the run settles, or none.
fn settled(run: &Run) -> Option<Settled> {
    if run.summary["refused"] != 0 {
        return None;
    }
    match (run.clause()["category"].as_str(), run.exit) {
        (Some("violation"), Some(10)) => Some(Violation),
        (Some("success"), Some(0)) => Some(NonViolation),
        _ => None,
    }
}

/// What the monitor settles for one write and a window close.
#[track_caller]
fn result(files: &MonitorRule, write: &Write<'_>) -> Settled {
    let run = run(files, &log_of(vec![observation(write)]));
    settled(&run).unwrap_or_else(|| panic!("{write:?}: {run:?}"))
}

/// The files of the declared rule, which are those in the repository.
fn rule(name: &str) -> MonitorRule {
    generated(report(), name)
}

#[test]
#[trace("FR-064-AC-1")]
fn the_monitor_accepts_each_generated_rule() {
    // A model in which no sink has a kind, an agreement or a safeguard.
    let empty = edited(|report| report["facts"]["data_sink"] = json!([]));
    for name in RULES {
        for files in [committed(name), generated(&empty, name)] {
            let run = run(&files, &log_of(Vec::new()));
            assert_eq!(settled(&run), Some(NonViolation), "{name}: {run:?}");
            let source: Value = serde_json::from_str(&files.request).expect("a request");
            let clause = &source["request"]["clauses"][0]["name"];
            assert_eq!(&run.clause()["clause"], clause);
        }
    }
}

/// The categories of the data that the fixture model sends to a sink.
fn categories_of(sink: &str) -> &'static [u8] {
    match sink {
        "SINK-INVOICE" => FINANCIAL,
        "SINK-STATISTICS" => PERSONAL,
        "SINK-APP-LOG" | "SINK-ASSIST" | "SINK-AUDIT-LOG" | "SINK-CALENDAR"
        | "SINK-DESK-SCREEN" | "SINK-DRAFT" | "SINK-LOCAL" | "SINK-PARTNER" | "SINK-PSEUDO"
        | "SINK-TRIAL" | "SINK-WARD-SCREEN" => HEALTH,
        _ => panic!("{sink} is new in the model: give the categories of its data"),
    }
}

#[test]
#[trace("FR-064-AC-2")]
fn a_write_that_repeats_the_model_is_a_violation_exactly_when_quire_denies_the_sink() {
    let report: Value = serde_json::from_str(report()).expect("a JSON report");
    let sinks = report["facts"]["data_sink"].as_array().expect("sinks");
    assert_eq!(sinks.len(), 13);
    let only_by_connection = sinks
        .iter()
        .filter(|sink| {
            let edges = sink["edges"].as_array().expect("edges");
            edges.iter().any(|edge| edge["edge"] == "delivers_to")
                && edges.iter().all(|edge| edge["edge"] != "carries")
        })
        .count();
    assert_eq!(only_by_connection, 1);
    for name in RULES {
        let files = rule(name);
        let mut found = Vec::new();
        for sink in sinks {
            let id = sink["id"].as_str().expect("an id");
            let fields = &sink["fields"];
            let kind = KINDS.iter().position(|kind| fields["kind"] == *kind);
            let purposes = fields["purpose"].as_array().map_or(&[][..], Vec::as_slice);
            assert!(purposes.len() < 2, "{id} has more than one purpose");
            let write = Write {
                kind: kind.expect("a kind") + 1,
                sink: id,
                categories: categories_of(id),
                actor_role: "",
                purpose: purposes.first().and_then(Value::as_str).unwrap_or_default(),
                provider: fields["processor"].as_str().unwrap_or("none"),
            };
            let is_denied = report["denials"]
                .as_array()
                .expect("denials")
                .iter()
                .any(|denial| denial["rule"] == name && denial["subject"]["id"] == id);
            let result = result(&files, &write);
            assert_eq!(result == Violation, is_denied, "{name}: {write:?}");
            found.push(is_denied);
        }
        assert!(found.contains(&true) && found.contains(&false), "{name}");
    }
}

#[test]
#[trace("FR-064-AC-4", "FR-059-AC-4", "FR-059-AC-6")]
fn a_write_without_a_stated_agreement_is_a_violation() {
    let files = rule(PROMPT);
    for (why, write) in [
        (
            "not covered, a prompt",
            health(LLM_PROMPT, "SINK-DRAFT", "prov-x"),
        ),
        (
            "not covered, a tool call",
            health(TOOL_CALL, "SINK-CALENDAR", "prov-x"),
        ),
        (
            "no provider, at a covered sink",
            health(LLM_PROMPT, "SINK-ASSIST", ""),
        ),
        (
            "no provider, where none is needed",
            health(LLM_PROMPT, "SINK-LOCAL", ""),
        ),
        (
            "a provider that the model does not have",
            health(LLM_PROMPT, "SINK-ASSIST", "prov-q"),
        ),
        (
            "a sink that the model does not have",
            health(LLM_PROMPT, "SINK-NEW", "prov-y"),
        ),
        (
            "none, at a covered sink",
            health(LLM_PROMPT, "SINK-ASSIST", "none"),
        ),
        (
            "none, at a sink that the model does not have",
            health(LLM_PROMPT, "SINK-NEW", "none"),
        ),
        (
            "covered at SINK-ASSIST only",
            health(LLM_PROMPT, "SINK-DRAFT", "prov-y"),
        ),
        (
            "covered at SINK-ASSIST only, at a covered sink",
            health(TOOL_CALL, "SINK-PARTNER", "prov-y"),
        ),
        (
            "another spelling",
            health(LLM_PROMPT, "SINK-ASSIST", "prov-Y"),
        ),
        (
            "a prompt that is called a log",
            health(LOG_KIND, "SINK-DRAFT", "prov-x"),
        ),
    ] {
        assert_eq!(result(&files, &write), Violation, "{why}");
    }
}

#[test]
#[trace("FR-064-AC-5", "FR-064-AC-7", "FR-059-AC-5")]
fn a_write_that_the_model_allows_is_no_violation() {
    let files = rule(PROMPT);
    let uncovered = health(LLM_PROMPT, "SINK-DRAFT", "prov-x");
    for (why, write) in [
        (
            "covered, a prompt",
            health(LLM_PROMPT, "SINK-ASSIST", "prov-y"),
        ),
        (
            "covered, with a processor id that has a colon and slashes",
            health(TOOL_CALL, "SINK-PARTNER", "ix://acme/p"),
        ),
        ("no processor", health(LLM_PROMPT, "SINK-LOCAL", "none")),
        (
            "no category",
            Write {
                categories: &[],
                ..uncovered
            },
        ),
        (
            "financial data",
            Write {
                categories: FINANCIAL,
                ..uncovered
            },
        ),
        ("pseudonymized", health(LLM_PROMPT, "SINK-PSEUDO", "prov-x")),
    ] {
        assert_eq!(result(&files, &write), NonViolation, "{why}");
    }
}

#[test]
#[trace("FR-064-AC-15")]
fn a_denied_write_among_allowed_ones_is_the_violation() {
    let files = rule(PROMPT);
    let denied = health(LLM_PROMPT, "SINK-DRAFT", "prov-x");
    let allowed = [
        health(LLM_PROMPT, "SINK-ASSIST", "prov-y"),
        health(TOOL_CALL, "SINK-PARTNER", "ix://acme/p"),
        health(LLM_PROMPT, "SINK-LOCAL", "none"),
        health(LLM_PROMPT, "SINK-PSEUDO", "prov-x"),
    ];
    let window =
        |writes: &[Write<'_>]| run(&files, &log_of(writes.iter().map(observation).collect()));
    assert_eq!(settled(&window(&allowed)), Some(NonViolation));
    // Position 2 is the middle of the window.
    for position in 0..=allowed.len() {
        let mut writes = allowed.to_vec();
        writes.insert(position, denied);
        let run = window(&writes);
        assert_eq!(settled(&run), Some(Violation), "{position}: {run:?}");
        let found = &run.clause()["settlement"]["position"];
        assert_eq!(*found, position.to_string());
    }
}

#[test]
#[trace("FR-059-AC-9")]
fn one_other_value_turns_a_violation_into_a_non_violation() {
    let files = rule(PROMPT);
    let uncovered = health(LLM_PROMPT, "SINK-DRAFT", "prov-x");
    assert_eq!(result(&files, &uncovered), Violation);
    let financial = Write {
        categories: FINANCIAL,
        ..uncovered
    };
    assert_eq!(result(&files, &financial), NonViolation);

    let not_stated = health(LLM_PROMPT, "SINK-ASSIST", "prov-x");
    assert_eq!(result(&files, &not_stated), Violation);
    let covered = Write {
        provider: "prov-y",
        ..not_stated
    };
    assert_eq!(result(&files, &covered), NonViolation);
}

#[test]
#[trace("FR-059-AC-8")]
fn a_write_without_a_category_is_no_violation_under_any_starter_rule() {
    // The kind in the event makes the write one that the rule is about.
    for (name, kind) in [
        (REGULATED, LLM_PROMPT),
        (PROMPT, LLM_PROMPT),
        (LOG, LOG_KIND),
        (DISPLAY, UI_SCREEN),
    ] {
        let files = rule(name);
        let with_health = health(kind, "SINK-DRAFT", "prov-x");
        assert_eq!(result(&files, &with_health), Violation, "{name}");
        let without = Write {
            categories: &[],
            ..with_health
        };
        assert_eq!(result(&files, &without), NonViolation, "{name}");
    }
}

#[test]
#[trace("FR-059-AC-2", "FR-059-AC-3")]
fn a_screen_shows_health_data_only_for_the_stated_purpose() {
    let files = rule(PURPOSE);
    let request: Value = serde_json::from_str(&files.request).expect("a request");
    assert_eq!(request["request"]["program"]["source"]["identity"], PURPOSE);
    let invoicing = shown("SINK-DESK-SCREEN", "billing", "invoicing");
    assert_eq!(result(&files, &invoicing), Violation);
    let treatment = shown("SINK-DESK-SCREEN", "billing", "treatment");
    assert_eq!(result(&files, &treatment), NonViolation);
    // An unknown purpose, and one in another spelling.
    for purpose in ["", "Treatment"] {
        let write = shown("SINK-DESK-SCREEN", "billing", purpose);
        assert_eq!(result(&files, &write), Violation, "{purpose:?}");
    }
}

#[test]
#[trace("FR-064-AC-14")]
fn a_sink_with_two_purposes_is_checked_for_each_write() {
    let changed = report_of_changed_model(
        "SINK-DESK-SCREEN.md",
        "purpose: [invoicing]",
        "purpose: [treatment, invoicing]",
    );
    let denies = |report: &str| {
        let report: Value = serde_json::from_str(report).expect("a JSON report");
        let denials = report["denials"].as_array().expect("denials");
        denials
            .iter()
            .any(|it| it["rule"] == PURPOSE && it["subject"]["id"] == "SINK-DESK-SCREEN")
    };
    assert!(denies(report()));
    assert!(!denies(&changed));
    let files = generated(&changed, PURPOSE);
    for (purpose, expected) in [("treatment", NonViolation), ("invoicing", Violation)] {
        let write = shown("SINK-DESK-SCREEN", "billing", purpose);
        assert_eq!(result(&files, &write), expected, "{purpose}");
    }
}

#[test]
#[trace("FR-056-AC-6", "FR-056-AC-7")]
fn the_values_of_the_declared_rule_decide() {
    let to_log = health(LOG_KIND, "SINK-APP-LOG", "none");
    let to_prompt = health(LLM_PROMPT, "SINK-DRAFT", "prov-x");
    for (name, from, to, write) in [
        (
            REGULATED,
            "any_of: [health, personal]",
            "any_of: [financial]",
            to_prompt,
        ),
        (
            PROMPT,
            "any_of: [llm_prompt, tool_call]",
            "any_of: [ui_screen]",
            to_prompt,
        ),
        (LOG, "any_of: [health]", "any_of: [personal]", to_log),
        (
            DISPLAY,
            "any_of: [health]",
            "any_of: [personal]",
            shown("SINK-DESK-SCREEN", "billing", "invoicing"),
        ),
    ] {
        assert_eq!(result(&rule(name), &write), Violation, "{name}");
        let changed = generated(&report_of_changed_rule(name, from, to), name);
        assert_eq!(result(&changed, &write), NonViolation, "{name}: {to}");
        let restored = generated(&report_of_changed_rule(name, from, from), name);
        assert_eq!(result(&restored, &write), Violation, "{name} restored");
    }
}

#[test]
#[trace("FR-064-AC-12", "FR-064-AC-11")]
fn a_withdrawn_agreement_makes_the_same_write_a_violation() {
    let write = health(LLM_PROMPT, "SINK-ASSIST", "prov-y");
    let before = rule(PROMPT);
    assert_eq!(result(&before, &write), NonViolation);
    let withdrawn = report_of_changed_model(
        "SINK-ASSIST.md",
        "processor_agreement: covered",
        "processor_agreement: not_covered",
    );
    let files = [
        Some(before.rule.as_bytes()),
        Some(before.request.as_bytes()),
    ];
    let differs = check(&withdrawn, PROMPT, on(), files[0], files[1]).expect("a rule");
    assert_eq!(differs, [RULE_FILE]);
    assert_eq!(result(&generated(&withdrawn, PROMPT), &write), Violation);
}

#[test]
#[trace("FR-064-AC-19")]
fn a_control_that_is_not_in_force_leaves_the_write_a_violation() {
    let write = health(LLM_PROMPT, "SINK-PSEUDO", "prov-x");
    assert_eq!(result(&rule(PROMPT), &write), NonViolation);
    for (keys, expected) in [
        ("status: rejected\n", Violation),
        (
            "validity_interval: {start: \"2000-01-01T00:00:00Z\", end: \"2001-01-01T00:00:00Z\"}\n",
            Violation,
        ),
        (
            "validity_interval: {start: \"2999-01-01T00:00:00Z\"}\n",
            Violation,
        ),
        (
            "status: approved\nvalidity_interval: {start: \"2000-01-01T00:00:00Z\"}\n",
            NonViolation,
        ),
    ] {
        let files = generated(&report_with_prompt_control(keys), PROMPT);
        assert_eq!(result(&files, &write), expected, "{keys}");
    }
}

#[test]
#[trace("FR-064-AC-10")]
fn a_request_with_other_kinds_than_its_rule_file_is_refused() {
    let MonitorRule { rule, request } = rule(PROMPT);
    assert_eq!(request.matches("_kinds_56\"").count(), 1);
    let request = request.replace("_kinds_56\"", "_kinds_1256\"");
    let files = [(RULE_FILE, rule.as_str()), (REQUEST_FILE, request.as_str())];
    for write in [
        health(LLM_PROMPT, "SINK-DRAFT", "prov-x"),
        health(LLM_PROMPT, "SINK-ASSIST", "prov-y"),
    ] {
        let dir = fsl::sandbox(&files, &log_of(vec![observation(&write)]));
        let (exit, lines) = fsl::monitor_output(&dir, REQUEST_FILE);
        assert_eq!(exit, Some(20), "{lines:#?}");
        let last = lines.last().expect("a line");
        assert_eq!(last["category"], "refusal", "{last}");
        let refused = last.to_string();
        assert!(refused.contains("HealthInLlmPromptOrToolCall_kinds_1256"));
    }
}

/// The observation without one of its members.
fn without(write: &Write<'_>, member: &str) -> Value {
    let mut observation = observation(write);
    let sample = observation["sample"].as_object_mut().expect("a sample");
    sample.remove(member).expect("the member");
    observation
}

/// The schema refuses the event of an example, and a session does not run its window.
#[track_caller]
fn assert_event_refused(name: &str) {
    let sink = sink_example(name);
    let events = validator(SINK_EVENT);
    let refused = sink
        .example
        .stream
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("JSON"))
        .filter(|event| !events.is_valid(event))
        .count();
    assert_eq!(refused, 1, "{name}");
    let contract = sink_contract(sink.request);
    let run = fsl::verdicts(&events, &sink.example, &contract, |_| Verdict::Holds);
    let run: Vec<u64> = run.iter().map(|it| it.window_sequence).collect();
    assert_eq!(run, [13], "{name}");
}

#[test]
#[trace("FR-059-AC-7")]
fn a_write_of_an_unknown_kind_settles_nothing() {
    let write = health(9, "SINK-DRAFT", "prov-x");
    let run = run(&rule(PROMPT), &log_of(vec![observation(&write)]));
    assert_eq!(run.summary["refused"], 1);
    assert_eq!(settled(&run), None);
    assert_event_refused("unknown-kind");
}

#[test]
#[trace("FR-059-AC-10")]
fn a_write_without_the_provider_member_settles_nothing() {
    let files = rule(PROMPT);
    let write = health(LLM_PROMPT, "SINK-DRAFT", "prov-x");
    let run = run(&files, &log_of(vec![without(&write, "provider")]));
    assert_eq!(run.summary["refused"], 1);
    assert_eq!(settled(&run), None);
    assert_event_refused("no-provider");
    // An empty provider is a value, and says that it is not known.
    for sink in ["SINK-DRAFT", "SINK-LOCAL"] {
        let write = health(LLM_PROMPT, sink, "");
        assert_eq!(result(&files, &write), Violation, "{sink}");
    }
}

/// The verdicts of the monitor on a sink example, with the rule and request of `files`.
fn verdicts_of(events: &Validator, sink: &SinkExample, files: &MonitorRule) -> Vec<WindowVerdict> {
    let name = sink.example.name;
    let verdict = |window: &[&Event]| {
        let run = run(files, &fsl::window_log(window));
        assert_eq!(run.summary["refused"], 0, "{name}: {run:?}");
        assert_eq!(run.summary["records"], window.len() + 1, "{name}");
        fsl::verdict(&run, window, settled(&run) == Some(NonViolation))
    };
    let contract = sink_contract(sink.request);
    fsl::verdicts(events, &sink.example, &contract, verdict)
}

#[test]
#[trace("FR-062-AC-4", "FR-063-AC-7")]
fn the_recorded_verdicts_of_the_sink_examples_are_those_of_the_monitor() {
    let events = validator(SINK_EVENT);
    for sink in SINK_EXAMPLES {
        let files = MonitorRule {
            rule: sink.rule.to_owned(),
            request: sink.request.to_owned(),
        };
        let found = verdicts_of(&events, sink, &files);
        assert_eq!(found, sink.example.verdicts, "{}", sink.example.name);
    }
}

#[test]
#[trace("FR-062-AC-7")]
fn each_change_of_a_condition_changes_the_verdict_on_a_sink_example() {
    // The example, a text of the rule that it is run with, and another in its place.
    // Three parts of these rules can go without a change on any input: the exemption
    // for `covered`, which never holds together with the condition before it, the row
    // of the sinks that are `not_covered`, whose absence reads as `unknown`, and the
    // exclusion of a window close, which has no categories.
    const KINDS_OF_PROMPT: &str =
        "(o.kind = 5 or o.kind = 6 or ModelKind(o.sink, 5) or ModelKind(o.sink, 6))";
    const NO_AGREEMENT: &str = "(Agreement(o.sink, o.provider, \"not_covered\") or Agreement(o.sink, o.provider, \"unknown\"))";
    const IS_HEALTH: &str = "(contains(o.categories, 0))";
    let changes = [
        // The kind of the sink, from the event and from the model.
        ("prompt-at-unknown-sink", "o.kind = 5 or ", ""),
        ("tool-call-at-unknown-sink", "o.kind = 6 or ", ""),
        ("prompt-sent-as-log", "ModelKind(o.sink, 5) or ", ""),
        ("tool-call-sent-as-log", " or ModelKind(o.sink, 6)", ""),
        ("uncovered-log", KINDS_OF_PROMPT, "(true)"),
        // The categories of the data.
        ("uncovered-prompt", IS_HEALTH, "(false)"),
        (
            "prompt-without-health",
            IS_HEALTH,
            "(contains(o.categories, 1))",
        ),
        (
            "prompt-without-health",
            IS_HEALTH,
            "(contains(o.categories, 2))",
        ),
        (
            "prompt-without-health",
            IS_HEALTH,
            "(contains(o.categories, 3))",
        ),
        // The agreement, for this provider at this sink.
        (
            "uncovered-prompt",
            "Agreement(o.sink, o.provider, \"not_covered\") or Agreement",
            "Agreement",
        ),
        (
            "prompt-to-other-provider",
            " or Agreement(o.sink, o.provider, \"unknown\")",
            "",
        ),
        ("prompt-without-processor", NO_AGREEMENT, "(true)"),
        (
            "prompt-to-other-provider",
            "provider = \"prov-y\" and state = \"covered\"",
            "state = \"covered\"",
        ),
        (
            "prompt-to-provider-of-other-sink",
            " and contains(Sinks6(), sink)",
            "",
        ),
        (
            "prompt-called-without-processor",
            " and contains(Sinks4(), sink)",
            "",
        ),
        // The safeguards.
        (
            "anonymized-prompt",
            "Safeguard(o.sink, \"anonymize\") or ",
            "",
        ),
        (
            "pseudonymized-prompt",
            " or Safeguard(o.sink, \"pseudonymize\")",
            "",
        ),
        // The rule about a purpose.
        ("screen-at-unknown-sink", "o.kind = 1 or ", ""),
        ("screen-sent-as-log", " or ModelKind(o.sink, 1)", ""),
        (
            "log-for-invoicing",
            "(o.kind = 1 or ModelKind(o.sink, 1))",
            "(true)",
        ),
        (
            "screen-without-health",
            IS_HEALTH,
            "(contains(o.categories, 1))",
        ),
        (
            "screen-without-health",
            IS_HEALTH,
            "(contains(o.categories, 2))",
        ),
        (
            "screen-without-health",
            IS_HEALTH,
            "(contains(o.categories, 3))",
        ),
        (
            "screen-for-treatment",
            "and not (o.purpose = \"treatment\")",
            "",
        ),
        (
            "screen-for-invoicing",
            "o.purpose = \"treatment\"",
            "not (o.purpose = \"\")",
        ),
    ];
    let events = validator(SINK_EVENT);
    for (name, from, to) in changes {
        let sink = sink_example(name);
        assert_eq!(sink.rule.matches(from).count(), 1, "{name}: {from}");
        let files = MonitorRule {
            rule: sink.rule.replace(from, to),
            request: sink.request.to_owned(),
        };
        let found = verdicts_of(&events, sink, &files);
        assert_ne!(found, sink.example.verdicts, "{name}: {from} as {to:?}");
    }
}
