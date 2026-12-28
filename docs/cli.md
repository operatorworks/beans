# CLI reference

`bn` implements issues, prompts, requests, plans, docs, memories and handoffs in one Rust executable. System Git transports hub changes; no additional product process implements commands. Existing document IDs, unknown frontmatter, authored body bytes and configuration remain usable without conversion. [format.md](format.md) defines the stored format; [server.md](server.md) describes HTTP and rendering.

## Commands and flags

The inventory below includes every public command, container and generated help entry. Container commands require a subcommand. Use `bn COMMAND --help`, `bn help COMMAND`, or nested `bn help plan put` for argument descriptions; the help helper accepts command names, rather than its own `--help` flag. `bn` with no arguments prints help successfully. `bn man` generates a roff manual from the actual command tree: `bn man | man -l -`.

Global flags accepted by commands are `--actor`, `--hub`, `--project`, `--branch`, `--json`, `--no-fetch`, and `--no-sync`. `-h`/`--help` is available on commands; `-v`/`--version` belongs to the root. Boolean flags with an optional value in the table accept a bare flag, `=true`, or `=false`. Switches such as `bn channel list --unread` take no value. Flags without defaults select no change or filter unless their help says otherwise. Repeated `--label`, `--blocked-by`, `--issue`, and `--tag` values are accepted where listed.

`--no-sync` makes hub mutations save and commit locally without fetching or pushing. Those changes remain unavailable to agents and machines using other hub clones until a sync publishes them. Every command executed with `--no-sync` emits a warning on stderr that discourages it except for intentionally local work. The warning also appears with `--json` and `--silent`, without changing stdout. Omitting the flag or passing `--no-sync=false` emits no such warning. Explicit `bn sync` still fetches and pushes even with `--no-sync`. `bn init` still clones the remote and may push an initial hub commit. Both commands warn that the flag is ignored.

`BEANS_HOME`, `BEANS_HUB`, `BEANS_PROJECT`, `BN_ACTOR` and `BN_CONFIG` select paths, project, actor and workflow configuration. Workflow keys merge with precedence `BN_CONFIG` > project `beans.toml` > hub `beans.toml` > defaults. Review, validation and merge hold statuses neither become ready nor satisfy blockers. See [beans.toml.example](beans.toml.example).

Run `bn capabilities` to list commands and output contracts. Both `bn capabilities` and `bn version --json` report the embedded UI as `placeholder`, `full`, or `incomplete` and work before hub setup. The build identifies the placeholder by its bytes. A full UI has a script entry and nonempty local files for the assets referenced directly by the HTML. Explicit help (for example, `bn --help` or `bn capabilities --help`) also skips the startup update check. Bare `bn`, root `--version`, and argument errors retain the usual update check. A clean checkout with `make build` embeds the placeholder. Use `make release-build` to compile and embed the browser UI. Regenerate the following table with `cargo run --locked --example command_table`.

Use `bn project apply --request-file -` to read the request from stdin. Use `bn prompt inbox --limit 0` to return every matching prompt.

<!-- command-table -->
| Command | Arguments | Local flags |
| --- | --- | --- |
| `bn` | `[COMMAND]` | `-v`, `--version` |
| `bn archive` |  | `--all-projects[=<all-projects>]` (default `false`), `--dry-run[=<dry-run>]` (default `false`), `--older-than <older-than>` (default `30d`) |
| `bn blocked` |  | `--all-projects[=<all-projects>]` (default `false`) |
| `bn cache` | `<COMMAND>` |  |
| `bn cache clear` |  |  |
| `bn cache help` | `[COMMAND]...` |  |
| `bn capabilities` |  |  |
| `bn channel` | `<COMMAND>` |  |
| `bn channel ack` | `<id>` | `--message <message>` (required) |
| `bn channel create` | `<name>` | `--issue <issue>`, `--participant <participant>` |
| `bn channel help` | `[COMMAND]...` |  |
| `bn channel join` | `<id>` | `--participant <participant>` |
| `bn channel list` |  | `--unread` (default `false`) |
| `bn channel read` | `<id>` | `--cursor <cursor>`, `--cursor-file <cursor-file>`, `--unread` (default `false`) |
| `bn channel send` | `<id>` | `--file <file>`, `--key <key>` (required), `--reference <reference>`, `--reply-to <reply-to>`, `--session <session>`, `--to <to>`, `-d`, `--description <description>` |
| `bn channel wait` | `<id>` | `--cursor <cursor>`, `--cursor-file <cursor-file>`, `--interval <interval>` (default `2`), `--timeout <timeout>` (default `30`) |
| `bn children` | `<id>` |  |
| `bn close` | `<id>...` | `--force[=<force>]` (default `false`), `--suggest-next[=<suggest-next>]` (default `false`), `-r`, `--reason <reason>` |
| `bn create` | `<title>` | `--assignee <assignee>`, `--blocked-by <blocked-by>`, `--parent <parent>`, `--silent[=<silent>]` (default `false`), `--url <url>`, `-d`, `--description <description>`, `-l`, `--label <label>`, `-p`, `--priority <priority>` (default `2`), `-t`, `--type <type>` (default `task`) |
| `bn delete` | `<id>` | `--force[=<force>]` (default `false`) |
| `bn dep` | `<COMMAND>` |  |
| `bn dep add` | `<child>`, `<parent>` | `-t`, `--type <type>` (default `blocks`) |
| `bn dep cycles` |  |  |
| `bn dep help` | `[COMMAND]...` |  |
| `bn dep remove` | `<child>`, `<parent>` | `-t`, `--type <type>` (default `blocks`) |
| `bn dep tree` | `[id]` | `--all-projects[=<all-projects>]` (default `false`) |
| `bn doc` | `<COMMAND>` |  |
| `bn doc backlinks` | `<path>` |  |
| `bn doc help` | `[COMMAND]...` |  |
| `bn doc list` | `[dir]` | `--global[=<global>]` (default `false`) |
| `bn doc new` | `<path>` | `--global[=<global>]` (default `false`) |
| `bn doctor` |  | `--all-projects[=<all-projects>]` (default `false`) |
| `bn forget` | `<key>` | `--global[=<global>]` (default `false`) |
| `bn handoff` | `<COMMAND>` |  |
| `bn handoff archive` | `[id]...` | `--all-projects[=<all-projects>]` (default `false`), `--dry-run[=<dry-run>]` (default `false`), `--older-than <older-than>` |
| `bn handoff attach` | `<id>`, `<issue-id>` |  |
| `bn handoff create` | `[title]` | `--file <file>`, `--issue <issue>`, `--silent[=<silent>]` (default `false`) |
| `bn handoff detach` | `<id>` |  |
| `bn handoff help` | `[COMMAND]...` |  |
| `bn handoff list` |  | `--all-projects[=<all-projects>]` (default `false`), `--archived[=<archived>]` (default `false`), `--issue <issue>`, `--limit <limit>` (default `50`), `--older-than <older-than>`, `--sort <sort>` (default `created`) |
| `bn handoff restore` | `<id>...` |  |
| `bn handoff show` | `<id>` | `--raw[=<raw>]` (default `false`) |
| `bn help` | `[COMMAND]...` |  |
| `bn import` | `<COMMAND>` |  |
| `bn import bd` | `<export.jsonl>` | `--dry-run[=<dry-run>]` (default `false`), `--force[=<force>]` (default `false`) |
| `bn import help` | `[COMMAND]...` |  |
| `bn init` | `<remote>` |  |
| `bn list` |  | `--all-projects[=<all-projects>]` (default `false`), `--archived[=<archived>]` (default `false`), `--assignee <assignee>`, `--closed[=<closed>]` (default `false`), `--label <label>`, `--sort <sort>` (default `created`), `--status <status>`, `--type <type>`, `-n`, `--limit <limit>` (default `50`) |
| `bn man` |  |  |
| `bn memories` | `[keyword]...` | `--all[=<all>]` (default `false`), `--tag <tag>`, `--type <type>`, `-n`, `--limit <limit>` (default `0`) |
| `bn note` | `<id>`, `<text>...` |  |
| `bn parents` | `<id>` |  |
| `bn plan` | `<COMMAND>` |  |
| `bn plan get` | `<id>` | `--output <output>` |
| `bn plan help` | `[COMMAND]...` |  |
| `bn plan init` | `<title>` | `--output <output>` |
| `bn plan link` | `<plan-id>`, `<node-id>`, `<issue-id>` | `--force[=<force>]` (default `false`) |
| `bn plan list` |  | `--status <status>` |
| `bn plan put` | `<directory>` |  |
| `bn plan show` | `<id>` |  |
| `bn plan status` | `<plan-id>` |  |
| `bn plan unlink` | `<plan-id>`, `<node-id>`, `<issue-id>` |  |
| `bn plan validate` | `<directory>` |  |
| `bn prime` |  |  |
| `bn project` | `<COMMAND>` |  |
| `bn project apply` |  | `--request-file <request-file>` (required) |
| `bn project catalog` |  |  |
| `bn project create` | `<name>` | `--link[=<link>]` (default `false`) |
| `bn project help` | `[COMMAND]...` |  |
| `bn project inspect` | `<project-id>` |  |
| `bn project link` | `<name>` |  |
| `bn project list` |  |  |
| `bn project show` | `<name>` |  |
| `bn prompt` | `<COMMAND>` |  |
| `bn prompt create` | `<title>` | `--body-file <body-file>`, `--from <from>`, `--issue <issue>`, `--stdin[=<stdin>]` (default `false`), `--to <to>` (required), `-d`, `--description <description>`, `-l`, `--label <label>`, `-p`, `--priority <priority>` (default `2`) |
| `bn prompt help` | `[COMMAND]...` |  |
| `bn prompt inbox` |  | `--all-projects[=<all-projects>]` (default `false`), `--claimed[=<claimed>]` (default `false`), `--limit <limit>` (default `50`), `--terminal[=<terminal>]` (default `false`), `--to <to>` |
| `bn prompt link` | `<id>`, `<issue-id>` |  |
| `bn prompt list` |  | `--all-projects[=<all-projects>]` (default `false`), `--claimed-by <claimed-by>`, `--from <from>`, `--label <label>`, `--query <query>`, `--status <status>`, `--terminal[=<terminal>]` (default `false`), `--to <to>`, `-p`, `--priority <priority>` |
| `bn prompt show` | `<id>` |  |
| `bn prompt unlink` | `<id>` |  |
| `bn prompt update` | `<id>` | `--body-file <body-file>`, `--claim[=<claim>]` (default `false`), `--force[=<force>]` (default `false`), `--label <label>`, `--note <note>`, `--priority <priority>`, `--status <status>`, `--stdin[=<stdin>]` (default `false`), `--title <title>`, `--to <to>`, `--unlabel <unlabel>`, `-d`, `--description <description>` |
| `bn ready` |  | `--all-projects[=<all-projects>]` (default `false`), `-n`, `--limit <limit>` (default `0`) |
| `bn remember` | `<text>...` | `--global[=<global>]` (default `false`), `--key <key>`, `--tag <tag>`, `--type <type>` |
| `bn reopen` | `<id>` |  |
| `bn request` | `<COMMAND>` |  |
| `bn request create` | `<title>` | `--body-file <body-file>`, `--issue <issue>`, `--requested-by <requested-by>`, `--silent[=<silent>]` (default `false`), `--stdin[=<stdin>]` (default `false`), `-d`, `--description <description>`, `-l`, `--label <label>`, `-p`, `--priority <priority>` (default `2`) |
| `bn request help` | `[COMMAND]...` |  |
| `bn request link` | `<id>`, `<issue-id>...` |  |
| `bn request list` |  | `--all-projects[=<all-projects>]` (default `false`), `--label <label>`, `--query <query>`, `--status <status>`, `--terminal[=<terminal>]` (default `false`), `-p`, `--priority <priority>` |
| `bn request show` | `<id>` |  |
| `bn request unlink` | `<id>`, `<issue-id>...` |  |
| `bn request update` | `<id>` | `--body-file <body-file>`, `--force[=<force>]` (default `false`), `--label <label>`, `--priority <priority>`, `--requested-by <requested-by>`, `--status <status>`, `--stdin[=<stdin>]` (default `false`), `--title <title>`, `--unlabel <unlabel>`, `-d`, `--description <description>` |
| `bn search` | `<query>...` | `--all-projects[=<all-projects>]` (default `false`), `--include-archived-handoffs[=<include-archived-handoffs>]` (default `false`), `--kind <kind>` |
| `bn serve` |  | `--host <host>` (default `127.0.0.1`), `--launch-url-file <PATH>`, `--port <port>` (default `3000`) |
| `bn show` | `<id>` | `--include-archived-handoffs[=<include-archived-handoffs>]` (default `false`), `--raw[=<raw>]` (default `false`) |
| `bn status` |  |  |
| `bn sync` |  |  |
| `bn update` | `<id>` | `--assignee <assignee>`, `--claim[=<claim>]` (default `false`), `--description <description>`, `--force[=<force>]` (default `false`), `--label <label>`, `--note <note>`, `--parent <parent>`, `--priority <priority>`, `--status <status>`, `--title <title>`, `--type <type>`, `--unlabel <unlabel>` |
| `bn upgrade` |  | `--check[=<check>]` (default `false`), `--force[=<force>]` (default `false`), `--version <tag>` |
| `bn version` |  |  |
<!-- end-command-table -->

## Output and mutation semantics

`create`, `request create`, `prompt create`, and `handoff create` print only the stable ID in plain
mode; `--silent`, where offered, retains that guarantee. JSON mutation results expose `id`, `key`
(where useful), `commit`/`sha`, `pushed`, `message`, and `receipt`. `init --json` reports the
hub, remote, branch, and config path. `sync --json` returns `{"synced":true,"status":{...}}`, with `ahead` and `behind` inside `status`. `status` reports hub Git state and read-only project resolution: an explicit `--project` takes precedence over `BEANS_PROJECT` and repository detection. Successful resolution includes `project`, `project_dir` and `resolution`; unresolved selection is reported in `resolution` without creating a project. Issue detail adds `description`, `body`, `log`, `path`, `project`, and
`backlinks` to metadata. Request, prompt, memory, and handoff detail includes
body and path; requests and prompts include log and issue links. Links retain `raw`/`target`/`display`/`heading`
semantic fields, and CLI timestamps are objects with `seconds`, `nanoseconds`, and `offset_seconds`. Plan
JSON exposes its graph, summaries, sections and lifecycle. CLI dependency nodes/edges and search hits use PascalCase field spellings, such as `ID`, `Title`, `From` and `To`. Treat these semantic fields as the interface; presentation whitespace is not a byte-stability contract. HTTP timestamp fields use RFC3339 strings instead, as described in [server.md](server.md).

Plain issue/request/prompt/handoff `show` emits the stored markdown (`--raw` is accepted where listed).
Lists use compact ID/title lines; graph/search/doctor/project/plan-validation/status
reports are structured JSON in either presentation mode. `man` emits a complete
roff manual to stdout, generated from the actual command tree: `bn man | man -l -`.
Root help, version, prime, man and upgrade need no initialized hub. Root invocation succeeds
and prints help. Runtime failures exit 1; Clap argument failures exit 2. A separate not-found exit 3 is retired: runtime failures, including missing records, use exit 1 and a diagnostic. Automation should distinguish argument errors (2) from runtime errors (1), and inspect JSON semantic fields rather than old plain-text layouts.

`close` requires `--reason` or `--force`; multiple IDs are separate commits and an
error leaves already completed IDs intact. `--suggest-next` prints newly available
work after closure; JSON includes a `next_ready` array in that result. Multi-ID
mutations emit consecutive JSON objects, one per operation. Pretty printing can span multiple lines; consume a JSON stream rather than assuming one object per physical line. Leaving terminal status through update requires `--force`;
`reopen` restores archived issues to `issues/`, and repeated closes/reopens and
unchanged updates preserve document bytes and logs; a new operation ID still commits a receipt. Update flags, including `--note`, form one operation
and commit. `dep --type parent-child` sets/removes the parent; `blocks` sets/removes
blockers. `parent` is an additional accepted synonym. Dependency and parent cycles
are rejected, and tree traversal remains bounded even over existing cycles.
`delete` refuses referenced issues unless forced. Forced deletion removes other
issues' structural parent/blocker links, retaining authored body links and other
record references for diagnostics, preserving references outside structural relationship ownership.

Request bodies select exactly one of `--description`, `--body-file` (including
`-`), or `--stdin`; no body selects the project/hub request template. An explicit
empty body suppresses that template. Request updates enforce the fixed lifecycle
unless forced. Issue links validate the entire requested batch before writing.

Prompt bodies likewise select exactly one of `--description`, `--body-file`
(including `-`), or `--stdin`; no source loads the project, hub, or built-in
prompt template, while an explicit empty source suppresses it. `list` and
`inbox` sort by priority, creation time, then ID and exclude `completed`,
`declined`, and `cancelled` unless `--terminal` is set or `--status` explicitly
selects one. Inbox defaults `--to` to the resolved actor and never treats a
missing actor as an unfiltered inbox. `--claimed` also includes prompts claimed
by that selected actor. General list and the web UI do not default a recipient.

`--claim` uses the frozen invocation actor, atomically records it in
`claimed_by`, and advances `open` to `in_progress`; a retry by that same actor
is a no-op, while a different claimant fails without a write. Claim does not
rewrite `to`. A forced lifecycle correction cannot bypass field or claimant
invariants. Beans does not authenticate identities: sender, recipient, and
claimant are case-sensitive coordination metadata, not authorization.
Prompt issue links are prompt-owned and nonstructural, so they do not affect
dependencies, readiness, or plan execution.

Prompt statuses are exactly `open`, `in_progress`, `completed`, `declined`, and
`cancelled`. Ordinary transitions are `open` to `in_progress`, `declined`, or
`cancelled`, and `in_progress` to `completed`, `declined`, or `cancelled`;
`--force` is the explicit correction escape hatch. `--to` cannot be combined
with claim or status. Reassignment is ordinarily limited to an open, unclaimed
prompt; forced reassignment resets it to open and clears the claimant. Blank
resolved actors fail with guidance to set global `--actor` or `BN_ACTOR`, except
that inbox can use an explicit nonblank `--to`.

Plain prompt list/inbox output is compact ID/title lines. Prompt JSON
list/inbox objects contain exactly `id`, `aliases`, `title`, `status`,
`priority`, `labels`, `from`, `to`, `claimed_by`, `issue`, `created`, `updated`,
`path`, and `project`; detail adds `body` and `log`. Missing `claimed_by` and
`issue` are `null`, and a linked issue is `{"raw":"[[id]]","target":"id"}`.
Prompt writes return the mutation envelope `id`, `key`, `sha`,
`commit`, `pushed`, `message`, and `receipt`, with `key == id` and `commit == sha`. A
semantic no-op commits its receipt without appending a log entry. Mutation-boundary
failures exit 1 and include an error receipt with `--json`; Clap errors exit 2.

Handoff `--file -` reads stdin and preserves every final newline. Handoff IDs and
`--older-than` are alternative archive selectors, and `--all-projects` requires
an age selector. Active continuation discovery excludes archived notes by default.
Archive batches validate every explicit ID before writes, and age selection is
recomputed from the locked snapshot on every transaction retry. Handoff archive
uses one commit for the selected batch; JSON dry runs return `dry_run`, `count`,
and `ids`, including an empty array when nothing qualifies.
Docs use project/hub `templates/doc.md` when present and refuse overwrite. Doc
listing includes global docs with the selected project's docs; without a project,
it lists all docs. `--global` selects only global docs. Project linking appends
only the remote value and preserves authored TOML comments, keys, and tables.
Managed GitHub projects use the [retryable project contract](github-projects.md)
for display name, stable repository membership, and archive mutations.

Plan init/get require a new `--output` directory. Put captures a validated complete
bundle before Git effects, checks optimistic `updated` revisions and immutable
slug/created fields, and advances revisions for changed replacements. Stale puts
require `bn plan get` and a merge of local changes; completed plans are immutable.
Put refreshes the local revision only if the captured source still matches. Bundle
capture/get preserves authored manifest bytes and section bytes. Plan link/unlink
rereads the current graph, preserves unrelated manifest comments and body, requires
a matching expected issue for unlink, and changes references idempotently. Only
captured/validated bundle files may be replaced or removed; no directory-wide
cleanup or guessed ownership is used. Unexpected authored bundle files cause a
validation error and remain untouched.

`import bd` parses JSONL natively, retaining source issue IDs, mapping issue and
memory records, bodies, actors, closed archives and supported dependencies. It
reports malformed rows, unmapped edge types and unresolved targets. Validation,
containment and overwrite checks complete before writes. `--dry-run` writes
nothing; `--force` permits replacing selected records while preserving unrelated
metadata through the native codecs. Retrying an identical import produces no new
commit. `doctor` reports malformed/duplicate/unresolved documents and cycles and
fails when problems are found; `dep cycles` fails when cycles are found.


## Self-upgrade

`bn upgrade` replaces the running binary with the latest GitHub release for its
platform (`linux` or `macos`, `x86_64` or `aarch64`). It is unrelated to
`bn update <id>`, which edits an issue. It needs `curl` on PATH and no hub, no
`~/.beans` and no Git. It fetches `bn-manifest.json`, downloads the binary into
a temporary file beside the executable, verifies its SHA-256, runs its
`--version`, and only then renames it over the executable. Any failure exits 1,
leaves the binary byte-identical and removes the temporary file. A run killed
by a signal can leave a `.bn-upgrade-*` file beside the binary; a later
`bn upgrade` removes it once it is an hour old. `curl` runs without
`~/.curlrc`; proxy environment variables still apply. A symlinked
install has its target replaced, not the link. A running `bn serve` keeps the
old version until restarted.

| Flag | Effect |
| --- | --- |
| `--check` | Report only: fetch the manifest, install nothing; exit 0 whether or not an update exists |
| `--force` | Install even when the release is not newer, and override the managed-install refusal |
| `--version <tag>` | Install exactly `vX.Y.Z`, without comparing versions; official rollback uses a known-good v0.5.1+ tag |

Without `--force` or `--version`, a release build `vA.B.C` and a development
build `vA.B.C-N-g<sha>` upgrade only when the latest release is greater than
`A.B.C`. A build with no release version (`dev`, a bare commit) cannot be
compared: `upgrade` fails and names `bn upgrade --force`, and `--check` reports
`update_available: true`. Binaries under `$CARGO_HOME/bin`, `$HOME/.cargo/bin`
or a Cargo `target/{debug,release}` build tree, including
`target/<target>/{debug,release}`, are refused unless forced; use `make install`
for those. Custom install roots outside these recognized paths
are not protected by this heuristic.

Plain output is one line per event, such as `bn v0.5.1 is up to date`,
`upgrading bn v0.5.1 -> v0.5.2` and `installed bn v0.5.2 at <path>`. `--json`
prints one object with `current`, `latest`, `target`, `path`,
`update_available` and `upgraded`; with `--version`, `latest` is the pinned tag. Other global flags are accepted and ignored.

`BN_RELEASE_BASE_URL` replaces the default
`https://github.com/operatorworks/beans/releases` for both `bn upgrade` and the
installer. An empty or unset override selects that default. It must start with
`https://` or `file://`, and every asset URL in a manifest must equal `<base>/download/<tag>/bn-<target>` exactly. See
[release.md](release.md) for the manifest and the installer.

Official GitHub installation requires v0.5.1+ release manifests. See the
[installation instructions](../README.md#install) for release, mirror and source paths.

## Shell and browser integration

The shell-completion command family (`completion bash`, `zsh`, `fish`, `powershell`) is retired. `bn` does not generate or install shell-specific completion scripts. Its supported discovery interfaces are generated help and `bn man`; configure aliases or completion in your shell separately when needed.

Run `bn serve` in a terminal and open the private launch URL. For headless use, run `bn serve --port 0 --launch-url-file "$private_dir/launch"` in a caller-owned private directory. Restarting requires a fresh launch URL. See the [HTTP authentication examples](server.md).

## Transaction and byte ownership

Writes and deletes use descriptor-relative no-follow containment and the shared locked Git/journal boundary. Hand edits are committed separately before the requested mutation. Each invocation freezes its actor, timestamp, source repository/branch/code SHA and Bn-Run nonce and has at most three push attempts. A replay re-reads the latest document and recalculates eligibility and status transitions. A surviving owned commit retains its original log; a dropped operation can be replayed without duplicating the note. Only a proven single invocation-owned commit can be discarded for replay; unowned commits and authored bytes remain protected. Transport/authentication/hook failures do not authorize history deletion.

For prompts, this means a concurrent claim re-reads the current claimant under
the mutation boundary: a different actor cannot silently replace ownership,
and replay cannot duplicate claim or evidence log entries.

Failure preserves necessary local commits and recovery evidence for `bn sync` and diagnosis. There is no blanket hub reset or recursive hub deletion. `cache clear` takes the shared lock and removes only `last-fetch` and `last-fetch-attempt` while retaining `hub.lock` and `op-journal.json`; recovery evidence is not derived cache. Read commands use snapshot indexing without plan/tree recovery or temporary-file cleanup. Malformed physical frontmatter encoding is rejected before edits; arbitrary body bytes and unrelated frontmatter intervals remain lossless. See [verification.md](verification.md) for the proof, property, model and production-test boundaries.

See [Git write coordination](git-coordination.md) for clone-scoped state, bounded
lock waits and Git execution, user policy, legacy journal recovery and stderr timings.

## Channel conversations

`bn channel create`, `list`, `join`, `send`, `read`, `ack`, and `wait` provide stable project conversations. Every send requires an idempotency `--key`. Reads never acknowledge. `read` returns a channel-bound exact-ID cursor, which `read --cursor` and `wait --cursor` accept as JSON. `wait` refreshes remote state without publishing and reports message arrivals, timeout, or synchronization failure. See [Agent channels](channels.md) for command examples, JSON outcomes, membership, and delivery guarantees.

## Durable operation identities and receipts

Every shared hub mutation accepts global `--operation-id ID` (1–128 ASCII
letters, digits, underscores or hyphens); omission generates a random ID. Use a
fresh ID for each intended mutation. Persist it before invoking `bn`, and reuse
that ID with identical typed arguments and actor when recovering. Equal titles
are not idempotency keys. Multi-target close requires separate calls when an
explicit operation ID is supplied. `project apply` uses its request's
`operation_id`; a global ID must match it.

Successful JSON mutation envelopes include `receipt`. Runtime errors inside the
mutation boundary exit 1 and emit an error object with `receipt` on stdout in
JSON mode. Human output prints the receipt on stderr and keeps stable IDs on
stdout. Parse the JSON object even on exit 1. Argument/resolution errors before
the mutation boundary may have only a text diagnostic.

Receipt fields are `operation_id`, SHA-256 `intent_digest`, `local_commit`
(nullable until a completed effect is committed), `remote` (`origin`),
`remote_ref` (the exact destination branch), `publication`, `retryable`,
`recovery` (an argv array, not a shell command), `recovery_instructions`, and the
saved operation `result`. Publication is `published` after confirmed push,
`local_only` for `--no-sync`, `unknown` for possible effects/publication without
confirmation, `not_applied` for pre-Apply failures, or `rejected` for conflicting
ID reuse. `retryable` means repeating this ID and original intent is safe; it
does not promise a network retry will succeed. A mismatched intent is rejected
before Apply and requires the original intent or a new ID for a new mutation.

Before Apply, an fsynced clone-local reservation stores the ID and digest outside
the worktree. `.bn-operations/ID.json` is committed with the authored result,
allowing fetched clones to recover the original generated identity. Each returned
receipt is also fsynced in the clone's state directory as `receipt-ID.json`;
this is the last observation, not a live remote-ref query. `cache clear` retains
both reservations and receipts. These records must not be manually deleted or
edited to retry an operation. Retention is indefinite.

A retry returns the saved result without applying it again and can publish its
retained local commit. Follow recovery argv for unpublished committed effects,
then repeat the same ID and original intent to obtain a refreshed receipt.
For an interrupted partial Apply without a completed record, automatic retry is
blocked: stop writers, inspect authored files and `op-journal.json`, and reconcile
the operation. `bn sync` preserves partial files but cannot prove the intended
operation completed. Never blindly substitute a new ID. The three-push retry
budget remains bounded, with random backoff between contention retries.

Semantic no-ops leave document bytes and audit logs unchanged but commit their
operation result. Their JSON `sha`/`commit` therefore identifies that receipt
commit. Reusing the same ID makes no additional commit. Plan publication with an explicit operation ID leaves the input bundle unchanged
so a retry reads identical bytes. Without an explicit ID, publication refreshes
the local revision; retain the original input bytes to retry its generated ID.

Recovery also retains an explicit incomplete operation record when `bn sync`
commits a partial Apply. That identity blocks automatic reapplication in every
clone; `synced: true` means the history was published, not that an incomplete
mutation finished. Completed records are written only after all explicitly
owned paths are staged (including destinations matched by Git ignore rules).
Initial and recovery rebases refuse to publish a distinct authored effect that
Git folded into another writer's identical patch: the pre-rebase local history
is restored, the error describes the folded operation, and writers must stop
for manual event reconciliation. Conflicts requiring manual reconciliation have
`retryable: false`.

A same-ID offline result can adopt the authoritative remote result when the
only local commit is proven to be that equivalent operation. Unrelated local
history is preserved and requires manual reconciliation. Caller retries always
receive fresh invocation ownership and never reapply a completed saved result
merely because publication raced again.

`recovery_env` maps environment-variable names to arrays of raw byte values.
For a hub path that cannot be represented in UTF-8, recovery argv omits `--hub`
and supplies its exact bytes through `recovery_env.BEANS_HUB`. Apply those bytes
to the child environment before executing recovery argv (for example, using
Python's `os.environb` and `os.execvpe`). Never decode them with replacement.
Batch handoff restore, like batch close, requires one target when using an
explicit operation ID. Close suggestions are stored with the original result.
Post-publication local plan writeback failures retain the published receipt and
report `local_revision_refreshed: false` in JSON.

Completed staging journals pin a verified Git tree under a clone-local recovery
ref. Recovery commits its exact owned paths (including staged deletions), then
saves later hand edits separately. Corrective replay amends the current
invocation-owned commit, keeping the saved result bound to its authored effect.
A validation failure after rebase leaves `replay-validation.json` in clone
state and blocks retry, sync and subsequent mutations. Stop writers, preserve
the journal, reconcile and validate the local history manually, then remove only
that validation marker. Operation reservations and result records remain intact.
Rebases also refuse newly introduced dependency or parent cycles.

Operation result files are immutable evidence. Changes or deletion in the
worktree are rejected before hand-edit commits; removal from committed history
also blocks ID reuse. A lock timeout reports `unknown`, `retryable: false`, and
no unlocked Git inspection. Wait for the active writer and retry the original
ID and intent to obtain a state-bearing receipt. An unrelated pending-history
conflict identifies the older operation and supplies reconciliation guidance;
it never claims that a fresh caller ID was reused. Global content intent uses
the effective global scope, independent of unrelated repository discovery.
