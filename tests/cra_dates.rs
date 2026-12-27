//! From when the clauses of the CRA pack apply (FR-068).

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use ix_trace_rs::trace;
use saphyr::{LoadableYamlNode, Yaml};
use serde_json::{Value, json};
use support::{quire, root, scratch};

const CLAUSES: &str = "spec_objects_security/clauses/eu-cra-2024-2847.json";
const SUBMISSION: &str = "spec_objects_security/submissions/eu-cra-2024-2847.yaml";

/// The date Article 14 applies from, Article 71(2), second subparagraph.
const REPORTING: (&str, &str, &str) = (
    "2026-09-11",
    "11 September 2026",
    "Article 71(2), second subparagraph",
);
/// The date everything else applies from, Article 71(2), first subparagraph.
const GENERAL: (&str, &str, &str) = (
    "2027-12-11",
    "11 December 2027",
    "Article 71(2), first subparagraph",
);

const EXCEPTIONS: [(&str, &str); 2] = [
    (
        "Article 69(2)",
        "A product with digital elements that was placed on the market before 11 December 2027 is subject to the requirements of the Regulation only if, from that date, it is subject to a substantial modification.",
    ),
    (
        "Article 69(3)",
        "By way of derogation from Article 69(2), Article 14 applies to all products with digital elements in the scope of the Regulation that were placed on the market before 11 December 2027.",
    ),
];

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn set() -> Value {
    serde_json::from_str(&read(CLAUSES)).expect("CRA clause set")
}

fn clause_ids(set: &Value) -> Vec<&str> {
    set["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .map(|clause| clause["id"].as_str().expect("clause id"))
        .collect()
}

fn is_reporting(id: &str) -> bool {
    id.starts_with("Art14(")
}

/// What `source.applicationDates` must say for this set.
fn expected_dates(set: &Value) -> Value {
    let (reporting, general): (Vec<_>, Vec<_>) =
        clause_ids(set).into_iter().partition(|id| is_reporting(id));
    assert_eq!(reporting.len(), 12, "Article 14(1) to (8)");
    json!([
        {"date": REPORTING.0, "source": REPORTING.2, "clauses": reporting},
        {"date": GENERAL.0, "source": GENERAL.2, "clauses": general},
    ])
}

fn check_dates(set: &Value) -> Result<(), String> {
    let actual = &set["source"]["applicationDates"];
    let expected = expected_dates(set);
    if actual == &expected {
        Ok(())
    } else {
        Err(format!("applicationDates: {actual}, expected {expected}"))
    }
}

fn check_exceptions(set: &Value) -> Result<(), String> {
    let actual = &set["source"]["applicationExceptions"];
    let expected: Vec<Value> = EXCEPTIONS
        .iter()
        .map(|(source, text)| json!({"source": source, "text": text}))
        .collect();
    if actual == &Value::Array(expected) {
        Ok(())
    } else {
        Err(format!("applicationExceptions: {actual}"))
    }
}

#[trace("FR-068-AC-1")]
#[test]
fn the_cra_set_holds_the_date_of_every_clause() {
    let set = set();
    assert_eq!(check_dates(&set), Ok(()));
    let dated: Vec<&str> = set["source"]["applicationDates"]
        .as_array()
        .expect("applicationDates")
        .iter()
        .flat_map(|record| record["clauses"].as_array().expect("clauses"))
        .map(|id| id.as_str().expect("id"))
        .collect();
    let all: BTreeSet<&str> = clause_ids(&set).into_iter().collect();
    assert_eq!(dated.len(), all.len(), "a clause has one date only");
    assert_eq!(dated.into_iter().collect::<BTreeSet<_>>(), all);

    for index in 0..2 {
        for (member, value) in [
            ("date", json!("2028-12-11")),
            ("source", json!("")),
            ("clauses", json!([])),
        ] {
            let mut changed = set.clone();
            changed["source"]["applicationDates"][index][member] = value;
            assert!(check_dates(&changed).is_err(), "changed {member} {index}");
        }
        let mut removed = set.clone();
        removed["source"]["applicationDates"]
            .as_array_mut()
            .expect("applicationDates")
            .remove(index);
        assert!(check_dates(&removed).is_err(), "removed record {index}");
    }
}

fn outcomes(module: &Path) -> Value {
    let output = Command::new(quire())
        .args(["clauses", "evaluate", "--module"])
        .arg(module)
        .args(["--authority", "eu", "--set", "cra-2024-2847"])
        .args(["--version", "2024-11-20-data2"])
        .args(["--context", "cra-product-class=ordinary", "--json"])
        .output()
        .expect("evaluate CRA clauses");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice::<Value>(&output.stdout).expect("binding report")["clauses"].clone()
}

/// A module that holds only this clause set.
fn clause_module(name: &str, set: &Value) -> std::path::PathBuf {
    let dir = scratch(name);
    fs::create_dir_all(dir.join("clauses")).expect("clauses dir");
    fs::write(dir.join("clauses/cra.json"), set.to_string()).expect("clause set");
    fs::write(
        dir.join("manifest.yaml"),
        "manifest_version: 1.0.0\nname: staged-clause-sets\nversion: 0.0.1\nclause_sets:\n- clauses/cra.json\n",
    )
    .expect("manifest");
    dir
}

#[trace("FR-068-AC-2")]
#[test]
fn the_cra_set_holds_the_article_69_transition_and_dates_do_not_decide_applicability() {
    let set = set();
    assert_eq!(check_exceptions(&set), Ok(()));
    for index in 0..2 {
        for member in ["source", "text"] {
            let mut changed = set.clone();
            changed["source"]["applicationExceptions"][index][member] = json!("changed");
            assert!(check_exceptions(&changed).is_err(), "{member} {index}");
        }
    }

    let dimensions: Vec<_> = set["classificationDimensions"]
        .as_object()
        .expect("dimensions")
        .keys()
        .collect();
    assert_eq!(dimensions, ["cra-product-class"]);
    for clause in set["clauses"].as_array().expect("clauses") {
        let expression = clause["applicability"].to_string();
        assert!(!expression.contains("2027") && !expression.contains("2026"));
    }

    let mut undated = set.clone();
    let source = undated["source"].as_object_mut().expect("source");
    source.remove("applicationDates");
    source.remove("applicationExceptions");
    let dated = clause_module("cra-dated", &set);
    let undated = clause_module("cra-undated", &undated);
    assert_eq!(outcomes(&dated), outcomes(&undated));
    let _ = fs::remove_dir_all(dated);
    let _ = fs::remove_dir_all(undated);
}

/// Each section title of the profile must end with the date of its clauses.
fn check_titles(profile: &str, set: &Value) -> Result<(), String> {
    let date_of: BTreeMap<&str, &str> = set["source"]["applicationDates"]
        .as_array()
        .ok_or("applicationDates missing")?
        .iter()
        .flat_map(|record| {
            let date = record["date"].as_str().unwrap_or_default();
            record["clauses"]
                .as_array()
                .into_iter()
                .flatten()
                .map(move |id| (id.as_str().unwrap_or_default(), date))
        })
        .collect();
    let documents = Yaml::load_from_str(profile).map_err(|error| error.to_string())?;
    for section in documents[0]["sections"].as_sequence().ok_or("sections")? {
        let title = section["title"].as_str().ok_or("title")?;
        let mut dates = BTreeSet::new();
        for reference in section["clauses"].as_sequence().ok_or("clauses")? {
            for id in reference["ids"].as_sequence().ok_or("ids")? {
                let id = id.as_str().ok_or("id")?;
                dates.insert(*date_of.get(id).ok_or_else(|| format!("{id} has no date"))?);
            }
        }
        let [date] = dates.into_iter().collect::<Vec<_>>()[..] else {
            return Err(format!("{title}: clauses of different dates"));
        };
        let long = [REPORTING, GENERAL]
            .into_iter()
            .find(|known| known.0 == date)
            .ok_or_else(|| format!("{title}: unknown date {date}"))?
            .1;
        if !title.ends_with(&format!("(applies from {long})")) {
            return Err(format!("{title}: expected (applies from {long})"));
        }
    }
    Ok(())
}

/// Joins the wrapped lines of a text, so a phrase can be searched across them.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[trace("FR-068-AC-3")]
#[test]
fn the_submission_profile_shows_the_dates() {
    let profile = read(SUBMISSION);
    let set = set();
    assert_eq!(check_titles(&profile, &set), Ok(()));

    for (from, to) in [
        ("(applies from 11 September 2026)", ""),
        ("(applies from 11 December 2027)", ""),
        (
            "(applies from 11 December 2027)",
            "(applies from 11 December 2028)",
        ),
        (
            "(applies from 11 September 2026)",
            "(applies from 11 December 2027)",
        ),
    ] {
        let changed = profile.replacen(from, to, 1);
        assert_ne!(changed, profile, "{from}");
        assert!(check_titles(&changed, &set).is_err(), "{from} -> {to}");
    }

    let documents = Yaml::load_from_str(&profile).expect("profile YAML");
    let description = flat(documents[0]["description"].as_str().expect("description"));
    for phrase in [
        "Article 14, the reporting of actively exploited vulnerabilities and severe incidents, applies from 11 September 2026.",
        "Everything else in this package applies from 11 December 2027 (Article 71).",
        "\"applies\" in the package says that a section belongs in the manufacturer's assessment, not that its date has been reached.",
        "A product placed on the market before 11 December 2027 is subject to the requirements only if it is substantially modified from that date (Article 69(2)).",
        "Article 14 applies to all products in scope, also to those placed on the market before that date (Article 69(3)).",
    ] {
        assert!(description.contains(phrase), "description: {phrase}");
    }
}

const AMENDED: [&str; 3] = ["Art13(4)", "Art31(3)", "Art32(5a)"];

fn check_amendment(set: &Value) -> Result<(), String> {
    let actual = &set["source"]["amendments"];
    let expected = json!([{
        "act": "Regulation (EU) 2025/327",
        "identifier": "CELEX:32025R0327",
        "officialUrl": "https://eur-lex.europa.eu/eli/reg/2025/327/oj",
        "article": "Article 104",
        "appliesFrom": "2027-03-26",
        "source": "Article 105, second subparagraph",
        "clauses": AMENDED,
    }]);
    if actual == &expected {
        Ok(())
    } else {
        Err(format!("amendments: {actual}"))
    }
}

#[trace("FR-068-AC-5")]
#[test]
fn the_cra_set_holds_the_changes_of_regulation_2025_327() {
    let set = set();
    assert_eq!(check_amendment(&set), Ok(()));
    for member in [
        "act",
        "identifier",
        "officialUrl",
        "article",
        "appliesFrom",
        "source",
        "clauses",
    ] {
        let mut changed = set.clone();
        changed["source"]["amendments"][0][member] = json!("");
        assert!(check_amendment(&changed).is_err(), "{member}");
    }
    for (id, phrases) in [
        ("Art13(4)", ["12", "32(5a)"]),
        ("Art31(3)", ["12", "32(5a)"]),
        ("Art32(5a)", ["EHR", "2025/327"]),
    ] {
        let clause = set["clauses"]
            .as_array()
            .expect("clauses")
            .iter()
            .find(|clause| clause["id"] == id)
            .unwrap_or_else(|| panic!("no clause {id}"));
        let title = clause["title"].as_str().expect("title");
        for phrase in phrases {
            assert!(title.contains(phrase), "{id}: {title}");
        }
    }
}

#[trace("FR-068-AC-6")]
#[test]
fn the_profile_and_the_readme_name_the_amendment() {
    let documents = Yaml::load_from_str(&read(SUBMISSION)).expect("profile YAML");
    let description = flat(documents[0]["description"].as_str().expect("description"));
    assert!(
        description.contains("Articles 13(4), 31(3) and 32(5a) are as amended by Regulation (EU) 2025/327, which applies from 26 March 2027."),
        "{description}"
    );
    let readme = flat(&read("README.md"));
    for phrase in [
        "Articles 13(4), 31(3) and 32(5a) are as amended by Regulation (EU) 2025/327, which applies from 26 March 2027.",
        "That Regulation gives later dates to some of its own provisions on EHR systems (Article 105); the pack does not apply them.",
    ] {
        assert!(readme.contains(phrase), "README: {phrase}");
    }
}

#[trace("FR-068-AC-4")]
#[test]
fn the_readme_shows_the_dates() {
    let readme = read("README.md");
    let section = readme
        .split("\n### When the CRA duties apply\n")
        .nth(1)
        .expect("README section");
    let section = flat(section.split("\n##").next().expect("section body"));
    for phrase in [
        "Article 14, the reporting of actively exploited vulnerabilities and severe incidents (`Art14(1)` to `Art14(8)`), applies from 11 September 2026.",
        "Every other clause of the set applies from 11 December 2027 (Article 71).",
        "`binding` from an evaluation and `applies` in a package do not say that a date has been reached.",
        "A product placed on the market before 11 December 2027 is subject to the requirements only if it is substantially modified from that date (Article 69(2)).",
        "Article 14 applies to all products in scope, also to those placed on the market before that date (Article 69(3)).",
    ] {
        assert!(section.contains(phrase), "README: {phrase}");
    }
}
