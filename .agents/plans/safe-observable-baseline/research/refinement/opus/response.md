**Coverage map**

| Requirement | Plan location | Acceptance / gap |
|---|---|---|
| Plan-only feature branch, no PR | README status | **Gap:** no branch name, base pin b9d3c8c, push check or no-PR check |
| Project selection parity | 01 serve dispatch | Five-scenario CLI/health comparison |
| Release metadata, UI kind, inventory agree | 01, 04 | Byte-for-byte docs regeneration, root and asset fetch; metadata gated on PR 28 |
| JSON v2 cases, codes, stream, exit | 02 | Single value, stream, exit and refs asserted; grammar conflicts (F1) |
| Fresh-machine probe and diagnostics | 01 capabilities, 03 doctor | Fresh HOME, no hub |
| Read-only Markdown scan | 03 | Before/after snapshots, non-writable hub |
| No credentials or private paths | 02, 03, 04 | Sanitization asserted |
| Consume lacx and PR 28/38a0 | 04 | **Gap:** no pins (F2) |
| Refused unauthorized writes leave state untouched | 04 | Count/bytes/HEAD comparison; count method unspecified |
| No release or CI edits | 04 | Regeneration-check placement unstated (F4) |
| Match pz6d, yr7a, ral5, wrfe, eqzu | **Missing** | F3 |
| Owner review classes | 04 PR | Covered |
| Separate run and independent review | 04 | Gauntlet unevidenced (F5) |
| aarch64 heavy, x86_64 native | 04 "Spark" | Host mapping unevidenced (F5) |
| Placeholder and full builds, restore assets | 04 | **Gap:** no clean `git status` acceptance after restore |

**Findings**

**F1. Blocking. 02 has two incompatible grammars.**
- Evidence: 02 says to detect the selector anywhere while respecting `--`, and also says it must come first with misplaced selectors rejected by Clap.
- Failure mode: the implementing agent builds the argv pre-scanner the design later rejects. Help/version behavior under v2 is undefined.
- Correction: keep selector-first only. Drop the pre-scan sentence. State the help/version envelope and exit code.

**F2. Blocking. External dependencies are unpinned and classified inconsistently.**
- Evidence: README says "verify those pins again", but no pins exist. beans-38a0 never appears. No upstream fixture names are given for lacx. 01, the first package, requires the PR 28 identity.
- Failure mode: the agent invents an identity source, or 01 stalls on a pending PR.
- Correction: record the merge SHA and test names per dependency, or mark it "pending: blocks gate X only". Let 01 ship build and UI facts with distribution identity reported as `unavailable` until PR 28 merges. Sequence server/health edits after lacx lands, or name the conflict surface in `src/server/mod.rs`.

**F3. Blocking. The existing beans are not mapped.**
- Evidence: the brief requires matching pz6d, yr7a, ral5, wrfe and eqzu. The plan never mentions them.
- Failure mode: the implementation session files duplicates.
- Correction: add a table mapping each bean to its package and gate. List unknown scope as a gap.

**F4. Improvement. Interfaces are underspecified.**
- Evidence: `App::new(hub, project: String)` (`src/server/mod.rs:42`) and `run(..., project: String)` (`:193`) cannot express a hub-wide view. `project_dirs` returns bytes (`resolve.rs:85`).
- Correction: change both to take `Resolved` or `Option<Project>`, and state how non-UTF-8 names are handled.
- Evidence: the docs regeneration check has no stated location.
- Correction: put it in `cargo test`, not in CI or Makefile edits.

**F5. Improvement. Review and host assumptions are unevidenced.**
- Evidence: "review-gauntlet with exactly Opus, Sol and Grok" and "Spark" as the aarch64 host appear nowhere in the brief.
- Correction: state "independent reviewer per brief" and confirm the host mapping, or flag both as assumptions. Name which proofs run on x86_64 CI versus the browser check.

**F6. Improvement. The uncertainty fixture has no mechanism.**
- Evidence: the study used local Git transport, but the shim mechanism is unspecified. Line 305 derives `Local` from `!pushed`.
- Correction: specify the shim, such as `ext::` or a wrapper remote helper. Add an acceptance check that an attempted-but-failed push never renders `local`.
