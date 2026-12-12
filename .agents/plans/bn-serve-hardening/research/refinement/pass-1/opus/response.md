# Serve hardening plan review: coverage and corrections

## Coverage map

| Brief requirement | Plan location | Status |
|---|---|---|
| Actual bound port, explicit port 80 refused | 01 listener; 03 Listener | Covered |
| Three loopback Host forms, 421 | 01 Authority; 03 Host and Origin | Covered (see 5) |
| Exact Origin, strict fetch metadata | 01 Provenance | Covered |
| JSON on the four write verbs, 415 | 01 Write representation; 03 Method and media | Covered |
| Constant-time credential on reads, events, assets | 01 Credential; 02 client, SSE, images | Partial (see 3) |
| No CORS; GET/HEAD read-only | 01 Request path and method; 03 Method and media | Covered |
| Zero writer calls on rejection | 03 Writer | Partial (see 1) |
| Positive write advances bare origin | 03 Live acceptance | Partial (see 2) |
| Clean logs, usable UI URL | 02 delivery | Partial (see 4) |
| Docs, help, UI, consumers | 02 last paragraph; 04 step 3 | Covered |
| Build-host gates, review order, PR 28 URLs | 04 | Covered |

## Material corrections

**1. The zero-call test can pass while production is unprotected.**
- *Evidence:* 03 Writer wraps "the production admission boundary around a test downstream mutation handler". In Axum, `Router::layer` covers only the routes and fallback registered before it.
- *Failure mode:* if the test assembles its own router, a production `.fallback()` registered after `.layer()` would bypass admission. The counter test would still pass.
- *Fix:* have the production router constructor take an injectable mutation seam. The counter test should call that same constructor. Add a negative test proving the fallback and `/api/events` are wrapped. Location: `src/server/mod.rs:69,75`, 03 Writer.

**2. The live denials do not prove which gate fired.**
- *Evidence:* 03 Live lists three denied cases (foreign-authority health, foreign-origin write, private listing). It only checks "the documented denial".
- *Failure mode:* a request lacking the credential could be stopped by 401 alone. The Host, Origin and media gates would then stay unproven on the real binary.
- *Fix:* vary exactly one factor per case and keep every other value valid, including the credential. Assert the specific status: 421, 403, 415 and 401. Location: 03 Live acceptance.

**3. The positive control's commit-count assertion is unverified.**
- *Evidence:* 03 Live requires that main "advanced by exactly one child of the seed". The brief's evidence says only that the existing adapter "enters Git operations" (`mutations.rs`), with synchronization enabled.
- *Failure mode:* if a create, or a fetch-then-push, produces more than one commit, the check fails a correct build.
- *Fix:* take the commit count from existing transaction tests before asserting it. Otherwise assert three things: the seed is an ancestor, the ref advanced, and the tree contains the issue. Location: 03 Live acceptance.

**4. Hub asset links outside image hydration will break.**
- *Evidence:* `src/server/files.rs:34` serves hub assets. 02 hydrates only `<img>` elements. Header-only auth cannot cover browser navigation.
- *Failure mode:* any rendered anchor to `/api/assets/...`, or "open image in new tab", returns 401 and shows nothing useful.
- *Fix:* enumerate the link-shaped emitters in `src/markdown/render.rs:158,430`. Either intercept those clicks through the authenticated client (download as a blob) or document the limitation. Add the case to the 03 Browser row.

**5. Launch delivery and canonicalization are ambiguous.**
- **Which terminal stream:** 02 says "only to an interactive terminal" without naming the stream. If stdout is a TTY while stderr is logged, or the reverse, the secret could reach a shared log. Specify which stream, gate on `isatty` of that same stream, and test with each stream redirected separately.
- **File cleanup:** "remove only the file created by this process" should compare device and inode before unlinking. Otherwise a replaced path could be deleted.
- **Host versus Origin:** 01 allows case folding of the Host label but byte-exact Origin matching against the "canonical" origin. Define canonical as the lowercase label. Then an uppercase `LOCALHOST` Host still pairs with the browser's lowercase Origin, and the parser table can pin that case. Location: 01 Authority and Provenance rows.

## Minor

- Confirm whether Axum's `http2` feature is enabled. Under h2c there is no Host header, so every request would fail with 421. That fails closed but should be stated and tested.
- Keep the `sessionStorage` rationale. Note in the docs that a duplicated tab copies the credential.

No changes are needed to the review order, PR 28 handling, the rollback stance, or the separation of baseline observations from candidate results.
