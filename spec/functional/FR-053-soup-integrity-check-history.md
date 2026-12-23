---
id: FR-053
title: "A SOUP record preserves component integrity check evidence"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-security/FR-009"
    type: depends_on
---
# FR-053: A SOUP record preserves component integrity check evidence

## Description

A SOUP record may preserve one or more checks of the component revision named
by the record. Two kinds of check exist: the comparison with a published
SHA-256 digest, and the check of the supplier's own signature on the file. The
record carries change and source references, the digest of the checked file,
and the stated result. For a published digest a reader compares the two
digests and refuses an outcome that disagrees. For a signature the record
names the signer and the fingerprint of the key. The schema records evidence;
it does not authenticate the source, infer trust from a name, or decide whether
the component is acceptable.
A person's separate signed acceptance is bound to the exact committed record
revision by the consuming workflow.

## Inputs

- A `soup_record` as specified by [FR-009](./FR-009-soup-record-identity-and-promotion.md).
- Optional `integrity_checks` entries describing checks of a named component
  change against a referenced published digest or a referenced public key.

## Outputs

- A generated `IntegrityCheck` JSON Schema and an optional `integrity_checks`
  array on the generated `SoupRecord` schema.

## Behavior

- The reader of a history is the program that builds the SOUP report from these
  records and checks the signed-off integrity history. This module ships no
  reader.
- A `soup_record` SHALL admit an absent `integrity_checks` field or an array of
  zero or more integrity check entries.
- Each entry SHALL require nonempty `change_ref` and `source_ref`, `method`,
  `observed_digest` as 64 lowercase hexadecimal characters, and `outcome` equal
  to `matched` or `mismatched`. `observed_digest` is the SHA-256 digest of the
  checked file.
- `method` SHALL be `published_sha256`, `openpgp_signature` or `ssh_signature`.
- A `published_sha256` entry SHALL require `expected_digest` in the same form
  and SHALL carry no `signature`. Its `source_ref` names the place where the
  digest is published.
- An `openpgp_signature` or `ssh_signature` entry SHALL require `signature`
  with a nonempty `signer`, the `key_fingerprint` of the signing key and the
  `signature_digest`, the SHA-256 digest of the signature file, and the
  `digest_algorithm` the signature is made over: `sha224`, `sha256`, `sha384` or
  `sha512`; for an `ssh_signature` entry only `sha256` or `sha512`. An
  `openpgp_signature` entry MAY carry `signed_at`, the UTC time that the
  signature states, as `YYYY-MM-DDThh:mm:ssZ` with a month, day and time of day
  in range. An `ssh_signature` entry SHALL carry no `signed_at`. A signature
  entry SHALL carry
  no `expected_digest`, and its `outcome` SHALL be `matched`: the file, the
  signature and the key belong together. A check that fails gives no entry. Its
  `source_ref` names the place where the supplier publishes the key.
- `key_fingerprint` SHALL be 40 or 64 uppercase hexadecimal characters for an
  OpenPGP key, or `SHA256:` and 43 Base64 characters for an SSH key, and SHALL
  have the form that belongs to the method.
- `signer` SHALL be read as the name that the key or the person who recorded
  the check states. The record does not prove that the key belongs to that name.
- For a published digest a reader SHALL treat `matched` as consistent exactly when the expected and
  observed digests are equal, and `mismatched` as consistent exactly when they
  are unequal. JSON Schema alone does not compare these fields.
- A record SHALL preserve multiple entries as history without implying that a
  later entry erases an earlier result. A reader SHALL refuse the history if
  the stated outcome of any published-digest entry contradicts its digests;
  it SHALL NOT select a later consistent entry to hide an earlier contradiction.
- The schema SHALL encode evidence only. It SHALL declare no acceptance, trust,
  or acceptability field. The `signer` of a signature entry is the signer of the
  supplier's file, not the person who accepts the check.
- A person's signature over the exact committed record revision remains a
  responsibility of the consuming workflow.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-053-AC-1 | The emitted `SoupRecord` schema admits `integrity_checks` as optional, and each array item requires `change_ref`, `method`, `source_ref`, `observed_digest`, and `outcome`. | Test |
| FR-053-AC-2 | Absent, empty, and multiple-entry histories validate; a valid single entry validates; empty references, malformed digests, an unsupported method, and an unknown outcome fail schema validation. | Test |
| FR-053-AC-3 | Module extraction preserves method and outcome as supplied and its schema validates their closed vocabularies and digest shapes. This is evidence validation only; it does not establish digest/outcome consistency. | Test and inspection |
| FR-053-AC-4 | Retired here (2026-12-22): this is not behaviour of this repository. The program that builds the SOUP report from these records and checks the signed-off integrity history owns it: it accepts an empty history, for which "no vendor component check" is the accepted answer, accepts valid singleton and multiple-entry histories, and refuses a history containing any entry whose stated outcome contradicts digest equality, including when a later entry is consistent. | Withdrawn |
| FR-053-AC-5 | A complete entry of each signature method validates and keeps its signer, key fingerprint, signature digest, digest algorithm and optional signing time. An entry fails when its signature or digest algorithm is missing, its digest algorithm or signing time is malformed, its signer is empty, its fingerprint has the form of the other method, its outcome is `mismatched`, it has an expected digest, or a published-digest entry has a signature or lacks the expected digest. | Test |

## Dependencies

- **Upstream**: [FR-009](./FR-009-soup-record-identity-and-promotion.md).
- **Downstream**: The consuming signed-record workflow.
