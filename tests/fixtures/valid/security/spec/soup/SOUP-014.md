---
id: SOUP-014
title: "ExampleGatewayFirmware"
type: soup_record
object: soup_record
purl: "pkg:generic/example-gateway-firmware@4.2.0"
integrity_checks:
  - change_ref: CHG-003
    method: openpgp_signature
    source_ref: https://example.invalid/keys/release.asc
    observed_digest: cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc
    outcome: matched
    signature:
      signer: "Example Release Signing <release@example.invalid>"
      key_fingerprint: 0123456789ABCDEF0123456789ABCDEF01234567
      signature_digest: dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd
      digest_algorithm: sha512
  - change_ref: CHG-004
    method: ssh_signature
    source_ref: https://example.invalid/keys/release.pub
    observed_digest: cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc
    outcome: matched
    signature:
      signer: "Example Release Signing"
      key_fingerprint: "SHA256:0123456789abcdefghijABCDEFGHIJ0123456789+/a"
      signature_digest: dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd
      digest_algorithm: sha512
---
# [SOUP-014] ExampleGatewayFirmware

The supplier signs each firmware file; it serves
[FR-001](ix://example-org/security-kb/FR-001).

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| component_id | UUID | 1..1 | identity |
| purl | String | 1..1 | minLength: 1 |
