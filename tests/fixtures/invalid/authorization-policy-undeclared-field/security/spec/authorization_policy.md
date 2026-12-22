---
id: AUTH-POLICY-001
title: "Authorization policy example"
type: authorization_policy
object: authorization_policy
policy_language: cedar
policy_file: security/policies/example.cedar
schema_file: security/schemas/example.cedarschema
cedar_entities:
  principal_type: Example::User
  roles:
    ROLE-example: Example::Role::"example"
  resources:
    ASSET-example: Example::Document
  actions:
    read: Example::Action::"invoice.read"
question_trace_bindings:
  - role_id: ROLE-example
    asset_id: ASSET-example
    verb: read
    trace_ids: [FR-001-AC-1]
  - principal_type: "Example::User"
    action: "Example::Action::\"invoice.read\""
    resource_type: "Example::Document"
    trace_ids: [FR-001-AC-2]
undeclared_field: forbidden
relationships:
  - type: governs
    target: ix://example-org/security-kb/ROLE-001
  - type: governs
    target: ix://example-org/security-kb/PERM-001
  - type: governs
    target: ix://example-org/security-kb/CLASS-001
  - type: references
    target: ix://example-org/security-kb/POL-001
---
<!-- authorization_policy authoring skeleton. The optional cedar_entities
     block maps role ids, asset ids and permission verbs to authored Cedar
     names. Each question_trace_bindings row selects exactly one key form:
     role_id/asset_id/verb for Quoin, or principal_type/action/resource_type
     for the Engineering Assurance change-impact consumer. -->
# [AUTH-POLICY-001] Authorization policy example

## Purpose

Describe what access the policy governs.
