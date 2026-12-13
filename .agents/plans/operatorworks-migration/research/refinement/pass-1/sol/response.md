The direct-repoint architecture can satisfy the stated constraints. The corrections concern release readiness, verification contracts and scope; no alternative architecture is needed.

| Explicit requirement | Plan location | Acceptance criterion / coverage gap |
|---|---|---|
| Plan only; no implementation, releases, installed-binary changes, PRs, other-repository edits or hub writes | Overview scope; packages 3–5; package 7 | Planning diff contains only plan documents; no prohibited actions. Future issue-tracking instructions need clarification below. |
| Commit only the plan on `feat/operatorworks-migration`, push, use verified author | Package 7, planning definition of done | Correct branch and author; plan-only commit pushed. **Gap:** no explicit final diff/index review or remote-commit verification procedure. |
| Follow repository instructions; read `bn prime`; never commit generated UI assets | Brief; packages 2 and 7 | Applicable instructions reviewed; authorized read completed; no generated assets staged. These are requirements, not evidence of completion in this snapshot. |
| Short overview; numbered packages with exact files, acceptance and tests; risks, checklist and handoff | Overview; packages 1–7 | Documents exist and links resolve. Substantially covered. |
| Three independent CLI proposals, selection and three fresh refinements | Overview; linked research decision; panel evidence | Three proposals, selection rationale and three refinements are recorded. **Pending:** supplied snapshot explicitly remains draft; outputs and final reviewed snapshot hash are not supplied. |
| No recursive review-gauntlet invocation | Brief’s instructions | Proposal/refinement record shows the prescribed process without recursive invocation. No invocation is proposed. |
| Rust workspace; package `beans`, binary `bn`; no Go-module migration | Packages 1, 2 and 5 | Names remain unchanged; Rust migration introduces no Go module or import rewrites. Covered. |
| Repoint current links, installer and updater defaults to `operatorworks/beans` | Package 1; package 7 checklist | All active tracked references and both defaults use the new location; metadata identifies the new repository. Covered. |
| No users, compatibility mechanisms, redirects, bridge releases, dual origins or flags | Overview; packages 1, 3 and 6 | One default origin; no compatibility branch, old-path allowance or flag. Covered. |
| Preserve updater interfaces and safety properties | Packages 1–2 | Schema, exact asset URL validation, checksum, smoke, failure preservation and atomic replacement remain intact. JSON verification interface needs grounding below. |
| Consistent fixture migration with preserved provenance | Package 1 | Matching strings, encoded bytes and read-back values change together; original provenance remains identifiable; substitution documented; unrelated oracle values unchanged. Covered. |
| Guard includes JSONL; excludes only historical plan directory; avoids self-match | Package 1 | Exact CI block passes positive, negative, mixed-case, exclusion and command-error probes. Covered. |
| Document and verify every install path | Packages 2 and 4 | Latest, pinned, mirror, full-source and Cargo Git contracts pass their stated checks. **Gap:** Cargo Git’s prepublication verification gate is unclear. |
| Preserve override behavior and strict mirror-origin matching | Packages 1–2 and 4 | Unset/empty defaults select the new origin; explicit HTTPS/file bases work; mismatched manifests fail. Covered. |
| Four-platform release verification; native x86_64 proof; bounded local builds | Packages 2–4 and 7 | Four build/smoke targets pass; native proofs run on Linux x86_64; local heavy work uses four jobs. **Gap:** latest-install matrix exceeds the explicitly planned workflow coverage. |
| Recommend v0.5.1; update root version/lock together | Packages 3 and 6 | Available approved patch selected; root versions agree; locked checks pass; kernel version preserved. Covered. |
| Matt explicitly authorizes annotated tag push from merged main | Package 3, steps 2–6 | Approved version and immutable main SHA recorded; annotated tag peels to that SHA; authorization precedes publication. Covered. |
| Leave v0.3.0–v0.5.0 assets unchanged; support manifest installs from v0.5.1+ | Packages 1–3 and 6 | Historical assets/tags untouched; supported minimum documented; stale manifests never become rollback candidates. Covered. |
| Fresh reinstall both managed Linux installations, preserve backups, verify new-location self-update | Package 4 | Both architectures pass version, digest, path, no-update, real HTTPS replacement and UI checks; backups retained. Covered. |
| Distinguish immediate replacement evidence from future forward HTTPS upgrade | Overview; packages 2, 4 and 7 | File-tree forward upgrade and real HTTPS same-version replacement pass now; later forward HTTPS check has owner/trigger and remains explicitly deferred. Covered. |
| CI/settings audit, including visibility gaps | Package 3 | Effective restrictions and check names reviewed; unavailable organization policy attested or treated as an unresolved release gate. Covered. |
| Crew raw downloads: URL-only change, unchanged checksums | Package 5 | Both new URLs match existing sums; pinned tag and asset names remain unchanged. Covered as a separate follow-up. |
| External inventory, ownership and authorization boundaries | Package 5 | Target revisions/files verified before edits; outside-organization changes separately authorized; external completion does not block local release. Covered. |
| Preserve ensemble’s working Go pin; accurately report experiments | Package 5; research evidence | Pin/imports remain unchanged; successful builds, warmed-cache limits and timeout are distinguished; no future availability claim. Covered. |
| Shared documentation follow-ups; hub untouched | Packages 5 and 7 | Document owners verify unavailable source lines; no hub changes. Handoff wording needs correction below. |
| Recovery without stale manifest fallback | Packages 3–4 | Local backup restoration is available; release failure has an executable, authorized response. **Gap:** “stop new installs” lacks an operational mechanism. |

Findings follow in priority order.

1. **Blocking — package 2, install contracts and commands; package 3, release readiness: make Cargo Git verification a prepublication gate.**

   **Evidence/gap:** Package 2 describes Cargo Git as supported subject to isolated validation “during implementation.” Its concrete commands do not perform that validation. Package 4 places the tagged install check after publication.

   **Failure mode:** Documentation and the release can ship before establishing that this required install path works with the workspace dependency and claimed UI behavior.

   **Correction:** Before merge/release authorization, install from the published candidate commit using `--rev <candidate-sha>`, isolated installation/cache paths and an explicit version. Verify package/bin selection, version, ordinary CLI behavior and the documented UI limitation. Retain the postrelease `--tag` check to verify the published reference. A failing prepublication check must be resolved or reported as missing required coverage, rather than first discovered after tagging.

2. **Blocking — package 7, issue tracking and evidence ownership: preserve the hub prohibition explicitly.**

   **Evidence/gap:** The handoff says to “use bn for future issue tracking, without manual hub commits,” while the request prohibits hub writes. Avoiding manual commits does not establish that tracking commands avoid writes. Several packages also require an “execution issue” without naming its permitted location.

   **Failure mode:** An implementer could interpret the handoff as permission to mutate the hub while recording checks or authorization.

   **Correction:** Name an allowed evidence location, such as the future implementation PR and CI artifacts once that work is authorized. State that mutating `bn` tracking commands and hub writes require separate authorization. Keep read-only `bn` use distinct.

3. **Improvement — package 2, JSON assertions; packages 3–4, release/installation checks: ground the CLI output contract before prescribing assertions.**

   **Evidence/gap:** The supplied `Outcome` exposes `latest`, `target`, `update_available` and `upgraded`. The plan additionally requires JSON fields for current version and canonical installed path. The CLI serializer is not supplied, so those fields and names are unverified.

   **Failure mode:** Verification may fail against nonexistent fields, or implementation may unnecessarily expand the public JSON interface to satisfy the plan.

   **Correction:** Add an initial inspection of `src/cli/upgrade.rs` and existing JSON tests. Record actual keys, types and version formatting. Assert existing JSON fields; verify executable path and current version separately where necessary. Change the serializer only if an explicit requirement demands it.

4. **Improvement — package 4 verification matrix versus package 2 workflow changes: reconcile latest-install coverage.**

   **Evidence/gap:** Package 4 promises the latest installer URL on every supported release platform in the workflow. The supplied workflow performs pinned installs on four platforms, while the latest-install check runs only in the Ubuntu promotion job. Package 2 does not explicitly expand that check.

   **Failure mode:** The acceptance checklist can claim a platform/path combination that the proposed workflow never executes.

   **Correction:** Either add a four-platform postpromotion latest-install check, or state the actual coverage precisely: four-platform pinned HTTPS installation/replacement, one workflow latest-install check, and latest installation on both managed Linux architectures. Do not mark the broader matrix passed without corresponding jobs.

5. **Improvement — package 3 recovery; package 6 operational risks: replace “stop new installs” with an actionable recovery state.**

   **Evidence/gap:** The plan correctly rejects stale releases as a working fallback, but does not explain how operators stop public latest downloads after the first new-location release has been promoted.

   **Failure mode:** A failed release leaves a public installation route available while the recovery instructions imply it has been stopped.

   **Correction:** Define the first-release failure response: halt managed rollout, restore local backups where needed, record the affected public route, and obtain authorization for any release metadata change or withdrawal. Explicitly state that installation availability remains impaired until a verified replacement exists; never treat fallback to a stale manifest as recovery.

6. **Improvement — overview readiness and package 7 planning completion: add one final plan-only completion gate.**

   **Evidence/gap:** The snapshot is still marked draft and leaves proposal/refinement evidence and the final reviewed snapshot hash pending. The branch/push definition lacks concrete verification steps.

   **Failure mode:** An incomplete or unreviewed plan, or unintended staged files, could be committed and reported as the completed deliverable.

   **Correction:** Before the authorized plan commit, verify the three proposals and three refinements, reconcile final findings, record the reviewed document revision, inspect the staged diff for plan-only scope and privacy, confirm branch/author, then push and verify that the remote branch contains the resulting commit. No product checks are required for this gate.
