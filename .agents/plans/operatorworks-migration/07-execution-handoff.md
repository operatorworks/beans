# 7. Execution handoff and acceptance

**Stop before implementation while overview is Blocked.** Matt resolves the fixture/guard policy, then the planner refreshes evidence and required reviews. Only after the overview becomes Ready, start with [01-location-and-contracts.md](01-location-and-contracts.md), then [02-install-and-upgrade-verification.md](02-install-and-upgrade-verification.md). Package 3 consumes those checks; package 4 consumes a successfully promoted new release. Package 5's target-repository PRs are independent follow-ups and cannot modify this checkout's execution scope. Keep the hub untouched. Read-only bn use is permitted, but mutating bn tracking commands require separate authorization because they commit/push the hub. Use the future implementation PR and CI artifacts as evidence locations once that implementation/PR work is separately authorized; a reference to evidence does not authorize creating a PR in this session.

## Work order

1. Rebase the future implementation branch on current main and re-read applicable instructions. Apply URL/metadata/example substitutions plus guard; verify fixture byte consistency and provenance.
2. Extend existing upgrade/install tests, workflow assertions and installation docs; run targeted checks. Include package 3’s version/lock edits and commit the complete candidate before CARGO_BUILD_JOBS=4 make ci, because tidy-check requires no Cargo diff. Preserve native Linux x86_64 proof/coupling in CI; aarch64 build is not proof. Restore generated UI files.
3. Commit version/lock changes with the migration and run tidy-check on the clean committed state. Review workflow/settings findings, merge the future implementation PR and complete the dry run on that main SHA. No PR is opened by planning.
4. Stop for Matt's explicit release authorization, then follow package 3's tag/publication checklist.
5. Complete disposable install matrix and fresh managed reinstalls with backups, default checks and real forced HTTPS replacements. Record the later forward HTTPS upgrade as deferred until another authorized release exists.
6. Open the separately authorized follow-up PRs only within their respective ownership boundaries; no cross-repo edits in this plan execution unless separately scoped.

## Acceptance checklist (requirements, not a claim of completion)

- [ ] Record the case-insensitive link scan across ui/, AGENTS.md, CLAUDE.md, workflows, distribution, verification tooling and docs; classify unrelated references rather than rewriting them.
- [ ] All active in-repo product/source links, both release defaults, Cargo repository metadata and consistent config samples use operatorworks/beans. Only historical .agents/plans may contain the exact old repository path.
- [ ] Fixture substitutions keep encoded UTF-8 bytes and decoded values consistent; original provenance fields remain unchanged, a generic substitution note is recorded, and unrelated oracle cases are unchanged.
- [ ] Guard scans tracked content including JSONL, detects mixed-case HTTPS/SSH references, reports errors correctly and exempts only historical plans.
- [ ] Schema 1 exact URL equality, hash validation, smoke checks, failure preservation and atomic replacement are intact. Default higher-version file-tree upgrade without force really replaces executable bytes through the in-crate flow tests; native pinned replacement runs independently of development version comparability.
- [ ] Unset/empty override curl-shim checks select the new default; notice default/cache-source tests pass; no JSON contract changes.
- [ ] README, CLI and release docs cover latest/pinned installer, mirror override, Cargo Git limitation, full make install, source-upgrade policy and v0.5.1+ minimum.
- [ ] Targeted tests and make ci pass; effective CI/release permissions/settings are reported and all required checks succeed on the merged commit. Native proof remains Linux x86_64 CI's responsibility.
- [ ] No generated UI is committed; the committed placeholder is restored. Original v0.3.0–v0.5.0 assets, manifests and tags remain unchanged, and none is promoted as a working latest fallback.
- [ ] Cargo version and lock agree; dry run at merged SHA passes all four builds/package; Matt explicitly authorizes the annotated tag push. Organization visibility gaps are reported with CI/dry-run results in Matt’s release-readiness evidence; any known restriction preventing release is resolved before tagging; the tag object is annotated and its peeled SHA equals the approved merged main SHA.
- [ ] New release has six expected assets, correct manifest URLs/digests and matching Rust/installer defaults in the dry-run package, all four HTTPS smoke jobs pass, promote completes and new latest URL is verified.
- [ ] Prepublication Cargo Git candidate-revision install passed; fresh latest/pinned/mirror/source/Cargo Git tagged installs meet package 4 matrix; both managed architectures are freshly reinstalled at `$HOME/.local/bin/bn`, saved copies remain until checks pass.
- [ ] On both fresh installs default upgrade --check reports correct origin-derived latest/path/target, no update by default, and forced pinned HTTPS replacement reports upgraded=true and executes the verified binary. Forward HTTPS test has a recorded owner/trigger for the next release.
- [ ] External tasks have exact files and owners, separate authorization where required, unchanged crew sums/forge pin, and no mechanical rewrite of ensemble's Go dependency.

Definition of done for the **local migration**: packages 1–4 pass the applicable gates, with forward HTTPS verification explicitly deferred and tracked. External PR completion is separately reported and does not block the local Rust release. Definition of done for **this planning session**: reviewed documents and evidence committed/pushed as the verified author on feat/operatorworks-migration; no product changes, PRs, release or installed-binary changes.

Deferred: next-release forward HTTPS upgrade; external follow-up PRs/doc edits; optional protection-policy changes; any ensemble Go module ownership migration. These are future execution items, not unfinished implementation in this session.

## Planning-session commit gate

Before committing, record all actual proposals, selection, completed refinements, failed/interrupted attempts and evidence-backed dispositions; record the last reviewed packet hash and the delivered document inventory. A blocked planning artifact may be committed/pushed, but cannot be called implementation-ready or three-seat approved after a late finding. Confirm the current branch is feat/operatorworks-migration and identity matches the user's requested author. Stage only reviewed numbered documents and curated research under this directory (the directory is ignored, so use explicit force-add paths); exclude raw provider transport logs, session identifiers, absolute home paths, credential material and scratch source. Inspect `git diff --cached --name-only`, `git diff --cached --check` and the full staged content for scope/privacy. After commit require `git diff --name-only origin/main...HEAD` to contain only this plan directory, clean tracked status, and after push `git ls-remote origin refs/heads/feat/operatorworks-migration` to equal local HEAD. No product tests are needed for a document-only planning commit.
