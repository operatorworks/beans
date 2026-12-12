# Proposal: Pre-parse `Invocation` owns wire mode; the vault layer owns the scanner

**Central idea.** A small `Invocation` value is built before clap runs and threaded through the binary. It fixes the wire mode (`--json=v2` or an environment variable, sniffed from raw argv) and the project. That way even parse failures get a JSON v2 envelope. The scanner lives in the vault layer as a pure read-only library, not in the CLI. Both `doctor` and server status call it.

**Ownership**
- `src/cli/invocation.rs` (proposed) owns `WireMode {Text, JsonV2}` and the resolved project. Project selection delegates to `resolve()` (`src/vault/resolve.rs:92`) with flag > env > linked repo precedence.
- `src/vault/audit.rs` (proposed) owns `scan(hub) -> AuditReport`. It reads only and flags:
  - ambiguous IDs
  - unmapped projects, via `project_dirs` (`resolve.rs:85`)
  - cross-repo references
  - machine-local handoff files

  Paths are redacted to hub-relative form.
- `src/cli/envelope.rs` (proposed) owns stable codes: `ok`, `invalid_input`, `parse_error`, `conflict`, `uncertain_publication`. It also owns the stream rule (envelope on stdout, diagnostics on stderr) and the exit-code table.

**Change points**
- Normalize the mutation payload at line 305 and the uncertain branch at line 320 into one envelope. The file is unnamed in the packet; this is an evidence gap.
- Make channel collision emit the `conflict` code.
- Make retained local commits emit `uncertain_publication` with the `commit` field.
- `App::new` (`server/mod.rs:42`) takes `Invocation`'s project so server and CLI agree.
- The capability probe reports binary version, UI mode (placeholder or full, from the asset table at line 47) and the command inventory. It consumes the canonical release metadata from beans-38a0 and PR 28 and does not implement it.

**Implementation units (in dependency order)**
1. `Invocation` and project-precedence tests.
2. Envelope with a pre-parse error path.
3. Normalize the mutation families.
4. `audit::scan` with fixtures.
5. Probe and doctor.
6. Server consumption, after beans-lacx merges, including the refused-unauthorized-write fixture.

Map each unit to beans-pz6d, yr7a, ral5, wrfe and eqzu. The mapping between units and these beans is not in the packet.

**Verification**
- Run `make test` and `make ci` on the aarch64 host in scratch directories.
- Build the placeholder UI and the full UI separately, then restore the generated assets.
- Extend `tests/channel_journey.rs` for each envelope code, asserting stdout/stderr separation and exit codes.
- Run the scanner against `tests/fixtures/hub` and `broken-overlay` and confirm the hub's git state is unchanged.
- Run `make release-build` and `make distribution-test` for x86_64 native proofs.

**Owner review.** Auth-touching server wiring, the redaction rules and the envelope (a breaking API) need owner review.

**Why this fits.** The scanner can be reused by the server without CLI coupling. Wire mode exists before parsing, which closes the gap where early parse failures go only to stderr.

**Tradeoff.** Argv sniffing duplicates a sliver of clap's logic.

**Rejected alternative.** Making the scanner a CLI subcommand that owns its own output. That is simpler, but the server status could not reuse it.

**Uncertain fact.** I'm assuming clap allows a custom error hook that sees the raw args. If it does, I would drop the sniffing and use the hook instead.
