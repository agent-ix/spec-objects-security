---
id: FR-080
title: "A rejected, expired or not-yet-valid control treats no risk or threat and clears no flow rule"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/US-001"
    type: implements
  - target: "ix://agent-ix/spec-objects-security/FR-027"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-025"
    type: depends_on
---
# FR-080: A rejected, expired or not-yet-valid control treats no risk or threat and clears no flow rule

## Description

A `mitigates` edge alone does not show that a risk or a threat is treated: the control that writes it may have been
rejected, may have ended or may not have started. The module SHALL count a control as treatment only when the control is
in force. A `protects` edge likewise clears a starter flow rule only while its control is in force. The module states
this with the endpoint tests of quire-rs FR-105.

## Inputs

- `control` documents and their frontmatter `status`, `validity_interval` and `mitigates` and `protects` relationships.

## Outputs

- `to_require` on the `risk-has-treatment` relation, and `require` on the `mitigates` step of the
  `threat-without-treatment` flow rule and on the `protects` step of each of the six starter flow rules of FR-025.
- `ControlFrontmatter.json` and `Control.json`, which declare `validity_interval`.

## Behavior

- `risk-has-treatment` and the `mitigates` step of `threat-without-treatment` SHALL each require of the far end the two
  tests `{field: status, none_of: [rejected]}` and `{field: validity_interval, in_effect: true}`.
- The `protects` step of each of the six starter flow rules of FR-025 SHALL require the same two tests of the control. A
  control that is not in force SHALL NOT clear such a rule.
- A control with `status: rejected` SHALL NOT count, however the word is capitalised. A control that states no `status`,
  or another one, SHALL count, subject to its validity.
- `validity_interval` is a mapping of `start` and an optional `end`, each an RFC 3339 date-time with a UTC designator or
  an offset. `start` is inclusive and `end` exclusive. It has the shape that `spec-objects-governance` gives its records.
  Any other key, a missing `start` or a value that is not a date-time is a validation error on the control.
- A control SHALL count only when its interval covers the whole evaluation date, as quire-rs FR-105 reads it. An expired
  or not-yet-valid control SHALL NOT count.
- A control with no `validity_interval` states no limit on its validity and SHALL count. A reader SHALL NOT take such a
  control to have been confirmed as current.
- The evaluation date is the current UTC day unless the caller supplies one.
- A finding SHALL name each control that was left out, with the field and the reason, as quire-rs FR-105 does.
- One control in force is enough: a rejected or expired control beside it raises no finding.
- No rule compares `verification_interval_days` with a date. A control that states `expires_at` is refused.
- The rules need a Quire with quire-rs FR-105. An older one does not load them.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-080-AC-1 | A risk and a threat whose only control has `status: rejected` raise `untreated-risk` and `threat-without-treatment`, each naming the control. | Test |
| FR-080-AC-2 | On a supplied evaluation date, a risk and a threat whose only control has an interval that ended or has not started raise both findings, each naming the control. | Test |
| FR-080-AC-3 | A control with no `status` or `status: approved`, and with no `validity_interval` or one that covers the evaluation date, raises neither finding, also beside a rejected control. | Test |
| FR-080-AC-4 | A `control` frontmatter `validity_interval` with `start` and optional `end` date-times is valid; one with no `start`, another key or a value that is not a date-time is refused. | Test |
| FR-080-AC-5 | For each of the six starter flow rules, a `protects` control that states a clearing safeguard leaves the denial when it is rejected, expired or not yet valid, and clears it when it is in force. | Test |

## Dependencies

- **Upstream**: [FR-027](./FR-027-threat-treatment-and-completeness-rules.md), [FR-025](./FR-025-control-safeguards-and-starter-flow-rules.md)
