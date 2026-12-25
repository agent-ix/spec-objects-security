//! FR-074 and FR-075: the records of categorisation, zones, responsibilities,
//! patches and vulnerability assessment.

mod support;

use std::fs;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{copy_tree, corpus_findings, extract_semantic, fixtures, scratch, validate};

const K: &str = "ix://example-org/security-kb/";

fn record(document: &str) -> Value {
    let extracted = extract_semantic(&fixtures().join("valid"), document);
    assert_eq!(extracted["diagnostics"], json!([]), "{extracted}");
    extracted["record"].clone()
}

fn skeleton_record(kind: &str) -> Value {
    record(&format!("security/spec/{kind}.md"))
}

#[test]
#[trace("FR-074-AC-1")]
fn a_categorisation_and_zone_records_extract_as_authored() {
    let asset = format!("{K}ASSET-001");
    assert_eq!(
        skeleton_record("asset_categorisation"),
        json!({
            "id": "CAT-001",
            "title": "Example site categorisation",
            "type": "asset_categorisation",
            "asset": asset,
            "determination": "in_scope",
            "impact_rating": "low",
            "scheme": "Example reliability scheme",
            "criteria": ["Generation below the medium threshold of the scheme."],
            "decided_on": "2026-03-02",
            "decided_by": "A. Person",
        })
    );
    assert_eq!(skeleton_record("security_zone")["target_level"], "level_2");
    assert_eq!(skeleton_record("security_zone")["assets"], json!([asset]));
    let conduit = skeleton_record("security_conduit");
    assert_eq!(conduit["target_level"], "unknown");
    assert_eq!(conduit["zones"], json!([format!("{K}ZONE-001")]));
    let responsibility = skeleton_record("security_responsibility");
    assert_eq!(responsibility["party_role"], "product_supplier");
    assert_eq!(
        responsibility["duties"],
        json!(["Publish advisories for the delivered firmware."])
    );
}

#[test]
#[trace("FR-075-AC-1")]
fn patch_and_assessment_records_extract_as_authored() {
    assert_eq!(
        skeleton_record("patch_source")["provider"],
        "Example Turbine Works Ltd"
    );
    let evaluation = skeleton_record("patch_evaluation");
    assert_eq!(evaluation["evaluated_on"], "2026-03-05");
    assert_eq!(evaluation["found"], json!(["ADV-001"]));
    assert_eq!(
        skeleton_record("patch_decision"),
        json!({
            "id": "PDEC-001",
            "title": "Example decision on ADV-001",
            "type": "patch_decision",
            "patch": "ADV-001",
            "unit": format!("{K}ASSET-001"),
            "applicability": "applicable",
            "action": "mitigate",
            "evaluation": format!("{K}PEVAL-001"),
            "decided_by": "A. Person",
            "decided_on": "2026-03-06",
            "responsible": "B. Person",
            "due_on": "2026-04-10",
            "plan": "Restrict remote access until the corrected firmware is installed.",
            "plan_dated_on": "2026-03-06",
            "inventory_as_of": "2026-03-01",
        })
    );
    let assessment = skeleton_record("vulnerability_assessment");
    assert_eq!(
        assessment["actions"],
        json!([{
            "action": "Install the corrected firmware.",
            "responsible": "B. Person",
            "due_on": "2026-04-10",
        }])
    );
    assert_eq!(assessment["inventory_as_of"], "2026-03-01");
}

/// One document and, when it is refused, the key its diagnostic must name.
struct Case {
    kind: &'static str,
    frontmatter: String,
    refused: Option<&'static str>,
}

fn case(kind: &'static str, frontmatter: impl Into<String>, refused: Option<&'static str>) -> Case {
    Case {
        kind,
        frontmatter: frontmatter.into(),
        refused,
    }
}

/// Validates every case in one corpus, and returns the records of the accepted.
fn check(name: &str, cases: &[Case]) -> Vec<Value> {
    let corpus = scratch(name);
    copy_tree(&fixtures().join("valid"), &corpus);
    let dir = corpus.join("security/spec/cases");
    fs::create_dir_all(&dir).expect("create the case directory");
    for (number, case) in cases.iter().enumerate() {
        let id = format!("CASE-{number:02}");
        let document = format!(
            "---\nid: {id}\ntitle: \"{id}\"\ntype: {}\n{}---\n# [{id}] {id}\n",
            case.kind, case.frontmatter
        );
        fs::write(dir.join(format!("{id}.md")), document).expect("write a case");
    }
    let outcome = validate(&corpus);
    let findings = corpus_findings(&outcome.lines, &corpus);
    let mut accepted = Vec::new();
    for (number, case) in cases.iter().enumerate() {
        let file = format!("CASE-{number:02}.md");
        let own: Vec<&String> = findings.iter().filter(|l| l.contains(&file)).collect();
        let shown = format!("{} {}", case.kind, case.frontmatter);
        match case.refused {
            None => {
                assert!(own.is_empty(), "{shown}: {own:?}");
                let extracted = extract_semantic(&corpus, &format!("security/spec/cases/{file}"));
                accepted.push(extracted["record"].clone());
            }
            Some(key) => assert!(own.iter().any(|l| l.contains(key)), "{shown}: {own:?}"),
        }
    }
    fs::remove_dir_all(corpus).expect("remove the scratch corpus");
    accepted
}

fn keys(record: &Value) -> Vec<&str> {
    let mut keys: Vec<&str> = record
        .as_object()
        .expect("a record")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    keys
}

#[test]
#[trace("FR-074-AC-2", "FR-074-AC-3", "FR-074-AC-4")]
fn categorisation_and_zone_records_refuse_what_they_do_not_admit() {
    let asset = format!("asset: {K}ASSET-001\n");
    let rated = |determination: &str, rating: &str| {
        format!("{asset}determination: {determination}\nimpact_rating: {rating}\n")
    };
    let party = "party: Example Ltd\n";
    let cases = [
        case("asset_categorisation", rated("unknown", "unknown"), None),
        case("asset_categorisation", rated("out_of_scope", "none"), None),
        case("security_zone", "target_level: unknown\n", None),
        case("security_conduit", "target_level: level_4\n", None),
        case(
            "security_responsibility",
            format!("{party}party_role: unknown\n"),
            None,
        ),
        case(
            "asset_categorisation",
            format!("{asset}determination: in_scope\n"),
            Some("impact_rating"),
        ),
        case(
            "asset_categorisation",
            rated("out_of_scope", "low"),
            Some("impact_rating"),
        ),
        case(
            "asset_categorisation",
            rated("unknown", "high"),
            Some("impact_rating"),
        ),
        case(
            "asset_categorisation",
            rated("maybe", "low"),
            Some("determination"),
        ),
        case(
            "asset_categorisation",
            format!("{}decided_on: \"2026-02-30\"\n", rated("in_scope", "low")),
            Some("decided_on"),
        ),
        case(
            "asset_categorisation",
            format!("{}decided_by: \" \"\n", rated("in_scope", "low")),
            Some("decided_by"),
        ),
        case(
            "asset_categorisation",
            "asset: ASSET-001\ndetermination: in_scope\nimpact_rating: low\n",
            Some("asset"),
        ),
        case("security_zone", "", Some("target_level")),
        case(
            "security_zone",
            "target_level: level_5\n",
            Some("target_level"),
        ),
        case(
            "security_zone",
            "target_level: level_1\nassets: []\n",
            Some("assets"),
        ),
        case(
            "security_zone",
            "target_level: level_1\nrating: low\n",
            Some("rating"),
        ),
        case(
            "security_conduit",
            "target_level: level_1\nzones: []\n",
            Some("zones"),
        ),
        case("security_responsibility", party, Some("party_role")),
        case(
            "security_responsibility",
            format!("{party}party_role: integrator\n"),
            Some("party_role"),
        ),
    ];
    let accepted = check("zone-records", &cases);
    assert_eq!(
        keys(&accepted[0]),
        [
            "asset",
            "determination",
            "id",
            "impact_rating",
            "title",
            "type"
        ]
    );
    assert_eq!(keys(&accepted[3]), ["id", "target_level", "title", "type"]);
    assert_eq!(keys(&accepted[2]), ["id", "target_level", "title", "type"]);
    assert_eq!(
        keys(&accepted[4]),
        ["id", "party", "party_role", "title", "type"]
    );
}

/// The required keys of an evaluation, without its result.
fn evaluated() -> String {
    format!("source: {K}PSRC-001\nevaluated_on: \"2026-03-05\"\nevaluated_by: A. Person\n")
}

/// The required keys of an assessment, without its result.
fn assessed() -> String {
    format!(
        "assessed_on: \"2026-03-10\"\nassessed_by: A. Person\nmethod: Review.\nassets:\n  - {K}ASSET-001\n"
    )
}

#[test]
#[trace("FR-075-AC-2", "FR-075-AC-4")]
fn a_bare_patch_or_assessment_record_is_refused() {
    let cases = [
        case("patch_source", "", Some("provider")),
        case("patch_source", "provider: Maker\n", Some("assets")),
        case("patch_evaluation", "", Some("source")),
        case("patch_evaluation", evaluated(), Some("anyOf")),
        case("vulnerability_assessment", "", Some("assessed_on")),
        case("vulnerability_assessment", assessed(), Some("anyOf")),
    ];
    check("bare-patch-records", &cases);
}

#[test]
#[trace("FR-075-AC-2", "FR-075-AC-3", "FR-075-AC-4", "FR-075-AC-5")]
fn patch_and_assessment_records_refuse_what_contradicts_itself() {
    let decision = |rest: &str| format!("patch: ADV-001\nunit: {K}ASSET-001\n{rest}");
    let applicable = |rest: &str| decision(&format!("applicability: applicable\n{rest}"));
    let vulnerability = format!("vulnerabilities:\n  - {K}VULN-001\n");
    let source = |rest: &str| format!("provider: Maker\nassets:\n  - {K}ASSET-001\n{rest}");
    let evaluation = |rest: &str| format!("{}{rest}", evaluated());
    let assessment = |rest: &str| format!("{}{rest}", assessed());
    let cases = [
        case("patch_source", source(""), None),
        case(
            "patch_evaluation",
            evaluation("nothing_found: true\n"),
            None,
        ),
        case("patch_decision", decision("applicability: unknown\n"), None),
        case(
            "patch_decision",
            decision("applicability: not_applicable\nrationale: Not fitted.\n"),
            None,
        ),
        case("patch_decision", applicable("action: undecided\n"), None),
        case(
            "patch_decision",
            applicable("action: install\ncompleted_on: \"2026-04-01\"\n"),
            None,
        ),
        case(
            "vulnerability_assessment",
            assessment("no_findings: true\n"),
            None,
        ),
        case(
            "patch_evaluation",
            evaluation("found:\n  - ADV-001\n"),
            None,
        ),
        case(
            "vulnerability_assessment",
            assessment("findings:\n  - One.\n"),
            None,
        ),
        case(
            "patch_decision",
            decision("applicability: unknown\nresponsible: A. Person\ndue_on: \"2026-04-01\"\n"),
            None,
        ),
        case(
            "patch_decision",
            decision("applicability: maybe\n"),
            Some("applicability"),
        ),
        case(
            "patch_decision",
            applicable("action: ignore\n"),
            Some("action"),
        ),
        case(
            "patch_decision",
            "patch: ADV-001\nunit: ASSET-001\napplicability: unknown\n",
            Some("unit"),
        ),
        case(
            "patch_decision",
            decision("applicability: unknown\nseverity: high\n"),
            Some("severity"),
        ),
        case(
            "patch_decision",
            decision("applicability: unknown\ndecided_on: \"2026-02-30\"\n"),
            Some("decided_on"),
        ),
        case(
            "vulnerability_assessment",
            assessment("no_findings: true\nactions:\n  - action: Patch.\n    priority: high\n"),
            Some("actions"),
        ),
        case(
            "patch_source",
            source("object: patch_decision\n"),
            Some("object"),
        ),
        case(
            "patch_decision",
            format!("unit: {K}ASSET-001\napplicability: unknown\n"),
            Some("patch"),
        ),
        case("patch_decision", applicable(""), Some("action")),
        case(
            "patch_decision",
            decision("applicability: not_applicable\naction: install\n"),
            Some("action"),
        ),
        case(
            "patch_decision",
            decision("applicability: not_applicable\ndue_on: \"2026-04-01\"\n"),
            Some("due_on"),
        ),
        case(
            "patch_decision",
            decision("applicability: unknown\nplan: Look.\n"),
            Some("plan"),
        ),
        case(
            "patch_decision",
            applicable("action: undecided\ncompleted_on: \"2026-04-01\"\n"),
            Some("completed_on"),
        ),
        case(
            "patch_decision",
            applicable("action: install\ncompleted_by: A. Person\n"),
            Some("completed_on"),
        ),
        case(
            "patch_decision",
            applicable("action: mitigate\nplan_dated_on: \"2026-04-01\"\n"),
            Some("plan"),
        ),
        case(
            "patch_evaluation",
            evaluation("nothing_found: true\n").replace("2026-03-05", "03/05/2026"),
            Some("evaluated_on"),
        ),
        case("patch_evaluation", evaluation("found: []\n"), Some("found")),
        case(
            "patch_evaluation",
            evaluation("found:\n  - ADV-001\nnothing_found: true\n"),
            Some("nothing_found"),
        ),
        case(
            "patch_source",
            source("").replace("Maker", "\" \""),
            Some("provider"),
        ),
        case(
            "vulnerability_assessment",
            assessment("no_findings: true\nfindings:\n  - One.\n"),
            Some("no_findings"),
        ),
        case(
            "vulnerability_assessment",
            assessment(&format!("no_findings: true\n{vulnerability}")),
            Some("no_findings"),
        ),
        case(
            "vulnerability_assessment",
            assessment("no_findings: true\nactions:\n  - responsible: A. Person\n"),
            Some("actions"),
        ),
    ];
    let accepted = check("patch-records", &cases);
    assert_eq!(
        keys(&accepted[0]),
        ["assets", "id", "provider", "title", "type"]
    );
    assert_eq!(
        keys(&accepted[2]),
        ["applicability", "id", "patch", "title", "type", "unit"]
    );
}
