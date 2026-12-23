---
id: FR-021
title: "Default source profiles list only publishable clause sets"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-020"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-181"
    type: "depends_on"
---
# FR-021: Default source profiles list only publishable clause sets

## Description

The module ships default selectable profiles under these names. Each lists only clause sets whose
sources are free to publish: NIST and OWASP publications and public law.

| Profile `name` | Intended sources |
|----------------|------------------|
| `us-device-cybersecurity-hipaa` | US device cybersecurity statute and FDA guidance, and the HIPAA Security Rule |
| `eu-device-gdpr-ai-act` | EU device regulation cybersecurity, GDPR, and the AI Act |
| `eu-cra-2024-2847` | EU Cyber Resilience Act |
| `nis2-2024-2690` | Directive (EU) 2022/2555 Articles 20, 21 and 23 and Implementing Regulation (EU) 2024/2690 |
| `nist-sp800-82r3-ot` | NIST SP 800-82 Rev. 3 OT overlay on the SP 800-53 Rev. 5 clause set |
| `web-app-baseline` | NIST and OWASP application security |

The clause sets these profiles draw on are specified and published by other work (PLAT-1593, PLAT-1612, PLAT-1627,
PLAT-1521, PLAT-1522). This requirement authors no set. Once a module that declares a set for an intended source is
published, a change to this module adds that set's key to the matching profile, creating the profile if it does not
exist, and takes the key from the set. A profile is therefore never shipped listing a key that no module declares. A machine that lacks a listed set is handled
by [quoin FR-181](ix://agent-ix/quoin/FR-181), not here.

The reference module set used by the tests is the modules that `quoin module ensure-defaults` installs, this module, and
every published pack module that declares a clause set for an intended source in the table (for example the US
health-law pack module of PLAT-1593).

A profile's `context` states only a market or product-kind fact the profile name implies (for example that the product
is a medical device in the named market). It states no fact about the particular product, such as its safety class or
whether it processes patient data. For `web-app-baseline` the NIST baseline and the ASVS level, which PLAT-1521 and
PLAT-1522 make applicability dimensions, are product facts: the profile binds neither, and the repository supplies them
in its selection `context` ([quoin FR-180](ix://agent-ix/quoin/FR-180)). Until it does, the clauses that need them are
reported `unresolved`.

The NIS2 profile leaves the entity type and sector or service unset. The
repository declares the applicable context for its scope.

The US device profile leaves `hipaa_role`, `clearinghouse_in_larger_organization` and
`business_associate_arrangement` unset, with the other facts its sets ask for. The repository supplies them in its
selection `context`, and the module's README names them.

The OT profile leaves the impact level unset. The selecting repository supplies it as specified in
[FR-042](./FR-042-nist-sp800-82r3-ot-overlay-profile.md).

## Behavior

- The direct files in `profiles/` SHALL contain only profiles named in the table above.
- When a published module declares a clause set for an intended source in the table, this module SHALL list the set's key in the matching profile in a following change.
- A shipped profile SHALL list only keys that a module in the reference module set declares.
- A shipped profile SHALL list only keys whose declaring module the engine's publishability check (`check_publishable`, run by `quire publish-check`) accepts, with no further rights test of its own.
- A shipped profile SHALL NOT name a pack whose standard text is licensed.
- A shipped profile's `context` SHALL hold no entry that describes a particular product.
- `us-device-cybersecurity-hipaa` SHALL name, for each of its keys, a set version that the US health-law pack declares at the commit `make modules` installs.
- The README SHALL name every classification dimension of those sets.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-021-AC-1 | Every shipped profile passes the FR-020 profile test. | Inspection |
| FR-021-AC-2 | For every key in every shipped profile, a module in the reference module set declares that key; a profile listing an undeclared key fails the test. | Inspection |
| FR-021-AC-3 | For every key in every shipped profile, `quire publish-check --module <declaring module>` exits 0. | Inspection |
| FR-021-AC-4 | Each `context` entry of a shipped profile states a market or product-kind fact implied by the profile name; none states a fact about a particular product (safety class, data processed). | Inspection |
| FR-021-AC-5 | The set of `name` values in direct `profiles/*.yaml` files is a subset of the names in the table. | Inspection |
| FR-021-AC-6 | The module's published files contain no name of a licensed pack. | Inspection |
| FR-021-AC-7 | While a published module in the reference module set declares a clause set for an intended source whose key the matching profile omits, review reports the omission. | Inspection |
| FR-021-AC-8 | Each key of `us-device-cybersecurity-hipaa` is a set of the US health-law pack that `make modules` installs, and the README names every classification dimension those sets declare. A key with another version fails. | Test |

Amended 2026-12-20: FR-021-AC-1, AC-2, AC-3 and AC-5 were pytest checks (the FR-020 profile test, a Quoin-built reference module set and `quire publish-check` per declaring module) removed with the Python tooling; they are verified by inspection. `cargo test` still runs `quire publish-check` on this module (FR-017-AC-3).

## Dependencies

- **Upstream**: [FR-020](./FR-020-source-profile-format.md); `agent-ix/quoin` FR-181; clause-set work tracked as PLAT-1593, PLAT-1612, PLAT-1627, PLAT-1521, PLAT-1522
