---
id: SOUP-013
title: "ExampleTlsLib"
type: soup_record
object: soup_record
purl: "pkg:cargo/example-tls-lib@0.9.1"
integrity_checks:
  - change_ref: CHG-001
    method: published_sha256
    source_ref: https://example.invalid/releases/0.9.1/SHA256SUMS
    expected_digest: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    observed_digest: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    outcome: unknown
  - change_ref: CHG-002
    method: published_sha256
    source_ref: https://example.invalid/releases/0.9.2/SHA256SUMS
    expected_digest: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    observed_digest: bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    outcome: mismatched
license_fact_ref: ix://example-org/security-kb/SOUP-012
vex_statements:
  - advisory: CVE-2026-12345
    status: under_investigation
    assessed_by: Ada Example
    assessed_at: "2026-11-24"
  - advisory: CVE-2026-12345
    status: fixed
    assessed_by: Ada Example
    assessed_at: "2026-11-25"
  - advisory: CVE-2026-12346
    status: affected
    action_statement: Upgrade to the patched release.
    assessed_by: Ada Example
    assessed_at: "2026-11-25"
  - advisory: CVE-2026-12347
    status: not_affected
    justification: vulnerable_code_not_in_execute_path
    assessed_by: Ada Example
    assessed_at: "2026-11-25"
    evidence_refs:
      - ix://example-org/security-kb/TC-001
---
# [SOUP-013] ExampleTlsLib

The token API terminates TLS with this library; it serves
[FR-001](ix://example-org/security-kb/FR-001) and
[NFR-004](ix://example-org/security-kb/NFR-004).

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| component_id | UUID | 1..1 | identity |
| purl | String | 1..1 | minLength: 1 |
