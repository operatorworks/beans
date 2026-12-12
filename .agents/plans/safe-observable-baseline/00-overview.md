# Milestone 1 — Safe, observable baseline

Status: Ready. This branch contains planning documents only.

A fresh install can describe its binary before opening a hub. With a hub, an operator can verify selected project, diagnose setup and inspect ambiguous records without changing history. Automation can tell a rejected input from a locally committed mutation whose remote outcome is unknown.

## Application context

```json
{
  "application_context": {
    "has_active_users": false,
    "backward_compatibility_required": false,
    "feature_flags": "not-applicable",
    "confirmation_digest": "425f63e17d53747604474c0376218a8193ddb5510df8b3c4370af9f05376cafa",
    "confirmed_at": "2026-12-12T17:32:00-05:00"
  }
}
```

## Work packages

1. [Binary and project](01-binary-and-project.md) binds CLI, health and inventory to the compiled assets, parser and existing resolver.
2. [JSON results](02-json-results.md) carries execution facts to one versioned renderer, including parse failures.
3. [Setup and inventory](03-setup-and-inventory.md) checks a fresh machine and reports existing Markdown issues offline.
4. [Execution handoff](04-execution-handoff.md) verifies real binaries and consumes the separately owned hardening and distribution changes.

This change spans native CLI, HTTP health, build metadata, docs and fixtures. The current server dispatch passes only the explicit project. Channel delivery already distinguishes uncertain outcomes, while ordinary Clap errors exit before command dispatch. The [decision record](research/decision.md) explains the chosen boundaries. Release qualification depends on merged evidence for beans-lacx and PR 28. Both pins are pending. Capture merge SHAs and fixture names before qualifying the combined binary. No migration, feature flag or release operation is required.

## Ownership and delivery

| Existing issue | Work package and acceptance |
|---|---|
| beans-yr7a / beans-ral5 / beans-wrfe | 01, project parity, binary asset status and generated command inventory |
| beans-pz6d | 02, v2 mutation and error fixtures |
| beans-eqzu | 03, fresh-machine setup and revised prime guidance |
| beans-38a0 / PR 28 | Other release worker, canonical identity and distribution fixtures gate 04 |
| beans-lacx | Other hardening worker, refused writes and writer-state fixture gate 04 |

Base b9d3c8c6a688c65332ba90b8445d40d9bde1b41b was clean. Deliver only this directory on plan/safe-observable-baseline. Verify the pushed commit with git ls-remote and verify the branch has zero open PRs.

Opus, Sol and Grok completed proposals, a bounded divergence pass and constructive refinement. Reviewed packet SHA-256: 84fb6fe0ea196b147657b96977f852b7e2ee661909b2b8929b673bce2d54c1be. Subsequent clarifications are recorded in [dispositions](research/refinement/dispositions.md).
