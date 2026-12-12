# Serve Hardening Design (feat/bn-serve-hardening @ b9d3c8c)

## Ownership and interfaces

- **`src/server/admission.rs`** (new) owns all admission checks.
  - `classify(decoded_path) -> Route {UiShell, UiAsset, ApiRead, ApiEvents, ApiHubAsset, ApiSession, ApiMutation, NotFound}`. It is computed once and stored in request extensions. `api::handle` dispatches on that same value and never re-decodes.
  - `AdmissionConfig { port, allowed_hosts[3], allowed_origins[3], token }` is built only after the bind, from `local_addr()`. That makes port 0 work.
  - `ct_eq(&[u8], &[u8])` is a fixed-length, length-checked, branch-free comparison.
- **`server/mod.rs`**:
  - Bind, then generate 32 bytes with `getrandom` and base64url-encode them. This happens on every launch.
  - Install the admission middleware on the whole router: the `events` route, the fallback, and the outer layers. It runs before the `Bytes` extractor and `spawn_blocking`.
  - Print `http://127.0.0.1:<port>/#k=<token>` once on stderr. Tracing never formats the token or the auth headers.
  - Refuse a non-loopback `--host`.
- **`api.rs`/`mutations.rs`**:
  - Add a `HubWriter` trait seam. The production implementation is the existing Git transaction path, unchanged. Tests use a counting fake.
  - GET and HEAD map only to read variants.
- **UI (`main.ts`, `App.svelte`, `client.ts`)**:
  - Capture `#k` before the mount redirect, then strip it with `history.replaceState`.
  - Call `POST /api/session` with the header token. The server sets `HttpOnly; SameSite=Strict; Path=/api`.
  - The client sends `X-Hub-Token` on every request. It also sends `Content-Type: application/json` on every mutating method, including bodyless reopen POST and DELETE.
  - `EventSource(url, {withCredentials:true})`.

## Admission rules (cheap checks first, before any body read)

1. **Host** must be exactly one of `127.0.0.1:P`, `localhost:P`, `[::1]:P`. Otherwise 400.
2. **Origin**, when present, must exactly match `http://` plus an allowed host. Otherwise 403. There is no CORS layer, so OPTIONS gets 403 with no ACAO header.
3. **Sec-Fetch-Site**, when present, must be `same-origin`. `none` is also allowed for a `UiShell` GET navigation. Anything else gets 403.
4. **Credential**: all `Api*` routes require a credential, via either the header or the cookie, checked with `ct_eq`. Otherwise 401. UI shell and embedded bundle assets stay public but still pass rules 1–3.
5. **Content type**: POST, PUT, PATCH and DELETE require a JSON media type. Otherwise 415.

Hub files keep `nofollow`, the MIME mapping and the SVG sandbox CSP.

## Ordered work and verification

1. **Unit-test the admission module**:
   - The classifier, including percent-encoded and dot-segment paths, which must agree with dispatch.
   - The Host, Origin and fetch-metadata matrices.
   - `ct_eq`.
2. **Wire in the server and writer seam.** Restart a test server and confirm the old token is rejected.
3. **Integration tests in `tests/native_server`**:
   - Positive helpers add Host, Origin and token. The raw negative path is preserved.
   - A table covers each rejection × {read, events, hub asset, mutation}. Each case asserts the status, a writer count of 0, and an unchanged scratch bare-origin ref.
   - One authenticated JSON write must advance the local bare scratch origin.
   - Captured logs must not contain the token.
4. **UI changes and client tests.** Cover the bodyless reopen and delete headers, and the session exchange.
5. **Consumers**:
   - `serve-check.sh` and `manual-prompt-journey.sh` parse the fragment and send the header on health polling.
   - Every failure-log path redacts the token.
   - Audit the remaining callers.
6. **Docs**:
   - README, CLI and HTTP docs, and clap help cover the loopback-only binding, the token URL and the headers.
   - Merge carefully against PR 28 so its release URLs are kept.
7. **Build host only**:
   - Run `make ci` and `make release-build`.
   - Restore the generated UI placeholder and confirm `git status` shows no artifacts.
   - Confirm bounded shutdown still holds.
8. **Fixed-build live acceptance** (release binary, port 0, scratch hub and bare origin):
   - A foreign Host is rejected.
   - A foreign-Origin JSON write is rejected and creates no commit.
   - Unauthenticated reads of health and issues get 401.
   - A real browser can open the printed URL, receive events, load embedded images and complete an authenticated write that pushes.
   - Run the CLI `serve` command and the distribution smoke test.
9. **Medium implementation review** in order: Opus, Sol, Grok, then Sonnet.

## Tradeoffs

- **Fragment token**: it is never sent to the server, so it stays out of access logs, and the URL stays clickable. The cost is that the stderr line is sensitive, which is why scripts must redact it.
- **Cookie for EventSource and `<img>`**: this is needed because neither can set headers. Cookies are host-scoped, not port-scoped, so other localhost services would receive the cookie. HttpOnly, SameSite=Strict, `Path=/api` and per-launch rotation limit the exposure.
- **No Sec-Fetch-Site header**: requests without it are allowed for non-browser clients, but they still need the token.

## Alternative (not recommended)

Avoid cookies completely:

- Read events through a fetch-streamed SSE reader that sends the header.
- Load hub images through authenticated fetch and blob URLs, rewritten in the rendered markdown.

This is stricter, but it means more UI code and rework of the rendering path.

## Assumptions

- No caller needs a non-loopback bind or cross-origin access.
- Rotating the token on every launch is acceptable, since there are no active users or compatibility obligations.
- Existing wire shapes and the persisted schema stay unchanged.
- No new dependency is needed beyond the existing `getrandom`.
