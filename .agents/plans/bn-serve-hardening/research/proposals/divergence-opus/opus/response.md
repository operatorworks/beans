# Cookie-free serve hardening design

**Core choice:** The credential travels only in an `Authorization: Bearer` header. Hub data never puts it in a URL path or query, and no cookies are used.

- **Launch:** `server::run` generates 32 bytes from `getrandom` and prints `http://127.0.0.1:<actual port>/#k=<token>` on stderr. A fragment is never sent to the server.
- **First page load:** `main.ts` reads the hash before the mount redirect. It keeps the token in memory and in `sessionStorage` for reloads, then strips the hash with `history.replaceState`.
- **Events:** native EventSource cannot send headers, and its credentials option only affects cookies. So the UI reads events with `fetch` and a streaming body parser, sending the header.
- **Embedded hub assets:** `render.rs` emits `data-hub-src` instead of `src`. The UI fetches each asset with the header and assigns a revocable blob URL, so images never fire unauthenticated requests.

## Ownership and interfaces

1. **`server/admission.rs` (new, server owner)**
   - `classify(method, raw_path) -> Route{Shell, Api, Events, HubAsset}`. It decodes once and rejects ambiguous encodings.
   - `api::handle` consumes this same `Route`, so admission and dispatch use one classification.
   - `Admission{port, token}` runs as an Axum layer on both the events route and the fallback. It runs before the `Bytes` extractor and `spawn_blocking`.
2. **Admission checks, in order**
   - Host must be `127.0.0.1`, `localhost` or `[::1]` with the bound port from `local_addr()`.
   - If `Origin` is present, it must exactly equal `http://<Host>`.
   - If `Sec-Fetch-Site` is present, it must be `same-origin`. The Shell route also accepts `none`.
   - POST/PUT/PATCH/DELETE require `application/json` and a parseable body.
   - Every non-Shell route needs the bearer token, checked by a branch-free fold over equal-length bytes.
   - There are no CORS headers. OPTIONS returns 405.
   - Rejections log only a reason class, never header values.
3. **`mutations.rs`**
   - Git calls go behind a `Writer` trait, keeping the existing transaction boundary.
   - Tests inject a counting writer.
   - GET/HEAD are structurally unable to reach `mutate`.
4. **UI (`client.ts`, `App.svelte`)**
   - One token store.
   - Every request carries the header.
   - Bodyless reopen POST and DELETE send `{}`.
   - The events reader reconnects with bounded backoff.
   - The asset loader keeps nofollow and uses the response MIME. SVG stays image-context only, with nosniff on the server.
5. **Consumers**
   - `serve-check.sh` and `manual-prompt-journey.sh` take the token from the stderr URL into a 0600 temp file.
   - Health polls send the header.
   - Every failure-log path redacts `#k=`.
6. **Docs**
   - README, CLI help and HTTP docs describe the URL, the header and the port-0 behaviour.
   - When integrating PR 28, keep its release URLs.

## Ordered work and verification

1. **Classifier and admission.** Unit-test the full matrix: Host forms × port, Origin, fetch metadata, content type, token (missing, wrong, wrong length).
2. **Writer seam.** For every rejected class, a native_server test asserts zero writer calls and an unchanged bare scratch remote ref.
3. **Positive write.** An authenticated write over real TCP advances the local bare scratch origin.
   - Update the positive helpers in `support.rs`.
   - Keep the raw negative path for unauthenticated events and assets.
4. **UI transport.** Test the token bootstrap, hash stripping, the streaming events reader and the asset blob loader.
5. **Consumers and docs.**
6. **Build host only:**
   - Run `make ci` and `make release-build`.
   - Restore the generated UI placeholder and confirm the artifacts stay untracked.
   - Check that shutdown stays bounded.
7. **Live acceptance against the fixed release build only, on loopback with a scratch remote:**
   - A foreign authority is rejected.
   - A foreign-origin write is rejected and the remote is unchanged.
   - An unauthenticated issue listing is rejected.
   - The browser UI, the events stream and embedded images work from the printed URL.
8. **Review:** Opus, Sol, Grok, then Sonnet, at medium depth.

## Tradeoffs

- **Gains:**
  - Shared logs, history and Referer never see the token.
  - Cross-site requests can't authenticate without a cookie, which removes ambient-credential CSRF.
- **Costs:**
  - A custom events reader replaces EventSource's built-in reconnect.
  - Rendered markdown must be post-processed.
  - Direct links that open hub assets need blob handling.
  - A token in `sessionStorage` is readable by any script on the origin, so the existing SVG sandbox and MIME controls stay load-bearing.
  - The stderr URL still contains the token, so terminal transcripts are sensitive.

## Alternative considered

A query-string token on events and asset URLs, with `Referrer-Policy: no-referrer`, would keep native EventSource and plain `<img>` tags. I rejected it because tokens in URLs leak into access logs, history and screenshots, which breaks the clean-logs constraint.

## Assumptions

- **SPA shell:** the shell (index and bundled JS/CSS) contains no hub data, so it stays tokenless but still goes through Host, Origin and fetch-metadata checks. If it does embed data, add a token-gated bootstrap route.
- **Health:** health is an API route and needs the token. The two scripts are its only consumers.
- **Crates:** no new crate is needed. The constant-time compare is local and length-fixed. If reviewers prefer an audited crate, adding one is a dependency decision for them.
- **Rejection status codes:** 403 for Host, Origin and metadata failures, 401 for token failures, and 415 for wrong content types.
