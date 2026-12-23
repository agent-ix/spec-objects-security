//! The make targets that need an external program stop when it is missing.

mod support;

use std::process::{Command, Output};

use ix_trace_rs::trace;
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
         --skip the_serves_key --skip has_a_publishable_module \
         --skip event_in_no_range",
    );
}
