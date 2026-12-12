Explore a viable cookie-free browser design. Account for EventSource and embedded hub assets. Keep all original constraints.
Independently propose one complete defensive implementation design. Do not use tools, delegate, invoke skills, edit files, supply attack instructions, or implement code. Give ownership and interfaces, ordered work and verification, tradeoffs, alternative and assumption. Limit to 650 words. Use only the evidence below.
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
