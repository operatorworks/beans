# beans-pfg6: durable mutation identity and publication receipts

Persist a clone-local operation reservation (caller ID, SHA-256 of typed intent,
nonce) under the hub lock before Apply. Commit an immutable operation result
alongside the authored effects so fetched history can resolve a repeated ID.
Reject a reused ID with different intent before applying. Preserve uncertain
interrupted reservations for explicit recovery instead of guessing and duplicating.

Expose `--operation-id` and HTTP `operation_id`, generate an ID when omitted,
and return a receipt on success and failure: operation ID, digest, result,
local commit, remote ref, publication state, retryability, exact recovery argv.
Restore operation adapter output on replay. Keep the verified three-push bound,
add bounded random backoff to contention, preserve existing ownership safeguards.

Validate typed digest sensitivity, crash reservation behavior, no-sync and failed
publication receipts, CLI and HTTP retries, eight concurrent writers against a
scratch bare remote, same-ID races and mismatched intent. Run make ci and native
verification controls with ~/op-ci/notrace.env sourced. Review correctness then
maintainability through Codex subscription CLI only; fix verified findings.
Commit locally, restore generated UI assets, verify a bundle containing branch
commits off origin/main, and record evidence in ../STATUS-sol.md. No real hub
access, push, PR, merge, release, or feature flag.


Review refinements: keep caller retries publication-only with fresh invocation
ownership; stage owned paths before completed metadata; publish incomplete
recovery identities as blockers. Reconcile a proven single equivalent offline
commit with the authoritative remote result. Preserve unowned history and stop
rebases that fold distinct authored effects. Save issue scope/path/suggestions,
retain post-publication error receipts and native recovery path bytes, and teach
the skill barrier to validate the exact accompanying operation result. Native
Verus is unavailable on this aarch64 host; execute coverage controls separately.

Recovery snapshots pin the staged Git tree, commit only verified owned paths,
and save later hand edits independently. Corrective replay amends its current
owned commit; unresolved revalidation quarantines publication. Protect every
older pending event on all rebase paths, reject newly introduced relationship
cycles, preserve immutable evidence, and report lock-unavailable state without
unlocked Git reads. Use effective global intent and synchronized HTTP retry scope.

Maintainability refinements: retire staging evidence at verified commit, measure
amended authored effects against the parent, use the shared project identity
ledger without changing revisions on no-ops, derive channel delivery from durable
receipts, and deliver human receipts through bounded diagnostics.
