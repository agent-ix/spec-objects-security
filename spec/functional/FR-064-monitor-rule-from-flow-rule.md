---
id: FR-064
title: "A generator turns a declared flow rule into a run-time monitor rule"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-080"
    type: "depends_on"
  - target: "ix://agent-ix/quire-rs/FR-105"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-025"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-059"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-security/FR-063"
    type: "depends_on"
  - target: "ix://agent-ix/quire-rs/FR-096"
    type: "depends_on"
  - target: "ix://agent-ix/filament-spec-language/FR-644"
    type: "depends_on"
---
# FR-064: A generator turns a declared flow rule into a run-time monitor rule

## Description

The crate `agent-ix-flow-monitor` in `crates/flow-monitor/` reads the flow report
of quire-rs [FR-096](ix://agent-ix/quire-rs/FR-096) and writes, for one rule in it
about data sinks, a rule file and a monitor request for `fsl monitor`. The rule
then holds over the sink observations of
[FR-063](./FR-063-numbered-sink-event.md).

The generated rule joins two things. What was written, where and to whom comes
from the running system. Which sinks, processor agreements and controls the model
states comes from the report, at the time the rule is generated. Only `fsl` joins
them and decides.

The module ships the generator and no finished rule, because each rule holds the
sinks of one model.

## Inputs

- The output of `quire relations --flow --json`, `quire.flow-report/v1`,
  unchanged. Its `denials` are not used.
- The name of one rule in that report.
- The evaluation date, a calendar day in UTC, which the caller supplies. The
  generator reads no clock.

## Outputs

- The text of `rule.fsl`: one FSL source with one temporal clause.
- The text of `request.json`: one `native-monitor/1` request that names that file
  and that clause.
- A function that reads the sink kinds out of a clause name.
- A function that reads out of a rule file which categories a clause watches.
- A function that compares two existing texts with what the generator gives now.
- For an input it cannot turn into a rule: an error that names the cause, and no
  output.

## Behavior

### Where each condition gets its value

This table is the only mapping. A rule SHALL be refused, naming the condition,
when it has a condition that the table refuses or does not list.

| Condition | Value | In `match` | In `unless_any` |
|-----------|-------|------------|-----------------|
| `kind` of the sink | The kind in the event, or the kind that the model gives this sink | One condition at most. It holds when either kind is in the list | Refused |
| `regulated_categories`, by the paths `delivers_to` (incoming, from `connection`) then `carries` (outgoing, to `data_classification`), and `carries` alone, both given | The categories in the event | It holds when one of them is in the list | Refused |
| `purpose` of the sink | The purpose in the event | Refused | It holds when the purpose is in the list. An unknown purpose is in no list |
| `processor_agreement` of the sink | The agreement that the model states for this sink with this provider | Only when the list has `unknown`. It holds when the agreement is in the list | Only when the list does not have `unknown`. It holds when the agreement is in the list |
| `safeguards`, by the path `protects` (incoming, from `control`) | The safeguards of the controls that protect this sink in the model and are in force on the evaluation date | Refused | It holds when one of them is in the list. A sink that the model does not state has none |

- A subject other than `data_sink` alone, and `present` or `absent`, SHALL be
  refused.
- An unknown value SHALL never help a write to pass. It makes a `match` condition
  hold or an `unless_any` condition fail, or the event is refused. A condition for
  which this cannot be had is refused in the table.
- A provider name alone SHALL NOT count as an agreement. The agreement is looked
  up by the sink **and** the provider. A sink with a processor has one pair: the
  sink and that processor. A sink without one has the pair of the sink and `none`.
  Every other pair is `unknown`, also one with an empty provider or a sink that
  the model does not state.
- Values SHALL be compared exactly. FR-096 ignores case and outer spaces. A
  purpose, provider or sink in another spelling is therefore an unknown value
  here, which can add a violation and never remove one.
- A sink document may state several purposes, and a write states one. FR-096 denies
  no sink of which one purpose is in the list. The generated rule denies a write to
  that sink for a purpose that is not in the list. A sink with several purposes is
  therefore checked more strictly at run time than in the model, as intended: a
  screen may serve two purposes, and only the write for the wrong one is a
  violation.

### Controls that are in force

A step of a path may state `require` tests (quire-rs
[FR-105](ix://agent-ix/quire-rs/FR-105)). The starter rules of FR-025 state them on
`protects`, so that a rejected, expired or not-yet-valid control clears nothing
([FR-080](./FR-080-control-not-in-force-treats-nothing.md)). The report holds the
tests and the fields that they read, so the generator applies them.

- For each condition on `safeguards`, a control SHALL give its safeguards only when
  it passes every test of that condition's step on the evaluation date.
- A test SHALL be read as FR-105 reads it. `none_of` compares after trimming and
  ignoring ASCII case. `in_effect` needs the interval `{start, end?}` to cover the
  whole day in UTC, `start` inclusive and `end` exclusive. A field that the control
  does not state passes. A value that cannot be read does not.
- A `require` on any other step SHALL be refused, naming the condition: the
  generator does not pick those documents, so it cannot apply the test. A test of
  another form SHALL be refused.

### The generated rule

- The rule SHALL hold the conditions of the declared rule and the facts of the
  model that they need, and nothing that was already decided. The generator SHALL
  NOT evaluate a rule or leave a condition out, also not one that another makes
  redundant.
- Each condition in the rule SHALL have a comment with its place in the declared
  rule, its path, its field and its values.
- The clause SHALL demand, for each write by itself, that the rule does not deny
  it.
- `identity` of the request SHALL be the name of the declared rule, unchanged.
- The clause name SHALL be the words of the rule name, each with a capital, then
  `_kinds_`, then the numbers of the kinds that the rule is about, in rising
  order. `health-in-llm-prompt-or-tool-call` gives
  `HealthInLlmPromptOrToolCall_kinds_56`. A rule without a `kind` condition is
  about all eight.
- `formal_revision` of the request SHALL be 1. The digests of the files tell two
  versions of a generated rule apart.
- The same report, rule name and evaluation date SHALL give the same bytes.
- The generator SHALL NOT read a file, start a program or use the network. It
  takes and returns text.

### The kinds of a rule

A session has to know which writes its rule is about, or a stream without any
would pass. It gets the kinds from the clause name.

- The reading function SHALL take what follows the last `_kinds_`, up to the end
  of the name. It SHALL give no kinds unless that is one or more digits from 1 to
  8, each above the one before it.
- A tool that runs a session over sink events SHALL refuse a clause without kinds
  before it reads an event.
- Because the name is part of the rule file, `fsl` refuses a request that states
  other kinds than the rule file.
- When the kinds of a declared rule change, so does the clause. It is then another
  version of the same rule: `identity` stays, and its sessions go on in the same
  suite. The tool that runs them has to ask for a statement that the new version
  replaces the old one.

### What a rule watches

A rule that never had anything to check does not fail either. The kinds alone do
not show that: a stream with prompts of which none holds health data says nothing
about a rule on health data in prompts. The rule file therefore states which
categories its clause is about, in a comment line of its own:

```text
// watches AccessIsAudited: categories health
// watches RegulatedDataToUncoveredProcessor_kinds_12345678: categories health|personal
// watches SomeOtherClause: any category
```

- The line SHALL be `// watches `, the clause name exactly as in the request, a
  colon, a space, and either `any category` or `categories ` with one or more
  categories of FR-023, each once, separated by `|`. A clause name has only ASCII
  letters, digits and `_`. White space before the line does not count.
- A subject event is *watched* by a clause when it meets every line for that clause.
  It meets a line with categories when it has at least one of them. Every subject
  event meets `any category`, also one without a category. A subject event is one of
  the kinds of the rule, or an access for a rule about access.
- The generator SHALL write one line for each condition of `match` on
  `regulated_categories`, and `any category` when there is none. Agreements and the
  conditions of `unless_any` do not appear: they decide whether a watched write is
  allowed, not whether the rule had it to check.
- A rule holds also when only the model gives the sink a watched kind. The kind in
  the event decides what is a subject event, so a tool can count too few watched
  events and never too many.
- The reading function SHALL give the lines for one clause, or that there is none.
- It SHALL give an error, with the number of the line, for a comment line whose first
  word is `watches` and that does not have this form, whatever clause it names. Spaces
  after the slashes, more than two slashes and capital letters make no difference, and
  a good line for the same clause does not help: the condition of a line that was
  dropped would be missing, and the tool would count events that the rule does not check.
- One function SHALL write the line for a clause and its categories, for the generator
  and for a tool that has to show a person the line to add.
- A tool that runs a session SHALL refuse a rule file without a line for its clause
  before it reads an event. It cannot know what the rule had to check.
- The line is a statement of whoever wrote the rule file. `fsl` does not read it.
- For readings, [FR-067](./FR-067-numbered-reading-event.md) defines a further form of
  the line.

### What the generator refuses

It SHALL refuse each of these and name the document or value:

- a report that is not `quire.flow-report/v1`, or in which the rule does not occur
  exactly once;
- a report in which the values of `kind` or `regulated_categories` that the rule
  needs are not those of FR-063;
- an id that occurs twice in the facts of `data_sink`, or twice in those of
  `control`, in one repository or in two. One could lend its agreement or its
  safeguards to the other;
- a sink without a value that the rule needs, and a `protects` edge from a control
  that has no facts;
- a kind, agreement or safeguard, in the rule or in a document, that is not spelled
  as in the `vocabularies` of the report. For a document this holds also when the
  rule does not read the value;
- a rule without a condition in `match`, and a condition with an empty list of
  values;
- for a rule about agreements: a sink whose processor is `none`, in any case, and
  one that states `covered` and names no processor;
- a rule about agreements, when no rule in the report reads `processor`. The
  report then shows no processor, and every sink would seem to have none. In this
  module `dossier-data-sink-facts` reads it;
- a name, id or value that is empty, longer than 128 characters or has another
  character than ASCII letters, digits, `.`, `_`, `:`, `/` and `-`. So no text of
  a model can become part of the rule. This holds for comments too;
- a rule name that does not begin with a letter and end with a letter or digit, or
  that gives a clause name of more than 64 characters.

### Which rules can be checked

Of the starter rules of FR-025, `regulated-data-to-uncovered-processor`,
`health-in-llm-prompt-or-tool-call`, `health-in-log` and
`health-display-unvalidated` can be generated. The two rules about an untrusted
boundary cannot, as [FR-056](./FR-056-runtime-monitor-boundary-rule-gaps.md)
explains. A rule that a project declares can be generated when it fits the table,
such as one that shows health data on a screen only for the purpose `treatment`.

### What a pass does not prove

- **That a control did its work.** A control is a statement in the model. A pass
  of `health-display-unvalidated` says that no health data reached a screen
  without a control that states validation. It does not say that the data was
  validated. The same holds for `anonymize` and `pseudonymize`.
- **That an agreement exists today.** A pass speaks about the model as it was
  when the rule was generated. After a change of the model, an old rule file goes
  on giving its old verdicts. A session does not notice; comparing the files with
  a new result does.
- **That a control is still in force.** The rule holds the controls that were in
  force on the evaluation date. One that ends later stays in the rule file until it
  is generated again; comparing the files for a later date reports it.
- **That the role was allowed.** A rule about a purpose checks the purpose that
  the source states. A write for the role `billing` that states `treatment`
  passes. The model does not say which role has which purpose.
- **That every kind was seen.** A rule about prompts and tool calls passes when
  only prompts were seen.
- **That nobody edited the rule.** Someone who changes the rule file and the
  request together can make any rule pass, and can claim other kinds or watched
  categories. The digests
  in the result and the comparison above show it.
- **That the source told the truth.** FR-063 lists what stays undetected.

### Known limits

- `fsl` 0.3.1 refuses a rule file above a certain size, with exit 20 and never
  with a pass. Sinks and providers count together: 100 sinks with 8 providers were
  accepted, and 200 with 8 or 50 with 16 were refused. The generator does not
  guess the limit. A user SHOULD run the monitor once on a log with only a window
  close after generating, so that a refusal shows before production.
- The flow report also lists the facts of documents that `traceability.exclude`
  leaves out of the checks, and does not mark them. An agreement or control in
  such a document counts as a real one.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-064-AC-1 | For the four rules above and a purpose rule of a fixture module, `fsl monitor` accepts the generated files. Every generated rule file and request in the repository equals, byte for byte, what the generator gives now for the fixture model. | Test |
| FR-064-AC-2 | For each of these five rules and each sink of the fixture model, one write that repeats the facts of the model gives `violation` in `fsl monitor` exactly when the flow report of Quire has a denial of that sink by that rule. The model has, for each rule, a sink that is denied and one that is not, and it has a sink that gets its data only through a connection. No sink of it states more than one purpose. | Test |
| FR-064-AC-3 | The table is complete: a rule with each condition in each place is generated or refused as the table says. The cases include `match` on `purpose`, on `safeguards` and on an agreement list without `unknown`; `unless_any` on `kind`, on `regulated_categories` and on an agreement list with `unknown`; two `kind` conditions; `present`; `absent`; one data path alone; an unlisted field, path and subject. Each refusal names the condition. | Test |
| FR-064-AC-4 | In `fsl monitor`, each of these is a `violation` under the prompt rule for a write with `health`: an empty provider at a sink that states `covered` and at one that states `not_applicable`; a provider and a sink that the model does not state; `none` at a sink with a processor; a provider that is `covered` at one sink, at a sink that names another; `prov-Y` where the model has `prov-y`; and a write to a prompt sink of the model that the event calls a log. | Test |
| FR-064-AC-5 | In `fsl monitor`, each of these is no violation under the same rule: the covered provider of the sink; `none` at a sink that names no processor and states `not_applicable`; a write without a category or with `financial` only; and an uncovered provider at a sink with a `pseudonymize` control. | Test |
| FR-064-AC-6 | Each cause under What the generator refuses gives an error that names the document or value and gives no output. A repeated id is refused for a sink and for a control, in one repository and across two. A kind, agreement or safeguard of a document in another spelling is refused for each of the five rules, also for one that does not read it. | Test |
| FR-064-AC-7 | An id, processor, purpose or rule name with a quote, a line break, a backslash, a space or a letter outside ASCII is refused. `ix://acme/p` is accepted as a processor, and `fsl monitor` finds it covered. | Test |
| FR-064-AC-8 | Two runs over the same report give the same bytes, and so does a run over a report whose lists of facts are in another order. | Test |
| FR-064-AC-9 | The reading function gives 5 and 6 for `HealthInLlmPromptOrToolCall_kinds_56`, all eight for a rule without a `kind` condition, and the last ending when a name has two. It gives none for a name without the ending, and for the endings nothing, `0`, `9`, `65`, `55`, `5_6` and `56x`. | Test |
| FR-064-AC-10 | A request whose clause names other kinds than its rule file is refused by `fsl monitor` with exit 20, for a log that breaks the rule and for one that does not. | Test |
| FR-064-AC-11 | The comparing function reports no difference for the two texts just generated, and names the file for a changed byte in either one. After the agreement of a sink is withdrawn in the report, it reports the rule file. | Test |
| FR-064-AC-12 | With the agreement of a covered sink withdrawn in the model and the rule generated again, the write that passed is a `violation`. | Test |
| FR-064-AC-13 | The crate has no code that decides whether a rule holds, reads no file, starts no program and opens no connection. | Inspection |
| FR-064-AC-14 | With a `ui_screen` sink that states the purposes `treatment` and `invoicing`, the flow report of Quire has no denial of that sink by the purpose rule. In `fsl monitor`, a write with `health` to it for `treatment` is no violation, and one for `invoicing` is. | Test |
| FR-064-AC-15 | In one window with five writes of the kinds of the prompt rule, of which one is denied and the others are not, `fsl monitor` gives `violation` at the position of the denied write, wherever it stands. Without the denied write, the same window is no violation. | Test |
| FR-064-AC-16 | The generated rule has one `watches` line for its clause, `health` for the four rules about health data and `health` or `personal` for the rule about processors. A rule with two category conditions has two lines, and one without such a condition has `any category`. | Test |
| FR-064-AC-17 | With a line for `health` or `personal`, the reading function counts an event with either one or with both, and none with `financial` only or without a category. With two lines both have to be met. With `any category` each event counts. Lines for another clause change nothing, and without a line for the clause the function gives none. An unknown, a repeated or no category, another word, a missing colon, a missing clause name and one with another character are each an error, and so are `//watches`, `//  watches`, `/// watches` and `// Watches`, also beside a good line for the clause. A comment that has the word at another place, or a longer word, is none. | Test |
| FR-064-AC-18 | The writing function gives the line that the generator writes, with the categories in the order of FR-063 and each once, and `any category` for none. The reading function reads each such line back. An unknown category and a clause name with another character are refused. | Test |
| FR-064-AC-19 | A control gives a safeguard to a generated rule exactly on the days on which it passes the `require` of the `protects` step in the flow report of the real Quire. A rejected, expired or not-yet-valid control gives none, and neither does one with a value that cannot be read. In `fsl monitor`, a write that only such a control would allow is a `violation`. A condition on `safeguards` without a test takes the safeguards of the same control. | Test |
| FR-064-AC-20 | A `require` on a step other than `protects` is refused, naming the condition, and so is a test of another form. | Test |

## Dependencies

- **Upstream**: [FR-063](./FR-063-numbered-sink-event.md) owns the observation;
  quire-rs [FR-096](ix://agent-ix/quire-rs/FR-096) owns the rule grammar and the
  report; [FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md) declares
  the starter rules; [FR-059](./FR-059-display-and-sink-rules-as-runtime-monitors.md)
  says what a generated rule has to keep; FSL
  [FR-644](ix://agent-ix/filament-spec-language/FR-644) owns the request.
- **Constrained by**:
  [NFR-007](../non-functional/NFR-007-runtime-monitor-rule-source.md) and
  [NFR-008](../non-functional/NFR-008-generated-monitor-clause-provenance.md).
- **Downstream**: a command of Quoin writes the two files and compares them. Its
  monitoring command reads the kinds and runs the sessions.
