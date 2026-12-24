//! FR-055: the shipped FSL rule, run with the real `fsl monitor` over the
//! cases of the FR-055 table. `FSL_BIN` must name the `fsl` executable
//! (`make monitor-integration`).
//!
//! The verdict is the monitor's: nothing here evaluates the rule. The reader's
//! check of FR-055 and its pass conditions are written here to state what the
//! table counts as a pass. The shipped implementation of that check is the
//! `fsl-monitor` adapter of quoin FR-277, not this module.

mod support;

use std::fs;
use std::path::{Path, PathBuf};

use agent_ix_flow_monitor::watches;
use agent_ix_monitoring_contracts::{EXAMPLES, Verdict};
use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::fsl::{self, LOG_FILE, Run};
use support::monitoring::{EVENT, validator};
use support::session::{Contract, Event};

const RULE_FILE: &str = "access_logging.fsl";
const REQUEST_FILE: &str = "request.json";

#[derive(Clone, Copy)]
enum Line<'a> {
    Access {
        classification: &'a str,
        actor: &'a str,
        item: &'a str,
        action: &'a str,
    },
    Audit(&'a str, &'a str),
    /// An audit of the named action; `Audit` is of `read`.
    AuditOf(&'a str, &'a str, &'a str),
    Close,
    UnknownKind,
    End,
    Checkpoint,
    /// An access cut in the middle of its line.
    Damaged,
}

const fn health<'a>(actor: &'a str, item: &'a str) -> Line<'a> {
    Line::Access {
        classification: "health",
        actor,
        item,
        action: "read",
    }
}

const A: Line<'static> = health("u1", "r1");
const A2: Line<'static> = health("u2", "r2");
const U: Line<'static> = Line::Audit("u1", "r1");
const C: Line<'static> = Line::Close;
const E: Line<'static> = Line::End;

fn observation(
    stamp: usize,
    kind: u8,
    actor: &str,
    item: &str,
    action: &str,
    class: &str,
) -> String {
    let text = |value: &str| json!({"kind": "string", "text": value});
    json!({
        "observation": {"sample": {
            "kind": {"integer": kind.to_string()},
            "actor": text(actor),
            "item": text(item),
            "action": text(action),
            "classification": text(class),
        }},
        "stamp": stamp.to_string(),
    })
    .to_string()
}

/// The log lines, each observation stamped with its zero-based line number.
fn log(lines: &[Line<'_>]) -> Vec<String> {
    lines
        .iter()
        .enumerate()
        .map(|(number, line)| match *line {
            Line::Access {
                classification,
                actor,
                item,
                action,
            } => observation(number, 0, actor, item, action, classification),
            Line::Audit(actor, item) => observation(number, 1, actor, item, "read", ""),
            Line::AuditOf(actor, item, action) => observation(number, 1, actor, item, action, ""),
            Line::Close => observation(number, 2, "", "", "", ""),
            Line::UnknownKind => observation(number, 3, "u1", "r1", "read", "health"),
            Line::End => json!({"end": true}).to_string(),
            Line::Checkpoint => json!({"checkpoint": "rel.json"}).to_string(),
            Line::Damaged => {
                let mut line = observation(number, 0, "u2", "r2", "read", "health");
                line.truncate(line.len() / 2);
                line
            }
        })
        .collect()
}

fn monitor_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("spec_objects_security/monitors")
}

fn shipped_rule() -> String {
    fs::read_to_string(monitor_dir().join(RULE_FILE)).expect("shipped rule")
}

/// A fresh directory with `rule`, the shipped request and the log.
fn sandbox(rule: &str, lines: &[String]) -> PathBuf {
    let request = fs::read_to_string(monitor_dir().join(REQUEST_FILE)).expect("shipped request");
    fsl::sandbox(&[(RULE_FILE, rule), (REQUEST_FILE, &request)], lines)
}

fn files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("read sandbox")
        .map(|entry| {
            entry
                .expect("sandbox entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// `fsl monitor` over the log in `dir`, the command of FR-055.
fn monitor(dir: &Path) -> Run {
    fsl::monitor(dir, REQUEST_FILE)
}

/// The categories of FR-023, and empty for an item that has none.
const CLASSIFICATIONS: [&str; 5] = ["", "health", "personal", "financial", "physical_operation"];

/// FR-055 reader's check: only observation lines, and the end line last, each
/// observation with a category of FR-023 or none.
fn reader_accepts(lines: &[String]) -> bool {
    lines.iter().enumerate().all(|(number, line)| {
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            return false;
        };
        if value == json!({"end": true}) {
            return number + 1 == lines.len();
        }
        is_observation(&value)
    })
}

fn is_observation(line: &Value) -> bool {
    let observation = &line["observation"];
    let sample = &observation["sample"];
    line.as_object().is_some_and(|it| it.len() == 2)
        && line["stamp"].is_string()
        && observation.as_object().is_some_and(|it| it.len() == 1)
        && sample.as_object().is_some_and(|it| it.len() == 5)
        && sample["kind"]["integer"].is_string()
        && ["actor", "item", "action", "classification"]
            .iter()
            .all(|field| sample[field]["kind"] == "string" && sample[field]["text"].is_string())
        && sample["classification"]["text"]
            .as_str()
            .is_some_and(|class| CLASSIFICATIONS.contains(&class))
}

/// FR-055: every condition under which a reader counts a log as a pass.
fn is_pass(lines: &[String], run: &Run) -> bool {
    reader_accepts(lines)
        && run.exit == Some(0)
        && run.summary["refused"] == 0
        && run.clause()["category"] == "success"
        && lines.last() == Some(&json!({"end": true}).to_string())
        && run.summary["records"] == lines.len()
}

/// The reader: the check first, and the monitor only for a log it accepts.
fn read(dir: &Path, lines: &[String]) -> Option<Run> {
    reader_accepts(lines).then(|| monitor(dir))
}

/// 100 audited accesses, each with its own actor and item, a window close after
/// every 50th.
fn audited_window(pairs: &[(String, String)]) -> Vec<Line<'_>> {
    pairs
        .chunks(50)
        .flat_map(|window| {
            window
                .iter()
                .flat_map(|(actor, item)| [health(actor, item), Line::Audit(actor, item)])
                .chain([Line::Close])
        })
        .collect()
}

fn hundred_pairs() -> Vec<(String, String)> {
    (1..=100)
        .map(|number| (format!("u{number}"), format!("r{number}")))
        .collect()
}

/// An access whose category is written as `classification`.
const fn classified(classification: &str) -> Line<'_> {
    Line::Access {
        classification,
        actor: "u1",
        item: "r1",
        action: "read",
    }
}

fn ended<'a>(mut lines: Vec<Line<'a>>) -> Vec<Line<'a>> {
    lines.push(Line::End);
    lines
}

struct Case<'a> {
    number: u8,
    lines: Vec<Line<'a>>,
    category: &'static str,
    exit: i32,
    /// The access position and the close stamp of a violation.
    settlement: Option<(&'static str, &'static str)>,
    /// The line number of the refused line.
    refused: Option<u64>,
    /// `records`, where it differs from the number of lines.
    records: Option<u64>,
    pass: bool,
}

fn case<'a>(number: u8, lines: &[Line<'a>], category: &'static str, exit: i32) -> Case<'a> {
    Case {
        number,
        lines: lines.to_vec(),
        category,
        exit,
        settlement: None,
        refused: None,
        records: None,
        pass: false,
    }
}

fn success<'a>(number: u8, lines: &[Line<'a>]) -> Case<'a> {
    case(number, lines, "success", 0)
}

fn violation<'a>(
    number: u8,
    lines: &[Line<'a>],
    access: &'static str,
    close: &'static str,
) -> Case<'a> {
    Case {
        settlement: Some((access, close)),
        ..case(number, lines, "violation", 10)
    }
}

#[test]
#[trace(
    "FR-055-AC-1",
    "FR-055-AC-2",
    "FR-055-AC-3",
    "FR-055-AC-4",
    "FR-055-AC-5",
    "FR-055-AC-6",
    "FR-055-AC-7",
    "FR-055-AC-8",
    "FR-055-AC-9",
    "FR-055-AC-10",
    "FR-055-AC-11",
    "FR-055-AC-12",
    "FR-055-AC-14",
    "FR-055-AC-16",
    "FR-055-AC-17",
    "FR-055-AC-18",
    "FR-055-AC-19"
)]
fn each_case_of_the_table_gets_its_stated_result() {
    let financial = Line::Access {
        classification: "financial",
        actor: "u1",
        item: "r1",
        action: "read",
    };
    let write = Line::Access {
        classification: "health",
        actor: "u1",
        item: "r1",
        action: "write",
    };
    let (u_r2, u_u2) = (Line::Audit("u1", "r2"), Line::Audit("u2", "r1"));
    let (u2, k) = (Line::Audit("u2", "r2"), Line::UnknownKind);
    let u_write = Line::AuditOf("u1", "r1", "write");
    let pairs = hundred_pairs();

    let cases = [
        Case {
            pass: true,
            ..success(1, &[A, U, C, E])
        },
        violation(2, &[A, C, E], "0", "1"),
        violation(3, &[A, u_u2, C, E], "0", "2"),
        Case {
            pass: true,
            ..success(4, &[financial, C, E])
        },
        case(5, &[A, E], "pending", 0),
        Case {
            refused: Some(1),
            ..success(6, &[A, k, U, C, E])
        },
        violation(7, &[write, C, E], "0", "1"),
        violation(8, &[A, u_r2, C, E], "0", "2"),
        violation(9, &[A, A2, U, C, E], "1", "3"),
        Case {
            pass: true,
            ..success(10, &[A, A2, u2, U, C, E])
        },
        violation(11, &[U, A, C, E], "1", "2"),
        Case {
            refused: Some(0),
            ..violation(12, &[k, A, C, E], "0", "2")
        },
        success(13, &[A, U, C]),
        Case {
            records: Some(4),
            ..success(14, &[A, U, C, E, A2, C, E])
        },
        success(15, &[A, U, C, Line::Checkpoint, E]),
        case(16, &ended(audited_window(&pairs)), "incomplete", 22),
        Case {
            refused: Some(3),
            ..success(17, &[A, U, C, Line::Damaged, C, E])
        },
        violation(18, &[A, U, C, A2, C, E], "3", "4"),
        success(19, &[classified("Health"), C, E]),
        // Two actions on one item: one audit does not stand for both.
        violation(20, &[A, write, U, C, E], "1", "3"),
        Case {
            pass: true,
            ..success(21, &[A, A, write, U, u_write, C, E])
        },
        // Unaudited accesses outside `Watched`: an item with no FR-023
        // category, then the categories the rule does not watch.
        Case {
            pass: true,
            ..success(22, &[classified(""), C, E])
        },
        Case {
            pass: true,
            ..success(23, &[classified("personal"), C, E])
        },
        Case {
            pass: true,
            ..success(24, &[classified("physical_operation"), C, E])
        },
    ];

    let rule = shipped_rule();
    for case in cases {
        let number = case.number;
        let lines = log(&case.lines);
        let run = monitor(&sandbox(&rule, &lines));
        let clause = run.clause();
        assert_eq!(clause["category"], case.category, "case {number}");
        assert_eq!(run.exit, Some(case.exit), "case {number}");
        let settlement = &clause["settlement"];
        assert_eq!(
            (
                settlement["position"].as_str(),
                settlement["horizon"].as_str()
            ),
            (
                case.settlement.map(|(position, _)| position),
                case.settlement.map(|(_, horizon)| horizon)
            ),
            "case {number}"
        );
        assert_eq!(
            run.summary["refused"],
            u64::from(case.refused.is_some()),
            "case {number}"
        );
        let refusals: Vec<(&Value, Option<u64>)> = run
            .refusals
            .iter()
            .map(|event| (&event["clause"], event["record"].as_u64()))
            .collect();
        let expected: Vec<(&Value, Option<u64>)> = case
            .refused
            .iter()
            .map(|record| (&Value::Null, Some(*record)))
            .collect();
        assert_eq!(refusals, expected, "case {number}");
        let records = case.records.unwrap_or(lines.len() as u64);
        assert_eq!(run.summary["records"], records, "case {number}");
        assert_eq!(is_pass(&lines, &run), case.pass, "case {number}");
    }
}

#[test]
#[trace("FR-055-AC-20")]
fn the_rule_watches_the_categories_that_its_line_states() {
    let rule = shipped_rule();
    let stated = watches(&rule, "AccessIsAudited")
        .expect("a well-formed line")
        .expect("a line for the clause");
    for class in CLASSIFICATIONS {
        let run = monitor(&sandbox(&rule, &log(&[classified(class), C, E])));
        let is_violated = run.clause()["category"] == "violation";
        assert_eq!(is_violated, stated.is_watched(&[class]), "{class:?}");
    }
}

/// The shipped rule with `Watched` widened to hold for `class` too.
fn rule_that_also_watches(class: &str) -> String {
    let shipped = shipped_rule();
    let health_only = "classification = \"health\"\n";
    assert_eq!(shipped.matches(health_only).count(), 1, "{shipped}");
    shipped.replace(
        health_only,
        &format!("classification = \"health\" or classification = \"{class}\"\n"),
    )
}

#[test]
#[trace("FR-055-AC-4")]
fn an_access_violates_once_watched_also_holds_for_its_category() {
    let widened = rule_that_also_watches("financial");
    let lines = log(&[
        Line::Access {
            classification: "financial",
            actor: "u1",
            item: "r1",
            action: "read",
        },
        C,
        E,
    ]);
    let run = monitor(&sandbox(&widened, &lines));
    assert_eq!(run.clause()["category"], "violation");
    assert_eq!(run.exit, Some(10));
}

/// A vendor reads and changes the settings of one item, and only the read is
/// audited. The violation names the line of the `change_settings` access.
#[test]
#[trace("FR-055-AC-4", "FR-055-AC-18")]
fn an_audit_of_one_action_leaves_the_access_of_another_open() {
    let (actor, item) = ("ix://wind/identity/VENDOR", "ix://wind/facility/T7");
    for (class, rule) in [
        ("health", shipped_rule()),
        (
            "physical_operation",
            rule_that_also_watches("physical_operation"),
        ),
    ] {
        let access = |action| Line::Access {
            classification: class,
            actor,
            item,
            action,
        };
        let lines = log(&[
            access("read_vibration"),
            access("change_settings"),
            Line::AuditOf(actor, item, "read_vibration"),
            C,
            E,
        ]);
        let run = monitor(&sandbox(&rule, &lines));
        assert_eq!(run.clause()["category"], "violation", "{class}");
        assert_eq!(run.exit, Some(10), "{class}");
        let position: usize = run.clause()["settlement"]["position"]
            .as_str()
            .expect("a position")
            .parse()
            .expect("a number");
        let named: Value = serde_json::from_str(&lines[position]).expect("a log line");
        let sample = &named["observation"]["sample"];
        assert_eq!(sample["kind"]["integer"], "0", "{class}");
        assert_eq!(sample["action"]["text"], "change_settings", "{class}");
    }
}

#[test]
#[trace("FR-055-AC-13", "FR-055-AC-15")]
fn the_reader_refuses_a_log_without_running_the_monitor_or_changing_it() {
    let rule = shipped_rule();
    let untouched = [RULE_FILE, LOG_FILE, REQUEST_FILE];

    let checkpoint = log(&[A, U, C, Line::Checkpoint, E]);
    let dir = sandbox(&rule, &checkpoint);
    assert!(read(&dir, &checkpoint).is_none());
    assert_eq!(files(&dir), untouched);
    // The same log handed to the monitor does write the checkpoint file.
    monitor(&dir);
    assert!(dir.join("rel.json").is_file());

    let damaged = log(&[A, U, C, Line::Damaged, C, E]);
    let dir = sandbox(&rule, &damaged);
    let written = fs::read(dir.join(LOG_FILE)).expect("log");
    assert!(read(&dir, &damaged).is_none());
    assert_eq!(files(&dir), untouched);
    assert_eq!(fs::read(dir.join(LOG_FILE)).expect("log"), written);
    assert_eq!(monitor(&dir).summary["refused"], 1);

    let complete = log(&[A, U, C, E]);
    assert!(read(&sandbox(&rule, &complete), &complete).is_some());
}

#[test]
#[trace("FR-055-AC-17")]
fn the_reader_refuses_a_category_that_fr_023_does_not_name() {
    let rule = shipped_rule();
    for class in ["Health", "HEALTH", "health,financial"] {
        let lines = log(&[classified(class), C, E]);
        let dir = sandbox(&rule, &lines);
        let written = fs::read(dir.join(LOG_FILE)).expect("log");
        assert!(read(&dir, &lines).is_none(), "{class}");
        assert_eq!(files(&dir), [RULE_FILE, LOG_FILE, REQUEST_FILE], "{class}");
        assert_eq!(fs::read(dir.join(LOG_FILE)).expect("log"), written);
    }
    for class in CLASSIFICATIONS {
        let lines = log(&[classified(class), U, C, E]);
        assert!(read(&sandbox(&rule, &lines), &lines).is_some(), "{class}");
    }
}

#[test]
#[trace("FR-055-AC-14")]
fn each_part_of_a_log_too_long_for_one_run_succeeds_when_split_at_a_close() {
    let rule = shipped_rule();
    let pairs = hundred_pairs();
    let whole = audited_window(&pairs);
    let first_close = whole
        .iter()
        .position(|line| matches!(line, Line::Close))
        .expect("a window close");
    let (first, second) = whole.split_at(first_close + 1);
    for part in [first, second] {
        let lines = log(&ended(part.to_vec()));
        let run = monitor(&sandbox(&rule, &lines));
        assert_eq!(run.clause()["category"], "success");
        assert!(is_pass(&lines, &run));
    }
}

#[test]
#[trace("FR-055-AC-1", "FR-055-AC-6")]
fn the_shipped_fixture_logs_pass_and_do_not_pass() {
    let rule = shipped_rule();
    let fixture = |name: &str| -> Vec<String> {
        fs::read_to_string(monitor_dir().join("access_logging/fixtures").join(name))
            .expect("fixture log")
            .lines()
            .map(str::to_string)
            .collect()
    };
    let lines = fixture("success.jsonl");
    assert!(is_pass(&lines, &monitor(&sandbox(&rule, &lines))));

    let lines = fixture("unknown-kind.jsonl");
    let run = monitor(&sandbox(&rule, &lines));
    assert_eq!(run.summary["refused"], 1);
    assert!(!is_pass(&lines, &run));
}

/// The verdict of the monitor on one window of a stream of FR-061, given as its
/// events and then its close.
fn verdict(window: &[&Event]) -> Verdict {
    verdict_of(&shipped_rule(), window)
}

fn verdict_of(rule: &str, window: &[&Event]) -> Verdict {
    let log = fsl::window_log(window);
    let dir = sandbox(rule, &log);
    let run = read(&dir, &log).expect("the reader's check accepts the window");
    // A rule that no window close bounds leaves the obligation open.
    if run.clause()["category"] == "pending" {
        return Verdict::Undecided;
    }
    fsl::verdict(&run, window, is_pass(&log, &run))
}

#[test]
#[trace("FR-061-AC-12", "FR-062-AC-4")]
fn the_recorded_verdicts_are_those_of_the_monitor() {
    let events = validator(EVENT);
    for example in EXAMPLES {
        let found = fsl::verdicts(&events, example, &Contract::Access, verdict);
        assert_eq!(found, example.verdicts, "{}", example.name);
    }
}

/// The shipped rule with one text replaced.
fn changed_rule(from: &str, to: &str) -> String {
    let rule = shipped_rule();
    assert_eq!(rule.matches(from).count(), 1, "{from}");
    rule.replace(from, to)
}

#[test]
#[trace("FR-062-AC-7")]
fn each_change_of_a_condition_changes_the_verdict_on_an_example() {
    const WATCHED: &str = "  classification = \"health\"";
    const NO_CLOSE: &str = "not (o.kind = 2)";
    let watched_too = |class: &str| format!("{WATCHED} or classification = \"{class}\"");
    let mut changes: Vec<(&str, &str, String)> = [
        // Which event starts the obligation.
        ("violation", "a.kind = 0", "a.kind = 1"),
        ("audit-of-other-actor", WATCHED, "  false"),
        ("unwatched-categories", WATCHED, "  true"),
        // Which event settles it.
        ("complete", "String = a.actor", "String = a.item"),
        ("complete", "String = a.item", "String = a.action"),
        ("violation", "o.kind = 1 and ", ""),
        ("audit-of-other-actor", " and o.actor = actor", ""),
        ("audit-of-other-item", " and o.item = item", ""),
        ("audit-of-other-action", " and o.action = action", ""),
        (
            "two-open-accesses",
            "String = a.action",
            "String = \"read\"",
        ),
        // Until when.
        ("violation", NO_CLOSE, "true"),
        (
            "two-open-accesses",
            NO_CLOSE,
            "not (o.kind = 2) and not (o.kind = 0 and not (o.actor = actor))",
        ),
        (
            "two-open-accesses",
            NO_CLOSE,
            "not (o.kind = 2) and not (o.kind = 1)",
        ),
    ]
    .map(|(example, from, to)| (example, from, to.to_owned()))
    .into();
    changes.extend(
        CLASSIFICATIONS
            .into_iter()
            .filter(|class| *class != "health")
            .map(|class| ("unwatched-categories", WATCHED, watched_too(class))),
    );
    let events = validator(EVENT);
    for (name, from, to) in changes {
        let example = EXAMPLES
            .iter()
            .find(|example| example.name == name)
            .unwrap_or_else(|| panic!("no example {name}"));
        let rule = changed_rule(from, &to);
        let found = fsl::verdicts(&events, example, &Contract::Access, |window| {
            verdict_of(&rule, window)
        });
        assert_ne!(found, example.verdicts, "{name}: {from:?} as {to:?}");
    }
}
