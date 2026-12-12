# Harden bn serve

Status: Implemented on the feature branch

This P0 changes the local HTTP and browser contracts. The existing listener lets a request reach Git with the serving process's rights. Reject it before body extraction, SSE subscription, index access or write dispatch. Keep the CLI's Git transaction and stored hub format intact.

## Application context

```json
{
  "application_context": {
    "has_active_users": false,
    "backward_compatibility_required": false,
    "feature_flags": "not-applicable",
    "confirmation_digest": "df05554de87787292a8d2d3348822c3857680691a321d78d57f0b5f686a000ea",
    "confirmed_at": "2026-12-12T22:31:00Z"
  }
}
```

## Change and evidence

Bind a concrete loopback socket, derive allowed authorities from its actual port, and hand one launch credential privately to the operator. Every request crosses a single admission layer before entering events or fallback dispatch. The public bundle reads its launch fragment and uses X-Bn-Token for JSON, streaming events and hub images. A shared path decoder keeps the admission decision aligned with the dispatcher. The external review observed health and private reads returning 200 and a cross-origin issue write returning 201 with a pushed commit.

Choose a header-only client to keep credentials scoped to the exact origin and to make possession necessary even for reads. The price is replacing two implicit browser fetch paths. [Decision record](research/decision.md)

## Work packages

1. [Listener and admission](01-admission.md) defines ports, authority, provenance, methods, credentials and errors.
2. [Browser and clients](02-browser-and-clients.md) covers launch delivery, authenticated transport, UI, docs, CLI help and shell consumers.
3. [Verification](03-verification.md) covers unit, native HTTP, browser and local Git acceptance.
4. [Execution handoff](04-execution-handoff.md) orders integration, implementation review, release smoke and recovery.

Go only when requests rejected by each gate invoke zero writes, the hardened scratch run leaves the origin unchanged through all denials, the positive JSON control advances it once, and the UI handles events, images and restart. No remote access mode, data migration or feature flag. Historical baseline is supplied evidence. The live check is for the hardened candidate. All heavy verification belongs on the build host.

## Review coverage

Opus, Sol and Grok completed independent proposals and fresh constructive refinements. Reviewed packet SHA-256: `74275d5840e3abebd2ed11667625d91061b5c3244118b5880f2036e0acc7e4d8`. Later local edits clarify the writer seam, readiness, credential-file cleanup, path handling and single-factor denials. [Refinement dispositions](research/refinement/dispositions.md)

The runnable baseline replay requested for the vulnerable binary is outside this defensive plan. The fixed-build regression includes all three historical request classes and a positive Git control. See the [implementation results](implementation-results.md) and [review dispositions](gauntlet-summary.md).
