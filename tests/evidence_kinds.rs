//! FR-081: the evidence that the records of this module show.

use std::fs;
use std::path::PathBuf;

use ix_trace_rs::trace;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

const DPIA: &str = r"  provides:
    impact-assessment:
      processing: {link: assesses}
      risks: risks
      measures: measures
      officer_advice: dpo_advice
      sign_off: sign_off
";

const TYPES: [(&str, &str); 1] = [("dpia", DPIA)];

/// The manifest lines of one type.
fn entry(name: &str) -> String {
    let manifest = fs::read_to_string(root().join("spec_objects_security/manifest.yaml")).unwrap();
    let mut lines = manifest
        .lines()
        .skip_while(|line| line.trim_start() != format!("- name: {name}"));
    let first = lines.next().expect("the type");
    let indent = first.len() - first.trim_start().len();
    let rest = lines
        .take_while(|line| line.trim().is_empty() || line.len() - line.trim_start().len() > indent);
    rest.map(|line| format!("{line}\n")).collect()
}

#[trace("FR-081-AC-1")]
#[test]
fn the_types_say_where_their_records_hold_each_fact() {
    let manifest = fs::read_to_string(root().join("spec_objects_security/manifest.yaml")).unwrap();
    for (name, provides) in TYPES {
        assert!(entry(name).contains(provides), "{name}");
    }
    let declared = manifest.lines().filter(|line| line.trim() == "provides:");
    assert_eq!(declared.count(), TYPES.len());
}

#[trace("FR-081-AC-2")]
#[test]
fn each_place_is_a_field_or_a_link_of_the_type() {
    for (name, provides) in TYPES {
        let entry = entry(name);
        let declares = |section: &str, key: &str| {
            let from = entry.find(&format!(" {section}:\n")).expect("the section");
            entry[from..]
                .lines()
                .any(|line| line.trim_start().starts_with(&format!("{key}:")))
        };
        for line in provides.lines().skip(2) {
            let (_, place) = line.split_once(": ").expect("a fact and its place");
            let word = |after: &str| {
                let rest = place.split_once(after).map(|(_, rest)| rest)?;
                rest.split([',', '}']).next()
            };
            let (section, key) = match (word("link: "), word("field: ")) {
                (Some(link), _) => ("allowed_links", link),
                (None, field) => ("match", field.unwrap_or(place)),
            };
            assert!(declares(section, key), "{name}: {line}");
        }
    }
}
