//! FR-061: random streams of both events, read by the reference reader and
//! compared with a model that was written from the requirement alone.
//!
//! A stream starts as what a correct source sends. Then lines are lost, repeated,
//! moved, changed or damaged. The generator knows which lines a consumer has to
//! refuse, so the reading of a line is checked too. No monitor rule is evaluated:
//! the verdict on a window is an input.

mod support;

#[path = "support/compare.rs"]
mod compare;
#[path = "support/random.rs"]
mod random;
#[path = "support/session_model.rs"]
mod session_model;

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};

use agent_ix_flow_monitor::KINDS;
use agent_ix_monitoring_contracts::{
    ENDED, EXAMPLES, Example, REQUEST, RULE, SINK_EXAMPLES, Verdict,
};
use compare::same_session;
use ix_trace_rs::trace;
use jsonschema::Validator;
use random::Random;
use serde_json::{Value, json};
use support::monitoring::{EVENT, SINK_EVENT, lines, sink_contract, validator};
use support::session::{Contract, Kind, Line, Recorded, Session, Time};

const RESULT: &str = "MonitoringSessionResultV2";
const SOURCE: &str = "ward-records";
/// The largest number that the schema of a sequence number accepts.
const MAX_SEQUENCE: u64 = 9_007_199_254_740_991;
const DAY: i64 = 4 * 86_400;

/// Quarter seconds after 2026-03-01T00:00:00Z, from one to 27 days.
type Moment = i64;

/// The time in one of five spellings. One moment always has the same one, so a
/// copy of an event is an equal event.
fn written(moment: Moment) -> String {
    let offset = [0, 60, -300, 330, -720][moment.rem_euclid(5) as usize];
    let local = moment + offset * 4 * 60;
    let (day, quarter) = (local.div_euclid(DAY) + 1, local.rem_euclid(DAY));
    let seconds = quarter / 4;
    let fraction = ["", ".25", ".5", ".750"][(quarter % 4) as usize];
    let zone = if offset == 0 {
        "Z".to_owned()
    } else {
        let sign = if offset < 0 { '-' } else { '+' };
        format!("{sign}{:02}:{:02}", offset.abs() / 60, offset.abs() % 60)
    };
    format!(
        "2026-03-{day:02}T{:02}:{:02}:{:02}{fraction}{zone}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

/// An event as the generator knows it.
#[derive(Clone, Debug)]
struct Event {
    sequence: u64,
    moment: Moment,
    /// The number of the kind in the observation. A close has `window`.
    kind: u8,
    /// Tells events with the same number apart.
    content: u64,
    window: Option<Counts>,
}

#[derive(Clone, Debug)]
struct Counts {
    opened: Moment,
    events: u64,
    /// The stated events of each kind that has a count.
    of_kind: BTreeMap<u8, u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Of {
    Access,
    Sink,
}

impl Of {
    const fn close(self) -> u8 {
        match self {
            Self::Access => 2,
            Self::Sink => 0,
        }
    }

    /// The kinds that a close has a count for.
    const fn counted(self) -> std::ops::RangeInclusive<u8> {
        match self {
            Self::Access => 0..=0,
            Self::Sink => 1..=8,
        }
    }

    fn event(self, event: &Event) -> Value {
        let text = |value: &str| json!({"kind": "string", "text": value});
        let is_close = event.window.is_some();
        let of_event = |value: &str| text(if is_close { "" } else { value });
        let kind = json!({"integer": event.kind.to_string()});
        let sample = match self {
            Self::Access => json!({
                "kind": kind,
                "actor": of_event(&format!("u{}", event.content % 3)),
                "item": of_event(&format!("r{}", event.content)),
                "action": of_event("read"),
                "classification": of_event(if event.kind == 0 { "health" } else { "" }),
            }),
            Self::Sink => json!({
                "kind": kind,
                "sink": of_event(&format!("SINK-{}", event.content)),
                "categories": {"set": if is_close || event.content.is_multiple_of(3) {
                    json!([])
                } else {
                    json!([{"integer": "0"}, {"integer": (event.content % 3).to_string()}])
                }},
                "actor_role": of_event("nurse"),
                "purpose": of_event("treatment"),
                "provider": of_event("none"),
                "region": of_event(""),
            }),
        };
        let mut document = json!({
            "schema": match self {
                Self::Access => "numbered-monitor-event/v1",
                Self::Sink => "numbered-sink-event/v1",
            },
            "source": SOURCE,
            "sequence": event.sequence,
            "time": written(event.moment),
            "observation": {"sample": sample},
        });
        if let Some(window) = &event.window {
            let count = |kind: u8| window.of_kind.get(&kind).copied().unwrap_or(0);
            let (name, counts) = match self {
                Self::Access => ("accesses", json!(count(0))),
                Self::Sink => {
                    let counts: serde_json::Map<String, Value> = (1..)
                        .zip(KINDS)
                        .map(|(kind, name)| (name.to_owned(), json!(count(kind))))
                        .collect();
                    ("writes", Value::Object(counts))
                }
            };
            document["window"] = json!({
                "opened": written(window.opened),
                "events": window.events,
                name: counts,
            });
        }
        document
    }
}

/// What makes a line one that a consumer refuses.
#[derive(Clone, Copy, Debug)]
enum Damage {
    CutShort,
    Empty,
    RepeatedMember,
    RepeatedEscapedMember,
    Second60,
    DayThatDoesNotExist,
    Fraction,
    Exponent,
    MinusZero,
    OtherSource,
    TwoObjects,
    TrailingText,
    UnpairedSurrogate,
    NotUtf8,
    UnknownKind,
    UnknownMember,
    MissingMember,
    OtherContract,
}

const DAMAGES: [Damage; 18] = [
    Damage::CutShort,
    Damage::Empty,
    Damage::RepeatedMember,
    Damage::RepeatedEscapedMember,
    Damage::Second60,
    Damage::DayThatDoesNotExist,
    Damage::Fraction,
    Damage::Exponent,
    Damage::MinusZero,
    Damage::OtherSource,
    Damage::TwoObjects,
    Damage::TrailingText,
    Damage::UnpairedSurrogate,
    Damage::NotUtf8,
    Damage::UnknownKind,
    Damage::UnknownMember,
    Damage::MissingMember,
    Damage::OtherContract,
];

impl Damage {
    fn of(self, event: &Event, of: Of) -> Vec<u8> {
        let text = of.event(event).to_string();
        let sequence = format!("\"sequence\":{}", event.sequence);
        let time = written(event.moment);
        let replace = |from: &str, to: &str| {
            assert!(text.contains(from), "{from} in {text}");
            text.replacen(from, to, 1).into_bytes()
        };
        match self {
            Self::CutShort => text.as_bytes()[..text.len() - 1].to_vec(),
            Self::Empty => Vec::new(),
            Self::RepeatedMember => replace("{", &format!("{{\"source\":\"{SOURCE}\",")),
            Self::RepeatedEscapedMember => {
                replace("{", &format!("{{\"\\u0073ource\":\"{SOURCE}\","))
            }
            Self::Second60 => replace(&time, &format!("{}60{}", &time[..17], &time[19..])),
            Self::DayThatDoesNotExist => replace(&time, &format!("2026-02-30{}", &time[10..])),
            Self::Fraction => replace(&sequence, &format!("{sequence}.0")),
            Self::Exponent => replace(&sequence, &format!("{sequence}e0")),
            Self::MinusZero => match event.window {
                Some(Counts { events: 0, .. }) => replace("\"events\":0", "\"events\":-0"),
                _ => replace(&sequence, "\"sequence\":-0"),
            },
            Self::OtherSource => replace(SOURCE, "ward-app"),
            Self::TwoObjects => [text.as_bytes(), text.as_bytes()].concat(),
            Self::TrailingText => [text.as_bytes(), b" x"].concat(),
            Self::UnpairedSurrogate => replace("\"text\":\"", "\"text\":\"\\ud800"),
            Self::NotUtf8 => {
                let mark = b"\"text\":\"";
                let at = text
                    .as_bytes()
                    .windows(mark.len())
                    .position(|it| it == mark);
                let mut bytes = text.into_bytes();
                bytes.insert(at.expect("a text") + mark.len(), 0xff);
                bytes
            }
            Self::UnknownKind => replace(
                &format!("\"kind\":{{\"integer\":\"{}\"}}", event.kind),
                "\"kind\":{\"integer\":\"9\"}",
            ),
            Self::UnknownMember => replace("{", "{\"device\":\"d1\","),
            Self::MissingMember => replace(&format!("\"source\":\"{SOURCE}\","), ""),
            Self::OtherContract => {
                let other = match of {
                    Of::Access => Of::Sink,
                    Of::Sink => Of::Access,
                };
                let event = Event {
                    kind: 1,
                    window: None,
                    ..event.clone()
                };
                other.event(&event).to_string().into_bytes()
            }
        }
    }
}

#[derive(Clone, Debug)]
struct Shown {
    event: Event,
    damage: Option<Damage>,
    /// Written with spaces between its members.
    spaced: bool,
}

impl Shown {
    fn text(&self, of: Of) -> Vec<u8> {
        match self.damage {
            Some(damage) => damage.of(&self.event, of),
            None if self.spaced => {
                let text = of.event(&self.event).to_string();
                format!(" {}\t", text.replace("\":", "\" : ").replace(",\"", ", \"")).into_bytes()
            }
            None => of.event(&self.event).to_string().into_bytes(),
        }
    }

    /// Whether a consumer has to refuse the line.
    fn is_refused(&self) -> bool {
        let window = self.event.window.as_ref();
        self.damage.is_some()
            || window
                .is_some_and(|it| it.events == 0 && it.of_kind.values().any(|count| *count > 0))
    }
}

#[derive(Clone, Debug)]
struct Case {
    of: Of,
    kinds: BTreeSet<u8>,
    lines: Vec<Shown>,
    asked: Option<(Moment, Moment)>,
    /// What decides the verdict on the window of a close.
    verdicts: u64,
}

impl Case {
    fn contract(&self) -> Contract {
        match self.of {
            Of::Access => Contract::Access,
            Of::Sink => Contract::Sink(self.kinds.iter().copied().collect()),
        }
    }

    fn asked(&self) -> Option<(Time, Time)> {
        let time = |moment| Time::parse(&written(moment));
        self.asked.map(|(start, end)| (time(start), time(end)))
    }
}

/// What a correct source sends, for up to five windows.
fn correct(random: &mut Random, of: Of) -> Case {
    let kinds: BTreeSet<u8> = match of {
        Of::Access => BTreeSet::from([0]),
        Of::Sink => {
            let first = 1 + random.below(8) as u8;
            let more: Vec<u8> = (1..=8).filter(|_| random.one_in(4)).collect();
            more.into_iter().chain([first]).collect()
        }
    };
    let mut sequence = match random.below(4) {
        0 => 1,
        1 => MAX_SEQUENCE - 1000,
        _ => 1 + random.below(60),
    };
    let mut moment = DAY + random.below(10 * DAY as u64) as i64;
    let mut lines = Vec::new();
    let is_quiet = random.one_in(6);
    for _ in 0..=random.below(5) {
        let opened = moment;
        let mut of_kind: BTreeMap<u8, u64> = BTreeMap::new();
        let events = random.below(5);
        for _ in 0..events {
            moment += random.below(500) as i64;
            let kind = match of {
                Of::Access if is_quiet => 1,
                Of::Access => random.below(2) as u8,
                Of::Sink => 1 + random.below(8) as u8,
            };
            if of.counted().contains(&kind) {
                *of_kind.entry(kind).or_default() += 1;
            }
            lines.push(Event {
                sequence,
                moment,
                kind,
                content: random.below(9),
                window: None,
            });
            sequence += 1;
        }
        moment += 1 + random.below(500) as i64;
        lines.push(Event {
            sequence,
            moment,
            kind: of.close(),
            content: 0,
            window: Some(Counts {
                opened,
                events,
                of_kind,
            }),
        });
        sequence += 1;
    }
    Case {
        of,
        kinds,
        lines: lines
            .into_iter()
            .map(|event| Shown {
                event,
                damage: None,
                spaced: random.one_in(3),
            })
            .collect(),
        asked: None,
        verdicts: random.next(),
    }
}

/// A value one or two up or down, and not below `least`.
fn nudged(random: &mut Random, value: u64, least: u64) -> u64 {
    let by = 1 + random.below(2);
    if random.one_in(2) {
        value.saturating_sub(by).max(least)
    } else {
        value + by
    }
}

/// Changes what one window close states.
fn misstate(random: &mut Random, case: &mut Case) {
    let closes: Vec<usize> = (0..case.lines.len())
        .filter(|at| case.lines[*at].event.window.is_some())
        .collect();
    if closes.is_empty() {
        return;
    }
    let close = &mut case.lines[*random.pick(&closes)].event;
    let sequence = close.sequence;
    let window = close.window.as_mut().expect("a close");
    match random.below(5) {
        0 => window.events = nudged(random, window.events, 0),
        1 => window.events = (sequence + random.below(3)).min(MAX_SEQUENCE),
        2 => window.opened += random.below(3000) as i64 - 1500,
        _ => {
            let kinds: Vec<u8> = case.of.counted().collect();
            let count = window.of_kind.entry(*random.pick(&kinds)).or_default();
            *count = nudged(random, *count, 0);
        }
    }
}

/// Does one thing to the stream that a source, a transport or a restart can do.
fn disturb(random: &mut Random, case: &mut Case) {
    if case.lines.is_empty() {
        return;
    }
    let at = random.index(case.lines.len());
    match random.below(14) {
        0 | 1 => {
            case.lines.remove(at);
        }
        2 => {
            // A copy of a line, right after it or later.
            let mut copy = case.lines[at].clone();
            copy.spaced = !copy.spaced;
            let to = at + 1 + random.index(case.lines.len() - at);
            case.lines.insert(to, copy);
        }
        3 => {
            let other = random.index(case.lines.len());
            case.lines.swap(at, other);
        }
        4 | 5 => case.lines[at].damage = Some(*random.pick(&DAMAGES)),
        6 => {
            // A jump in the numbers, as after a restart.
            let by = 1 + random.below(3);
            for line in &mut case.lines[at..] {
                line.event.sequence += by;
            }
        }
        7 => {
            let sequence = &mut case.lines[at].event.sequence;
            *sequence = nudged(random, *sequence, 1);
        }
        8 => {
            // A number used twice, with another content.
            let mut other = case.lines[at].clone();
            other.event.content += 1 + random.below(3);
            if other.event.window.is_some() {
                other.event.moment += 1;
            }
            let to = random.index(case.lines.len() + 1);
            case.lines.insert(to, other);
        }
        9 => case.lines.truncate(at),
        10 => {
            // Time that no window holds, or a clock that was set back.
            let by = random.below(4000) as i64 - 1500;
            for line in &mut case.lines[at..] {
                line.event.moment += by;
                if let Some(window) = &mut line.event.window
                    && random.one_in(2)
                {
                    window.opened += by;
                }
            }
        }
        _ => misstate(random, case),
    }
}

/// Asks for a period, most often one that begins or ends at a close.
fn ask(random: &mut Random, case: &mut Case) {
    let mut moments: Vec<Moment> = Vec::new();
    for line in &case.lines {
        if let Some(window) = &line.event.window {
            moments.extend([window.opened, line.event.moment]);
        }
    }
    if moments.is_empty() {
        return;
    }
    let one =
        |random: &mut Random| random.pick(&moments) + random.pick(&[0, 0, 0, -1, 1, -700, 700]);
    let (start, end) = (one(random), one(random));
    case.asked = Some((start.min(end), start.max(end)));
}

fn either(random: &mut Random) -> Of {
    if random.one_in(2) {
        Of::Access
    } else {
        Of::Sink
    }
}

fn random_case(seed: u64) -> Case {
    let mut random = Random::new(seed);
    let of = either(&mut random);
    let mut case = correct(&mut random, of);
    for _ in 0..random.below(4) {
        disturb(&mut random, &mut case);
    }
    if random.one_in(2) {
        ask(&mut random, &mut case);
    }
    case
}

struct Schemas {
    access: Validator,
    sink: Validator,
    result: Validator,
}

impl Schemas {
    fn new() -> Self {
        Self {
            access: validator(EVENT),
            sink: validator(SINK_EVENT),
            result: validator(RESULT),
        }
    }

    const fn events(&self, of: Of) -> &Validator {
        match of {
            Of::Access => &self.access,
            Of::Sink => &self.sink,
        }
    }
}

/// Whether the reader took out of a line what the generator put into it.
fn is_as_written(event: &Event, found: &support::session::Event, kinds: &BTreeSet<u8>) -> bool {
    let time = |moment| Time::parse(&written(moment));
    let kind = match &event.window {
        Some(_) => Kind::Close,
        None if kinds.contains(&event.kind) => Kind::Subject(event.kind),
        None => Kind::Other,
    };
    let window = match (&event.window, &found.window) {
        (None, None) => true,
        (Some(window), Some(found)) => {
            let count = |kind: &u8| window.of_kind.get(kind).copied().unwrap_or(0);
            let subjects: BTreeMap<u8, u64> =
                kinds.iter().map(|kind| (*kind, count(kind))).collect();
            found.opened == time(window.opened)
                && found.events == window.events
                && found.subjects == subjects
        }
        _ => false,
    };
    window
        && found.number == event.sequence
        && found.time == time(event.moment)
        && found.kind == kind
}

/// Reads each line. It is an error when the reader refuses a line that it has to
/// accept, the reverse, or takes something else out of an event than was written.
fn read(case: &Case, schemas: &Schemas) -> Result<Vec<Line>, String> {
    let contract = case.contract();
    let accepts = schemas.events(case.of);
    let mut lines = Vec::new();
    for shown in &case.lines {
        let text = shown.text(case.of);
        let line = Line::read(&text, SOURCE, &contract, |event| accepts.is_valid(event));
        let fault = match (&line, shown.is_refused()) {
            (Line::Refused, true) => None,
            (Line::Refused, false) => Some("refused"),
            (Line::Event(_), true) => Some("accepted"),
            (Line::Event(found), false) => (!is_as_written(&shown.event, found, &case.kinds))
                .then_some("read as another event"),
        };
        if let Some(fault) = fault {
            let text = String::from_utf8_lossy(&text);
            return Err(format!("{fault}: {:?} {text}", shown.damage));
        }
        lines.push(line);
    }
    Ok(lines)
}

/// The verdict on a window, given as its numbers. Most windows hold.
fn verdict(case: &Case, window: &[u64]) -> Verdict {
    let (close, events) = window.split_last().expect("the close");
    let mut random = Random::new(case.verdicts ^ close);
    match random.below(12) {
        0 => Verdict::Undecided,
        1 => Verdict::Violated {
            event_sequence: None,
        },
        2 if !events.is_empty() => Verdict::Violated {
            event_sequence: Some(*random.pick(events)),
        },
        _ => Verdict::Holds,
    }
}

fn check(case: &Case, schemas: &Schemas) -> Result<Session, String> {
    catch_unwind(AssertUnwindSafe(|| {
        let lines = read(case, schemas)?;
        let ended = Time::parse(ENDED);
        let found = same_session(&lines, &case.contract(), case.asked(), &ended, |window| {
            verdict(case, window)
        })?;
        let document = document(case.of, &case.contract(), &found);
        match schemas.result.validate(&document) {
            Ok(()) => Ok(found),
            Err(error) => Err(format!("the result is refused: {error}: {document}")),
        }
    }))
    .unwrap_or_else(|_| Err("panicked".to_owned()))
}

/// The result document of a session over the events of `of`, under an exported rule
/// for that event.
fn document(of: Of, contract: &Contract, session: &Session) -> Value {
    let (rule, request) = match of {
        Of::Access => (RULE, REQUEST),
        Of::Sink => (SINK_EXAMPLES[0].rule, SINK_EXAMPLES[0].request),
    };
    session.document(Recorded {
        source: SOURCE,
        contract,
        rule,
        request,
    })
}

/// The case without each line that the failure does not need.
fn smallest(mut case: Case, fails: impl Fn(&Case) -> bool) -> Case {
    let mut at = 0;
    while at < case.lines.len() {
        let mut smaller = case.clone();
        smaller.lines.remove(at);
        if fails(&smaller) {
            case = smaller;
        } else {
            at += 1;
        }
    }
    case
}

#[track_caller]
fn assert_same(seed: u64, schemas: &Schemas) -> (Of, Session) {
    let case = random_case(seed);
    let why = match check(&case, schemas) {
        Ok(session) => return (case.of, session),
        Err(why) => why,
    };
    let case = smallest(case, |case| check(case, schemas).is_err());
    let why = check(&case, schemas).err().unwrap_or(why);
    let text: Vec<String> = case
        .lines
        .iter()
        .map(|line| String::from_utf8_lossy(&line.text(case.of)).into_owned())
        .collect();
    panic!(
        "seed {seed}: {why}\nasked {:?}\n{}",
        case.asked(),
        text.join("\n")
    );
}

/// How often each outcome and reason came up.
#[derive(Default, Debug)]
struct Reached(BTreeMap<String, u32>);

impl Reached {
    fn add(&mut self, of: Of, session: &Session) {
        let mut add = |name: String| *self.0.entry(format!("{of:?} {name}")).or_default() += 1;
        add(session.outcome.to_owned());
        for reason in &session.reasons {
            add((*reason).to_owned());
            if session.reasons.len() == 1 {
                add(format!("{reason} alone"));
            }
        }
        if session.gaps.len() > 1 {
            add("two gaps".to_owned());
        }
    }
}

#[test]
#[trace(
    "FR-061-AC-6",
    "FR-061-AC-15",
    "FR-061-AC-16",
    "FR-061-AC-17",
    "FR-061-AC-18"
)]
fn a_random_stream_gives_the_session_that_the_model_gives() {
    let schemas = Schemas::new();
    let mut reached = Reached::default();
    for seed in 0..6_000 {
        let (of, session) = assert_same(seed, &schemas);
        reached.add(of, &session);
    }
    // The comparison says nothing about a rule that no stream reached.
    for of in [Of::Access, Of::Sink] {
        for (name, least) in [
            ("pass", 50),
            ("nothing_observed", 10),
            ("violation", 50),
            ("incomplete", 50),
            ("two gaps", 5),
            ("sequence_gap alone", 5),
            ("sequence_conflict", 10),
            ("event_refused alone", 5),
            ("window_mismatch alone", 5),
            ("stream_cut alone", 5),
            ("no_window alone", 1),
            ("verdict_undecided alone", 5),
        ] {
            let times = reached.0.get(&format!("{of:?} {name}")).copied();
            assert!(times.unwrap_or(0) >= least, "{of:?} {name}: {reached:#?}");
        }
    }
}

#[test]
#[trace("FR-061-AC-6")]
fn the_window_after_an_event_in_no_range_is_not_covered() {
    let schemas = Schemas::new();
    let line = |sequence, moment, window: Option<Counts>| Shown {
        event: Event {
            sequence,
            moment,
            kind: if window.is_none() {
                0
            } else {
                Of::Access.close()
            },
            content: 0,
            window,
        },
        damage: None,
        spaced: false,
    };
    let (opened, closed) = (DAY + 4, DAY + 16);
    // Event 1 is in no range: the close states one event, number 3, and 2 is lost.
    // It can be of this window from the time the window opened, and not before.
    for (stray, covered) in [(opened - 1, closed), (opened, opened), (opened + 1, opened)] {
        let close = Counts {
            opened,
            events: 1,
            of_kind: BTreeMap::from([(0, 1)]),
        };
        let case = Case {
            of: Of::Access,
            kinds: BTreeSet::from([0]),
            lines: vec![
                line(1, stray, None),
                line(3, opened + 4, None),
                line(4, closed, Some(close)),
            ],
            asked: None,
            verdicts: 0,
        };
        let read = read(&case, &schemas).expect("the lines are read as written");
        let ended = Time::parse(ENDED);
        let session = same_session(&read, &case.contract(), None, &ended, |_| Verdict::Holds)
            .expect("the model gives the same");
        assert!(session.reasons.contains("window_mismatch"), "{session:?}");
        assert_eq!(
            session.covered_until,
            Time::parse(&written(covered)),
            "the event at {stray}"
        );
    }
}

/// A session over the period that the stream covers is not good after any loss.
/// This needs no model: the unchanged stream is good, and the changed one is not.
#[test]
#[trace("FR-061-AC-13")]
fn no_lost_late_or_damaged_line_leaves_a_good_session() {
    let schemas = Schemas::new();
    let is_good = |session: &Session| ["pass", "nothing_observed"].contains(&session.outcome);
    let judge = |seed: u64, case: &Case| {
        let lines = read(case, &schemas).unwrap_or_else(|why| panic!("seed {seed}: {why}"));
        let ended = Time::parse(ENDED);
        same_session(&lines, &case.contract(), case.asked(), &ended, |_| {
            Verdict::Holds
        })
        .unwrap_or_else(|why| panic!("seed {seed}: {why}"))
    };
    let (mut passes, mut quiet) = (0, 0);
    for seed in 0..3_000 {
        let mut random = Random::new(seed);
        let of = either(&mut random);
        let mut case = correct(&mut random, of);
        let first = case.lines.iter().find_map(|line| line.event.window.clone());
        let last = case.lines.last().expect("a close").event.moment;
        case.asked = Some((first.expect("a close").opened, last));
        let whole = judge(seed, &case);
        assert!(is_good(&whole), "seed {seed}: {whole:#?}\n{case:#?}");
        if whole.outcome == "pass" {
            passes += 1;
        } else {
            quiet += 1;
        }
        let at = random.index(case.lines.len());
        let mut changed = case.clone();
        match random.below(3) {
            0 => {
                // One line and up to two more.
                changed.lines.remove(at);
                for _ in 0..random.below(3) {
                    if !changed.lines.is_empty() {
                        let more = random.index(changed.lines.len());
                        changed.lines.remove(more);
                    }
                }
            }
            1 => changed.lines[at].damage = Some(*random.pick(&DAMAGES)),
            _ if case.lines.len() > 1 => {
                let line = changed.lines.remove(at);
                let to = (at + 1 + random.index(case.lines.len() - 1)) % case.lines.len();
                changed.lines.insert(to, line);
            }
            _ => continue,
        }
        let found = judge(seed, &changed);
        assert!(!is_good(&found), "seed {seed}: {found:#?}\n{changed:#?}");
    }
    assert!(passes > 500 && quiet > 100, "{passes} {quiet}");
}

/// The lists of a result stop at 100 entries and its counts do not.
#[test]
#[trace("FR-061-AC-9")]
fn more_than_a_hundred_gaps_and_violations_are_counted_and_not_all_listed() {
    let schemas = Schemas::new();
    let mut lines = Vec::new();
    for window in 0..130 {
        // The close of a window whose one event is lost, then that of an empty one.
        for (offset, events) in [(2, 1), (3, 0)] {
            let sequence = window * 3 + offset;
            let moment = DAY + sequence as i64;
            lines.push(Shown {
                event: Event {
                    sequence,
                    moment,
                    kind: Of::Access.close(),
                    content: 0,
                    window: Some(Counts {
                        opened: moment - 1,
                        events,
                        of_kind: BTreeMap::new(),
                    }),
                },
                damage: None,
                spaced: false,
            });
        }
    }
    let case = Case {
        of: Of::Access,
        kinds: BTreeSet::from([0]),
        lines,
        asked: None,
        verdicts: 0,
    };
    let read = read(&case, &schemas).expect("the lines are read as written");
    let ended = Time::parse(ENDED);
    let session = same_session(&read, &case.contract(), None, &ended, |_| {
        Verdict::Violated {
            event_sequence: None,
        }
    })
    .expect("the model gives the same");
    let document = document(case.of, &case.contract(), &session);
    schemas.result.validate(&document).expect("a valid result");
    for (member, list) in [("gaps", "ranges"), ("violations", "positions")] {
        assert_eq!(document[member]["count"], 130, "{member}");
        let listed = document[member][list].as_array().expect("a list");
        assert_eq!(listed.len(), 100, "{member}");
    }
    assert_eq!(document["gaps"]["ranges"][99]["first"], 298);
    let last = &document["violations"]["positions"][99];
    assert_eq!(last["window_sequence"], 300);
}

/// The exported examples are what the users of the crate test against, so their
/// answers are compared with the model and not only with the reference reader.
#[test]
#[trace("FR-061-AC-6", "FR-061-AC-17")]
fn the_model_gives_the_expected_session_of_every_exported_example() {
    let compare = |example: &Example, contract: &Contract, events: &Validator| {
        let name = example.name;
        let lines = lines(events, example, contract);
        let asked = example
            .asked
            .map(|(start, end)| (Time::parse(start), Time::parse(end)));
        let ended = Time::parse(ENDED);
        let found = same_session(&lines, contract, asked, &ended, |window| {
            let recorded = example
                .verdicts
                .iter()
                .find(|it| Some(&it.window_sequence) == window.last());
            recorded.expect("a recorded verdict").verdict
        })
        .unwrap_or_else(|why| panic!("{name}: {why}"));
        let expected = &example.expected;
        let run: Vec<u64> = example
            .verdicts
            .iter()
            .map(|it| it.window_sequence)
            .collect();
        assert_eq!(found.run, run, "{name}");
        assert_eq!(found.outcome, expected.outcome, "{name}");
        let reasons: BTreeSet<&str> = expected.reasons.iter().copied().collect();
        assert_eq!(found.reasons, reasons, "{name}");
        assert_eq!(found.gaps, expected.gaps, "{name}");
        assert_eq!(found.violations, expected.violations, "{name}");
        let covered = Time::parse(expected.covered_until);
        assert_eq!(found.covered_until, covered, "{name}");
    };
    let events = validator(EVENT);
    for example in EXAMPLES {
        compare(example, &Contract::Access, &events);
    }
    let events = validator(SINK_EVENT);
    for sink in SINK_EXAMPLES {
        compare(&sink.example, &sink_contract(sink.request), &events);
    }
}
