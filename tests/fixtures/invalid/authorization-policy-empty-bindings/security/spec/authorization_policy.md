---
id: AUTH-POLICY-001
title: "Authorization policy example"
type: authorization_policy
object: authorization_policy
policy_language: cedar
policy_file: policies/example.cedar
schema_file: schemas/example.cedarschema
cedar_entities:
  principal_type: User
  roles:
    ROLE-example: Role::"example"
  resources:
    ASSET-example: Document
  actions:
    read: Action::"read"
question_trace_bindings: []
---
# [AUTH-POLICY-001] Authorization policy example

## Purpose

Describe what access the policy governs.
