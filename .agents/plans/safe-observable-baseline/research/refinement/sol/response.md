Coverage map — acceptance criteria:

| Requirements | Plan location → acceptance |
|---|---|
| Plan first; feature-branch push without PR; separate implementation; ground revision, clean tree, preserved history | Overview/04 → separate implementation and no history rewrite covered; plan delivery and baseline verification missing. |
| No active users, compatibility requirement or flags; defer durable IDs, claims, wake, rollouts and portable pickup | Context/02/04 → retain these boundaries throughout implementation. |
| CLI-equivalent flag/environment/linked-repository selection | 01 → status and health agree across listed cases; invalid selection starts no writer. |
| Canonical metadata, embedded UI, command inventory, fresh-machine capabilities | 01/04 → generated documentation matches parser; both binaries match capabilities, version, health, served assets and canonical identity. |
| Selectable JSON v2; success, invalid/missing/parse errors, conflict, uncertainty; stable codes, streams, exits | 02 → subprocess fixtures verify envelopes and actual refs; selector and publication-state gaps below. |
| Fresh-machine diagnostics; read-only Markdown ambiguity, mappings, cross-repository and local-artifact inspection; privacy | 03 → fresh HOME works; malformed/unreadable/symlink cases remain visible; repeated offline scans preserve bytes, refs and state and expose no credentials/private paths. |
| Separate hardening/metadata owners; merged evidence; unauthorized writes leave writer untouched | 01/04 → dependency revisions and fixture evidence required; acceptance and live refusal gaps below. |
| Existing beans; owner review; no release/CI edits; independent review; host/isolation/testing constraints | 04 → independent review, private aarch64 scratch, isolated hub, tiny calls, no secrets, all five make targets, separate UI builds/restoration and x86_64 proof. Explicit bean mapping and edit prohibitions need reinforcement. |

Findings:

1. **Blocking — plan delivery and handoff (overview/04).** The request requires pushing planning documents on a feature branch without a PR. No step verifies `b9d3c8c6a688c65332ba90b8445d40d9bde1b41b`, records the clean baseline, or performs that delivery. An agent could start implementation or create a PR. Add a planning-only delivery checklist and record its pushed commit; explicitly prohibit release/CI edits and map work to beans-pz6d, yr7a, ral5, wrfe and eqzu.

2. **Blocking at integration/release — dependencies (01/04).** Owners are named, but accepted interfaces, usable merged pins and upstream fixture names are absent. Existing x86_64 proof availability is also unestablished. Record these as pending gates, without blocking independent work. Require evidence matching the integrated binary. Add explicit unauthorized HTTP requests against each running binary, asserting refusal, zero writer calls and unchanged state.

3. **Improvement — selector contract (02).** Argument-wide detection conflicts with the later first-position grammar. An implementing agent may build competing parsers. Make first-position detection authoritative; specify help/version behavior and test literal values, delimiters and misplaced selectors.

4. **Improvement — committed failures (02).** Evidence says contention can retain a commit. Define envelope/code/exit mappings for confirmed rejection after commitment, conflicts retaining commits, no-ops and uncertain delivery; otherwise adapters may discard effects or misclassify uncertainty.
