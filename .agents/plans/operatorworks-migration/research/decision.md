# Selection criteria (declared before proposals)

Hard constraints: plan only; only plan files change; no compatibility machinery; no redirects relied on; release authorized separately; external changes deferred; no private source/credentials/machine addresses in artifacts.

Score each 1–5: (1) smallest coherent ownership change preserving exact manifest validation; (2) complete install and self-update evidence including true replacement; (3) executable release sequencing and rollback; (4) guard simplicity and historical exclusions; (5) external Go dependency safety and explicit authorization boundaries. Choose simplicity on ties. Record convergence honestly.

Initial rubric recorded before proposals; selection is documented below.

## Evidence check before selection

Source remains b9d3c8c6a688c65332ba90b8445d40d9bde1b41b. No user answer, compatibility constraint or rollout policy changed. supplements/probe results clarify fixture provenance and bounded experiment outcomes, not architecture. See supplement.md and probes.md.

## Proposal comparison

All three CLI proposals satisfy the direct-cutover hard constraint and converge on two literal defaults, strict manifests, v0.5.1 and fresh reinstalls. They are **not three distinct architectures**. Their viable differences concern guard placement and whether version preparation is separate. A bounded divergence request went to Sol on inline CI versus a standalone scanner, and one merge versus two; its complete response is under proposals/divergence/sol. One bounded pass is sufficient: direct-cutover convergence is unavoidable given the user's explicit constraint.

Scores below assess useful implementation strategy, not provider reputation; 5 is strongest.

| Proposal | Ownership/simplicity | Behavior proof | Release/recovery | Guard | External Go safety | Total |
| --- | --- | --- | --- | --- | --- | --- |
| Opus initial | 4 | 3 | 3 | 4 | 5 | 19 |
| Sol initial | 4 | 3 | 5 | 4 | 5 | 21 |
| Grok initial | 4 | 2 | 4 | 4 | 5 | 19 |
| Sol bounded divergence | 5 | 4 | 5 | 5 | 5 | 24 |

Evidence: Opus introduces standalone scanner plus a test file and Make target; its old-release visibility fallback is unsuitable and rejected. Sol initial keeps distribution tests together and rejects stale latest rollback, but adds a scanner for one search. Grok has a coherent single-merge release approach but lacks sufficient new upgrade/install-path coverage. The Sol bounded response moves the one search to existing reusable CI and explicitly handles search errors without adding production interfaces. All initial responses need caller corrections for Cargo repository metadata, Cargo Git's incomplete UI, strict fixture byte/provenance consistency, and real forward replacement coverage.

## Selected base and adopted corrections

Select the Sol bounded divergence direct-cutover/inline-CI strategy, using its original proposal's conservative first-release recovery. Preserve existing updater/installer ownership and all strict checks. Bundle root version/lock preparation with the future migration implementation so one merged commit is taggable. Keep publication as a separately authorized action after merged-main CI and dry run.

Adopt Opus's unset-default transport observation, Sol's no-stale-manifest rollback floor, and Grok's single coherent version bump. The final plan has an inline CI guard and disposable tests of the exact block, without a custom YAML extractor or permanent second guard harness. A standalone guard is a credible alternative if the policy grows; it is unnecessary for one fixed search. Generating both defaults from new configuration introduces more state than two existing constants and is rejected. A second version-only merge adds coordination without a separate product need.

Caller additions satisfy omitted explicit user outcomes: Cargo repository metadata, full install matrix including technically supported CLI-only Cargo Git, fixture encoded bytes/provenance, actual no-force file-tree replacement, enhanced release JSON/URL assertions, same-version HTTPS replacement on fresh installations now and deferred next-release forward HTTPS verification. No new compatibility layer or release schema.

## Remaining tradeoffs and constraints

The inline guard runs in reusable CI, not make ci; execute its exact block locally in a disposable repository. First-release rollback uses the saved binary, not stale manifest installs. Direct Go full build timed out in its independent cache; preserve its working pin and do not assert uncached-direct reproducibility. Org settings visibility is limited; an org owner can attest effective restrictions before tag. These facts do not block local implementation. Matt's release and outside-organization authorization remain action-specific gates.

All three initial proposal seats completed through subscription CLIs. No native replacements were used. CLI primary identity is only claimed where metadata reports it; see panel-provenance.json. All three initial constructive refinements completed. Focused follow-up and late-source finding are recorded below.

## Late source finding and final planning status

The tracked-file audit found nine retired-path references in the immutable historical export. The follow-up authorizes the planner to decide: preserve its bytes and matching provenance digest, exempt only its exact path with a documented comment, and keep every other tracked product file guarded. The import test has semantic/idempotence assertions, not a fixed expected output hash; editing the text would still change imported issue bodies and invalidate original provenance. Retargeting offers no product benefit. Matt may override this decision. See [fixture evidence and resolution](fixture-guard-gap.md).

The plan is Ready for implementation. The follow-up also requires primary live Spark testing of all install paths, real HTTPS upgrade/replacement and isolated hub journeys, with secondary x86_64 coverage. A real forward HTTPS test needs two published new-origin versions; ask Matt about a tiny separately authorized v0.5.2, otherwise run when a later release exists. No implementation or release is authorized by these plan changes.

All three initial refinements completed. Opus/Sol focused follow-up responses were complete; their actionable consistency findings were corrected locally. Grok's focused follow-up timed out at 600 seconds (exit 124); the one corrected retry used 1200 seconds but was intentionally interrupted after the late source finding made the packet incomplete. This is not usage exhaustion, and no native subagent replaced it. The original snapshot required policy resolution. This follow-up explicitly needs only a quick self-review, which supersedes that review requirement; no panel was rerun. Do not count a timed-out/interrupted seat or this follow-up as new panel approval.
