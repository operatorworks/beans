# 4. Verify fresh installs and the installed updater

Prerequisite: authorized new release promoted successfully; v0.5.1 used below is the recommendation, substitute the approved tag consistently. Do not replace installed binaries during planning. Use disposable destinations for initial tests, and absolute executable paths throughout. Keep production hub untouched.

## Verification matrix

| Verification | Where | Expected result |
| --- | --- | --- |
| New latest install.sh URL | Disposable destination in Ubuntu promotion check; both managed Linux architectures afterward | `Installed bn v0.5.1 to <dest>/bn`; executable `--version` exactly `bn v0.5.1`, matching target/manifest digest |
| BN_INSTALL_VERSION=v0.5.1 | Separate disposable destination | Pinned manifest and binary match v0.5.1; no stale release pin |
| BN_RELEASE_BASE_URL=file:// mirror | Existing CI trees and a disposable post-release mirror using downloaded assets plus regenerated manifests | Installer latest/pin and real CLI replacement work; exact mirror-origin URLs and checksums accepted |
| cargo install --git new repository URL | Disposable `--root` and Cargo cache, Rust toolchain available | Package beans/bin bn installs, exact version with BN_VERSION override; document placeholder UI limitation; ordinary upgrade requires source rebuild for normal Cargo installations |
| make install | Disposable source checkout and CARGO_HOME with CARGO_BUILD_JOBS=4, Node 24 | Complete board/wiki embedded; serve-check passes; destination `$CARGO_HOME/bin/bn` |
| Managed Linux x86_64 reinstall | `$HOME/.local/bin/bn` on the x86_64 installation | Fresh new release, correct target, usable default-source update |
| Managed Linux aarch64 reinstall | `$HOME/.local/bin/bn` on the aarch64 installation | Same assertions with aarch64 target |

Four-platform HTTPS coverage is pinned installation/replacement, not latest installation on every platform. Latest is checked by the existing Ubuntu promotion job and both managed Linux reinstalls; no additional latest-platform matrix is claimed.

Every source/mirror test uses disposable paths; do not rewrite hub config or production Cargo caches just to run a check. Source build work remains on the current build machine (at most four jobs); cross-platform product validation belongs in release CI.

## Managed installations: run separately on each architecture

1. Resolve `$HOME/.local/bin/bn` canonically, verify it is outside cargo_bins and target/{debug,release}, verify PATH selects it, record existing version and SHA-256 locally. Preserve a unique non-overwritten backup outside the live name with `cp -f` only after checking the chosen backup path is unused. Keep its executable mode. Do not put machine paths, binary bytes or environment dumps into committed evidence. Existing installation is v0.5.0 per user; verify before action.
2. Before replacing anything, retry latest installer/manifest reads up to 12 times, 10 seconds apart (as promote does). Continue only once installer default_base is the new origin, manifest schema/tag equals 1/v0.5.1 and all asset URLs use the new origin. If the window expires, leave the live binary and backup untouched and investigate latest propagation; do not diagnose this as failed binary replacement. Download `https://github.com/operatorworks/beans/releases/latest/download/install.sh` to a temporary file and inspect its default base. Run it freshly with `BN_INSTALL_DIR="$HOME/.local/bin"`; do not invoke the existing binary's updater to migrate. Clear BN_RELEASE_BASE_URL for the production-origin check.
3. `"$HOME/.local/bin/bn" --version` must print `bn v0.5.1`. Verify SHA-256 against the manifest for this host's target, exact PATH resolution, and permissions.
4. `env -u BN_RELEASE_BASE_URL "$HOME/.local/bin/bn" upgrade --check --json` must exit 0: `current` and `latest` both v0.5.1, correct target, canonical installed path, `update_available=false`, `upgraded=false`. The source constant is new-origin and no override is present. Also inspect the new latest manifest's exact URLs; do not infer origin solely from the version banner.
5. `env -u BN_RELEASE_BASE_URL "$HOME/.local/bin/bn" upgrade` must exit 0 with `bn v0.5.1 is up to date`, preserving bytes. This proves the no-update path, not replacement.
6. Exercise a **real HTTPS replacement now** with `env -u BN_RELEASE_BASE_URL "$HOME/.local/bin/bn" upgrade --version v0.5.1 --force --json`. Expect exit 0, `upgraded=true`, `latest=v0.5.1`, same canonical path/target; same-version `update_available=false` is valid. Plain output would include `upgrading bn v0.5.1 -> v0.5.1`, `installed bn v0.5.1 at <path>` and the serve restart instruction. Verify version, digest and no staging files afterward. This matches the release workflow's actual download/checksum/smoke/rename operation; bytes may be identical because the release is the same.
7. For a **forward default upgrade**, do not cut a second release just for this test. CI package 2 proves a higher-version file-tree replacement without force. When a separately authorized next release exists, install v0.5.1 freshly into a disposable installer-style directory, clear the override, run `upgrade --check --json` (newer latest, update_available=true, upgraded=false), then default `upgrade --json` (upgraded=true, changed bytes/digest, newer version); run check again for no update. Record this forward HTTPS test as deferred until then, not as passed now.
8. Restart any running bn serve after replacement and verify the embedded UI with distribution/serve-check.sh against the intended binary. Preserve the old backup until version, checks, replacement, UI and ordinary CLI use all pass.

## Rollback

If verification fails, stop any affected serve process, restore the saved old executable with `cp -f` and its original permissions, verify its saved digest and version, and confirm PATH. The old binary is an emergency local rollback only; the migration strategy is a fresh install after fixing the new release. Keep the hub unchanged. Do not use v0.3.0–v0.5.0 manifest installs for rollback. After at least two working new-location releases exist, an authorized known-good v0.5.1+ pin can be installed or selected with upgrade --version. Never delete the backup before success is recorded.
