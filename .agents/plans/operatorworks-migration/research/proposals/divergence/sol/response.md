Use a small inline recurrence guard in `.github/workflows/ci.yml`, and deliver the direct repoint plus the v0.5.1 version bump in one implementation merge. Keep publishing as a separately authorized action after that merge passes CI and a release dry run.

This is one independent proposal for the required proposal/refinement process. Nothing has been executed, edited, committed, pushed, or published.

**Central idea and boundaries**

The Rust product has one canonical release origin: `https://github.com/operatorworks/beans/releases`. Change the installer and updater defaults directly; retain their existing explicit environment override and manifest validation behavior. Add no compatibility mechanism.

Ownership stays narrow:

- Product maintainer: source defaults, documentation, fixtures, version metadata and tests.
- CI workflow: the repository-reference recurrence policy.
- Existing distribution and upgrade test suites: behavioral verification.
- Matt: release authorization, repository settings decisions and later installation maintenance.
- External repository owners: separately authorized follow-ups.

No new production files, standalone guard script, Makefile target, runtime symbol, feature flag or dependency is needed.

**Numbered work packages**

1. **Prepare the plan package and execution handoff.**

   Proposed new planning files, all under the sole historical exclusion:

   - `.agents/plans/operatorworks-migration/overview.md`: short overview, selected approach and numbered work packages.
   - `.agents/plans/operatorworks-migration/acceptance-and-risks.md`: acceptance checklist, risks and unresolved questions.
   - `.agents/plans/operatorworks-migration/handoff.md`: ordered execution, authorization boundaries and evidence requirements.
   - `.agents/plans/operatorworks-migration/proposals.md`: three actual independent proposals, selection rationale and three fresh refinements.

   This response is one proposal input; it does not establish that the required CLI proposals or refinements have occurred. A later authorized planning session must complete and record that process without recursively invoking review-gauntlet.

   Before a later plan-only commit, verify the requested branch `feat/operatorworks-migration`, base revision `b9d3c8c6a688c65332ba90b8445d40d9bde1b41b`, clean-state evidence and author identity. Commit and push only planning files. No such actions occur in this response.

   Acceptance: the handoff distinguishes planning, implementation, publication, installation maintenance and external work, with an owner and evidence for each gate.

2. **Directly repoint current product references.**

   Exact implementation change points:

   - `README.md:24,60`: installer entry point and Releases link.
   - `distribution/install.sh:10`: `default_base`.
   - `src/upgrade/mod.rs:23`: existing `DEFAULT_BASE_URL`.
   - `docs/cli.md:254`: documented default.
   - `docs/release.md:23,35`: current repository/release references.
   - `tests/domain/config_codec.rs:154,155` and `tests/fixtures/expected/config-codec.json:704,705`: matching HTTPS and SSH fixture remotes.
   - Consistently retarget the generic samples at `tests/domain/config_codec.rs:137,143` to `operatorworks/exampleA`.

   Preserve `bean-counter` identifiers and historical rationale. Leave unrelated registry URLs and generic remotes alone.

   Document every installation path: latest installer, pinned installer, custom `BN_INSTALL_DIR`, source checkout, `make install`, and UI-build followed by `cargo install --locked --path .`. Preserve managed-install refusal and source rebuild guidance.

   State prominently that supported manifest installations begin at v0.5.1. Leave the published v0.3.0–v0.5.0 assets and manifests unchanged. Update the installer’s version example at line 6 to v0.5.1 and qualify rollback instructions in both release and CLI documentation accordingly.

   `src/cli/upgrade.rs` and `src/upgrade/notice.rs` already consume the shared default; no second origin constant is required. `distribution/manifest.py` and the release workflow already accept or derive their origin.

   Acceptance: current install, update, startup-notice and documentation paths consistently select the new repository without redirects.

3. **Add the minimal inline recurrence guard.**

   In `.github/workflows/ci.yml`, insert a new step immediately after checkout in the existing `rust` job, before downloading generated UI assets:

   - **New step ID:** `legacy_repository_guard`.
   - Explicit `shell: bash`.
   - Assemble the forbidden owner/repository token from separate owner and repository literals, avoiding a self-match.
   - Run case-insensitive fixed-string `git grep`, with line diagnostics, across tracked working-tree content.
   - Exclude only `:(top,glob,exclude).agents/plans/**`.
   - Do not exclude JSONL, hidden tracked files, fixtures, agent instructions, tools or UI source.

   Handle the search status explicitly:

   | Search result | Guard result |
   | --- | --- |
   | `0`: forbidden reference found | Fail with diagnostics |
   | `1`: no forbidden reference found | Pass |
   | Any other status | Fail, preserving the command error |

   Use the search directly as an `if` condition and capture its status immediately in the failure branch. Do not use `!` before capturing the status, or blanket `|| true`, because those can conceal command errors.

   This is a maintainable smaller boundary: one policy lives in the existing workflow, retains existing check names and permissions, and also runs through reusable CI. Its cost is that `make ci` does not invoke this policy locally; document how to execute the exact workflow block for local verification.

   **Assumption:** recurrence protection is intended for tracked content. Untracked local files and published release assets are outside this guard’s scope.

4. **Test the inline guard and origin behavior.**

   Extend existing `distribution/tests/run_tests.py`; add no test file or dependency.

   **New test class:** `RecurrenceGuardTests`. Read the exact literal `run` block belonging to `legacy_repository_guard` and execute it with Bash in disposable Git repositories. The extractor must require one matching step, explicit Bash and the expected literal-block structure; fail loudly if that structure changes. Do not copy the guard into tests or build a general YAML parser.

   Exact guard cases:

   | New test | Setup and expected result |
   | --- | --- |
   | `test_clean_tree_passes` | Unrelated tracked content; exit `0` |
   | `test_current_reference_fails` | Tracked source contains forbidden token; exit `1`, filename reported |
   | `test_case_insensitive_reference_fails` | Mixed-case token; exit `1` |
   | `test_https_and_ssh_references_fail` | Test both URL forms independently; each fails |
   | `test_tracked_jsonl_fails` | Forbidden token in tracked JSONL outside plans; fails |
   | `test_nested_plan_history_passes` | Token only in nested `.agents/plans/**` files, including JSONL; passes |
   | `test_history_does_not_hide_current_reference` | Excluded history plus offending current file; fails |
   | `test_other_history_directories_fail` | Offending content under another archive directory; fails |
   | `test_git_errors_fail` | Substitute a child-process Git command returning `2` and `128`; preserve each failure and diagnostic |
   | `test_missing_git_fails` | Run the block with Git unavailable; exit `127` |
   | `test_guard_does_not_match_itself` | Track the actual workflow; assembled token creates no self-match |

   Add **new installer test** `InstallerTests.test_default_release_origin`: use a temporary curl substitute that records requests and serves local fixture bytes. Generate manifests containing the canonical HTTPS asset URLs. Test unset and empty `BN_RELEASE_BASE_URL`, latest selection, and pinned v0.5.1 selection. Assert the manifest and asset request URLs and successful installation. Keep existing override tests.

   Add **new native test** `upgrade_check_uses_default_release_origin` in `tests/native/upgrade.rs`: run the private binary copy with the override unset and empty; capture its requested manifest URL through a temporary curl substitute. A deliberate transport failure must report failure and leave the binary and directory unchanged. Existing successful JSON reporting tests cover the response contract.

   Retain existing upgrade tests for checksum failure, version mismatch, invalid pinned tags, managed-install refusal, successful replacement and temporary-file cleanup.

   Future verification commands:

   - `make distribution-test`
   - `CARGO_BUILD_JOBS=4 make ci` on Linux aarch64.
   - Existing CI’s `make verify` on native Linux x86_64 for proofs and production coupling.

   **Assumption:** the complete distribution harness permits temporary PATH substitution; confirm its conventions before extending it. No tests run during this planning response.

5. **Merge implementation and version preparation together.**

   Include these metadata changes in the same implementation merge:

   - `Cargo.toml:3`: `0.5.1`.
   - `Cargo.lock`: only the workspace package `beans` version entry.
   - Keep `publish = false`.

   One merge gives reviewers a coherent release candidate: new defaults, recurrence protection, documentation, tests and matching package version. It also reduces the chance of tagging a migration commit with stale Cargo metadata.

   Merge through the normal implementation review process later. Then verify green CI and dispatch the existing non-publishing release dry run on that exact merged `main` commit. Confirm four binaries, installer and manifest; every generated asset URL must use the new repository. Generated UI assets remain uncommitted.

   A dry run does not exercise tag validation, publishing, HTTPS smoke or promotion; record that limitation.

   Matt must explicitly authorize the annotated v0.5.1 tag push from merged `main`. An implementation merge and a green dry run do not constitute that authorization.

6. **Audit settings and record external follow-ups.**

   Record the supplied settings evidence and recheck it before release: workflows enabled, permissions, default branch, protections/rulesets, environments, Pages, security configuration and repository secrets. Org-level secret coverage remains unresolved. Make no settings changes without separate authorization.

   External tasks remain outside this repository’s implementation and do not block the Rust migration:

   - `crew`: change only the two pinned v0.3.0 download URLs; preserve checksums. These raw downloads do not consume the historical manifests.
   - `forge`: update the recorded Dockerfile, deployment documentation and guest script references; preserve the verified source commit pin.
   - `lotel`, `glurp` and shared agent documentation: update the recorded current references after authorization.
   - `ensemble`: separate current product links from its working historical Go dependency. Preserve that Go pin and its imports; never mechanically repoint them to Rust main. Record the outstanding isolated direct-build result before proposal selection. Do not promise future availability.
   - Record that `switchboard`, `openpane` and `latchlane` have no known references; leave historical hub references and dotfiles untouched.

   No external edits, requests or hub writes are part of this work.

**Migration, acceptance and recovery**

After a successfully promoted release and separately authorized maintenance, fresh-reinstall both managed Linux installations. Preserve binary backups and user data first. Use the new installer, confirm executable resolution and v0.5.1, run `bn upgrade --check --json`, then verify new-location self-update by reinstalling the supported pinned version through `bn upgrade --version v0.5.1`. Restart any running server. Existing binaries are not the migration vehicle.

The acceptance checklist must require:

- All listed current references repointed; recurrence tests pass.
- JSONL scanned; only planning history excluded.
- Historical published assets unchanged; v0.5.1+ support boundary documented.
- Distribution, product CI and native x86_64 verification green.
- Lockfile changes limited to intended metadata; no generated UI committed.
- Exact merged commit passes the dry run.
- Matt’s tag-push authorization recorded before publication.
- Six release assets, successful platform smoke and correct latest selection.
- Both later reinstalls verified, with backups preserved.
- External follow-ups and unresolved settings evidence recorded.

Before publication, fix failures and rerun checks. A guard execution error blocks progress until corrected.

After publication, follow the existing spent-version and immutable-tag recovery rules; never move or delete a pushed tag without authorization. Amend the migration recovery instructions: v0.5.0 is not a viable manifest-install fallback. If the first migrated release is defective, pause reinstalls, preserve backups and prepare a corrected patch release. Later supported manifest rollbacks require v0.5.1 or newer.

**Tradeoff, alternative and uncertainty**

The credible alternative is a standalone guard script with a Makefile target, followed by a separate version-preparation merge. It provides a direct local command and separates version selection from product changes, but adds files, wiring and another merge.

For this bounded migration, inline CI plus one implementation merge is smaller and viable. The inline approach remains attractive only while the guard stays a single search with explicit status handling; its tests must execute the actual workflow block.

Unverified points are the full test-harness conventions, org-level secret coverage, the outstanding isolated Go build result and any settings drift before execution. A further operational risk is the interval between merging new defaults and publishing v0.5.1: current latest manifests remain unsupported, so documentation and the handoff must make release readiness explicit.
