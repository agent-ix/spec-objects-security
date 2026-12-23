---
id: FR-020
title: "A source profile is a module data file naming clause sets and an applicability context"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-001"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-180"
    type: "constrains"
---
# FR-020: A source profile is a module data file naming clause sets and an applicability context

## Description

A source profile says which security and compliance sources a kind of product answers to. The module ships source
profiles as YAML files under `profiles/`. Quoin selects ordinary profiles declaring `source-profile-v1`
([quoin FR-180](ix://agent-ix/quoin/FR-180)). The package consumer (FR-070) selects the OT profile declaring `source-profile-ot-v1`
([FR-042](./FR-042-nist-sp800-82r3-ot-overlay-profile.md)). Legacy Quoin refuses the OT schema version.
Consumers discover profiles by directory, so the module manifest declares no `profiles` key.

A profile file has a `schemaVersion`, a `name`, a `title`, a `description`, a `clauseSets` list and an optional
`context` map. The version identifies the consumer contract. Each `clauseSets` entry is an exact clause-set key
with an `authority`, `id` and `version`. The `context` map supplies default values for classification dimensions
of the listed sets. The consumer builds the effective context by applying the repository's values over those defaults.
The consumer uses that context when evaluating clause applicability.

The behavior below defines the file format. Quoin applies it when reading ordinary profiles, and the package consumer applies it
when reading the OT profile. Each consumer checks the required schema version before evaluating the profile.

A profile names sets by key and carries no clause or standard text, so it cannot hold licensed content.

## Inputs

- A `profiles/<name>.yaml` file.

## Outputs

- A source profile that the consumer for its declared schema version selects and evaluates.

## Behavior

- A profile file SHALL declare `schemaVersion: source-profile-v1` except for the OT profile, whose version is
  specified in [FR-042](./FR-042-nist-sp800-82r3-ot-overlay-profile.md).
- A profile file SHALL declare a non-empty `name` equal to its file stem, and a non-empty `title` and `description`.
- A profile file SHALL list at least one clause-set key, each with a non-empty `authority`, `id` and `version`, and no key twice.
- The `context` of a profile SHALL map non-empty dimension names to non-empty string values.
- A profile file SHALL carry no key other than those named here.
- A profile SHALL NOT carry clause text, a clause title, or a standard's wording.
- The manifest SHALL declare no key for profiles.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-020-AC-1 | A fixture profile with every required key and one set satisfies the file format. | Inspection |
| FR-020-AC-2 | A profile fails inspection if it lacks `name`, `title`, `description` or `clauseSets`, or if its `name` differs from its file stem. | Inspection |
| FR-020-AC-3 | A profile with an empty `clauseSets`, a key with an empty field, or a repeated key fails inspection. | Inspection |
| FR-020-AC-4 | A profile with an unknown top-level key, or a `context` entry with an empty or non-string value, fails inspection. | Inspection |
| FR-020-AC-5 | A profile carrying `text` or `title` under a `clauseSets` entry fails inspection. | Inspection |
| FR-020-AC-6 | The module manifest has no `profiles` key. (Amended 2026-12-22: the activation half was retired with FR-001-AC-2.) | Test |

FR-020-AC-1 through FR-020-AC-5 use inspection against the Behavior above. The former repository profile tests
were removed with the Python tooling on 2026-12-20. Quoin validates ordinary profiles and the package consumer validates the OT
profile when selecting it. FR-042 separately verifies OT selection and legacy refusal.

## Dependencies

- **Upstream**: [FR-001](./FR-001-module-manifest-activates.md)
- **Downstream**: [FR-021](./FR-021-default-source-profiles.md)
- **Consumers**: Quoin FR-180 for ordinary profiles and the package consumer (FR-070) for the OT profile.
