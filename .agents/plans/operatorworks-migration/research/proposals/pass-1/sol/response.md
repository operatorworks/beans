Use a direct cutover: change the Rust product’s release origin to `operatorworks/beans`, update current documentation and fixtures, and add a recurrence guard. Keep manifest validation strict and leave published assets unchanged. Recommend **v0.5.1** as the first supported release for manifest-based installation from the new location.

This is one independent implementation proposal. No tools, implementation, commits, pushes, tests, or external actions were performed. All work below is a future handoff. Evidence is limited to the supplied excerpts at revision `b9d3c8c6a688c65332ba90b8445d40d9bde1b41b`; unverified implementation details are identified as assumptions.

1. **Record the plan and complete proposal selection**

   **Owner:** planning executor; Matt owns selection and release authorization.

   **New plan files under `.agents/plans/operatorworks-migration/`:**

   - `overview.md`: scope, decision, evidence revision, exclusions.
   - `implementation.md`: selected work packages and validation.
   - `acceptance-and-risks.md`: checklist, risks, unresolved questions.
   - `handoff.md`: execution sequence, authorization boundaries, recovery.
   - `proposals/01-direct-cutover.md`: this independent proposal.
   - Subsequent independent proposals and three fresh refinement records, created only after their actual preparation.

   Obtain two further independent proposals, select among all three, then obtain three fresh refinements of the selected approach. Record disagreements and resulting changes. This response does not claim that process is complete and does not substitute alternatives within this document for independent proposals.

   **Acceptance:** the plan clearly separates current authorization—plan commit and push—from deferred implementation, settings changes, release, installation, and external work.

   **Checks:** confirm the existing `feat/operatorworks-migration` branch, compare against the supplied base, inspect status and staged diff, and verify that only plan files are staged. Preserve any intervening changes. Commit using the already verified author identity and push that branch only. Do not create a PR or tag.

2. **Change product defaults, current links, and examples**

   **Owner:** Rust/distribution maintainer. Preserve existing module boundaries:

   - `src/upgrade/mod.rs::DEFAULT_BASE_URL` owns the Rust default.
   - `src/cli/upgrade.rs::execute` and `src/upgrade/notice.rs::startup` already consume that constant.
   - `distribution/install.sh::default_base` owns the standalone installer default.
   - `src/upgrade/manifest.rs::validate` and installer validation retain exact asset-origin checks.
   - `distribution/manifest.py` continues receiving the release base from its caller.

   **Exact edits:**

   - `src/upgrade/mod.rs:23` and `distribution/install.sh:10`: use `https://github.com/operatorworks/beans/releases`.
   - `README.md:24,60`: installation and Releases links.
   - `docs/cli.md:254` and `docs/release.md:23,35`: current repository/release references.
   - `tests/domain/config_codec.rs:154,155` and `tests/fixtures/expected/config-codec.json:704,705`: matching HTTPS and SSH remotes.
   - Also change the generic examples at `tests/domain/config_codec.rs:137,143` to `operatorworks/exampleA` for consistency.
   - Update the installer’s version example at `distribution/install.sh:6` to `v0.5.1`.

   Leave `bean-counter` semantics, unrelated registry URLs, package name `beans`, binary name `bn`, and `publish=false` unchanged. No origin fallback, old-path exception, compatibility flag, or manifest-schema change.

   **Acceptance:** installer, explicit upgrade, and startup notice all resolve their default to the new release location; codec fixtures remain consistent.

   **Exact new tests:**

   - `src/upgrade/mod.rs::tests::default_release_base_is_canonical`.
   - In the existing manifest test module: `operatorworks_manifest_is_accepted` and `different_release_origin_is_rejected`.
   - `distribution/tests/run_tests.py::InstallerTests::test_default_release_origin`: remove `BN_RELEASE_BASE_URL`, intercept download requests, serve fixture content, and assert canonical manifest and asset URLs.
   - `tests/native/upgrade.rs::upgrade_uses_default_release_origin`: run a private executable copy without the override; verify requested URLs and successful fixture installation.

   **Assumption:** download interception can use a private `curl` shim. Inspect the complete fetch implementation before choosing its mechanics; retain the production download path.

3. **Add a recurrence guard and integrate it with verification**

   **Owner:** repository tooling maintainer.

   **New file:** `distribution/check_repository_references.py`.

   **New symbols:** `forbidden_reference()`, `scan_paths()`, and `main()`.

   The guard assembles the retired owner/repository identifier from separate fragments, avoiding a contiguous self-match. Scan tracked file contents case-insensitively, including JSONL, across documentation, UI sources, instruction files, workflows, distribution, and verification tooling. Exclude **only `.agents/plans/**`**. Do not introduce extension exclusions or an old-path allowlist.

   **Change points:**

   - Add the guard invocation to `Makefile::distribution-test`, retaining existing commands.
   - Extend `distribution/tests/run_tests.py` with **new** `RepositoryReferenceGuardTests`.

   **Exact new tests:**

   - `test_https_reference_is_rejected`
   - `test_ssh_reference_is_rejected`
   - `test_mixed_case_reference_is_rejected`
   - `test_jsonl_reference_is_rejected`
   - `test_plan_reference_is_exempt`
   - `test_non_plan_agent_document_is_scanned`
   - `test_unrelated_names_are_accepted`

   Each rejection must report file and line and return nonzero.

   **Acceptance:** ordinary distribution verification and CI enforce the guard, and a deliberate JSONL regression fails it.

   Run the guard, `python3 -S distribution/tests/run_tests.py`, and `cargo test --workspace --locked` during implementation. Preserve existing checksum, version-smoke, cleanup, pinned-release, managed-install refusal, and check-only coverage.

4. **Document installation support and prepare the release**

   **Owner:** release maintainer; Matt authorizes publication.

   **Exact files:** `README.md`, `docs/cli.md`, `docs/release.md`; later, `Cargo.toml` and only the root `beans` version entry in `Cargo.lock`.

   Document every installation path:

   - Latest installer into `$HOME/.local/bin`.
   - Pinned installer with `BN_INSTALL_VERSION=v0.5.1` or a later supported release.
   - Custom directory with `BN_INSTALL_DIR`.
   - `make release-build` for a complete source-built application.
   - `make install` into Cargo’s configured bin directory.
   - UI preparation followed by `cargo install --locked --path .`.
   - Plain `make build` retaining its documented placeholder-UI behavior.

   Keep source/Cargo builds on the rebuild path and retain their existing self-update refusal unless forced.

   Explicitly document that **v0.3.0–v0.5.0 manifests contain retired asset URLs and are unsupported for manifest installation from the new origin**. Leave those releases and assets unchanged. v0.5.1+ is the supported range; this is a documented support boundary, not a new version gate.

   Revise rollback instructions accordingly: a previously verified supported release is eligible; earlier versions require preserved backups. Do not recommend promoting v0.5.0 as recovery for this migration.

   **Acceptance/tests:**

   - Root version becomes `0.5.1`; `make tidy-check` shows no unrelated lockfile changes.
   - Generated manifest has exactly four supported targets, canonical URLs, and hashes matching packaged binaries.
   - Six release assets: four binaries, installer, manifest.
   - Installer and updater reject foreign-origin URLs, checksum failures, mismatched reported versions, and missing targets without replacing the existing executable.
   - Existing native tests named in the evidence continue passing, including pinned installation, JSON check-only reporting, replacement, and failure preservation.

   During future implementation, use `CARGO_BUILD_JOBS=4` for heavy local verification on Linux aarch64, including `make ci`. Run `make verify` on native Linux x86_64 CI; do not claim local proof success. Never commit generated UI assets.

5. **Audit CI/settings and execute the release/install handoff**

   **Owner:** CI/release maintainer; managed-installation operator.

   **Files:** `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `docs/release.md`, and the plan’s acceptance/risk record.

   The release workflow already derives packaging URLs from the repository context. Audit rather than replace this behavior. Confirm reusable CI gates, annotated-tag validation, Cargo/tag agreement, four-target builds and HTTPS smoke tests, prerelease staging, serialized publication, superseded-release protection, and latest-install retries.

   Record the supplied settings findings: Actions enabled, read-default permissions, no branch protection/rulesets/environments, no repository secrets, Pages absent, vulnerability alerts disabled, and inconclusive legacy tag-protection lookup. Organization-secret coverage remains unresolved. Settings changes require separate authorization.

   **CI trigger gap:** pushing the planning branch does not itself trigger the supplied push-filtered CI workflow. Do not interpret absent checks as success. Future implementation validation must use an authorized triggering path.

   **Ordered future release handoff:**

   1. Finish proposal selection/refinement and implement the selected plan under separate authorization.
   2. Validate the exact candidate commit locally and through native x86_64 CI.
   3. Merge implementation to `main` through the authorized repository process.
   4. Obtain green CI and a release dry run on that merged commit. Dry runs do not exercise publication/promotion.
   5. **Require Matt’s explicit authorization before pushing an annotated `v0.5.1` tag from merged `main`.**
   6. Observe publication, four-target pinned HTTPS installation, same-version forced replacement, and promotion/latest checks.

   The existing UI smoke script initializes a disposable hub. It is not executable within this plan-only, no-hub-write authorization; future execution scope must explicitly cover that fixture activity. Never touch an operational hub.

   After a successful release and separately authorized installation work, handle the two managed Linux installations sequentially. Preserve executable backups, checksums, permissions, and relevant configuration/data backups without modifying their contents. Fresh-install from the new location; do not run the previous binaries’ updater.

   **User acceptance on each installation:**

   - Resolve the intended executable and confirm `bn --version` reports v0.5.1.
   - With no release-base override, `bn upgrade --check --json` reports the expected release and `upgraded=false`.
   - `bn upgrade` reports up to date.
   - `bn upgrade --version v0.5.1 --force` successfully verifies new-location replacement.
   - Restart any running server and confirm expected behavior without hub changes.

6. **Record external follow-ups without making external changes**

   **Owner:** follow-up coordinator; external maintainers own implementation. These tasks do not block the Rust cutover.

   - **crew:** `.github/workflows/engine-fixtures.yml:51` and `.github/workflows/integration-api.yml:148`; change only raw v0.3.0 download URLs and preserve checksums.
   - **forge:** `Dockerfile:5`, `docs/production-deployment.md:29`, `scripts/guest.py:28`; the supplied source pin resolves in the new repository.
   - **lotel:** `docs/issue-tracking.md:3`.
   - **glurp:** `docs/release.md:4`.
   - **ensemble:** `deploy/update-production.sh:46,70,517`; `go.mod:13`; `go.sum:295–296`; `internal/config/validate.go`; `internal/core/issue.go` and `issue_alias_test.go`; tracker PostgreSQL files `adapter.go`, `pipeline_spawn.go`, `pipeline_spawn_integration_test.go`, `pipeline_verdict.go`, `pipeline_verdict_test.go`, `workflow.go`, `workflow_test.go`; `test/integration/e2e/pgtracker.go:52,76`; and the supplied routing, operations, tracker-adapter, sandbox, specification-deviation, and two design documents.
   - Shared agent documentation: `tools.md`, `repo-toolchains.md`, and `landr-research/Compy.md`.
   - Record no known references in switchboard/openpane/latchlane; historical-only hub references and no dotfiles work.

   Require Matt’s authorization before changes outside operatorworks. No external issues or requests are filed here.

   Preserve ensemble’s existing Go dependency pin and imports. The Rust repository is not a replacement Go module. Record the isolated direct full-build result before selection; its completion is unverified. Successful downloads/builds supplied as evidence do not establish future direct availability.

The final acceptance checklist should require: completed proposal/refinement records; plan-only branch contents; canonical defaults and links; passing guard and failure tests; unchanged historical assets; documented supported versions and rollback boundary; native x86_64 proof evidence; complete CI/settings audit; explicit tag authorization; two independently verified fresh installations; preserved backups; and no unauthorized external or hub changes.

On failure, stop before the next irreversible step. Download or validation failures must preserve installed bytes and clean temporary files, subject to the documented signal-interruption exceptions. Failed prereleases remain unpromoted; workflow defects require a fixed commit and next patch version. Do not move pushed tags without authorization. If the first supported release fails after promotion, use preserved executable backups for immediate operational recovery and publish a corrected patch through the same gates.

The main tradeoff is two separately maintained default strings, necessary for the standalone installer. Shared regression tests and the guard keep them aligned without adding release-time generation. A credible alternative is a canonical configuration file that generates both defaults; it reduces duplication but introduces generated-source ordering and drift checks for a two-value change.

Remaining uncertainty belongs in `acceptance-and-risks.md`: complete fetch/test harness behavior, organization-secret coverage, the outstanding isolated Go build result, actual installation paths and backup locations, and future authorization for disposable hub smoke fixtures. None changes the direct-cutover decision.
