---
id: AUTH-POLICY-IDS
title: "Cedar entity id forms"
type: authorization_policy
object: authorization_policy
policy_language: cedar
policy_file: policies/example.cedar
schema_file: schemas/example.cedarschema
cedar_entities:
  principal_type: Example::User
  roles:
    ROLE-space: 'Example::Role::"billing clerk"'
    ROLE-non-ascii: 'Example::Role::"Pflegekräfte"'
  resources:
    ASSET-example: Example::Document
  actions:
    read: 'Example::Action::"invoice:read"'
    approve: 'Example::Action::"approve \"final\""'
question_trace_bindings:
  - principal_type: Example::User
    action: 'Example::Action::"invoice:read"'
    resource_type: Example::Document
    trace_ids: [FR-001-AC-1]
  - principal_type: Example::User
    action: 'Example::Action::"approve \"final\""'
    resource_type: Example::Document
    trace_ids: [FR-001-AC-2]
---
# [AUTH-POLICY-IDS] Cedar entity id forms

## Purpose

Describe what access the policy governs.
