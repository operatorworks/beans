Central idea: select wire mode before argument parsing, share project resolution across CLI/server, and place scanning inside a read-only diagnostics boundary. Git/Markdown remains authoritative; `App` owns its refreshable cache. Diagnostics owns transient snapshots and redacted reports; it receives no writer capability.

Proposed files: `src/wire.rs` owns `WireMode`, `Envelope<T>`, `Outcome`, and rendering; `src/diagnostics.rs` owns `DiagnosticContext`, capability/setup checks, and Markdown scanning. Proposed selector syntax is `--format json-v2`; its availability is an evidence gap.

Implement in dependency order:

1. **Resolution:** make CLI and server startup use `src/vault/resolve.rs::resolve` with identical `ResolveOptions`; use `project_dirs` for mappings. Change `src/server/mod.rs::run` and `App::new` wiring as needed. Test flag precedence over environment and linked-repository selection. Exact CLI entry filename is missing; its supplied anchor is `main:21`.

2. **Wire contract:** bootstrap mode selection from raw arguments before parsing, then route parsing, resolution and mutation outcomes through one renderer. V2 emits exactly one stdout envelope, empty stderr, stable codes and exits: `OK/0`, `INVALID_INPUT/2`, `CONFLICT/3`, `PUBLICATION_UNCERTAIN/4`, `ERROR/1`. Missing input and parse failures use `INVALID_INPUT`. Preserve local commit information on contention/uncertainty; never retry publication automatically. Replace family-specific output at supplied anchors 305/320; their filename is missing.

3. **Diagnostics:** add proposed `capabilities`, `doctor`, and `scan` commands. Scan explicitly selected roots without writes or following external references. Detect ambiguous IDs, inconsistent mappings, cross-repository references and machine-local handoff artifacts. Reports contain finding kinds, counts and opaque labels—no credentials, paths, URLs or document excerpts.

4. **Integration:** consume merged beans-lacx and PR 28/beans-38a0 plus fixtures. Use canonical metadata for binary and UI status; derive command inventory from the parser. Update router/status integration, asset-generator anchor 47, `docs/cli.md` and `docs/server.md`; filenames and parser introspection support remain gaps.

Extend `tests/channel_journey.rs` and supplied fixtures for these gates, fresh-machine diagnostics, and unauthorized writes leaving writer state untouched. Verify binary/UI/inventory agreement. Run `make test`, `make build`, `make ci`, `make release-build`, `make distribution-test`; compile placeholder/full UI separately and restore generated assets. Exact UI-switch commands are missing.

Keep history; no migration, release/CI edits, flags or later-milestone features. Reuse beans-pz6d/yr7a/ral5/wrfe/eqzu; ownership mapping needs confirmation. Require owner review and separate independent review. Heavy tests use private aarch64 scratch, isolated hub, tiny live calls, no secrets; native proofs require x86_64.

This boundary centralizes failures but adds bootstrap parsing. Reject per-command serialization. Missing parser introspection would change inventory generation.
