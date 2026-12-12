# 6. Risks and decisions for Matt

The plan is Ready for implementation. The fixture policy below is decided and overridable by Matt. Release authorization remains a separate future gate; planning authorizes none of the actions below.

| Decision/risk | Recommendation | Owner and resolution point |
| --- | --- | --- |
| Historical JSONL fixture versus guard (decided) | Preserve the immutable export and its matching provenance digest; exempt only that exact path with a comment. All other fixtures remain guarded. See research/fixture-guard-gap.md. | Evidence-backed plan decision; Matt may override before implementation. No readiness hold. |
| Second release for forward HTTPS proof | Does Matt want a second tiny authorized release, e.g. v0.5.2, purely to prove default v0.5.1 → newer upgrade over HTTPS? Otherwise run the exact package 4 procedure when any later release is published. | Matt; only v0.5.1 is currently planned. Each tag needs separate explicit version/SHA approval; no second release is authorized here. |
| Release version | v0.5.1; choose a greater patch if already occupied at implementation time | Matt, before version-bump commit/release approval; non-blocking for URL changes |
| Stale v0.3.0–v0.5.0 releases | Leave release assets/tags untouched; document only v0.5.1+ manifest installs | Plan default; Matt can change documentation policy before publication, non-blocking |
| Release authorization | Matt explicitly approves the version and merged main SHA before annotated tag creation/push | Blocking for release only; approval is not supplied by this planning request |
| Repositories outside operatorworks | Request Matt's authorization per target; keep ensemble's functioning Go pin/imports | Matt, before external changes; non-blocking for local migration |
| Branch/tag protection absent in repository audit | Report and let Matt choose policy; inspect inherited restrictions before release | Matt/Op, before tag; unresolvable permissions block release, not source edits |

Operational risks have concrete controls: no installable new-default latest until publication (package 3), incompatible stale manifests (documented minimum, no rewriting), version/lock mismatch (locked checks), incomplete Cargo Git UI (documented CLI-only path), mirror-origin mismatch (regenerate manifests), unavailable Go source in a future environment (retain working pin and separate decision), managed-binary failure (saved local copy), and settings visibility gaps (read-only preflight plus dry run and tag smoke).

Forward HTTPS upgrade needs a later separately authorized release. CI file-tree default upgrades and immediate forced HTTPS replacement provide current evidence; do not declare the deferred test passed. No extra feature flags, telemetry system, compatibility APIs or infrastructure are needed.
