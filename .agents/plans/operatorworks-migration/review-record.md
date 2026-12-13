# Review gauntlet record

Both correctness and maintainability passes completed with the requested Opus, Sol and Grok subscription CLI seats. Every selected final seat returned a valid report for its unit's identical packet hash, with zero final coverage gaps. No native-agent or API substitution was used.

There were **75 raw finding occurrences: 72 fixed and 3 dismissed**, including repeated findings across units and successive snapshots. The ledger merges them into **49 disposition groups: 46 fixed, 3 dismissed**. No accepted finding remains deferred. See [every finding and disposition](review/reports.json), the [merged ledger](review/dispositions.md), and [models, packet hashes and seat completion](review/provenance.json).

## Scope and planner

The starting branch was feat/operatorworks-migration at 38cce874e7a2a5df062fd2c2e058885c688390e1. The pinned origin/main merge base was b9d3c8c6a688c65332ba90b8445d40d9bde1b41b. Historical planning research predating the implementation was explicitly excluded from substantive source review; all changed product text, relevant callers and numbered plan intent were supplied. Full config-codec fixture contents were included, with source-line ranges rather than per-line prefixes to remain below the CLI input limit.

Opus chose all three requested seats for both passes because the change crosses Rust, the POSIX installer, release/CI workflows, package metadata and encoded fixtures, with release-dependent and platform-dependent boundaries. It initially recommended behavior and data/docs units. Observed CLI input limits and latency justified bounded guard, release, upgrade, docs and fixture units; the same three-seat panel was reused throughout, never expanded. After maintainability fixes, all changed units were reviewed again; unchanged fixture-selected files reused their complete earlier panel, with byte identity recorded and changed provenance/guard context reviewed in the docs/guard units.

## Routes and recovery

- Opus: claude subscription CLI, requested opus; returned claude-opus-5-5 modelUsage metadata.
- Sol: codex subscription CLI with forced ChatGPT authentication, requested gpt-6.2-sol, high reasoning. Serving-model metadata was not exposed, so the requested slug is not presented as independent serving-model proof.
- Grok: cursor agent through the installed cursor.com subscription host. The catalog exposed grok-4.7 rather than the default grok-4.7-high slug; grok-4.7 was explicitly selected and returned in modelUsage metadata.

Every runner invocation placed the local CLI directory on PATH and removed CLAUDE_CODE_OAUTH_TOKEN. The skill runner removed API credential/provider overrides in child processes. No Grok API override variables were present. Subscription doctor checks passed for all seats; read-only push preflight confirmed authentication and repository write permission before review tokens were spent.

The original runner was used for planning and initial review calls. Grok's OS sandbox could not initialize because user namespaces were unavailable. An invocation-local runner copy kept the original authentication, report validation and manifest logic, while adapting only the Grok command and contract-file locator. The final Grok route used ask mode, disabled all model tools/subagents/web/memory, and supplied the full request with the installed host's --prompt-file option. This preserved read-only model behavior without the unavailable OS sandbox. The --print/--prompt-file incompatibility was corrected by using the latter's implicit single-turn mode. The original skill files and account settings were unchanged.

Initial oversized Sol input, sandbox/argument setup failures, and cancelled superseded packets are retained as incomplete attempts, not no-findings approvals. Some early snapshots had context or pending-candidate coverage gaps; the expanded caller context and actual pushed-revision installs resolved them. Larger behavior packets were replaced with smaller coherent units after observed latency. No explicit exhausted-allowance response occurred, so no native fallback was used. All original failed/superseded manifests remain unchanged in the external evidence directory.

Raw packets, CLI transports, planner output and original manifests remain in `/tmp/beans-migration-evidence`; only sanitized reports, status metadata and dispositions are committed here. The provenance index identifies every attempt and the selected completed seats. Provider session IDs, raw transport envelopes, credentials and machine-local paths are excluded.

## Verification and checkpoints

The exact commands, counts and limits are in [implementation-results.md](implementation-results.md). Final source CI passed on 536c0f6: 83 UI tests, 466 native Rust tests, 23 plan-loop tests, 18 build-skill tests, and 29 distribution tests, with one optional ShellCheck skip and zero failures. The exact local guard passed 24 cases and the package block passed 10. The full UI serve probe and isolated candidate Cargo Git installs passed. Changed source-selection behavior was tested with unset, empty and non-Unicode values; the offline native default test also passed without real curl/hash tools.

make verify executed all 466 native tests on the final source, then stopped at the explicitly documented Linux x86_64-only Verus prerequisite on this Linux aarch64 execution platform (exit 2). Codec coupling passed 13 cases and its negative control; retry coupling passed 4 journeys and its negative control. Opus's planner explicitly distinguished this expected architecture limit from new verification failures. Local panel completion does not claim formal proof success; native x86_64 proof and merged-commit checks remain pending in the unchanged CI job.

The correctness checkpoint was **1a3dd5401b08aeecb827742365155a153e1a83f0**, after verified fix commits; no empty checkpoint commit was made. Its explicit branch push and remote equality were verified before maintainability began. The last fully tested product-source commit is **536c0f6**. The maintainability checkpoint is the commit containing this final record and plan-status updates; its exact SHA is reported in the final handoff and can be resolved with `git log -1 --format=%H -- .agents/plans/operatorworks-migration/review-record.md`. The final commit's staged tree and parent are checked before its fast-forward push, and local/remote equality is checked afterward.

The three remaining requests were dismissed with evidence: R33 would remove an explicitly required independent artifact boundary; R41 treats a fixed historical minimum as a moving release label and would remove required transition/recovery guidance; R47 adds implicit verification-phase selection without preventing the cited stale-SHA mistake. The tagged/live form remains explicitly pending and was never claimed executed.

No tag, release, PR, workflow dispatch, production hub access, other-repository edit or managed-binary replacement occurred. Release dry run/publication, native x86_64 merged-commit proof, post-release HTTPS/live verification, managed reinstalls, the next-release forward HTTPS case and external follow-ups remain pending.
