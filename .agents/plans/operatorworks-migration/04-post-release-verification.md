# 4. Verify fresh installs and the installed updater

Status: Pending. This entire live procedure remains unexecuted until an authorized compatible release is published and promoted. No production hub or managed binary was touched.

Prerequisite: authorized new release promoted successfully; v0.5.1 used below is the recommendation, substitute the approved tag consistently. Do not replace installed binaries during planning. Use disposable destinations for initial tests, and absolute executable paths throughout. Keep production hub untouched except for the final snapshot-only read described below.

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

Every source/mirror test uses disposable paths; do not rewrite hub config or production Cargo caches just to run a check. Source build work runs only on the Spark, where implementation sessions run (at most four jobs); cross-platform product validation belongs in release CI.

## Live Spark integration testing

This is a future execution procedure after authorized publication, not a report of tests run during planning. The Spark is the primary aarch64 integration host, already has the provider credentials and gh auth, and is where implementation sessions run. From the shared box use `ssh -o BatchMode=yes spark`, then `bash` on the Spark. Do not run the source builds on the box. Requirements: Git, curl, Python 3.11+, sha256sum, gh auth already usable, the pinned Rust toolchain and Node 24. Use at most four Cargo jobs. Do not dump auth status, environment, credential files, remote URLs or hub contents. Never enable shell tracing or put tokens in commands, URLs, logs or committed files. Use existing credential helpers; do not copy credentials into the lab.

Run the following blocks in one Bash session. All paths are disposable except the explicitly identified read-only real hub. `TAG` is the approved published release (v0.5.1 recommended); these initial steps require that tag to be latest. On a later rerun use the then-approved latest tag here and use v0.5.1 as the older tag in the forward test. Only versions, digests and pass/fail summaries may enter evidence. Raw JSON/path assertions stay in memory; command output containing machine paths or private hub data is discarded. No raw build/hub/SSH logs are retained. Failures stop the session; record only the failed check label after inspection without exposing credentials.

### Prepare and verify the actual release assets

```bash
set -euo pipefail
umask 077
unset BN_RELEASE_BASE_URL BN_INSTALL_VERSION
export CARGO_BUILD_JOBS=4
TAG=v0.5.1
BASE=https://github.com/operatorworks/beans/releases
LAB=$(mktemp -d)
cd "$LAB"
case $(uname -m) in aarch64|arm64) TARGET=linux-aarch64;; x86_64) TARGET=linux-x86_64;; *) exit 1;; esac
export LAB TARGET TAG BASE
EVIDENCE="$LAB/evidence.txt"
curl -q -fsSL --proto '=https' --proto-redir '=https' --retry 3 \
  "$BASE/latest/download/install.sh" -o "$LAB/install.sh"
curl -q -fsSL --proto '=https' --proto-redir '=https' --retry 3 \
  "$BASE/latest/download/bn-manifest.json" -o "$LAB/latest.json"
curl -q -fsSL --proto '=https' --proto-redir '=https' --retry 3 \
  "$BASE/download/$TAG/bn-manifest.json" -o "$LAB/release.json"
python3 - <<'PY'
import json, os
from pathlib import Path
p=Path(os.environ['LAB']); base=os.environ['BASE']; tag=os.environ['TAG']
m=json.loads((p/'release.json').read_text())
assert json.loads((p/'latest.json').read_text()) == m
assert m['schema']==1 and m['tag']==tag and m['version']==tag[1:]
assert set(m['assets'])=={'linux-aarch64','linux-x86_64','macos-aarch64','macos-x86_64'}
assert all(u==f'{base}/download/{tag}/bn-{t}' for t,u in m['assets'].items())
assert f'default_base="{base}"' in (p/'install.sh').read_text()
print('PASS release origin/version')
PY
mkdir -p "$LAB/assets"
for target in linux-x86_64 linux-aarch64 macos-x86_64 macos-aarch64; do
  curl -q -fsSL --proto '=https' --proto-redir '=https' --retry 3 \
    "$BASE/download/$TAG/bn-$target" -o "$LAB/assets/bn-$target"
done
cat > "$LAB/verify-digest.py" <<'PY'
import hashlib, json, sys
m=json.load(open(sys.argv[1])); target=sys.argv[2]
with open(sys.argv[3],'rb') as f: actual=hashlib.file_digest(f,'sha256').hexdigest()
assert actual==m['sha256'][target]
print('PASS release digest',m['tag'],actual)
PY
for target in linux-x86_64 linux-aarch64 macos-x86_64 macos-aarch64; do
  python3 "$LAB/verify-digest.py" "$LAB/release.json" "$target" \
    "$LAB/assets/bn-$target" >> "$EVIDENCE"
done
# JSON is consumed in memory; print no executable path or raw JSON.
cat > "$LAB/assert-upgrade.py" <<'PY'
import json, os, sys
r=json.load(sys.stdin)
current,latest,available,upgraded,path,target=sys.argv[1:]
assert r['current']==current and r['latest']==latest
assert r['update_available']==(available=='true')
assert r['upgraded']==(upgraded=='true')
assert r['path']==os.path.realpath(path) and r['target']==target
print('PASS upgrade',current,latest)
PY
printf 'PASS release preparation %s\n' "$TAG" >> "$EVIDENCE"
```

Expected: release-origin assertion and all four asset digest comparisons pass; evidence contains only versions, digests and pass/fail. If latest has not propagated, use the bounded package 4 managed-install retry window (12 attempts, 10 seconds apart), then stop without replacing anything if it still differs. Do not silently test a stale origin or force publication.

### Fresh install through each documented path

```bash
# 1. Latest install.sh URL, already fetched over HTTPS above.
BN_INSTALL_DIR="$LAB/latest" sh "$LAB/install.sh" >/dev/null 2>&1
# 2. Explicit release pin, independent destination.
BN_INSTALL_VERSION="$TAG" BN_INSTALL_DIR="$LAB/pinned" \
  sh "$LAB/install.sh" >/dev/null 2>&1
for name in latest pinned; do
  test "$("$LAB/$name/bn" --version)" = "bn $TAG"
  python3 "$LAB/verify-digest.py" "$LAB/release.json" "$TARGET" \
    "$LAB/$name/bn" >> "$EVIDENCE"
done
# Release-tagged source; this clone is only this repository.
git clone --quiet --branch "$TAG" --depth 1 \
  https://github.com/operatorworks/beans.git "$LAB/source" >/dev/null 2>&1
# 3. file:// mirror: preserve downloaded asset bytes, regenerate exact-origin manifests.
MIRROR="$LAB/mirror/releases"
mkdir -p "$MIRROR/download/$TAG" "$MIRROR/latest/download"
cp -f "$LAB/assets/"bn-* "$MIRROR/download/$TAG/"
python3 "$LAB/source/distribution/manifest.py" --tag "$TAG" \
  --base-url "file://$MIRROR" --dir "$MIRROR/download/$TAG" \
  --output "$MIRROR/download/$TAG/bn-manifest.json"
cp -f "$MIRROR/download/$TAG/bn-manifest.json" "$MIRROR/latest/download/"
BN_RELEASE_BASE_URL="file://$MIRROR" BN_INSTALL_DIR="$LAB/mirror-latest" \
  sh "$LAB/install.sh" >/dev/null 2>&1
BN_RELEASE_BASE_URL="file://$MIRROR" BN_INSTALL_VERSION="$TAG" \
  BN_INSTALL_DIR="$LAB/mirror-pinned" sh "$LAB/install.sh" >/dev/null 2>&1
for name in mirror-latest mirror-pinned; do
  test "$("$LAB/$name/bn" --version)" = "bn $TAG"
  python3 "$LAB/verify-digest.py" "$LAB/release.json" "$TARGET" \
    "$LAB/$name/bn" >> "$EVIDENCE"
done
# 4. cargo install --git, isolated Cargo cache, target and install root.
BN_VERSION="$TAG" CARGO_BUILD_JOBS=4 CARGO_HOME="$LAB/cargo-cache" \
  CARGO_TARGET_DIR="$LAB/cargo-target" cargo +1.98.1 install --locked \
  --git https://github.com/operatorworks/beans.git --tag "$TAG" \
  --bin bn --root "$LAB/cargo-root" beans >/dev/null 2>&1
# 5. make install, complete UI, separate Cargo cache and destination.
(cd "$LAB/source" && CARGO_HOME="$LAB/make-root" \
  CARGO_TARGET_DIR="$LAB/make-target" CARGO_BUILD_JOBS=4 \
  make install VERSION="$TAG" >/dev/null 2>&1)
for binary in "$LAB/cargo-root/bin/bn" "$LAB/make-root/bin/bn"; do
  test "$("$binary" --version)" = "bn $TAG"
  "$binary" --help >/dev/null 2>&1
  # Source builds need not equal release bytes; record their own digest only.
  printf 'PASS source install %s %s\n' "$TAG" \
    "$(sha256sum < "$binary" | awk '{print $1}')" >> "$EVIDENCE"
done
(cd "$LAB/source" && bash distribution/serve-check.sh \
  "$LAB/make-root/bin/bn" >/dev/null 2>&1)
printf 'PASS five install paths %s\n' "$TAG" >> "$EVIDENCE"
```

Expected installer output before suppression is `Installed bn v0.5.1 to <disposable-destination>/bn`; every installed binary prints `bn v0.5.1`. All installer bytes equal the published host-target digest. Cargo Git embeds the committed placeholder UI (CLI path); make install embeds the complete board/wiki and passes serve-check. Source builds have their own recorded SHA-256, not a false assertion of release reproducibility. The independently downloaded release assets are always digest-checked. Both source builds stay on Spark, never more than four Cargo jobs. Their ordinary maintenance path remains source rebuild; the explicit force checks below exercise real replacement only inside disposable roots.

### Real HTTPS upgrade check and pinned forced replacement

Run against every freshly installed executable, including both mirror variants and source installs. No mirror override is allowed. Save each original binary before replacement; the source-install digest may change to the release digest. Each replacement must pass checksum/smoke/rename and the final executable must match the actual release asset.

```bash
mkdir "$LAB/saved"
number=0
for binary in "$LAB/latest/bn" "$LAB/pinned/bn" \
  "$LAB/mirror-latest/bn" "$LAB/mirror-pinned/bn" \
  "$LAB/cargo-root/bin/bn" "$LAB/make-root/bin/bn"; do
  number=$((number+1))
  saved="$LAB/saved/bn-$number"
  test ! -e "$saved"
  cp -pf "$binary" "$saved"
  before=$(sha256sum < "$saved" | awk '{print $1}')
  env -u BN_RELEASE_BASE_URL "$binary" upgrade --check --json |
    python3 "$LAB/assert-upgrade.py" "$TAG" "$TAG" false false \
      "$binary" "$TARGET" >> "$EVIDENCE"
  test "$(sha256sum < "$binary" | awk '{print $1}')" = "$before"
  if ! env -u BN_RELEASE_BASE_URL "$binary" upgrade --version "$TAG" --force --json |
    python3 "$LAB/assert-upgrade.py" "$TAG" "$TAG" false true \
      "$binary" "$TARGET" >> "$EVIDENCE"; then
    cp -pf "$saved" "$binary"
    test "$(sha256sum < "$binary" | awk '{print $1}')" = "$before"
    exit 1
  fi
  test "$("$binary" --version)" = "bn $TAG"
  python3 "$LAB/verify-digest.py" "$LAB/release.json" "$TARGET" \
    "$binary" >> "$EVIDENCE"
  test -z "$(find "$(dirname "$binary")" -maxdepth 1 -name '.bn-upgrade-*' -print)"
done
```

Expected exit 0; check JSON has `current=latest=v0.5.1`, `update_available=false`, `upgraded=false`, correct canonical path and host target. Forced pin JSON has the same values except `upgraded=true`. Identical bytes for same-version release replacements are valid. A default no-update invocation is checked during managed reinstalls below. These checks cannot prove a forward upgrade.

### Real forward default upgrade when a later release exists

A real forward test needs two genuinely published, non-prerelease, new-origin releases for this target, both with working schema-1 manifests/assets: the older v0.5.1 and a strictly greater semantic version promoted as GitHub latest. It also needs outbound HTTPS and an older installed executable outside Cargo/build-owned directories. Changing BN_VERSION, a file mirror, a forced same-version install or an unpublished tag does not prove this. Only one release is planned. Ask Matt whether to authorize a tiny v0.5.2 solely for this test (separate version and merged-SHA approval); otherwise record **deferred**, owned by the implementation operator, triggered by the next authorized later release. Do not publish a second tag on assumption.

With the same `LAB`, helpers, `BASE` and `TARGET`, this block is runnable as soon as any later release is latest. It deliberately discovers latest rather than assuming v0.5.2:

```bash
OLD_TAG=v0.5.1
curl -q -fsSL --proto '=https' --proto-redir '=https' \
  "$BASE/latest/download/bn-manifest.json" -o "$LAB/forward.json"
NEW_TAG=$(python3 - "$LAB/forward.json" "$OLD_TAG" "$BASE" <<'PY'
import json,re,sys
m=json.load(open(sys.argv[1])); old=sys.argv[2]; base=sys.argv[3]
def version(t):
    assert re.fullmatch(r'v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)',t)
    return tuple(map(int,t[1:].split('.')))
assert m['schema']==1 and m['version']==m['tag'][1:]
assert version(m['tag'])>version(old)
assert all(u==f"{base}/download/{m['tag']}/bn-{t}" for t,u in m['assets'].items())
print(m['tag'])
PY
)
# Unique installer-style destination for each attempt; never an existing install.
FORWARD=$(mktemp -d "$LAB/forward.XXXXXX")
BN_INSTALL_VERSION="$OLD_TAG" BN_INSTALL_DIR="$FORWARD" \
  sh "$LAB/install.sh" >/dev/null 2>&1
test "$("$FORWARD/bn" --version)" = "bn $OLD_TAG"
test ! -e "$FORWARD/bn.saved"
cp -pf "$FORWARD/bn" "$FORWARD/bn.saved"
old_digest=$(sha256sum < "$FORWARD/bn.saved" | awk '{print $1}')
env -u BN_RELEASE_BASE_URL "$FORWARD/bn" upgrade --check --json |
  python3 "$LAB/assert-upgrade.py" "$OLD_TAG" "$NEW_TAG" true false \
    "$FORWARD/bn" "$TARGET" >> "$EVIDENCE"
test "$(sha256sum < "$FORWARD/bn" | awk '{print $1}')" = "$old_digest"
# No --version and no --force: actual default older-to-newer decision/replacement.
env -u BN_RELEASE_BASE_URL "$FORWARD/bn" upgrade --json |
  python3 "$LAB/assert-upgrade.py" "$OLD_TAG" "$NEW_TAG" true true \
    "$FORWARD/bn" "$TARGET" >> "$EVIDENCE"
test "$("$FORWARD/bn" --version)" = "bn $NEW_TAG"
python3 "$LAB/verify-digest.py" "$LAB/forward.json" "$TARGET" \
  "$FORWARD/bn" >> "$EVIDENCE"
test "$(sha256sum < "$FORWARD/bn" | awk '{print $1}')" != "$old_digest"
env -u BN_RELEASE_BASE_URL "$FORWARD/bn" upgrade --check --json |
  python3 "$LAB/assert-upgrade.py" "$NEW_TAG" "$NEW_TAG" false false \
    "$FORWARD/bn" "$TARGET" >> "$EVIDENCE"
```

Expected: check announces the newer latest without altering bytes; default upgrade reports `upgraded=true`, executes the newer version and matches its published digest; recheck reports no update. If latest changes mid-test, stop and repeat in a new disposable destination with a stable manifest. On any failure restore `bn.saved` with `cp -pf`, verify its saved digest/version, retain the lab until diagnosis, and record failure rather than forward-test success.

### Real hub reads and a local write/sync round trip

Use the fresh latest-installed binary by absolute path. Resolve the Spark's actual configured hub path privately using the existing `BEANS_HUB`/`BEANS_HOME` settings (the CLI path precedence is documented in docs/cli.md); do not print it or change production configuration. The default expression below follows that precedence. Run this block before altering those environment variables. Production `bn sync` is excluded because it can commit and push; the requested read-only real-hub check uses `list` only with `--no-fetch`. Doctor is present in the current CLI; on a future CLI without it, record an explicit skipped check after testing its help.

```bash
REAL_HUB=${BEANS_HUB:-${BEANS_HOME:-$HOME/.beans}/hub}
REAL_HUB=$(cd "$REAL_HUB" && pwd -P)
BN="$LAB/latest/bn"
"$BN" --help >/dev/null 2>&1
# Clone actual hub data locally, without sharing hardlinks or contacting its remote.
git clone --quiet --no-hardlinks "$REAL_HUB" "$LAB/hub-clone" >/dev/null 2>&1
# Keep tracking refs for bn status, but disable both fetch and push transport.
git -C "$LAB/hub-clone" remote set-url origin "$LAB/disabled-remote"
git -C "$LAB/hub-clone" remote set-url --push origin "$LAB/disabled-remote"
mkdir -p "$LAB/read-home"
read_bn() {
  env -u BN_CONFIG -u BEANS_PROJECT BEANS_HOME="$LAB/read-home" \
    BEANS_HUB="$LAB/hub-clone" "$BN" --no-fetch --project beans "$@"
}
read_bn doctor >/dev/null 2>&1
read_bn project show beans >/dev/null 2>&1
read_bn --json status | python3 -c \
  'import json,sys; r=json.load(sys.stdin); assert r["project"]=="beans" and r["resolution"]=="resolved"'
# Avoid printing issue titles/bodies; keep IDs and data only in memory.
issue_id=$(read_bn --json list --limit 1 | python3 -c \
  'import json,sys; rows=json.load(sys.stdin); assert rows; print(rows[0]["id"])')
read_bn show "$issue_id" >/dev/null 2>&1
read_bn ready >/dev/null 2>&1
test -z "$(git -C "$LAB/hub-clone" status --porcelain)"
printf 'PASS cloned hub reads %s\n' "$TAG" >> "$EVIDENCE"
# All writes below target a new local-only bare remote, never production.
git init --quiet --bare --initial-branch=main "$LAB/local.git"
git clone --quiet "$LAB/local.git" "$LAB/write-hub" >/dev/null 2>&1
git -C "$LAB/write-hub" config user.name 'Integration Test'
git -C "$LAB/write-hub" config user.email 'integration@example.invalid'
git -C "$LAB/write-hub" commit --quiet --allow-empty -m 'Initialize disposable hub'
git -C "$LAB/write-hub" push --quiet origin main >/dev/null 2>&1
mkdir "$LAB/write-home"
write_bn() {
  env -u BN_CONFIG -u BEANS_PROJECT BEANS_HOME="$LAB/write-home" \
    BEANS_HUB="$LAB/write-hub" "$BN" --branch main --actor 'Integration Test' "$@"
}
write_bn project create integration >/dev/null 2>&1
created=$(write_bn --project integration create 'Disposable integration issue' --silent)
write_bn --project integration show "$created" >/dev/null 2>&1
write_bn --json sync | python3 -c \
  'import json,sys; r=json.load(sys.stdin); assert r["synced"] and r["status"]["ahead"]==0 and r["status"]["behind"]==0'
test "$(git -C "$LAB/write-hub" rev-parse HEAD)" = \
  "$(git --git-dir="$LAB/local.git" rev-parse refs/heads/main)"
git clone --quiet "$LAB/local.git" "$LAB/verify-hub" >/dev/null 2>&1
env -u BN_CONFIG -u BEANS_PROJECT BEANS_HOME="$LAB/write-home" \
  BEANS_HUB="$LAB/verify-hub" "$BN" --no-fetch --project integration \
  show "$created" >/dev/null 2>&1
printf 'PASS local hub create/sync/verify %s\n' "$TAG" >> "$EVIDENCE"
# Finally read the Spark's real configured hub, with its normal config unchanged.
# --no-fetch prevents refresh; list is snapshot-only and never pushes.
"$BN" --hub "$REAL_HUB" --no-fetch --project beans list --limit 1 >/dev/null 2>&1
printf 'PASS real hub read %s\n' "$TAG" >> "$EVIDENCE"
```

Expected: doctor succeeds, project resolution is `beans`/`resolved`, list/show/ready succeed against the cloned hub without changing tracked data, and the local issue survives sync and a second clone with ahead/behind zero. Only the disposable local remote receives pushes. The final real-hub list exits 0. If doctor discovers pre-existing hub defects, record failure separately and investigate privately; do not repair production data to make the test pass. Never retain raw hub JSON or Git remote/config output in evidence.

### Secondary x86_64 box check and failure handling

On the box, rerun only release preparation, latest/pinned/file-mirror fresh installs and the real HTTPS check/forced replacement for those disposable release binaries, using `TARGET=linux-x86_64`; in the fresh-install block run the tagged source clone and manifest commands but skip the two heavy source build commands and source serve-check. Run the HTTPS loop with only latest, pinned, mirror-latest and mirror-pinned binaries. Skip the Cargo Git and make build blocks on the box. Run the forward block there too once a later release exists. Its version/digest assertions are identical; the primary five-path source/install and hub integration evidence comes from Spark. Then execute managed reinstall/rollback below on each host. aarch64 integration does not replace native Linux x86_64 proof/coupling in CI.

Any failed assertion stops acceptance. Keep the saved binary until all applicable checks pass. For a replaced disposable executable, restore the matching `$LAB/saved/bn-<number>` with `cp -pf`, verify the saved SHA-256 and version, and retry in a new destination after diagnosis. For managed installs use their separately saved old binary and the rollback below. Do not change production hub configuration or run a production mutation/sync as recovery. Retain only sanitized versions, digests and pass/fail evidence; do not commit lab files. Once success and rollback readiness are recorded, remove only the operator-confirmed disposable lab directory with `rm -rf "$LAB"`.

## Managed installations: run separately on each architecture

1. Resolve `$HOME/.local/bin/bn` canonically, verify it is outside cargo_bins and target/{debug,release}, verify PATH selects it, record existing version and SHA-256 locally. Preserve a unique non-overwritten backup outside the live name with `cp -f` only after checking the chosen backup path is unused. Keep its executable mode. Do not put machine paths, binary bytes or environment dumps into committed evidence. Existing installation is v0.5.0 per user; verify before action.
2. Before replacing anything, retry latest installer/manifest reads up to 12 times, 10 seconds apart (as promote does). Continue only once installer default_base is the new origin, manifest schema/tag equals 1/v0.5.1 and all asset URLs use the new origin. If the window expires, leave the live binary and backup untouched and investigate latest propagation; do not diagnose this as failed binary replacement. Download `https://github.com/operatorworks/beans/releases/latest/download/install.sh` to a temporary file and inspect its default base. Run it freshly with `BN_INSTALL_DIR="$HOME/.local/bin"`; do not invoke the existing binary's updater to migrate. Clear BN_RELEASE_BASE_URL for the production-origin check.
3. `"$HOME/.local/bin/bn" --version` must print `bn v0.5.1`. Verify SHA-256 against the manifest for this host's target, exact PATH resolution, and permissions.
4. `env -u BN_RELEASE_BASE_URL "$HOME/.local/bin/bn" upgrade --check --json` must exit 0: `current` and `latest` both v0.5.1, correct target, canonical installed path, `update_available=false`, `upgraded=false`. The source constant is new-origin and no override is present. Also inspect the new latest manifest's exact URLs; do not infer origin solely from the version banner.
5. `env -u BN_RELEASE_BASE_URL "$HOME/.local/bin/bn" upgrade` must exit 0 with `bn v0.5.1 is up to date`, preserving bytes. This proves the no-update path, not replacement.
6. Exercise a **real HTTPS replacement now** with `env -u BN_RELEASE_BASE_URL "$HOME/.local/bin/bn" upgrade --version v0.5.1 --force --json`. Expect exit 0, `upgraded=true`, `latest=v0.5.1`, same canonical path/target; same-version `update_available=false` is valid. Plain output would include `upgrading bn v0.5.1 -> v0.5.1`, `installed bn v0.5.1 at <path>` and the serve restart instruction. Verify version, digest and no staging files afterward. This matches the release workflow's actual download/checksum/smoke/rename operation; bytes may be identical because the release is the same.
7. For a **forward default upgrade**, follow the runnable block in [Live Spark integration testing](#live-spark-integration-testing) when any later new-origin release is published. Ask Matt whether he wants a tiny separately authorized v0.5.2 solely for this proof; only v0.5.1 is currently planned. Until then, record deferred, with the implementation operator owning the next-release trigger. File-tree coverage and forced same-version HTTPS replacement are required now and are distinct evidence.
8. Restart any running bn serve after replacement and verify the embedded UI with distribution/serve-check.sh against the intended binary. Preserve the old backup until version, checks, replacement, UI and ordinary CLI use all pass.

## Rollback

If verification fails, stop any affected serve process, restore the saved old executable with `cp -f` and its original permissions, verify its saved digest and version, and confirm PATH. The old binary is an emergency local rollback only; the migration strategy is a fresh install after fixing the new release. Keep the hub unchanged. Do not use v0.3.0–v0.5.0 manifest installs for rollback. After at least two working new-location releases exist, an authorized known-good v0.5.1+ pin can be installed or selected with upgrade --version. Never delete the backup before success is recorded.
