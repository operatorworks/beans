# Implementation review

The unmodified subscription runner reviewed the implementation at `06e70cc207bb7d868b1c84bc5dde97d0ebebcec0` against merge base `b9d3c8c6a688c65332ba90b8445d40d9bde1b41b`. The requested medium tier was supplied as review context. The runner exposes seat and model selection and has no tier option.

The Opus planner selected Opus, Sol and Grok for correctness because the listener, browser, credential file and Git write path share a security boundary. It split the work into server, browser and consumer units. The initial plan failed schema validation because the planner left its unsupported Sonnet pass empty. The validated retry explicitly distinguished the hypothetical Claude route from authorization to substitute Opus for Sonnet.

| Unit | Packet SHA-256 | Review evidence |
| --- | --- | --- |
| Server | `470b621ef2ccbcbf7cae8b12abfb1d63a4a00043b5781fc27a4ffdf7209f107f` | Opus and Sol reports. Grok sandbox startup failed. |
| Browser | `f30f7b28d7c52ad3d390af18800f2855ea6a0cf0b7f3756af6a9c1679d179feb` | Opus and Sol reports. |
| Consumers and docs | `c7816beb34258b3d5ed6bbda93aee8e4ee7200523f84f928d91d04b3c6a92654` | Opus and Sol reports. |
| Revised code and additional context | `f781839bb91abe44c815f656a023837f1296e2e4304bd7ef2656161c6afdce32` | Shared follow-up including Git staging, navigation, final consumer changes and CI outcomes. |
| Final context check | `c54f9dc5f25368514a930ff76b4229c575224575452083d026d8585863bca543` | Both seats completed. Included hub construction, Git execution, rendering, shutdown checks and the release smoke. |

## Correctness dispositions

| Seat | Finding and disposition |
| --- | --- |
| Opus | **Documented.** A terminating SIGHUP can leave a stale private file. A trial cleanup handler would override an inherited ignored SIGHUP, breaking headless use with nohup. Kept the inherited disposition and documented cleanup after a terminating hangup. SIGINT and SIGTERM remove the file. |
| Opus and Sol | **Fixed.** The image formatter skipped authored titles. It now emits escaped titles, with a regression for a title containing an ampersand. |
| Opus | **Fixed.** Authored Markdown fragment links could replace a tab credential. Static inspection confirmed fragment-only links use browser navigation. The rendered-content action strips reserved fragments from same-origin anchors and leaves foreign destinations and ordinary heading fragments intact. |
| Opus | **Declined.** The older-browser concern about `URL.parse` requires extending browser compatibility beyond the requested scope. The Chromium journey and test runtime both implement it. |
| Opus and Sol | **Fixed.** Qualified the prompt 405 documentation with credential and media admission. |
| Opus | **Fixed.** Updated the plan overview to link implementation and review evidence. Clarified how to preview the UI shell and how to exercise live views. |
| Sol | **Fixed.** `Hub::commit_strays` stages the whole worktree using `git add -A`. Launch-file creation now walks upward from the opened directory and rejects a hub ancestor, including through a path alias. A scratch regression checks refusal before file creation. |
| Sol | **Fixed.** Pending body extraction now observes shutdown before entering blocking operation dispatch. The lifecycle test uses HTTP 100 Continue to prove the body reader is active before sending the signal. |
| Sol | **Fixed.** The occupied-port test now provides a valid delivery channel, bounds the child wait and checks bind failure and absence of a launch file. |
| Sol | **Fixed.** Retained image nodes now refetch on an SSE reload generation, including after a previous failure. SVG image sources retain a named-view fragment. A UI regression verifies both behaviors. |
| Sol | **Fixed.** Authenticated curl consumers disable default configuration with `-q` as the first argument. An isolated invalid curl configuration left the smoke check functional. |
| Sol | **Fixed.** The live acceptance script launches the executable identified by Cargo's successful compiler-artifact output. |
| Sol | **Fixed.** Distribution smoke checks the same-listener entry module, its MIME type and nonempty bytes. A stub with a missing module failed. The health readiness loop now uses an elapsed-time deadline. |

## Follow-up dispositions

- **Opus and Sol, Git staging scope.** The CLI normally requires a clone with its own `.git` directory. File delivery also checks Git's actual worktree prefix using the hub executor. A scratch nested directory with an invalid `.git` demonstrated discovery of the enclosing worktree and refusal to publish a launch file.
- **Opus, directory permissions.** Changed ancestor identity checks to descriptor-relative metadata lookups. Execute-only ancestors need no directory listing. Sol and Opus also reviewed the hub construction, Git executor and staging source.
- **Opus and Sol, retained images.** Removing the hydrated source before refetch lets a deleted or unavailable image display its alt text. The regression reloads a previously successful SVG with a 404.
- **Sol, SVG view fragments.** Both Markdown images and wiki embeds now separate the literal fragment from the asset lookup and preserve it in the inert URL. A native fixture checks both forms and a UI test checks the final SVG image URL.
- **Sol, upload shutdown and smoke isolation.** The pending-upload regression now checks the final 503, fixed error code and unchanged local HEAD. Distribution smoke starts Git and bn with a clean environment. A recording hook passed through inherited Git configuration never ran. The release smoke verified JavaScript MIME and nonempty module bytes.
- **Sol, formatting.** Ran the repository formatting check and Clippy after editing. The final implementation retains the inherited SIGHUP disposition.

Opus completed five review reports via the Claude subscription CLI. Returned metadata identified `claude-opus-5-5`. Sol completed the same five packets via the Codex subscription CLI. Its CLI identified `gpt-6.2-sol`; the runner provided no separate serving-model metadata.

- **Sol, separate Git worktree.** The file-delivery check now requires Git to report both an in-worktree context and an empty prefix. A scratch `core.worktree` override is rejected before file creation.
- **Opus and Sol, dotted deep links.** Recognized SPA detail routes now return the shell for dotted names. Exact embedded assets and missing bundle paths keep their asset semantics. An HTTP regression exercises a dotted wiki page.
- **Opus, relative Markdown assets.** A file at the hub root is not indexable, but a global `docs/` path can collide with the same path relative to the document. Markdown now selects the document-local asset first. The fixture checks the collision. Wiki embed lookup retains its existing order.
- **Sol, stylesheet and plan navigation.** Distribution smoke checks stylesheet bytes and CSS MIME as well as the JavaScript module. Rendered plan links now use the same in-app navigation as other supported detail routes.
- **Coverage.** The final context packet focused on the previously missing Git and response implementations. Admission and Svelte route wiring were supplied in the original server and browser units. The native router, real embedded app and browser image refresh exercised those interactions.

## Incomplete seats

- **Grok — PENDING.** The stock Cursor seat requested `grok-4.7-high` with the sandbox enabled and exited with `bwrap: setting up uid map: Permission denied`. It produced no review report. The other seats continued under the requested exception.
- **Sonnet — BLOCKED.** The runner rejects `--seats sonnet` and its Claude model allowlist accepts only Opus models. The requested second pass has no report. No seat substitution was made.

## Tier correction and second pass (pass 2 of 2)

This is an auth/security change, so it is reviewed at the large/risky tier: two full passes with Opus, Sol and Grok. The Sonnet second pass mentioned above does not apply at this tier and is dropped. Pass 2 ran the stock, unmodified `review_panel.py` with `--seats opus,sol,grok` on the final tree at `cc44550`, split into two units: (A) server, launch, admission, Markdown rendering and Rust tests; (B) UI client, session, events, images, navigation and docs. An earlier attempt at pass 2 sent packets that held only the header, so its results were discarded and the pass was rerun with the full diffs.

| Unit | Opus | Sol | Grok |
| --- | --- | --- | --- |
| A. Server and rendering | Completed, 2 minor findings | Completed, 1 important and 1 minor finding | **PENDING**: `bwrap: setting up uid map: Permission denied` |
| B. UI and docs | Completed, 3 minor findings | Completed, 3 minor findings | **PENDING**: `bwrap: setting up uid map: Permission denied` |

Grok is PENDING for every unit in both passes. The sandbox was not disabled and no seat was substituted. The gauntlet is therefore incomplete and this change is not self-mergeable.

| Seat | Pass 2 finding | Disposition |
| --- | --- | --- |
| Opus A | Authored `![x](/api/assets/../events)` or `%2e%2e` URLs were emitted as `data-bn-src`, so the UI would attach the launch token to other `/api/` GETs. | **Fixed.** `data-bn-src` is emitted only for `/api/assets/` paths without `.`/`..` segments, literal or percent-encoded. Regression test added. |
| Opus A | The shared native test client read timeout dropped from 10 s to 3 s, which risks flakiness. | **Fixed.** Restored to 10 s. |
| Sol A | A bind mount of a private hub subdirectory could let `--launch-url-file` write the credential inside the hub worktree. | **Deferred.** This needs local mount privileges and is outside the threat model of a browser attacker. Tracked as a follow-up. |
| Sol A | `![Detail](diagram.svg#layer:detail)` skips asset resolution because the fragment contains a colon. | **Declined.** The colon guard predates this change and is unchanged. |
| Opus B | The README said the Vite dev server previews the UI shell. | **Fixed.** The wording now says it only shows the launch-required notice. |
| Opus B | An invalid `#bn-token=` fragment cleared the stored credential. | **Fixed.** An invalid supplied fragment keeps a valid stored credential. |
| Opus B | Image MIME matching fails when the type has parameters. | **Declined.** The asset handler emits bare image MIME types with no parameters. |
| Sol B | A stale document's 401 could delete a rotated token from tab storage. | **Fixed.** The stored token is removed only if it equals the rejected token. |
| Sol B | `transport` dropped headers passed as a `Headers` instance. | **Fixed.** `Headers` and tuple inputs are normalized. Internal callers pass plain objects. |
| Sol B | The late-image test could pass vacuously. | **Noted.** This is test strength only, with no behavior defect. Left as is. |
