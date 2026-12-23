//! FR-055 and FR-064: the shipped access rule and the generated rules, run with
//! the real `fsl monitor` over random windows. `FSL_BIN` must name the `fsl`
//! executable (`make monitor-integration`).
//!
//! The verdict is the monitor's. What it has to be comes from two models that were
//! written from the requirements, and not from the rules or from the generator.
//! Each test counts how often the premise of a rule came true, because a rule
//! whose premise never does holds over everything.

mod support;

#[path = "support/random.rs"]
mod random;
#[path = "support/session_model.rs"]
mod session_model;
#[path = "support/sink_rule_model.rs"]
mod sink_rule_model;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use agent_ix_flow_monitor::{CATEGORIES, KINDS, MonitorRule, REQUEST_FILE, RULE_FILE, kinds};
use ix_trace_rs::trace;
use random::Random;
use serde_json::{Value, json};
use session_model::{ACCESS, AUDIT, Access, has_watched_access, unaudited};
use sink_rule_model::{Condition, Rule, Sink, Sinks, Write};
use support::flow::{RULES, generated, report};
use support::fsl::{self, Run};
use support::{files, own_name, root};

/// How often the premise came true in the windows of one rule.
#[derive(Debug, Default)]
struct Reached {
    /// The rule had something to demand and does not hold.
    violated: u32,
    /// The rule had something to demand and holds.
    held: u32,
    /// The rule had nothing to demand.
    without_premise: u32,
}

impl Reached {
    const fn add(&mut self, violated: bool, premise: bool) {
        *match (violated, premise) {
            (true, _) => &mut self.violated,
            (false, true) => &mut self.held,
            (false, false) => &mut self.without_premise,
        } += 1;
    }

    #[track_caller]
    fn assert_each(&self, least: u32, name: &str) {
        let counts = [self.violated, self.held, self.without_premise];
        assert!(counts.iter().all(|it| *it >= least), "{name}: {self:?}");
    }
}

fn text(value: &str) -> Value {
    json!({"kind": "string", "text": value})
}

/// The log of FR-055 with these samples and its end line.
fn log(samples: &[Value]) -> Vec<String> {
    (0..)
        .zip(samples)
        .map(|(stamp, sample)| {
            json!({"observation": {"sample": sample}, "stamp": stamp.to_string()})
        })
        .map(|line: Value| line.to_string())
        .chain([json!({"end": true}).to_string()])
        .collect()
}

fn run(files: [(&str, &str); 2], log: &[String]) -> Run {
    let dir = fsl::sandbox(&files, log);
    let run = fsl::monitor(&dir, files[1].0);
    fs::remove_dir_all(dir).expect("remove the sandbox");
    assert_eq!(run.summary["refused"], 0, "{log:#?}: {run:#?}");
    run
}

/// The run has the category, and for a violation it names these two positions.
#[track_caller]
fn assert_run(run: &Run, why: &str, category: &str, violation: Option<(usize, usize)>) {
    let clause = run.clause();
    assert_eq!(clause["category"], category, "{why}: {run:#?}");
    assert_eq!(run.exit, Some(if violation.is_some() { 10 } else { 0 }));
    if let Some((position, horizon)) = violation {
        let settlement = &clause["settlement"];
        assert_eq!(settlement["position"], position.to_string(), "{why}");
        assert_eq!(settlement["horizon"], horizon.to_string(), "{why}");
    }
}

#[test]
#[trace("FR-005-AC-12")]
fn the_access_rule_is_the_only_rule_that_the_module_ships() {
    let module = root().join(own_name().replace('-', "_"));
    let rules: Vec<String> = files(&module)
        .iter()
        .filter(|path| path.extension().is_some_and(|it| it == "fsl"))
        .map(|path| path.display().to_string())
        .collect();
    // A further one needs a stream that breaks it and one that reaches its premise.
    assert_eq!(rules, ["monitors/access_logging.fsl"]);
}

fn access_sample(kind: u8, access: &Access) -> Value {
    json!({
        "kind": {"integer": kind.to_string()},
        "actor": text(&access.actor),
        "item": text(&access.item),
        "action": text(&access.action),
        "classification": text(&access.classification),
    })
}

/// The events of one window. Most accesses are audited, and some audits differ in
/// one value or come first.
fn accesses(random: &mut Random) -> Vec<(u8, Access)> {
    let mut window: Vec<(u8, Access)> = Vec::new();
    for _ in 0..random.below(4) {
        let classes = [
            "health",
            "health",
            "health",
            "personal",
            "financial",
            "physical_operation",
            "",
        ];
        let access = Access {
            actor: (*random.pick(&["u1", "u2"])).to_owned(),
            item: (*random.pick(&["r1", "r2"])).to_owned(),
            action: (*random.pick(&["read", "write", "delete"])).to_owned(),
            classification: (*random.pick(&classes)).to_owned(),
        };
        let mut audit = Access {
            classification: String::new(),
            ..access.clone()
        };
        let at = random.index(window.len() + 1);
        window.insert(at, (ACCESS, access));
        match random.below(12) {
            0 => continue,
            1 => audit.actor = "u3".to_owned(),
            2 => audit.item = "r3".to_owned(),
            3 => audit.action = "list".to_owned(),
            // The actor and the item in each other's place.
            4 => std::mem::swap(&mut audit.actor, &mut audit.item),
            5 => {
                window.insert(random.index(at + 1), (AUDIT, audit));
                continue;
            }
            _ => {}
        }
        let after = at + 1 + random.index(window.len() - at);
        window.insert(after, (AUDIT, audit));
    }
    window
}

#[test]
#[trace(
    "FR-055-AC-1",
    "FR-055-AC-2",
    "FR-055-AC-3",
    "FR-055-AC-4",
    "FR-055-AC-5",
    "FR-055-AC-8",
    "FR-055-AC-9",
    "FR-055-AC-16",
    "FR-055-AC-18",
    "FR-055-AC-19"
)]
fn the_access_rule_demands_what_the_requirement_says() {
    let close = access_sample(
        2,
        &Access {
            actor: String::new(),
            item: String::new(),
            action: String::new(),
            classification: String::new(),
        },
    );
    let shipped = |file: &str| {
        let path = root().join("spec_objects_security/monitors").join(file);
        fs::read_to_string(path).expect("a shipped file")
    };
    let (rule, request) = (shipped("access_logging.fsl"), shipped("request.json"));
    let files = [
        ("access_logging.fsl", rule.as_str()),
        ("request.json", request.as_str()),
    ];
    let mut reached = Reached::default();
    let (mut later_window, mut pending) = (0, 0);
    for seed in 0..500 {
        let mut random = Random::new(seed);
        let mut samples = Vec::new();
        let mut expected = ("success", None);
        let mut premise = false;
        let windows = 1 + random.below(3);
        // Every fourth log ends without a close.
        let is_open = random.one_in(4);
        for window in 1..=windows {
            let start = samples.len();
            let events = accesses(&mut random);
            let events: Vec<(u8, &Access)> = events.iter().map(|(kind, it)| (*kind, it)).collect();
            samples.extend(events.iter().map(|(kind, it)| access_sample(*kind, it)));
            premise |= has_watched_access(&events);
            let is_closed = window < windows || !is_open;
            if let Some(at) = unaudited(&events)
                && expected.1.is_none()
            {
                expected = if is_closed {
                    later_window += u32::from(window > 1);
                    ("violation", Some((start + at, samples.len())))
                } else {
                    pending += 1;
                    ("pending", None)
                };
            }
            if is_closed {
                samples.push(close.clone());
            }
        }
        // A monitor that observed nothing decides nothing: FR-055, a pending run is no pass.
        if samples.is_empty() {
            expected = ("pending", None);
        }
        let log = log(&samples);
        let run = run(files, &log);
        let why = format!("seed {seed}: {log:#?}");
        assert_run(&run, &why, expected.0, expected.1);
        if expected.0 != "pending" {
            reached.add(expected.1.is_some(), premise);
        }
    }
    reached.assert_each(30, "AccessIsAudited");
    assert!(
        later_window > 10 && pending > 10,
        "{later_window} {pending}"
    );
}

fn write_sample(kind: u8, write: &Write) -> Value {
    let categories: Vec<Value> = write
        .categories
        .iter()
        .map(|category| json!({"integer": category.to_string()}))
        .collect();
    json!({
        "kind": {"integer": kind.to_string()},
        "sink": text(&write.sink),
        "categories": {"set": categories},
        "actor_role": text(&write.actor_role),
        "purpose": text(&write.purpose),
        "provider": text(&write.provider),
        "region": text(&write.region),
    })
}

/// A random subset of `from`.
fn some<T: Clone + Ord>(random: &mut Random, from: &[T], one_in: u64) -> BTreeSet<T> {
    from.iter()
        .filter(|_| random.one_in(one_in))
        .cloned()
        .collect()
}

/// A write that most often states what the model states about a sink.
fn write(random: &mut Random, sinks: &Sinks, purposes: &[&str]) -> (u8, Write) {
    let ids: Vec<&String> = sinks.keys().collect();
    let id = (*random.pick(&ids)).clone();
    let sink = &sinks[&id];
    let kind = if random.one_in(4) {
        1 + random.below(8) as u8
    } else {
        sink.kind
    };
    let provider = match random.below(8) {
        0 => String::new(),
        1 => "none".to_owned(),
        2 => sinks[*random.pick(&ids)]
            .processor
            .clone()
            .unwrap_or_else(|| "prov-other".to_owned()),
        _ => sink.processor.clone().unwrap_or_else(|| "none".to_owned()),
    };
    let write = Write {
        sink: if random.one_in(10) {
            "SINK-NOT-IN-THE-MODEL".to_owned()
        } else {
            id
        },
        categories: some(random, &[0, 1, 2, 3], 2),
        actor_role: (*random.pick(&["", "nurse"])).to_owned(),
        purpose: (*random.pick(purposes)).to_owned(),
        provider,
        region: (*random.pick(&["", "eu"])).to_owned(),
    };
    (kind, write)
}

/// Runs a rule over random windows and compares each verdict with the model.
fn compare(
    random: &mut Random,
    name: &str,
    files: &MonitorRule,
    (rule, sinks): (&Rule, &Sinks),
    windows: u32,
) -> Reached {
    let request: Value = serde_json::from_str(&files.request).expect("a request");
    let clause = request["request"]["clauses"][0]["name"].as_str();
    let of_clause = kinds(clause.expect("a clause")).expect("kinds");
    assert_eq!(
        of_clause.into_iter().collect::<BTreeSet<_>>(),
        rule.kinds(),
        "{name}"
    );
    let none = Write {
        sink: String::new(),
        categories: BTreeSet::new(),
        actor_role: String::new(),
        purpose: String::new(),
        provider: String::new(),
        region: String::new(),
    };
    let mut reached = Reached::default();
    for number in 0..windows {
        let mut writes: Vec<(u8, Write)> = Vec::new();
        for _ in 0..random.below(4) {
            let write = write(random, sinks, &["", "treatment", "invoicing", "Treatment"]);
            // One denied write is enough. More of them would hide the others.
            let denied = |(kind, write): &(u8, Write)| rule.denies(*kind, write, sinks);
            if !(denied(&write) && writes.iter().any(denied)) {
                writes.push(write);
            }
        }
        let mut samples: Vec<Value> = writes
            .iter()
            .map(|(kind, write)| write_sample(*kind, write))
            .collect();
        samples.push(write_sample(0, &none));
        let log = log(&samples);
        let run = run(
            [
                (RULE_FILE, files.rule.as_str()),
                (REQUEST_FILE, files.request.as_str()),
            ],
            &log,
        );
        let denied = writes
            .iter()
            .position(|(kind, write)| rule.denies(*kind, write, sinks));
        let premise = writes
            .iter()
            .any(|(kind, write)| rule.premise(*kind, write, sinks));
        let why = format!("{name}, window {number}: {writes:#?}\n{}", files.rule);
        let category = if denied.is_some() {
            "violation"
        } else {
            "success"
        };
        assert_eq!(run.clause()["category"], category, "{why}");
        assert_eq!(run.exit, Some(if denied.is_some() { 10 } else { 0 }));
        if let Some(at) = denied {
            let position = &run.clause()["settlement"]["position"];
            assert_eq!(*position, at.to_string(), "{why}");
        }
        reached.add(denied.is_some(), premise);
    }
    reached
}

fn strings(value: &Value) -> BTreeSet<String> {
    let entries = value.as_array().map_or(&[][..], Vec::as_slice);
    entries
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

/// The numbers that an event has for these names.
fn numbers(names: &BTreeSet<String>, known: &[&str], first: u8) -> BTreeSet<u8> {
    (first..)
        .zip(known)
        .filter(|(_, name)| names.contains(**name))
        .map(|(number, _)| number)
        .collect()
}

/// A declared rule of a flow report, as the model reads it.
fn declared(report: &Value, name: &str) -> Rule {
    let rules = report["rules"].as_array().expect("rules");
    let rule = rules.iter().find(|rule| rule["name"] == name);
    let rule = rule.expect("the rule");
    let conditions = |side: &str| {
        let conditions = rule[side].as_array().expect("conditions").iter();
        conditions
            .map(|condition| {
                let values = strings(&condition["any_of"]);
                match condition["field"].as_str() {
                    Some("kind") => Condition::Kind(numbers(&values, &KINDS, 1)),
                    Some("regulated_categories") => {
                        Condition::Categories(numbers(&values, &CATEGORIES, 0))
                    }
                    Some("purpose") => Condition::Purpose(values),
                    Some("processor_agreement") => Condition::Agreement(values),
                    Some("safeguards") => Condition::Safeguards(values),
                    other => panic!("{name} reads {other:?}"),
                }
            })
            .collect()
    };
    Rule {
        matches: conditions("match"),
        unless_any: conditions("unless_any"),
    }
}

/// The sinks of a flow report, as the model reads them.
fn sinks_of(report: &Value) -> Sinks {
    let documents = |archetype: &str| report["facts"][archetype].as_array().expect("facts");
    let safeguards: BTreeMap<&str, BTreeSet<String>> = documents("control")
        .iter()
        .map(|control| {
            let id = control["id"].as_str().expect("an id");
            (id, strings(&control["fields"]["safeguards"]))
        })
        .collect();
    let sink = |document: &Value| {
        let fields = &document["fields"];
        let kind = KINDS.iter().position(|kind| fields["kind"] == *kind);
        let protects = document["edges"].as_array().expect("edges").iter();
        let protects = protects.filter(|edge| edge["edge"] == "protects");
        Sink {
            kind: kind.expect("a kind") as u8 + 1,
            processor: fields["processor"].as_str().map(str::to_owned),
            agreement: fields["processor_agreement"]
                .as_str()
                .expect("an agreement")
                .to_owned(),
            safeguards: protects
                .filter_map(|edge| edge["target"]["id"].as_str())
                .flat_map(|control| safeguards[control].clone())
                .collect(),
        }
    };
    documents("data_sink")
        .iter()
        .map(|document| {
            let id = document["id"].as_str().expect("an id").to_owned();
            (id, sink(document))
        })
        .collect()
}

#[test]
#[trace("FR-064-AC-2", "FR-064-AC-4", "FR-064-AC-5", "FR-064-AC-15")]
fn each_generated_rule_demands_what_its_declared_rule_says() {
    let parsed: Value = serde_json::from_str(report()).expect("a JSON report");
    let sinks = sinks_of(&parsed);
    for (seed, name) in (0..).zip(RULES) {
        let mut random = Random::new(seed);
        let rule = declared(&parsed, name);
        let files = generated(report(), name);
        let reached = compare(&mut random, name, &files, (&rule, &sinks), 200);
        reached.assert_each(3, name);
    }
}

const AGREEMENTS: [&str; 4] = ["covered", "not_covered", "not_applicable", "unknown"];
const SAFEGUARDS: [&str; 3] = ["anonymize", "pseudonymize", "validate-before-display"];

fn owned(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

/// A subset of `from` that is not empty.
fn at_least_one<T: Clone + Ord>(random: &mut Random, from: &[T]) -> BTreeSet<T> {
    let mut found = some(random, from, 3);
    found.insert(random.pick(from).clone());
    found
}

/// A rule with conditions in the places that the table of FR-064 allows.
fn random_rule(random: &mut Random) -> Rule {
    let kinds: Vec<u8> = (1..=8).collect();
    let mut matches = Vec::new();
    if random.one_in(2) {
        matches.push(Condition::Kind(at_least_one(random, &kinds)));
    }
    if random.one_in(2) || matches.is_empty() {
        matches.push(Condition::Categories(at_least_one(random, &[0, 1, 2, 3])));
    }
    if random.one_in(2) {
        let mut listed = some(random, &owned(&AGREEMENTS), 3);
        listed.insert("unknown".to_owned());
        matches.push(Condition::Agreement(listed));
    }
    let at = random.index(matches.len());
    matches.swap(0, at);
    let mut unless_any = Vec::new();
    if random.one_in(2) {
        let purposes = owned(&["treatment", "invoicing"]);
        unless_any.push(Condition::Purpose(at_least_one(random, &purposes)));
    }
    if random.one_in(2) {
        let stated = owned(&AGREEMENTS[..3]);
        unless_any.push(Condition::Agreement(at_least_one(random, &stated)));
    }
    if random.one_in(2) || unless_any.is_empty() {
        let safeguards = at_least_one(random, &owned(&SAFEGUARDS));
        unless_any.push(Condition::Safeguards(safeguards));
    }
    Rule {
        matches,
        unless_any,
    }
}

/// The flow report for a rule and a model. Each sink with a safeguard has one
/// control for each of them.
fn report_of(rule: &Rule, sinks: &Sinks) -> Value {
    let named = |numbers: &BTreeSet<u8>, known: &[&str], first: u8| -> Vec<String> {
        numbers
            .iter()
            .map(|number| known[usize::from(number - first)].to_owned())
            .collect()
    };
    let carries = json!({
        "edge": "carries", "direction": "outgoing", "to": ["data_classification"]
    });
    let delivers = json!({"edge": "delivers_to", "direction": "incoming", "to": ["connection"]});
    let protects = json!({"edge": "protects", "direction": "incoming", "to": ["control"]});
    let condition = |condition: &Condition| match condition {
        Condition::Kind(kinds) => {
            json!({"path": [], "field": "kind", "any_of": named(kinds, &KINDS, 1)})
        }
        Condition::Categories(categories) => json!({
            "any_path": [[delivers, carries], [carries]],
            "field": "regulated_categories",
            "any_of": named(categories, &CATEGORIES, 0),
        }),
        Condition::Purpose(purposes) => {
            json!({"path": [], "field": "purpose", "any_of": purposes})
        }
        Condition::Agreement(states) => {
            json!({"path": [], "field": "processor_agreement", "any_of": states})
        }
        Condition::Safeguards(names) => {
            json!({"path": [protects], "field": "safeguards", "any_of": names})
        }
    };
    let declared = |name: &str, matches: Vec<Value>, unless_any: Vec<Value>| {
        json!({
            "name": name, "subject": ["data_sink"], "match": matches,
            "unless_any": unless_any, "check": name, "remediations": [], "rationale": "",
        })
    };
    let mut controls = Vec::new();
    let mut documents = Vec::new();
    for (id, sink) in sinks {
        let mut edges = Vec::new();
        for (number, safeguard) in sink.safeguards.iter().enumerate() {
            let control = format!("CTRL-{id}-{number}");
            edges.push(json!({
                "edge": "protects", "direction": "incoming", "archetype": "control",
                "target": {"id": control, "repo": "example-org/ward"},
            }));
            controls.push(json!({
                "id": control, "repo": "example-org/ward", "path": "spec/control.md",
                "fields": {"id": control, "safeguards": [safeguard]}, "edges": [],
            }));
        }
        let mut fields = json!({
            "id": id,
            "kind": KINDS[usize::from(sink.kind) - 1],
            "processor_agreement": sink.agreement,
        });
        if let Some(processor) = &sink.processor {
            fields["processor"] = json!(processor);
        }
        documents.push(json!({
            "id": id, "repo": "example-org/ward", "path": "spec/sink.md",
            "fields": fields, "edges": edges,
        }));
    }
    let all = |conditions: &[Condition]| conditions.iter().map(condition).collect();
    json!({
        "schema": "quire.flow-report/v1",
        "vocabularies": {
            "data_sink": {"kind": KINDS, "processor_agreement": AGREEMENTS},
            "data_classification": {"regulated_categories": CATEGORIES},
            "control": {"safeguards": SAFEGUARDS},
        },
        "rules": [
            declared("declared-rule", all(&rule.matches), all(&rule.unless_any)),
            declared(
                "facts",
                vec![json!({"path": [], "field": "processor", "present": true})],
                Vec::new(),
            ),
        ],
        "facts": {"data_sink": documents, "control": controls},
        "denials": [],
        "remediations": [],
    })
}

fn random_sinks(random: &mut Random) -> Sinks {
    (0..5)
        .map(|number| {
            let has_processor = random.one_in(2);
            let processor = has_processor.then(|| (*random.pick(&["prov-x", "prov-y"])).to_owned());
            // Only a sink that names a processor can state `covered`.
            let agreements = &AGREEMENTS[usize::from(!has_processor)..];
            let sink = Sink {
                kind: 1 + random.below(8) as u8,
                processor,
                agreement: (*random.pick(agreements)).to_owned(),
                safeguards: some(random, &owned(&SAFEGUARDS), 4),
            };
            (format!("SINK-{number}"), sink)
        })
        .collect()
}

#[test]
#[trace("FR-064-AC-3", "FR-064-AC-4", "FR-064-AC-5")]
fn a_random_declared_rule_becomes_a_rule_that_demands_the_same() {
    let mut reached = Reached::default();
    for seed in 0..40 {
        let mut random = Random::new(seed);
        let rule = random_rule(&mut random);
        let sinks = random_sinks(&mut random);
        let report = report_of(&rule, &sinks).to_string();
        let files = generated(&report, "declared-rule");
        let name = format!("seed {seed}");
        let found = compare(&mut random, &name, &files, (&rule, &sinks), 10);
        reached.violated += found.violated;
        reached.held += found.held;
        reached.without_premise += found.without_premise;
    }
    reached.assert_each(40, "random rules");
}
