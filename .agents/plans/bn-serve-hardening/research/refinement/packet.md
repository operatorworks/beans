Fresh constructive refinement. Trace this selected design and give a coverage map and material corrections with evidence, failure mode and location. Limit to 550 words. Do not use tools, delegate, implement or give vulnerability reproduction steps. The reported baseline is supplied evidence. The live gate is for a hardened candidate only.
# Serve hardening brief

Plan only on feat/bn-serve-hardening, based on b9d3c8c6a688c65332ba90b8445d40d9bde1b41b. Initial tracked and untracked change inventory empty. No active users, compatibility obligation or feature flags. No data migration. No remote listener. Reported prior behavior on the supplied revision: foreign authority health 200, foreign-origin text write 201 with a pushed commit, private issue listing 200. Treat these as external observations. Plan defensive regression coverage and a fixed-build live acceptance check only. Do not design an exploit, script an attack against the vulnerable version, or request reproduction instructions. Never include secrets or private machine details in research.

Require actual bound port, three loopback Host forms, exact allowed Origin when present, strict fetch metadata, JSON on POST/PUT/PATCH/DELETE, fresh constant-time-checked launch credential on all API routes including reads, events and assets. Keep shared logs clean and UI URL usable. No permissive CORS. GET/HEAD read only. Prove rejected inputs have zero writer calls. Positive authenticated write must advance a local bare scratch origin. Cover docs, help, UI and existing consumers. All heavy validation on build host. Medium implementation review with Opus, Sol, Grok and then Sonnet. PR 28 is separate, preserve its release URLs when integrating README and CLI docs.

| Source at base | Evidence and consequences |
|---|---|
| src/cli/schema/mod.rs:11 and src/cli/commands.rs:231 | Clap defaults to 127.0.0.1 and port 3000. Command delegates to server::run. |
| src/server/mod.rs:69, 75, 132, 192 | router installs get(events) and fallback(handle). Bytes extractor and spawn_blocking precede api::handle. run formats address, binds, starts watcher, prints bound URL on stderr. |
| src/server/api.rs:40, 74–105, 187 | decode(uri.path()) precedes namespace classification. GET/HEAD read from index, embedded assets or SPA. Other API methods go to mutations::mutate. Use one path classification across admission and dispatch. |
| src/server/mutations.rs and src/server/wire.rs | Mutation adapter validates input then enters Git operations. Wire shapes expose hub data. No need to change persisted schema. |
| src/server/files.rs:34 and src/markdown/render.rs:158,430 | Protected hub assets can be embedded image sources. Preserve nofollow, MIME, SVG sandbox. |
| ui/src/main.ts:5, ui/src/App.svelte:22,42,48 and ui/src/lib/api/client.ts:229 | App reads hash, redirects on mount and opens native EventSource. JSON client adds headers based on body. Reopen POST and DELETE can be bodyless. |
| tests/native_server/support.rs:63,150 and lifecycle.rs:41 | Real bare remote, TCP fixture and direct events requests. Update positive helpers and preserve raw negative path. |
| distribution/serve-check.sh and scripts/manual-prompt-journey.sh | Distribution check parses stderr URL; manual journey polls health. Audit every consumer and failure-log path. |
| Cargo.toml:33,37, Makefile | Axum 0.8.9 and getrandom 0.4.3. make ci, make release-build; restore generated UI placeholder and keep artifacts untracked. |

Browser contracts: native EventSource accepts a URL and a credentials option. Fetch metadata distinguishes same-site from same-origin. [EventSource](https://developer.mozilla.org/en-US/docs/Web/API/EventSource/EventSource) · [Sec-Fetch-Site](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Sec-Fetch-Site)

Repository instructions: keep generated assets out of Git, preserve bounded shutdown, CLI and HTTP documentation, and existing Git transaction boundary. Source inspection only so far. Verify browser transport, actual CLI and release smoke in implementation.
Selected rationale: one header and shared path admission, no cross-port ambient cookie; keep the public bundle and private launch handoff.
# Harden bn serve

Status: Under refinement

Implementation has not occurred. This P0 changes the local HTTP and browser contracts. The existing listener lets a request reach Git with the serving process's rights. Reject it before body extraction, SSE subscription, index access or write dispatch. Keep the CLI's Git transaction and stored hub format intact.

## Application context

```json
{
  "application_context": {
    "has_active_users": false,
    "backward_compatibility_required": false,
    "feature_flags": "not-applicable",
    "confirmation_digest": "df05554de87787292a8d2d3348822c3857680691a321d78d57f0b5f686a000ea",
    "confirmed_at": "2026-12-12T22:31:00Z"
  }
}
```

## Change and evidence

Bind a concrete loopback socket, derive allowed authorities from its actual port, and hand one launch credential privately to the operator. Every request crosses a single admission layer before entering events or fallback dispatch. The public bundle reads its launch fragment and uses X-Bn-Token for JSON, streaming events and hub images. A shared path decoder keeps the admission decision aligned with the dispatcher. The external review observed health and private reads returning 200 and a cross-origin issue write returning 201 with a pushed commit.

Choose a header-only client to keep credentials scoped to the exact origin and to make possession necessary even for reads. The price is replacing two implicit browser fetch paths. [Decision record](research/decision.md)

## Work packages

1. [Listener and admission](01-admission.md) defines ports, authority, provenance, methods, credentials and errors.
2. [Browser and clients](02-browser-and-clients.md) covers launch delivery, authenticated transport, UI, docs, CLI help and shell consumers.
3. [Verification](03-verification.md) covers unit, native HTTP, browser and local Git acceptance.
4. [Execution handoff](04-execution-handoff.md) orders integration, implementation review, release smoke and recovery.

Go only when requests rejected by each gate invoke zero writes, the hardened scratch run leaves the origin unchanged through all denials, the positive JSON control advances it once, and the UI handles events, images and restart. No remote access mode, data migration or feature flag. Historical baseline is supplied evidence. The live check is for the hardened candidate. All heavy verification belongs on the build host.
# Listener and request admission

Keep the existing Clap defaults in src/cli/schema/mod.rs. Parse the host into a concrete socket address without DNS. Map localhost and 127.0.0.1 to IPv4 loopback, and ::1 or [::1] to IPv6 loopback. Refuse wildcard, mapped, other numeric and DNS bind targets. Accept a decimal u16 port including zero. Refuse explicit port 80 with an actionable error because browsers omit that port from the serialized HTTP authority and Origin. Recheck the actual port on ephemeral bind. Bind before starting the watcher and derive policy from listener.local_addr(). Fail closed on socket, entropy or launch-output failure, and join any started watcher. Keep graceful shutdown behavior.

Add a proposed src/server/admission.rs containing immutable per-listener policy, actual port and a redacted credential type. Generate 32 bytes with getrandom::fill, encode as 64 lowercase hex digits, reject malformed encodings, then compare fixed-size byte arrays with a reviewed constant-time equality primitive (add a pinned direct dependency and lockfile entry if needed). No Debug/Display of raw bytes, request-header dump, credential query parameter or persisted hub setting. Separate the deliberate launch delivery described in 02 from routine diagnostics.

In src/server/mod.rs change router construction to require the policy. Apply an outer Axum middleware after registering both the SSE route and the fallback. It must precede handler selection effects, Bytes extraction, spawn_blocking, index locking, filesystem access and subscription creation. Decode the path exactly once using the existing decoder in api.rs; pass the same decoded value through request extensions to api::handle. Classify exactly /api and its slash-delimited descendants as protected, including unknown endpoints. Retain current path traversal, MIME, SVG and file read checks. No wire payload or Git transaction changes.

| Ordered check | Decision |
|---|---|
| Authority on every request | Require exactly one Host matching 127.0.0.1:P, localhost:P or [::1]:P at the actual port. Permit ASCII case folding only for the DNS label. Require canonical decimal port and bracketed IPv6. Reject missing, duplicate, list, trailing dot, userinfo, whitespace within the value or differing URI authority with 421. Disallow unsupported request-target forms. Ignore forwarding headers. Transport-level malformed HTTP may fail earlier with 400. |
| Browser provenance everywhere | If present require a single Origin equal byte-for-byte to the canonical http origin of that accepted Host, with explicit port and no trailing slash. Reject null, foreign, lists and duplicates with 403. Absent Origin permits native callers to continue. If Sec-Fetch-Site is present accept same-origin, or none for direct GET/HEAD public UI navigation. Reject same-site, cross-site, duplicates and unknown values with 403. |
| Request path and method | Malformed path yields 400. Foreign OPTIONS already failed provenance. Reject other OPTIONS with 405, including preflight before credential checks. Emit no CORS grant headers. GET/HEAD only enter read handlers; permit only the four enumerated write verbs to reach mutation dispatch. Reject other verbs with 405. |
| Credential for every API operation | Require exactly one valid credential using 02's transport. Missing, duplicate or invalid credentials yield 401 before private existence checks or body processing. Set Cache-Control: no-store on authenticated API and denial responses. Public embedded shell, bundle and fallback may load after provenance checks. |
| Write representation | Require exactly one Content-Type on POST/PUT/PATCH/DELETE, including empty bodies. Parse MIME syntax, accept case-insensitive application/json and at most one UTF-8 charset (case-insensitive, optionally quoted). Reject malformed, repeated or unrelated parameters and other media types with 415 before invoking a handler. Normal route errors and JSON/schema validation follow admission. |

Return existing api::error envelopes with fixed, non-reflecting messages. Preserve HEAD semantics for early rejections. Keep transport body limits on allowed requests. In tests enforce Host, provenance, auth and media failures independently using valid values for every earlier check. Preserve read-only prompt 405 after admission. Verify GET/HEAD cannot reach mutations::mutate or Hub::mutate. Exercise entropy failure and token rotation with test-only inputs.
# Deliver the credential and keep the UI usable

Use one launch credential and one request header, X-Bn-Token. Keep embedded application code public behind the authority and browser checks. Protect all hub content. Add a proposed --launch-url-file PATH option to the existing serve schema for scripts. After successful bind and watcher setup, print the complete UI URL with a reserved #bn-token=<redacted> fragment only to an interactive terminal. Leave stderr's existing Serving line credential-free. With the file option create a new regular file exclusively at mode 0600 in the caller's private directory and write the URL there instead; refuse existing targets including symlinks. Require the file option if the terminal delivery channel is unavailable. Make startup failure and clean shutdown remove only the file created by this process; document stale private file cleanup after forced termination. Verify separate launches cannot overwrite each other's files. Never include the secret in command arguments, environment dumps, the HTTP origin, tracing or shell transcripts.

In ui/src/main.ts consume only the reserved launch fragment before mounting App. Validate the fixed hex format, save the credential in sessionStorage for same-tab reload, and synchronously replace the history entry while preserving pathname and search. Leave ordinary wiki heading hashes alone. A fresh token overrides stale tab state. With missing or invalid credentials show a local instruction to open the current launch URL; start no protected requests. On a 401 stop subscriptions and reconnect loops, discard the rejected credential and show the same recovery. If tab storage is unavailable use memory for that page and explain reopening after refresh.

In ui/src/lib/api/client.ts centralize all authenticated fetches. Resolve destinations against the app origin, verify the exact origin and /api namespace, use redirect:error and credentials:omit, then attach the header. Inject token and fetch in tests. Set JSON Content-Type by method, even when reopen and delete send no body. Reject an off-origin baseUrl before sending any headers. Avoid duplicated transport state in routes.

Replace App.svelte's EventSource with a cancellable authenticated fetch stream to /api/events. Keep the server's existing SSE wire format. Accept only successful text/event-stream, parse UTF-8 incrementally across chunk boundaries, normalize CRLF and LF, dispatch complete reload frames once, ignore comments/heartbeats. On transient EOF or disconnect retry with capped backoff and refresh once on successful reconnect to cover missed changes; cancel reader and timer on unmount. Treat authorization failures as terminal. Test split frames, heartbeat, network failure, shutdown and component remount.

Use inert image source metadata for hub images emitted by src/markdown/render.rs, covering both relative Markdown images and wiki embeds. In a shared Svelte rendered-content action hydrate only image elements whose resolved URL matches the app origin and /api/assets/ prefix. Apply it to each existing rendered HTML container in issues, wiki, plans, prompts and requests whenever content changes. Fetch through the same authenticated client. Preserve alt text, untrusted-markdown sanitization and bounded cleanup on replacement/unmount. Never hand document-capable same-origin blob URLs to the DOM for hub-authored SVG. Use opaque data:image/svg+xml;base64 URLs solely as img sources for that verified MIME; reject other active formats. For allowed raster MIME use object URLs and revoke them. Preserve the server's nofollow and SVG sandbox response for direct authorized clients. Browser-test an SVG with script and external references in image context, ordinary raster, missing asset, late fetch after navigation and foreign image URLs receiving zero credentials.

Migrate scripts/manual-prompt-journey.sh, tests/native_server/lifecycle.rs and distribution/serve-check.sh to private file delivery and safe timeouts. Keep the distribution test checking the full embedded app, and supply valid auth plus JSON headers to the manual journey's read-only route checks so they still reach 405. Do not concatenate log files into error output. Supply secrets via an internal HTTP client or private header/config file rather than process arguments. Document launch, terminal and headless examples, authenticated native reads and bodyless writes, SSE, restart and rejection codes in docs/server.md, docs/cli.md, README.md and bn serve --help. Update ui/README.md to use full embedded builds for live backend testing; do not relax production Origin checks for the development proxy in ui/vite.config.ts.
# Verify admission before effects

Use the build host. Add parser cases beside the proposed admission module and request-level coverage under tests/native_server/ (register the new module in tests/native_server.rs). Keep tests/native_server/support.rs as the authorized-client default and add an explicit raw request builder for malformed, missing and repeated fields. Migrate the direct TCP stream in lifecycle.rs as well. Preserve occupied-port failure, watcher reload, heartbeat, reconnect and bounded SIGINT/SIGTERM drain tests.

| Gate | Passing evidence |
|---|---|
| Listener | All accepted bind spellings yield the expected loopback socket. Port zero uses the kernel-selected port. Refused bind, out-of-range port and entropy failure leave no operational listener or credential output. Two launches have different credentials. |
| Host and Origin | Unit-test IPv4, bracketed IPv6, localhost, actual/wrong/missing ports, casing, trailing dots, whitespace, duplicate and comma-joined values, non-UTF8, userinfo, wildcard, suffix and alternate numeric spellings. Check absent, exact and null Origin, malformed values, path, wrong scheme and same-site different port. Test the default HTTP port separately. |
| Request coverage | Exercise static root, nested SPA fallback, embedded asset, private issue list, health, API asset GET/HEAD, events and unknown API route. Include invalid encoding and an encoded API prefix. For each rejection assert status, empty HEAD body where applicable, absence of private fixture text and absence of CORS grants. Failed event admission must complete promptly. |
| Credential | Missing, duplicate, truncated, padded, rotated and wrong equal-length credential all fail. Inspect use of the constant-time primitive on fixed-size values. Time-based assertions cannot establish this property. |
| Method and media type | Table-test all four write methods with otherwise valid credentials. Missing, text, form, generic +json, duplicate charset or unexpected parameters yield 415. Valid JSON media type reaches normal method/body validation. Include bodyless reopen and dependency deletion. GET and HEAD against a write-shaped path leave the fixture unchanged. |
| Writer | Wrap the production admission boundary around a test downstream mutation handler backed by an atomic call counter. Send one invalid factor at a time through the assembled router. Assert zero calls after each denial, including oversized body with invalid credentials. An otherwise identical allowed write increments exactly once. In the real TCP fixture independently assert unchanged working tree and bare ref after rejected requests. |
| Browser | From a launched URL, open a private issue, render an embedded image, edit an issue and observe an external change via SSE. Verify reload, deep link, ordinary heading fragment, stale launch after restart, and no credential in request URLs or error output. Include missing-token UI and browser cleanup in client and App tests. |

## Live acceptance on the hardened build

Add a small proposed scripts/serve-security-check.sh. Have it build the locked binary on this machine before isolating runtime state. Use the setup patterns in distribution/serve-check.sh and tests/native_server/support.rs. Create a private temporary directory, isolated Git configuration, BEANS_HOME, working hub and seeded local bare main with a valid project. Clear inherited hub, config, branch and Git redirection variables, disable update checks, restrict Git transport to file, and verify the resolved fetch and push destinations point to that bare directory. Pass explicit hub and project and leave synchronization enabled. Use the loopback listener on port zero, a bounded readiness wait, and a trap that terminates and waits for the child before removing temporary state.

Exercise admission for health, issue creation and private issue listing. Use the external review's supplied pre-fix observations as baseline evidence (200, 201 with a pushed commit, 200). The script targets the hardened build. Do not ship a driver for performing the unauthorized write against the old binary. Report only method, route template, HTTP status and whether the bare main ref advanced. Never print response bodies, curl traces, launch fragments or request headers. Read the ref independently before and after each request. The three denied cases must return the documented denial and leave main at its seed SHA. Finish with an authorized JSON issue creation returning 201, then verify main advanced by exactly one child of the seed and its tree contains the created issue. Fail on any discrepancy. Mark historical observations and executed results separately.

Run cargo test --locked --test native_server, make ui-test and the live check. Capture only the compact redacted transcript. Never display the launch secret on a failure path.
# Execution handoff

1. Start on main's serve implementation at b9d3c8c. Establish the typed admission rules, parser table and launch lifecycle in 01. Bind, obtain the real port, generate the credential and finish startup before announcing readiness.
2. Put admission on the production router and cover the actual SSE and fallback routes. Implement the zero-call and positive controls in 03 as soon as the admission seam exists. Keep Git effects in the existing mutation adapter.
3. Implement 02 against the agreed credential transport. Migrate positive TCP helpers, shell consumers, UI, README, docs/server.md, docs/cli.md and Clap help together. Coordinate changes to fixtures so existing tests still exercise their intended layer.
4. Run 03 on the build host. Run make ci, make release-build and distribution/serve-check.sh bin/bn with the full embedded UI. Inspect bn serve --help from the built binary. Restore the tracked ui/dist/index.html placeholder and exclude generated assets. Confirm only intended source and test changes remain.
5. Run the implementation review-gauntlet at medium tier with Opus, Sol and Grok, then a Sonnet second pass on the revised diff. Resolve material findings and rerun affected gates before merge.

PR #28 concerns the v0.5.1 release URL migration. Keep this change based on main. README.md and docs/cli.md have shared ownership across the branches. On normal merge/rebase keep the migration's release URLs and the new serve instructions, then reread the two complete examples. Compare git diff --name-only against the migration branch before integrating, especially distribution smoke tests. Leave installer, upgrade logic, release identity, workflows and release docs to #28 unless a concrete serving consumer needs adjustment. No release tag or release operation belongs to this work.

Ship server, UI and docs as one release unit after positive and denial tests pass. Restart rotates the credential. A user recovers from stale credentials by reopening the current launch URL. No hub conversion, migration or feature flag. If admission or UI bootstrap fails in production, stop the listener and use the CLI while correcting the regression. Reverting the hardening would restore the reported exposure.

Done means all four work packages agree on tested status codes, every protected route rejects unauthenticated access, rejected writes have zero writer invocations and zero scratch-origin changes, one valid write pushes, and the full embedded UI still renders and receives reloads. Defer network serving and multi-user identity. Preserve the distinction between reported baseline observations and checks run on the candidate.
