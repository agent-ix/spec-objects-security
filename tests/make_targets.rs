//! The make targets that need an external program stop when it is missing, and CI runs them.

mod support;

use std::process::{Command, Output};

use ix_trace_rs::trace;
use saphyr::{LoadableYamlNode, Yaml};
use support::root;

/// Make with `echo` in the place of Cargo, so the test command is printed and
/// not run.
fn make(target: &str, variables: &[(&str, &str)]) -> Output {
    let mut command = Command::new("make");
    command
        .current_dir(root())
        .args(["--no-print-directory", target, "CARGO=echo"])
        .env_remove("MAKEFLAGS")
        .env_remove("MAKELEVEL")
        .env_remove("MFLAGS");
    for (name, value) in variables {
        command.arg(format!("{name}={value}"));
    }
    command.output().expect("run make")
}

/// `target` runs `cargo` with `arguments` when every variable names a program,
/// and names the variable that does not.
fn assert_needs(target: &str, variables: &[&str], arguments: &str) {
    let program = env!("CARGO");
    let set = |missing: Option<&str>, value: &'static str| -> Vec<(&str, &str)> {
        variables
            .iter()
            .map(|name| {
                (
                    *name,
                    if missing == Some(*name) {
                        value
                    } else {
                        program
                    },
                )
            })
            .collect()
    };
    let output = make(target, &set(None, ""));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(stdout.lines().last(), Some(arguments), "{output:?}");

    for name in variables {
        for value in ["", "/nonexistent/program", "/"] {
            let output = make(target, &set(Some(name), value));
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(!output.status.success(), "{name}={value}: {output:?}");
            assert!(
                stderr.contains(&format!("{name} must name")),
                "{name}={value}: {stderr}"
            );
            assert!(output.stdout.is_empty(), "{name}={value}: {output:?}");
        }
    }
}

#[trace("FR-070-AC-1")]
#[test]
fn make_test_needs_fsl_and_runs_the_monitor_suites() {
    assert_needs(
        "test",
        &["FSL_BIN"],
        "test --locked --features monitor-integration",
    );
}

#[trace("FR-070-AC-2")]
#[test]
fn make_consumer_acceptance_needs_its_programs_and_runs_the_ignored_tests() {
    assert_needs(
        "consumer-acceptance",
        &[
            "PACKAGE_CONSUMER",
            "PANDOC",
            "ENGINEERING_ASSURANCE",
            "MMDR",
        ],
        "test --locked -j 4 --no-fail-fast -- --ignored --test-threads=4 \
         --skip the_serves_key --skip has_a_publishable_module",
    );
}

#[trace("FR-070-AC-6")]
#[test]
fn ci_installs_fsl_and_then_runs_make_test() {
    let text = std::fs::read_to_string(root().join(".github/workflows/ci.yml")).expect("ci.yml");
    let workflow = Yaml::load_from_str(&text).expect("ci.yml is YAML");
    let steps = workflow[0]
        .as_mapping_get("jobs")
        .and_then(|jobs| jobs.as_mapping_get("check"))
        .and_then(|job| job.as_mapping_get("steps"))
        .and_then(Yaml::as_vec)
        .expect("the steps of the check job");
    let runs: Vec<&str> = steps
        .iter()
        .map(|step| {
            step.as_mapping_get("run")
                .and_then(Yaml::as_str)
                .unwrap_or("")
        })
        .collect();
    let test = runs
        .iter()
        .position(|run| run.trim() == "make test")
        .unwrap_or_else(|| panic!("no step runs `make test`: {runs:?}"));
    assert!(
        runs[..test]
            .iter()
            .any(|run| run.contains("fsl-v") && run.contains("GITHUB_PATH")),
        "no step before `make test` puts fsl on the PATH: {runs:?}"
    );
}
