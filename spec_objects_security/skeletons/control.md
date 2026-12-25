---
id: CTRL-001
title: "RefreshTokenRotation"
type: control
object: control
validity_interval: {start: "2026-01-01T00:00:00Z"}
safeguards: [encrypt-in-transit]
---
<!-- control authoring skeleton (spec-objects-security). Fill every section with
     substantive content. Contract (manifest body_extraction asserts):
     - Frontmatter MUST carry id, title, type: control, object: control.
     - Optional safeguards are the seven values in the Safeguard vocabulary.
     - A `mitigates` relationship counts as treatment only while the control is in
       force: not `status: rejected`, and within its `validity_interval`.
     - Optional validity_interval is {start, end?}, date-times with an offset.
       A control without one states no limit on its validity.
     - Optional option_type is one of design, protective, information.
     - Optional verification_interval_days is a whole number of days, 1 or more:
       the longest time before the control is verified again.
     - "## Mappings" (H2, optional): a Set / Clause table, one row per clause
       of a clause set this control answers. Set is the key
       authority/id@version; no standard text belongs here. Threats and risks
       are `mitigates` relationships, not mapping rows.
     - "## Effectiveness" (H2, optional): one inline-code ControlEffectiveness
       value; `not_assessed` unless a person states another.
     - "## Properties" (H2): Control.json requires an `effectiveness` row, so
       effectiveness is always stated and never assumed.
     - "## Invariants" (H2): Control.json requires at least one clause. -->
# [CTRL-001] RefreshTokenRotation

## Mappings

| Set | Clause |
|---|---|
| example.invalid/std@1 | EX-1 |
| example.invalid/std@1 | EX-2 |

## Effectiveness

`not_assessed`

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| control_id | UUID | 1..1 | identity |
| effectiveness | String | 1..1 | minLength: 1 |
| owner | String | 1..1 | minLength: 1 |
| last_assessed_at | Timestamp | 1..1 |  |

## Invariants

The clauses this control enforces. Each clause owns one `ocl` fence under its
own `### <clauseId>` heading; the fence text is carried verbatim and never
evaluated here.

### AssessedControlHasAnAssessmentDate

```ocl
context RefreshTokenRotation
inv AssessedControlHasAnAssessmentDate:
  self.effectiveness <> 'not_assessed' implies self.last_assessed_at->notEmpty()
```

### ControlHasAnOwner

```ocl
context RefreshTokenRotation
inv ControlHasAnOwner:
  self.owner->notEmpty()
```
