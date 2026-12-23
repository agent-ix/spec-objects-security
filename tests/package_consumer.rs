//! The package consumer over small repositories: which clauses bind, what the
//! submission package says is missing, and which duties a class policy leaves
//! open.

mod support;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use ix_trace_rs::trace;
use serde_json::Value;
use support::consumer::{
    Workspace, check_version, client_gaps, document, docx_row, exits, gaps, incomplete, index_row,
    outcomes,
};
use support::{docx, fixtures, scratch};

/// One requirement with a criterion that asks for a test, and no test.
fn untested_requirement(repository: &Path) {
    fs::create_dir(repository.join("spec")).expect("create the scope");
    copy_fixture("requirements/FR-001.md", repository);
}

fn copy_fixture(name: &str, repository: &Path) {
    let source = fixtures().join("valid/security/spec").join(name);
    let target = repository
        .join("spec")
        .join(source.file_name().expect("fixture name"));
    fs::copy(&source, target).unwrap_or_else(|error| panic!("{}: {error}", source.display()));
}

/// A repository that adds one clause set to the baseline of a web application,
/// with its submission package and the DOCX of it.
struct Package {
    report: Value,
    index: String,
    docx: Value,
}

/// Makes the package of `profile`. All `count` clauses of the added set bind.
fn package(name: &str, profile: &str, key: [&str; 3], count: usize) -> Package {
    let work = scratch(name);
    let workspace = Workspace::new(&work, untested_requirement);
    let [authority, id, version] = key;
    let (evaluation, applicability) = workspace.evaluate(&format!(
        "profile: web-app-baseline\nadd:\n  - authority: {authority}\n    id: {id}\n    version: \"{version}\"\n"
    ));
    let clauses = outcomes(&evaluation, key);
    assert_eq!(clauses.len(), count, "{clauses:?}");
    assert!(
        clauses.iter().all(|(_, outcome)| *outcome == "binding"),
        "{clauses:?}"
    );
    let (report, index) = workspace.generate(profile, &applicability);
    let docx = workspace.export(profile, &applicability);
    fs::remove_dir_all(work).expect("remove the scratch repository");
    Package {
        report,
        index,
        docx,
    }
}

impl Package {
    fn index_document(&self) -> &Value {
        document(&self.report, "DOS-PKG")
    }

    /// The section applies, and the JSON report, the index and the DOCX give
    /// the same positive number of gaps in the verification report.
    fn assert_verification_gap(&self, section: &str, title: &str) {
        let count = gaps(document(&self.report, "DOS-VR")).len();
        assert!(count > 0, "{}", self.report);
        let state = format!("DOS-VR incomplete ({count} gap");
        assert!(
            incomplete(self.index_document(), section).contains(&"DOS-VR"),
            "{}",
            self.report
        );
        let index = index_row(&self.index, section);
        let docx = docx_row(&self.docx, section);
        for row in [index, docx.iter().map(String::as_str).collect()] {
            assert_eq!(row[1], title);
            assert_eq!(row[2], "applies");
            assert!(row[4].contains(&state), "no {state:?} in {row:?}");
        }
    }

    /// The JSON report and the DOCX name `gap` once each.
    fn assert_client_gap(&self, gap: (&str, &str)) {
        let reported = client_gaps(self.index_document());
        assert_eq!(
            reported.iter().filter(|found| **found == gap).count(),
            1,
            "{gap:?} in {reported:?}"
        );
        let (section, item) = gap;
        assert!(
            docx::client_gaps(&self.docx).contains(&(section.to_owned(), item.to_owned())),
            "{gap:?} is not in the DOCX"
        );
    }
}

#[trace("FR-034-AC-4")]
#[test]
#[ignore = "needs PACKAGE_CONSUMER; run `make consumer-acceptance`"]
fn a_csf_package_shows_the_missing_verification_evidence() {
    let package = package("csf-package", "nist-csf-2.0", ["nist", "csf", "2.0"], 106);
    package.assert_verification_gap("ID.IM-testing", "Improvements from security tests");
}

#[trace("FR-036-AC-4", "FR-036-AC-6")]
#[test]
#[ignore = "needs PACKAGE_CONSUMER; run `make consumer-acceptance`"]
fn an_ssdf_package_shows_the_missing_verification_and_release_evidence() {
    let package = package("ssdf-package", "nist-ssdf-1.1", ["nist", "ssdf", "1.1"], 42);
    package.assert_verification_gap("PW.7-PW.8", "Code review, analysis and testing");
    let documents = docx::document_ids(&docx_row(&package.docx, "PW.7-PW.8")[4]);
    assert_eq!(
        documents,
        BTreeSet::from(["DOS-ANOM".to_owned(), "DOS-VR".to_owned()])
    );
    package.assert_client_gap(("PS.2-PS.3", "release-sbom"));
    package.assert_client_gap(("PS.2-PS.3", "component-provenance"));
}

#[trace("FR-038-AC-5")]
#[test]
#[ignore = "needs PACKAGE_CONSUMER; run `make consumer-acceptance`"]
fn a_cisa_package_shows_the_missing_provenance_and_signature() {
    let package = package(
        "cisa-package",
        "cisa-ssd-attestation-1.0",
        ["cisa", "ssd-attestation", "1.0"],
        12,
    );
    package.assert_client_gap(("provenance", "component-provenance"));
    package.assert_client_gap(("signature", "signed-attestation"));
}

const CLASS_POLICY: &str = "\
class_field: software_safety_class
classes:
  class-2:
    rationale: Synthetic development plan
    obligations:
      - id: component-requirements
        kind: soup-requirements
        relation: fr-has-soup-requirements
";

/// Gives a requirement document a software safety class.
fn assign_class(path: &Path) {
    let text = fs::read_to_string(path).expect("read the requirement");
    let classed = text.replacen(
        "type: FR\n",
        "type: FR\nsoftware_safety_class: class-2\nsoftware_safety_class_assigned_by: Ada Example\nsoftware_safety_class_rationale: Synthetic rationale.\n",
        1,
    );
    assert_ne!(classed, text);
    fs::write(path, classed).expect("write the requirement");
}

#[trace("FR-030-AC-8")]
#[test]
#[ignore = "needs PACKAGE_CONSUMER; run `make consumer-acceptance`"]
fn class_obligations_follow_the_component_requirements_relation() {
    let work = scratch("class-obligations");
    let workspace = Workspace::new(&work, |repository| {
        untested_requirement(repository);
        // The component serves FR-001 only.
        copy_fixture("soup_record.md", repository);
        let served = repository.join("spec/FR-001.md");
        assign_class(&served);
        let text = fs::read_to_string(served).expect("read the requirement");
        fs::write(
            repository.join("spec/FR-009.md"),
            text.replace("FR-001", "FR-009"),
        )
        .expect("write a requirement that no component serves");
        fs::write(repository.join("class-policy.yaml"), CLASS_POLICY).expect("write the policy");
    });
    let status = |requirement: &str| {
        let output = exits(
            workspace
                .consumer()
                .args(["class", "obligations", ".", "--class-policy"])
                .args(["class-policy.yaml", "--format", "json"])
                .args(&workspace.modules),
            0,
        );
        let report: Value = serde_json::from_slice(&output.stdout).expect("obligations JSON");
        row_status(&report, requirement)
    };

    assert_eq!(status("FR-001"), "unmet");
    assert_eq!(status("FR-009"), "not-available");

    copy_fixture("requirements/FR-002.md", &workspace.repository);
    assert_eq!(status("FR-001"), "met");
    assert_eq!(status("FR-009"), "not-available");
    fs::remove_dir_all(work).expect("remove the scratch repository");
}

/// The status of the only activity of `requirement`.
fn row_status(report: &Value, requirement: &str) -> String {
    let row = report["requirements"]
        .as_array()
        .and_then(|rows| {
            rows.iter().find(|row| {
                row["requirement"]
                    .as_str()
                    .is_some_and(|document| document.ends_with(&format!("{requirement}.md")))
            })
        })
        .unwrap_or_else(|| panic!("no row for {requirement} in {report}"));
    let activities = row["activities"].as_array().expect("activities");
    assert_eq!(activities.len(), 1, "{row}");
    assert_eq!(activities[0]["id"], "component-requirements");
    activities[0]["status"]
        .as_str()
        .expect("activity status")
        .to_owned()
}

#[trace("FR-070-AC-3")]
#[test]
fn only_a_package_consumer_from_0_2_0_on_is_accepted() {
    for version in [
        "consumer 0.2.0",
        "consumer 0.2.0-41-gabcdef0",
        "0.2.1",
        "v0.10.0",
        "1.0.0",
    ] {
        assert_eq!(check_version(version), Ok(()), "{version}");
    }
    for version in ["consumer 0.1.9", "0.1.10-3-gabcdef0", "consumer", ""] {
        let message = check_version(version).expect_err(version);
        assert!(message.contains("PACKAGE_CONSUMER"), "{message}");
        assert!(message.contains(version), "{message}");
    }
}
