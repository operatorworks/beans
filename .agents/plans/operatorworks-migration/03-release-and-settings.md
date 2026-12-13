# 3. Prepare and authorize the first new-location release

Status: Local preparation complete: root version/lock 0.5.1, origin checks, smoke/promote JSON assertions, docs and read-only settings audit. Merged-commit CI/dry run, owner-approved tag and all publication steps remain pending; none was executed here.

Depends on packages 1–2. Recommend **v0.5.1**, the smallest patch bump above current latest v0.5.0. A new release MUST be cut after the repoint merges to main. Matt must explicitly authorize cutting it, including pushing its annotated tag. This planning session does not dispatch workflows, bump versions, create tags or publish.

## Why publication is necessary

Read-only downloads of v0.3.0, v0.4.0 and v0.5.0 manifests show old-location asset URLs. New defaults plus exact manifest validation cannot consume those manifests. Keep these releases, assets and tags unchanged; document in README.md and docs/release.md that only v0.5.1+ work with current manifest-based installation/upgrades. Raw assets remain available at their new URLs for pinned consumers. No redirects are relied on. No compatibility code is needed.

The current docs/release.md recovery instructions need migration-specific correction: an earlier stale release cannot serve as working latest. If v0.5.1 is the only valid release and promotion fails, preserve local backups, halt the managed rollout and publish an authorized next patch after fixing the defect. Public latest downloads may remain available and defective until a verified fix; halting managed rollout does not disable that public route. Report the affected route and obtain Matt’s explicit authorization for any release metadata edit or withdrawal. Do not promote v0.5.0 as a working fallback or suggest manifest-based rollback to it. Later rollback may use a known-good v0.5.1+ release. Any release removal, metadata edit or tag change requires the owner's explicit authorization.

## Work surfaces

- Cargo.toml `[package] version` and only the root beans entry in Cargo.lock: 0.5.1. Keep workspace kernel version unchanged unless independently required.
- docs/release.md: checklist, stale-release boundary, rollback, documented new install examples.
- .github/workflows/release.yml: package URL assertion and strengthened smoke/promote assertions from package 2; keep GITHUB_REPOSITORY/GH_REPO derivation.
- .github/workflows/ci.yml: recurrence guard, required-check naming review; keep contents:read. Only publish/promote currently require contents:write.

## Read-only settings audit by Op

Use `gh api repos/operatorworks/beans/<endpoint>`; save only sanitized conclusions, counts and check names. Never print secret values. Re-run before release because settings can change.

| Endpoint/check | Observed 2026-12-12 | Required action/gate |
| --- | --- | --- |
| repository metadata | public, main default, has_pages=false | Confirm intended repository and push permissions |
| actions/permissions | enabled, allowed_actions=all, sha_pinning_required=false | Actions can run transferred workflows |
| actions/workflows | ci.yml/release.yml active | Confirm dry-run run uses merged commit |
| actions/permissions/workflow | default read, cannot approve PRs | Keep least privilege; release jobs request contents:write explicitly |
| branches/main/protection | 404, branch not protected | Report missing required-check enforcement to Matt; obtain policy decision before changing settings |
| rulesets | empty | No repository tag/branch rulesets; inspect inherited org rules read-only where permission permits |
| environments | count 0 | No environment gates or environment secret dependencies in workflows |
| actions/secrets | count 0 | Workflows use github.token, no required custom release secret seen; organization secret availability unverified |
| dependabot/secrets; vulnerability-alerts | count 0; alerts disabled | Report absence; no dependency on them for release |
| pages | 404, has_pages=false | No Pages publication in checked workflows; no migration action needed |
| tags/protection | 404 | Inconclusive deprecated endpoint; use repository/org rulesets for effective tag policy |

Also use `gh api repos/operatorworks/beans/commits/<merged-sha>/check-runs` to compare effective check names with any protection rules. For org settings use `gh api orgs/operatorworks/rulesets` and `gh api orgs/operatorworks/actions/permissions`; Both org endpoints were attempted and denied for missing admin:org visibility. Record the visibility gap in release-readiness evidence; an organization owner can supply an attestation where needed. No separate mandatory organization approval is introduced. Do not change authentication scopes during planning. Access denial is an evidence gap, not proof settings are absent. Inspect `.github/dependabot.yml` existence with Git tree APIs (currently no tracked file); do not assume Dependabot is configured. No changes to Actions settings or secrets are authorized here. The absence of protection is reported, not a request to add a new migration platform. Op can run existing required checks manually; an inherited restriction that prevents release must be resolved by Matt before tagging.

## Exact future release checklist

1. Choose v0.5.1 unless Matt chooses a higher patch. Commit the Cargo version/lock changes with the migration implementation, run targeted tests and full `CARGO_BUILD_JOBS=4 make ci`, merge via the normal future PR flow. This session opens no PR. After committing version edits, `make tidy-check` must pass from a clean tree; running it on an uncommitted Cargo diff intentionally fails.
2. Fetch origin and confirm the merged main SHA contains every migration change and both Cargo versions agree. Check the effective settings above and successful CI on this SHA. Report denied organization visibility and CI/dry-run evidence to Matt; resolve any known preventing restriction before tagging, without treating the denied reads as proof of absence.
3. Dispatch `gh workflow run release.yml --repo operatorworks/beans --ref main -f version=v0.5.1`; locate the workflow_dispatch run for that exact SHA with `gh run list --workflow release.yml --event workflow_dispatch --repo operatorworks/beans`, then `gh run watch <run-id> --repo operatorworks/beans --exit-status`. CI, all four builds, package and manifest-origin assertion must pass. Validate/publish/smoke/promote are skipped; there is no publication. Download release-assets from the dry-run run and inspect all six assets and manifest URLs. Dry run cannot prove GitHub write permissions or HTTPS smoke.
4. Obtain **Matt's explicit authorization** to cut and push v0.5.1 from this merged main commit. Record the approved version/SHA in the future authorized implementation PR or release evidence, without mutating the hub. Stop if authorization is missing.
5. From clean main synced to the approved SHA: `git tag -a v0.5.1 -m "bn v0.5.1"`, then `git push origin v0.5.1`. Verify an annotated tag (`git cat-file -t refs/tags/v0.5.1` prints `tag`); its peeled commit must equal the approved main SHA. Never move or overwrite a published tag.
6. Identify the push run for this tag and watch it to success. Expected order: validate annotated tag/version/main/new-highest → CI → four builds (Linux x86_64/aarch64, macOS x86_64/aarch64) → package → publish draft then prerelease → four HTTPS install/real forced replace/serve smoke jobs → promote latest → latest install/check.
7. `gh release view v0.5.1 --repo operatorworks/beans --json tagName,assets,isDraft,isPrerelease` must show exactly four bn platform assets, bn-manifest.json and install.sh, not draft and not prerelease. `gh api repos/operatorworks/beans/releases/latest --jq .tag_name` must print v0.5.1. Download the manifest at the new latest URL; all four assets must equal `https://github.com/operatorworks/beans/releases/download/v0.5.1/bn-<target>`, schema=1, version/tag match, digests match downloaded binaries.
8. Perform package 4's disposable installs and managed-installation checks. A release run finishing before promote/latest verification does not meet acceptance. If a failed tag has a source defect, fix main and request authorization for the next patch; do not recycle its tag.
