---
id: FR-080
title: "Say which evidence a DPIA record shows"
type: FR
relationships:
  - target: "ix://agent-ix/quire-rs/FR-105"
    type: references
  - target: "ix://agent-ix/spec-artifacts-process/FR-029"
    type: references
---
# FR-080: Say which evidence a DPIA record shows

## Description

A clause can ask for a kind of evidence and for the facts that it must show, without
naming a record type. The manifest SHALL say with `provides` which kind the type shows and
where a record holds each fact.

## Inputs

- The `dpia` entry of the module manifest.

## Outputs

- `provides` on that entry.

## Behavior

- The manifest SHALL declare exactly these places:

| Type | Kind | Fact | Place | Note |
|---|---|---|---|---|
| `dpia` | `impact-assessment` | `processing` | The link `assesses` |  |
| `dpia` | `impact-assessment` | `risks` | The field `risks` |  |
| `dpia` | `impact-assessment` | `measures` | The field `measures` |  |
| `dpia` | `impact-assessment` | `officer_advice` | The field `dpo_advice` |  |
| `dpia` | `impact-assessment` | `sign_off` | The field `sign_off` |  |

- A record SHALL show a fact only when its place holds something.
- A record shows that each part is there. It does not show that the assessment is right, so a person still reads it.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-080-AC-1 | The manifest declares the kind, facts and places of the table, and no others. | Test |
| FR-080-AC-2 | Each field that a place names is a match key of the same type, and each link is one that the type allows. | Test |

## Dependencies

- **Upstream**: spec-artifacts-process FR-029 for the kinds, and quire-rs FR-105
  for how `provides` is read. An engine without FR-105 ignores `provides`.
- **Downstream**: the clause packs, which name the kinds.
