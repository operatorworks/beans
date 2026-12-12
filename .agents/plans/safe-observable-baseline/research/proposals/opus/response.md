# Milestone 1 Design Proposal: Observable Baseline for the Git-backed Markdown Issue Tracker

## Central idea

Add **one contract layer that the whole binary goes through**, so the baseline can be observed and tested from outside the binary:

1. **One project-resolution path.** CLI subcommands and `serve` build `ResolveOptions` the same way and call `vault::resolve::resolve`. The result records *where* the project came from.
2. **One typed JSON v2 envelope.** Every v2 output goes through it: success, usage/parse failure, invalid or missing input, conflict, and uncertain publication. Each has a stable code, stream and exit status. The envelope also has an explicit `effects` block that says what was written.
3. **Two read-only observers built on 1 and 2.**
   - `capabilities` is the probe, with setup checks under `--diagnose`.
   - `audit` is the Markdown scanner.
   
   Both share one redaction policy.
4. **Gates that consume other owners' merged work and only assert on it.** Release metadata comes from PR 28 / beans-38a0. Refused unauthorized writes come from beans-lacx. We do not implement either change.

Existing JSON output stays the default and is unchanged. v2 is opt-in only. Nothing rewrites history, migrates Markdown, or touches release/CI config.

---

## Ownership of data and state

| State | Owner | Milestone 1 stance |
|---|---|---|
| Project selection (flag / env / linked repo) | `src/vault/resolve.rs` (`resolve`, `project_dirs`) | Single owner. Callers only assemble inputs. |
| Wire format selection and envelope | New `src/output/v2.rs` | Single serializer. Commands return typed outcomes, not JSON. |
| Delivery state (`Published` / `Local` / `Uncertain`) | Existing mutation site (anchors 305/320; **file path not in packet**) | Unchanged semantics. Mapped into the envelope `effects`. |
| Release version, embedded UI status, command inventory | **beans-38a0 / PR 28** | Consumed read-only. We add agreement assertions only. |
| HTTP auth and write refusal | **beans-lacx** | Consumed. We add the untouched-writer-state gate only. |
| Embedded UI assets | Build script (anchors 21/47, assumed `build.rs`) | Not modified. Generated assets restored after builds. |
| Hub Markdown and Git history | User data | Read-only for `audit` and `capabilities`. No rewrites. |

---

## Proposed types, interfaces, modules

### Project resolution (existing module, small extension)

```rust
// src/vault/resolve.rs
pub enum ProjectSource { Flag, Env, LinkedRepo }   // + Default only if one exists today (evidence gap)
pub struct Resolved { /* existing fields */, pub source: ProjectSource }
```

- `ResolveOptions` must carry the env value and cwd **explicitly**. `resolve` should not read the process env itself.
  - *Assumption:* it currently may. If it does, lift the read into the caller.
- Proposed helper: `cli::selection::resolve_options(args, env, cwd) -> ResolveOptions`. Every subcommand uses it, **including the one that calls `server::run(hub, project, …)`** at `src/server/mod.rs:193`, so the server cannot drift from the CLI.
- Precedence is flag > env > linked repo. *Assumption:* the env var name (e.g. `BEANS_PROJECT`) and the exact precedence must be confirmed against current code, then frozen in tests.

### JSON v2 envelope (new: `src/output/v2.rs`, `src/output/mod.rs`)

```rust
pub enum Format { Legacy /* current default, unchanged */, JsonV2 }
pub enum Code { Usage, InvalidInput, MissingInput, NotFound, Conflict, PublicationUncertain, Unauthorized, Internal }
pub enum Effect { None, Local { commit: Sha }, Published { commit: Sha }, Uncertain { commit: Sha } }
pub struct Envelope<T> { format: "beans/v2", ok: bool, command: Option<String>,
                         data: Option<T>, error: Option<ErrorBody>, effects: Effect }
pub struct ErrorBody { code: Code, message: String, retryable: bool, details: serde_json::Value }
```

**Stream rule.** In v2 mode exactly one newline-terminated JSON document goes to **stdout**, for both success and failure. stderr may carry human hints, but nothing depends on it.

**Exit table** (frozen by test):

| Code | Exit |
|---|---|
| ok | 0 |
| `usage`, `invalid_input`, `missing_input` | 2 |
| `not_found` | 3 |
| `conflict` | 4 |
| `publication_uncertain` | 5 |
| `unauthorized` | 6 |
| `internal` | 1 |

**Parse failures.** This fixes the earlier finding that early parse failures go only to stderr. `main` pre-scans argv (before `--`) for `--format json-v2` or `--format=json-v2` *before* the CLI parser runs. If the parser then errors, the error becomes a `usage` envelope on stdout with exit 2.
- An unknown `--format` value falls back to the human stderr error with exit 2, because no format was successfully selected.
- `--help` and `--version` stay human.

**Mutation mapping** (the site at line 305/320):

| Outcome | Envelope |
|---|---|
| Success | `data = {id, key, commit, delivery, message}` with the same required keys for every mutation family. The duplicate `sha` is dropped in v2 only. |
| Channel collision (today a "rejected" envelope) | `conflict`, `details.kind = "channel_collision"`, `effects = None` |
| Push contention with a retained local commit | `conflict`, `effects = Local{commit}`, `retryable = true` |
| Push outcome unknown (`Delivery::Uncertain`, line 320) | `publication_uncertain`, `effects = Uncertain{commit}` |

Optional fields that vary between families move under `data.extra`. The documented required set is identical everywhere.

### Capability probe and setup diagnostics (new: `src/cli/capabilities.rs`)

`beans capabilities [--diagnose] --format json-v2` reports:
- binary version, using PR 28's accessor only, never a second source;
- supported formats;
- embedded UI kind/status, consumed from PR 28;
- resolved project and `source`, or "unresolved";
- whether git is present and its version;
- whether a git identity is configured, **as a boolean only**;
- whether the hub exists and is a repo;
- whether a remote is configured, reported as host only with userinfo stripped.

Behaviour:
- Exit 0 on a fresh machine with no hub.
- `--diagnose` exits 2 if any *required* check fails and lists every check with `pass`/`fail`/`skip`.

### Read-only audit (new: `src/cli/audit.rs`, `src/audit/{mod,rules}.rs`)

Walks `project_dirs(hub)` (`src/vault/resolve.rs:85`) and reads files directly. It runs **no git commands that might write**: no `git status`, which can refresh the index, and with `GIT_OPTIONAL_LOCKS=0` set for any git invocation it does make.

| Finding kind | What it flags |
|---|---|
| `ambiguous_id` | The same ID in more than one file or project, or a prefix collision |
| `project_mapping` | A directory that is unmapped or maps to more than one project, or a non-UTF-8 directory name (since `project_dirs` returns `Vec<u8>`) |
| `cross_repo_reference` | A reference to an ID or URL outside the resolved hub |
| `machine_local_artifact` | Absolute home or `/tmp` paths, `file://` URLs, hostnames, local worktree paths |

### Shared redaction (new: `src/redact.rs`)

Used by `capabilities` and `audit`:
- `$HOME` becomes `~`.
- Other absolute paths outside the hub become `<path>`.
- Remote URLs lose userinfo and query.
- Anything token-like is masked.

Findings carry a hub-relative file, a line number and a masked excerpt. They never contain the raw match.

---

## Exact change points

| Location | Change |
|---|---|
| `src/vault/resolve.rs:92` `resolve` | Add `source` to `Resolved`; take env and cwd via `ResolveOptions` |
| `src/server/mod.rs:193` `run` and its CLI caller | Route through the shared `resolve_options`. `App::new` at `:42` stays unchanged |
| Line 305/320 mutation output site (path unknown) | Return a typed outcome to `output::v2` instead of an inline `json!` in v2 mode. The legacy path stays as is |
| CLI entry `main` (path unknown) | argv pre-scan and v2 parse-failure envelope |
| `docs/cli.md`, `docs/server.md` | v2 contract, exit table, `capabilities`, `audit`, project precedence |
| **New tests** | `tests/project_selection.rs`, `tests/json_v2_contract.rs`, `tests/capabilities.rs`, `tests/audit_readonly.rs`, `tests/release_consistency.rs`, `tests/unauthorized_write_gate.rs` |
| **New fixtures** | `tests/fixtures/audit-hub/`, which seeds one of each finding plus a fake secret that must not appear in output. Existing `tests/fixtures/hub` and `broken-overlay` are reused |
| Existing `tests/channel_journey.rs` | Add v2-mode assertions for the collision and contention paths |

No changes to the build script, release config, CI, the server auth code (lacx), or the metadata code (38a0).

---

## Dependency-ordered implementation units

**U0. Ticket mapping and baseline (no code).**
- Map U1–U7 onto beans-pz6d, yr7a, ral5, wrfe and eqzu. File nothing new unless a unit has no match.
  - *Evidence gap:* the ticket contents are not in the packet.
- Record the current `make test` result on the aarch64 host.

**U1. Project resolution unification.**
- `ProjectSource`, explicit env/cwd inputs, a shared `resolve_options`, `serve` wired through it.
- Tests: a precedence table (flag vs env vs linked repo, each pair, and the none case) run against both the CLI path and the serve path.

**U2. JSON v2 envelope** (depends on U1 only for `command` context).
- Module, codes, exit table, argv pre-scan, mutation mapping.
- **Owner review: breaking API.**

**U3. `capabilities` / `--diagnose`** (U1, U2; the version field needs PR 28 merged).
- **Owner review: secrets and paths.**

**U4. `audit`** (U1, U2, `redact`).
- **Owner review: secrets.**

**U5. Release consistency gate** (PR 28 merged, U3).
- Asserts that these three agree:
  1. `beans --version`;
  2. `capabilities.version` and the embedded UI status;
  3. the checked-in generated command inventory diffed against the binary's own command tree.
- If PR 28 exposes no UI-status or inventory accessor, **escalate to the beans-38a0 owner rather than adding one**.

**U6. Unauthorized-write gate** (beans-lacx merged).
- Start the server on an isolated hub copy.
- Snapshot `HEAD`, `git for-each-ref`, a hash of `.git/index`, and a working-tree content hash.
- Send unauthorized POST/PUT/DELETE requests.
- Assert 401/403 (code `unauthorized` if the server uses v2) and an identical snapshot.

**U7. Docs.**

Then a **separate implementation run and an independent review**. Security, auth, secrets and API owners sign off on U2, U3, U4 and U6.

---

## Compatibility, migration, failure and recovery

- **Compatibility.** No users and no compatibility requirement. Even so, the legacy JSON default stays byte-identical, so the existing `channel_journey` expectations still hold and v2 is purely additive.
- **Migration.** None. `audit` reports only. It never edits Markdown or history.
- **Failure and recovery.** `effects` is the recovery contract, because a caller can always tell whether a commit exists locally and whether it was published:
  - `Local` with a commit after `conflict`: the caller may retry publication. That is a later milestone's operation-ID territory, so v2 only *reports*.
  - `Uncertain`: same, but the caller must not assume the commit is absent remotely.
- **Fresh machine.** `capabilities` never fails just because there is no hub, git identity or remote. Those are reported states.

---

## Acceptance checks (user-visible)

1. Each of `--project X`, the env var, and running inside a linked repo produces the same `project` and the expected `source` from `capabilities`. `serve` serves the same project.
2. `beans --format json-v2 --bogus` puts a `usage` envelope on stdout, exits 2, and stdout parses as JSON.
3. Missing argument, malformed input, channel collision, contention with a retained commit, and uncertain publication each give their stable code, exit status and correct `effects`.
4. On an empty `HOME` with no hub, `capabilities` exits 0 and `--diagnose` lists the failed checks with exit 2. No absolute home path or email appears in the output.
5. `audit` on `audit-hub` reports all four finding kinds. The fixture's `.git` and tree hashes are unchanged afterwards. The seeded fake secret never appears.
6. The version, UI status and command inventory agree. An unauthorized write is refused and the writer state is identical.

## Verification commands

These are grounded in the provided Makefile targets. The `cargo` invocations assume the Makefile wraps cargo.

```bash
# aarch64 integration host, private scratch, isolated hub, no secret output
S=$(mktemp -d) && chmod 700 "$S"
cp -a tests/fixtures/hub "$S/hub"; git init --bare -q "$S/remote.git"   # local transport, as in the study
export GIT_TERMINAL_PROMPT=0 GIT_OPTIONAL_LOCKS=0 TMPDIR="$S"

make build && make test && make ci
cargo test --test project_selection --test json_v2_contract --test capabilities \
           --test audit_readonly --test channel_journey
env -i PATH=/usr/bin:/bin HOME="$S/home" ./target/debug/beans capabilities --format json-v2   # fresh-machine probe

# after PR 28 / beans-lacx merge
cargo test --test release_consistency --test unauthorized_write_gate

# x86_64 native proofs
make release-build && make distribution-test
```

- **UI builds.** Compile the placeholder UI and the full UI as two separate builds, and run `release_consistency` against each.
  - *Evidence gap:* the switch that selects placeholder vs full UI is not in the packet.
- **Restore generated UI assets.** After building, restore the generated assets and confirm `git status --porcelain` is empty.
  - *Evidence gap:* the generated asset path is not in the packet.
- **Tiny live calls.** Run one create and one read against the isolated remote only.

---

## Why this fits, tradeoff, rejected alternative, pivotal uncertainty

**Why this fits:**
- Every gate becomes an external assertion on one choke point:
  - project selection on `resolve`;
  - wire behaviour on the `v2` envelope;
  - observability on `capabilities` and `audit`.
- The probe doubles as the observation tool for the project-selection gate.
- Other owners' work is consumed, never duplicated.

**Main tradeoff:**
- The argv pre-scan duplicates a sliver of parsing so that parse failures can be enveloped.
- A central envelope forces touching every mutation family's output path now, rather than incrementally.

**Rejected alternative:** patching each mutation family's existing `json!` payloads in place and documenting a schema. I rejected it for three reasons:
- It cannot cover early parse failures.
- It leaves the "optional fields vary by family" drift in place.
- It gives no single place for stable codes and exits, so the contract would rot.

**Uncertain fact that would change the recommendation:** the earlier study used only **local Git transport**. If, over real network transports, the code at line 305/320 cannot reliably distinguish "push rejected, local commit retained" from "push outcome unknown", then:
- I would collapse both into a single `publication_uncertain` code with `effects.commit` set;
- I would drop the `conflict`-with-`Local` split rather than promise a distinction the binary can't make.

That should be verified with a tiny live call against the isolated hub before U2's exit table is frozen.
