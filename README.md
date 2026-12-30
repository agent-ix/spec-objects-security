# spec-objects-security

[![Discord](https://img.shields.io/badge/Discord-Join%20us-5865F2?logo=discord&logoColor=white)](https://discord.gg/k8DVhuYBR2)

> Filament Module: tier-2 security and identity ObjectTypes (threats, controls, auth flows, secrets, policies)

`spec-objects-security` is an **Agent-IX Filament module**: a `manifest.yaml` plus per-kind authoring **templates** (and frontmatter schemas) that teach the spec tooling a vocabulary of object kinds. It is not a standalone app — it is loaded by [`quire-cli`](https://github.com/agent-ix/quire-cli) and [`quoin`](https://github.com/agent-ix/quoin) to author and validate Markdown spec artifacts.

## Installing quire-cli

`@agent-ix` packages are published to public npm. Install the CLI globally:

```bash
npm install -g @agent-ix/quire-cli
```

See https://github.com/agent-ix/quire-cli#install for details.

Quire CLI 0.59.0 or later refuses a `records_access` or `records_sink` value
that names no `## Properties` row. An earlier CLI accepts it.

## Install this module via npm

This module is also published as a config-only npm package: `@agent-ix/spec-objects-security`.
The package root **is** the Filament module (`manifest.yaml` + schemas/templates),
so it works directly as a `--module` target or via quoin's `package:` source.

```bash
npm install @agent-ix/spec-objects-security
```

```bash
# start a record from its template
mkdir -p spec
cp node_modules/@agent-ix/spec-objects-security/templates/threat.md spec/THREAT-001.md

# quoin — resolve the module from npm by name
quoin module install package:@agent-ix/spec-objects-security

# or point any tool at the installed package root
quire validate "spec/**/*.md" --module node_modules/@agent-ix/spec-objects-security
```

The `nist-sp800-82r3-ot` profile selects the NIST SP 800-82 Rev. 3 OT overlay.
Set the system's `context.baseline` to `low`, `moderate` or `high` and use
a package consumer with `source-profile-ot-v1` support to evaluate and export the submission. The
[OT export procedure](tests/data/nist-sp800-82r3-ot-acceptance.md) lists the
tools and the expected applicability and client evidence gaps.

The `dod-cmmc-level-2` profiles report the 110 practices of CMMC Level 2. Each practice is
shown as covered by linked evidence, open, or not applicable with a reason. See
[CMMC Level 2 report](docs/cmmc-level-2.md) for the commands, the practices that need
evidence from outside software development, and the relation to NIST SP 800-53.

## Object types provided

This module adds the following object kinds (frontmatter `type:` value in parentheses). All kinds are tier-2 embedded ObjectTypes — they require `id`, `title` and `type` in frontmatter plus the kind-specific contract below.

| Object | `type:` | Description |
|--------|---------|-------------|
| Auth flow | `auth_flow` | An authentication/login flow, with a `Flow` section carrying a mermaid diagram of the sequence (e.g. OIDC authorization code flow). |
| Permission | `permission` | A single grantable permission, naming the protected `resource` kind and the `verb` (action) it grants on it. |
| Scope | `scope` | An OAuth/authorization scope, with a `Grants` section listing the permissions the scope confers. |
| Role | `role` | A named role, with a `Permissions` section listing the permissions bound to it. |
| Secret | `secret` | A managed secret (e.g. client secret), with a `Rotation` section describing how and how often it rotates. |
| Encryption key | `encryption_key` | An encryption key, with frontmatter `algorithm` (cipher) and optional `rotation` cadence. |
| Session config | `session_config` | A session configuration, with a `Settings` section enumerating the effective session parameters (cookies, timeouts, limits). |
| Data classification | `data_classification` | A data sensitivity class, with a `Handling` section stating the handling requirements for that class. |
| Trust boundary | `trust_boundary` | A trust boundary between security zones, with a `Boundary` section carrying a mermaid diagram of the zones. |
| Audit event | `audit_event` | An emitted audit/log event, with an `Event Schema` section carrying a JSON code block of its payload schema. |
| CSRF token | `csrf_token` | A CSRF-protection token, with frontmatter `rotation_window` (how often a fresh token is issued). |
| CORS policy | `cors_policy` | A browser cross-origin policy, with an `Origins` section enumerating the allowed origins and their rules. |
| Password policy | `password_policy` | A password policy, with a `Rules` section enumerating the enforced password rules. |
| MFA method | `mfa_method` | A multi-factor authentication method, with frontmatter `kind` (method kind) and optional `factor` (auth factor class). |
| JWT claim | `jwt_claim` | A JWT/token claim, with a `Schema` section carrying a JSON code block of the claim's JSON Schema. |
| Threat | `threat` | A threat, with frontmatter `stride_category` (STRIDE class) and `vector` (the attack vector); it can target connections, sinks, trust boundaries and any record whose type carries the role `assessable`, such as a link between two systems. |
| Control | `control` | A security control, with a `Mappings` section mapping it to the threats, risks and standards it addresses. It names at most one owning team or organizational unit (`owned_by_unit`), and can protect any record whose type carries the role `assessable`, such as a system of another module. |
| Risk | `risk` | A risk-register entry, with qualitative `likelihood` and `impact` ratings and an authored `decision`; accepted or rejected decisions name `decided_by`. It references the asset, or any record whose type carries the role `assessable`, that it threatens. |
| Vulnerability | `vulnerability` | A vulnerability, with frontmatter `severity` and optional `cve_id` linking the public advisory. |
| Anomaly | `anomaly` | An addressable observation with an authored `statement`, optionally linked from a vulnerability. |
| Asset | `asset` | A protected asset, with a `Description` section describing the asset and why it matters. It names the firmware or software versions it runs (`runs` a `soup_record`). |
| Attack surface | `attack_surface` | An attack surface, with an `Entry Points` section enumerating the externally reachable entry points. |
| Policy | `policy` | A normative security policy, with a `Policy` section stating the policy text. |
| Audit finding | `audit_finding` | A security-audit finding, with frontmatter `evidence_read` (required) and optional `question`, `verdict` and `missing`, and a `Recommendation` section stating what would close it. |
| DPIA | `dpia` | A person-authored data protection impact assessment with typed, nonblank risks, measures, DPO advice and sign-off fields, linked to processing activities and data-flow elements. |
| Asset categorisation | `asset_categorisation` | Whether an asset is in the scope of a scheme and its impact rating, with criteria, day and person. |
| Security zone | `security_zone` | A zone with its target security level and member assets. |
| Security conduit | `security_conduit` | A conduit between zones with its target security level. |
| Security responsibility | `security_responsibility` | A party's security role (asset owner, service provider, product supplier) and duties. |
| Patch source | `patch_source` | Where patches and advisories for some assets come from. |
| Patch evaluation | `patch_evaluation` | One evaluation of a source, with what it found or that it found nothing. |
| Patch decision | `patch_decision` | The decision for one patch and one unit: applicability, install or mitigate, plan and completion. |
| Vulnerability assessment | `vulnerability_assessment` | One assessment with its findings, action plan and inventory day. |

## Privacy and data-flow guidance

The starter flow rules identify data paths that need review. They do not decide whether a safeguard is adequate or establish compliance. Threat-model flow rules require a threat on each covered classified connection crossing a boundary and each covered classified sink, and require every considered threat to have a mitigating control or an accepted, named risk. They do not generate threats or judge a person's risk decision.

A control treats a risk or a threat with a `mitigates` entry in its frontmatter `relationships`, and clears a starter flow rule with a `protects` entry and a safeguard, only while it is in force. A control with `status: rejected`, or whose `validity_interval` has ended or has not started, leaves the risk (`untreated-risk`) and the threat (`threat-without-treatment`) untreated, and the finding names it. It also leaves the flow-rule denial in place. State the interval as `validity_interval: {start: "2026-01-01T00:00:00Z", end: "2027-01-01T00:00:00Z"}`, where `end` is optional. A control with no `status` counts, and so does a control with no `validity_interval`: it states no limit, which is not a confirmation that it is current. No check reads `verification_interval_days`. These rules need a Quire with quire-rs FR-105.

- HIPAA transmission security: [45 CFR § 164.312(e)(1)](https://www.ecfr.gov/current/title-45/subtitle-A/subchapter-C/part-164/subpart-C/section-164.312).
- HIPAA business associates: [45 CFR § 164.502(e)](https://www.ecfr.gov/current/title-45/subtitle-A/subchapter-C/part-164/subpart-E/section-164.502) and [§ 164.504(e)](https://www.ecfr.gov/current/title-45/subtitle-A/subchapter-C/part-164/subpart-E/section-164.504).
- GDPR: [Articles 28 and 32](https://eur-lex.europa.eu/eli/reg/2016/679/oj/) cover processor obligations and security of processing, including pseudonymisation and encryption.
- LLM privacy: [OWASP GenAI Security Project’s Top 10 for LLM Applications](https://genai.owasp.org/resource/owasp-genai-llm-top-10-2026/) includes guidance on sensitive information disclosure.

The model does not map roles to purposes and data categories. A project that needs those checks defines its own role-to-purpose rules.

### State the categories of each classification

The rules about regulated data read `regulated_categories` on a `data_classification`. State it, or state that none of the
categories applies:

```yaml
regulated_categories: [health, personal]
```

```yaml
no_regulated_categories: true
```

Use one of the two. With neither, the categories are not stated. That does not mean that the data has none, and those rules
stay silent about it. When a connection, a data sink or a data field carries such a classification,
`classification-categories-not-stated` reports it, and `--strict` fails.

A model without a finding can still have a gap:

- No shipped rule reads `financial` or `physical_operation`. A project that needs a rule about them declares its own.
- The rules about regulated data read what a connection or a data sink carries. A classification that only a data field
  carries reaches none of them.
- `crossing-without-threat` and `classified-sink-without-threat` read only the connections and sinks that a `threat_model`
  `scopes`. `threat-without-treatment` reads only the threats that one `considers`.
- A classification that nothing carries is not reported.

**Upgrade note.** Until the release with this rule, a classification without `regulated_categories` gave no finding. It
stays a valid document, but a model in which a connection, a data sink or a data field carries one now gets a finding. Add the categories,
or `no_regulated_categories: true` where a person has decided that none applies. To switch the finding off for a time, use
`--severity trace:classification-categories-not-stated=off`.

## How this module is used

### With quoin (recommended)

[`quoin`](https://github.com/agent-ix/quoin) is the spec-domain authoring CLI. Install the module, here from a checkout beside your project, then author and validate:

```bash
quoin module install path:../spec-objects-security/spec_objects_security
quoin catalog list                      # list the kinds, with those this module adds
quoin write . --types threat,control    # print the instructions to author these kinds
quire validate "spec/**/*.md"           # validate the authored files
```

### With quire-cli directly

Point `quire` at this module (the package directory holds `manifest.yaml` and `templates/`):

```bash
MODULE=node_modules/@agent-ix/spec-objects-security
quire schema threat --module $MODULE              # a kind's extraction contract
quire validate "spec/**/*.md" --module $MODULE    # structural validation
quire extract spec/THREAT-001.md --module $MODULE # extract structured data
```

See the [quire-cli usage docs](https://github.com/agent-ix/quire-cli#usage-instructions) for all commands.

### Corporate governance use and limits

The policy, control, risk, and audit-finding types retain their security meaning.
See [corporate governance authoring](docs/corporate-governance.md) for the
supported links, reuse limits, and a synthetic example corpus.

## Contract assets

- `typespec/main.tsp` is the only definition of the types: each declaration
  record, its fields, clauses, operations and typed record keys. It builds on
  `@agent-ix/semantic-core` and never redeclares its grammar items.
- `spec_objects_security/schemas/` holds the JSON Schemas the official
  `@typespec/json-schema` emitter writes from it (`make schemas`). Never edit
  them by hand; `make schemas-check` fails when they drift from the source.
  Four of their rules, each "at most one link", use `maxContains`, because JSON
  Schema has no other way to say it: `Permission.json` at
  `/allOf/1/then/properties/relationships/maxContains` (`acts_on`), and
  `ClassReclassificationFrontmatter.json` at
  `/allOf/0/properties/relationships/allOf/0/anyOf/1/maxContains`
  (`reclassifies_from`) and
  `/allOf/0/properties/relationships/allOf/1/anyOf/1/maxContains`
  (`reclassifies_to`), and `ControlFrontmatter.json` at
  `/allOf/0/properties/relationships/anyOf/1/maxContains` (`owned_by_unit`). A validator must support `maxContains` (JSON Schema draft
  2019-09 or later) before its answer can be relied on. One that does not know the
  keyword refuses no valid record there, but accepts an invalid record with two
  such links.
- `spec_objects_security/manifest.yaml` is written by hand: the semantic
  block, the thirty-nine exported object types, the vulnerability-management
  plan artifact type, edge types, allowed links, flow rules, required
  relations and Markdown extraction locators.
- `spec_objects_security/templates/` contains one starter Markdown artifact
  per exported type, plus a `<type>.sysml.md` alternate Properties form for
  `asset`, `secret` and `threat`.
- `spec_objects_security/clauses/` holds the clause sets listed under
  [Clause sets](#clause-sets) (identifiers and titles only) and `spec_objects_security/profiles/`
  the default source profiles. Both ship in the npm package.
- `spec_objects_security/monitors/` holds the access-logging rule in FSL and
  its monitor request ([FR-055](spec/functional/FR-055-offline-access-logging-monitor.md)).
  If you change the categories in `Watched`, change the `watches` line of the file with
  them. A tool reads from that line whether the rule had anything to check.

- `schemas/AuditQuestionListV1.json` is the format of a list of audit questions:
  stable question ids, the text of each question, the clauses it names and the
  evidence producer kinds that answer it
  ([FR-073](spec/functional/FR-073-audit-question-list.md)).
  `spec_objects_security/questions/` holds the NIS2, CRA and NERC CIP lists,
  which ship in the npm package, and
  `spec_objects_security/examples/audit-question-list.json` is a small example.

### Run-time monitoring contracts

Five of the schemas are JSON contracts for programs, not Markdown object types.
[FR-061](spec/functional/FR-061-monitor-events-and-session-result.md) gives the
rules for the source, the consumer and the tool that writes the result.
[FR-063](spec/functional/FR-063-numbered-sink-event.md) says what a source states
about a write to a data sink, and
[FR-067](spec/functional/FR-067-numbered-reading-event.md) what it states about a
reading, such as the temperature of a cold store.

| Schema | `schema` member | Content |
| --- | --- | --- |
| `schemas/NumberedMonitorEventV1.json` | `numbered-monitor-event/v1` | One access-logging observation with its source, sequence number and time. A window close also has the source's count of what it sent. |
| `schemas/NumberedSinkEventV1.json` | `numbered-sink-event/v1` | One write to a data sink, with its sink, kind, data categories, role, purpose, provider and region. A window close also has the source's count of writes to each kind of sink. |
| `schemas/NumberedReadingEventV1.json` | `numbered-reading-event/v1` | One reading: named integers and true or false values that a source took at one moment. A window close also has the source's count of its readings. A fault says why the source could not state all of them. |
| `schemas/MonitoringSessionResultV2.json` | `monitoring-session-result/v2` | What one monitoring session covered and for which criterion: period, event numbers, counts, gaps, rule digests, `fsl` version and outcome. It holds no person and no item. |
| `schemas/MonitoringSessionResultV1.json` | `monitoring-session-result/v1` | The first version, without the criterion and the event numbers. It stays so that a stored result can be read. |

A lost event or a window without a count never gives a `pass`. A stream that ends
early gives none either when it ends inside a window or when the session was
asked for a longer period. Otherwise `covered_until` shows where it ended.
`tests/fixtures/monitoring/` has example streams, a result for each outcome and
the results that the schema refuses.

A Rust program gets the contracts from the crate `agent-ix-monitoring-contracts`
in `crates/monitoring-contracts/`
([FR-062](spec/functional/FR-062-monitoring-contracts-crate.md)). It holds no copy
of a file and evaluates no rule. Pin it by release tag:

```toml
agent-ix-monitoring-contracts = { git = "https://github.com/agent-ix/spec-objects-security", tag = "vX.Y.Z", version = "=0.4.1" }
```

Its feature `examples`, for tests, adds the monitor rules and each example
with the recorded `fsl` verdicts and the result to expect. Raise the version in its
`Cargo.toml` when a schema, an example or a type that it exports changes.

### Run-time rules from declared flow rules

The crate `agent-ix-flow-monitor` in `crates/flow-monitor/` turns a declared flow
rule about data sinks into a rule and a request for `fsl monitor`. Its input is the
output of `quire relations --flow --json` and the evaluation date that the caller
supplies. It writes the sinks and processor agreements of the model, and the controls
in force on that date, into the rule, so the module ships no finished one: generate
the rule again when the model changes or a control ends. Of the starter rules, the
four about sinks can be generated and the two about an untrusted boundary cannot.
[FR-064](spec/functional/FR-064-monitor-rule-from-flow-rule.md) has the mapping,
what the generator refuses and what a pass does not prove. The crate also reads the
`watches` lines of any rule file. A rule about readings states there which readings it
is about ([FR-067](spec/functional/FR-067-numbered-reading-event.md)).

### Clause pack test support

Sibling clause packs can pin a revision of this repository to use
`agent-ix-clause-pack-test-support` as a Rust dev-dependency. Its
[README](crates/clause-pack-test-support/README.md) documents the test API
and [FR-083](spec/functional/FR-083-clause-pack-test-support-crate.md) defines it.

## Verification status

Status for every artifact below: not independently verified; authored and
reviewed by AI agents. Status date: 2026-12-22. The edition and date identify
the source declared by the artifact; this status does not record an
independent comparison with that source.

A clause set can be a selection of its source. Its `scope` member states what was
selected, every id that was left out with the reason, and how and when its ids were
compared with the source. The comparisons were made by an AI agent of the maintainer
of this module. When every clause of a set is covered, the omitted ids are still
open: read `scope.omissions`. `scope.selection` names the conditions of the source that
the set does not apply, such as the impact rating of a system in the NERC CIP standards.
[FR-065](spec/functional/FR-065-clause-pack-scope.md) defines the member.

### Clause sets

| Set key | Declared source edition and date |
| --- | --- |
| `cisa/ssd-attestation@1.0` | [Secure Software Development Attestation Form, Version 1.0](https://www.cisa.gov/resources-tools/resources/secure-software-development-attestation-form), released 2024-03-11; OMB Control No. 1670-0052, expiration 2027-03-31 |
| `dod/cmmc-level-2@2024-12-16` | [32 CFR Part 170](https://www.ecfr.gov/current/title-32/subtitle-A/chapter-I/subchapter-G/part-170), § 170.14(c)(3), effective 2024-12-16, which takes the requirements of [NIST SP 800-171 Rev. 2](https://csrc.nist.gov/pubs/sp/800/171/r2/upd1/final), February 2020, updated 2021-01-28 |
| `eu/cra-2024-2847@2024-11-20-data2` | [Regulation (EU) 2024/2847](https://eur-lex.europa.eu/eli/reg/2024/2847/oj/eng), published 2024-11-20 |
| `eu/nis2-2024-2690@2024-10-17-data2` | Directive (EU) 2022/2555, adopted 2022-12-14 and published 2022-12-27, and [Commission Implementing Regulation (EU) 2024/2690](https://eur-lex.europa.eu/eli/reg_impl/2024/2690/oj/eng), dated 2024-10-17 and published 2024-10-18 |
| `nerc/cip-access-logging@2026-12-23` | [NERC CIP Reliability Standards](https://www.nerc.com/standards/reliability-standards/cip): CIP-003-9, CIP-004-7, CIP-005-7 and CIP-007-6 (R4 and R5 of it); module snapshot dated 2026-12-23; versions in force then, inactive after 2028-06-30; not independently verified |
| `nerc/cip-software@2026-12-23-data2` | [NERC CIP Reliability Standards](https://www.nerc.com/standards/reliability-standards/cip): CIP-010-4, CIP-007-6, CIP-013-2 and CIP-008-6; module snapshot dated 2026-12-23 |
| `nist/csf@2.0` | [NIST CSF 2.0, NIST CSWP 29](https://nvlpubs.nist.gov/nistpubs/CSWP/NIST.CSWP.29.pdf), published 2024-02-26 |
| `nist/sp800-53@5.2.0` | [NIST SP 800-53 Rev. 5, Release 5.2.0](https://csrc.nist.gov/pubs/sp/800/53/r5/upd1/final), issued 2025-08-27 |
| `nist/ssdf@1.1` | [NIST SP 800-218, SSDF Version 1.1](https://doi.org/10.6028/NIST.SP.800-218), February 2022 |
| `owasp/asvs@5.0.0` | [OWASP ASVS 5.0.0](https://asvs.owasp.org/), released 2025-05-30 |

### When the CRA duties apply

An evaluation of `eu/cra-2024-2847@2024-11-20-data2` does not apply dates. So
`binding` from an evaluation and `applies` in a package do not say that a date
has been reached. From Regulation (EU) 2024/2847, published text:

- Article 14, the reporting of actively exploited vulnerabilities and severe
  incidents (`Art14(1)` to `Art14(8)`), applies from 11 September 2026.
- Every other clause of the set applies from 11 December 2027 (Article 71).

The transition for products already on the market:

- A product placed on the market before 11 December 2027 is subject to the
  requirements only if it is substantially modified from that date
  (Article 69(2)).
- Article 14 applies to all products in scope, also to those placed on the market
  before that date (Article 69(3)).

Articles 13(4), 31(3) and 32(5a) are as amended by Regulation (EU) 2025/327,
which applies from 26 March 2027. The changes concern products that are also
under other Union acts, among them EHR systems (electronic health records). Their
duties under this Regulation still apply from 11 December 2027. That Regulation
gives later dates to some of its own provisions on EHR systems (Article 105);
the pack does not apply them. The clause set records the amendment in
`source.amendments`.

You decide whether the Regulation applies to a product (Article 2), when it was
placed on the market and whether a change is substantial. The clause set holds
the dates in `source.applicationDates` and the transition in
`source.applicationExceptions`
([FR-068](spec/functional/FR-068-cra-application-dates.md)). The submission
profile `eu-cra-2024-2847` names the date in each section title and in its
description, which the generated package prints.

### Clauses with a corrected title

Many clause titles are summaries written for this module. When a title said less than
its provision, or something else, a later release corrects it. For a title correction
under the same set key, existing facts still count. Review the evidence against the
new title and source provision, because an earlier summary can have asked for less.

The CRA and NIS2 title corrections since 0.30.0 are part of the `data2` set
revisions. The suffix identifies the pack revision and the date identifies the
source edition. Update exact set references when upgrading.

| v0.31.0 data revision | Corrected clause titles |
| --- | --- |
| `eu/cra-2024-2847@2024-11-20-data2` | `Art13(4)`, `Art13(6)`, `Art13(12)`, `Art13(17)`, `Art28(1)`, `Art28(2)`, `Art28(3)`, `Art31(1)`, `Art31(2)`, `Art31(3)`, `Art31(4)`, `Art32(1)`, `Art32(4)`, `Annex-V.7`, `Annex-VII.2(a)`, `Annex-VII.2(b)`, `Annex-VII.5` |
| `eu/nis2-2024-2690@2024-10-17-data2` | `21.1`, `2690.Annex.2`, `2690.Annex.4`, `2690.Annex.5`, `2690.Annex.6`, `2690.Annex.9`, `2690.Annex.10`, `2690.Annex.12`, `2690.Art5`, `2690.Art6`, `2690.Art7`, `2690.Art8`, `2690.Art9`, `2690.Art10`, `2690.Art11`, `2690.Art12`, `2690.Art13`, `2690.Art14` |

The same-version title correction list has no entries for v0.31.0. For the
versioned sets in the table below, record relevant evidence against the new key
so that it counts for the updated set. [FR-065](spec/functional/FR-065-clause-pack-scope.md)
describes the version rule.

### Clause sets updated in v0.31.0

| Previous set key | New set key | Added clauses |
| --- | --- | --- |
| `eu/cra-2024-2847@2024-11-20` | `eu/cra-2024-2847@2024-11-20-data2` | `Art13(1)`, `Art13(15)`, `Art13(16)`, `Art13(21)`, `Art13(22)`, `Art13(23)`, `Art14(5)`, `Art32(5a)` |
| `eu/nis2-2024-2690@2024-10-17` | `eu/nis2-2024-2690@2024-10-17-data2` | `20.1`, `20.2` |
| `nerc/cip-software@2026-12-21` | `nerc/cip-software@2026-12-23-data2` | `CIP-007-6-R2.4`, `CIP-010-4-R1.4`, `CIP-010-4-R1.5` |

### Reporting deadlines

The CRA, NIS2 and NERC CIP sets carry the rules from which a reporting clock
computes when a report is due: CRA Article 14, NIS2 Article 23(4) and CIP-008-6 R4.
Status: `not independently verified; authored and reviewed by AI agents`. The rules do
not decide whether an incident is reportable. The month of the CRA and NIS2 final
reports counts from the notification that was sent, not from the early warning.
[FR-051](spec/functional/FR-051-reporting-obligations-in-source-clause-packs.md)
defines the format.

**You need an updated reporting clock.** Each rule has a new required member,
`recipientKinds`, and the form `after_report_months` replaces
`after_notification_month`. An older clock that reads all installed packs refuses
them together and shows no deadline of any law. A new clock refuses an older release of
this pack in the same way. Update both together.

### Submission profiles

| Profile | Declared source edition and date |
| --- | --- |
| `cisa-ssd-attestation-1.0` | CISA Secure Software Development Attestation Form Version 1.0, released 2024-03-11; OMB expiration 2027-03-31 |
| `dod-cmmc-level-2` | 32 CFR Part 170, effective 2024-12-16, with the requirements of NIST SP 800-171 Rev. 2, February 2020, updated 2021-01-28 |
| `eu-cra-2024-2847` | Regulation (EU) 2024/2847, published 2024-11-20 |
| `nerc-cip-software-2026` | NERC CIP CIP-003-9, CIP-004-7, CIP-005-7, CIP-007-6, CIP-008-6, CIP-010-4 and CIP-013-2; snapshot dated 2026-12-23 |
| `nis2-2024-2690` | Directive (EU) 2022/2555, adopted 2022-12-14 and published 2022-12-27, and Commission Implementing Regulation (EU) 2024/2690, dated 2024-10-17 and published 2024-10-18 |
| `nist-csf-2.0` | NIST CSF 2.0, NIST CSWP 29, published 2024-02-26 |
| `nist-sp800-82r3-ot` | NIST SP 800-82 Rev. 3, September 2023, over SP 800-53 Rev. 5.2.0, issued 2025-08-27 |
| `nist-ssdf-1.1` | NIST SP 800-218, SSDF Version 1.1, February 2022 |
| `sox-itgc-audit-period` | Sarbanes-Oxley Act of 2002, Public Law 107-204, enacted 2002-07-30 |
| `soc2-iso27001-audit-period` | AICPA 2017 Trust Services Criteria with revised Points of Focus (2022); ISO/IEC 27001:2022, published 2022-10-25 |
| `dora-ict-change-management` | Regulation (EU) 2022/2554, dated 2022-12-14 and published 2022-12-27 |

### Source profiles

| Profile | Declared source edition and date |
| --- | --- |
| `dod-cmmc-level-2` | 32 CFR Part 170, effective 2024-12-16, with the requirements of NIST SP 800-171 Rev. 2, February 2020, updated 2021-01-28 |
| `eu-cra-2024-2847` | Regulation (EU) 2024/2847, published 2024-11-20 |
| `eu-device-gdpr-ai-act` | MDR 2017/745 module version 2026-07-19; MDCG 2019-16 Rev. 1 (July 2020); GDPR 2016/679, 2016-05-04; AI Act 2024/1689 module version 2026-07-27 |
| `nerc-cip-software-2026` | NERC CIP CIP-003-9, CIP-004-7, CIP-005-7, CIP-007-6, CIP-008-6, CIP-010-4 and CIP-013-2; snapshot dated 2026-12-23 |
| `nis2-2024-2690` | Directive (EU) 2022/2555, adopted 2022-12-14 and published 2022-12-27, and Commission Implementing Regulation (EU) 2024/2690, dated 2024-10-17 and published 2024-10-18 |
| `nist-sp800-82r3-ot` | NIST SP 800-82 Rev. 3, September 2023, over SP 800-53 Rev. 5.2.0, issued 2025-08-27 |
| `us-device-cybersecurity-hipaa` | FD&C Act § 524B module version 2026-10-15-data2; FDA premarket cybersecurity guidance module version 2026-02-03-data2; HIPAA Security Rule module version 2026-12-21 |
| `web-app-baseline` | NIST SP 800-53 Rev. 5.2.0, issued 2025-08-27; OWASP ASVS 5.0.0, 2025-05-30 |

The NERC CIP profile asks for facts that only the utility can give. Without the
CIP-002 impact rating of the system, every clause is unresolved:

```yaml
profile: nerc-cip-software-2026
context:
  responsible-entity: utility
  impact-rating: low                    # high, medium, low or none
  external-routable-connectivity: "no"  # asked for medium and high impact
  control-center: "no"
  dial-up-connectivity: "no"
```

With `low` or `none` the clauses for high and medium impact systems do not bind.
The duties for low impact systems are in CIP-003.

The US device profile names clause sets of the
[US health-law pack](https://github.com/agent-ix/spec-clauses-us-health), so
install that pack too. The profile sets no context. Without an answer, a clause
that needs one is unresolved. State in your selection:

```yaml
profile: us-device-cybersecurity-hipaa
context:
  cyber_device: "yes"                            # yes or no
  additional_cybersecurity_regulation: none_issued  # issued or none_issued
  hipaa_role: business_associate                 # or covered_entity
  clearinghouse_in_larger_organization: "no"     # yes or no
  business_associate_arrangement: contract       # or other_arrangement
```

## Development

The tooling is the official TypeSpec compiler for the types and Rust for the
tests. There is no Python.

```bash
make install        # npm ci: TypeSpec compiler, JSON Schema emitter, semantic-core
make schemas        # emit spec_objects_security/schemas/ from typespec/main.tsp
make modules        # the pinned upstream modules, Quoin (npm) and the Quire CLI (cargo install)
make test           # cargo test; needs fsl on the PATH or in FSL_BIN, and the network
make consumer-acceptance  # the ignored tests; needs PACKAGE_CONSUMER, Pandoc, Engineering Assurance and mmdr
make lint           # schemas-check, cargo fmt --check, clippy
make pack           # npm pack --dry-run
```

`cargo test` runs these suites. `corpus` validates the synthetic corpus in
`tests/fixtures/valid/` (a security repository and a second repository it links
to, named in `tests/fixtures/repos.txt`) with `quire validate --okf --strict`
against the pinned ISO, Process, Architecture and Safety modules and expects no
findings; each case in `invalid/<case>/` replaces or adds a few of those files
and must raise every diagnostic its `expected-diagnostic.txt` names.
`rule_cases` reads the flow rules and required relations from the manifest and fails
when one has no case. The case of a rule that can deny something is an invalid case
with the rule's check in brackets. The case of a rule that only puts facts into the
flow report is a row in the suite: the facts must be in the report with the rule and
not without it. Many schema refusals and link targets have a case too, but no test
checks that each has one.
`regulated_categories` checks what a carried classification without stated
categories gives.
`templates` validates each shipped template, checks that the corpus holds it
and that each `<type>.sysml.md` validates in place of its table form. The
templates of the record types that a clause set accepts are blank forms: each
fails validation unedited, and its filled form in the corpus passes.
`records` checks what `quire extract --semantic` reads from the corpus.
`bindings` checks what `quire validate` refuses in the `audit_event` access and
sink bindings.
`monitoring_contracts` applies the monitoring schemas to the streams and
results in `tests/fixtures/monitoring/`, and reads the streams with a reader of
the FR-061 session rules (`tests/support/session.rs`). It uses the semantic-core
schemas that `make install` installs, and the recorded verdicts of the crate.
`flow_monitor` generates the rule of each checkable flow rule for the model in
`tests/fixtures/flow-monitor/`, compares it with the files in `rules/` there, and
checks what the generator refuses. When the files are to change, copy the new ones
from the directory that the failed comparison names.
`make test` also compares the recorded verdicts with the `fsl` named by `FSL_BIN`, or
the one on the `PATH`, for the rule about readings too, and runs the generated rules
with it. `make monitor-integration` runs only these suites. Run it after a change of a
rule file, of the generator or of a recorded verdict, because the tests without `fsl`
cannot see that a recorded verdict is
stale. The suites with `fsl` also change each condition of those rules and expect
another verdict on an example. `monitoring_crate` checks that the crate exports each
file.
`clauses` evaluates the clause sets with `quire clauses evaluate` and runs
`quire publish-check`. `manifest` checks that Quire loads the manifest and
refuses an unknown key by name. `severity` checks that the advisory
relation checks are warnings under `--strict` and can be promoted or switched
off with `--severity`. `policy_questions` checks the `physical_operation`
category on a turbine, and that Quoin asks a question about that turbine.
`quoin_install` installs the module with Quoin in an empty home. `governance` checks the
corporate governance example with the Governance module. `readme` runs the commands of
"Install this module via npm" and "How this module is used" for a new user. `QUOIN` and
`QUIRE` can name other programs than the pinned ones.

The ignored tests make submission packages with the package consumer.
[Submission package tests](tests/data/submission-acceptance.md) says how to run them and
records the last complete run.

The Cargo package is test-only: it is never published
and is not in the npm package.

The corpus carries the templates' declarations; where a template holds `ocl`
clause fences, which strict validation reports as unchecked, its corpus copy
holds the same clauses as `filament` fences.

To add a rule, add the document to `valid/` if it needs one, then one
`invalid/<case>/` holding only the changed file, the diagnostic it must raise and
the rule's check in brackets on a line of its own. For a rule that only gives facts,
add a row to `tests/rule_cases.rs`. To add a condition to a monitor rule, add an
example that turns on it, and a row to the suite that runs the rule with `fsl`.
CI (`.github/workflows/ci.yml`) runs the same targets and is
dispatched manually.

## License

AGPL-3.0-or-later — see [LICENSE](./LICENSE).
