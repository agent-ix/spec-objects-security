---
id: FR-059
title: "Classify display and sink rules for runtime monitoring"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-025"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-056"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-060"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-063"
    type: depends_on
  - target: "ix://agent-ix/filament-spec-language/FR-821"
    type: depends_on
  - target: "ix://agent-ix/quire-rs/FR-096"
    type: depends_on
---
# FR-059: Classify display and sink rules for runtime monitoring

## Description

The module SHALL call a flow rule runtime-checkable only when both of these hold:

- every predicate of the rule, including each complete graph path and exception,
  is mapped to a value of an admitted runtime observation, or to a fact of the
  model that is looked up by values of that observation;
- the generated monitor clause is admitted by `fsl` and is semantically
  equivalent to the declared rule.

It SHALL NOT treat the static facts of the FR-096 report as events from a running
system. A fact of the model says what was declared when the rule was generated,
and never what happened.

[FR-064](./FR-064-monitor-rule-from-flow-rule.md) holds the mapping and generates
the clause. [FR-063](./FR-063-numbered-sink-event.md) defines the observation. This
requirement says what a run of a generated rule has to show, and what may never
count as a non-violation.

### What changed in this requirement

- **The mapping is in FR-064 and not in a new version of the flow report**, because
  the report already states each condition with its path, and the names of
  observed fields belong to the module that owns the observation.
- **A predicate may read a fact of the model, looked up by observed values**,
  because an agreement or a control is a decision of a person that no event can
  show; the event supplies the sink and the provider for the lookup.
- **Criteria that named a projected `processor_agreement` now name the sink, the
  provider and what the model states for the two**, because no event carries an
  agreement.
- **A missing fact is now a missing member of the event**, because that is the only
  place where a value can be missing at run time; it is still refused and never a
  non-violation.
- **Four rules are now checkable**, because FR-063 and FR-064 exist for them. The
  two rules about a trust boundary stay uncheckable.

## Inputs

- The six flow rules from [FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md),
  and a flow rule that a project declares.
- The observation of [FR-063](./FR-063-numbered-sink-event.md).
- The flow report of quire-rs [FR-096](ix://agent-ix/quire-rs/FR-096) and the
  monitor of FSL FR-644.

## Outputs

- For each rule, whether it is runtime-checkable, and what it needs.
- The outcomes that a run of a generated rule has to give.

## Behavior

### Two results that a run can settle

- A **settled violation** is the category `violation` of `fsl monitor`, with no
  refused line.
- A **settled non-violation** is the category `success` of `fsl monitor`, with no
  refused line, on the log of a window that FR-061 lets the rule run on. Such a log
  ends with the window close and the end line.
- A refusal, `pending`, `incomplete`, a run with a refused line and a run on a log
  without a window close SHALL be neither. `fsl monitor` alone exits 0 with
  `success` for the last two. So a `success` counts only in a session that follows
  FR-061.

### When a rule is checkable

- The module SHALL classify a rule as runtime-checkable only when FR-064 maps every
  `match` and `unless_any` condition, with the complete `path` or each path of
  `any_path`, its field and its predicate, AND the generated clause is
  semantically equivalent to the declared rule, including paths, exceptions and
  closed-scope behavior.
- The generated rule SHALL retain a reference to the declared rule, the condition
  and the path. It SHALL NOT silently omit a predicate, substitute an inferred
  event property, or treat a condition without a mapping as a successful match.
- A rule with a condition that has no mapping is unsupported for runtime
  monitoring, and the generator refuses it.
- A value that is missing from an event, or that cannot be read, SHALL NOT supply a
  predicate value. The event is refused and the run is non-conclusive. A consumer
  SHALL NOT treat that as a settled non-violation. This does not apply to a value
  that is present and says that something is unknown, such as an empty provider or
  `processor_agreement: unknown`. It is an explicit value, and it never helps a
  write to pass.
- The clause SHALL be derived from the declared flow rule. A handwritten copy is
  not an acceptable implementation.

| Rule | Runtime status |
|------|----------------|
| `health-across-untrusted-boundary` | Not checkable. Needs the connection that the data used and the boundary it crossed, which no observation states. |
| `personal-across-untrusted-boundary` | Not checkable, for the same reason. |
| `regulated-data-to-uncovered-processor` | Checkable. Needs the categories, the sink and the provider of a write; the agreement and the anonymizing control come from the model. |
| `health-in-llm-prompt-or-tool-call` | Checkable. Needs also the kind; the agreement and the anonymizing or pseudonymizing control come from the model. |
| `health-in-log` | Checkable. Needs the kind, the categories and the sink; the pseudonymizing control comes from the model. |
| `health-display-unvalidated` | Checkable. Needs the kind, the categories and the sink; the control with `validate-before-display` comes from the model. |

### Agreements and purposes

- The LLM and tool-call rule reads `data_sink.processor_agreement`. A runtime
  `provider` value alone SHALL NOT be treated as proof of agreement status:
  provider identity alone is not evidence. The model states an agreement for a
  sink. A provider that is covered at one sink is not covered at a sink that names
  another processor.
- An agreement is a fact of the model as of the time at which the rule was
  generated. A run does not show that the agreement still exists.
- No FR-025 rule tests a purpose. `health-display-unvalidated` tests the sink kind
  and a protecting control. The module SHALL NOT claim a purpose-based display
  verdict for its own rules. A rule that a project declares about the `purpose` of
  a sink is checkable. It tests the purpose that the source states for the write,
  and not whether the role has that purpose.

### Kinds and categories

- An observation with a kind outside architecture FR-015 SHALL be refused and give
  no verdict.
- An empty category list does not satisfy a `health` or `personal` `any_of`
  predicate, so a rule that asks for one does not deny such a write. A source that
  does not know the categories leaves the list out, and the event is refused.

## Acceptance Criteria

"The purpose rule" is a rule of a fixture module that shows health data on a
`ui_screen` only for the purpose `treatment`. "The prompt rule" is
`health-in-llm-prompt-or-tool-call`. Each write is followed by a window close, and
no control protects its sink unless a criterion says so.

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-059-AC-1 | The generator gives a rule for exactly the four of the six FR-025 rules that the table calls checkable, and refuses the other two. | Test |
| FR-059-AC-2 | A `ui_screen`/`health`/`billing`/`invoicing` write under the purpose rule gives a settled violation, and the request names the exact rule that the fixture declares. | Test |
| FR-059-AC-3 | The same write with purpose `treatment` gives a settled non-violation under the same rule. | Test |
| FR-059-AC-4 | An `llm_prompt`/`health` write to a sink that states `not_covered` for its processor, with that provider, gives a settled violation under the prompt rule. So does one with a provider that the model does not state for the sink, also when another sink states `covered` for that provider: provider identity alone is not evidence. | Test |
| FR-059-AC-5 | An `llm_prompt`/`health` write to a sink that states `covered` for its processor, with that provider, gives a settled non-violation under the prompt rule. | Test |
| FR-059-AC-6 | A `tool_call`/`health` write to a sink that states `not_covered` for its processor, with that provider, gives a settled violation under the prompt rule. | Test |
| FR-059-AC-7 | A write with an unknown kind is refused by the schema of FR-063 and counted as refused by `fsl monitor`. The session gives no verdict on its window, and never a non-violation. | Test |
| FR-059-AC-8 | A write with an empty category list to a sink that states `not_covered` gives a settled non-violation under each of the four rules whose kinds it fits. | Test |
| FR-059-AC-9 | Under the prompt rule, changing only one observed value changes a settled violation to a settled non-violation: the categories from `health` to `financial`, and the provider from one that the model does not state for the sink to the covered one. | Test |
| FR-059-AC-10 | An `llm_prompt`/`health` write that lacks the `provider` member is refused and gives no settled result. The same write with an empty `provider` gives a settled violation under the prompt rule, also at a sink that states `not_applicable`. | Test |

## Dependencies

- **Upstream:** [FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md)
  defines the six rules; [FR-056](./FR-056-runtime-monitor-boundary-rule-gaps.md)
  gives the predicates and the reason for each rule that cannot be monitored;
  [FR-060](./FR-060-audit-event-records-sink.md) defines the audit-event sink
  binding; [FR-063](./FR-063-numbered-sink-event.md) defines the observation;
  [FR-061](./FR-061-monitor-events-and-session-result.md) defines the session.
- **Downstream:** [FR-064](./FR-064-monitor-rule-from-flow-rule.md) generates the
  clause.
