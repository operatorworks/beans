# Review: operatorworks/beans migration plan

## Coverage map

| # | Explicit requirement | Plan location | Acceptance criterion | Status |
|---|---|---|---|---|
| R1 | Repoint all current links and install/self-update defaults | 01 Changes; 07 checklist 1 | Only `.agents/plans/**` contains the old path; the guard passes | Covered |
| R2 | Plan only: no implementation, release, binary replacement, PR, other-repo or hub writes | 00 Scope; 07 DoD | "No product changes, PRs, release or installed-binary changes" | Covered. No check limits the commit's diff to the plan directory (F11). |
| R3 | Commit only the plan on feat/operatorworks-migration and push as the verified author | 07 DoD | "committed/pushed as the verified author" | Partial. The overview still says "Draft — pending" (F4). Public-push content is unreviewed (F10). |
| R4 | No compatibility mechanisms, bridge release, dual origins, redirects or legacy manifests | 00; 03 Why; 06 | No compatibility code; old manifests untouched | Covered |
| R5 | Fresh reinstall of both managed Linux installs after release, with backups, then new-location self-update | 04 Managed 1–8; 07 checklist 8–9 | Version, digest, check-json, forced HTTPS replace | Covered. Some JSON assertions cannot be met as written (F1). |
| R6 | Short overview | 00 | — | Covered. Status text is stale (F4). |
| R7 | Numbered work packages with exact files, acceptance and tests | 01–05 | Per-package commands and gates | Covered, with interface gaps (F1, F2, F7) |
| R8 | Acceptance checklist plus a risks/open-questions file | 07; 06 | — | Covered |
| R9 | Execution handoff | 07 | Work order | Covered |
| R10 | Three independent proposals and refinement | 00 → research/decision.md | Not in packet | Gap (F4) |
| R11 | Recommend v0.5.1; Matt authorizes the annotated tag push from merged main | 03 checklist 4–5; 06 | Approved version/SHA recorded; tag type `tag`; peeled SHA matches | Covered |
| R12 | v0.3.0–v0.5.0 assets unchanged; document v0.5.1+ as the manifest-install minimum | 03 Why; 07 checklist 4 | Docs state the minimum; no release edits | Covered |
| R13 | crew raw v0.3.0: change URL only, keep checksums | 05 crew row | Existing sums verified at new URLs | Covered |
| R14 | All install paths | 02 table; 04 matrix | Latest, pinned, mirror, make install, Cargo Git | Covered. make install versioning is unverified (F8). |
| R15 | Recurrence guard: JSONL included, exclude only `.agents/plans/**`, assembled string | 01 Recurrence guard | Disposable-repo cases | Covered. It conflicts with the provenance note (F3b). |
| R16 | CI/settings audit | 03 audit table | Sanitized counts, re-run before release | Covered |
| R17 | External follow-ups, with authorization boundaries | 05 | Per-target unblock evidence | Covered |
| R18 | Consistent generic sample retarget (exampleA) | 01 Changes | — | Covered |
| R19 | Fixture provenance preserved; no regeneration from production | 01 Changes | Documented mechanical substitution | Partial. Hash consumers are unverified (F3a). |
| R20 | Preserve the ensemble Go pin and imports; record the 240 s timeout honestly | 05 ensemble | No mechanical rewrite | Covered |
| R21 | Never commit generated UI; `CARGO_BUILD_JOBS=4`; native proof on x86_64 CI | 02 Commands; 07 step 2 | Restore index.html | Covered |
| R22 | Do not rely on redirects | 00; 03 | — | Covered |

## Findings

### F1 — Blocking — 02 item 4 (promote check), 04 Managed step 4, 07 checklist 9

**Evidence:** `Outcome` (src/upgrade/mod.rs:50–55) has only `latest`, `target`, `update_available` and `upgraded`. It has no `current` field and no installed-path field. src/cli/upgrade.rs, which renders `--json`, is not in the packet.

**Failure mode:** Two acceptance criteria require JSON fields that may not exist:
- "`current` and `latest` both v0.5.1 … canonical installed path"
- "assert current/latest match the tag … and installed path"

An implementer then either fails acceptance or adds JSON fields. Adding fields contradicts 01's "No new public Rust types or flags" and changes a CLI contract without a plan entry.

**Correction:**
- Restrict JSON assertions to the four `Outcome` fields.
- Prove the current version with `"$BN" --version`.
- Prove the path by invoking the absolute executable and comparing SHA-256 before and after.
- Add an explicit precondition: read src/cli/upgrade.rs and confirm that `--json` is accepted on non-check runs (`upgrade --json`, `upgrade --version … --force --json`) and that progress lines stay off stdout. If it is not accepted, assert on the plain output lines already emitted at mod.rs:104–111 instead of adding a flag.

### F2 — Blocking — 02 item 2 and Commands; 07 checklist 3

**Evidence:**
- build.rs:62 sets `BN_VERSION` at compile time.
- The ci.yml rust job (lines 20–37) runs `make build … make verify` with no `BN_VERSION` and a default shallow checkout.
- 02 says "release CI already supplies one", but no evidence shows release.yml's CI stage passes `BN_VERSION` into the reused CI job.
- build.rs lines 1–60 are not shown, so it is unknown whether the build reruns when `BN_VERSION` changes.

**Failure mode:** The native no-force forward-upgrade journey depends on a comparable embedded version.
- In ordinary CI this either hits the "clear test precondition", which fails CI, or degrades into a skip.
- Checklist item 3 ("default higher-version file-tree upgrade without force really replaces executable bytes") then has no reliable proof in CI.
- If build.rs lacks `rerun-if-env-changed=BN_VERSION`, local runs can silently reuse a stale embedded version.

**Correction (smaller and deterministic):**
- Put the no-force forward replacement proof in the src/upgrade/mod.rs flow tests. `Request.current` is already an injected `&str` (mod.rs:38), and `cargo_bins` is injectable (mod.rs:42), so the test needs no environment variable.
- Keep the native journey for `--check --json`, the forced/pinned paths, and the curl-shim default-URL assertion. None of these depend on version comparability.
- Only if a native no-force journey is still wanted, set `BN_VERSION` explicitly in the ci.yml rust job env, and verify that build.rs reruns on it.
- Gap: the packet shows no existing test module in mod.rs. Write "extend or add" instead of "extend existing".

### F3a — Blocking — 01 fixture substitution

**Evidence:** config-codec.json:3–4 declares `source_sha` and `harness_sha256`. native.py:4 calls corpora "immutable static oracles with recorded provenance". The packet does not show which file `harness_sha256` digests, or whether tools/verification recomputes it or a corpus digest.

**Failure mode:** If `harness_sha256` covers tests/domain/config_codec.rs, the corpus file, or a verification-recorded digest, the planned edits fail `make verify` on Linux x86_64 CI. A hurried fix might then "regenerate" provenance, which the brief forbids.

**Correction:** Add a pre-edit step:
1. Locate every consumer of `source_sha` and `harness_sha256`, and any corpus digest list under tools/verification.
2. If none of them is enforced, keep both values byte-identical and add the substitution note.
3. If one is enforced, stop and record an owner decision on how a mechanical, documented substitution is attested. Do not recompute the hash from production output.

Acceptance: `make verify` passes, and the fixture diff touches only the matching encode/read case.

### F3b — Blocking — 01 guard vs. fixture provenance note, and 03 stale-release documentation

**Evidence:**
- The guard scans every tracked file except `.agents/plans/**`.
- 01 requires "record the exact substitution in docs/verification.md".
- 03 requires README/docs/release.md text explaining that the old manifests point elsewhere.

**Failure mode:** Writing the exact old→new substitution, or naming the stale asset origin in docs, trips the guard. Two mandatory requirements conflict, and CI fails on the first implementation commit.

**Correction:**
- Docs describe the substitution and the stale releases without the literal old owner/repository path, for example "the retired personal owner" plus field names and byte-length deltas.
- Alternatively, put the literal before/after record in the plan directory and link to it.
- Add a disposable guard case: a docs file mentioning the retired owner only generically must pass.

### F4 — Blocking (for this session's deliverable) — 00 Status and Design; R10

**Evidence:**
- 00 says "Status: Draft — panel selection/refinement pending" and "Panel and final reviewed snapshot hash will be recorded after refinement".
- The selected rationale shows selection has already happened.
- research/decision.md and research/probes.md are referenced, but neither is in the packet.

**Failure mode:** The pushed plan presents itself as unfinished. The required "three independent proposals and refinement" deliverable cannot be checked, and the probes file may omit the 240 s timeout supplement.

**Correction:** Before commit, add a planning-session checklist item to:
- set the status to the reviewed state;
- record three anonymized proposals, the selection, three refinements and their dispositions in research/decision.md;
- record the timeout result in research/probes.md;
- record the final snapshot hash.

Acceptance: no "pending" text remains in the plan directory.

### F5 — Improvement — 02 item 4, 03 Work surfaces (manifest-origin assertion)

**Evidence:** release.yml:196–198 builds manifest URLs from `$GITHUB_REPOSITORY`.

**Failure mode:** An assertion that compares the packaged manifest against `$GITHUB_REPOSITORY` is tautological. It cannot detect a divergence between the workflow's origin and the compiled `DEFAULT_BASE_URL` or install.sh's `default_base`. That divergence is exactly the migration bug class: the release publishes, smoke uses `--version` pins at the same origin, and default-latest clients break.

**Correction:** Compare all four asset URLs against the literal base taken from the source tree. Extract `default_base` from distribution/install.sh and assert it equals the `DEFAULT_BASE_URL` string in src/upgrade/mod.rs, or compare against the literal `https://github.com/operatorworks/beans/releases`. Fail the package step on mismatch. This complements the existing promote job, whose plain `upgrade --check --json` already exercises the compiled default.

### F6 — Improvement — 01 Recurrence guard placement and local execution

**Evidence:**
- The ci.yml rust job has `needs: ui` (line 22), so "immediately after checkout, before expensive checks" still waits for the UI build.
- 01 requires running "the exact CI run block" locally and in disposable repositories without "a second copy". An inline YAML block cannot be executed exactly without extracting or copying it.

**Failure mode:** Disposable validation and pre-merge local runs test a copy, so the CI block and its tests can drift. Developers' `make ci` also never runs the guard.

**Correction:**
- Put the same `git grep` command in a Makefile target (for example `location-check`). This is not a standalone scanner or config layer.
- Call it from ci.yml in a lightweight job without `needs: ui`, or first in the rust job.
- Optionally add it to `make ci`.
- Run the disposable-repo cases against that target.

### F7 — Improvement — 02 item 3 (empty `BN_RELEASE_BASE_URL`)

**Evidence:**
- notice.rs:119–122 treats empty as unset.
- src/cli/upgrade.rs and install.sh's base resolution (beyond line 10) are not in the packet.
- `release_base` rejects anything that is not https or file (manifest.rs:19–27).

**Failure mode:** The plan asserts that "unset and empty" both select the default. If the CLI passes an empty string through, the test fails, and the implementer may "fix" behavior that is out of scope.

**Correction:** Record current empty-value behavior for the CLI and installer first. Assert that the default URL is used when the variable is unset. Assert empty-value behavior as it is observed today, and raise any change as a separate decision.

### F8 — Improvement — 02 table (Full source), 04 matrix (make install)

**Evidence:** The Makefile install target (lines 51–53) runs `cargo install --locked --path . --force` with no visible `VERSION` wiring. Makefile lines 1–37 are not shown.

**Failure mode:** `make install VERSION=v0.5.1` may embed a git-derived or placeholder version, so the matrix's version assertion fails ambiguously.

**Correction:** Verify how `VERSION` maps to `BN_VERSION`. If no mapping exists, document `BN_VERSION=v0.5.1 make install`, or rely on the annotated tag checkout and assert `bn --version`.

### F9 — Improvement — 03 recovery paragraph; 04 Rollback

**Evidence:**
- docs/release.md:119–121 says to mark an older release latest when promote fails.
- The plan forbids promoting v0.5.0 as a "working fallback" but never says what `latest` should point to if v0.5.1 is defective after being marked latest.

**Failure mode:** During an incident, the operator has no defined target state for `latest`.

**Correction:** State the decision explicitly:
- **v0.5.1 binary defective:** with Matt's authorization, re-mark v0.5.0 as latest. Its old-origin URLs make new-default clients fail closed with "asset URL is outside the release", and they never install the defective binary. Then fix main and tag v0.5.2.
- **Only the post-promote check was transient:** re-verify and leave v0.5.1 as latest.

Document that the fail-closed outcome is intended, not a working fallback.

### F10 — Improvement — 05 ensemble inventory; 05 deferred docs; 00 confirmation digest

**Evidence:**
- operatorworks/beans is public.
- The ensemble inventory came from an authenticated archive whose "private source" stays in scratch.
- 05 commits ensemble file paths and line numbers, local `/workspace/...` document paths and personal-owner repository names to the public branch.

**Failure mode:** Pushing publishes private-repository structure and local paths. Once pushed, they may be cached or indexed even if later removed.

**Correction:** Before push, have Matt confirm that publishing this inventory in a public repository is acceptable. Otherwise:
- reduce ensemble to counts by category (module, import, deploy script, docs) with a pointer to a private tracker;
- describe the shared agent docs by role rather than path.

### F11 — Improvement — 07 planning-session DoD

**Evidence:** "Commit only the plan" is a hard constraint. Raw panel transport artifacts are retained locally, and generated UI must never be committed.

**Failure mode:** No acceptance check prevents transport artifacts, scratch outputs or UI assets from entering the plan commit.

**Correction:** Add these planning-session acceptance checks:
- `git diff --name-only origin/main...HEAD` lists only files under the plan directory.
- The tree is clean after commit.
- The pushed branch head equals the local commit.
- The author is verified.

## Summary

Four blocking corrections, all local to the selected design:
- F1: align the JSON assertions with the real `Outcome`.
- F2: move the forward no-force replacement proof to the injectable `Request.current` unit flow.
- F3a/F3b: resolve the fixture-hash consumers, and stop the guard from conflicting with the provenance and stale-release documentation.
- F4: finalize the status and proposal/refinement records before push.

No finding requires a different architecture. The direct repoint, the CI guard (better hosted as a make target), the strict validation, the v0.5.1 authorization gate and the preserved Go pin all satisfy the stated constraints.
