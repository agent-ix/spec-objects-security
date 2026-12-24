---
id: CORS-001
title: "TenantApiCorsPolicy"
type: cors_policy
object: cors_policy
---
<!-- cors_policy authoring template (spec-objects-security). Fill every section with
     substantive content. Contract (manifest body_extraction asserts):
     - Frontmatter MUST carry id, title, type: cors_policy,
       object: cors_policy.
     - "## Origins" (H2, required): the allowed origins.
     - "## Invariants" (H2): CorsPolicy.json requires at least one clause. -->
# [CORS-001] TenantApiCorsPolicy

## Origins

- `https://app.example.com` — the first-party tenant console.
- `https://*.tenant.example.com` — per-tenant vanity hosts, exact-suffix matched.
- No wildcard origin, and no origin is echoed back unvalidated.

## Invariants

The clauses this policy asserts. Each clause owns one `filament` fence under its
own `### <clauseId>` heading.

### NoWildcardOrigin

```filament
not self.allows_wildcard_origin
```

### CredentialsNeverWithWildcard

```filament
self.allow_credentials implies size(self.allowed_origins) > 0
```
