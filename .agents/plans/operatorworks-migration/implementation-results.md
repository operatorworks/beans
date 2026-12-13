# Implementation verification

Authorized source migration to operatorworks/beans and root version 0.5.1 is implemented. The kernel version remains unchanged. No tag, release, PR, workflow dispatch, production hub access, other-repository change or managed-binary replacement was performed.

All Cargo builds used `CARGO_BUILD_JOBS=4`; Make invocations used `-j4`.

| Exact command / check | Result |
| --- | --- |
| `CARGO_BUILD_JOBS=4 cargo test --locked --test domain config_codec` | 11 passed, 0 failed |
| `CARGO_BUILD_JOBS=4 cargo test --locked --lib upgrade` | 14 passed, 0 failed; repeated after notice fixes and test cleanup |
| `CARGO_BUILD_JOBS=4 cargo test --locked --test native_cli upgrade` | 8 passed, 0 failed; repeated after log and banner fixes |
| `BN_VERSION=deadbeef CARGO_BUILD_JOBS=4 cargo test --locked --test native_cli upgrade` | 8 passed, 0 failed; repeated after fresh-log fixes |
| `CARGO_BUILD_JOBS=4 cargo test --locked --test update_check` | 3 passed, 0 failed after separation of startup-source coverage; originally 2 before the test split |
| `CARGO_BUILD_JOBS=4 make -j4 ci` | Six full successful runs. Final run: UI 83/83, Rust inventory 466/466, plan-loop 23/23, build-skill 18/18, distribution 29 passed / 1 optional ShellCheck skip. The first four runs had 465 native tests; the fifth had 466 native tests and the pre-consolidation 31-test distribution suite. Format, Clippy, locked metadata, release build and tidy-check passed. The final run gates the complete final source at 536c0f6. |
| `CARGO_BUILD_JOBS=4 make -j4 verify` | Three invocations: the final native inventory is 466 passed (earlier runs 465); exits 2 at toolchain qualification because the pinned Verus archive requires native Linux x86_64. No proof success is claimed on this Linux aarch64 execution platform. |
| `CARGO_BUILD_JOBS=4 make -j4 verify-kernel verify-codec-coupling verify-retry-coupling` | Stops at the same x86_64-only kernel prerequisite; exit 2. Separate coupling invocations below completed. |
| `CARGO_BUILD_JOBS=4 make -j4 verify-codec-coupling` | 13 production cases passed; parse-only negative control rejected |
| `CARGO_BUILD_JOBS=4 make -j4 verify-retry-coupling` | 4 production journeys passed; read-only negative control rejected |
| `python3 distribution/tests/run_tests.py` | Final 29 passed, 1 optional ShellCheck skip, 0 failures; earlier 30 passed before removing the redundant test. Repeated with tracing instrumentation disabled |
| `CARGO_BUILD_JOBS=4 make -j4 distribution-test` | Final 29 passed, 1 optional ShellCheck skip, 0 failures |
| Exact `repository-location-check` run block, extracted once per revision and byte-compared against workflow | 24 checks passed: ordinary doc, JSONL, mixed-case SSH, plan history, exact original export, sibling JSONL, similar filename, directory at exempt path, modified export, ordinary symlink, exempt-path symlink, plan symlink, UTF-16 working-tree encoding, generic retired-owner prose, Git error, checkout, index tracking/content/mode divergence, dedicated grep error, and similarly named plan siblings |
| Exact release package assertion block | 10 cases passed: matching package accepted; wrong repository, digest keys, schema number, asset URL, digest value, boolean schema, mismatched version rejected; single-quoted and commented installer defaults accepted |
| `CARGO_BUILD_JOBS=4 make -j4 release-build` then `BN_NO_UPDATE_CHECK=1 sh distribution/serve-check.sh bin/bn` | Complete embedded UI built and served successfully; repeated serve check passed after the final source CI build |
| Isolated Cargo Git installs from pushed candidates `30257b103d772bc7c1d292c79f7991d5e7ad1acf` and subsequent pushed candidates through `f5b26577ba7bcb8e1ddfd8ee0883d7910970f0d3` | All installed the locked root package; exact `bn v0.5.1`, offline help, expected placeholder UI rejection. The last minor cleanup changes only docs, workflow matching and a redundant distribution test; package metadata and production Rust behavior are unchanged. |
| Final verbatim release-doc candidate block, using `f5b26577ba7bcb8e1ddfd8ee0883d7910970f0d3` | Passed isolated install, version, offline help and placeholder-specific serve rejection |
| Exact README mirror block with relative mirror path | Passed fresh file-tree install; unset destination rejected and private HOME sentinel unchanged |
| Fail-fast version probe `(set -eu; test wrong = expected; true)` | Correctly returned nonzero |
| `git diff --check` | Passed throughout |

The isolated Cargo Git command was:

```sh
BN_VERSION=v0.5.1 CARGO_BUILD_JOBS=4 CARGO_HOME="$lab/cache" \
  CARGO_TARGET_DIR="$lab/target" cargo install --locked \
  --git https://github.com/operatorworks/beans.git --rev "$candidate" \
  --bin bn --root "$lab/root" beans
```

Only temporary install/cache/target directories were used. Version/help checks set `BN_NO_UPDATE_CHECK=1`; serve checks create disposable local hubs and remotes.

The old installer default test passed an intentionally broken empty-override expansion in a disposable copy (31 total, 1 optional skip). After fresh request logs were required, the same mutation failed the intended test. The old guard accepted a descendant of a directory at the exempt filename; the revised literal workflow block rejects it. Git grep skips symlink entries even with `--cached`; the inline supplementary scan checks their recorded target bytes. The regular scan uses `--cached` so working-tree encodings cannot hide tracked UTF-8 references.

The default-source native regression also passed with `CI=1` and an empty PATH containing no real curl/hash utilities.

The frozen export remains byte-for-byte unchanged at SHA-256 `8cbbe31c98e116007f4fe357023e5c1e14c4f439d873b8a789fee1be54bf2a39`; its original provenance entry is unchanged. A recursive comparison of config-codec JSON against the starting commit proved that only the remote substitutions changed, including encoded byte arrays; `source_sha`, `harness_sha256`, and all unrelated cases were preserved. Generated UI assets were removed and the committed placeholder restored.

The toolchain used was Rust 1.98.1 and Node 24.22.3.

Read-only repository settings audit: public repository, main default, push permission present, Actions enabled, both workflows active, default workflow permission read, PR approval disabled, zero repository rulesets/environments/Actions secrets/Dependabot secrets. Main branch protection, Pages, vulnerability-alerts and deprecated tag-protection endpoints returned 404; organization policy reads were denied. No settings changed. Existing main checks include `Rust product and verification (Linux)` and `ui`, with their reusable release-workflow counterparts; this does not claim successful checks for a future merged commit.

Deferred: native Linux x86_64 proof and merged-commit checks; release dry run; owner-authorized tag/publication; HTTPS smoke/promotion; all post-release live verification and managed reinstalls; forward HTTPS upgrade until a later authorized release; external follow-ups. None of those is marked passed by file-tree or same-version local tests.

The initial case-insensitive classification command was `rg -n -i 'mattsp|bean-counter|github.com/' README.md docs distribution tools/verification .github ui AGENTS.md CLAUDE.md tests/domain/config_codec.rs`. Dependency/sponsor URLs and unrelated bean-counter identifiers were preserved. The final tracked-content guard passes.
