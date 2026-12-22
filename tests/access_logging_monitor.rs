//! FR-055: the shipped FSL rule, run with the real `fsl monitor` over the
//! cases of the FR-055 table. `FSL_BIN` must name the `fsl` executable
//! (`make monitor-integration`).
//!
//! The verdict is the monitor's: nothing here evaluates the rule. The reader's
//! check of FR-055 and its pass conditions are written here to state what the
//! table counts as a pass. The shipped implementation of that check is the
//! `fsl-monitor` adapter of quoin FR-277, not this module.

mod support;

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::session::{Event, Line as Numbered, Time, access_is_audited, session};

const RULE_FILE: &str = "access_logging.fsl";
const REQUEST_FILE: &str = "request.json";
const LOG_FILE: &str = "log.jsonl";

#[derive(Clone, Copy)]
enum Line<'a> {
    Access {
        classification: &'a str,
        actor: &'a str,
        item: &'a str,
        action: &'a str,
    },
    Audit(&'a str, &'a str),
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

/// A fresh directory holding `rule`, the shipped request and the log, so that
/// a file the monitor writes is visible and the source tree stays clean.
fn sandbox(rule: &str, lines: &[String]) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "access-monitor-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).expect("create sandbox");
    fs::write(dir.join(RULE_FILE), rule).expect("write rule");
    fs::copy(monitor_dir().join(REQUEST_FILE), dir.join(REQUEST_FILE)).expect("copy request");
    fs::write(dir.join(LOG_FILE), lines.join("\n") + "\n").expect("write log");
    dir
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

struct Run {
    exit: Option<i32>,
    refusals: Vec<Value>,
    summary: Value,
}

impl Run {
    fn clause(&self) -> &Value {
        &self.summary["clauses"][0]
    }
}

/// `fsl monitor` over the log in `dir`, the command of FR-055.
fn monitor(dir: &Path) -> Run {
    let fsl = env::var_os("FSL_BIN")
        .filter(|path| !path.is_empty())
        .expect("FSL_BIN must name the fsl executable");
    let output = Command::new(fsl)
        .current_dir(dir)
        .args([
            "monitor",
            REQUEST_FILE,
            "--input",
            LOG_FILE,
            "--format",
            "json",
        ])
        .output()
        .expect("run the fsl named by FSL_BIN");
    let text = String::from_utf8_lossy(&output.stdout);
    let mut lines: Vec<Value> = text
        .lines()
        .map(|line| {
            serde_json::from_str(line).unwrap_or_else(|e| panic!("output line {line:?}: {e}"))
        })
        .collect();
    let summary = lines.pop().unwrap_or_else(|| {
        panic!(
            "no monitor output, exit {:?}: {}",
            output.status.code(),
            String::from_utf8_lossy(&output.stderr)
        )
    });
    assert_eq!(summary["format"], "filament.monitor-summary/1", "{summary}");
    lines.retain(|line| line["category"] == "refusal");
    Run {
        exit: output.status.code(),
        refusals: lines,
        summary,
    }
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
    "FR-055-AC-17"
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
#[trace("FR-055-AC-4")]
fn an_access_violates_once_watched_also_holds_for_its_category() {
    let shipped = shipped_rule();
    let health_only = "classification = \"health\"\n";
    assert_eq!(shipped.matches(health_only).count(), 1, "{shipped}");
    let widened = shipped.replace(
        health_only,
        "classification = \"health\" or classification = \"financial\"\n",
    );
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

/// The numbered events of a stream of FR-061 as JSON, by number. The first
/// event with a number stands, and a line that is no JSON is left out. That is
/// enough to compare verdicts: tests/monitoring_contracts.rs has the rest.
fn numbered(stream: &str) -> BTreeMap<u64, Value> {
    let mut events = BTreeMap::new();
    for line in stream.lines() {
        if let Ok(event) = serde_json::from_str::<Value>(line) {
            let number = event["sequence"].as_u64().expect("a number");
            events.entry(number).or_insert(event);
        }
    }
    events
}

#[test]
#[trace("FR-061-AC-12")]
fn the_monitor_agrees_with_the_reference_reader_on_each_window_it_runs() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/monitoring/streams");
    let mut verdicts: BTreeMap<Vec<String>, Option<usize>> = BTreeMap::new();
    for path in fs::read_dir(dir).expect("streams") {
        let path = path.expect("entry").path();
        let stream = fs::read_to_string(&path).expect("stream");
        let events = numbered(&stream);
        // The event schema refuses a close without a count.
        let accepted: Vec<Numbered> = events
            .values()
            .filter(|event| {
                let close = event["observation"]["sample"]["kind"]["integer"] == "2";
                close == event.get("window").is_some()
            })
            .map(|event| Numbered::Event(Event::read(event)))
            .collect();
        let ended = Time::parse("2026-03-02T09:00:00+01:00");
        let session = session(&accepted, access_is_audited, None, &ended);
        for close in session.run {
            let first = close - events[&close]["window"]["events"].as_u64().expect("events");
            let log: Vec<String> = (first..=close)
                .enumerate()
                .map(|(stamp, number)| {
                    let observation = &events[&number]["observation"];
                    json!({"observation": observation, "stamp": stamp.to_string()}).to_string()
                })
                .chain([json!({"end": true}).to_string()])
                .collect();
            let violation = session.violations.iter().find(|(at, _)| *at == close);
            let position = violation.map(|(_, event)| usize::try_from(event - first).unwrap());
            verdicts.insert(log, position);
        }
    }
    assert!(verdicts.values().any(Option::is_some));
    assert!(verdicts.values().any(Option::is_none));
    for (log, position) in verdicts {
        let dir = sandbox(&shipped_rule(), &log);
        let run = read(&dir, &log).expect("the reader's check accepts the window");
        if let Some(position) = position {
            assert_eq!(run.clause()["category"], "violation", "{log:#?}");
            assert_eq!(
                run.clause()["settlement"]["position"],
                position.to_string(),
                "{log:#?}"
            );
        } else {
            assert!(is_pass(&log, &run), "{log:#?}: {}", run.summary);
        }
    }
}
