The central idea is to make project selection, command outcomes, and binary identity explicit shared contracts. The CLI, embedded UI, capability probe, and diagnostics consume those contracts. A separate read-only scanner reports existing repository problems without repairing them.

This proposal targets revision `b9d3c8c6a688c65332ba90b8445d40d9bde1b41b`. It assumes the stated clean working tree. No implementation, inspection, or verification has been performed.

**Shared contracts and ownership**

| Concern | Owner and proposed contract |
|---|---|
| Project selection | `src/vault/resolve.rs` remains authoritative. Every entry point uses `resolve(...)`; `project_dirs(...)` supplies mapping evidence. |
| Release identity | The merged PR 28 / beans-38a0 implementation owns canonical metadata. Milestone 1 consumes its public interface and fixtures. |
| Command inventory | A proposed command catalog supplies stable command identifiers and capabilities. Inventory is generated from the actual parser definition and checked against catalog entries. |
| Mutation effects | Mutation execution owns knowledge of commits and publication attempts. Renderers never infer effects from error text. |
| JSON v2 | A proposed wire module owns envelope construction, stable codes, output streams, and exit mapping. |
| Server/UI status | A proposed runtime-status module combines canonical metadata, command inventory, and selected-project status. |
| Diagnostics and scan findings | Read-only services return typed, sanitized results. They never expose arbitrary error strings, source text, paths, credentials, or remote URLs. |

The existing CLI’s precedence rules are an **evidence gap**: the packet establishes that flag, environment, and linked-repository selection must agree, but does not establish their order. The implementation must preserve the CLI’s actual selection behavior and route the server through that same resolver. This proposal does not invent a second precedence policy.

Proposed types are:

- `CommandId`: a stable command identifier, distinct from any durable operation ID.
- `CommandDescriptor`: identifier, availability, effect classification, and supported output formats.
- `SelectedProject`: an adapter around the existing resolver result, including selection provenance for internal use.
- `CommandOutcome<T>`: command identifier, outcome, stable code, effect, delivery, typed result, and sanitized error.
- `Effect`: `None` or `LocalCommit { sha }`.
- `Delivery`: `NotAttempted`, `Local`, `Published`, or `Uncertain`.
- `RuntimeStatus`: canonical release identity, command inventory, wire formats, and project readiness.
- `DiagnosticReport` and `ScanReport`: structured findings with fixed categories and counts.

Exact existing resolver and release-metadata types are unavailable. These proposed adapters must use their actual interfaces rather than replace them.

**Control flow and JSON v2**

I propose the explicit selector:

```text
beans --output=json-v2 <command>
```

A small bootstrap parser consumes this leading selector before ordinary command parsing. Once selected, missing arguments, invalid values, unknown commands, and ordinary parse failures all use JSON v2. A repeated selector is an input error. Without an explicit selector, normal human output remains available.

The current selector spelling and parser library are **evidence gaps**. Adopting this spelling, or changing an existing selector, requires the requested breaking-API owner review.

The flow is:

```text
output selection → argument parsing → shared project resolution
                 → command execution → typed outcome → selected renderer
```

All mutation families return the same outcome structure. Their command-specific result objects may differ, but the envelope’s keys and meanings remain fixed. Proposed top-level fields are:

```text
schema_version, command, outcome, code, effect, delivery, result, error
```

All fields are present. Inapplicable values use `null`; `command` is `null` when parsing never identifies a command. `effect` contains a commit SHA only when a local commit is known to exist. No new operation identifier is introduced.

| Situation | Stable code | Outcome | Exit |
|---|---|---|---:|
| Successful command | `OK` | `succeeded` | 0 |
| Missing required input | `INPUT_MISSING` | `rejected` | 2 |
| Invalid input or parse failure | `INPUT_INVALID` | `rejected` | 2 |
| Known conflict | `CONFLICT` | `failed` | 3 |
| Publication cannot be established | `PUBLICATION_UNCERTAIN` | `uncertain` | 4 |
| Other execution or readiness failure | `EXECUTION_FAILED` | `failed` | 1 |

For a writable stdout, JSON mode emits exactly one newline-terminated envelope on stdout. Application diagnostics and progress do not appear on stderr in this mode. Human help is requested through human output; machine clients use the capability probe for inventory. If stdout itself fails, the process exits 1; a complete envelope cannot be guaranteed, and it must not attempt a second envelope on stderr.

The effect and delivery fields remain independent of the exit code:

- A rejected channel collision reports `effect: none`.
- A contention failure that retains a local commit reports that commit and `delivery: local`.
- An uncertain push reports the known local commit and `delivery: uncertain`.
- An intentionally local successful mutation reports `delivery: local`.

This addresses the packet’s observed variation between mutation families without hiding retained work. It also prevents a generic error handler from incorrectly claiming that nothing changed.

Recovery guidance is informational: preserve the commit and repository history, and advise inspecting local and remote state before another mutation. Milestone 1 adds no automatic retries, rollback, durable operation IDs, or pickup protocol.

**Binary identity, embedded UI, and fresh-machine behavior**

The command inventory should be derived from the actual parser, with a completeness check requiring every executable command to have a `CommandDescriptor`. This avoids maintaining a second list that can silently omit a shipped command.

`RuntimeStatus` consumes the merged canonical release metadata and this inventory. The CLI capability probe and embedded UI receive the same status representation. The UI obtains runtime status from the running server rather than relying solely on values baked into generated assets.

Two proposed commands are:

```text
beans --output=json-v2 capabilities
beans --output=json-v2 doctor
```

`capabilities` requires neither a hub nor a project. It reports release identity, command inventory, JSON v2 support, and compiled capabilities. It performs no repository initialization or network access.

`doctor` performs read-only checks for Git availability, hub configuration, project resolution, mapping readability, and required local prerequisites. Missing setup produces a structured report and exit 1; malformed command input produces exit 2. Permission metadata can be reported as a preliminary check, but must not be presented as proof that a future write will succeed. Remediation messages use fixed, portable instructions without interpolating private paths or configuration values.

A proposed status route, `/api/status`, is registered through `src/server/mod.rs::router`. It follows the merged HTTP hardening behavior. Its selected-project information is limited to readiness; it does not disclose paths or environment values.

**Read-only Markdown scan**

A proposed `scan` command traverses the selected hub’s configured Markdown roots and returns all findings together:

- Duplicate or ambiguous issue IDs.
- Ambiguous or inconsistent project mappings.
- Cross-repository references whose targets are unavailable, ambiguous, or inconsistent.
- Machine-local handoff artifacts that obstruct portability.

The scanner shares existing Markdown, identifier, and reference parsing wherever those parsers exist. Their locations and grammars are **evidence gaps**. Artifact rules without authoritative schema evidence must be labeled `suspected`, not definite violations. An unavailable repository is reported as unresolved, not as proof that its referenced issue is invalid.

Traversal does not follow symlinks outside configured roots. It does not fetch, initialize repositories, update indexes, create lock files, rewrite Markdown, or repair mappings. Unreadable inputs produce sanitized findings and an incomplete-scan indicator.

Reports contain finding categories, counts, severity, file ordinals, and line numbers. They contain no source paths, issue text, raw IDs, project names, URLs, environment values, or raw errors. Opaque file ordinals are meaningful only within that scan; portable pickup and durable identifiers remain later work.

**Change points and module boundaries**

| Existing evidence | Proposed change |
|---|---|
| `src/vault/resolve.rs:85`, `project_dirs` | Reuse mapping discovery for selection diagnostics and scanning. Extend only if the existing return type cannot express necessary read-only findings. |
| `src/vault/resolve.rs:92`, `resolve` | Make this the common selection entry point for CLI and server startup. |
| `src/server/mod.rs:42`, `App::new` | Accept the common selected-project result rather than independently interpreting a project string. |
| `src/server/mod.rs:61`, `refresh` | Refresh project data while retaining the established selection and runtime identity. |
| `src/server/mod.rs:69`, `router` | Expose runtime status under the merged hardening rules. |
| `src/server/mod.rs:161`, `watcher` | Preserve established selection during refresh; propagate sanitized status failures. |
| `src/server/mod.rs:193`, `run` | Route startup selection through the shared resolver. |
| Mutation excerpt at line 305 | Replace ad hoc JSON construction with `CommandOutcome` rendering. |
| Uncertain-delivery branch at line 320 | Preserve uncertainty and local-commit evidence in the shared outcome. |
| `tests/channel_journey.rs` | Extend journey assertions for selection, envelopes, effects, and delivery. |
| `tests/fixtures/hub`, `tests/fixtures/broken-overlay` | Add isolated selection and scan fixtures. |
| `docs/cli.md`, `docs/server.md` | Document selector, exit/stream contract, probe, diagnostics, scan, and runtime status. |

Explicitly proposed new files and principal symbols:

- `src/command_catalog.rs`: `CommandId`, `CommandDescriptor`, `command_inventory`.
- `src/command_outcome.rs`: `CommandOutcome`, `Effect`, `Delivery`, `OutcomeCode`.
- `src/wire/mod.rs`, `src/wire/v2.rs`: `render_v2`, envelope serialization, exit mapping.
- `src/runtime_status.rs`: `RuntimeStatus`, `runtime_status`.
- `src/diagnostics.rs`: `DiagnosticReport`, `diagnose`.
- `src/vault/scan.rs`: `ScanReport`, `scan_markdown`.
- `tests/milestone1_contract.rs`: externally observable contract tests.

Module declarations and CLI dispatch must be updated during implementation. Their exact files are absent from the packet. Likewise, the filenames containing `fn main()` at line 21, the asset-array generator at line 47, and the mutation excerpts are not established. They must be located before editing; calling the generator `build.rs` would be an unsupported assumption.

The embedded UI source path is also unknown. Change its actual status consumer after inspection, then regenerate assets through the established build path. Do not introduce a second release-metadata generator.

**Dependency-ordered implementation**

1. Consume the merged beans-lacx hardening and PR 28 / beans-38a0 metadata results, including fixtures. Establish their public interfaces without implementing either owner’s change.
2. Add the command catalog and shared outcome types; define the reviewed wire contract.
3. Connect CLI and server selection to the common resolver and add parity fixtures.
4. Add bootstrap output selection and the JSON v2 renderer; migrate every mutation family, including early parse errors and uncertain publication.
5. Add runtime status, capabilities, and read-only setup diagnostics; connect embedded UI status.
6. Add the Markdown scanner and privacy-safe reports.
7. Complete contract coverage, documentation, build verification, and independent review.

Attach this work to the existing beans-pz6d, yr7a, ral5, wrfe, and eqzu records. Their individual scope mappings are not supplied, so this proposal does not assign meanings or create duplicates.

No history rewrite, stored-data migration, feature flag, release configuration change, or CI change is proposed. Security, authentication, secret handling, breaking interfaces, and any discovered migration requirement need owner review. Publishing remains outside this implementation.

**Acceptance and verification**

The user-visible gates are:

- Equivalent flag, environment, and linked-repository inputs select the same project in CLI and server, including conflicting and missing inputs.
- Binary capability output, server status, embedded UI status, and generated command inventory agree with the merged canonical metadata.
- Fresh-machine `capabilities` succeeds without a hub; `doctor` gives sanitized, actionable missing-setup results.
- Every JSON v2 case has the expected envelope count, stdout/stderr behavior, exit code, effect, and delivery.
- Contention preserves and reports a retained local commit; uncertain publication stays explicitly uncertain.
- Scanning reports seeded findings while leaving Markdown, tracked state, repository administration state, and history unchanged.
- The merged hardening fixture proves an unauthorized write is refused and leaves writer state untouched. That proof is a release gate, not an HTTP implementation task here.

The packet supports these exact project verification commands:

```sh
make test
make ci
make build
make release-build
make distribution-test
```

Run heavy suites on the aarch64 integration host in private scratch directories with an isolated hub. Use tiny local-transport live calls for uncertainty and contention checks, consistent with the earlier study’s evidence. Capture sanitized assertions rather than secrets or raw diagnostics.

Compile placeholder UI and full UI separately, then restore generated UI assets and verify the intended diff. Native proofs must run on x86_64.

The packet does **not** provide the UI-mode switches, native-proof commands, target contents, or test-filter syntax. Those are verification evidence gaps: the implementation run must inspect the existing Make targets and document the exact invocations before claiming those gates pass. `make release-build` is a local verification target here, not permission to publish.

This approach fits because it centralizes decisions already required to agree while keeping mutation effects explicit and preserving history. Its main tradeoff is the breadth of migrating every command family into a common outcome contract.

A credible alternative is to normalize existing printed JSON and errors at the outer CLI boundary. I reject it because output text cannot reliably reveal whether contention retained a commit or publication became uncertain.

The uncertain fact most likely to change the recommendation is whether mutation execution currently exposes commit and publication outcomes structurally. If it exposes only opaque errors, a narrow execution-layer result refactor must precede JSON normalization; the wire layer cannot safely reconstruct those facts.
