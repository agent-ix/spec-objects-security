---
id: AUTH-001
title: "AuthorizationCodeWithPkce"
type: auth_flow
object: auth_flow
---
<!-- auth_flow authoring skeleton (spec-objects-security). Fill every section with
     substantive content. Contract (manifest body_extraction asserts):
     - Frontmatter MUST carry id, title, type: auth_flow, object: auth_flow.
     - "## Flow" (H2, required) holds a fenced `mermaid` diagram.
     - "## Operations" (H2): one `### <name>` per exchange, an optional param
       table, a `Returns: <Type>[<multiplicity>]` line and optional Pre:/Post:
       lines. AuthFlow.json requires at least one operation — a flow is its
       exchanges. -->
# [AUTH-001] AuthorizationCodeWithPkce

## Flow

```mermaid
sequenceDiagram
  participant U as User agent
  participant C as Client
  participant A as Authorization server
  C->>A: authorize with code_challenge
  A->>U: prompt and consent
  U->>C: authorization code
  C->>A: exchange code with code_verifier
  A->>C: access token and refresh token
```
