# 5. Proposed follow-ups outside this repository

Status: Deferred and outside this implementation scope. No external repository, request or PR was changed or created.

These are planning handoffs, not filed requests or authorized changes in this session. No other repository or shared document is edited. Each future task belongs in the target's normal tracker/PR workflow; no canonical request ID exists yet. Op files/discovers the target issue only when execution is authorized, links this plan and records its eventual URL. Every follow-up is non-blocking for packages 1–4 because the Rust distribution owns no cross-repository runtime dependency. Their consumers need their own integration verification.

## Operatorworks: Op can execute through normal PR review

| Owner/target | Exact current files | Change and acceptance |
| --- | --- | --- |
| Op, operatorworks/crew | .github/workflows/engine-fixtures.yml:51; .github/workflows/integration-api.yml:148 | Replace the v0.3.0 raw download URL owner with operatorworks. Preserve pinned tag, asset names and both SHA-256 sums. Download both architecture assets at new URLs, verify existing sums and pass fixture/API workflow checks. Do not introduce manifest installation here. |
| Op, operatorworks/switchboard, openpane, latchlane | No references reported by user | Recheck active tracked content before declaring complete; no proposed change without an actual hit. |

crew locations were independently reverified through GitHub contents APIs. Both Linux raw assets were downloaded from the new repository during planning and matched crew’s current pinned SHA-256 values. The future PR must still pass its fixture/API workflows. The stale release manifest restriction does not affect a raw download.

## Outside operatorworks: Matt's authorization required before changes

| Target/decision owner | Exact files and lines | Proposed action/acceptance |
| --- | --- | --- |
| mattsp1290/forge, Matt | Dockerfile:5; docs/production-deployment.md:29; scripts/guest.py:28 | Repoint BEANS_REPOSITORY to https://github.com/operatorworks/beans.git and links/raw v0.3.0 bn-linux-aarch64 download to new owner. Commit bb55b2aa253a63cb18d8e4357ca8958d3fd5ad0b resolves in the new repository (verified via commits API); preserve that pin. Run target Docker/guest checks; do not silently switch to Rust main if pinned build interfaces differ. |
| mattsp1290/lotel, Matt | docs/issue-tracking.md:3 | New Beans link resolves; target docs checks pass. |
| mattsp1290/glurp, Matt | docs/release.md:4 | New Beans link resolves; target docs checks pass. |
| mattsp1290/ensemble, Matt | See inventory below | Preserve working Go dependency until a separate authorized dependency decision; split raw CLI/download and doc changes from module/import decisions. |

These forge/lotel/glurp line numbers were reverified via contents APIs. No proposal is an external authorization.

## ensemble Go dependency: measured result and safest action

The target is a Go consumer of `github.com/mattsp1290/beans v0.1.2-0.20260627010006-41494f6ad0bb`. Rust main has no go.mod and cannot replace that API. A disposable source archive was built read-only relative to all existing repositories, using GOFLAGS=-mod=mod, GOMAXPROCS=4, `go build -p 4 ./...`, isolated Go caches and automatic go1.26.3 from target go.mod. The default proxy configuration (`https://proxy.golang.org,direct`) build passed. A warmed-cache GOPROXY=direct build passed. A separate initially empty-cache GOPROXY=direct download of the exact Go pseudo-version also passed. A full build with the separate direct cache timed out after 240 seconds; it did not establish either compilation failure or complete uncached-direct reproducibility. See research/probes.md for limits. No private source, environment dumps or full compiler logs are committed.

Recommendation: leave go.mod/go.sum and old Go import strings unchanged in this migration's follow-up; the tested pin still builds. Do not add allowances for them in the Rust repository guard. Do not rely on old repository availability as an ongoing guarantee. If Matt wants to remove this Go dependency's old module identity, propose a separate Go ownership/vendoring/extraction decision with license/provenance review and a reproducible source pin. Do not mechanically rename imports to operatorworks/beans or cut a new Rust release to satisfy a Go module. That separate decision does not block shipping the Rust URL migration.

Current active inventory, reverified from the scratch archive:

- deploy/update-production.sh:46,70,517 (BEANS_MODULE): inspect whether each builds Go code or fetches a CLI. Preserve module-building behavior until an authorized replacement exists.
- go.mod:13; go.sum:295–296.
- internal/config/validate.go:9; internal/core/issue.go:3; internal/core/issue_alias_test.go:7.
- internal/tracker/postgres/adapter.go:12; pipeline_spawn.go:12; pipeline_spawn_integration_test.go:16; pipeline_verdict.go:8; pipeline_verdict_test.go:6; workflow.go:4; workflow_test.go:6 (all seven latter paths are under internal/tracker/postgres/).
- test/integration/e2e/pgtracker.go:52,76.
- docs/multi-repo-workspace-routing.md:131; docs/operations.md:915; docs/tracker-adapters.md:25,92; docs/idp-sandbox-runbook.md:46; docs/spec-deviations.md:249; docs/design/eino-pipeline-child-sub-bean-representation.md:21; docs/design/eino-pipeline-ready-for-review-parking.md:68. Replace only product links; keep actual Go module documentation accurate until its dependency changes.

The user's shorter pipeline filenames resolve under internal/tracker/postgres/. Additional hits in .agents/plans, review records and swarm history are historical and remain unchanged. A dependency change requires Matt's authorization, then both default-proxy and isolated-direct build/integration checks in the target. Passing a download or compile is not proof of runtime tracker correctness.

## Deferred documents and no-change records

- mattsp1290/hub: historical handoff/issue notes only; leave untouched. The Beans hub remotes are empty per user; no hub configuration migration is required or authorized.
- mattsp1290/dotfiles: no references reported; no planned change.
- **Doc updates for Compy/Op**: /workspace/agent-cli-setup/tools.md, /workspace/agent-cli-setup/repo-toolchains.md, /workspace/agent-cli-setup/landr-research/Compy.md. Repoint product/source install links and record the Rust install instructions after the release. These are document follow-ups, not changes in this repository. Access and exact current lines were not available here; the document owner verifies before editing.
- Ignore stale GitHub code-search attribution as transfer-index lag; use actual file contents and revisions.

Unblock evidence for each future external task: Matt's authorization where required, a target tracker/PR URL, exact source revision, successful target checks and unchanged pins/checksums where specified. Do not mark a proposed request accepted or completed without that evidence.
