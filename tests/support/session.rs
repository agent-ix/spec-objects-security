//! A reference reader of FR-061, for the tests only: it turns the events of one
//! stream into what a session over them has to report. It evaluates a rule in
//! place of the monitor; `tests/access_logging_monitor.rs` compares that with
//! `fsl monitor`.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

/// An RFC 3339 time, ordered as an instant and written as it was read.
#[derive(Clone, Debug)]
pub struct Time {
    seconds: i64,
    nanos: u32,
    pub text: String,
}

impl Time {
    pub fn parse(text: &str) -> Self {
        let field = |from: usize, to: usize| -> i64 { text[from..to].parse().expect("a number") };
        let (year, month, day) = (field(0, 4), field(5, 7), field(8, 10));
        // Days since 1970-01-01 in the Gregorian calendar, with years from March.
        let years = year - i64::from(month <= 2);
        let year_day = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
        let days =
            years * 365 + years / 4 - years / 100 + years.div_euclid(400) + year_day - 719_468;
        let rest = &text[19..];
        let zone = rest.find(['Z', '+', '-']).expect("an offset");
        let (fraction, zone) = rest.split_at(zone);
        let nanos = format!("{:0<9}", fraction.trim_start_matches('.'));
        let offset = match zone.split_at(1) {
            ("Z", _) => 0,
            (sign, offset) => {
                let minutes: i64 = offset[..2].parse::<i64>().expect("hours") * 60
                    + offset[3..].parse::<i64>().expect("minutes");
                if sign == "-" { -minutes } else { minutes }
            }
        };
        Self {
            seconds: days * 86_400
                + field(11, 13) * 3_600
                + (field(14, 16) - offset) * 60
                + field(17, 19),
            nanos: nanos.parse().expect("a fraction"),
            text: text.to_owned(),
        }
    }

    const fn instant(&self) -> (i64, u32) {
        (self.seconds, self.nanos)
    }
}

impl PartialEq for Time {
    fn eq(&self, other: &Self) -> bool {
        self.instant() == other.instant()
    }
}

impl Eq for Time {}

impl PartialOrd for Time {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Time {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.instant().cmp(&other.instant())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Access,
    Audit,
    Close,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    pub opened: Time,
    pub events: u64,
    pub accesses: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub number: u64,
    pub time: Time,
    pub kind: Kind,
    pub actor: String,
    pub item: String,
    pub classification: String,
    /// On a close only.
    pub window: Option<Window>,
}

impl Event {
    /// An event that the event schema accepts.
    pub fn read(event: &Value) -> Self {
        let sample = &event["observation"]["sample"];
        let text = |value: &Value| value.as_str().expect("a string").to_owned();
        let count = |value: &Value| value.as_u64().expect("a count");
        Self {
            number: count(&event["sequence"]),
            time: Time::parse(&text(&event["time"])),
            kind: match sample["kind"]["integer"].as_str() {
                Some("0") => Kind::Access,
                Some("1") => Kind::Audit,
                _ => Kind::Close,
            },
            actor: text(&sample["actor"]["text"]),
            item: text(&sample["item"]["text"]),
            classification: text(&sample["classification"]["text"]),
            window: event.get("window").map(|window| Window {
                opened: Time::parse(&text(&window["opened"])),
                events: count(&window["events"]),
                accesses: count(&window["accesses"]),
            }),
        }
    }
}

/// One line of a stream.
#[derive(Clone, Debug)]
pub enum Line {
    Event(Event),
    /// Damaged, against the event schema, or of another source.
    Refused,
}

/// The number of the first event at which the rule does not hold in a window,
/// given as its events and then its close.
pub type Rule = fn(&[&Event]) -> Option<u64>;

/// The rule of FR-055.
pub fn access_is_audited(window: &[&Event]) -> Option<u64> {
    window.iter().enumerate().find_map(|(at, access)| {
        let open = access.kind == Kind::Access
            && access.classification == "health"
            && !window[at..].iter().any(|audit| {
                audit.kind == Kind::Audit
                    && audit.actor == access.actor
                    && audit.item == access.item
            });
        open.then_some(access.number)
    })
}

/// What FR-061 calls for over one stream.
#[derive(Debug)]
pub struct Session {
    pub outcome: &'static str,
    pub reasons: BTreeSet<&'static str>,
    /// The first and last number of each gap.
    pub gaps: Vec<(u64, u64)>,
    /// The closes of the windows on which the rule was run.
    pub run: Vec<u64>,
    /// The close and the event of each violation.
    pub violations: Vec<(u64, u64)>,
    pub windows: usize,
    pub events: (u64, u64),
    pub subjects: (u64, u64),
    pub period: (Time, Time),
    pub covered_until: Time,
}

/// The events of `lines` that FR-061 counts as received, by number, and the
/// numbers of the conflicting events, each with the last number before it.
fn receive<'a>(
    lines: &'a [Line],
    reasons: &mut BTreeSet<&'static str>,
) -> (BTreeMap<u64, &'a Event>, Vec<(u64, u64)>) {
    let mut received: BTreeMap<u64, &Event> = BTreeMap::new();
    let mut conflicts = Vec::new();
    for line in lines {
        let Line::Event(event) = line else {
            reasons.insert("event_refused");
            continue;
        };
        let last = received.last_key_value().map_or(0, |(number, _)| *number);
        if event.number > last {
            received.insert(event.number, event);
        } else if received.get(&event.number) != Some(&event) {
            reasons.insert("sequence_conflict");
            conflicts.push((event.number, last));
        }
    }
    (received, conflicts)
}

/// The missing numbers from `first` to the last one received.
fn gaps(first: u64, received: &BTreeMap<u64, &Event>) -> Vec<(u64, u64)> {
    let mut next = first;
    let mut gaps = Vec::new();
    for number in received.keys() {
        if *number > next {
            gaps.push((next, number - 1));
        }
        next = number + 1;
    }
    gaps
}

/// Read a stream. `asked` is the period the session was asked to cover, and
/// `ended` the time at which it ended.
pub fn session(lines: &[Line], rule: Rule, asked: Option<(Time, Time)>, ended: &Time) -> Session {
    let mut reasons = BTreeSet::new();
    let (received, conflicts) = receive(lines, &mut reasons);
    let closes: Vec<(&Event, &Window)> = received
        .values()
        .filter_map(|event| Some((*event, event.window.as_ref()?)))
        .collect();

    // The first number of each range, where the window has one.
    let mut before = 0;
    let starts: Vec<Option<u64>> = closes
        .iter()
        .map(|(close, window)| {
            let floor = std::mem::replace(&mut before, close.number);
            close
                .number
                .checked_sub(window.events)
                .filter(|start| *start > floor)
        })
        .collect();

    let mut found = Vec::new();
    if let Some((first, _)) = received.first_key_value() {
        let start = starts.first().copied().flatten().unwrap_or(*first);
        found = gaps(start.min(*first), &received);
    }
    if !found.is_empty() {
        reasons.insert("sequence_gap");
    }

    let (mut run, mut violations) = (Vec::new(), Vec::new());
    let (mut events, mut subjects) = ((0, 0), (0, 0));
    let mut in_ranges = 0;
    let mut covered: Option<&Time> = None;
    let mut unbroken = true;
    let mut previous: Option<&Event> = None;
    for ((close, window), start) in closes.iter().zip(starts) {
        let follows = previous.is_none_or(|previous| {
            start == Some(previous.number + 1) && window.opened == previous.time
        });
        let mut sound = start.is_some() && follows && window.opened <= close.time;
        let mut decided = false;
        if let Some(start) = start {
            let range: Vec<&Event> = received
                .range(start..close.number)
                .map(|(_, event)| *event)
                .collect();
            let seen = range.len() as u64;
            let accesses = range
                .iter()
                .filter(|event| event.kind == Kind::Access)
                .count() as u64;
            in_ranges += range.len();
            events = (events.0 + window.events, events.1 + seen);
            subjects = (subjects.0 + window.accesses, subjects.1 + accesses);
            let whole = seen == window.events;
            sound &= !whole || accesses == window.accesses;
            let began_earlier = received
                .get(&(start - 1))
                .is_some_and(|event| event.kind != Kind::Close);
            let doubtful = conflicts.iter().any(|(number, last)| {
                (start..close.number).contains(number) && *last < close.number
            });
            decided = whole && accesses == window.accesses && !began_earlier && !doubtful;
            if decided {
                run.push(close.number);
                let of_window: Vec<&Event> = range.into_iter().chain([*close]).collect();
                violations.extend(rule(&of_window).map(|event| (close.number, event)));
            }
        }
        if !sound {
            reasons.insert("window_mismatch");
        }
        unbroken &= sound && decided;
        if unbroken {
            covered = Some(&close.time);
        }
        previous = Some(close);
    }

    let last_close = previous.map_or(0, |close| close.number);
    let closed_events = received.range(..last_close).count() + usize::from(last_close > 0);
    if closed_events != in_ranges + closes.len() {
        reasons.insert("window_mismatch");
    }
    if closes.is_empty() {
        reasons.insert("no_window");
    }
    if closed_events != received.len() {
        reasons.insert("stream_cut");
    }

    let period = asked.unwrap_or_else(|| {
        let Some((_, first)) = closes.first() else {
            return (ended.clone(), ended.clone());
        };
        let last = received.last_key_value().map(|(_, event)| &event.time);
        let end = [Some(&first.opened), previous.map(|close| &close.time), last]
            .into_iter()
            .flatten()
            .max()
            .expect("the first window opened");
        (first.opened.clone(), end.clone())
    });
    let mut covered_until = period.0.clone();
    if let (Some((_, first)), Some(last)) = (closes.first(), previous) {
        if first.opened > period.0 || last.time < period.1 {
            reasons.insert("stream_cut");
        }
        if let Some(covered) = covered
            && first.opened <= period.0
            && *covered >= period.0
        {
            covered_until = covered.clone();
        }
    }

    let outcome = if !violations.is_empty() {
        reasons.insert("rule_violated");
        "violation"
    } else if !reasons.is_empty() {
        "incomplete"
    } else if subjects == (0, 0) {
        reasons.insert("no_subject_event");
        "nothing_observed"
    } else {
        "pass"
    };
    Session {
        outcome,
        reasons,
        gaps: found,
        run,
        violations,
        windows: closes.len(),
        events,
        subjects,
        period,
        covered_until,
    }
}

impl Session {
    /// The result document, with invented digests.
    pub fn document(&self, source: &str) -> Value {
        let counts = |(expected, seen): (u64, u64)| json!({"expected": expected, "seen": seen});
        let list = |entries: &[(u64, u64)], names: [&str; 2]| -> Vec<Value> {
            entries
                .iter()
                .take(100)
                .map(|(one, two)| json!({names[0]: one, names[1]: two}))
                .collect()
        };
        json!({
            "schema": "monitoring-session-result/v1",
            "source": source,
            "period": {"start": self.period.0.text, "end": self.period.1.text},
            "covered_until": self.covered_until.text,
            "windows": self.windows,
            "events": counts(self.events),
            "subjects": counts(self.subjects),
            "gaps": {"count": self.gaps.len(), "ranges": list(&self.gaps, ["first", "last"])},
            "violations": {
                "count": self.violations.len(),
                "positions": list(&self.violations, ["window_sequence", "event_sequence"]),
            },
            "rule": {
                "authority": "agent-ix",
                "identity": "access-logging",
                "clause": "AccessIsAudited",
                "digest": format!("sha256:{}", "1".repeat(64)),
                "request_digest": format!("sha256:{}", "2".repeat(64)),
            },
            "fsl_version": "0.3.1",
            "outcome": self.outcome,
            "reasons": self.reasons,
        })
    }
}
