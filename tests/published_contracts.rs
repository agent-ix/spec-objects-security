//! FR-061 and FR-062: the monitoring contracts of the last release beside those of
//! this repository. A user pins a release, so a stream or a result that one side
//! wrote is read by the other.
//!
//! The release is a dependency by its tag, so no text is copied. Releases v0.27.0
//! and v0.28.0 have no JSON contract, and that of v0.29.0 is the one of v0.30.0.

mod support;

#[path = "support/compare.rs"]
mod compare;
#[path = "support/session_model.rs"]
mod session_model;

use std::collections::BTreeSet;
use std::fs;

use agent_ix_monitoring_contracts as current;
use compare::same_session;
use ix_trace_rs::trace;
use jsonschema::{Registry, Validator};
use published_contracts as published;
use serde_json::{Value, json};
use support::monitoring::{EVENT, SINK_EVENT, lines, sink_contract, validator};
use support::root;
use support::session::{Contract, Line, Recorded, Time};

/// The validator of a schema of the release, with the schemas that the release has.
fn published_validator(id: &str) -> Validator {
    let core = root().join("node_modules/@agent-ix/semantic-core/generated/json-schema");
    let external = published::EXTERNAL_SCHEMA_IDS.iter().map(|id| {
        let name = id.rsplit('/').next().expect("a file name");
        let text = fs::read_to_string(core.join(name)).expect("run `make install`");
        let schema: Value = serde_json::from_str(&text).expect("a schema");
        ((*id).to_owned(), schema)
    });
    let schemas = published::SCHEMAS.iter().map(|(id, text)| {
        let schema: Value = serde_json::from_str(text).expect("a schema");
        ((*id).to_owned(), schema)
    });
    let schemas = schemas.chain(external);
    let registry = Registry::new()
        .extend(schemas)
        .expect("schema ids")
        .prepare()
        .expect("the release holds every schema that it refers to");
    jsonschema::options()
        .with_registry(&registry)
        .build(&json!({ "$ref": id }))
        .expect("compile the schema")
}

/// The members that version 2 of the session result adds (FR-061).
const ADDED_IN_V2: [&str; 8] = [
    "criterion",
    "record",
    "span",
    "watched",
    "faults",
    "lines",
    "replaces_rule",
    "ended",
];

/// The result schema of the release, which is version 1, and versions 1 and 2 of today.
fn result_validators() -> [Validator; 3] {
    [
        published_validator(published::RESULT_SCHEMA_ID),
        validator("MonitoringSessionResultV1"),
        validator("MonitoringSessionResultV2"),
    ]
}

#[test]
fn an_event_is_accepted_by_both_versions_or_by_none() {
    assert_eq!(published::EVENT_SCHEMA_ID, current::EVENT_SCHEMA_ID);
    let (old, new) = (
        published_validator(published::EVENT_SCHEMA_ID),
        validator(EVENT),
    );
    let of_release = published::EXAMPLES.iter().map(|it| (it.name, it.stream));
    let of_now = current::EXAMPLES.iter().map(|it| (it.name, it.stream));
    let (mut accepted, mut refused) = (0, 0);
    for (name, stream) in of_release.chain(of_now) {
        for line in stream.lines() {
            let Ok(event) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            assert_eq!(old.is_valid(&event), new.is_valid(&event), "{name}: {line}");
            *(if new.is_valid(&event) {
                &mut accepted
            } else {
                &mut refused
            }) += 1;
        }
    }
    assert!(accepted > 200 && refused > 2, "{accepted} {refused}");
}

#[test]
#[trace("FR-061-AC-6")]
fn a_published_stream_still_gives_the_published_session() {
    let events = validator(EVENT);
    for example in published::EXAMPLES {
        let name = example.name;
        let read: Vec<Line> = example
            .stream
            .lines()
            .map(|line| {
                let accepts = |event: &Value| events.is_valid(event);
                Line::read(line.as_bytes(), example.source, &Contract::Access, accepts)
            })
            .collect();
        let asked = example
            .asked
            .map(|(start, end)| (Time::parse(start), Time::parse(end)));
        let ended = Time::parse(published::ENDED);
        let found = same_session(&read, &Contract::Access, asked, &ended, |window| {
            let recorded = example
                .verdicts
                .iter()
                .find(|it| Some(&it.window_sequence) == window.last());
            match recorded.expect("a published verdict").verdict {
                published::Verdict::Holds => current::Verdict::Holds,
                published::Verdict::Undecided => current::Verdict::Undecided,
                published::Verdict::Violated { event_sequence } => {
                    current::Verdict::Violated { event_sequence }
                }
            }
        })
        .unwrap_or_else(|why| panic!("{name}: {why}"));
        let expected = &example.expected;
        assert_eq!(found.outcome, expected.outcome, "{name}");
        let reasons: BTreeSet<&str> = expected.reasons.iter().copied().collect();
        assert_eq!(found.reasons, reasons, "{name}");
        let (start, end) = expected.period;
        assert_eq!(
            found.period,
            (Time::parse(start), Time::parse(end)),
            "{name}"
        );
        let covered = Time::parse(expected.covered_until);
        assert_eq!(found.covered_until, covered, "{name}");
        assert_eq!(found.windows as u64, expected.windows, "{name}");
        let counts = (expected.events.expected, expected.events.seen);
        assert_eq!(found.events, counts, "{name}");
        let counts = (expected.subjects.expected, expected.subjects.seen);
        assert_eq!(found.subjects, counts, "{name}");
        assert_eq!(found.gaps, expected.gaps, "{name}");
        assert_eq!(found.violations, expected.violations, "{name}");
    }
}

#[test]
#[trace("FR-061-AC-9", "FR-061-AC-10")]
fn a_stored_result_is_accepted_by_both_releases_or_by_none() {
    let [release, v1, _] = result_validators();
    for (is_valid, results) in [
        (true, published::RESULTS_VALID),
        (true, current::RESULTS_V1),
        (false, published::RESULTS_REFUSED),
    ] {
        assert!(!results.is_empty());
        for (name, text) in results {
            let result: Value = serde_json::from_str(text).expect("a result");
            assert_eq!(release.is_valid(&result), is_valid, "{name}: the release");
            assert_eq!(v1.is_valid(&result), is_valid, "{name}: now");
        }
    }
    for (name, text) in current::RESULTS_VALID {
        let result: Value = serde_json::from_str(text).expect("a result");
        assert!(
            !release.is_valid(&result),
            "{name}: the release reads version 2"
        );
    }
}

/// A reader of the release does not take a result of today for one of its own. Without
/// the members that version 2 adds it reads it, sink events included, so no member that
/// it knows was lost or changed its values.
#[test]
#[trace("FR-061-AC-24")]
fn the_members_of_the_release_keep_their_values_in_the_result_of_every_session() {
    let [release, _, v2] = result_validators();
    let check = |events: &Validator, example: &current::Example, rule: &str, request: &str| {
        let contract = if request == current::REQUEST {
            Contract::Access
        } else {
            sink_contract(request)
        };
        let read = lines(events, example, &contract);
        let asked = example
            .asked
            .map(|(start, end)| (Time::parse(start), Time::parse(end)));
        let ended = Time::parse(current::ENDED);
        let found = same_session(&read, &contract, asked, &ended, |window| {
            let recorded = example
                .verdicts
                .iter()
                .find(|it| Some(&it.window_sequence) == window.last());
            recorded.expect("a recorded verdict").verdict
        })
        .unwrap_or_else(|why| panic!("{}: {why}", example.name));
        let mut document = found.document(Recorded {
            source: example.source,
            contract: &contract,
            rule,
            request,
        });
        assert!(v2.is_valid(&document), "{}: now", example.name);
        assert!(
            !release.is_valid(&document),
            "{}: the release",
            example.name
        );
        let members = document.as_object_mut().expect("an object");
        members.retain(|name, _| !ADDED_IN_V2.contains(&name.as_str()));
        members.insert("schema".to_owned(), json!("monitoring-session-result/v1"));
        assert!(release.is_valid(&document), "{}: {document}", example.name);
    };
    let events = validator(EVENT);
    for example in current::EXAMPLES {
        check(&events, example, current::RULE, current::REQUEST);
    }
    let events = validator(SINK_EVENT);
    for sink in current::SINK_EXAMPLES {
        check(&events, &sink.example, sink.rule, sink.request);
    }
}

#[test]
#[trace("FR-063-AC-6")]
fn a_reader_of_the_release_refuses_every_sink_event() {
    let old = published_validator(published::EVENT_SCHEMA_ID);
    let mut found = 0;
    for sink in current::SINK_EXAMPLES {
        for line in sink.example.stream.lines() {
            let event: Value = serde_json::from_str(line).expect("an event");
            assert!(!old.is_valid(&event), "{}: {line}", sink.example.name);
            found += 1;
        }
    }
    assert!(found > 20, "{found}");
}

/// The version in the text of a Cargo file after `mark`.
fn version_after(text: &str, mark: &str) -> [u64; 3] {
    let (_, rest) = text.split_once(mark).expect("the package");
    let (_, rest) = rest.split_once("version = \"").expect("a version");
    let (version, _) = rest.split_once('"').expect("a closed string");
    let numbers: Vec<u64> = version
        .split('.')
        .map(|number| number.parse().expect("a number"))
        .collect();
    numbers.try_into().expect("three numbers")
}

/// FR-062: a user pins a version, so what it exports does not change under it.
/// Between two releases this sees only that the version was raised once.
#[test]
#[trace("FR-062-AC-5")]
fn another_export_than_that_of_the_release_has_a_higher_version() {
    let manifest = root().join("crates/monitoring-contracts/Cargo.toml");
    let manifest = fs::read_to_string(manifest).expect("the manifest");
    let now = version_after(&manifest, "name = \"agent-ix-monitoring-contracts\"");
    // The entry of the release is the one with a source.
    let lock = fs::read_to_string(root().join("Cargo.lock")).expect("the lock file");
    let entry = lock
        .split("[[package]]")
        .find(|entry| {
            entry.contains("name = \"agent-ix-monitoring-contracts\"")
                && entry.contains("source = \"git+")
        })
        .expect("the release in the lock file");
    let released = version_after(entry, "name = \"agent-ix-monitoring-contracts\"");

    let of_release = [
        format!("{:?}", published::SCHEMAS),
        format!("{:?}", published::EXTERNAL_SCHEMA_IDS),
        format!("{:?}", published::EXAMPLES),
        format!(
            "{:?}{:?}",
            published::RESULTS_VALID,
            published::RESULTS_REFUSED
        ),
        format!("{}{}", published::RULE, published::REQUEST),
        format!("{}{}", published::ENDED, published::FSL_VERSION),
    ];
    let of_now = [
        format!("{:?}", current::SCHEMAS),
        format!("{:?}", current::EXTERNAL_SCHEMA_IDS),
        format!("{:?}", current::EXAMPLES),
        format!("{:?}{:?}", current::RESULTS_VALID, current::RESULTS_REFUSED),
        format!("{}{}", current::RULE, current::REQUEST),
        format!("{}{}", current::ENDED, current::FSL_VERSION),
    ];
    assert!(now >= released, "{now:?} is below {released:?}");
    assert!(
        of_release == of_now || now > released,
        "the crate exports something else than version {released:?} and has the same version"
    );
}

/// The version of the crate and a hash of what it exports. A change of an export
/// fails here until the version is raised and the new pair is written down.
const LOCKED: (&str, u64) = ("0.4.1", 4_747_732_753_597_661_746);

/// FNV-1a, which is the same in every build.
fn fnv(texts: &[String]) -> u64 {
    texts
        .iter()
        .flat_map(|text| text.bytes().chain([0]))
        .fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        })
}

#[test]
#[trace("FR-062-AC-5")]
fn what_the_crate_exports_is_locked_to_its_version() {
    let manifest = root().join("crates/monitoring-contracts/Cargo.toml");
    let manifest = fs::read_to_string(manifest).expect("the manifest");
    let version = version_after(&manifest, "name = \"agent-ix-monitoring-contracts\"")
        .map(|number| number.to_string())
        .join(".");
    let exports = [
        format!("{:?}{:?}", current::SCHEMAS, current::EXTERNAL_SCHEMA_IDS),
        format!("{:?}", current::EXAMPLES),
        format!("{:?}", current::SINK_EXAMPLES),
        format!("{:?}", current::READING_EXAMPLES),
        format!(
            "{:?}{:?}{:?}",
            current::RESULTS_VALID,
            current::RESULTS_REFUSED,
            current::RESULTS_V1
        ),
        [
            current::RULE,
            current::REQUEST,
            current::READING_RULE,
            current::READING_REQUEST,
        ]
        .concat(),
        [current::ENDED, current::FSL_VERSION].concat(),
        [
            current::EVENT_SCHEMA_ID,
            current::SINK_EVENT_SCHEMA_ID,
            current::READING_EVENT_SCHEMA_ID,
            current::RESULT_SCHEMA_ID,
            current::RESULT_V1_SCHEMA_ID,
        ]
        .join(" "),
    ];
    assert_eq!(
        (version.as_str(), fnv(&exports)),
        LOCKED,
        "the exports of the crate changed: raise its version and write the new pair in LOCKED"
    );
}

/// A user of the release can still ask for each schema id that it had. This does not
/// compare the texts.
#[test]
fn every_schema_of_the_release_is_still_exported() {
    let ids: BTreeSet<&str> = current::SCHEMAS.iter().map(|(id, _)| *id).collect();
    for (id, _) in published::SCHEMAS {
        assert!(ids.contains(id), "{id}");
    }
}
