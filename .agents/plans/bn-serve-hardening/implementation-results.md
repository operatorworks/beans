# Implementation results

The candidate accepts requests on a concrete loopback listener. Admission runs on the event route and fallback before private reads, body extraction and mutation dispatch. The browser, native HTTP tests, distribution smoke and prompt journey use the per-launch credential.

## Scratch Git acceptance

Executed `sh scripts/serve-security-check.sh` against the locally built, locked binary. The working tree was clean after seeding. Local and bare main matched, and the resolved fetch and push URLs both named the scratch bare repository. Each line below reports an independent before/after read of the bare ref.

```text
GET /api/health 421 advanced=no
POST /api/projects/:project/issues 421 advanced=no
GET /api/projects/:project/issues 421 advanced=no
POST /api/projects/:project/issues 403 advanced=no
GET /api/projects/:project/issues 401 advanced=no
POST /api/projects/:project/issues 415 advanced=no
POST /api/projects/:project/issues 201 advanced=yes
```

The first three rows used a foreign Host. The next three varied Origin, credential presence and media type independently. The final JSON create produced one direct child of the seed whose tree contained the new issue. The plan records historical observations of 200, 201 with a push, and 200 for the first three request classes. Those observations came from the supplied review.

## Verification

- `cargo test --locked --test native_server` passed all 27 tests. The recording writer stayed at zero through denials and read-shaped calls and reached one for an admitted write. Denied events left the subscriber count unchanged. The admission unit tests also exercised a downstream read counter, bind scope, entropy failure, token rotation, and authority and media parsing.
- `make ui-test ui-check` passed 91 tests and reported zero Svelte errors or warnings. These include split SSE frames, EOF and network recovery, unmount/remount, terminal authentication failure, origin restrictions, late image results and session storage recovery.
- A headless Chromium session on an isolated working hub and bare origin opened a private issue, rendered a raster image and an SVG with script and external resource markup, edited the issue and observed a separate CLI edit via SSE. It checked a heading fragment across reload, absence of protected requests on missing credentials, recovery after restart and absence of the credential in network URLs. The SVG loaded as an image data URL, retained its declared dimensions despite a script attempting to change them, and sent no external resource request. Replacing it on disk refreshed the displayed image while the referencing Markdown stayed unchanged.
- A pseudo-terminal check independently redirected stdout and stderr. Only terminal stderr delivered the private URL. A file-size limit forced a partial launch-file write and startup failed, removed the file and emitted no readiness line. Native lifecycle tests exercise file delivery, SIGINT and SIGTERM cleanup and replacement-path protection.
- `sh scripts/manual-prompt-journey.sh` passed including read-only POST, PATCH and DELETE returning 405 after authentication.
- `make release-build` and `sh distribution/serve-check.sh bin/bn` passed with the full embedded UI. The built `bn serve --help` describes loopback, token rotation and private file delivery.
- The full repository gate passed with `RUST_TEST_THREADS=2 make ci`. The first parallel run failed four timing-sensitive native Git coordination tests under load. The rerun passed all 97 native CLI tests. The distribution suite reported 29 tests with the optional ShellCheck case skipped because the executable was unavailable.
- During review, a second full repository gate passed with two Rust test threads. Final edits were verified with the focused native HTTP and admission tests, UI tests and type checks, workspace check, formatting and Clippy, embedded release smoke, Chromium, the prompt journey and the live Git acceptance transcript above. The tracked UI placeholder was restored before committing.
