//! Exercise the shipped OT profile through the package consumer and the DOCX exporter.

mod support;

use std::fs;
use std::process::Command;

use ix_trace_rs::trace;
use support::consumer::{Workspace, pandoc, succeed};
use support::scratch;

const PROFILE: &str = "nist-sp800-82r3-ot";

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
        let gap = format!(
            "client_item_unconfirmed {section}: control-implementation is not confirmed: no client confirmation was recorded"
        );
        assert!(
            index.contains(&gap),
            "{level}: report missing {section} client gap"
        );
    }
}

#[trace("FR-042-AC-1", "FR-042-AC-5")]
#[test]
#[ignore = "needs PACKAGE_CONSUMER; run `make consumer-acceptance`"]
fn the_shipped_ot_profile_exports_applicability_and_gaps_for_each_baseline() {
    for level in ["low", "moderate", "high"] {
        let work = scratch(&format!("ot-export-{level}"));
        let workspace = Workspace::new(&work, |repository| {
            fs::create_dir(repository.join("spec")).expect("scope");
            fs::write(repository.join("spec/README.md"), "# Fictional plant\n")
                .expect("write the scope");
        });
        let (evaluation, applicability) = workspace.evaluate(&format!(
            "profile: {PROFILE}\ncontext:\n  baseline: {level}\n"
        ));
        assert_eq!(evaluation["profile"], PROFILE);
        assert_eq!(evaluation["otOverlay"]["level"], level);

        workspace.generate(PROFILE, &applicability);
        workspace.export(PROFILE, &applicability);
        let docx = succeed(
            Command::new(pandoc())
                .arg(workspace.repository.join("package.docx"))
                .args(["-t", "plain", "--wrap=none"]),
        );
        let index = String::from_utf8(docx.stdout).expect("DOCX text");
        assert_overlay(&index, level);
        assert_evidence_routing(&index, level);
        fs::remove_dir_all(work).expect("remove acceptance scratch directory");
    }
}
