//! Exercise the shipped OT profiles through Dossier and the DOCX exporter.

mod support;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use ix_trace_rs::trace;
use serde_json::Value;
use support::{quire, root, scratch};

const PROFILE: &str = "nist-sp800-82r3-ot";

fn absolute_env(name: &str) -> PathBuf {
    PathBuf::from(env::var_os(name).unwrap_or_else(|| panic!("set {name}")))
        .canonicalize()
        .unwrap_or_else(|error| panic!("resolve {name}: {error}"))
}

fn run(command: &mut Command, expected: i32) -> Output {
    let output = command.output().expect("start acceptance tool");
    assert_eq!(
        output.status.code(),
        Some(expected),
        "{command:?}\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn install_modules(work: &Path) -> Vec<PathBuf> {
    let dir = absolute_env("OT_EXPORT_MODULES_DIR");
    let quoin = absolute_env("QUOIN");
    let home = work.join("ix-home");
    let mut modules = vec![root().join("spec_objects_security")];
    modules.extend(
        [
            "spec-artifacts-iso",
            "spec-artifacts-process",
            "spec-objects-architecture",
            "spec-objects-business",
            "spec-objects-safety",
        ]
        .map(|name| dir.join(name)),
    );
    for module in &modules {
        run(
            Command::new(&quoin)
                .current_dir(work)
                .env("IX_HOME", &home)
                .args(["module", "install", "--no-project-config", "--config-root"])
                .arg(&home)
                .arg(format!("path:{}", module.display())),
            0,
        );
    }
    modules
}

fn dossier_command(dossier: &Path, home: &Path, repo: &Path) -> Command {
    let mut command = Command::new(dossier);
    command.current_dir(repo).env("IX_HOME", home);
    command
}

fn prepare_package(dossier: &Path, home: &Path, repo: &Path, level: &str, modules: &[PathBuf]) {
    fs::create_dir_all(repo.join(".ix")).expect("create project configuration");
    fs::create_dir(repo.join("spec")).expect("create empty spec root");
    fs::write(
        repo.join(".ix/source-profile.yaml"),
        format!("profile: {PROFILE}\ncontext:\n  baseline: {level}\n"),
    )
    .expect("select shipped profile");
    run(
        Command::new("git").current_dir(repo).args(["init", "-q"]),
        0,
    );
    let evaluation = run(
        dossier_command(dossier, home, repo)
            .args(["profile", "evaluate", "--config-root"])
            .arg(home),
        0,
    );
    let report: Value = serde_json::from_slice(&evaluation.stdout).expect("profile evaluation");
    assert_eq!(report["profile"], PROFILE);
    assert_eq!(report["otOverlay"]["level"], level);
    fs::write(repo.join("applicability.json"), evaluation.stdout).expect("save applicability");
    run(&mut submission(dossier, home, repo, modules, "generate"), 1);
    run(
        Command::new("git")
            .current_dir(repo)
            .args(["add", "dossier"]),
        0,
    );
    run(
        Command::new("git").current_dir(repo).args([
            "commit",
            "-qm",
            "Record generated OT acceptance package",
        ]),
        0,
    );
}

fn submission(
    dossier: &Path,
    home: &Path,
    repo: &Path,
    modules: &[PathBuf],
    action: &str,
) -> Command {
    let mut command = dossier_command(dossier, home, repo);
    command
        .args([
            action,
            "--submission",
            PROFILE,
            "--applicability",
            "applicability.json",
            "--version",
            "1.0",
            "--as-of",
            "2026-01-01T00:00:00Z",
            "--config-root",
        ])
        .arg(home);
    for module in modules {
        command.arg("--module").arg(module);
    }
    command
}

fn assert_overlay(index: &str, level: &str) {
    let normalized = index.split_whitespace().collect::<Vec<_>>().join(" ");
    let (_, overlay) = normalized
        .split_once("Overlay applicability")
        .expect("DOCX includes overlay applicability");
    assert!(overlay.contains("NIST SP 800-82 Rev. 3 Appendix F Table 22"));
    assert!(overlay.contains(&format!("Impact level: {level}")));

    let includes = |label: &str, next: &str, id: &str| {
        overlay
            .split_once(label)
            .and_then(|(_, after)| after.split_once(next))
            .unwrap_or_else(|| panic!("{level}: DOCX missing {label} list"))
            .0
            .split(',')
            .any(|item| item.trim() == id)
    };
    let selected = |id| includes("Selected controls:", "Added controls:", id);
    let added = |id| includes("Added controls:", "Removed controls:", id);
    let removed = |id| includes("Removed controls:", "Selected enhancements:", id);
    let enhancement = |id| {
        includes(
            "Selected enhancements:",
            "Unresolved selected controls:",
            id,
        )
    };

    assert!(selected("PE-12"), "{level}: select PE-12");
    assert_eq!(selected("PE-17"), level != "low", "{level}: select PE-17");
    assert_eq!(selected("PE-18"), level == "high", "{level}: select PE-18");
    assert_eq!(selected("PE-22"), level != "low", "{level}: select PE-22");
    assert_eq!(added("PE-22"), level != "low", "{level}: add PE-22");
    assert!(!selected("SC-10"), "{level}: exclude SC-10");
    assert_eq!(removed("SC-10"), level != "low", "{level}: remove SC-10");
    assert!(added("AU-4(1)"), "{level}: add AU-4(1)");
    assert!(
        enhancement("AU-4(1)"),
        "{level}: select AU-4(1) enhancement"
    );
    assert!(
        !selected("PM-1"),
        "{level}: PM-1 is outside the system baseline"
    );
    assert!(includes(
        "Organization-scope controls (client evidence):",
        "Clauses not in this package",
        "PM-1"
    ));
}

fn assert_evidence_routing(index: &str, level: &str) {
    for (section, title, documents) in [
        (
            "cm",
            "Configuration management",
            &["DOS-SEC", "DOS-SOUP", "DOS-REL"][..],
        ),
        (
            "sa",
            "System and services acquisition",
            &["DOS-SEC", "DOS-SRS", "DOS-TM", "DOS-VR", "DOS-REL"],
        ),
        (
            "si",
            "System and information integrity",
            &["DOS-VR", "DOS-ANOM", "DOS-VMP"],
        ),
        (
            "sr",
            "Supply chain risk management",
            &["DOS-SOUP", "DOS-REL"],
        ),
    ] {
        let expected = format!("{section} {title} applies ");
        let row = index
            .lines()
            .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
            .find(|line| line.starts_with(&expected))
            .unwrap_or_else(|| panic!("{level}: DOCX missing applicability row for {section}"));
        for document in documents {
            assert!(
                row.contains(document),
                "{level}: {section} missing {document}"
            );
        }
    }
    for section in ["pe", "pm"] {
        assert!(
            index.contains(&format!("client_item_unconfirmed {section}: control-implementation is provided by the client")),
            "{level}: report missing {section} client gap"
        );
    }
}

#[trace("FR-042-AC-1", "FR-042-AC-5")]
#[test]
fn the_shipped_ot_profile_exports_applicability_and_gaps_for_each_baseline() {
    let work = scratch("ot-export");
    let dossier = absolute_env("DOSSIER");
    let modules = install_modules(&work);
    let home = work.join("ix-home");
    let bin = absolute_env("OT_EXPORT_BIN_DIR");
    let inherited_path = env::var_os("PATH").unwrap_or_default();
    let export_path =
        env::join_paths(std::iter::once(bin.clone()).chain(env::split_paths(&inherited_path)))
            .expect("build export tool search path");

    for level in ["low", "moderate", "high"] {
        let repo = work.join(level);
        prepare_package(&dossier, &home, &repo, level, &modules);
        run(
            submission(&dossier, &home, &repo, &modules, "export")
                .env("PATH", &export_path)
                .args(["--to", "docx", "--output", "ot.docx", "--quire"])
                .arg(quire()),
            1,
        );
        let docx = run(
            Command::new(bin.join("pandoc")).current_dir(&repo).args([
                "ot.docx",
                "-t",
                "plain",
                "--wrap=none",
            ]),
            0,
        );
        let index = String::from_utf8(docx.stdout).expect("DOCX text");
        assert_overlay(&index, level);
        assert_evidence_routing(&index, level);
    }
    fs::remove_dir_all(work).expect("remove acceptance scratch directory");
}
