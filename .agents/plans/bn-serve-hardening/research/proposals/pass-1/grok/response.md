## Design

Branch `feat/bn-serve-hardening` from `b9d3c8c6a688c65332ba90b8445d40d9bde1b41b`. One admission gate in front of both `get(events)` and `fallback(handle)`, before the bytes extractor and `spawn_blocking`. `server::run` still binds `127.0.0.1`, reads the socket’s actual port, starts the watcher, preserves bounded shutdown, and prints only `http://127.0.0.1:<actual-port>/` on stderr.

**Ownership.** `serve::endpoint` owns the bound port and the three Host forms `127.0.0.1:<port>`, `localhost:<port>`, and `[::1]:<port>`. `serve::admit` owns the decision. `serve::classify` decodes `uri.path()` once, stores one route class on the request, and both admission and `api::handle` use that value. `mutations` keeps the Git transaction boundary and persisted schema. `files` and markdown rendering stay responsible for nofollow, MIME, and SVG sandbox. The CLI only delegates to `run`. The UI client owns browser transport.

**Interfaces.** `classify(path) -> {events, asset, spa, read, write}`. `admit(class, host, origin, fetch metadata, method, content-type, credential) -> allow | reject`. `LaunchSecret` is 32 bytes from `getrandom` per process. `verify` compares a fixed-width decoded value in constant time, including wrong-length inputs. When `Origin` is present it must equal `http://` plus the accepted Host, character for character. Absent `Origin` is allowed only for a browser document navigation. `Sec-Fetch-Site` must be `same-origin`, or `none` for that navigation; `same-site` and `cross-site` are refused. No CORS headers and no wildcard preflight. POST, PUT, PATCH, and DELETE require `application/json` and never include GET or HEAD. Writes enter `mutate` only after `allow`.

The SPA document GET is the only unauthenticated success: allowlisted Host, navigation metadata, no writer call. Its response sets an HttpOnly, SameSite=Strict cookie. Every later read, event, asset, and write requires that cookie, or `Authorization: Bearer` for non-browser clients. The hash remains the UI route. `EventSource` stays native and uses `withCredentials`. Fetch uses same-origin credentials. The JSON client sends `application/json` for every mutating method, including bodyless reopen POST and DELETE.

## Ordered work and verification

1. Add endpoint, secret, classifier, and admission middleware; thread the actual port through the gate and the stderr URL.
2. Split dispatch so GET and HEAD stay on index, assets, or SPA, and only admitted writes reach `mutate`.
3. Update the UI client transport and content type. Do not put the secret in the URL or hash.
4. Update positive native-server helpers and keep the raw negative path. Rejected cases assert zero writer calls and an unchanged bare scratch ref. One authenticated write must advance that local bare origin. Cover all three Host forms, exact Origin, fetch-metadata strictness, non-JSON mutations, missing credentials on reads, events, and assets, and bodyless JSON mutations.
5. Audit `distribution/serve-check.sh`, `scripts/manual-prompt-journey.sh`, docs, help, and failure logs. The parsed stderr line stays a URL with no secret. Health polling obtains the cookie through the document response. Preserve PR 28’s release URLs in README and CLI docs.
6. On the build host run `make ci` and `make release-build`. Restore the generated UI placeholder and leave artifacts untracked.
7. Live acceptance uses that release binary: printed actual port, usable UI URL, credentialed health and EventSource, one advancing write, and refusals with a still bare scratch ref.
8. Medium implementation review by Opus, Sol, and Grok, then Sonnet.

## Tradeoffs

A document-GET cookie issuance keeps shared logs and the printed URL free of secrets, and matches native EventSource, which cannot set headers. The cost is one narrow unauthenticated GET. Bearer and cookie share one verifier so scripts need no new flag. Checking the origin against the accepted Host makes all three loopback forms usable without reflecting an arbitrary Origin. Rejection happens before body extraction, so hostile bodies are not buffered into the Git path. A local constant-time compare avoids a new dependency.

## Alternative

A single canonical origin of `http://127.0.0.1:<port>` would shrink the allowlist, but would break a UI opened as `localhost` or `[::1]`.

## Assumption

The threat is cross-origin browser use and Host confusion. No remote listener is added. A process that can already connect to loopback and read the document response can obtain the cookie. No users, compatibility shim, feature flag, or data migration is required.
