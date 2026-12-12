# Read-only and disposable experiments actually run

Date: 2026-12-12. Product Rust tests, installed-binary replacement, release dispatch/publication and cross-repository writes were not performed. Existing repositories and hub were not mutated. The local managed binary was read with BN_NO_UPDATE_CHECK=1: it reports bn v0.5.0 on aarch64; the other managed installation remains user-reported pending postrelease operator verification. Scratch source/caches are outside this checkout and never committed.

## Ensemble Go dependency

Source: default-branch archive fetched through authenticated GitHub read API. Only the sanitized result and user-requested file inventory are retained here; private source and full logs stay in disposable scratch. Target go.mod selects go1.26.3; host Go was go1.26.0 and automatic toolchain selection succeeded. Every build used GOFLAGS=-mod=mod, GOMAXPROCS=4, `go build -p 4 ./...`; Go caches/GOPATH were scratch-local.

| Probe | Cache condition | Result |
| --- | --- | --- |
| Download exact historical Beans pseudo-version, default GOPROXY=https://proxy.golang.org,direct | Initially empty module cache | Exit 0 |
| Download exact historical Beans pseudo-version, GOPROXY=direct | Cache from default download | Exit 0, warmed result only |
| Build ensemble ./..., default GOPROXY | Same scratch cache, other dependencies downloaded as needed | Exit 0 |
| Build ensemble ./..., GOPROXY=direct | Warmed by full default build | Exit 0 |
| Download historical Beans pseudo-version, GOPROXY=direct | Separate initially empty module cache | Exit 0 |
| Full build ensemble ./..., GOPROXY=direct | Separate cache with only direct Beans/toolchain download prepared | Timed out after 240 seconds; no full-build conclusion |

The empty-cache direct download is independent evidence for the exact Go pin. A timed-out complete dependency fetch/build is not a failed Go compilation. The successful full default build and warmed-direct build establish that the inspected source can compile here with its existing pin. They do not establish runtime integration behavior, future source availability or all-uncached direct reproducibility. Preserve pin/imports; require a separately authorized dependency decision before rewriting them. No redirect behavior was probed or relied on.

## Public release and source checks

- GitHub repo metadata: public, main default, origin already points to operatorworks/beans. Base SHA is in brief.md.
- gh release list: v0.3.0, v0.4.0, v0.5.0; v0.5.0 latest.
- gh release download bn-manifest.json for each tag: every platform asset URL uses the retired owner. A later independent read-only probe also downloaded v0.3.0 bn-linux-aarch64 and bn-linux-x86_64 from the new repository; each SHA-256 matched the corresponding existing crew pin. Assets were not executed or installed.
- gh api commits/bb55b2aa: resolves bb55b2aa253a63cb18d8e4357ca8958d3fd5ad0b in new repository. This does not establish forge Docker build success.
- GitHub contents reads confirmed crew, forge, lotel and glurp exact line hits listed in package 5. Ensemble paths/lines were inventoried from scratch source. The no-reference claims for other targets remain user-supplied rather than comprehensive new scans.
- Settings endpoint results are recorded in package 3. No settings were changed.

## Panel preflight

The local cursor-agent alias resolved to a different CLI interface that lacks the helper's required flags. A compatible existing Cursor CLI installation was selected by prepending its bin directory to PATH; no installation, credentials or login state changed. The helper doctor then passed opus, sol and grok, using existing subscription login routes. Every invocation removed CLAUDE_CODE_OAUTH_TOKEN from its environment. Raw transport artifacts are retained locally and excluded from the plan commit; committed provenance omits absolute home paths and session identifiers. No API billing route was used.

## Final recurrence-guard audit

Unlike the initial inventory (which excluded JSONL per request), the final all-tracked-files search included them. It found nine exact retired-path references in seven historical fixture records. This is a real conflict with an only-plans-exempt guard, not a reason to add an undocumented allowance. The source fixture/provenance/import-test evidence and pending owner decision are recorded in fixture-guard-gap.md.
