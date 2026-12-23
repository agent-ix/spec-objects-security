//! Runs the `fsl monitor` that `FSL_BIN` names.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use agent_ix_monitoring_contracts::{ENDED, Example, Verdict, WindowVerdict};
use jsonschema::Validator;
use serde_json::{Value, json};

use super::monitoring::lines;
use super::session::{Asked, Contract, Event, Time, session};

pub const LOG_FILE: &str = "log.jsonl";

/// A fresh directory with `files` and the log, so that a file the monitor writes
/// is visible and the source tree stays clean.
pub fn sandbox(files: &[(&str, &str)], lines: &[String]) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "monitor-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).expect("create sandbox");
    for (name, text) in files {
        fs::write(dir.join(name), text).expect("write a monitor file");
    }
    fs::write(dir.join(LOG_FILE), lines.join("\n") + "\n").expect("write log");
    dir
}

#[derive(Debug)]
pub struct Run {
    pub exit: Option<i32>,
    pub refusals: Vec<Value>,
    pub summary: Value,
}

impl Run {
    pub fn clause(&self) -> &Value {
        &self.summary["clauses"][0]
    }
}

/// `fsl monitor` over the log in `dir`: the exit code, and each line it wrote.
pub fn monitor_output(dir: &Path, request: &str) -> (Option<i32>, Vec<Value>) {
    let fsl = env::var_os("FSL_BIN")
        .filter(|path| !path.is_empty())
        .expect("FSL_BIN must name the fsl executable");
    let output = Command::new(fsl)
        .current_dir(dir)
        .args(["monitor", request, "--input", LOG_FILE, "--format", "json"])
        .output()
        .expect("run the fsl named by FSL_BIN");
    let lines: Vec<Value> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| {
            serde_json::from_str(line).unwrap_or_else(|e| panic!("output line {line:?}: {e}"))
        })
        .collect();
    assert!(
        !lines.is_empty(),
        "no monitor output, exit {:?}: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    (output.status.code(), lines)
}

/// A run over the log in `dir` that ends with a summary.
pub fn monitor(dir: &Path, request: &str) -> Run {
    let (exit, mut lines) = monitor_output(dir, request);
    let summary = lines.pop().expect("a last line");
    assert_eq!(summary["format"], "filament.monitor-summary/1", "{summary}");
    lines.retain(|line| line["category"] == "refusal");
    Run {
        exit,
        refusals: lines,
        summary,
    }
}

/// The log of FR-055 for one window of a stream of FR-061, given as its events and
/// then its close.
pub fn window_log(window: &[&Event]) -> Vec<String> {
    window
        .iter()
        .enumerate()
        .map(|(stamp, event)| {
            json!({"observation": event.observation, "stamp": stamp.to_string()}).to_string()
        })
        .chain([json!({"end": true}).to_string()])
        .collect()
}

/// The verdict of a `run` over [`window_log`]. `passes` tells whether the run counts
/// as a pass.
pub fn verdict(run: &Run, window: &[&Event], passes: bool) -> Verdict {
    if passes {
        return Verdict::Holds;
    }
    let clause = run.clause();
    if clause["category"] == "success" {
        assert_ne!(run.summary["refused"], 0, "{clause}");
        return Verdict::Refused;
    }
    if clause["category"] == "incomplete" {
        return Verdict::Undecided;
    }
    assert_eq!(clause["category"], "violation", "{window:#?}: {clause}");
    let position = clause["settlement"]["position"].as_str();
    Verdict::Violated {
        event_sequence: position.map(|it| window[it.parse::<usize>().expect("a position")].number),
    }
}

/// The verdicts that `verdict` gives for the windows of an example that a session
/// runs. `events` is the validator of the event of `contract`.
pub fn verdicts(
    events: &Validator,
    example: &Example,
    contract: &Contract,
    verdict: impl Fn(&[&Event]) -> Verdict,
) -> Vec<WindowVerdict> {
    let asked = example
        .asked
        .map(|(start, end)| Asked::new(Time::parse(start), Time::parse(end)).expect("a period"));
    let lines = lines(events, example, contract);
    let mut found = Vec::new();
    session(&lines, asked, &Time::parse(ENDED), |window| {
        let verdict = verdict(window);
        found.push(WindowVerdict {
            window_sequence: window.last().expect("the close").number,
            verdict,
        });
        verdict
    });
    found
}
