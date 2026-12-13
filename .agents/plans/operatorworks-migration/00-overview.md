# Operatorworks migration

Status: Authorized source implementation complete for v0.5.1. The historical fixture exception is confirmed and the original digest is enforced. Local test results and the review record are linked below. Native Linux x86_64 proof, merged-commit CI, publication and live post-release verification remain pending. No release, tag or PR was created.

Evidence: [implementation results](implementation-results.md), [review record](review-record.md), [gauntlet summary](gauntlet-summary.md).

Repoint bn's release origin and every active repository link to operatorworks/beans, then publish an explicitly authorized new patch release and freshly reinstall the two managed Linux binaries. Matt confirmed v0.5.1; root Cargo metadata and lock now agree at 0.5.1. Existing binaries are replaced by fresh installs; no backward-compatibility work is planned.

## Application context

```json
{
  "application_context": {
    "has_active_users": false,
    "backward_compatibility_required": false,
    "feature_flags": "not-applicable",
    "confirmation_digest": "e79d5f9430f9c67489f279446e739ea122b0882d4b1f2bcc7c3c69dee9e99c9d",
    "confirmed_at": "2026-12-12T01:09:27Z"
  }
}
```

User-confirmed standing defaults and the explicit 2026-12-11 correction apply: no active outside users, no compatibility requirement, no feature flags. No redirects are relied on.

## Design and evidence

Change type: repository-location/configuration migration, release preparation and regression coverage. Affected areas: Rust upgrade/default notice origin, POSIX installer, docs, package metadata, config fixtures and GitHub workflows. Preserve schema 1 and strict asset validation. Current flow becomes: installer/upgrade default → new repository manifest → same-origin asset → checksum → executable smoke → atomic replacement. BN_RELEASE_BASE_URL continues to supply an explicit HTTPS or file mirror base.

Verified at origin/main b9d3c8c: current package version 0.5.0; no Go module; release package uses GITHUB_REPOSITORY; existing three release manifests still embed the old asset location. A new release is therefore mandatory. Leave those releases untouched and document v0.5.1+ as the manifest-install minimum. Managed x86_64 and aarch64 installations get fresh installers plus backups after publication.

Selected approach: direct repoint, an inline CI guard and one coherent implementation/version preparation merge, followed by separately authorized publication. This minimizes new layers while preserving strict validation. Selection and comparison: [research/decision.md](research/decision.md). Opus, Sol and Grok completed three independent proposals and a full constructive refinement pass through their subscription CLIs. Sol also supplied the bounded divergence proposal. The focused follow-up completed for Opus and Sol; Grok timed out (600 seconds), and its longer retry was intentionally stopped when a new source finding made that packet incomplete. No native replacement was used. The final reviewed packet SHA-256 is `a0bff12fe88c57b639c91c9755375eb21d104d55dbc969d32f22a643f492c8d4` ([packet](research/focused-follow-up-packet.md)); do not present it as three-seat approval of the original snapshot. Caller-verified command/checklist corrections followed; the fixture resolution and live Spark procedure in this follow-up are outside that reviewed snapshot; they receive a quick consistency self-review, as requested. See [dispositions](research/refinement/dispositions.md) and [final document inventory](research/final-snapshot.json). Research and actual isolated Go probes are distinct from product tests proposed for implementation. No heavyweight Rust builds are needed for planning.

## Scope and gates

The authorized implementation changes source, fixtures, docs, CI/release workflow checks and root Cargo version/metadata on the requested branch. No PR, release, tag, workflow dispatch, production hub access, other-repository edit or managed-binary replacement is in scope. Preserve the immutable historical export at `tests/fixtures/native-baseline/cmd/bn/testdata/beans_export_2026-09-10.jsonl` and exempt only that exact fixture path, alongside historical plans, from the recurrence guard with a documented comment. Its nine references are historical issue prose; its recorded digest still matches. Keep the guard strict everywhere else, including all other JSONL files. Matt can override this decision before implementation; no answer or panel refresh is needed for readiness under this follow-up request. See [fixture evidence and decision](research/fixture-guard-gap.md) and [risks and decisions](06-risks-and-open-questions.md). Tag push requires Matt's approval of the version and merged main SHA.

Local success is measurable: guard and existing suites pass; six new-release assets have new-origin URLs; release smoke/promotion pass; [Live Spark integration testing](04-post-release-verification.md#live-spark-integration-testing) covers every documented install path, real HTTPS replacement and isolated/real hub reads; both managed installs report the right version/target and exercise actual replacement. A forward default HTTPS upgrade requires two published new-origin releases; ask Matt whether to authorize a tiny v0.5.2 for that purpose, otherwise defer to the next authorized release; file-tree forward-upgrade coverage and real same-version HTTPS replacement are required now.

## Document map

1. [Location and contracts](01-location-and-contracts.md): links, defaults, fixtures and recurrence guard.
2. [Install and upgrade verification](02-install-and-upgrade-verification.md): existing test extensions and documented install contracts.
3. [Release and settings](03-release-and-settings.md): read-only audit, version bump, dry run, authorization and tag checklist.
4. [Post-release verification](04-post-release-verification.md): Live Spark integration testing (primary aarch64 acceptance), lighter x86_64 checks, fresh managed installs and rollback.
5. [External follow-ups](05-external-follow-ups.md): exact target files, owners and authorization boundaries.
6. [Risks/open questions](06-risks-and-open-questions.md): real remaining owner decisions and release gates.
7. [Execution handoff](07-execution-handoff.md): dependency order, acceptance checklist and deferred work.

## External request map

No requests were filed. Canonical future locations are each target's tracker/PRs, recorded by Op when authorized. operatorworks/crew is an existing raw-asset consumer; forge/lotel/glurp consume source, assets or links; ensemble consumes the historical Go API and currently builds with its unchanged pin. All are non-blocking for local packages 1–4. Package 5 lists source evidence, precise requests and unblock contracts. Outside-operatorworks edits require Matt's authorization. Shared agent document owners perform separate doc updates. No new repository is proposed.

## Acceptance summary

- [x] Package 1 preserves the exact historical export and provenance digest; the commented exact-path exception leaves every other tracked product file guarded.
- [x] Authorized local packages 2–3 changes and install/upgrade regressions are complete: direct repoint, no bridge/compatibility code or flags, confirmed v0.5.1. Full local CI passed.
- [ ] Merged-commit native x86_64 proof, release dry run, publication/smoke/promotion and fresh managed reinstalls remain pending.
- [ ] Complete [Live Spark integration testing](04-post-release-verification.md#live-spark-integration-testing): all five fresh install paths, digest checks, real HTTPS check/replacement, disposable hub reads and local write/sync round trip, then a read-only real-hub list. Heavy source builds run only on Spark with at most four jobs; x86_64 checks are secondary.
- [ ] Record forward HTTPS upgrade as passed only with a genuine newer published release; otherwise record deferred and Matt's decision on a second tiny authorized release. See the full [acceptance checklist](07-execution-handoff.md#acceptance-checklist-requirements-not-a-claim-of-completion).
