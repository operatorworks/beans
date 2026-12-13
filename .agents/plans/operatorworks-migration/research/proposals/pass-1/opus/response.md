# Proposal: one authoritative URL, a guard against the old location, and a clean v0.5.1 cutover

## Central idea

Treat the migration as a literal-location change with no compatibility layer.

1. Every place that names the release location is rewritten to `https://github.com/operatorworks/beans/releases`. Today that means one Rust constant, one installer default and the documentation and test literals.
2. A new tracked-file guard runs in CI so the old `owner/beans` pair can never come back.
3. v0.5.1 is the first release whose manifest points at the new location. The two managed Linux installs move to it by a fresh reinstall, not by self-update, because v0.5.0 binaries point at a repository that no longer exists.

Older manifests (v0.3.0–v0.5.0) stay untouched. They are documented as not installable through the manifest path.

This session delivers only the plan files, committed on `feat/operatorworks-migration` and pushed. Everything below is executed in a later, separately authorized session.

## Ownership and module boundaries

| Concern | Owner | Boundary |
|---|---|---|
| Self-update default | `src/upgrade/mod.rs` (`DEFAULT_BASE_URL`) | Already the single Rust source. `notice.rs` and `cli/upgrade.rs` consume it and stay unchanged. |
| Installer default | `distribution/install.sh` (`default_base`) | Standalone shell. It cannot import Rust, so it gets its own literal, and a test pins it. |
| Manifest generation | `release.yml` via `$GITHUB_REPOSITORY` | Already location-agnostic, so no change. |
| Location guard | **new** `tools/location_guard.py` | Repo-wide. It reads tracked files only and excludes only `.agents/plans/**`. |
| Docs | README, `docs/cli.md`, `docs/release.md` | Prose only. |
| Test literals | `tests/domain/config_codec.rs` and `tests/fixtures/expected/config-codec.json` | Must change together. |
| External repos | Follow-up list only | No edits, issues or PRs from this work. |

## Exact change points (for the execution session)

1. `src/upgrade/mod.rs:23`: change `DEFAULT_BASE_URL` to `"https://github.com/operatorworks/beans/releases"`.
2. `distribution/install.sh:10`: change `default_base` to the same value.
3. `README.md:24` (install one-liner) and `README.md:60` (Releases link).
4. `docs/cli.md:254`: the `BN_RELEASE_BASE_URL` default.
5. `docs/release.md:23,35`: URL references.
   - Add a **new** subsection, "Supported manifest installs".
   - It states that v0.5.1 is the first supported release. v0.3.0–v0.5.0 manifests name the old location. With the new base, `manifest::validate` rejects them (`asset URL is outside the release`) and so does `install.sh:134` (`unexpected asset URL`).
   - Consequence: `bn upgrade --version` and `BN_INSTALL_VERSION` cannot roll back below v0.5.1. Rollback below that means restoring a preserved binary.
   - Amend "Recovery" (lines 130–131) to match.
6. `tests/domain/config_codec.rs`:
   - Lines 154–155: change the remotes to `https://github.com/operatorworks/beans` and `git@github.com:operatorworks/beans.git`.
   - Lines 137 and 143: change the `exampleA` samples to `operatorworks/exampleA` for consistency.
7. `tests/fixtures/expected/config-codec.json:704,705`: the matching expected values.
   - Assumption: this fixture is compared literally and edited by hand. If a generator exists, regenerate with it instead.
8. **New** `tools/location_guard.py`:
   - Builds the forbidden needle from parts, for example `old = "matt" + "sp1290"`, so the file never matches itself.
   - Scans the output of `git ls-files -z` as bytes, case-insensitively, for `<old>/beans` with either `/` or `:` before it. This catches HTTPS, SSH and raw-content forms.
   - Excludes only `.agents/plans/**`. JSONL, `ui/`, workflows, `tools/verification`, `AGENTS.md` and `CLAUDE.md` are all included.
   - Prints `path:line` for each hit and exits 1 on any hit.
9. **New** `tools/tests/location_guard_test.py`, with these tests:
   - `test_clean_tree_passes`
   - `test_https_hit_fails`
   - `test_ssh_hit_fails`
   - `test_jsonl_is_scanned`
   - `test_plans_dir_excluded`
   - `test_case_insensitive`
   - `test_guard_does_not_match_itself`

   Each runs the guard against a temporary `git init` repository.
10. `Makefile`: add a **new** phony target `location-check`, which runs `python3 -S tools/tests/location_guard_test.py && python3 -S tools/location_guard.py`. Append it to the second `ci` line and to `.PHONY`.
11. `.github/workflows/ci.yml:35`: append `location-check` to `make build vet lint tidy-check skill-test distribution-test`.
12. **New** test in the `src/upgrade/mod.rs` test module: `default_base_url_is_operatorworks`. It asserts the constant equals the expected string.
13. **New** test in `tests/native/upgrade.rs`: `upgrade_defaults_to_the_operatorworks_release_tree`.
    - Puts a fake `curl` first on `PATH` that logs its arguments and exits 22.
    - Removes `BN_RELEASE_BASE_URL` from the environment and runs `upgrade --check`.
    - Asserts the logged URL is `https://github.com/operatorworks/beans/releases/latest/download/bn-manifest.json`, the command fails, and `r.unchanged()` holds.
    - Assumption: `fetch` resolves `curl` through `PATH`. Verify in `src/upgrade/fetch.rs` first. If it does not, keep only test 12.
14. **New** test in `distribution/tests/run_tests.py`: `InstallerTests.test_default_base_is_operatorworks`. It uses the same fake-`curl` technique with `BN_RELEASE_BASE_URL` absent and asserts the latest-manifest URL.
15. `Cargo.toml:3` and the `beans` entry in `Cargo.lock`: change `0.5.0` to `0.5.1`.
16. **New** plan files (the only files changed in this session):
    - `.agents/plans/operatorworks-migration/plan.md`
    - `.agents/plans/operatorworks-migration/acceptance-checklist.md`
    - `.agents/plans/operatorworks-migration/risks-open-questions.md`

No change is needed to `release.yml`, `manifest.py`, `serve-check.sh`, `notice.rs`, `cli/upgrade.rs` or `tools/verification/install.py`, which points at verus-lang, not beans. `Cargo.lock` registry links and the `bean-counter` identifiers stay as they are.

## Ordered work packages

**WP0: Plan commit (this session).** Write the three plan files on `feat/operatorworks-migration`, commit with the verified author identity and push to origin.
- `plan.md` holds the overview, WP1–WP9, the execution handoff, and the "three independent proposals → selection → three refinements" record.
- Do not call review-gauntlet recursively.
- Acceptance: `git diff --stat origin/main...HEAD` lists only `.agents/plans/operatorworks-migration/*`, and the push succeeds.

**WP1: Rust default.** Items 1, 12 and 13.
- Tests: `cargo test --workspace --locked default_base_url_is_operatorworks` and `cargo test --workspace --locked upgrade_defaults_to_the_operatorworks_release_tree`.

**WP2: Installer default.** Items 2 and 14.
- Test: `make distribution-test`.

**WP3: Docs.** Items 3–5.
- Acceptance: no old-location hits, and `docs/release.md` contains the "Supported manifest installs" subsection.

**WP4: Test literals.** Items 6 and 7.
- Test: `cargo test --workspace --locked --test domain` (assumption: the test target is named `domain`; otherwise run the full `cargo test`).

**WP5: Guard.** Items 8–11.
- Order matters: land the guard *after* WP1–WP4 in the same branch, so the first CI run is green.
- Tests: `make location-check`. A negative check reintroduces one hit locally and confirms exit 1 names the file and line, then reverts it.

**WP6: CI and settings audit (read-only, recorded in `risks-open-questions.md`).**
- `release.yml` derives URLs from `$GITHUB_REPOSITORY`, so it is correct after the move.
- Actions are enabled, default token permissions are read, and `promote` grants `contents: write` at job level.
- Repository secrets are zero, and the workflows need none beyond `github.token`.
- Branch protection, rulesets, environments and tag protection are absent. Record this as risk, but change no settings.
- Org-level secret coverage is still unknown and goes in as an open question.
- `ci.yml:9-11` lists obsolete `mvp/*` push branches. Record this as optional cleanup, out of scope.

**WP7: Version bump.** Item 15.
- Test: `make tidy-check`.
- Full gate on the aarch64 host: `CARGO_BUILD_JOBS=4 make ci`.
- Proof gate: `make verify` runs only in the native Linux x86_64 CI job.
- Merge through a normal PR. That PR belongs to the execution session, needs the owner's approval and is not created now.

**WP8: Release v0.5.1.**
- Dispatch a dry run with version `v0.0.0` on merged `main` and confirm it is green.
- Then, **only after explicit authorization from Matt**: `git tag -a v0.5.1 -m "bn v0.5.1"` on the merged `main` commit and `git push origin v0.5.1`.
- The workflow's `smoke` and `promote` jobs prove three things over HTTPS at the new location: the pinned install, `bn upgrade --version` in place, and the latest-URL install plus `upgrade --check --json` reporting `latest == v0.5.1`.
- Acceptance: `docs/release.md` checklist steps 5–7.

**WP9: Managed Linux reinstall (two installs).** For each install:
1. Record `command -v bn`, `bn --version` and `sha256sum` of the binary.
2. Back it up with `cp -p` to a timestamped `bn.v0.5.0.bak` beside it, and verify the checksum matches.
3. Stop any `bn serve`.
4. Run `env -u BN_RELEASE_BASE_URL sh -c 'curl -fsSL https://github.com/operatorworks/beans/releases/latest/download/install.sh | BN_INSTALL_DIR=<existing dir> sh'`.
5. Expect `bn --version` to print `bn v0.5.1` and `bn upgrade` to print "up to date".
6. `bn upgrade --check --json` should report `latest: v0.5.1` and `update_available: false`.
7. Exercise real self-update against the new default with `env -u BN_RELEASE_BASE_URL bn upgrade --version v0.5.1 --force`. Re-check the version and that the backup is still present.
8. Restart `bn serve`.

**WP10: External follow-ups (documented, not executed).**
- **operatorworks/crew:** `engine-fixtures.yml:51` and `integration-api.yml:148` change the URL only. The pinned v0.3.0 asset checksums stay unchanged.
- **Outside operatorworks:** each needs Matt's authorization first.
  - forge: `Dockerfile:5`, `docs/production-deployment.md:29`, `scripts/guest.py:28`. The source pin `bb55b2a…` resolves in the new repository.
  - lotel: `docs/issue-tracking.md:3`.
  - glurp: `docs/release.md:4`.
  - ensemble: the deploy script and docs lines listed in the brief.
- **ensemble Go module:** keep the old module path, pseudo-version and imports. The Go proxy serves them today. Do not promise future direct availability, and do not repoint to the Rust `main`.
- **Shared agent docs** (`tools.md`, `repo-toolchains.md`, Compy notes): update them separately.
- **No changes:** hub, dotfiles, switchboard, openpane, latchlane.

None of WP10 blocks WP1–WP9.

## Migration stance

- No redirects, dual origins, bridge release, legacy-manifest acceptance or old-path allowance in code.
- Existing release assets for v0.3.0–v0.5.0 stay byte-for-byte unchanged.
- The `BN_RELEASE_BASE_URL` override keeps working, so a mirror can still be pointed at explicitly.

## Failure and recovery

- **Guard false positive:** fix the offending text. The only exclusion is `.agents/plans/**`. Never add per-file allowances for the old location.
- **Release-workflow failure:** follow the existing `docs/release.md` Recovery section.
  - A failed tag spends v0.5.1, and the next attempt is v0.5.2. Update the plan's version references.
  - Never move or delete a pushed tag without the owner's approval.
- **Bad latest:** run `gh release edit v0.5.0 --latest` *only* as a visibility fallback.
  - This does not restore installs, because the v0.5.0 manifest's asset URLs no longer validate against the new base.
  - Prefer fixing forward with a new patch release.
- **Reinstall failure on a managed host:** the installer leaves the old binary untouched (`mv -f` happens only after the checksum and version checks pass). If the new binary is installed but misbehaves, restore it with `cp -p bn.v0.5.0.bak bn` and restart `bn serve`. The restored v0.5.0 works offline, but its self-update stays broken until the next reinstall.
- **Leftover `.bn-install.*` or `.bn-upgrade-*` files:** delete them by hand, as already documented.

## User acceptance checklist (goes in `acceptance-checklist.md`)

1. `python3 -S tools/location_guard.py` exits 0 on `main` after merge.
2. `CARGO_BUILD_JOBS=4 make ci` is green on the aarch64 host, and the CI `rust` job, including `make verify`, is green on x86_64.
3. The new tests pass: `default_base_url_is_operatorworks`, `upgrade_defaults_to_the_operatorworks_release_tree`, `test_default_base_is_operatorworks`, and the seven guard tests.
4. The v0.5.1 release has six assets, is neither draft nor prerelease, and is latest. Its manifest asset URLs all begin with the new base.
5. On both managed installs: `bn v0.5.1` is installed, the backup is present with a matching checksum, and both "up to date" and the new-location self-update succeed with no base override.
6. `docs/release.md` states that v0.5.1 and later are the supported manifest installs.
7. External follow-ups are listed with owner and authorization status. None of them was performed.

## Tradeoffs

- **Duplicated literals.** The Rust constant and the shell default are separate literals. Generating one from the other would couple the standalone installer to the build, so the duplication is accepted. Two tests and the guard make drift visible instead.
- **Guard scope.** Matching only the `old-owner/beans` pair, rather than any old-owner URL, avoids churn on unrelated generic remotes. Retargeting `exampleA` makes the broader pattern possible later.
- **Stranded old manifests.** Leaving old manifests untouched honors the "assets unchanged" constraint, but makes v0.5.1 the rollback floor.

## Credible alternative

Make the installer self-locating at package time.
- `release.yml` would `sed` `$GITHUB_REPOSITORY` into `release/install.sh`.
- `build.rs` would bake the release base from the CI environment, falling back to a constant.

This removes hand-maintained literals and survives future moves. I don't recommend it:
- The shipped installer would differ from the tested source file.
- The release-time and build-time paths gain moving parts.
- Local `make build` would need a fallback that is itself a literal.

Given there are no outside users and no further moves are expected, the constants plus guard are simpler and fully testable.

## Uncertainty and assumptions

- **`fetch` and `PATH`:** I assume `src/upgrade/fetch.rs` and the installer's `fetch` run `curl` through `PATH`, which the fake-`curl` tests rely on. This is not verified.
- **Unseen doc lines:** the content of `docs/release.md:23,35` wasn't shown. I assume those lines are URL examples.
- **Fixture maintenance:** whether `config-codec.json` is generated or hand-maintained is unknown.
- **Go build result:** the isolated, uncached direct full Go build for ensemble was still pending. The ensemble guidance holds either way, since it is preserve-only.
- **Settings gaps:** org-level secrets and tag protection are unknown (the legacy endpoint returned 404, which is inconclusive).
- **Install details:** each managed install's directory and whether `bn serve` runs under a supervisor must be recorded during WP9, not assumed.
- **Dispatch approval:** whether a release dry-run dispatch counts as an outward action needing the owner's approval. I recommend asking.
