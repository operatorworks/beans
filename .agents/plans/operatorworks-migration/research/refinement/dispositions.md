# Constructive refinement dispositions

All pass-1 responses were read end to end. Findings were checked against the unchanged source, not accepted by vote. Fresh follow-up reviews receive the same corrected plan and additional source evidence.

| Seat / finding | Disposition and evidence | Plan location |
| --- | --- | --- |
| Sol 1 | Accept: validate Cargo Git from pushed candidate SHA before publication; final tagged install remains postrelease. | 02 install contracts; 07 checklist |
| Sol 2 | Accept: hub stays untouched; mutating bn needs separate authorization. Future authorized PR/CI artifacts hold evidence. | 07 introduction; 03 authorization step |
| Sol 3 | Resolve evidence gap: src/cli/upgrade.rs:32–46 emits six keys including current/path and suppresses progress for JSON; no interface change. | 02 existing boundaries/JSON contract |
| Sol 4 | Accept: actual latest coverage is Ubuntu promote plus two managed Linux installs; four-platform pinned coverage unchanged. | 04 matrix |
| Sol 5 | Accept: halt managed rollout, report impaired public route, seek separate authorization for metadata edits; fix forward. | 03 recovery |
| Sol 6 | Accept: final status/snapshot, staged scope/privacy, author, clean status and remote equality gates. | 07 planning-session gate; final verification |
| Opus F1 | Reject removal of current/path assertions: serializer and existing native JSON test prove those keys. Add the omitted excerpt to review evidence. Human and JSON assertions remain separate. | 02 JSON contract; 04 checks |
| Opus F2 | Accept deterministic split: existing in-crate injected-current flow proves no-force default forward replacement; native pinned replacement does not depend on comparable build version. build.rs:51 explicitly reruns on BN_VERSION changes. | 02 items 1–2 |
| Opus F3a | Resolve: repository search finds provenance metadata but no executable consumer of source_sha/harness_sha256. Keep original values unchanged; document mechanical substitution and recheck on implementation branch. | 01 fixture paragraph |
| Opus F3b | Accept: generic retired-owner wording in current docs; literal historical mapping only in excluded plans. | 01 note/guard |
| Opus F4 | Accept finalization gate. Historical review packets retain their draft status as evidence; final numbered overview and handoff receive completed status/hash. | 00, 07, decision record |
| Opus F5 | Accept stronger package assertion: both source defaults, literal canonical base and GITHUB_REPOSITORY-derived base agree before checking four asset URLs. | 02 item 4; 03 release checklist |
| Opus F6 | Retain inline CI boundary. Save exact run block verbatim once for disposable validation; no permanent YAML extractor or added Make target needed for one fixed search. UI dependency means this is before Rust checks, not before UI. | 01 guard procedure |
| Opus F7 | Resolve: src/cli/upgrade.rs:11–15 and install.sh:119 select the default for empty and unset values. No behavior change. | 02 curl-shim contract |
| Opus F8 | Resolve: Makefile:5–7 exports BN_VERSION=$(VERSION); VERSION=v0.5.1 works. | 02 full-source contract |
| Opus F9 | Accept need for concrete impaired-service recovery; reject marking a stale release latest as an intended strategy. User requires a straightforward new-location migration; halt managed rollout and obtain authorization for any metadata withdrawal, fix forward. | 03 recovery; 04 rollback |
| Opus F10 | No new permission request: user explicitly requested exact target files and document paths in this public plan plus commit/push. Only that scoped inventory and sanitized outcomes are published; private source/logs/credentials/machine identifiers are excluded. This is existing authorization, not an inferred external-write approval. | 05 inventory; 07 privacy gate |
| Opus F11 | Accept scope/author/remote-head/clean-status checks and exclusion of raw transport artifacts. | 07 planning-session gate |
| Grok 1 | Reject claimed missing library/harness: src/lib.rs exists, line 9 declares mod upgrade, and src/upgrade/mod.rs:115–244 defines Tree and older_build_is_replaced_without_flags. --lib upgrade is correct. Accept comparable-version concern through Opus F2 correction; retain existing library harness rather than duplicate it in native tests. | 02 existing boundaries and item 1 |
| Grok 2 | Accept byte agreement/guard conflict; reject speculative provenance rehash. Metadata are historical provenance, not enforced current digests. Preserve original fields, change only matching example case, document transformation generically. | 01 fixture; 07 checklist |
| Grok 3 | Resolve through actual six-key serializer and empty-override code evidence; no flags or API added. Plain and JSON output expectations are separate. | 02, 04 |
| Grok 4 | Reject claimed unused VERSION: Makefile export proves current behavior; annotated-tag source checkout remains required. | 02 table |
| Grok 5 | Accept latest-lag gate and canonical managed-path exclusion before rollout. | 04 steps 1–2 |
| Grok 6 | Accept explicit scan, fixture, historical-assets, UI, notice, override, effective-org-policy and annotated-tag checklist entries. Final panel coverage/hash recorded at closure. | 07 checklist; 00 |

No correction adds compatibility machinery or changes production ownership/schema. One focused follow-up verifies the corrected test boundary, install readiness and source-grounded contracts. This describes the original panel boundary; the later user-requested fixture resolution and quick self-review are recorded below.

## Focused follow-up dispositions (caller-verified local corrections)

- Sol: No material findings.
- Opus finding 1 accepted: remove fixed-semver injection from normal targeted tests; require version-independent native pinned assertions and one explicit SHA-like embedded-version check. This aligns local tests with CI without new runtime behavior. Corrected 02 Commands and gates.
- Opus finding 2 accepted through the offered smaller alternative: soften the accidental mandatory org-attestation clause in 07 to the actual package-3 rule. Report visibility gaps and resolve known preventing restrictions before Matt's explicit tag authorization; optional owner attestation supplies evidence but is not a new approval flow. Corrected 03/07; 06 already matches.
- These are local command/checklist consistency corrections after the reviewed packet; final snapshot inventory records the delivered documents separately. No architecture or compatibility constraint changes.

- Grok focused follow-up timed out (exit 124, configured 600 seconds). Its sole corrected retry extended timeout to 1200 seconds; it was intentionally interrupted when the late JSONL source finding made the reviewed packet incomplete. No final retry response is claimed. Raw partial artifacts remain local, sanitized failure metadata is committed.
- Follow-up resolution supersedes the former fixture-policy hold: Matt instructed the planner to decide using evidence. Preserve the exact historical export and its matching original digest; use a commented exact-path exception, strict everywhere else. See research/fixture-guard-gap.md. The plan is Ready for implementation; Matt can override this decision. The same follow-up requires live Spark integration steps and one quick self-review, without another panel. Historical packets and provider responses remain unchanged; they do not constitute review of this amendment.
