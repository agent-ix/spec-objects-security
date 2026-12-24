//! The software an asset runs, followed from a vulnerability of one version
//! (FR-076).

mod support;

use std::collections::BTreeSet;
use std::fs;

use ix_trace_rs::trace;
use support::{copy_tree, corpus_findings, extract_semantic, fixtures, scratch, validate};

#[trace("FR-076-AC-1", "FR-076-AC-2", "FR-076-AC-4")]
#[test]
fn a_vulnerability_reaches_the_assets_that_run_the_version_it_affects() {
    let corpus = scratch("asset-software");
    copy_tree(&fixtures().join("valid"), &corpus);
    copy_tree(&fixtures().join("asset_software"), &corpus);

    let outcome = validate(&corpus);
    assert!(outcome.success, "{:?}", outcome.lines);
    assert_eq!(corpus_findings(&outcome.lines, &corpus), [""; 0]);

    let targets = |document: &str, verb: &str| -> Vec<String> {
        let path = format!("security/spec/fleet/{document}.md");
        extract_semantic(&corpus, &path)["edges"]
            .as_array()
            .expect("edges")
            .iter()
            .filter(|edge| edge["type"] == verb)
            .map(|edge| edge["target"].as_str().expect("target").to_owned())
            .collect()
    };
    let affected: BTreeSet<String> = targets("VULN-021", "affects").into_iter().collect();
    let exposed: Vec<_> = ["ASSET-011", "ASSET-012", "ASSET-013", "ASSET-014"]
        .into_iter()
        .filter(|asset| {
            targets(asset, "runs")
                .iter()
                .any(|software| affected.contains(software))
        })
        .collect();
    assert_eq!(exposed, ["ASSET-011", "ASSET-012"]);
    fs::remove_dir_all(corpus).expect("remove the scratch corpus");
}
