Use a cookie-free, header-authenticated browser client, replacing native EventSource and direct protected image URLs.

**Ownership and interfaces**

Server startup owns a fresh launch credential generated with `getrandom`, the actual bound port, and a private, owner-only launch file. The file contains a usable URL with the credential in its fragment. Stderr retains a parseable, nonsecret bound URL; shared logs never receive credentials, authorization headers, fragments, or sensitive request bodies. Startup failures and bounded shutdown clean up the launch file.

Admission middleware owns one decoded path classification shared with dispatch. It runs before body extraction, `spawn_blocking`, index access, asset delivery, or mutation handling.

Its contract is:

- Accept only `127.0.0.1:<bound-port>`, `localhost:<bound-port>`, and `[::1]:<bound-port>` as Host authorities. Reject missing, duplicate, malformed, or foreign authorities; ignore forwarded authority headers.
- When Origin exists, require the exact HTTP origin corresponding to the accepted request authority. Reject opaque origins.
- For browser API requests, require same-origin fetch metadata and the expected fetch mode/destination. Same-site is insufficient. Permit metadata-free native clients only with valid authentication; reject partial or inconsistent metadata.
- Require a fresh, constant-time-checked bearer credential on every API route, including health, reads, events, and protected assets.
- Require JSON content type and valid JSON for POST/PUT/PATCH/DELETE. Previously bodyless operations send `{}`. GET/HEAD remain read-only; unsupported methods fail explicitly. Enable no permissive CORS.

A minimal public bootstrap document contains no hub data or protected assets. It captures the fragment before existing hash routing, removes it from browser history, and stores the credential in tab-scoped session storage for reloads. It fetches a self-contained protected UI bundle and styles using Authorization. The nonsecret entry URL also supports pasting the private launch URL.

The UI transport owns authenticated JSON requests and a fetch-based SSE reader. Native EventSource cannot supply the required header; its credentials option does not solve that interface constraint. The replacement handles framing, cancellation, reconnects, and event identifiers where supported.

The renderer owns protected embedded assets: authenticated fetches produce blob URLs for images, with revocation on replacement/unmount. Preserve nofollow, MIME checks, and SVG sandboxing; SVG must retain its isolated rendering treatment. Audit CSS and other nested resource references too.

**Ordered work and verification**

1. On `feat/bn-serve-hardening`, based on the supplied commit, confirm the empty inventory and map every route and consumer. Define admission, bootstrap, transport, and credential-file contracts first.
2. Implement server admission and credential lifecycle while preserving the existing Git transaction boundary, listener scope, watcher lifecycle, and bounded shutdown.
3. Update bootstrap/hash handling, JSON calls, SSE, and embedded assets. Keep generated assets out of Git.
4. Update native fixtures, distribution URL parsing, manual health polling, CLI help, HTTP documentation, and README. Consumers obtain credentials through the private handoff without logging them. Preserve PR 28’s release URLs during documentation integration.
5. On the build host, add defensive regression coverage across authority, Origin, metadata, credential, content-type, method, and path-classification decisions. Instrument the writer boundary: every rejected case must produce zero writer calls. Positive authenticated writes must advance a local bare scratch origin.
6. Run relevant checks, `make ci`, and `make release-build`; restore the generated UI placeholder and leave artifacts untracked. Perform a fixed-build live acceptance check covering actual CLI startup, browser reload/routing, SSE reconnect, embedded assets, authenticated reads/writes, and release smoke.
7. Obtain medium implementation reviews from Opus, Sol, Grok, then Sonnet; resolve findings and rerun affected checks.

Treat prior responses as external observations only.

**Tradeoffs, alternative, assumption**

This adds SSE and asset lifecycle complexity, and session storage remains accessible to same-origin scripts. An alternative is short-lived URL tickets for events/assets, but that introduces URL leakage and ticket management.

Assume a small public bootstrap is permitted; all hub content and assets remain credential-protected. No migration, compatibility layer, feature flag, or remote listener is needed.
