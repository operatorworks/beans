Milestone 1 is an observation baseline: one shared resolver, one explicitly selected JSON v2 envelope, and read-only diagnostics. It does not take ownership of HTTP writes, release metadata, durable operation IDs, claims, wake, rollouts, or portable pickup.

## Central idea

Make the current tracker safe to inspect and machine-check without changing hub history or default output. Three inputs (flag, environment, linked repo) reach the same `resolve` result the CLI already uses. Mutation results and input failures, when JSON v2 is explicitly selected, share one envelope with a fixed code, stream, and exit. A fresh machine can probe capabilities and scan existing Markdown without writing, and without copying credentials or private paths into the report. Release agreement and the unauthorized-write gate are checks against the merged beans-38a0 / PR 28 metadata and the merged beans-lacx refusal behavior.

Ground revision is `b9d3c8c6a688c65332ba90b8445d40d9bde1b41b` on a clean tree. Implementation and review are separate runs. Security, auth, secrets, breaking API, and publishing review happen before this is called done. There is no migration in this milestone, so migration review is a confirmation that no Markdown or history rewrite landed.

## Ownership

| State | Owner | This milestone |
| --- | --- | --- |
| Hub Markdown and Git history | Existing vault writer | Read on the scan/probe paths. Existing mutations keep current commit behavior. No rebase, amend, or filter. |
| Project choice | `resolve` in `src/vault/resolve.rs` | CLI flag, environment, and linked repo are inputs to that function. `App::new` / `run` keep receiving an already chosen `project: String`. |
| Wire mode | Process-local, chosen on the command | Explicit JSON v2 selection for that invocation. Not stored in the hub and not a feature flag. |
| Delivery outcome | Existing `Delivery` (`Published`, `Local`, `Uncertain` appear in the packet) | v2 reports it. It does not add a fourth publication state. |
| Operation id on the success payload | Current ephemeral `operation.id()` | Left out of the v2 stability contract. Durable ids belong to a later milestone. |
| Canonical release metadata and its fixtures | beans-38a0 / PR 28 | Read and compare only. |
| Unauthorized-write refusal | beans-lacx | Assert the refusal leaves writer state untouched. Do not reimplement it. |
| Embedded UI bytes | Existing asset generator (`pub static ASSETS`) | Read a status value that describes those bytes. Restore generated assets after placeholder and full UI compiles. |
| Machine-local handoff artifacts | Later portable-pickup milestone | Reported if present. Not moved or deleted. |

## Types, boundaries, and flow

**Proposed types** (new; not claimed to exist):

- `WireMode`: `Legacy` | `JsonV2`. `Legacy` means the current per-family output.
- `OutcomeCode`: `ok` | `invalid_input` | `conflict` | `uncertain_publication`.
- `JsonV2Envelope`: `code`, optional `delivery` (`published` | `local` | `uncertain`), optional `sha`, `message`. No required operation id. No duplicate `commit` field beside `sha`.
- `RedactedPath`: a display string that has dropped absolute prefixes, home directories, and credential-shaped query values. Scan and diagnostics render locations only through this.
- `EmbeddedUiStatus`: `placeholder` | `full`, derived from what the asset generator actually emitted.
- `ScanFinding`: `ambiguous_id` | `project_mapping` | `cross_repo_ref` | `machine_local_artifact`, plus a redacted location and the raw project-id bytes when needed.

`project_dirs` returns `Vec<Vec<u8>>`. Project identities stay byte strings. Non-UTF-8 names are hex-encoded in reports, not passed through a lossy string conversion.

**Proposed v2 stream and exit contract** (exit numbers are proposed; the packet does not show current exit codes):

| Situation | Code | Stream | Exit |
| --- | --- | --- | --- |
| Published or local-only success | `ok`, with `delivery` `published` or `local`, and `sha` | stdout | 0 |
| Invalid, missing, or parse failure after v2 was selected | `invalid_input` | stderr | 2 |
| Channel collision (today’s rejected envelope) | `conflict` | stderr | 1 |
| Uncertain publication, local commit retained | `uncertain_publication`, `delivery` `uncertain`, `sha` set | stdout | 3 |
| Selector itself not parsed, so v2 was never selected | unchanged stderr text | stderr | unchanged |

Success stays on stdout because the attempt completed. `invalid_input` and `conflict` stay on stderr because no successful result exists. `uncertain_publication` is stdout because a commit exists and a caller must read `sha` before any retry. Retry is not implied by the exit. The local commit stays; history is not rolled back.

**Control flow**

1. Parse the explicit v2 selector with the rest of the command.
2. Resolve the project only through `resolve(hub, ResolveOptions)`.
3. On input failure, emit `invalid_input` when v2 is selected. Do not open a write.
4. On an existing mutation, branch from the current result:
   - pushed → `published`
   - not pushed, delivery local → `local`
   - `Delivery::Uncertain` → `uncertain_publication` and keep the local commit
   - collision rejection → `conflict`
5. `Legacy` leaves those emitters on their current JSON and stderr behavior.
6. Probe and scan call the same resolver and redaction helper, then exit. They do not call `router`, `watcher`, or the writer.
7. The agreement check reads beans-38a0 metadata, `EmbeddedUiStatus`, and the command list the binary already exposes, then compares all three to the shipped binary.

**Module boundaries**

- `src/vault/resolve.rs` remains the only project-selection implementation. Server code does not grow a second selector.
- A new output module owns `WireMode`, the envelope, and redaction. CLI emission calls it. The server stack is outside this milestone (beans-lacx owns HTTP).
- Scan and probe live beside the CLI, using `project_dirs` and `resolve`. They do not link into `router` or `run`.
- The asset generator remains the only writer of `ASSETS`. This milestone reads status; it does not redesign embedding.
- `tests/channel_journey.rs` keeps the legacy journey. v2 expectations are added beside it, using `tests/fixtures/hub` and `tests/fixtures/broken-overlay`.

## Existing change points and proposed symbols

Verified seams to change or wrap:

- `src/vault/resolve.rs`: `project_dirs` (line 85) and `resolve` (line 92). Callers that interpret flag, environment, or linked repo must pass those through `ResolveOptions`. Behavior of `resolve` stays the CLI’s current behavior.
- `src/server/mod.rs`: `App::new` (line 42) and `run` (line 193) stay consumers of an already resolved `project: String`. `refresh` (61), `router` (69), and `watcher` (161) stay untouched.
- Unnamed success builder at line 305, which sets `delivery` to `Published` when `result.pushed` and `Local` otherwise, and includes `operation.id()`, `key`, `commit`, `sha`, `pushed`, and `message`. When v2 is selected, this builder’s result is mapped into `JsonV2Envelope` instead of that object.
- Unnamed branch at line 320, `delivery == Delivery::Uncertain`. When v2 is selected, this branch emits `uncertain_publication` and does not drop `result.sha`.
- Unnamed `fn main` at line 21 and the `ASSETS` emitter at line 47. Add a status the binary can report. Do not change the asset table layout except to record placeholder versus full.
- Early parse-failure path (study: stderr only; no line in the packet). When v2 is already selected, route it through the same envelope emitter.
- Existing channel-collision rejected envelope. When v2 is selected, map that rejection to `conflict` without a second collision policy.
- `docs/cli.md` and `docs/server.md`: document the selector, the four codes, streams, exits, the probe, and the scan. Server doc only records that HTTP hardening and auth stay on the beans-lacx side of the boundary.

**Evidence gap:** the packet does not name the files that contain lines 21, 47, 305, and 320. Those line numbers are the change points; the implementation run must open them at that revision before editing.

**Proposed new files and symbols**, to add only if the existing harness already compiles them without Makefile or CI edits:

- `src/output/json_v2.rs`: `WireMode`, `OutcomeCode`, `JsonV2Envelope`, `write_v2`.
- `src/output/redact.rs`: `RedactedPath`.
- `src/cli/scan.rs`: `scan_hub(hub) -> Vec<ScanFinding>` (read-only).
- `src/cli/probe.rs`: `probe(hub) -> ProbeReport` (git present, hub readable, resolve works, embedded UI status, no network and no credential read).
- Tests inside `tests/channel_journey.rs`, or a new `tests/*.rs` only after confirming `make test` already picks up that path with no build-file edit.

If a new test file requires a Makefile or CI change, keep the tests in `tests/channel_journey.rs`. That constraint follows from “no release or CI edits.”

**Beans.** Do not file new issues. Match the work to existing `beans-pz6d`, `yr7a`, `ral5`, `wrfe`, and `eqzu`. **Evidence gap:** this packet does not include their titles, so the implementation run reads the hub and assigns units there. If one of those beans does not cover a gate below, stop and ask; do not open a sixth issue.

## Implementation units, in order

1. **Envelope and redaction.** Add `WireMode`, `JsonV2Envelope`, and `RedactedPath` with unit tests that do not touch Git. Legacy emission stays the default.
2. **Project-selection parity.** Characterization tests drive the real CLI for flag, environment, and linked repo, including each source alone and the combinations the CLI already accepts. Compare that project identity to `resolve`. On a mismatch, change the non-CLI caller so it uses `resolve`. Do not retune CLI precedence.
3. **v2 emission.** Wire the selector into the line 305 builder, the line 320 branch, the collision rejection, and the early parse path. `operation.id()` may remain on legacy JSON. It is not a required v2 field.
4. **Read-only scan and fresh-machine probe.** Walk `project_dirs` output. Report ambiguous ids, project-mapping disagreements, cross-repository references, and machine-local handoff artifacts. Probe a scratch hub with no secrets configured. Both commands use redaction and, when selected, the v2 envelope.
5. **Consumed-result checks.** After beans-38a0 / PR 28 and beans-lacx are present, compare canonical release metadata, `EmbeddedUiStatus`, and the generated command inventory to the binary from the existing release build. Separately, run lacx’s unauthorized write and assert the writer’s Git state is unchanged (HEAD, index, and worktree status). Compile placeholder UI and full UI with the repo’s existing compile entry points, then restore generated assets so the tree matches the clean baseline.
6. **Docs.** Update `docs/cli.md` and `docs/server.md` to the contract above.
7. **Independent review.** A separate run reviews the diff. Owner review covers the new exit contract, redaction, and the fact that publishing behavior is only reported.

Units 1–2 can be written in parallel. Unit 3 depends on 1. Unit 4 depends on 1 and 2. Unit 5 depends on the two merged owner results plus unit 1’s UI status read. Unit 6 is last.

## Compatibility, failure, and recovery

There is no backward-compatibility obligation and no feature flag. Legacy output remains the default so current family-specific JSON, including `tests/channel_journey.rs`, keeps its meaning until a command selects v2. v2 is additive and explicit.

No Markdown rewrite, no hub migration, no history rewrite. Scan and probe are read-only: a crash mid-scan leaves the hub unchanged because it never writes.

Failure handling:

- Parse or missing input under v2: stderr `invalid_input`, no Git operation.
- Collision: existing rejection semantics, v2 code `conflict`. Do not add a rollback the current path does not already perform.
- Uncertain publication: keep the local commit and the sha in the envelope. Do not reset. A later retry is a human decision because a local commit may already exist. The study’s note that contention can retain a local commit is why exit 3 is distinct from both success and conflict.
- Unauthorized write: beans-lacx refuses it and leaves writer state untouched. This milestone only measures that. If the measurement fails, stop; do not patch the writer here.
- Asset compile failure: restore generated UI assets before returning, so a failed check does not leave untracked or modified asset output.
- Probe or scan failure: non-zero exit, redacted message, no partial report file in the hub.

The study used local Git transport. Verification stays on local transport. Live calls stay tiny and go through an isolated hub in a private scratch directory. Reports must not print tokens, credential files, or absolute private paths.

## Acceptance checks and verification

User-visible checks:

- The same project identity results from the CLI flag, the CLI environment input, and the linked repo, and from `resolve` for those same inputs.
- With v2 selected: success (`published` and `local`), `invalid_input` (missing, invalid, and parse), `conflict`, and `uncertain_publication` match the stream and exit table, including a retained sha on the uncertain path.
- Without v2 selected, `tests/channel_journey.rs` legacy expectations still hold, including stderr-only early parse failure and the current collision envelope.
- On a fresh scratch machine, the probe runs with no configured credentials and reports git availability, hub readability, and embedded UI status. Output contains no secret and no private absolute path.
- The scan reports ambiguous ids, project-mapping problems, cross-repo references, and machine-local handoff artifacts against `tests/fixtures/hub` and `tests/fixtures/broken-overlay`, and a clean fixture run does not change `git status` inside the fixture.
- Canonical release metadata, embedded UI status, and the generated command inventory match the shipped binary.
- An unauthorized write is refused and the writer HEAD, index, and worktree status are unchanged.
- Placeholder UI and full UI each compile, and generated assets are restored afterward. The worktree is clean.

Commands, using only targets named in the packet:

- `make test`
- `make build`
- `make ci`
- `make release-build`
- `make distribution-test`

Native binary agreement runs on x86_64. Heavy Git and scan tests run on the aarch64 integration host, in private scratch directories, on an isolated hub, with tiny live calls and no secret output. Placeholder and full UI compiles use the existing entry points, then generated assets are restored.

**Evidence gap:** the packet names those make targets and the two UI compiles, but not the UI compile commands, the beans-38a0 fixture path, or whether `make test` globs `tests/*.rs`. Confirm those at the ground revision before adding files.

## Why this fits, the tradeoff, and the rejected alternative

This fits because the packet already has the seams the gates need: `resolve` / `project_dirs`, a success payload that distinguishes pushed from local, a separate `Delivery::Uncertain` branch, a collision rejection, an `ASSETS` generator, and hub plus broken-overlay fixtures. The milestone makes those seams observable and stable under an explicit selector, and it leaves beans-lacx and beans-38a0 as consumed results.

The main tradeoff is a dual output path. Legacy JSON stays in place, and v2 is a parallel envelope at the same emission sites. Callers must pass the selector, and tests must cover both. That is the cost of keeping v2 explicitly selectable while family-specific JSON still varies.

The alternative I rejected is to replace every mutation’s JSON in place and to build release metadata plus HTTP write refusal inside this milestone. That would ignore the separate owners, and it would turn the study’s per-family payload differences into a single breaking rewrite. Explicit selection plus consumption of the merged work is the smaller baseline.

The uncertain fact that would change this recommendation: whether “contention may retain a local commit” is the line 320 `Delivery::Uncertain` branch, or the same path as the channel-collision rejected envelope. The source shows those as different branches, and this design encodes them as `uncertain_publication` versus `conflict`. If they are one path, the exit-3 contract is wrong and v2 should expose a single rejection code plus a `sha` only when a commit was actually retained. Two related gaps would also reorder the work: if `b9d3c8c6a688c65332ba90b8445d40d9bde1b41b` does not contain merged beans-lacx and PR 28, unit 5 waits on those merges instead of stubbing them; if the early parser cannot see the v2 selector, parse failures before a known selector stay stderr text, and only post-selection failures use `invalid_input`.
