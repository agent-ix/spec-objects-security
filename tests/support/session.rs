//! A reader of the session rules of FR-061, for the tests only: it turns the
//! events of one stream into what a session over them has to report. It
//! evaluates no rule. The caller gives the verdict of each window it runs.

use std::collections::{BTreeMap, BTreeSet};

use agent_ix_flow_monitor::{CATEGORIES, KINDS, Watches, kinds, watches};
use agent_ix_monitoring_contracts::Verdict;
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

    /// Whether a time that the schema accepts has a day of its month and no second 60.
    fn is_real(text: &str) -> bool {
        let field = |from: usize, to: usize| -> u32 { text[from..to].parse().expect("a number") };
        let year = field(0, 4);
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let days = match field(5, 7) {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        field(8, 10) <= days && field(17, 19) < 60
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

/// The one event contract of a session, and which of its events are subject events.
#[derive(Clone, Debug)]
pub enum Contract {
    /// `numbered-monitor-event/v1`: the accesses.
    Access,
    /// `numbered-sink-event/v1`: the writes of these kinds.
    Sink(Vec<u8>),
    /// `numbered-reading-event/v1`: the readings.
    Reading,
}

impl Contract {
    /// None for a clause name without kinds, which a tool has to refuse.
    pub fn of_sink_clause(clause: &str) -> Option<Self> {
        kinds(clause).map(Self::Sink)
    }

    /// `record` in the result.
    const fn record(&self) -> &'static str {
        match self {
            Self::Access => "numbered-monitor-event/v1",
            Self::Sink(_) => "numbered-sink-event/v1",
            Self::Reading => "numbered-reading-event/v1",
        }
    }

    /// What a subject event states for the `watches` lines. An access has one category,
    /// or none.
    fn stated_by(&self, observation: &Value) -> Stated {
        let sample = &observation["sample"];
        let index = |entry: &Value| -> usize {
            let integer = entry["integer"].as_str().expect("a category");
            integer.parse().expect("a number")
        };
        match self {
            Self::Access => Stated::Categories(
                CATEGORIES
                    .into_iter()
                    .filter(|known| sample["classification"]["text"] == *known)
                    .collect(),
            ),
            Self::Sink(_) => {
                let set = sample["categories"]["set"].as_array().expect("a set");
                Stated::Categories(set.iter().map(|entry| CATEGORIES[index(entry)]).collect())
            }
            Self::Reading => {
                let values = sample.as_object().expect("a sample").iter();
                let integers = values.filter(|(name, _)| *name != "kind");
                let integers = integers.filter_map(|(name, value)| {
                    let integer = value["integer"].as_str()?;
                    Some((name.clone(), integer.parse().expect("an integer")))
                });
                Stated::Integers(integers.collect())
            }
        }
    }

    fn kind(&self, integer: &str) -> Kind {
        match self {
            Self::Access if integer == "0" => Kind::Subject(0),
            Self::Access if integer == "2" => Kind::Close,
            Self::Sink(_) | Self::Reading if integer == "0" => Kind::Close,
            Self::Reading if integer == "1" => Kind::Subject(0),
            Self::Reading => Kind::Fault,
            Self::Sink(kinds) => kinds
                .iter()
                .find(|kind| kind.to_string() == integer)
                .map_or(Kind::Other, |kind| Kind::Subject(*kind)),
            Self::Access => Kind::Other,
        }
    }

    /// The subject events of each kind that a close states.
    fn stated(&self, window: &Value) -> BTreeMap<u8, u64> {
        let count = |value: &Value| value.as_u64().expect("a count");
        match self {
            Self::Access => BTreeMap::from([(0, count(&window["accesses"]))]),
            Self::Reading => BTreeMap::from([(0, count(&window["readings"]))]),
            Self::Sink(kinds) => kinds
                .iter()
                .map(|kind| {
                    let stated = &window["writes"][KINDS[usize::from(*kind) - 1]];
                    (*kind, count(stated))
                })
                .collect(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A subject event, with its kind in the event.
    Subject(u8),
    Other,
    Close,
    /// Something that the source states about its readings. It is in no window.
    Fault,
}

/// What a subject event states for the `watches` lines of a rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stated {
    Categories(Vec<&'static str>),
    /// The integers of a reading, by name.
    Integers(BTreeMap<String, i64>),
}

impl Stated {
    /// Whether a clause with these lines is about the event.
    fn is_watched(&self, lines: &Watches) -> bool {
        match self {
            Self::Categories(categories) => lines.is_watched(categories),
            Self::Integers(integers) => {
                lines.is_reading_watched(|name| integers.get(name).copied())
            }
        }
    }

    /// An access or a write without a category. A reading has none to state.
    fn is_unclassified(&self) -> bool {
        matches!(self, Self::Categories(categories) if categories.is_empty())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    pub opened: Time,
    pub events: u64,
    /// The subject events of each kind of the rule.
    pub subjects: BTreeMap<u8, u64>,
    /// The counts of a sink event by kind. Two closes that differ in one conflict.
    pub writes: Value,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub number: u64,
    pub time: Time,
    pub kind: Kind,
    /// On a subject event only.
    pub stated: Option<Stated>,
    /// The cause that a fault states.
    pub fault: Option<String>,
    /// Whether it is an event of `numbered-reading-event/v1`.
    pub is_reading: bool,
    /// What the event holds for the monitor.
    pub observation: Value,
    /// On a close only.
    pub window: Option<Window>,
}

impl Event {
    /// An event that the event schema accepts.
    pub fn read(event: &Value, contract: &Contract) -> Self {
        let text = |value: &Value| value.as_str().expect("a string").to_owned();
        let count = |value: &Value| value.as_u64().expect("a count");
        let kind = contract.kind(&text(&event["observation"]["sample"]["kind"]["integer"]));
        let is_subject = matches!(kind, Kind::Subject(_));
        Self {
            number: count(&event["sequence"]),
            time: Time::parse(&text(&event["time"])),
            kind,
            stated: is_subject.then(|| contract.stated_by(&event["observation"])),
            fault: event.get("fault").map(|fault| text(&fault["cause"])),
            is_reading: matches!(contract, Contract::Reading),
            observation: event["observation"].clone(),
            window: event.get("window").map(|window| Window {
                opened: Time::parse(&text(&window["opened"])),
                events: count(&window["events"]),
                subjects: contract.stated(window),
                writes: window["writes"].clone(),
            }),
        }
    }
}

/// One line of a stream.
#[derive(Clone, Debug)]
pub enum Line {
    Event(Box<Event>),
    /// Damaged, against the event schema, or of another source.
    Refused,
}

impl Line {
    /// Read one line. `accepts` applies the event schema.
    pub fn read(
        text: &[u8],
        source: &str,
        contract: &Contract,
        accepts: impl Fn(&Value) -> bool,
    ) -> Self {
        serde_json::from_slice::<Value>(text)
            .ok()
            .filter(|event| {
                written_members(text) == members(event)
                    && has_plain_integers(event)
                    && accepts(event)
                    && event["source"] == source
                    && [&event["time"], &event["window"]["opened"]]
                        .into_iter()
                        .filter_map(Value::as_str)
                        .all(Time::is_real)
            })
            .map_or(Self::Refused, |event| {
                Self::Event(Box::new(Event::read(&event, contract)))
            })
    }
}

/// The members of a JSON text: the colons outside its strings. `Value` keeps one
/// of two members with the same name, so it has fewer when one is repeated.
fn written_members(text: &[u8]) -> usize {
    let (mut found, mut in_string, mut escaped) = (0, false, false);
    for byte in text {
        match byte {
            _ if escaped => escaped = false,
            b'\\' if in_string => escaped = true,
            b'"' => in_string = !in_string,
            b':' if !in_string => found += 1,
            _ => {}
        }
    }
    found
}

fn members(value: &Value) -> usize {
    match value {
        Value::Object(object) => object.len() + object.values().map(members).sum::<usize>(),
        Value::Array(entries) => entries.iter().map(members).sum(),
        _ => 0,
    }
}

/// No number is written as `-0` or with a fraction or an exponent.
fn has_plain_integers(value: &Value) -> bool {
    match value {
        Value::Object(object) => object.values().all(has_plain_integers),
        Value::Array(entries) => entries.iter().all(has_plain_integers),
        Value::Number(number) => number.is_u64(),
        _ => true,
    }
}

/// The period that a session is asked to cover.
#[derive(Clone, Debug)]
pub struct Asked {
    start: Time,
    end: Time,
}

impl Asked {
    /// None for an end before the start, which a tool has to refuse.
    pub fn new(start: Time, end: Time) -> Option<Self> {
        (start <= end).then_some(Self { start, end })
    }
}

/// What FR-061 calls for over one stream.
#[derive(Debug, PartialEq, Eq)]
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
    /// The first number of the session and that of the last window close, with the
    /// times at which the first window opened and the last one closed.
    pub span: Option<((u64, u64), (Time, Time))>,
    /// The time of each subject event that was seen, and what it states.
    pub seen: Vec<(Time, Stated)>,
    /// The causes of the faults received.
    pub faults: BTreeSet<String>,
    /// The lines taken, the one that ends the session included.
    pub lines: usize,
}

/// What a result says beside what is in the events.
#[derive(Clone, Copy, Debug)]
pub struct Recorded<'a> {
    pub source: &'a str,
    pub contract: &'a Contract,
    pub rule: &'a str,
    /// The monitor request for `rule`.
    pub request: &'a str,
}

/// What a session takes from the lines of a stream.
struct Received<'a> {
    /// The events that FR-061 counts as received, by number.
    events: BTreeMap<u64, &'a Event>,
    /// The numbers of the conflicting events, each with the last number before it.
    conflicts: Vec<(u64, u64)>,
    /// The number of lines taken.
    taken: usize,
    /// The numbers missing before the event that shows that no further fault follows
    /// the close that ended a session over readings (FR-067).
    lost_after_end: Option<(u64, u64)>,
}

/// The session ends at the first window close received that is not before `end`. Over
/// readings it also takes the faults that directly follow that close.
fn receive<'a>(
    lines: &'a [Line],
    end: Option<&Time>,
    reasons: &mut BTreeSet<&'static str>,
) -> Received<'a> {
    let mut received: BTreeMap<u64, &Event> = BTreeMap::new();
    let mut conflicts = Vec::new();
    let mut taken = 0;
    let mut ended = false;
    let mut lost_after_end = None;
    for line in lines {
        if ended && let Line::Event(event) = line {
            let last = received.last_key_value().map_or(0, |(number, _)| *number);
            if event.number > last && event.kind != Kind::Fault {
                if event.number > last + 1 {
                    reasons.insert("sequence_gap");
                    lost_after_end = Some((last + 1, event.number - 1));
                }
                break;
            }
        }
        taken += 1;
        let Line::Event(event) = line else {
            reasons.insert("event_refused");
            continue;
        };
        let event: &'a Event = event;
        let last = received.last_key_value().map_or(0, |(number, _)| *number);
        if event.number > last {
            received.insert(event.number, event);
            if event.window.is_some() && end.is_some_and(|end| event.time >= *end) {
                if !event.is_reading {
                    break;
                }
                ended = true;
            }
        } else if received.get(&event.number) != Some(&event) {
            reasons.insert("sequence_conflict");
            conflicts.push((event.number, last));
        }
    }
    Received {
        events: received,
        conflicts,
        taken,
        lost_after_end,
    }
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
/// `ended` the time at which it ended. `verdict` gives the verdict on a window,
/// which it gets as its events and then its close. It is asked for each window
/// that FR-061 lets the rule run on, and for no other.
pub fn session(
    lines: &[Line],
    asked: Option<Asked>,
    ended: &Time,
    mut verdict: impl FnMut(&[&Event]) -> Verdict,
) -> Session {
    let mut reasons = BTreeSet::new();
    let end = asked.as_ref().map(|asked| &asked.end);
    let Received {
        events: received,
        conflicts,
        taken,
        lost_after_end,
    } = receive(lines, end, &mut reasons);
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
    let mut span = None;
    if let Some((first, _)) = received.first_key_value() {
        let start = starts.first().copied().flatten().unwrap_or(*first);
        // The search for gaps begins with the lower of the two.
        found = gaps(start.min(*first), &received);
        if let (Some((_, opening)), Some((last, _))) = (closes.first(), closes.last()) {
            let times = (opening.opened.clone(), last.time.clone());
            span = Some(((start, last.number), times));
        }
    }
    found.extend(lost_after_end);
    if !found.is_empty() {
        reasons.insert("sequence_gap");
    }

    let (mut run, mut violations) = (Vec::new(), Vec::new());
    let (mut events, mut subjects) = ((0, 0), (0, 0));
    let mut of_subjects = Vec::new();
    let mut in_ranges = 0;
    let mut covered: Option<&Time> = None;
    let mut unbroken = true;
    let mut previous: Option<&Event> = None;
    for ((close, window), start) in closes.iter().zip(starts) {
        let follows = previous.is_none_or(|previous| {
            start == Some(previous.number + 1) && window.opened == previous.time
        });
        let since = previous.map_or(0, |previous| previous.number);
        let after_fault = received
            .range(since..close.number)
            .any(|(_, event)| event.kind == Kind::Fault);
        let mut sound = start.is_some() && follows && !after_fault && window.opened <= close.time;
        let mut decided = false;
        if let Some(start) = start {
            let range: Vec<&Event> = received
                .range(start..close.number)
                .map(|(_, event)| *event)
                .filter(|event| event.kind != Kind::Fault)
                .collect();
            let seen = range.len() as u64;
            let mut of_rule: BTreeMap<u8, u64> =
                window.subjects.keys().map(|kind| (*kind, 0)).collect();
            for event in &range {
                if let Kind::Subject(kind) = event.kind {
                    *of_rule.entry(kind).or_default() += 1;
                    let stated = event.stated.clone().expect("a subject event");
                    of_subjects.push((event.time.clone(), stated));
                }
            }
            let total = |subjects: &BTreeMap<u8, u64>| subjects.values().sum::<u64>();
            in_ranges += range.len();
            events = (events.0 + window.events, events.1 + seen);
            subjects = (
                subjects.0 + total(&window.subjects),
                subjects.1 + total(&of_rule),
            );
            let whole = seen == window.events;
            sound &= !whole || of_rule == window.subjects;
            let began_earlier = received
                .get(&(start - 1))
                .is_some_and(|event| !matches!(event.kind, Kind::Close | Kind::Fault));
            let doubtful = conflicts.iter().any(|(number, last)| {
                (start..close.number).contains(number) && *last < close.number
            });
            decided = whole && of_rule == window.subjects && !began_earlier && !doubtful;
            if decided {
                run.push(close.number);
                let of_window: Vec<&Event> = range.into_iter().chain([*close]).collect();
                match verdict(&of_window) {
                    Verdict::Holds => {}
                    Verdict::Refused => {
                        reasons.insert("monitor_failed");
                        decided = false;
                    }
                    Verdict::Violated { event_sequence } => {
                        violations.push((close.number, event_sequence.unwrap_or(close.number)));
                    }
                    Verdict::Undecided => {
                        reasons.insert("verdict_undecided");
                        decided = false;
                    }
                }
            }
        }
        if !sound {
            reasons.insert("window_mismatch");
        }
        // Over readings, a fault about a reading of this window follows its close, and
        // a missing next number can have been one.
        let next = close.number + 1;
        let doubted_after = close.is_reading
            && (received
                .range(next..)
                .next()
                .is_some_and(|(number, event)| *number != next || event.kind == Kind::Fault)
                || lost_after_end.is_some_and(|(first, _)| first == next));
        // An event in no range from the time of the first window can be its own.
        // A later window with one before it does not follow, so it is not sound.
        let stray = previous.is_none()
            && start.is_some_and(|start| {
                received
                    .range(..start)
                    .any(|(_, event)| event.kind != Kind::Fault && event.time >= window.opened)
            });
        unbroken &= sound && decided && !doubted_after && !stray;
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

    let period = match (asked, closes.first()) {
        (Some(asked), _) => (asked.start, asked.end),
        (None, None) => (ended.clone(), ended.clone()),
        (None, Some((_, first))) => {
            let last = received.last_key_value().map(|(_, event)| &event.time);
            let end = [Some(&first.opened), previous.map(|close| &close.time), last]
                .into_iter()
                .flatten()
                .max()
                .expect("the first window opened");
            (first.opened.clone(), end.clone())
        }
    };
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
        span,
        seen: of_subjects,
        faults: received
            .values()
            .filter_map(|event| event.fault.clone())
            .collect(),
        lines: taken,
    }
}

impl Session {
    /// `watched` in the result: the subject events seen that the clause is about, and
    /// those without a category.
    fn watched(&self, rule: &str, clause: &str) -> Value {
        let lines = watches(rule, clause).expect("well-formed lines");
        let lines = lines.expect("a line for the clause");
        let watched = self.seen.iter();
        let watched = watched.filter(|(_, stated)| stated.is_watched(&lines));
        let times: Vec<&Time> = watched.map(|(time, _)| time).collect();
        let without = self.seen.iter();
        let without = without.filter(|(_, stated)| stated.is_unclassified());
        let without = without.count();
        let mut found = json!({"count": times.len(), "unclassified": without});
        if let (Some(first), Some(last)) = (times.iter().min(), times.iter().max()) {
            found["first"] = json!(first.text);
            found["last"] = json!(last.text);
        }
        found
    }

    /// The result document of a session that has ended, with invented digests.
    pub fn document(&self, recorded: Recorded<'_>) -> Value {
        let request: Value = serde_json::from_str(recorded.request).expect("a monitor request");
        let request = &request["request"];
        let clause = request["clauses"][0]["name"].as_str().expect("a clause");
        let counts = |(expected, seen): (u64, u64)| json!({"expected": expected, "seen": seen});
        let list = |entries: &[(u64, u64)], names: [&str; 2]| -> Vec<Value> {
            entries
                .iter()
                .take(100)
                .map(|(one, two)| json!({names[0]: one, names[1]: two}))
                .collect()
        };
        let mut document = json!({
            "schema": "monitoring-session-result/v2",
            "criterion": "FR-7-AC-1",
            "record": recorded.contract.record(),
            "source": recorded.source,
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
            "watched": self.watched(recorded.rule, clause),
            "faults": self.faults,
            "lines": {"count": self.lines, "digest": format!("sha256:{}", "3".repeat(64))},
            "rule": {
                "authority": request["program"]["source"]["authority"],
                "identity": request["program"]["source"]["identity"],
                "clause": clause,
                "digest": format!("sha256:{}", "1".repeat(64)),
                "request_digest": format!("sha256:{}", "2".repeat(64)),
            },
            "replaces_rule": [],
            "fsl_version": "0.3.1",
            "ended": true,
            "outcome": self.outcome,
            "reasons": self.reasons,
        });
        if let Some(((first, last), (opened, closed))) = &self.span {
            document["span"] = json!({
                "first_sequence": first,
                "last_sequence": last,
                "opened": opened.text,
                "closed": closed.text,
            });
        }
        document
    }
}
