//! The text of the rule file. Every name and value in it went through
//! [`safe`](crate::report::safe) or is a constant of this crate.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use time::Date;

use crate::error::{Error, ErrorCode};
use crate::mapping::{Mapped, Side, Source, UNKNOWN};
use crate::report::{Document, Report, safe};
use crate::watches;
use crate::{CATEGORIES, KINDS, NO_PROCESSOR};

const HEAD: &str = r#"language "ix:native" edition "1-draft";
profile v = "filament.value.complete/v1";
profile t = "filament.temporal.timed/v1";
dimension Time;
unit position : Time = rational(1, 1);

// kind: 0 window_close, or the kind of the sink written to: 1 ui_screen, 2 log,
// 3 export_file, 4 analytics_event, 5 llm_prompt, 6 tool_call,
// 7 outbound_message, 8 datastore
// categories: 0 health, 1 personal, 2 financial, 3 physical_operation
record SinkObservation {
  kind: Int[0, 8];
  sink: String;
  categories: Set<Int[0, 3]>;
  actor_role: String;
  purpose: String;
  provider: String;
  region: String;
}
"#;

/// Sinks of the model, by the FSL text that selects the group.
type Groups = BTreeMap<String, BTreeSet<String>>;

fn insert(groups: &mut Groups, selects: String, sink: &Document) {
    groups.entry(selects).or_default().insert(sink.id.clone());
}

/// The functions that hold the facts of the model.
#[derive(Default)]
struct Facts {
    text: String,
    sets: usize,
}

impl Facts {
    fn function(&mut self, signature: &str, body: &str) {
        self.text.push_str(&format!(
            "function {signature}: Boolean pure {{\n  {body}\n}}\n"
        ));
    }

    /// A function that is true for the sinks of the group that its arguments
    /// select, with one set function for each group.
    fn lookup(&mut self, signature: &str, groups: &Groups) {
        let mut rows = Vec::new();
        for (selects, sinks) in groups {
            self.sets += 1;
            let set = format!("Sinks{}", self.sets);
            let sinks: Vec<String> = sinks.iter().map(|sink| format!("\"{sink}\"")).collect();
            self.text.push_str(&format!(
                "function {set} using v(): Set<String> pure {{ set[{}] }}\n",
                sinks.join(", ")
            ));
            rows.push(format!("({selects} and contains({set}(), sink))"));
        }
        if rows.is_empty() {
            rows.push("false".to_owned());
        }
        self.function(signature, &rows.join("\n  or "));
    }

    fn kinds(&mut self, sinks: &[Document], named: &[&str]) -> Result<(), Error> {
        let mut groups = Groups::new();
        for sink in sinks {
            let kind = sink
                .text("kind")?
                .ok_or_else(|| sink.fault("states no kind"))?;
            for (number, name) in numbers(&KINDS, 1, named) {
                if name == kind {
                    insert(&mut groups, format!("kind = {number}"), sink);
                }
            }
        }
        self.text
            .push_str("\n// Model facts: the sinks of each kind that the rule names.\n");
        self.lookup("ModelKind using v(sink: String, kind: Int[0, 8])", &groups);
        Ok(())
    }

    #[implements("FR-064-AC-4", "FR-064-AC-5", "FR-064-AC-12", "FR-059-AC-4")]
    fn agreements(&mut self, report: &Report, sinks: &[Document]) -> Result<(), Error> {
        if !report.shows_processors() {
            return Err(Error::new(
                ErrorCode::Report,
                "the rule reads processor_agreement, but no rule in the report reads the \
                 processor of a data_sink, so the report does not show the processors",
            ));
        }
        let known = report.vocabulary("data_sink", "processor_agreement")?;
        let mut groups = Groups::new();
        for sink in sinks {
            let state = sink
                .text("processor_agreement")?
                .ok_or_else(|| sink.fault("states no processor_agreement"))?;
            let processor = match sink.text("processor")? {
                Some(name) if name.eq_ignore_ascii_case(NO_PROCESSOR) => {
                    let fault = format!("names the processor {name:?}, which means no processor");
                    return Err(sink.fault(fault));
                }
                Some(name) => safe(name, &format!("the processor of {}", sink.id))?,
                None if state == "covered" => {
                    return Err(sink.fault("states covered and names no processor"));
                }
                None => NO_PROCESSOR,
            };
            if state != UNKNOWN {
                let selects = format!("provider = \"{processor}\" and state = \"{state}\"");
                insert(&mut groups, selects, sink);
            }
        }
        self.text.push_str(
            "\n// Model facts: processor_agreement of a sink, for the processor the sink names.\n\
             // \"none\" stands for a sink that names no processor.\n",
        );
        let arguments = "using v(sink: String, provider: String, state: String)";
        self.lookup(&format!("AgreementRow {arguments}"), &groups);
        let stated = known
            .iter()
            .filter(|state| *state != UNKNOWN)
            .map(|state| {
                let state = safe(state, "the processor_agreement")?;
                Ok(format!("AgreementRow(sink, provider, \"{state}\")"))
            })
            .collect::<Result<Vec<_>, Error>>()?;
        self.text
            .push_str("// Every other pair reads as unknown, an empty provider included.\n");
        self.function(
            &format!("Agreement {arguments}"),
            &format!(
                "AgreementRow(sink, provider, state)\n  or (state = \"{UNKNOWN}\" and not ({}))",
                stated.join("\n    or ")
            ),
        );
        Ok(())
    }

    /// The safeguards that the controls of each sink give it for the conditions on
    /// them. Each condition takes them only from the controls that pass its own
    /// `require` on `on`; one such condition allows a write, so their union is what
    /// the rule allows.
    #[implements("FR-064-AC-19")]
    fn safeguards(
        &mut self,
        report: &Report,
        sinks: &[Document],
        conditions: &[&Mapped<'_>],
        on: Date,
    ) -> Result<(), Error> {
        let mut groups = Groups::new();
        for sink in sinks {
            for control in report.controls(sink)? {
                let names = control.texts("safeguards")?;
                for condition in conditions {
                    if !control.is_in_force(condition.require, on) {
                        continue;
                    }
                    for name in names.iter().filter(|name| condition.values.contains(name)) {
                        insert(&mut groups, format!("name = \"{name}\""), sink);
                    }
                }
            }
        }
        self.text
            .push_str("\n// Model facts: the sinks that a control with this safeguard protects.\n");
        self.lookup("Safeguard using v(sink: String, name: String)", &groups);
        Ok(())
    }
}

/// The number that an event has for each of `values`, with the value.
fn numbers<'a>(
    known: &'a [&'a str],
    first: usize,
    values: &'a [&'a str],
) -> impl Iterator<Item = (usize, &'a str)> {
    (first..)
        .zip(known.iter().copied())
        .filter(|(_, known)| values.contains(known))
}

/// The FSL text that is true when the condition holds for the write `o`.
#[implements("FR-064-AC-4", "FR-064-AC-14")]
fn predicate(condition: &Mapped<'_>) -> String {
    let values = condition.values.as_slice();
    let each = |text: fn(&str) -> String| values.iter().map(|value| text(value)).collect();
    let terms: Vec<String> = match condition.source {
        Source::Kind => {
            let kinds: Vec<usize> = numbers(&KINDS, 1, values).map(|(kind, _)| kind).collect();
            let of_event = kinds.iter().map(|kind| format!("o.kind = {kind}"));
            let of_model = kinds
                .iter()
                .map(|kind| format!("ModelKind(o.sink, {kind})"));
            of_event.chain(of_model).collect()
        }
        Source::Categories => numbers(&CATEGORIES, 0, values)
            .map(|(category, _)| format!("contains(o.categories, {category})"))
            .collect(),
        Source::Purpose => each(|value| format!("o.purpose = \"{value}\"")),
        Source::Agreement => each(|value| format!("Agreement(o.sink, o.provider, \"{value}\")")),
        Source::Safeguards => each(|value| format!("Safeguard(o.sink, \"{value}\")")),
    };
    terms.join(" or ")
}

/// The rule file of the declared rule `name`, with one clause.
#[implements(
    "FR-064-AC-1",
    "FR-064-AC-2",
    "FR-064-AC-8",
    "FR-064-AC-15",
    "FR-064-AC-16"
)]
pub fn rule_file(
    report: &Report,
    name: &str,
    clause: &str,
    conditions: &[Mapped<'_>],
    on: Date,
) -> Result<String, Error> {
    // The values that the conditions on one source name.
    let named = |source| -> Vec<&str> {
        conditions
            .iter()
            .filter(|condition| condition.source == source)
            .flat_map(|condition| condition.values.iter().copied())
            .collect()
    };
    let sinks = report.documents("data_sink");
    let mut facts = Facts::default();
    let kinds = named(Source::Kind);
    if !kinds.is_empty() {
        facts.kinds(sinks, &kinds)?;
    }
    if !named(Source::Agreement).is_empty() {
        facts.agreements(report, sinks)?;
    }
    let safeguards: Vec<&Mapped<'_>> = conditions
        .iter()
        .filter(|condition| condition.source == Source::Safeguards)
        .collect();
    if !safeguards.is_empty() {
        facts.safeguards(report, sinks, &safeguards, on)?;
    }

    let denied: Vec<String> = conditions
        .iter()
        .map(|condition| {
            let not = match condition.side {
                Side::Match => "",
                Side::Unless => "not ",
            };
            (
                &condition.origin,
                format!("{not}({})", predicate(condition)),
            )
        })
        .enumerate()
        .map(|(index, (origin, term))| {
            let and = if index == 0 { "" } else { "and " };
            format!("  // {origin}\n  {and}{term}\n")
        })
        .collect();
    Ok(format!(
        "// Generated from the flow report and its rule {name}. Do not edit.
{HEAD}{facts}
function Denied using v(o: SinkObservation): Boolean pure {{
{denied}}}

{watches}temporal {clause} using t over (o: SinkObservation) clock \"observations\"
  on each (a: SinkObservation) when (not (a.kind = 0)) {{
  holds(not Denied(o))
}}
",
        facts = facts.text,
        denied = denied.concat(),
        watches = watches::lines(clause, conditions)?,
    ))
}
