The selected design can satisfy the constraints: direct repoint, independent installer and Rust defaults, strict schema-1 checks, one implementation-and-version merge, authorized `v0.5.1`, and no compatibility layer. The corrections below are local plan defects. No second architecture is required.

## Coverage map

| Requirement | Plan location | Acceptance | Coverage |
| --- | --- | --- | --- |
| Rust workspace `beans` / binary `bn` only; repoint links and both install/self-update defaults | 00; 01 | 07 item 1 | Partial: named files are listed; the required scan of `ui/`, `AGENTS.md`, `CLAUDE.md`, CI, `distribution/`, and `tools/verification/` is a review step with no checklist line that the scan was recorded |
| Planning scope: plan commit and push on `feat/operatorworks-migration` only; no implementation, release, PR, hub write, other-repo edit, or installed-binary replacement | 00; 07 session done | 07 session done | Covered |
| No users, no compatibility, no redirects, no bridge, dual origin, legacy manifest, or upgrade of old binaries | 00; 03; 04 steps 2–3; 06 | 07 items 4, 8 | Partial: docs say fresh install; checklist never states that old release assets, tags, and manifests stayed unmodified |
| Fresh reinstall of both managed Linux installs, backups kept, then new-location self-update | 04; 06 | 07 items 8–9 | Partial: same-version HTTPS `--force` and file-tree forward upgrade are specified; live `releases/latest` lag is not |
| Overview, numbered packages, files, tests, checklist, risks, handoff | 00–07 | 07 checklist | Covered in this snapshot |
| Three proposals, selection, three refinements | 00 points at `research/decision.md` | None | **Missing.** Status is still “refinement pending”; that record is not in this packet |
| Recommend `v0.5.1`; Matt authorizes annotated tag push from the approved merged `main` SHA | 03 steps 1–8; 06 | 07 item 6 | Partial: peeled tag type and SHA equality are in 03, not in the checklist |
| Leave `v0.3.0`–`v0.5.0` assets unchanged; document `v0.5.1+` manifest installs; no fallback to those manifests | 03; 04 rollback; 06 | 07 item 4 | Partial: minimum version is in the checklist; “do not retag, delete, or mark `v0.5.0` latest” is not |
| crew: URL-only change, same `v0.3.0` names and checksums | 05 | 07 item 10 | Covered |
| All install paths | 02 table; 04 matrix | 07 items 4, 8 | Partial: `make install VERSION=v0.5.1` does not match the shown Makefile |
| Inline CI guard, tracked JSONL included, only `.agents/plans/**` excluded, no allowance list | 01 | 07 item 2 | Partial: substitution note location collides with the guard (finding 2) |
| CI and settings audit; org denial is a gap, not proof of absence | 03 table; 06 | 07 item 5 | Partial: checklist accepts “reported”; it does not require org-owner attestation before tag |
| External follow-ups, authorization boundary, Go pin kept | 05; 06 | 07 item 10 | Covered. Compy/Op line numbers are an explicit evidence gap |
| Fixture samples moved mechanically; provenance kept; unrelated oracle rows not regenerated | 01 | 07 item 1 (“consistent config samples” only) | **Missing** encoded-byte agreement, hash procedure, and “unrelated cases unchanged” |
| `CARGO_BUILD_JOBS=4`; aarch64 may build; native proof stays Linux x86_64 CI | 02; 07 step 2 | 07 item 5 | Partial: the written Cargo selector does not run `bn` upgrade tests |
| Generated UI assets are not committed | 02; 07 step 2 | None | **Missing** from the checklist |
| Strict URL equality, checksum, smoke, atomic replace, failure preservation | 01; 02 item 1 | 07 item 3 | Partial: assertions are attached to a harness the shown sources do not contain |
| Forward default HTTPS upgrade waits for a later authorized release | 00; 02; 04 step 7; 06 | 07 item 9 | Covered |
| `publish=false`; no crates.io, Homebrew, Docker, or Go install path | 01; 02 | 07 item 4 | Covered |
| Notice default and cache-source behavior | 02 item 5 | None | **Missing** from the checklist |
| Curl shim for unset and empty `BN_RELEASE_BASE_URL` | 02 item 3 | None | **Missing** from the checklist. Empty-string handling is shown only in `notice.rs` |
| Dry run, six assets, four-platform smoke, promote, latest URL | 02 item 4; 03 steps 3–7 | 07 items 6–7 | Covered, with the JSON-contract gap below |
| Hub untouched; later issues go through `bn` | 01; 05; 07 | 07 session done | Covered |

## Findings

### 1. Blocking — upgrade tests are aimed at the wrong target and a harness the sources do not show

**Location:** 01 “Boundaries and acceptance”; 02 items 1–2 and “Commands and gates”; 07 steps 1–2.

**Evidence:** `Cargo.toml` has `[[bin]]` name `bn` and workspace member `crates/beans-kernel`. It has no `[lib]`. The only shown release tree is `tests/native/upgrade.rs` (`Releases`, `publish`, `command`), included from `tests/native_cli.rs`. The shown `src/upgrade/mod.rs` is the `run` implementation, not a fixture tree. `build.rs` sets `BN_VERSION` and also runs `git`, but the version-selection order is not in the excerpt. `ci.yml` invokes `make` without `BN_VERSION`.

**Failure mode:** `cargo test --locked --lib upgrade` either errors because `beans` has no library, or runs the kernel crate under that filter and never executes `bn` upgrade. Item 1 tells the agent to extend a file tree on `mod.rs`, which produces a second harness beside `tests/native/upgrade.rs`. `make ci` without a semver `BN_VERSION` can embed a non-comparable build id; `version::decide` then returns `Unknown` and the new unforced-upgrade assertion fails the full gate.

**Correction:** Point every upgrade journey at `tests/native/upgrade.rs`. Run `cargo test --locked --bin bn upgrade` and `cargo test --locked --test native_cli upgrade`. Keep manifest rejection tests where they already live. Export `BN_VERSION=v0.5.1` on those commands and on `make ci`. If the embedded version does not parse, fail that test with a precondition message. Assert a fixture tag greater than that embedded version.

### 2. Blocking — the codec edit collides with the oracle hashes and with the guard

**Location:** 01 fixture and guard sections; 07 item 1.

**Evidence:** `config-codec.json` records `source_sha` and `harness_sha256`. `tools/verification/native.py` treats expected-value corpora as immutable static oracles and does not regenerate them from a client. The supplement requires a mechanical edit of matching strings, encoded bytes, and read-back fields, with provenance preserved. Owner token `mattsp1290` is 10 bytes and `operatorworks` is 13, so each replaced URL changes the numeric UTF-8 array. The guard scans every tracked file outside `.agents/plans/**`, and 01 records the substitution in `docs/verification.md`. The shown `native.py` does not define how those two hashes are checked.

**Failure mode:** Updating `read_config` while leaving the byte array, or the reverse, fails `config_codec`. Leaving the hash fields unchanged fails the gate if they cover corpus bytes. Rewriting the corpus from a live encoder violates the oracle rule. Writing the contiguous old owner/repo path into `docs/verification.md` fails the new guard on an otherwise clean tree.

**Correction:** In the one affected encode case, replace both remote strings, the matching read-back strings, and the corresponding UTF-8 byte runs, including the two SSH and HTTPS beans URLs and the `exampleA` samples at `config_codec.rs:137,143`. Leave every other case byte-for-byte. Before editing, read the verifier’s definition of `source_sha` and `harness_sha256`. Recompute a hash only by that definition over the edited oracle, not by running `bn`. Record old and new digests in `docs/verification.md` with the owner and repository stored in separate fragments so the guard pattern never occurs. Add checklist lines for byte-array agreement, hash procedure, and unchanged unrelated cases.

### 3. Blocking — self-update acceptance requires a JSON shape the shown types do not establish

**Location:** 01 “no new public Rust types or flags”; 02 item 4; 04 steps 4–6; 07 item 9.

**Evidence:** `Outcome` is `pub(crate)` and contains `latest`, `target`, `update_available`, and `upgraded`. It has no `current` and no path. The only shown `--json` call is `upgrade --check --json` in `tests/native/upgrade.rs`. `run` sends human progress through `progress`, including `upgrading bn …`, `installed bn … at …`, and the serve restart line. `release_base` rejects a value that does not start with `https://` or `file://`. Empty `BN_RELEASE_BASE_URL` is ignored only in the shown `notice.rs` startup path. The installer parser is not in the excerpt.

**Failure mode:** Smoke and the managed check pass or fail on fields the CLI may not emit. An agent adds `--json` or new fields on the mutating command, which breaks the no-new-flag rule. One invocation is required both to print those progress lines and to satisfy `--json`. Empty `BN_RELEASE_BASE_URL` uses the default in notice checks and is rejected by `release_base` on the upgrade path, so the shim test fails or the tests diverge.

**Correction:** Read the existing upgrade serializer and assert only fields it already emits. Keep human progress assertions on the non-JSON command. Prove origin by the downloaded `v0.5.1` manifest: each asset URL equals `https://github.com/operatorworks/beans/releases/download/v0.5.1/bn-<target>`. Prove path, mode `0755`, digest, and absence of staging files from the filesystem. For the shim, define one contract for both clients: unset and empty `BN_RELEASE_BASE_URL` use the new default, matching the `notice.rs` filter, and change `install.sh` or the CLI only where they disagree. Add that contract to the checklist.

### 4. Improvement — `make install` is documented with a variable the Makefile does not use

**Location:** 02 install table. 04’s matrix does not use this variable.

**Evidence:** `install` depends on `ui-install`, `ui-build`, and `cargo install --locked --path . --force`. The shown Makefile has no `VERSION` input. `build.rs` consumes `BN_VERSION`.

**Failure mode:** Verification thinks `VERSION=v0.5.1` selected the release. The binary version is whatever the checked-out `Cargo.toml` and `BN_VERSION` already are. A wrong checkout still looks like it honored `VERSION`.

**Correction:** Document checkout of the authorized tag, then `CARGO_BUILD_JOBS=4 make install` with a disposable `CARGO_HOME`. State that the binary lands in `$CARGO_HOME/bin/bn`, that this path is Cargo-managed, and that ordinary `bn upgrade` refuses it unless `--force`. Keep the Cargo Git line’s `BN_VERSION` and `--tag v0.5.1`, and keep the placeholder-UI limitation.

### 5. Improvement — managed replacement has no latest-lag gate

**Location:** 04 steps 1–2. The promote job already retries `releases/latest` up to 12 times because it can lag.

**Evidence:** Promote’s own comment and loop. Step 2 downloads `releases/latest/download/install.sh` and installs into `$HOME/.local/bin` after the backup copy.

**Failure mode:** A lagging latest still serves the previous installer or manifest. The new `install.sh` then rejects the old manifest under exact URL checks, or the old installer still targets the retired host. The run is recorded as a failed migration. Rollback restores the backup even though the tag publish succeeded.

**Correction:** Before `mv` onto `$HOME/.local/bin/bn`, retry like promote. Continue only when the downloaded installer text shows the new default base and the latest manifest is schema 1, tag `v0.5.1`, and new-origin asset URLs. Apply the same wait on the x86_64 and aarch64 hosts. Confirm the resolved path is outside `cargo_bins` and `target/{debug,release}` before the unforced `upgrade` in step 5; `is_managed` returns an error for those paths even when the version is current.

### 6. Improvement — checklist omits gates that are already in the packages

**Location:** 07 checklist versus 01, 02, 03, and 05.

**Failure mode:** A later execution marks the checklist complete while generated UI files are committed, old GitHub releases are edited, the notice cache is untested, org ruleset visibility was denied, or `research/decision.md` never receives the three proposals and three refinements. 00 still says refinement is pending, while 07 step 1 starts implementation from “the reviewed plan.”

**Correction:** Add checklist lines for: recorded link scan; unmodified `v0.3.0`–`v0.5.0` assets and tags; no `v0.5.0` latest fallback; oracle substitution procedure; packaged `install.sh` default and manifest origins on the dry-run artifact; notice default and cache-source test; UI tree restored to committed `ui/dist/index.html`; org-owner attestation or an explicit release block; annotated tag object whose peeled commit is the approved SHA. Set the handoff start condition to the updated overview status, decision record, and snapshot hash.
