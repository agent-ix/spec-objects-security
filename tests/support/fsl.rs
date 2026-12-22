//! Runs the `fsl monitor` that `FSL_BIN` names.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;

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
