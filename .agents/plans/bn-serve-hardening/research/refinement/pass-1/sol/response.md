The design covers the reported exposure and preserves the Git transaction boundary. The baseline remains supplied historical evidence; acceptance must run only against the hardened candidate.

| Coverage | Planned evidence |
|---|---|
| Listener and authority | Actual bound port, three loopback Host forms, malformed authorities, startup failure and shutdown |
| Browser admission | Exact Origin, fetch metadata, no CORS grants |
| Protected content | Credential checks for reads, writes, events, assets and unknown API routes |
| Browser transport | Header authentication, replacement SSE transport, authenticated images, restart recovery |
| Effects | Denial counters, unchanged scratch refs, one authenticated pushed commit |
| Integration | Native helpers, shell consumers, embedded UI, docs/help, release smoke and staged reviews |

Material corrections:

1. **Make decoded classification authoritative through dispatch.** Evidence: `api.rs:40` decodes paths, while `mod.rs` separately registers events and fallback. Middleware installed after route registration does not make Axum route matching use the decoded path. Failure mode: admission and dispatch disagree on encoded aliases or event paths. Location: **01, middleware/decoder contract; 03, request coverage**. Define one canonical dispatch identity, or reject ambiguous spellings consistently. Verify actual events and fallback behavior, including encoded API prefixes.

2. **Measure production effects directly.** Evidence: the proposed writer test substitutes a downstream mutation handler; production work passes through `mod.rs`, `mutations::mutate` and Git operations. Failure mode: the synthetic counter passes while another production path performs work. Location: **03, Writer gate**. Retain that test, but add instrumentation at the real mutation boundary through the assembled production router. Separately prove denied events create no subscription and denied private reads perform no index/filesystem access. Unchanged refs alone cannot prove zero writer calls.

3. **Specify the credential delivery channel and file ownership rules.** Evidence: **02** promises terminal-only launch output and removal of “only the file created by this process.” Failure mode: checking whether stdin is interactive still permits redirected output; pathname-only cleanup can delete a replacement file. Location: **02, launch lifecycle; 03, Listener gate**. Require the actual delivery descriptor to be a terminal. Define private-parent validation, creation permissions and replacement-safe cleanup. Exercise redirected output, partial writes, startup failure and replaced paths without logging secrets.

4. **Complete the fetch-metadata contract.** Evidence: the supplied browser contract distinguishes `same-site` from `same-origin`; **01** specifies only `Sec-Fetch-Site`. Failure mode: “direct public UI navigation” is inferred from `none` without establishing navigation semantics. Location: **01, provenance table; 03, parser cases**. Define which accompanying mode/destination fields are required or checked, how inconsistent combinations fail, and how fully absent metadata remains compatible with native callers.

5. **Make live acceptance unambiguous.** Evidence: **03** names three denials but leaves their exact inputs and outcomes distributed across documents. Failure mode: an earlier gate rejects a request, falsely appearing to validate a later gate. Location: **03, hardened live acceptance**. Specify authority denial **421**, Origin denial **403**, and unauthenticated private read **401**, with every earlier factor valid. Require **201**, exactly one child commit and the expected issue tree for the positive control.

6. **Correct checkout wording.** Evidence: **04 step 1** says “Start on main,” while the brief requires `feat/bn-serve-hardening` based on the supplied SHA. Failure mode: implementation starts from a moving or incorrect base. State the exact branch/base and preserve PR #28’s release URLs during integration.
