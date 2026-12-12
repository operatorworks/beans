### Coverage

| Requirement | Plan | Acceptance |
|---|---|---|
| Project selection matches CLI across flag, env, linked repo | WP1 `vault::resolve` before `server::run` | Two linked repos, conflicting flag/env, missing project, unlinked cwd, absent hub |
| Embedded UI status and command inventory match the binary | WP1 capabilities, `build.rs`, health, `docs/cli.md` | placeholder/full/incomplete; byte-identical docs; HTTP root and one full-build asset |
| Canonical release metadata matches the binary | WP1 “PR 28 identity”; WP4 one read-only check | **No usable pin** (F1) |
| JSON v2: success, invalid/missing input, parse failure, conflict, uncertain publication; stable codes, stream, exit | WP2 | Named fixtures; one JSON value, exit, code, refs |
| Fresh-machine capability probe and setup | WP1 before hub checks; WP3 `bn doctor` | Report with no hub — **exit unset** (F3) |
| Read-only scan: ambiguous IDs, mappings, cross-repo refs, machine-local handoff | WP3 `src/vault/audit.rs` | Fixture, snapshots, no network or writes |
| No credentials or private paths in reports | WP3 exclusions | “Sanitized” only — **canaries unnamed** (F4) |
| History intact; no durable operation IDs | WP2 effect rules; WP4 revert | No fabricated OID; **retained-commit conflict not a fixture** (F2) |
| Consume beans-lacx and PR 28; do not implement them; refused write leaves writer state untouched | WP4; pending blocks that gate | **No SHA, test name, or fixture path** (F1) |
| No release or CI edits; heavy tests on aarch64; native proof on x86_64 | WP4 | Spark `make test` / `distribution-test` / `ci`; existing x86_64 CI |
| Explicit JSON v2; later milestones own claims, wake, rollouts, pickup | WP2 grammar; WP3/WP4 deferrals | Stated |
| Owner review; separate implementation; gauntlet Opus, Sol, Grok | WP4 | Missing seat blocks merge |
| Match beans-pz6d, yr7a, ral5, wrfe, eqzu; push the plan branch with no PR | **Unmapped** | — |

### Findings

**F1 — Blocking. Pins and server ownership.** WP1 identity and `App` construction; WP4 auth gate. PR 28 and beans-lacx are names only: no merge revision, upstream test, or fixture path. A request is not acceptance. Anchors show `App::new(hub, project: String)` and `run(...)`, and no writer-invocation counter. The agent will invent a distribution identity, change `App::new`/`run` beside lacx, or add a counter. WP1 should report version, UI kind, and command inventory from embedded bytes only. The identity check and unauthorized-write gate stay blocked until the merged revision, test name, and fixture output are recorded. Pass the selected project string through the existing `run` arguments.

**F2 — Blocking. Effect facts.** WP2 `MutationResult` and delivery. The non-uncertain payload is `Published` when `pushed`, otherwise `Local` (anchor 305); `Uncertain` is a separate branch (320). The study saw contention keep a local commit, on local Git transport. The plan both keeps retry and forbids automatic retry. A lost reply will render as `local`, a conflict test will expect no commit, and v2 will retry or skip the journal. Shims must assert boundary delivery and OID, and fix the 305 assignment if it emits `Local`. Add contention: conflict code, exit 1, local OID kept, remote HEAD unchanged. Do not call retry; leave the single attempt’s journal as it is.

**F3 — Blocking. Mode and exits.** WP2 argv scan; capabilities versus `src/lib.rs::run`; WP3 doctor. Clap exits before dispatch, and parse failures are stderr-only. Capabilities is dispatched before v2 normalization. A second scanner will misread option values and `--`; capabilities, help, and version will skip the envelope; doctor will exit 1 when the hub is missing. Only `argv[1] == --json-v2` sets the mode, then strip it. Any later token, including after `--`, stays Clap text on stderr, exit 2. Selector-first capabilities, help, and version use the one renderer. Doctor and scan exit 0 when they emit a report, including a missing hub; checks are status fields.

**F4 — Improvement. Advertised set and sanitization.** WP2 census; WP3 fixture; prime. The census body and prime’s current text are not in the packet. The agent will advertise guessed leaves, approve a snapshot that contains the fixture path, or turn on rollout rules. The named cases are the whole v2 set; other leaves stay legacy. Fixture canaries (credential, absolute path, remote URL) must be absent; cite relative record and field. Prime only corrects no-op send, local-only plan init, and epics with children.
