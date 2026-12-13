# Review dispositions

Counts below are raw report findings (repeats included): 75 found, 72 fixed, 3 dismissed. They are merged into 49 disposition groups: 46 fixed and 3 dismissed. Every successful historical report is retained, including partial/superseded panels; those are not claimed as completed panel approvals.

| Group | Finding | Disposition and evidence |
| --- | --- | --- |
| R01 | Fresh request evidence for every override case | Each iteration removes or uniquely names its request log; disposable installer mutation passed old tests and fails corrected tests. |
| R02 | Generic source build version must follow checkout | Removed fixed VERSION from generic source commands; retained a clearly tagged v0.5.1 example. |
| R03 | Execute --version after pinned native replacement | Native banner probe now passes --version and verifies bytes, mode, target/path and no staging files. |
| R04 | Exact-file exception must not cover descendants | Frozen export is required to be a validated regular tracked blob; directory and sibling probes fail. |
| R05 | Source changes must fetch immediately inside the TTL | Cache transition assertions require distinct new tags rather than accepting a silent None result. |
| R06 | Package schema/target key sets need explicit checking | Actual package block checks schema and both four-target maps; negative artifact probes reject divergence. |
| R07 | Git grep skips symlink target bytes | Inline Git metadata scan checks recorded symlink blob contents; ordinary and exempt-path symlink probes fail. |
| R08 | Failed source refresh must discard the previous notice | Retained a source-switch fetch returning None and asserted that the callback ran and no stale notice survived. |
| R09 | Scope the v0.5.1 minimum to official manifests | README/CLI/release language now distinguishes official historical manifests from regenerated exact-base mirrors. |
| R10 | Describe recognized Cargo path protection accurately | Docs qualify the heuristic and custom roots; rebuild source installs rather than promising universal ownership detection. |
| R11 | Installer header used a stale pin example | Header now uses v0.5.1. |
| R12 | Exercise real notice startup default selection | A private curl-shim process test covers actual startup with unset/empty overrides and private cache roots. |
| R13 | Validate packaged bytes against manifest digests | Package assertion computes SHA-256 over each actual packaged binary; digest-value corruption is rejected. |
| R14 | Latest URL needs compatible promotion before use | README states the promotion prerequisite and provides the source candidate path before the first promotion. |
| R15 | Populate both mirror manifest routes | README generates a pinned manifest and copies it to latest before the default mirror install; exact recipe passed. |
| R16 | Cargo Git candidate probe must be isolated and execute its own binary | Recipe uses disposable Cargo cache/target/root, absolute installed binary paths, offline version/help and placeholder-specific serve rejection. Version is parameterized. |
| R17 | Apply the four-job cap to documented source builds | All source-build commands are capped; duplicate local Cargo install sequence was removed. |
| R18 | Bind the frozen exception to its original content digest | Guard verifies the original provenance SHA-256 before granting the exact exception. |
| R19 | Require integer schema and version/tag agreement | Package checks reject boolean schema and mismatched version with the exact run block. |
| R20 | Require the frozen export to remain a regular tracked file | Guard rejects missing/nonregular/staged-symlink states; the real fixture stayed unchanged. Initial deletion-only dismissal was reconsidered after the symlink identity gap was established. |
| R21 | Scan canonical tracked bytes instead of checkout encodings | git grep uses --cached; a UTF-16LE working-tree-encoding probe detects the tracked UTF-8 reference. |
| R22 | Pinned installer should come from its own tag | README pinned download uses /download/v0.5.1/install.sh rather than the possibly stale latest route. |
| R23 | Mirror destination must be explicit | Recipe requires dest before installation; private HOME sentinel remained unchanged when dest was absent. |
| R24 | Candidate verification must fail fast | Verification runs in a set -eu subshell; a wrong-version probe exits nonzero before a successful help could mask it. |
| R25 | Old binaries need fresh installs; output examples use new-origin versions | README names fresh installer replacement for earlier compiled defaults; CLI output example is v0.5.1 to v0.5.2. |
| R26 | Clarify what injected BN_VERSION proves | Release docs explicitly distinguish installation/BN_VERSION embedding from the separate package-version release checks. |
| R27 | Make the candidate gate discoverable in the release checklist | Checklist links the candidate probe before tagging and the tagged repeat after publication. |
| R28 | Mirror file URL must use an absolute physical path | Recipe canonicalizes mirror with pwd -P; exact relative-path recipe successfully installs in a disposable root. |
| R29 | Validate the same index entry that the guard exempts | Guard checks stage-zero regular index mode and blob digest. Removed-index, staged-content and staged-mode probes reject working-tree/index mismatches. |
| R30 | Non-Unicode overrides must not fall back to GitHub in notices | One shared base_url_from_env function serves CLI and notices; invalid input is an explicit CLI error and a fail-open notice skip. Process tests prove no curl request. |
| R31 | Use one historical-plan exclusion rule across scans | One Git exclusion pathspec is passed to both ls-files and grep; Python no longer interprets a separate prefix rule. Nested and similarly named sibling probes pass/fail correctly. |
| R32 | Literal default audit should tolerate ordinary shell formatting | Regex supports single/double quotes, whitespace and an inline comment, and emits explicit assertion messages. Positive quoting/comment package probes pass. |
| R33 | Remove independent artifact checks as duplicated producer logic | DISMISSED: the user requires the package boundary gate. Producer tests on fixture inputs do not validate actual matrix artifacts; schema/target/digest checks before upload intentionally supply an independent oracle. Fixed schema 1/four platforms remain scope, and Adding a target documents every update site. |
| R34 | Offline source test should not require real curl or hash tools | Existing Releases fixture now separates private executable copy from publication. The exact default-source test passes with CI=1 and an empty tool PATH. |
| R35 | Keep cache identity tests opaque and readable | Cache unit uses short one/two/three identity keys; actual default selection remains in the separate process test. |
| R36 | Separate startup-source cases from hourly-cache cases | Dedicated startup_notice_uses_shared_default_source test owns its Temp/banner and module-level imports; update_check now has three tests. |
| R37 | Make full source installation one coherent journey | README presents one full make install command after checkout/toolchain requirements; separate build-only command and CLI-only Cargo Git recipe avoid redundant UI builds and divergent equivalent --path instructions. |
| R38 | Tagged repeat must not require an unused candidate SHA | Required SHA expansion is located only inside the --rev argument, so replacing that argument for the documented tagged repeat removes the prerequisite. |
| R39 | Place the config fixture caveat beside corpus provenance | Moved and named the config-codec example-substitution note next to the fixture/provenance introduction; original metadata remains unchanged. |
| R40 | Use one tag in the mirror recipe | TAG controls manifest tag, asset directory, output and latest copy; the updated exact recipe passes. |
| R41 | Remove repeated historical minimum and transition guidance | DISMISSED: v0.5.1 is a fixed historical compatibility boundary, not the current-version label. The plan expressly requires README/CLI/release coverage and safe rollback/recovery guidance; current prepromotion and fresh-install conditions are factual, and deleting them would reopen demonstrated correctness gaps. |
| R42 | Keep detailed install inventory/toolchain pins in one location | CLI and release docs now link to README installation instructions rather than repeating the full path/toolchain inventory; exact managed-path policy remains with the CLI flags. |
| R43 | Make empty override assignment explicit in the native case | Native shim test sets the empty environment value itself and removes it in the unset branch, independent of the command builder default. |
| R44 | State the official rollback boundary where --version is introduced | README and the CLI flag table specify known-good official v0.5.1+ rollback while generic mirror/tag semantics remain unchanged. |
| R45 | Avoid a redundant new-origin manifest test | The existing fields/digests test now uses the new official base; removed the separate echo-only URL test. Final distribution suite is 30 total, 29 pass and one optional skip. |
| R46 | Couple Cargo Git source tag and embedded version | README sets TAG once and uses it for BN_VERSION and --tag. |
| R47 | Automatically select candidate versus published-tag probe mode | DISMISSED: phase-specific --rev versus --tag selection is explicitly documented; README and package 4 already provide complete tagged commands. Implicit selection from missing/stale CANDIDATE_SHA adds phase state and still does not prevent the cited stale-SHA scenario. Only the candidate form is claimed executed; live tagged verification remains forbidden/pending. |
| R48 | Include target-triple Cargo build trees in ownership docs | CLI now names target/<target>/{debug,release} alongside ordinary target profiles, matching is_managed and its existing native test. |
| R49 | Scope uninstall text to the destination it actually names | README identifies the rm -f command as removal of the default installer copy, avoiding a promise to remove source/mirror installs elsewhere. |

The report index maps every raw finding to a group. Source commands and results are in implementation-results.md. Remaining dismissed items are R33, R41 and R47; no accepted finding is deferred.
