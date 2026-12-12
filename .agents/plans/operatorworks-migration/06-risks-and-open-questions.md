# 6. Risks and decisions for Matt

One real source-policy decision blocks implementation readiness. Release authorization remains a separate future gate; planning authorizes none of the actions below.

| Decision/risk | Recommendation | Owner and resolution point |
| --- | --- | --- |
| Historical JSONL fixture versus guard | Nine old-path references exist in the preserved fixture; choose retargeting plus documented provenance/test adjustments, or explicitly narrow the guard. No default chosen. See research/fixture-guard-gap.md. | Matt; blocking for package 1 and plan readiness. Answer the pending fixture-policy question, then refresh source packet/selection/refinement as required. |
| Release version | v0.5.1; choose a greater patch if already occupied at implementation time | Matt, before version-bump commit/release approval; non-blocking for URL changes |
| Stale v0.3.0–v0.5.0 releases | Leave release assets/tags untouched; document only v0.5.1+ manifest installs | Plan default; Matt can change documentation policy before publication, non-blocking |
| Release authorization | Matt explicitly approves the version and merged main SHA before annotated tag creation/push | Blocking for release only; approval is not supplied by this planning request |
| Repositories outside operatorworks | Request Matt's authorization per target; keep ensemble's functioning Go pin/imports | Matt, before external changes; non-blocking for local migration |
| Branch/tag protection absent in repository audit | Report and let Matt choose policy; inspect inherited restrictions before release | Matt/Op, before tag; unresolvable permissions block release, not source edits |

Operational risks have concrete controls: no installable new-default latest until publication (package 3), incompatible stale manifests (documented minimum, no rewriting), version/lock mismatch (locked checks), incomplete Cargo Git UI (documented CLI-only path), mirror-origin mismatch (regenerate manifests), unavailable Go source in a future environment (retain working pin and separate decision), managed-binary failure (saved local copy), and settings visibility gaps (read-only preflight plus dry run and tag smoke).

Forward HTTPS upgrade needs a later separately authorized release. CI file-tree default upgrades and immediate forced HTTPS replacement provide current evidence; do not declare the deferred test passed. No extra feature flags, telemetry system, compatibility APIs or infrastructure are needed.
