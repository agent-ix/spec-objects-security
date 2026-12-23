---
id: FR-001
title: "The module publishes a conforming manifest"
type: FR
---
# FR-001: The module publishes a conforming manifest

## Description

The system **SHALL** publish a Filament Module manifest (`spec_objects_security/manifest.yaml`) that conforms to the module-manifest schema owned by `filament-core-data`.


## Inputs

- `manifest.yaml` (this repo's package)

## Outputs

- The object types, artifact types and edge types that a consumer reads from the manifest

## Behavior

The manifest **SHALL** conform to the module-manifest schema owned by `filament-core-data`; this module commits no copy of it. Conformance is judged by the engines that apply that schema when they load a module (FR-003-AC-7).

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-001-AC-1 | The module is well-formed against its own declarations: the packaged manifest resolves and parses, every `object_type` declares a name and a `data_schema`, no two share a name, every lexicon entry carries a whole definition, threat and risk coverage is declared as module data, every `object_type` ships a skeleton whose frontmatter matches its declared locators and which carries every asserted section, no skeleton drifts beyond what its manifest entry asserts, every skeleton supplies substantive body content rather than placeholder text, and a filled skeleton round-trips through `quire validate` while a mutated one fails (amended 2026-12-20: checked by the strict corpus and skeleton suites of `cargo test`; the structural manifest checks the pytest suite made are by inspection). | Test |
| FR-001-AC-2 | Retired (2026-12-22): activation of a clean filament-core with status 200. This module no longer has to activate in a hosted filament-core service. | Withdrawn |
| FR-001-AC-3 | Retired (2026-12-22), as FR-001-AC-2: a second activation is a no-op with the same content hash. | Withdrawn |
| FR-001-AC-4 | Retired (2026-12-22), as FR-001-AC-2: each declared type is in the filament-core table after activation. FR-003-AC-5 covers what Quoin registers at install. | Withdrawn |

The integration procedure IT-001, which held the steps for FR-001-AC-2 to FR-001-AC-4, was retired with them.

## Dependencies

- **Upstream**: `filament-core-data` (module-manifest schema)
- **Downstream**: consumer agents/editors discovering this module's contributions
