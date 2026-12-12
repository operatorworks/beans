> Improve this selected implementation design while preserving the user's outcome and constraints. Trace it as a coding agent would. Identify concrete corrections to ownership, interfaces, sequencing, compatibility, error/recovery, observability, or verification. Prefer a smaller coherent correction. Propose another architecture only if evidence shows this one cannot satisfy a hard constraint. Do not implement, use tools, delegate, invoke skills, or edit files. All evidence is in this packet; identify gaps instead of inventing facts.
>
> Map every explicit requirement to a plan location and acceptance criterion; flag missing coverage. Then return findings with priority (blocking/improvement), plan location, supporting source evidence or evidence gap, implementing-agent failure mode, and proposed correction. Omit style-only preferences. If no material findings exist, say `No material findings` after the coverage map.

For external dependencies, check ownership, demonstrated versus prospective reuse, usable pins, acceptance, and consistent blocking classification. Creating a request does not prove acceptance or availability.

Request: plan milestone 1 first, push the plan on a feature branch without a PR. Separate implementation run.
# Milestone 1 design brief

Ground revision b9d3c8c6a688c65332ba90b8445d40d9bde1b41b. Initial working tree clean, no untracked inputs. Design a safe, observable baseline for the Git-backed Markdown issue tracker. No active users, backward compatibility requirement, or feature flags. Keep JSON v2 explicitly selectable as a wire format. Keep history intact. Later milestones own durable operation IDs, claims, wake, rollouts and portable pickup.

Required gates: project selection matches CLI across flag, environment and linked repo. Canonical release metadata, embedded UI status and generated command inventory agree with the shipped binary. JSON v2 covers success, invalid/missing input including parse failure, conflict and uncertain publication, with stable codes, stream and exit behavior. A capability probe and setup diagnostics should work on a fresh machine. Scan existing Markdown read-only for ambiguous IDs, project mappings, cross-repository references and machine-local handoff artifacts. Keep credentials and private paths out of reports.

Separate owners deliver HTTP hardening (beans-lacx) and canonical release metadata (PR 28, beans-38a0). Consume their merged results and fixture evidence; do not implement either change. Release gate needs refused unauthorized writes leaving writer state untouched. No release or CI edits. Match existing beans-pz6d, yr7a, ral5, wrfe, eqzu rather than filing duplicates. Security, auth, secrets, migrations, breaking APIs and publishing need owner review. Separate implementation run and independent review. Heavy tests on aarch64 integration host in private scratch directories, tiny live calls, isolated hub, no secret output. Native proofs require x86_64.

Source anchors:
21:fn main() {
47:    let mut out = String::from("pub static ASSETS: &[(&str, &[u8])] = &[\n");
src/vault/resolve.rs:85:pub fn project_dirs(hub: &Path) -> Result<Option<Vec<Vec<u8>>>, Error> {
src/vault/resolve.rs:92:pub fn resolve(hub: &Path, opts: ResolveOptions<'_>) -> Result<Resolved, Error> {
src/server/mod.rs:42:    pub fn new(hub: Hub, project: String) -> Result<Arc<Self>, Error> {
src/server/mod.rs:61:    pub fn refresh(&self) -> Result<(), Error> {
src/server/mod.rs:69:pub fn router(app: Arc<App>) -> Router {
src/server/mod.rs:161:pub fn watcher(app: Arc<App>, stop: Arc<AtomicBool>) -> Result<std::thread::JoinHandle<()>, Error> {
src/server/mod.rs:193:pub fn run(hub: Hub, project: String, host: &str, port: &str) -> Result<(), Error> {
305:            let payload = json!({"id":operation.id(),"key":key,"commit":result.sha,"sha":result.sha,"pushed":result.pushed,"delivery":if result.pushed {Delivery::Published} else {Delivery::Local},"message":result.message});
320:                if delivery == Delivery::Uncertain {
Tests and documentation: tests/channel_journey.rs, tests/fixtures/hub, tests/fixtures/broken-overlay, docs/cli.md and docs/server.md. make ci, make test, make build, make release-build and make distribution-test. Compile placeholder and full UI separately. Restore generated UI assets. Evidence from earlier study: channel collision has a rejected envelope, early parse failures only stderr, contention may retain local commit, optional fields and JSON successes vary by mutation family. The study used local Git transport.
# Milestone 1 — Safe, observable baseline

Status: In refinement. This branch contains planning documents only.

A fresh install can describe its binary before opening a hub. With a hub, an operator can verify selected project, diagnose setup and inspect ambiguous records without changing history. Automation can tell a rejected input from a locally committed mutation whose remote outcome is unknown.

## Application context

```json
{
  "application_context": {
    "has_active_users": false,
    "backward_compatibility_required": false,
    "feature_flags": "not-applicable",
    "confirmation_digest": "425f63e17d53747604474c0376218a8193ddb5510df8b3c4370af9f05376cafa",
    "confirmed_at": "2026-12-12T17:32:00-05:00"
  }
}
```

## Work packages

1. [Binary and project](01-binary-and-project.md) binds CLI, health and inventory to the compiled assets, parser and existing resolver.
2. [JSON results](02-json-results.md) carries execution facts to one versioned renderer, including parse failures.
3. [Setup and inventory](03-setup-and-inventory.md) checks a fresh machine and reports existing Markdown issues offline.
4. [Execution handoff](04-execution-handoff.md) verifies real binaries and consumes the separately owned hardening and distribution changes.

This change spans native CLI, HTTP health, build metadata, docs and fixtures. The current server dispatch passes only the explicit project. Channel delivery already distinguishes uncertain outcomes, while ordinary Clap errors exit before command dispatch. The [decision record](research/decision.md) explains the chosen boundaries. Release qualification depends on merged evidence for beans-lacx and PR 28. Verify those pins again before integration. No migration, feature flag or release operation is required.
# Binary identity and project selection

Build a proposed `bn capabilities` entry point from the running binary. Dispatch it before update checks, configuration lookup and hub validation in src/lib.rs and src/cli/commands.rs. Report BN_VERSION, supported output contracts, embedded UI kind and sorted canonical user-invocable command paths. Reuse the built Clap tree behind src/cli/manual.rs. Generate the command table in docs/cli.md from the same walk and verify a byte-for-byte regeneration. Exercise nested channel verbs and root commands with operands.

Have build.rs identify the committed placeholder by its bytes and verify the full build contains its referenced entry assets. Report placeholder, full or incomplete from the embedded bytes. Expose the same build facts in version details and health. Compare against the actual HTTP root and fetch a referenced asset from the full build. Use the canonical distribution identity merged by the PR 28 owner. Never infer it from the local checkout's origin.

At the serve dispatch before server::run, use vault::resolve with read semantics and the same flag, environment and Git context as CLI status. Pass the result into App construction. Preserve the hub-wide view outside a linked project. Report ambiguous or invalid explicit projects consistently and start no writer on failure. Compare health and CLI result from two linked repos with conflicting flag/environment inputs, a missing explicit project, an unlinked cwd and an absent hub.
# JSON v2 for automation

Add a proposed global selector `--json-v2`. Document one envelope on stdout and the exit code for every advertised command. Treat this as a format choice. Detect the selector in OS arguments before Clap errors, respecting option values, subcommand arguments and the end-of-options delimiter. Test a literal selector used as issue text, unknown verbs and help/version. Keep long-running streams and binary/raw output out of the advertised v2 command set unless their framing is specified. Reject unsupported combinations before any write.

Use one proposed result type with schema version, resource kind and ID, command data, publication state, optional full commit OID and optional typed error. Keep the channel deduplication key separate from the resource ID. Do not allocate durable operation IDs in this milestone. Emit exit 0 for requested success, 2 for usage and 1 for domain or publication failure. Stable codes distinguish validation, missing resource, semantic conflict and publication uncertainty. Supply structured recovery with safe public arguments. Never copy raw Git stderr, remote URLs or absolute host paths.

Carry effect facts out of the operation and Git boundaries before rendering. Failed validation is not_attempted. A confirmed local commit is local when no push was requested. A lost push response is unknown even when a local commit exists. Only positive evidence permits published. Leave an unavailable commit null. Do not infer effect state from error text, retry automatically, or claim a remote rejection erased local history.

Inventory mutation leaves in the generated tree and map each to an adapter and subprocess fixture. Include issue create, channel send/ack, stale plan revision, archive previews and parse-time missing inputs. Reuse the historical mutation census for fixture selection. Assert exactly one JSON value, stream, exit, typed code and actual local/remote refs independently. Use a disposable transport shim that forwards a push then loses its reply, and a control that loses the reply before delivery. Both must report uncertainty. Confirm remaining legacy output journeys pass.

Define the grammar as `bn --json-v2 COMMAND ...` with the selector first. This gives parse-time failures an unambiguous mode without a second parser. Reject a misplaced selector through Clap. Normalize at src/lib.rs::run. Extend src/gitops/hub.rs::MutationResult and typed failure reporting only where evidence is currently lost. Keep the operation journal and retry algorithm intact. Include same-key no-op, local-only plan initialization and sync-disabled cases. A no-op with no new commit must never fabricate an OID.
# Read-only setup and Markdown inventory

Add a proposed `bn doctor` path independent of normal fetch, update notice, lock acquisition, index writes and auto-registration. Return structured checks for hub presence, linked project, actor configuration presence, local Git availability, embedded UI and supported result contracts. A fresh HOME with no hub still yields a report and actionable setup steps. Show safe status categories and document IDs. Exclude credentials, raw remotes, home paths and Markdown snippets.

Add an explicit offline scan mode. Use vault file discovery and nofollow readers. Collect ID occurrences before any map collapses duplicate keys. Distinguish missing, ambiguous and unresolved targets. Compare configured project mappings, classify cross-repository references and report machine-local handoff references syntactically. Never follow an artifact outside the hub or dereference a remote link. Point operators to source record and field using stable relative identifiers. Keep unresolvable cases visible, including malformed records and read failures. No persistent cache, migrations or repair command.

Build a fixture with duplicate IDs, two conflicting mappings, an external reference and a local-only handoff, plus valid controls and an unreadable/symlink entry. Assert stable findings and sanitized output. Snapshot refs, tracked and untracked bytes and local state before and after repeated scans. Run without network or writable hub. Empty hubs and a missing hub have distinct reports.

Use a proposed src/vault/audit.rs for collection and an adapter in src/cli for presentation. Keep scans explicit so status and health latency stay independent of hub size. Link setup checks from prime and correct its claims about no-op sends, local-only plan initialization and epics with children. Active rules await the rollout milestone.
# Integration and handoff

Start a separate implementation session from the reviewed plan commit, refresh main and recheck active PRs and the linked beans. Use review-gauntlet with exactly Opus, Sol and Grok. Work through 01 first, then 02 and 03. Integrate the other owner's changes only after recording the merged revisions and upstream test names. A pending dependency blocks its integration gate. An unavailable gauntlet seat blocks merge.

Use an isolated worktree and disposable HOME, BEANS_HUB and bare origin under the Spark session directory. Capture exit codes and sanitized JSON. Build the placeholder with make build, copy that binary aside, then make release-build. Run make test, make distribution-test and make ci on Spark. Restore the tracked placeholder and remove only generated assets from this worktree. Use existing native x86_64 CI for proof.

Run both compiled binaries on loopback against the scratch hub. Compare capabilities, version, CLI status, health, and the served root against the expected project and build kind. Verify the full UI loads in a browser. Run the upstream unauthorized-write fixture and compare writer invocation count, hub bytes and local/remote HEAD before and after. Run small successful and failed v2 CLI operations against the isolated origin and inspect from a fresh clone. Check one read-only canonical release metadata response against the merged distribution contract without printing headers or credentials. Record commands, revisions and observations. A fixture pass alone does not establish the live result.

The implementation PR must link evidence for every gate and identify security, authentication, migration, breaking API, CI workflow or publication decisions for owner review. Leave release and merge to the owner. Reverting the implementation commit removes the new output and diagnostics without rewriting any hub data. Durable publication, ownership, inboxes, rollouts and handoff pickup belong to subsequent milestones.
Limit review to 450 words. Group related findings.
