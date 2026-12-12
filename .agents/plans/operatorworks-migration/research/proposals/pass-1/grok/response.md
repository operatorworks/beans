The cutover is a single default-URL change to `operatorworks/beans`, shipped as **v0.5.1**, with old release assets left as they are. This session only writes and pushes the plan on `feat/operatorworks-migration`.

## Central idea

Compiled and documented defaults that now say `https://github.com/mattsp1290/beans/releases` become `https://github.com/operatorworks/beans/releases`. Schema 1 validation stays: an asset URL must equal `{base}/download/{tag}/bn-{target}`. Published v0.3.0–v0.5.0 manifests keep their current bytes, so they fail that check against the new base and are not install targets. **v0.5.1+** is the supported manifest line. One source guard blocks the old owner/repo marker from returning. No second base, flag, bridge release, or installer fallback.

Evidence used: revision `b9d3c8c6a688c65332ba90b8445d40d9bde1b41b`, the embedded tree, and the 2026-12-12 GitHub facts in the brief. `bn prime` was not executed.

## Ownership and boundaries

| Owner | Boundary |
| --- | --- |
| `src/upgrade/mod.rs` `DEFAULT_BASE_URL` | Sole Rust default. `src/cli/upgrade.rs` and `src/upgrade/notice.rs` already read it or `BN_RELEASE_BASE_URL`. |
| `distribution/install.sh` `default_base` | Sole installer default. `BN_INSTALL_DIR`, `BN_INSTALL_VERSION`, and `BN_RELEASE_BASE_URL` stay as they are. |
| `distribution/manifest.py` and `.github/workflows/release.yml` | Already take the base from the caller / `$GITHUB_REPOSITORY`. No new URL source. |
| `docs/release.md` | Contract for which tags are installable. |
| New `tools/verification/origin_guard.py` | Tracked-file recurrence check only. |
| This branch | Plan files only. Hub, other repos, release assets, tags, and GitHub settings stay untouched. |

`publish = false` stays. `make install` / `cargo install` remain source installs. Startup notice and `bn upgrade` share the one constant.

## Exact change points

**New, this commit (only files allowed on the branch):**

- `.agents/plans/operatorworks-migration/overview.md`
- `.agents/plans/operatorworks-migration/work-packages.md`
- `.agents/plans/operatorworks-migration/acceptance-checklist.md`
- `.agents/plans/operatorworks-migration/risks-and-open-questions.md`
- `.agents/plans/operatorworks-migration/handoff.md`

The guard excludes `.agents/plans/**`, so these files may quote the old URL.

**Later product commit (specified, not authorized with the plan push):**

- Edit `DEFAULT_BASE_URL` in `src/upgrade/mod.rs`.
- Edit `default_base` in `distribution/install.sh`.
- Edit `README.md` install and Releases links (inventory lines 24 and 60).
- Edit `docs/cli.md` default (inventory line 254). Version examples such as `v0.3.0` stay illustrative.
- Edit `docs/release.md` inventory hits (lines 23 and 35; **assumption:** they are old URLs) and add `## Supported manifest installs`: v0.5.1 and newer only; v0.3.0, v0.4.0, and v0.5.0 assets unchanged and not install targets; rollback tags are only tags whose manifests use the new base.
- Edit `tests/domain/config_codec.rs`: lines 137 and 143 to `https://github.com/operatorworks/exampleA`; lines 154–155 to `https://github.com/operatorworks/beans` and `git@github.com:operatorworks/beans.git`. Leave `beanCounter` / `bean-counter`.
- Edit the matching remotes in `tests/fixtures/expected/config-codec.json` (inventory lines 704–705; **assumption:** they mirror those two strings).
- Set `Cargo.toml` `[package] version` to `0.5.1` and the matching `beans` entry in `Cargo.lock` only.
- New `tools/verification/origin_guard.py`: `forbidden_marker()`, `iter_tracked()`, `scan()`, `main()`.
- New tests `default_base_url_is_operatorworks` (`src/upgrade/mod.rs`), `test_default_base_constant` (`distribution/tests/run_tests.py`), `tools/verification/test_origin_guard.py`.
- Makefile: add phony `origin-guard` and invoke it from `distribution-test` (recipe body is truncated in the excerpt; **assumption:** that target already runs `distribution/tests/run_tests.py`; append the guard, do not remove lines).

No new release symbol. `manifest.rs`, `install.rs`, `notice.rs`, and `src/cli/upgrade.rs` change only if the guard finds a literal. `release.yml` already packages with `https://github.com/$GITHUB_REPOSITORY/releases` and smokes that host. Verus pins in `tools/verification/install.py` stay.

## Ordered work

1. **WP1 — Plan commit (only authorized execution).** Confirm branch `feat/operatorworks-migration`, `HEAD` = `b9d3c8c6a688c65332ba90b8445d40d9bde1b41b`, clean tree, origin already `operatorworks/beans`. Write the five plan files, including the settings audit and external register below. Commit only those paths with the existing local identity (Matt Spurlin). Do not change git config, open a PR, tag, dispatch Actions, or edit product files. Push `feat/operatorworks-migration` without force.
2. **WP2 — Defaults and docs.** Apply the URL edits. State in `docs/release.md` that `releases/latest` remains v0.5.0 until promote, and that a v0.5.1 binary still rejects that manifest because its asset URLs are outside the new base.
3. **WP3 — Codec samples.** Retarget the fixtures in one change so `encode_project_config_round_trip` and the golden JSON match.
4. **WP4 — Version.** Bump only the `beans` package to 0.5.1. `make tidy-check` must show no other lock drift. **Assumption:** `crates/beans-kernel` is not tied to that version; if a test requires it, stop.
5. **WP5 — Guard.** Implement the scanner and wire it to `distribution-test`.
6. **WP6 — Local verification** on the current Linux aarch64 host with `CARGO_BUILD_JOBS=4`. Proof runs stay on native Linux x86_64 CI. Do not commit generated UI assets.
7. **WP7 — Record the audit** (already verified; no setting writes): Actions enabled, workflows active, default token `contents: read`, PR approval off, main protection absent, rulesets and environments empty, repo Actions/dependabot secret counts zero, Pages off, vulnerability-alerts and legacy tag-protection endpoints 404 (inconclusive). Org secret coverage is unknown.
8. **WP8 — External register only.** No issues and no other-repo edits. Inside operatorworks, crew `.github/workflows/engine-fixtures.yml:51` and `integration-api.yml:148` later need a host change for pinned v0.3.0 raw downloads, checksum literals unchanged, after byte equality is confirmed. switchboard, openpane, and latchlane have no known references. Outside operatorworks, wait for Matt: forge `Dockerfile:5`, `docs/production-deployment.md:29`, `scripts/guest.py:28` (pin `bb55b2aa253a63cb18d8e4357ca8958d3fd5ad0b` already resolves on the new repo); lotel `docs/issue-tracking.md:3`; glurp `docs/release.md:4`; ensemble’s listed docs and Go files. Preserve Go module `github.com/mattsp1290/beans` at `v0.1.2-0.20260627010006-41494f6ad0bb`. Proxy and warmed direct builds passed; an isolated direct full build was still running, so its result is unknown. Hub and dotfiles are out of scope. Shared Compy/Op docs are follow-ups, not written here.
9. **WP9 — After a later merge to main, and only after Matt authorizes this step:** on that merge commit, annotated tag `v0.5.1` with message `bn v0.5.1`, then `git push origin v0.5.1`. Do this only after `make ci` and a release dry run are green on that commit. Watch the run. After promote, reinstall both operator-stated managed Linux installs and check self-update. The plan push does not authorize WP9.

Parent planning already collects three CLI proposals and refines one. Do not call that skill again from this work.

## Migration

Operator-stated condition: no active users, no compatibility requirement, old repo gone, redirects not used. Existing installer-managed binaries keep the old URL and cannot upgrade themselves.

After v0.5.1 is **latest**, for each of the two managed Linux installs (paths supplied at execution; do not invent hosts):

1. Record `bn --version` and the install path (`BN_INSTALL_DIR` or `$HOME/.local/bin`).
2. Copy `bn` to a backup **outside** that directory and outside any Cargo `target` tree.
3. Run the documented installer with `BN_RELEASE_BASE_URL` unset.
4. Require `bn --version` to print `bn v0.5.1`.
5. Require `bn upgrade --check --json` to show `latest` `v0.5.1`, `update_available` false, `upgraded` false.
6. Run `bn upgrade` and require the up-to-date line. Keep the backup.

Install paths covered: README `curl` of `install.sh`; `default_base`; `BN_INSTALL_DIR`; `BN_INSTALL_VERSION`; `BN_RELEASE_BASE_URL`; `DEFAULT_BASE_URL` for upgrade and the startup notice; release package, pinned smoke install, in-place `bn upgrade --version`, and promote `releases/latest`. `distribution/manifest.py` stays parameterized.

## Failure and recovery

Plan push: if a hook rejects the commit, fix and make a new commit. If push is rejected, stop; do not force-push.

Product PR before any tag: reverting it leaves GitHub latest at v0.5.0. That latest manifest still names the removed repo, which is the current public state.

Release, from `docs/release.md`: a failed dry run is fixed on main and dispatched again. A tag that fails before publish spends that version number. Smoke failure leaves a prerelease that latest does not select. Promote is the only step that moves latest. Do not reinstall over the backups unless promote has made v0.5.1 latest. If the new binary is wrong after `mv`, copy the backup back. Do not `bn upgrade` the backup. Do not delete or move a pushed tag without Matt’s approval. A superseded tag must not be re-promoted.

Before promote, upgrade and the startup notice fail closed on the v0.5.0 manifest (`asset URL is outside the release`; notice ignores that error). That is the desired window, not a fallback.

## User acceptance

- Plan commit paths are only the five files above; `HEAD`’s parent is `b9d3c8c6a688c65332ba90b8445d40d9bde1b41b`.
- No PR, tag, release edit, hub write, settings write, or other-repo write in this effort.
- Later product diff: both defaults are `https://github.com/operatorworks/beans/releases` with no trailing slash; inventory doc hits match; codec samples match the golden file; `beans` version is 0.5.1; `publish = false`.
- Guard is red on the old marker in tracked files, including `.jsonl`, SSH (`github.com:`), and case variants, and green for `.agents/plans/**` and for the guard’s own split string.
- v0.3.0–v0.5.0 assets are not rewritten. Docs name v0.5.1+ as the supported manifest installs.
- Tag push is a separate, explicit Matt authorization from merged main.
- Generated UI is not in either commit.
- Crew, forge, lotel, glurp, and ensemble are listed as follow-ups; the Go pin is unchanged.

## Exact tests

Guard temps must assemble the marker the same way the scanner does (`"mattsp" + "1290"`, `"/" + "beans"`, prefixes `github.com/` and `github.com:`), so the test source does not contain the contiguous old path.

- `test_origin_guard.py`: fail on a tracked-style `.rs` hit, a `.jsonl` hit, uppercase host, and `git@` form; pass a copy under `.agents/plans/`; pass `operatorworks/beans`; pass the guard source.
- `default_base_url_is_operatorworks` asserts `DEFAULT_BASE_URL`.
- `test_default_base_constant` reads `default_base` from `install.sh`.
- Existing `file://` upgrade and installer tests stay, with `CARGO_BUILD_JOBS=4`: `cargo test --workspace --locked`, `make distribution-test`, `make tidy-check`, `make vet`, `make lint`.
- Codec: `load_project_config_reads_name_prefix_remotes` and `encode_project_config_round_trip`.
- Do not treat a local run as the x86_64 proof job (`make verify` on CI).
- After promote, on each managed Linux install: version, `upgrade --check --json`, and `upgrade`, as in WP9. Release smoke already covers pinned install and `upgrade --version "$BN_VERSION" --force` on the four OS/arch runners.

## Tradeoffs

Bundling the 0.5.1 bump with the URL change makes the merge commit a legal annotated tag (`release.yml` requires the tag to match `Cargo.toml`). It also means main’s version moves before latest does. Duplicating the URL literal in Rust and shell is checked by two equality tests plus the guard, avoiding a shared generator. Excluding only `.agents/plans/**` lets the plan quote the old URL; a copied snippet in `README.md` still fails. Leaving old manifests in place keeps published checksums honest and makes pre-v0.5.1 tags uninstallable, which matches “no compatibility.” The cost is a public latest that stays on a dead host until promote. Repo settings are recorded and not fixed; tag safety is Matt’s authorization because main protection is absent.

## One alternative

Land the URL and guard at version 0.5.0, then bump to 0.5.1 in a second merge used only as the tag target. That separates the string change from the release number, but it needs two merges, and tagging the first commit would try to publish an existing version. One 0.5.1 commit is the smaller release hazard. Rewriting v0.3.0–v0.5.0 manifest assets was rejected: those bytes stay, and crew keeps its checksums.

## Uncertainty

- `docs/release.md:23,35`, `AGENTS.md`, `CLAUDE.md`, `ui/`, and any tracked JSONL were not fully shown. The guard is the check; do not edit them speculatively.
- `distribution-test`’s full recipe and the kernel crate version were not in the excerpt.
- Lines 704–705 of the golden JSON are assumed to be the codec remotes.
- Cargo.lock is assumed not to contain the marker. If it does, change only that string and re-run `tidy-check`.
- Org-level secret coverage, tag-protection 404, and vulnerability-alerts 404 are unresolved. Do not invent protection that rulesets did not show.
- The two Linux install paths are operator-stated, not visible in source.
- Crew checksum equality against the new repo’s v0.3.0 assets was not re-hashed here.
- Ensemble’s isolated direct full build had not finished. Do not claim the old module path will keep resolving, and do not retarget those imports onto the Rust tree.
