Focused constructive follow-up, fresh independent review. Do not use tools, delegate, edit or implement. Review the corrected selected plan against supplied request and source. Identify only remaining material findings with evidence, exact failure mode and smallest correction; otherwise say No material findings. Focus on test boundaries, prepublication install readiness, existing serializer/Make/override contracts, fixture provenance, guard/docs agreement and scope gates. Provider identities and earlier reviews are withheld. Draft status here is deliberate; final closure only adds panel provenance, status and reviewed-snapshot bookkeeping. No secrets, session IDs, home paths, machine identifiers or IPs. Keep under 1500 words.

# Privacy-redacted request and grounded evidence

# Migration planning brief

## Request and confirmed constraints
Plan only for operatorworks/beans: a Rust workspace, package beans, binary bn. Repoint all current links and install/self-update defaults to operatorworks/beans. No production implementation, releases, installed-binary replacement, PRs, other-repository edits, or hub writes. Commit only the plan on feat/operatorworks-migration and push. Author identity verified as Matt Spurlin (email verified locally, omitted here).

User supplied has_active_users=false, backward_compatibility_required=false, feature_flags=not-applicable (no flags). User correction dated 2026-12-11: old repository no longer exists; no outside users. No redirects are relied on. No compatibility mechanisms, bridge release, dual origins, old binaries upgrading, or legacy manifests. Fresh reinstall both managed Linux installations after a new release, preserve backups, then verify new-location self-update.

Required deliverable: short overview, numbered work packages with exact files/acceptance/tests, acceptance checklist and risks/open questions file, execution handoff, three independent proposals and refinement. Recommend v0.5.1, explicitly require Matt's authorization before annotated tag push from merged main. Existing v0.3.0-v0.5.0 manifests use old URLs; leave assets unchanged and document v0.5.1+ as supported manifest installs. crew's raw v0.3.0 downloads only require URL change and unchanged checksums. Include all install paths, guard, CI/settings audit and external follow-ups.

## Repository state
Base origin/main and HEAD: b9d3c8c (full SHA below). Requested branch already existed exactly at this commit and was current. Worktree and index initially clean, untracked inventory empty; no relevant dirty bytes to hash. Empty inventory SHA256 e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855. Origin already targets operatorworks/beans over SSH. No go.mod in current Rust workspace. Cargo version 0.5.0; publish=false.

## Instructions
Follow AGENTS.md and CLAUDE.md; plan-only overrides implementation gates. Hub is separate and user prohibits touching it. bn prime read. Generated UI assets must never be committed. Heavy verification runs on current Linux aarch64 machine with CARGO_BUILD_JOBS=4; proof runs require native Linux x86_64 CI. Existing implementation-plan skill requires three CLI proposals, selection, three fresh refinements; review-gauntlet is conditional and not called by this skill. Do not invoke it recursively.

## Verified external facts (GitHub read APIs, 2026-12-12)
operatorworks/beans is public, main is default, releases v0.3.0/v0.4.0/v0.5.0 with v0.5.0 latest. Downloaded each bn-manifest.json using gh release download and verified every asset points to old repository. Commit bb55b2aa253a63cb18d8e4357ca8958d3fd5ad0b resolves in new repository for forge's source pin. Actions enabled/all allowed, workflow default permission read, PR approval false; both workflows active. main branch protection absent (404), rulesets empty, environments empty, repository Actions/dependabot secret counts zero. Pages absent/has_pages=false. Vulnerability alerts disabled (404). Legacy tag-protection endpoint 404 inconclusive; rulesets empty. No settings changed; org-level secret coverage not yet established.

## Initial current reference inventory
README.md:24,60; distribution/install.sh:10; src/upgrade/mod.rs:23; docs/cli.md:254; docs/release.md:23,35; tests/domain/config_codec.rs:154,155; tests/fixtures/expected/config-codec.json:704,705. config_codec.rs:137,143 use mattsp1290/exampleA generic examples; retarget generic samples consistently to operatorworks/exampleA if chosen. bean-counter hits are historical rationale and generic identifiers, not repository locations; leave semantics alone. Case-insensitive github.com scan also covers ui/, AGENTS.md, CLAUDE.md, CI, distribution and tools/verification. Cargo.lock registry links and generic example remotes are unrelated. Do not ignore JSONL in proposed recurrence guard: exclude only .agents/plans/** and assemble forbidden owner/repo string to avoid self-match.

## External follow-ups (public file line numbers independently reverified via GitHub contents APIs; ensemble inventory from disposable archive)
operatorworks/crew .github/workflows/engine-fixtures.yml:51 and .github/workflows/integration-api.yml:148 raw pinned v0.3.0 downloads, URL only, preserve sums. switchboard/openpane/latchlane have no known references. Outside operatorworks require Matt authorization before changes: forge Dockerfile:5, docs/production-deployment.md:29, scripts/guest.py:28; lotel docs/issue-tracking.md:3; glurp docs/release.md:4. ensemble deploy/update-production.sh:46,70,517, go.mod:13, go.sum:295-296, internal/config/validate.go, internal/core/issue.go, internal/core/issue_alias_test.go, internal/tracker/postgres/adapter.go, internal/tracker/postgres/pipeline_spawn.go:12, internal/tracker/postgres/pipeline_spawn_integration_test.go:16, internal/tracker/postgres/pipeline_verdict.go:8, internal/tracker/postgres/pipeline_verdict_test.go:6, internal/tracker/postgres/workflow.go:4, internal/tracker/postgres/workflow_test.go:6, test/integration/e2e/pgtracker.go:52,76; docs/multi-repo-workspace-routing.md:131, docs/operations.md:915, docs/tracker-adapters.md:25,92, docs/idp-sandbox-runbook.md:46, docs/spec-deviations.md:249, docs/design/eino-pipeline-child-sub-bean-representation.md:21, docs/design/eino-pipeline-ready-for-review-parking.md:68. Go dependency uses old Go module github.com/mattsp1290/beans v0.1.2-0.20260627010006-41494f6ad0bb; do not mechanically rewrite imports to Rust main. Scratch experiments: go build -p 4 ./... passed with GOFLAGS=-mod=mod, GOPROXY=https://proxy.golang.org,direct; passed again with GOPROXY=direct using the warmed cache. Independent uncached direct go mod download of the exact pseudo-version also passed. An isolated direct full build is running; its result will be recorded before selection. Toolchain go1.26.3 was selected automatically from go.mod (host go1.26.0). Preserve the working Go pin/imports; do not promise future direct availability or change imports to Rust main. No old-path allowance or compatibility code is proposed for the Rust product. hub mentions historical only; dotfiles none. Shared agent documentation: /workspace/agent-cli-setup/tools.md, repo-toolchains.md, landr-research/Compy.md: doc updates for Compy/Op, no writes here. External tasks do not block local Rust migration; no external requests filed.


# Grounding supplement before selection

The isolated direct full ensemble build timed out at 240 seconds. The default-proxy and warmed-direct builds passed; independent empty-cache direct exact-module download passed. This changes no compatibility/rollout constraint or design criterion.

The config-codec corpus declares source_sha and harness_sha256, and tools/verification/native.py calls expected-value corpora immutable static oracles. The user explicitly requests migration of matching fixture examples. Therefore the planned change must preserve provenance, transform matching string/encoded-byte/read-back fields consistently, document a mechanical sample substitution, and never regenerate unrelated expected values from production output.

The proposal packet's source excerpts were grounded at the unchanged base. No user answer or hard constraint changed. The shared refinement packet contains this supplement and all final plan requirements.

# Read-only and disposable experiments actually run

Date: 2026-12-12. Product Rust tests, installed-binary replacement, release dispatch/publication and cross-repository writes were not performed. Existing repositories and hub were not mutated. Scratch source/caches are outside this checkout and never committed.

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
- gh release download bn-manifest.json for each tag: every platform asset URL uses the retired owner. Only manifest JSON was downloaded; raw asset checksums were not reverified during planning.
- gh api commits/bb55b2aa: resolves bb55b2aa253a63cb18d8e4357ca8958d3fd5ad0b in new repository. This does not establish forge Docker build success.
- GitHub contents reads confirmed crew, forge, lotel and glurp exact line hits listed in package 5. Ensemble paths/lines were inventoried from scratch source. The no-reference claims for other targets remain user-supplied rather than comprehensive new scans.
- Settings endpoint results are recorded in package 3. No settings were changed.

## Panel preflight

The local cursor-agent alias resolved to a different CLI interface that lacks the helper's required flags. A compatible existing Cursor CLI installation was selected by prepending its bin directory to PATH; no installation, credentials or login state changed. The helper doctor then passed opus, sol and grok, using existing subscription login routes. Every invocation removed CLAUDE_CODE_OAUTH_TOKEN from its environment. Raw transport artifacts are retained locally and excluded from the plan commit; committed provenance omits absolute home paths and session identifiers. No API billing route was used.

# Selected rationale (provider identities withheld)
Direct repoint, inline reusable-CI guard, same implementation/version preparation merge. Existing standalone installer and Rust default stay independently owned. Keep strict manifest validation and all safety properties. No standalone scanner or generated URL configuration. Preserve Go pin and require explicit release authorization.

## Source src/upgrade/mod.rs
```text
18: 
19: pub(crate) use install::cargo_bins;
20: use version::Decision;
21: 
22: pub(crate) const BASE_URL_ENV: &str = "BN_RELEASE_BASE_URL";
23: pub(crate) const DEFAULT_BASE_URL: &str = "https://github.com/mattsp1290/beans/releases";
24: pub(crate) const SMOKE_TIMEOUT: Duration = Duration::from_secs(10);
25: 
26: fn status_line(decision: Decision, current: &str, latest: &str) -> String {
27:     match decision {
28:         Decision::Upgrade => format!("bn {latest} is available (current {current})"),
29:         Decision::UpToDate => format!("bn {current} is up to date"),
30:         Decision::Unknown => {
31:             format!("cannot compare bn {current} with {latest}; run `bn upgrade --force`")
32:         }
33:     }
34: }
35: 
36: pub(crate) struct Request<'a> {
37:     /// The running build's `BN_VERSION`.
38:     pub(crate) current: &'a str,
39:     /// Canonical path of the binary to replace.
40:     pub(crate) exe: &'a Path,
41:     pub(crate) base_url: &'a str,
42:     pub(crate) cargo_bins: &'a [PathBuf],
43:     pub(crate) check: bool,
44:     pub(crate) force: bool,
45:     pub(crate) tag: Option<&'a str>,
46:     pub(crate) smoke_timeout: Duration,
47: }
48: 
49: #[derive(Debug)]
50: pub(crate) struct Outcome {
51:     pub(crate) latest: String,
52:     pub(crate) target: String,
53:     pub(crate) update_available: bool,
54:     pub(crate) upgraded: bool,
55: }
56: 
57: /// The whole command. `progress` receives each plain-output line as it happens.
58: pub(crate) fn run(request: &Request, progress: &dyn Fn(&str)) -> Result<Outcome, Error> {
59:     let Request { current, exe, .. } = *request;
60:     if let Some(dir) = exe.parent() {
61:         install::remove_stale_temps(dir);
62:     }
63:     if !request.check && !request.force && install::is_managed(exe, request.cargo_bins) {
64:         return Err(Error::from(format!(
65:             "{} was installed by Cargo or is a build tree binary; use `make install`, install with distribution/install.sh, or re-run with --force",
66:             exe.display()
67:         )));
68:     }
69:     let target = manifest::target()?;
70:     let base = manifest::release_base(request.base_url)?;
71:     let manifest_url = match request.tag {
72:         Some(tag) if version::parse_tag(tag).is_none() => {
73:             return Err(Error::from(format!(
74:                 "invalid release tag {tag}: expected vX.Y.Z"
75:             )));
76:         }
77:         Some(tag) => format!("{base}/download/{tag}/bn-manifest.json"),
78:         None => format!("{base}/latest/download/bn-manifest.json"),
79:     };
80:     let manifest = fetch::fetch_manifest(base, &manifest_url)?;
81:     let release = manifest::validate(&manifest, base, &target, request.tag)?;
82:     let decision = version::decide(current, release.version);
83:     let outcome = |upgraded| Outcome {
84:         latest: release.tag.clone(),
85:         target: target.clone(),
86:         update_available: decision != Decision::UpToDate,
87:         upgraded,
88:     };
89:     let status = status_line(decision, current, &release.tag);
90:     if request.check {
91:         progress(&status);
92:         return Ok(outcome(false));
93:     }
94:     if !request.force && request.tag.is_none() {
95:         match decision {
96:             Decision::Upgrade => {}
97:             Decision::UpToDate => {
98:                 progress(&status);
99:                 return Ok(outcome(false));
100:             }
101:             Decision::Unknown => return Err(Error::from(status)),
102:         }
103:     }
104:     progress(&format!("upgrading bn {current} -> {}", release.tag));
105:     install::install(&release, exe, base, request.smoke_timeout)?;
106:     progress(&format!(
107:         "installed bn {} at {}",
108:         release.tag,
109:         exe.display()
110:     ));
111:     progress("restart any running 'bn serve' to use the new version");
112:     Ok(outcome(true))
113: }
```

## Source src/upgrade/manifest.rs
```text
1: //! The schema 1 release manifest: which base URLs, targets and assets are
2: //! acceptable. `docs/release.md` holds the contract.
3: use super::{
4:     BASE_URL_ENV,
5:     version::{Version, parse_version},
6: };
7: use crate::domain::frontmatter::Error;
8: use std::collections::BTreeMap;
9: 
10: pub(super) fn target() -> Result<String, Error> {
11:     use std::env::consts::{ARCH, OS};
12:     if matches!(OS, "linux" | "macos") && matches!(ARCH, "x86_64" | "aarch64") {
13:         Ok(format!("{OS}-{ARCH}"))
14:     } else {
15:         Err(Error::from(format!("no release binary for {OS}-{ARCH}")))
16:     }
17: }
18: 
19: pub(super) fn release_base(raw: &str) -> Result<&str, Error> {
20:     let base = raw.trim_end_matches('/');
21:     if base.starts_with("https://") || base.starts_with("file://") {
22:         Ok(base)
23:     } else {
24:         Err(Error::from(format!(
25:             "{BASE_URL_ENV} must start with https:// or file://"
26:         )))
27:     }
28: }
29: 
30: #[derive(serde::Deserialize)]
31: struct Manifest {
32:     version: String,
33:     tag: String,
34:     assets: BTreeMap<String, String>,
35:     sha256: BTreeMap<String, String>,
36: }
37: 
38: #[derive(Debug)]
39: pub(super) struct Release {
40:     pub(super) tag: String,
41:     pub(super) version: Version,
42:     pub(super) url: String,
43:     pub(super) sha256: String,
44: }
45: 
46: /// Checks a schema 1 manifest and selects `target`. `requested` is the tag
47: /// given with `--version`.
48: pub(super) fn validate(
49:     raw: &[u8],
50:     base: &str,
51:     target: &str,
52:     requested: Option<&str>,
53: ) -> Result<Release, Error> {
54:     let invalid = |reason: &str| Error::from(format!("invalid release manifest: {reason}"));
55:     let json: serde_json::Value =
56:         serde_json::from_slice(raw).map_err(|e| invalid(&e.to_string()))?;
57:     if json["schema"] != 1 {
58:         return Err(Error::from("unsupported release manifest schema"));
59:     }
60:     let manifest: Manifest = serde_json::from_value(json).map_err(|e| invalid(&e.to_string()))?;
61:     let version = parse_version(&manifest.version).ok_or_else(|| invalid("version"))?;
62:     let tag = manifest.tag;
63:     if tag != format!("v{}", manifest.version) {
64:         return Err(invalid("tag does not match version"));
65:     }
66:     if requested.is_some_and(|requested| requested != tag) {
67:         return Err(invalid(&format!("it describes {tag}")));
68:     }
69:     if !manifest.assets.keys().eq(manifest.sha256.keys()) {
70:         return Err(invalid("assets and sha256 name different targets"));
71:     }
72:     let (Some(url), Some(sha256)) = (manifest.assets.get(target), manifest.sha256.get(target))
73:     else {
74:         return Err(Error::from(format!(
75:             "no release binary for {target} in {tag}"
76:         )));
77:     };
78:     if *url != format!("{base}/download/{tag}/bn-{target}") {
79:         return Err(invalid("asset URL is outside the release"));
80:     }
81:     let hex = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
82:     if sha256.len() != 64 || !sha256.bytes().all(hex) {
83:         return Err(invalid("sha256"));
84:     }
85:     Ok(Release {
86:         tag,
87:         version,
88:         url: url.clone(),
89:         sha256: sha256.clone(),
90:     })
91: }
92: 
```

## Source src/upgrade/fetch.rs
```text
1: //! Release downloads through a `curl` subprocess, so no TLS stack is linked.
2: use crate::domain::frontmatter::Error;
3: use std::{
4:     io::Read,
5:     path::Path,
6:     process::{Command, Stdio},
7: };
8: 
9: const MANIFEST_LIMIT: u64 = 64 * 1024;
10: 
11: fn curl(base: &str, max_time: &str) -> Command {
12:     let mut curl = Command::new("curl");
13:     // `-q` must come first: a user's ~/.curlrc could otherwise change the
14:     // output. `--globoff` keeps `{}` and `[]` in a URL literal. The time
15:     // bound covers every retry, not each attempt.
16:     curl.args(["-q", "-fsSL", "--globoff", "--connect-timeout", "10"])
17:         .args(["--retry", "3", "--retry-max-time", max_time])
18:         .args(["--max-time", max_time])
19:         .stdin(Stdio::null());
20:     if base.starts_with("https://") {
21:         curl.args(["--proto", "=https", "--proto-redir", "=https"]);
22:     }
23:     curl
24: }
25: 
26: fn curl_error(error: std::io::Error) -> Error {
27:     if error.kind() == std::io::ErrorKind::NotFound {
28:         Error::from("bn upgrade requires curl")
29:     } else {
30:         Error::from(format!("curl: {error}"))
31:     }
32: }
33: 
34: fn curl_failure(what: &str, url: &str, stderr: &[u8]) -> Error {
35:     let detail = String::from_utf8_lossy(stderr);
36:     Error::from(format!("could not fetch {what} {url}: {}", detail.trim()))
37: }
38: 
39: pub(super) fn fetch_manifest(base: &str, url: &str) -> Result<Vec<u8>, Error> {
40:     let mut child = curl(base, "20")
41:         .args(["--url", url])
42:         .stdout(Stdio::piped())
43:         .stderr(Stdio::piped())
44:         .spawn()
45:         .map_err(curl_error)?;
```

## Source src/upgrade/notice.rs
```text
115:     }
116:     let Ok(paths) = paths::default_paths(std::ffi::OsStr::new("")) else {
117:         return;
118:     };
119:     let base = std::env::var(super::BASE_URL_ENV)
120:         .ok()
121:         .filter(|s| !s.is_empty())
122:         .unwrap_or_else(|| super::DEFAULT_BASE_URL.into());
123:     let Ok(base) = manifest::release_base(&base) else {
124:         return;
125:     };
126:     let Ok(now) = SystemTime::now().duration_since(UNIX_EPOCH) else {
127:         return;
128:     };
129:     if let Some(message) = check(
130:         &paths.cache,
131:         base,
132:         env!("BN_VERSION"),
133:         now.as_secs(),
134:         || {
135:             let target = manifest::target().ok()?;
136:             let url = format!("{base}/latest/download/bn-manifest.json");
137:             let raw = fetch::fetch_notice_manifest(base, &url, &paths.cache).ok()?;
138:             manifest::validate(&raw, base, &target, None)
139:                 .ok()
140:                 .map(|release| release.tag)
141:         },
142:     ) {
143:         crate::gitops::diagnostics::message(message.into_bytes());
```

## Source src/upgrade/install.rs
```text
22: /// True for binaries owned by Cargo or sitting in a build tree: under one of
23: /// `cargo_bins`, or below `target/{debug,release}` with an optional target
24: /// triple in between.
25: pub(super) fn is_managed(exe: &Path, cargo_bins: &[PathBuf]) -> bool {
26:     if cargo_bins.iter().any(|bin| exe.starts_with(bin)) {
27:         return true;
28:     }
29:     let names: Vec<&OsStr> = exe
30:         .components()
31:         .filter_map(|component| match component {
32:             Component::Normal(name) => Some(name),
33:             _ => None,
34:         })
35:         .collect();
36:     let profile = |name: Option<&&OsStr>| name.is_some_and(|n| *n == "debug" || *n == "release");
37:     names.iter().enumerate().any(|(at, name)| {
38:         *name == "target" && (profile(names.get(at + 1)) || profile(names.get(at + 2)))
39:     })
40: }
41: 
42: pub(crate) fn cargo_bins() -> Vec<PathBuf> {
43:     let from = |name: &str, suffix: &str| {
44:         let root = std::env::var_os(name).filter(|value| !value.is_empty())?;
45:         let bin = PathBuf::from(root).join(suffix);
46:         Some(fs::canonicalize(&bin).unwrap_or(bin))
47:     };
48:     [from("CARGO_HOME", "bin"), from("HOME", ".cargo/bin")]
49:         .into_iter()
50:         .flatten()
51:         .collect()
52: }
53: 
54: pub(super) fn sha256_hex(path: &Path) -> Result<String, Error> {
55:     let mut file = fs::File::open(path).map_err(|e| path_error("open", path, e))?;
56:     let mut hasher = Sha256::new();
57:     let mut buffer = [0; 64 * 1024];
58:     loop {
59:         let read = file
60:             .read(&mut buffer)
61:             .map_err(|e| path_error("read", path, e))?;
62:         if read == 0 {
63:             break;
```

## Source tests/native_cli.rs
```text
1205: #[path = "native/review_regressions.rs"]
1206: mod review_regressions;
1207: #[path = "native/safety.rs"]
1208: mod safety;
1209: #[path = "native/upgrade.rs"]
1210: mod upgrade;
```

## Source distribution/install.sh
```text
1: #!/bin/sh
2: # Install the bn release binary into $BN_INSTALL_DIR (default $HOME/.local/bin).
3: #
4: # Environment:
5: #   BN_INSTALL_DIR        destination directory
6: #   BN_INSTALL_VERSION    release tag such as v0.3.0 (default: latest)
7: #   BN_RELEASE_BASE_URL   release base URL, https:// or file://
8: set -eu
9: 
10: default_base="https://github.com/mattsp1290/beans/releases"
11: tmp=
12: 
117:   if [ -n "$want" ]; then
118:     manifest_url="$base/download/$want/bn-manifest.json"
119:   else
120:     manifest_url="$base/latest/download/bn-manifest.json"
121:   fi
122:   manifest=$(fetch 20 "$manifest_url" -) || fail "could not download $manifest_url"
123: 
124:   [ "$(field '' schema)" = 1 ] || fail "unsupported manifest schema"
125:   version=$(field '' version)
126:   valid_tag "v$version" || fail "manifest has an invalid version"
127:   [ "$(field '' tag)" = "v$version" ] || fail "manifest tag does not match its version"
128:   if [ -n "$want" ] && [ "v$version" != "$want" ]; then
129:     fail "manifest version v$version does not match requested $want"
130:   fi
131:   url=$(field assets "$target")
132:   digest=$(field sha256 "$target")
133:   [ -n "$url" ] || fail "target $target not found in manifest"
134:   [ "$url" = "$base/download/v$version/bn-$target" ] || fail "unexpected asset URL for $target"
135:   case $digest in
136:     '' | *[!0-9a-f]*) fail "invalid sha256 for $target" ;;
137:   esac
138:   [ "${#digest}" -eq 64 ] || fail "invalid sha256 for $target"
139: 
140:   dir=${BN_INSTALL_DIR:-${HOME:?HOME is not set}/.local/bin}
141:   # Absolute and without trailing slashes, so it compares equal to PATH
142:   # entries and can never be read as an option.
143:   case $dir in
166:   if command -v timeout >/dev/null 2>&1; then
167:     reported=$(timeout 10 "$tmp" --version 2>/dev/null) ||
168:       fail "downloaded binary does not run on this system"
169:   else
170:     reported=$("$tmp" --version 2>/dev/null) || fail "downloaded binary does not run on this system"
171:   fi
172:   [ "$reported" = "bn v$version" ] || fail "downloaded binary reports '$reported', expected 'bn v$version'"
173: 
174:   mv -f "$tmp" "$dir/bn"
175:   tmp=
176: 
177:   if [ -t 1 ]; then
178:     printf '\033[32mInstalled\033[0m bn v%s to %s/bn\n' "$version" "$dir"
179:   else
180:     printf 'Installed bn v%s to %s/bn\n' "$version" "$dir"
181:   fi
182: 
183:   case ":$PATH:" in
184:     *":$dir:"*) ;;
185:     *)
```

## Source distribution/manifest.py
```text
43:         "schema": 1,
44:         "version": args.tag[1:],
45:         "tag": args.tag,
46:         "assets": {t: "%s/download/%s/bn-%s" % (base, args.tag, t) for t in TARGETS},
47:         "sha256": {t: digest(paths[t]) for t in TARGETS},
48:     }
49:     with open(args.output, "w", encoding="utf-8", newline="\n") as f:
50:         f.write(json.dumps(manifest, indent=2) + "\n")
51: 
52: 
53: if __name__ == "__main__":
54:     main()
```

## Source distribution/tests/run_tests.py
```text
130: 
131: class InstallerTests(TempCase):
132:     def setUp(self):
133:         super().setUp()
134:         self.target = host_target()
135:         self.releases = os.path.join(self.tmp, "releases")
136:         self.home = os.path.join(self.tmp, "home")
137:         self.dest = os.path.join(self.tmp, "dest")
138:         os.makedirs(self.home)
139:         self.base = "file://" + self.releases
140: 
141:     def release(self, tag, reported=None, latest=False, base=None):
142:         """Create binaries and manifest for tag; return the manifest path."""
143:         reported = reported or "bn " + tag
144:         bins = os.path.join(self.releases, "download", tag)
145:         for t in TARGETS:
146:             write_file(os.path.join(bins, "bn-" + t), fake_binary(reported), 0o755)
147:         place = os.path.join(self.releases, "latest/download" if latest else "download/" + tag)
148:         manifest = os.path.join(place, "bn-manifest.json")
149:         os.makedirs(place, exist_ok=True)
150:         r = run_manifest("--tag", tag, "--base-url", base or self.base, "--dir", bins, "--output", manifest)
151:         self.assertEqual(r.returncode, 0, r.stderr)
152:         return manifest
153: 
154:     def edit(self, manifest, fn):
155:         with open(manifest) as f:
156:             text = f.read()
157:         with open(manifest, "w") as f:
158:             f.write(fn(text))
159: 
160:     def env(self, **extra):
161:         env = {k: v for k, v in os.environ.items() if not k.startswith("BN_")}
162:         env["HOME"] = self.home
163:         env["BN_RELEASE_BASE_URL"] = self.base
164:         env.update(extra)
165:         return env
166: 
167:     def install(self, env=None, **extra):
168:         env = env if env is not None else self.env(BN_INSTALL_DIR=self.dest, **extra)
169:         return subprocess.run([SHELL, INSTALL], env=env, capture_output=True, text=True, timeout=60)
170: 
```

## Source tests/domain/config_codec.rs
```text
130:     assert!(error.contains("line"));
131: }
132: #[test]
133: fn load_project_config_reads_name_prefix_remotes() {
134:     use beans::domain::config::load_project_config;
135:     let work = TempDir::new();
136:     let path = work.0.join("beans.toml");
137:     std::fs::write(&path,b"name = \"exampleA\"\nprefix = \"exampleA\"\nremotes = [\"https://github.com/mattsp1290/exampleA\"]\n").unwrap();
138:     let cfg = load_project_config(&path).unwrap();
139:     assert_eq!(cfg.name, YamlString::from("exampleA"));
140:     assert_eq!(cfg.prefix, cfg.name);
141:     assert_eq!(
142:         cfg.remotes.unwrap(),
143:         [YamlString::from("https://github.com/mattsp1290/exampleA")]
144:     );
145: }
146: #[test]
147: fn encode_project_config_round_trip() {
148:     use beans::domain::config::load_project_config;
149:     let cfg = ProjectConfig {
150:         name: "beanCounter".into(),
151:         prefix: "bean-counter".into(),
152:         remotes: Some(
153:             [
154:                 "https://github.com/mattsp1290/beans",
155:                 "git@github.com:mattsp1290/beans.git",
156:             ]
157:             .map(YamlString::from)
158:             .to_vec(),
159:         ),
160:         workflow: WorkflowFile {
161:             statuses: Some(["open", "closed"].map(YamlString::from).to_vec()),
162:             default: "open".into(),
163:             ..WorkflowFile::default()
164:         },
165:     };
```

## Source tests/fixtures/expected/config-codec.json
```text
1: {
2:   "schema": "beans-config-codec-v1",
3:   "source_sha": "718726a580c19becd5fb57513be9e76fda40ea26",
4:   "harness_sha256": "05c204d45a5dc856255f087c4a9dac4001e0203b363ad0200003a1ce885763f9",
5:   "encodes": [
693:         111,
694:         112,
695:         101,
696:         110,
697:         34,
698:         10
699:       ],
700:       "read_config": {
701:         "name": "beanCounter",
702:         "prefix": "bean-counter",
703:         "remotes": [
704:           "https://github.com/mattsp1290/beans",
705:           "git@github.com:mattsp1290/beans.git"
706:         ],
707:         "workflow": {
708:           "active": null,
709:           "default": "open",
710:           "statuses": [
711:             "open",
712:             "closed"
713:           ],
714:           "terminal": null,
```

## Source tools/verification/native.py
```text
1: #!/usr/bin/env python3
2: """Execute permanent native Rust tests and record their compiled suite inventory.
3: 
4: The expected-value corpora are immutable static oracles with recorded provenance;
5: this gate never builds, launches, or reads an executable reference client.
6: """
```

## Source .github/workflows/release.yml
```text
190:         with:
191:           pattern: bn-*
192:           path: release
193:           merge-multiple: true
194:       - name: Write the manifest and add the installer
195:         run: |
196:           python3 -S distribution/manifest.py --tag "$BN_VERSION" \
197:             --base-url "https://github.com/$GITHUB_REPOSITORY/releases" \
198:             --dir release --output release/bn-manifest.json
199:           cp -f distribution/install.sh release/install.sh
200:           ls -l release
201:           cat release/bn-manifest.json
202:       - uses: actions/upload-artifact@v7
203:         with:
204:           name: release-assets
205:           path: release
206:           if-no-files-found: error
207: 
208:   publish:
209:     name: Publish the prerelease
258:           - name: macos-aarch64
259:             runner: macos-15
260:           # `arch` makes `uname -m` report x86_64 to the installer.
261:           - name: macos-x86_64
262:             runner: macos-15
263:             exec: arch -x86_64
264:     runs-on: ${{ matrix.runner }}
265:     timeout-minutes: 10
266:     env:
267:       EXEC: ${{ matrix.exec }}
268:     steps:
269:       - uses: actions/checkout@v7
270:       - name: Install the pinned prerelease over HTTPS
271:         run: |
272:           BN="$RUNNER_TEMP/pinned/bn"
273:           echo "BN=$BN" >>"$GITHUB_ENV"
274:           curl -fsSL "https://github.com/$GITHUB_REPOSITORY/releases/download/$BN_VERSION/install.sh" |
275:             BN_INSTALL_VERSION="$BN_VERSION" BN_INSTALL_DIR="$RUNNER_TEMP/pinned" $EXEC sh
276:           [ "$($EXEC "$BN" --version)" = "bn $BN_VERSION" ]
277:       - name: Upgrade the installed binary in place
278:         run: |
279:           $EXEC "$BN" upgrade --version "$BN_VERSION" --force
280:           [ "$($EXEC "$BN" --version)" = "bn $BN_VERSION" ]
281:       - name: Serve the embedded UI
282:         run: $EXEC sh distribution/serve-check.sh "$BN"
283: 
284:   promote:
285:     name: Promote to latest
286:     needs: smoke
287:     if: ${{ !cancelled() && github.event_name == 'push' && needs.smoke.result == 'success' }}
288:     runs-on: ubuntu-24.04
289:     timeout-minutes: 10
290:     permissions:
291:       contents: write
292:     env:
293:       GH_TOKEN: ${{ github.token }}
294:       GH_REPO: ${{ github.repository }}
295:     steps:
296:       # A re-run of a superseded tag must not move `latest` backwards.
297:       - name: Require that no newer release was published meanwhile
298:         run: |
299:           releases=$(gh release list --limit 1000 --json tagName,isDraft,isPrerelease)
300:           if ! jq -e --arg tag "$BN_VERSION" "$NO_NEWER_RELEASE" <<<"$releases" >/dev/null; then
301:             echo "::error::a release at or above $BN_VERSION is already published"
302:             exit 1
303:           fi
304:       - name: Mark the release as latest
305:         run: gh release edit "$BN_VERSION" --prerelease=false --latest
306:       - name: Install through the documented latest URL
307:         run: |
308:           BN="$RUNNER_TEMP/latest/bn"
309:           latest() {
310:             curl -fsSL "https://github.com/$GITHUB_REPOSITORY/releases/latest/download/install.sh" |
311:               BN_INSTALL_DIR="$RUNNER_TEMP/latest" sh &&
312:               [ "$("$BN" --version)" = "bn $BN_VERSION" ] &&
313:               "$BN" upgrade --check --json |
314:               jq -e --arg tag "$BN_VERSION" '.latest == $tag and .update_available == false'
315:           }
316:           # The latest redirect can lag the edit.
317:           for attempt in $(seq 1 12); do
318:             if latest; then
319:               exit 0
320:             fi
321:             echo "attempt $attempt: releases/latest does not serve $BN_VERSION yet"
322:             sleep 10
323:           done
324:           echo "::error::releases/latest never served $BN_VERSION"
325:           exit 1
```

## Source .github/workflows/ci.yml
```text
16: permissions:
17:   contents: read
18: 
19: jobs:
20:   rust:
21:     name: Rust product and verification (Linux)
22:     needs: ui
23:     runs-on: ubuntu-24.04
24:     timeout-minutes: 15
25:     steps:
26:       - uses: actions/checkout@v7
27:       - name: Download the built UI
28:         uses: actions/download-artifact@v8
29:         with:
30:           name: ui-dist
31:           path: ui/dist
32:       - name: Install the pinned compiler and checks
33:         run: rustup toolchain install 1.98.1 --profile minimal --component rustfmt --component clippy --component llvm-tools --component rustc-dev
34:       - name: Build and check the Rust product with the complete UI
35:         run: make build vet lint tidy-check skill-test distribution-test
36:       - name: Execute native safety, proofs and production coupling controls
37:         run: make verify
38:       - name: Preserve compiler coverage and coupling evidence
39:         if: always()
40:         uses: actions/upload-artifact@v7
```

## Source Cargo.toml
```text
1: [package]
2: name = "beans"
3: version = "0.5.0"
4: edition = "2024"
5: rust-version = "1.98.1"
6: publish = false
7: license = "MIT"
8: 
9: [[bin]]
10: name = "bn"
11: path = "src/main.rs"
12: 
13: [workspace]
14: members = ["crates/beans-kernel"]
15: exclude = ["tools/verification/probe"]
```

## Source Makefile
```text
38: ui-build:
39: 	cd ui && npm run build
40: 
41: # Recursive steps also preserve asset/build ordering under make -j.
42: ci:
43: 	$(MAKE) ui-install ui-test ui-check ui-build
44: 	$(MAKE) vet lint test build tidy-check skill-test distribution-test
45: 
46: release-build:
47: 	$(MAKE) ui-install ui-build
48: 	$(MAKE) build
49: 
50: # Build the complete UI before installing to Cargo's configured bin directory.
51: install:
52: 	$(MAKE) ui-install ui-build
53: 	cargo install --locked --path . --force
54: 
55: clean:
56: 	cargo clean
57: 	rm -rf $(BIN_DIR) ui/node_modules
58: 	find ui/dist -mindepth 1 ! -name index.html -delete
59: 	git restore -- ui/dist/index.html
60: 
61: skill-test:
62: 	python3 -S .agents/skills/bn-plan-loop/evals/run_tests.py
63: 	python3 -S .agents/skills/bn-build/evals/run_tests.py
64: 
65: distribution-test:
66: 	python3 -S distribution/tests/run_tests.py
```

## Source build.rs
```text
61:         });
62:     println!("cargo:rustc-env=BN_VERSION={version}");
63: }
64: 
65: fn git_output(args: &[&str]) -> Option<String> {
66:     std::process::Command::new("git")
67:         .args(args)
68:         .output()
69:         .ok()
70:         .filter(|o| o.status.success())
71:         .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
72:         .filter(|s| !s.is_empty())
73: }
```


## Additional and corrected grounding
The current local managed binary was read with automatic notices disabled and reports bn v0.5.0 on aarch64. Repository-wide searches found no executable consumer of source_sha/harness_sha256; preserve those original provenance values unchanged. The separate uncached-direct full Go build timed out at 240 seconds; successful default and warm-direct builds and separate uncached-direct exact-module download are accurately distinguished.

## Additional source src/lib.rs
```text
1: //! Native application boundaries built on the verified kernel and retained domain.
2: pub use beans_kernel as kernel;
3: pub mod cli;
4: pub mod domain;
5: pub mod gitops;
6: pub mod markdown;
7: pub mod ops;
8: pub mod server;
9: mod upgrade;
10: pub mod vault;
11: 
12: /// Native command dispatch.
13: pub fn run() -> std::process::ExitCode {
14:     upgrade::check_for_updates();
15:     if std::env::args_os().len() == 1 {
16:         println!("{}", cli::command().render_long_help());
```

## Additional source src/cli/upgrade.rs
```text
1: //! `bn upgrade` adapter: the environment and flags become one upgrade request.
2: use crate::{
3:     domain::frontmatter::Error,
4:     upgrade::{BASE_URL_ENV, DEFAULT_BASE_URL, Request, SMOKE_TIMEOUT, cargo_bins, run},
5: };
6: 
7: pub(super) fn execute(matches: &clap::ArgMatches, json: bool) -> Result<(), Error> {
8:     let exe = std::env::current_exe()
9:         .and_then(std::fs::canonicalize)
10:         .map_err(|e| Error::from(format!("cannot locate the running bn executable: {e}")))?;
11:     let base_url = match std::env::var(BASE_URL_ENV) {
12:         Ok(value) if !value.is_empty() => value,
13:         Ok(_) | Err(std::env::VarError::NotPresent) => DEFAULT_BASE_URL.to_owned(),
14:         Err(e) => return Err(Error::from(format!("{BASE_URL_ENV}: {e}"))),
15:     };
16:     let current = env!("BN_VERSION");
17:     let outcome = run(
18:         &Request {
19:             current,
20:             exe: &exe,
21:             base_url: &base_url,
22:             cargo_bins: &cargo_bins(),
23:             check: matches.get_flag("check"),
24:             force: matches.get_flag("force"),
25:             tag: matches.get_one::<String>("tag").map(String::as_str),
26:             smoke_timeout: SMOKE_TIMEOUT,
27:         },
28:         &|line| {
29:             if !json {
30:                 println!("{line}");
31:             }
32:         },
33:     )?;
34:     if json {
35:         println!(
36:             "{}",
37:             serde_json::json!({
38:                 "current": current,
39:                 "latest": outcome.latest,
40:                 "target": outcome.target,
41:                 "path": exe.to_string_lossy(),
42:                 "update_available": outcome.update_available,
43:                 "upgraded": outcome.upgraded,
44:             })
45:         );
46:     }
47:     Ok(())
48: }
```

## Additional source src/upgrade/mod.rs
```text
115: #[cfg(test)]
116: mod tests {
117:     use super::{
118:         install::{STALE_AFTER, TEMP_PREFIX, sha256_hex},
119:         manifest::{sample as manifest, target},
120:         *,
121:     };
122:     use std::{
123:         fs,
124:         os::unix::fs::PermissionsExt,
125:         process::Command,
126:         time::{Duration, Instant},
127:     };
128: 
129:     /// A `file://` release tree with one published release and an installed
130:     /// stand-in binary. The released "binary" is a shell script.
131:     struct Tree(PathBuf);
132: 
133:     impl Tree {
134:         const INSTALLED: &str = "installed stand-in\n";
135: 
136:         fn new(tag: &str, script: &str) -> Option<Self> {
137:             if Command::new("curl").arg("--version").output().is_err() {
138:                 assert!(std::env::var_os("CI").is_none(), "CI must provide curl");
139:                 eprintln!("skipping: curl is not on PATH");
140:                 return None;
141:             }
142:             let mut random = [0; 8];
175:         fn check(&self, current: &str) -> Outcome {
176:             self.request(current, true, SMOKE_TIMEOUT).unwrap()
177:         }
178:         fn request(&self, current: &str, check: bool, timeout: Duration) -> Result<Outcome, Error> {
179:             run(
180:                 &Request {
181:                     current,
182:                     exe: &self.exe(),
183:                     base_url: &self.base(),
184:                     cargo_bins: &[],
185:                     check,
186:                     force: false,
187:                     tag: None,
188:                     smoke_timeout: timeout,
189:                 },
190:                 &|_| {},
191:             )
192:         }
193:         fn unchanged(&self) -> bool {
194:             fs::read_to_string(self.exe()).unwrap() == Self::INSTALLED && self.temps().is_empty()
195:         }
196:         fn temps(&self) -> Vec<String> {
197:             fs::read_dir(self.0.join("install"))
198:                 .unwrap()
199:                 .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
200:                 .filter(|name| name.starts_with(TEMP_PREFIX))
201:                 .collect()
202:         }
203:     }
204: 
205:     impl Drop for Tree {
206:         fn drop(&mut self) {
207:             let _ = fs::remove_dir_all(&self.0);
208:         }
209:     }
210: 
211:     const RELEASED: &str = "#!/bin/sh\necho 'bn v9.9.9'\n";
212: 
213:     #[test]
214:     fn older_build_is_replaced_without_flags() {
215:         let Some(tree) = Tree::new("v9.9.9", RELEASED) else {
216:             return;
217:         };
218:         let outcome = tree.run("v0.0.1", SMOKE_TIMEOUT).unwrap();
219:         assert!(outcome.upgraded && outcome.update_available);
220:         assert_eq!(outcome.latest, "v9.9.9");
221:         assert_eq!(fs::read_to_string(tree.exe()).unwrap(), RELEASED);
222:         let mode = fs::metadata(tree.exe()).unwrap().permissions().mode();
223:         assert_eq!(mode & 0o777, 0o755);
224:         assert!(tree.temps().is_empty());
225:     }
226: 
227:     #[test]
228:     fn current_and_development_builds_stay_in_place() {
229:         let Some(tree) = Tree::new("v9.9.9", RELEASED) else {
230:             return;
231:         };
232:         for current in ["v9.9.9", "v9.9.9-3-gabc1234"] {
233:             let outcome = tree.run(current, SMOKE_TIMEOUT).unwrap();
234:             assert!(!outcome.upgraded && !outcome.update_available, "{current}");
235:             assert!(tree.unchanged(), "{current}");
236:         }
237:         let error = tree.run("dev", SMOKE_TIMEOUT).unwrap_err().to_string();
238:         assert!(error.contains("--force"), "{error}");
239:         assert!(tree.unchanged());
240:         // Reporting never fails on an incomparable build, and never installs.
241:         for (current, available) in [("dev", true), ("v0.0.1", true), ("v9.9.9", false)] {
242:             let outcome = tree.check(current);
243:             assert_eq!(outcome.update_available, available, "{current}");
244:             assert!(!outcome.upgraded && tree.unchanged(), "{current}");
```

## Additional source Makefile
```text
1: .NOTPARALLEL:
2: BIN_DIR := bin
3: BIN := $(BIN_DIR)/bn
4: CARGO_TARGET_DIR ?= target
5: VERSION ?= $(shell git describe --tags --match 'v*' --always --dirty 2>/dev/null || echo dev)
6: export CARGO_TARGET_DIR
7: export BN_VERSION = $(VERSION)
8: 
9: .PHONY: build test vet lint tidy-check ci release-build install clean ui-install ui-test ui-check ui-build verify-native verify-toolchain verify-kernel verify-codec-coupling verify-retry-coupling verify skill-test distribution-test
```

## Additional source build.rs
```text
49:     out.push_str("];\n");
50:     fs::write(
51:         Path::new(&env::var("OUT_DIR").unwrap()).join("assets.rs"),
52:         out,
53:     )
54:     .unwrap();
```

# Corrected numbered plan snapshot

## 00-overview.md

# Operatorworks migration

Status: Draft — panel selection/refinement pending. Implementation has not occurred.

Repoint bn's release origin and every active repository link to operatorworks/beans, then publish an explicitly authorized new patch release and freshly reinstall the two managed Linux binaries. Recommend v0.5.1. Existing binaries are replaced by fresh installs; no backward-compatibility work is planned.

## Application context

```json
{
  "application_context": {
    "has_active_users": false,
    "backward_compatibility_required": false,
    "feature_flags": "not-applicable",
    "confirmation_digest": "e79d5f9430f9c67489f279446e739ea122b0882d4b1f2bcc7c3c69dee9e99c9d",
    "confirmed_at": "2026-12-12T01:09:27Z"
  }
}
```

User-confirmed standing defaults and the explicit 2026-12-11 correction apply: no active outside users, no compatibility requirement, no feature flags. No redirects are relied on.

## Design and evidence

Change type: repository-location/configuration migration, release preparation and regression coverage. Affected areas: Rust upgrade/default notice origin, POSIX installer, docs, package metadata, config fixtures and GitHub workflows. Preserve schema 1 and strict asset validation. Current flow becomes: installer/upgrade default → new repository manifest → same-origin asset → checksum → executable smoke → atomic replacement. BN_RELEASE_BASE_URL continues to supply an explicit HTTPS or file mirror base.

Verified at origin/main b9d3c8c: current package version 0.5.0; no Go module; release package uses GITHUB_REPOSITORY; existing three release manifests still embed the old asset location. A new release is therefore mandatory. Leave those releases untouched and document v0.5.1+ as the manifest-install minimum. Managed x86_64 and aarch64 installations get fresh installers plus backups after publication.

Selected approach: direct repoint, an inline CI guard and one coherent implementation/version preparation merge, followed by separately authorized publication. This minimizes new layers while preserving strict validation. Selection and comparison: [research/decision.md](research/decision.md). Panel and final reviewed snapshot hash will be recorded after refinement. Research and actual isolated Go probes are distinct from product tests proposed for implementation. No heavyweight Rust builds are needed for planning.

## Scope and gates

This session changes only this plan directory, commits and pushes the requested branch. No implementation, PR, release, workflow dispatch, hub write, other-repository edit or installed-binary replacement. The future implementation can start after plan readiness. Tag push is blocked until Matt approves the version and merged main SHA. See [risks and decisions](06-risks-and-open-questions.md).

Local success is measurable: guard and existing suites pass; six new-release assets have new-origin URLs; release smoke/promotion pass; documented install paths work; both managed installs report the right version/target and exercise actual replacement. A forward default HTTPS upgrade is deferred to the next independently authorized release; file-tree forward-upgrade coverage and real same-version HTTPS replacement are required now.

## Document map

1. [Location and contracts](01-location-and-contracts.md): links, defaults, fixtures and recurrence guard.
2. [Install and upgrade verification](02-install-and-upgrade-verification.md): existing test extensions and documented install contracts.
3. [Release and settings](03-release-and-settings.md): read-only audit, version bump, dry run, authorization and tag checklist.
4. [Post-release verification](04-post-release-verification.md): matrix, fresh managed installs and rollback.
5. [External follow-ups](05-external-follow-ups.md): exact target files, owners and authorization boundaries.
6. [Risks/open questions](06-risks-and-open-questions.md): real remaining owner decisions and release gates.
7. [Execution handoff](07-execution-handoff.md): dependency order, acceptance checklist and deferred work.

## External request map

No requests were filed. Canonical future locations are each target's tracker/PRs, recorded by Op when authorized. operatorworks/crew is an existing raw-asset consumer; forge/lotel/glurp consume source, assets or links; ensemble consumes the historical Go API and currently builds with its unchanged pin. All are non-blocking for local packages 1–4. Package 5 lists source evidence, precise requests and unblock contracts. Outside-operatorworks edits require Matt's authorization. Shared agent document owners perform separate doc updates. No new repository is proposed.

## 01-location-and-contracts.md

# 1. Repoint the repository and protect the contract

Prerequisite: the reviewed plan and a clean implementation branch based on current main. No feature flags or compatibility layers.

## Changes

- Change README.md:24,60, distribution/install.sh:10 (`default_base`), src/upgrade/mod.rs:23 (`DEFAULT_BASE_URL`), docs/cli.md:254 and docs/release.md:23,35 to operatorworks/beans. Use v0.5.1 in current install and manifest examples. Add Cargo.toml `[package] repository = "https://github.com/operatorworks/beans"`; homepage is unnecessary duplication. Cargo package stays beans and executable stays bn.
- Retarget tests/domain/config_codec.rs:154,155 to the new HTTPS and SSH repository URLs. Retarget :137,143 generic examples to operatorworks/exampleA for consistency. Leave unrelated bean-counter identifiers and historical design rationale alone.
- Retarget the matching remote samples in tests/fixtures/expected/config-codec.json:704,705. Inspect the entire affected encode case: its config strings, encoded numeric UTF-8 byte array, decoded/read_config expectations, and any equivalent read case must agree. This is a mechanical example substitution, not regeneration from production output. A repository-wide search found no executable consumer of source_sha/harness_sha256; tests/domain/config_codec.rs reads test rows rather than enforcing those metadata hashes. Recheck before editing. Preserve both original provenance values byte-for-byte. Record the mechanical substitution in docs/verification.md alongside the corpus description (proposed note), using generic retired-owner wording and field names; keep any literal old/new mapping only in this historical plan directory so the new guard does not reject the note. Do not claim these modified rows are untouched original oracle bytes. Review the fixture diff and keep all unrelated cases unchanged.
- Review distribution/tests/run_tests.py, distribution/manifest.py, distribution/serve-check.sh, tools/verification/install.py, .github/workflows/ci.yml, .github/workflows/release.yml, AGENTS.md, CLAUDE.md, ui/ and all docs with case-insensitive searches for mattsp, bean-counter and github.com/. Their current functional release URLs use GITHUB_REPOSITORY or supplied bases; leave unrelated dependency URLs alone.

## Recurrence guard (proposed CI step in ci.yml)

Add a named source guard (`repository-location-check`, proposed) immediately after checkout, before expensive Rust checks in the existing rust job. Use explicit shell: bash. Scan every Git-tracked file, including JSONL fixtures, case-insensitively for the exact old owner/repository path; exclude only `.agents/plans/**`. Construct the search value from separate owner and repository strings so the guard does not match itself. Check both HTTPS and SSH forms (both contain the same owner/repository segment). Fail with file/line diagnostics when found; distinguish no matches (git grep exit 1) from command errors (exit greater than 1). Do not add old-path allowances or a new URL configuration layer.

Validate the command in a disposable Git repository containing a forbidden URL in a doc, a JSONL fixture, a mixed-case SSH URL, and a plan-history file. The first three must fail, the historical plan alone must pass, and an intentional Git command failure must fail. Save the CI run block verbatim to a disposable shell file once; compare its bytes with the literal workflow block and execute that same file in each disposable repository. Add a generically worded retired-owner documentation sample that must pass. This is a one-time local validation procedure, not a YAML parser or second implementation. Record these checks in the future implementation PR/CI artifacts once that work is authorized. No standalone scanner or custom YAML parser is needed. This exercises the guard without changing tracked product files. The production checkout must pass after replacements.

## Boundaries and acceptance

`src/cli/upgrade.rs` and `src/upgrade/notice.rs` already consume DEFAULT_BASE_URL and BN_RELEASE_BASE_URL. Preserve `Request`, schema 1, exact asset equality in manifest::validate, SHA-256, smoke-run and atomic replacement. No stored hub data changes; no hub writes. No new public Rust types or flags are required.

Run `CARGO_BUILD_JOBS=4 cargo test --locked --test domain config_codec`, `CARGO_BUILD_JOBS=4 cargo test --locked --lib upgrade` and `make distribution-test`. Existing strict manifest rejection tests must pass unchanged. Current active URLs and metadata resolve only to the new repository; historical plan text remains historical.

The guard intentionally lives in reusable CI rather than make ci. Run its exact block locally before merge as a separate source gate.

## 02-install-and-upgrade-verification.md

# 2. Prove install and self-update behavior

Depends on package 1. Extend existing fixtures and journeys; do not create a second updater or a duplicate test harness.

## Existing boundaries

Cargo automatically discovers src/lib.rs; it declares `mod upgrade` at line 9, so --lib upgrade is the correct existing flow-test target. `src/upgrade/mod.rs::run` selects latest or a pin, validates, decides, installs; `manifest.rs::validate` enforces exact asset URL equality; `install.rs` verifies and replaces; `notice.rs::startup` refreshes cached notices using the same base. `tests/native_cli.rs:1209` includes `tests/native/upgrade.rs`, which owns `Releases`, `publish`, `command`, and the actual CLI replacement journeys. `distribution/tests/run_tests.py` owns generated schema-1 file release trees and installer journeys.

## Changes and assertions

1. Extend the existing `src/upgrade/mod.rs::tests::older_build_is_replaced_without_flags` and its `Tree` helper, not a duplicate test harness. It already injects current=v0.0.1 and downloads/replaces a v9.9.9 file-tree release without flags. Add a pre-replacement check-only assertion and execute the resulting release asset for its exact version banner; retain its byte/mode/temp assertions. The adjacent `current_and_development_builds_stay_in_place` already covers same-version preservation. Continue asserting no leftover temporary files and failure preservation for corrupt hash, malformed/cross-origin manifest, smoke-version mismatch and unwritable destinations. Do not relax validation.
2. Extend `tests/native/upgrade.rs` through the existing inclusion in tests/native_cli.rs. Reuse `Releases` and its shell release asset for a real pinned `bn upgrade --version <fixture-tag> --json` replacement without --force; a pin intentionally does not depend on the embedded version being comparable. Assert check-only preserves bytes, then the pinned operation reports `upgraded=true`, matching latest/target/path, replaces bytes with the exact asset, mode 0755, exact `bn --version` afterward and no staging files. Existing forced replacement remains covered. Do not make normal `cargo test` or reusable CI depend on an explicitly injected BN_VERSION or skip a mandatory assertion. The no-force **default forward** decision/replacement proof belongs in the existing in-crate flow tests, where `Request.current` is injectable. This native pinned journey proves real curl/checksum/smoke/rename; release HTTPS smoke executes a real Rust release binary.

3. Extend the existing installer tests to assert new default_base and manifest generation at the new HTTPS location without network. In the existing native CLI and installer suites, use a private PATH curl substitute to record requests with BN_RELEASE_BASE_URL unset and empty; assert the new default manifest URL, no accidental override inheritance and unchanged destination on intentional transport failure. src/upgrade/fetch.rs uses Command::new("curl"), and install.sh also resolves curl through PATH. Do not let the shim make external calls. Use existing file trees for latest, BN_INSTALL_VERSION and trailing slash/BN_RELEASE_BASE_URL cases. Preserve the all-platform matrix and checksum/version failure cases. Tests should fail if defaults diverge or any supplied-base manifest differs from its base.
4. Retain the release workflow's four-platform HTTPS installer → real pinned --force replacement → version → embedded-UI serve checks. Assert `--json` replacement result `upgraded=true`, `latest==$BN_VERSION` and expected target, as well as the resulting version. Do not override BN_RELEASE_BASE_URL there: the checks must exercise the compiled default. The package job already emits URLs through GITHUB_REPOSITORY. Add an explicit package assertion that DEFAULT_BASE_URL and install.sh default_base both equal `https://github.com/operatorworks/beans/releases`, equal the GITHUB_REPOSITORY-derived base, and all four packaged asset URLs equal that base/tag/target. This catches divergence between generated manifests and compiled/installer defaults before publication. The existing src/cli/upgrade.rs serializer emits `current` (embedded version string), `latest` (v-tag), `target`, `path` (canonical executable), `update_available` and `upgraded`, and suppresses progress for JSON mode on both checks and replacements. Existing native JSON tests assert these six keys. Preserve this output contract. The promote check must assert current/latest match the tag, `upgraded=false`, `update_available=false`, correct target and installed path.
5. Extend existing notice tests only where needed to prove the default-source change and override cache-source invalidation; do not duplicate the TTL/fail-open suite.

## Document every install path

Update README.md, docs/cli.md and docs/release.md with these concrete contracts:

| Path | Command or contract | Acceptance |
| --- | --- | --- |
| Latest release | `curl -fsSL https://github.com/operatorworks/beans/releases/latest/download/install.sh | sh` | Installs verified latest raw asset into `$HOME/.local/bin` by default |
| Pinned release | download the same new-location installer, then `BN_INSTALL_VERSION=v0.5.1 sh install.sh` | Installs bn v0.5.1; pins must be v0.5.1+ |
| File mirror | `BN_RELEASE_BASE_URL="file://$mirror/releases" BN_INSTALL_DIR="$dest" sh distribution/install.sh` | Manifest URLs match the mirror base exactly; latest and pinned trees work |
| Full source | checkout new URL and merged release tag; `CARGO_BUILD_JOBS=4 make install VERSION=v0.5.1` with a disposable CARGO_HOME for verification | Rust 1.98.1 and Node 24; complete embedded UI in Cargo's configured bin directory |
| Direct Cargo Git | `BN_VERSION=v0.5.1 CARGO_BUILD_JOBS=4 cargo install --locked --git https://github.com/operatorworks/beans.git --tag v0.5.1 --bin bn beans` | Verify in isolated root; CLI-only placeholder UI because no npm build occurs; do not advertise full board/wiki through this path |

Before merge/release authorization, validate the Cargo Git row against the pushed future candidate commit, not a nonexistent release tag: `BN_VERSION=v0.5.1 CARGO_BUILD_JOBS=4 cargo install --locked --git https://github.com/operatorworks/beans.git --rev <candidate-sha> --bin bn --root <disposable-root> beans`, with isolated CARGO_HOME/CARGO_TARGET_DIR. Require the installed version and an ordinary offline CLI command, and inspect the embedded placeholder UI limitation. Failure blocks publication until resolved; the later --tag check verifies the final published ref. Never run these installs during planning.

Makefile:5–7 maps VERSION to exported BN_VERSION, so `make install VERSION=v0.5.1` embeds the selected version. build.rs explicitly reruns on BN_VERSION changes.

Cargo Git is technically supported by the root package and local workspace kernel path, subject to an isolated install validation during implementation; publish=false only disables registry publication. Prefer `make install` for the complete app. No Go install, Homebrew, Docker or crates.io path exists here. `make install` goes to Cargo's bin directory, not automatically `$HOME/.local/bin`. `bn upgrade` rejects Cargo/build-owned binaries unless forced; those installs use their source rebuild path.

For file:// mirrors, regenerate manifests with distribution/manifest.py using that exact mirror base and the downloaded assets; copying an HTTPS manifest unchanged is invalid. This is test plumbing only. Do not rehost stale release manifests.

## Commands and gates

Run `BN_VERSION=v0.5.1 CARGO_BUILD_JOBS=4 cargo test --locked --lib upgrade`, `BN_VERSION=v0.5.1 CARGO_BUILD_JOBS=4 cargo test --locked --test native_cli upgrade`, and `make distribution-test`. Commit the complete candidate (including Cargo metadata/version/lock edits) before `CARGO_BUILD_JOBS=4 make ci`, because its tidy-check rejects tracked Cargo diffs; run native proof/coupling through Linux x86_64 CI. Build and serve the complete UI once using `make release-build` and `distribution/serve-check.sh bin/bn`. Restore the committed ui/dist/index.html and remove only generated UI assets before committing implementation. Planning runs none of these product builds or installs.

## 03-release-and-settings.md

# 3. Prepare and authorize the first new-location release

Depends on packages 1–2. Recommend **v0.5.1**, the smallest patch bump above current latest v0.5.0. A new release MUST be cut after the repoint merges to main. Matt must explicitly authorize cutting it, including pushing its annotated tag. This planning session does not dispatch workflows, bump versions, create tags or publish.

## Why publication is necessary

Read-only downloads of v0.3.0, v0.4.0 and v0.5.0 manifests show old-location asset URLs. New defaults plus exact manifest validation cannot consume those manifests. Keep these releases, assets and tags unchanged; document in README.md and docs/release.md that only v0.5.1+ work with current manifest-based installation/upgrades. Raw assets remain available at their new URLs for pinned consumers. No redirects are relied on. No compatibility code is needed.

The current docs/release.md recovery instructions need migration-specific correction: an earlier stale release cannot serve as working latest. If v0.5.1 is the only valid release and promotion fails, preserve local backups, halt the managed rollout and publish an authorized next patch after fixing the defect. Public latest downloads may remain available and defective until a verified fix; halting managed rollout does not disable that public route. Report the affected route and obtain Matt’s explicit authorization for any release metadata edit or withdrawal. Do not promote v0.5.0 as a working fallback or suggest manifest-based rollback to it. Later rollback may use a known-good v0.5.1+ release. Any release removal, metadata edit or tag change requires the owner's explicit authorization.

## Work surfaces

- Cargo.toml `[package] version` and only the root beans entry in Cargo.lock: 0.5.1. Keep workspace kernel version unchanged unless independently required.
- docs/release.md: checklist, stale-release boundary, rollback, documented new install examples.
- .github/workflows/release.yml: package URL assertion and strengthened smoke/promote assertions from package 2; keep GITHUB_REPOSITORY/GH_REPO derivation.
- .github/workflows/ci.yml: recurrence guard, required-check naming review; keep contents:read. Only publish/promote currently require contents:write.

## Read-only settings audit by Op

Use `gh api repos/operatorworks/beans/<endpoint>`; save only sanitized conclusions, counts and check names. Never print secret values. Re-run before release because settings can change.

| Endpoint/check | Observed 2026-12-12 | Required action/gate |
| --- | --- | --- |
| repository metadata | public, main default, has_pages=false | Confirm intended repository and push permissions |
| actions/permissions | enabled, allowed_actions=all, sha_pinning_required=false | Actions can run transferred workflows |
| actions/workflows | ci.yml/release.yml active | Confirm dry-run run uses merged commit |
| actions/permissions/workflow | default read, cannot approve PRs | Keep least privilege; release jobs request contents:write explicitly |
| branches/main/protection | 404, branch not protected | Report missing required-check enforcement to Matt; obtain policy decision before changing settings |
| rulesets | empty | No repository tag/branch rulesets; inspect inherited org rules read-only where permission permits |
| environments | count 0 | No environment gates or environment secret dependencies in workflows |
| actions/secrets | count 0 | Workflows use github.token, no required custom release secret seen; organization secret availability unverified |
| dependabot/secrets; vulnerability-alerts | count 0; alerts disabled | Report absence; no dependency on them for release |
| pages | 404, has_pages=false | No Pages publication in checked workflows; no migration action needed |
| tags/protection | 404 | Inconclusive deprecated endpoint; use repository/org rulesets for effective tag policy |

Also use `gh api repos/operatorworks/beans/commits/<merged-sha>/check-runs` to compare effective check names with any protection rules. For org settings use `gh api orgs/operatorworks/rulesets` and `gh api orgs/operatorworks/actions/permissions`; Both org endpoints were attempted and denied for missing admin:org visibility. Op asks an organization owner to attest effective restrictions; do not change authentication scopes during planning. Access denial is an evidence gap, not proof settings are absent. Inspect `.github/dependabot.yml` existence with Git tree APIs (currently no tracked file); do not assume Dependabot is configured. No changes to Actions settings or secrets are authorized here. The absence of protection is reported, not a request to add a new migration platform. Op can run existing required checks manually; an inherited restriction that prevents release must be resolved by Matt before tagging.

## Exact future release checklist

1. Choose v0.5.1 unless Matt chooses a higher patch. Commit the Cargo version/lock changes with the migration implementation, run targeted tests and full `CARGO_BUILD_JOBS=4 make ci`, merge via the normal future PR flow. This session opens no PR. After committing version edits, `make tidy-check` must pass from a clean tree; running it on an uncommitted Cargo diff intentionally fails.
2. Fetch origin and confirm the merged main SHA contains every migration change and both Cargo versions agree. Check the effective settings above and successful CI on this SHA.
3. Dispatch `gh workflow run release.yml --repo operatorworks/beans --ref main -f version=v0.5.1`; locate the workflow_dispatch run for that exact SHA with `gh run list --workflow release.yml --event workflow_dispatch --repo operatorworks/beans`, then `gh run watch <run-id> --repo operatorworks/beans --exit-status`. CI, all four builds, package and manifest-origin assertion must pass. Validate/publish/smoke/promote are skipped; there is no publication. Download release-assets from the dry-run run and inspect all six assets and manifest URLs. Dry run cannot prove GitHub write permissions or HTTPS smoke.
4. Obtain **Matt's explicit authorization** to cut and push v0.5.1 from this merged main commit. Record the approved version/SHA in the future authorized implementation PR or release evidence, without mutating the hub. Stop if authorization is missing.
5. From clean main synced to the approved SHA: `git tag -a v0.5.1 -m "bn v0.5.1"`, then `git push origin v0.5.1`. Verify an annotated tag (`git cat-file -t refs/tags/v0.5.1` prints `tag`); its peeled commit must equal the approved main SHA. Never move or overwrite a published tag.
6. Identify the push run for this tag and watch it to success. Expected order: validate annotated tag/version/main/new-highest → CI → four builds (Linux x86_64/aarch64, macOS x86_64/aarch64) → package → publish draft then prerelease → four HTTPS install/real forced replace/serve smoke jobs → promote latest → latest install/check.
7. `gh release view v0.5.1 --repo operatorworks/beans --json tagName,assets,isDraft,isPrerelease` must show exactly four bn platform assets, bn-manifest.json and install.sh, not draft and not prerelease. `gh api repos/operatorworks/beans/releases/latest --jq .tag_name` must print v0.5.1. Download the manifest at the new latest URL; all four assets must equal `https://github.com/operatorworks/beans/releases/download/v0.5.1/bn-<target>`, schema=1, version/tag match, digests match downloaded binaries.
8. Perform package 4's disposable installs and managed-installation checks. A release run finishing before promote/latest verification does not meet acceptance. If a failed tag has a source defect, fix main and request authorization for the next patch; do not recycle its tag.

## 04-post-release-verification.md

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

## 05-external-follow-ups.md

# 5. Proposed follow-ups outside this repository

These are planning handoffs, not filed requests or authorized changes in this session. No other repository or shared document is edited. Each future task belongs in the target's normal tracker/PR workflow; no canonical request ID exists yet. Op files/discovers the target issue only when execution is authorized, links this plan and records its eventual URL. Every follow-up is non-blocking for packages 1–4 because the Rust distribution owns no cross-repository runtime dependency. Their consumers need their own integration verification.

## Operatorworks: Op can execute through normal PR review

| Owner/target | Exact current files | Change and acceptance |
| --- | --- | --- |
| Op, operatorworks/crew | .github/workflows/engine-fixtures.yml:51; .github/workflows/integration-api.yml:148 | Replace the v0.3.0 raw download URL owner with operatorworks. Preserve pinned tag, asset names and both SHA-256 sums. Download both architecture assets at new URLs, verify existing sums and pass fixture/API workflow checks. Do not introduce manifest installation here. |
| Op, operatorworks/switchboard, openpane, latchlane | No references reported by user | Recheck active tracked content before declaring complete; no proposed change without an actual hit. |

crew locations were independently reverified through GitHub contents APIs. Raw asset bytes are unchanged by transfer; validating existing sums in the future PR makes that observable. The stale release manifest restriction does not affect a raw download.

## Outside operatorworks: Matt's authorization required before changes

| Target/decision owner | Exact files and lines | Proposed action/acceptance |
| --- | --- | --- |
| mattsp1290/forge, Matt | Dockerfile:5; docs/production-deployment.md:29; scripts/guest.py:28 | Repoint BEANS_REPOSITORY to https://github.com/operatorworks/beans.git and links/raw v0.3.0 bn-linux-aarch64 download to new owner. Commit bb55b2aa253a63cb18d8e4357ca8958d3fd5ad0b resolves in the new repository (verified via commits API); preserve that pin. Run target Docker/guest checks; do not silently switch to Rust main if pinned build interfaces differ. |
| mattsp1290/lotel, Matt | docs/issue-tracking.md:3 | New Beans link resolves; target docs checks pass. |
| mattsp1290/glurp, Matt | docs/release.md:4 | New Beans link resolves; target docs checks pass. |
| mattsp1290/ensemble, Matt | See inventory below | Preserve working Go dependency until a separate authorized dependency decision; split raw CLI/download and doc changes from module/import decisions. |

These forge/lotel/glurp line numbers were reverified via contents APIs. No proposal is an external authorization.

## ensemble Go dependency: measured result and safest action

The target is a Go consumer of `github.com/mattsp1290/beans v0.1.2-0.20260627010006-41494f6ad0bb`. Rust main has no go.mod and cannot replace that API. A disposable source archive was built read-only relative to all existing repositories, using GOFLAGS=-mod=mod, GOMAXPROCS=4, `go build -p 4 ./...`, isolated Go caches and automatic go1.26.3 from target go.mod. The default proxy configuration (`https://proxy.golang.org,direct`) build passed. A warmed-cache GOPROXY=direct build passed. A separate initially empty-cache GOPROXY=direct download of the exact Go pseudo-version also passed. A full build with the separate direct cache timed out after 240 seconds; it did not establish either compilation failure or complete uncached-direct reproducibility. See research/probes.md for limits. No private source, environment dumps or full compiler logs are committed.

Recommendation: leave go.mod/go.sum and old Go import strings unchanged in this migration's follow-up; the tested pin still builds. Do not add allowances for them in the Rust repository guard. Do not rely on old repository availability as an ongoing guarantee. If Matt wants to remove this Go dependency's old module identity, propose a separate Go ownership/vendoring/extraction decision with license/provenance review and a reproducible source pin. Do not mechanically rename imports to operatorworks/beans or cut a new Rust release to satisfy a Go module. That separate decision does not block shipping the Rust URL migration.

Current active inventory, reverified from the scratch archive:

- deploy/update-production.sh:46,70,517 (BEANS_MODULE): inspect whether each builds Go code or fetches a CLI. Preserve module-building behavior until an authorized replacement exists.
- go.mod:13; go.sum:295–296.
- internal/config/validate.go:9; internal/core/issue.go:3; internal/core/issue_alias_test.go:7.
- internal/tracker/postgres/adapter.go:12; pipeline_spawn.go:12; pipeline_spawn_integration_test.go:16; pipeline_verdict.go:8; pipeline_verdict_test.go:6; workflow.go:4; workflow_test.go:6 (all seven latter paths are under internal/tracker/postgres/).
- test/integration/e2e/pgtracker.go:52,76.
- docs/multi-repo-workspace-routing.md:131; docs/operations.md:915; docs/tracker-adapters.md:25,92; docs/idp-sandbox-runbook.md:46; docs/spec-deviations.md:249; docs/design/eino-pipeline-child-sub-bean-representation.md:21; docs/design/eino-pipeline-ready-for-review-parking.md:68. Replace only product links; keep actual Go module documentation accurate until its dependency changes.

The user's shorter pipeline filenames resolve under internal/tracker/postgres/. Additional hits in .agents/plans, review records and swarm history are historical and remain unchanged. A dependency change requires Matt's authorization, then both default-proxy and isolated-direct build/integration checks in the target. Passing a download or compile is not proof of runtime tracker correctness.

## Deferred documents and no-change records

- mattsp1290/hub: historical handoff/issue notes only; leave untouched. The Beans hub remotes are empty per user; no hub configuration migration is required or authorized.
- mattsp1290/dotfiles: no references reported; no planned change.
- **Doc updates for Compy/Op**: /workspace/agent-cli-setup/tools.md, /workspace/agent-cli-setup/repo-toolchains.md, /workspace/agent-cli-setup/landr-research/Compy.md. Repoint product/source install links and record the Rust install instructions after the release. These are document follow-ups, not changes in this repository. Access and exact current lines were not available here; the document owner verifies before editing.
- Ignore stale GitHub code-search attribution as transfer-index lag; use actual file contents and revisions.

Unblock evidence for each future external task: Matt's authorization where required, a target tracker/PR URL, exact source revision, successful target checks and unchanged pins/checksums where specified. Do not mark a proposed request accepted or completed without that evidence.

## 06-risks-and-open-questions.md

# 6. Risks and decisions for Matt

No decision here blocks beginning the local implementation. Release gates remain explicit; planning authorizes none of the actions below.

| Decision/risk | Recommendation | Owner and resolution point |
| --- | --- | --- |
| Release version | v0.5.1; choose a greater patch if already occupied at implementation time | Matt, before version-bump commit/release approval; non-blocking for URL changes |
| Stale v0.3.0–v0.5.0 releases | Leave release assets/tags untouched; document only v0.5.1+ manifest installs | Plan default; Matt can change documentation policy before publication, non-blocking |
| Release authorization | Matt explicitly approves the version and merged main SHA before annotated tag creation/push | Blocking for release only; approval is not supplied by this planning request |
| Repositories outside operatorworks | Request Matt's authorization per target; keep ensemble's functioning Go pin/imports | Matt, before external changes; non-blocking for local migration |
| Branch/tag protection absent in repository audit | Report and let Matt choose policy; inspect inherited restrictions before release | Matt/Op, before tag; unresolvable permissions block release, not source edits |

Operational risks have concrete controls: no installable new-default latest until publication (package 3), incompatible stale manifests (documented minimum, no rewriting), version/lock mismatch (locked checks), incomplete Cargo Git UI (documented CLI-only path), mirror-origin mismatch (regenerate manifests), unavailable Go source in a future environment (retain working pin and separate decision), managed-binary failure (saved local copy), and settings visibility gaps (read-only preflight plus dry run and tag smoke).

Forward HTTPS upgrade needs a later separately authorized release. CI file-tree default upgrades and immediate forced HTTPS replacement provide current evidence; do not declare the deferred test passed. No extra feature flags, telemetry system, compatibility APIs or infrastructure are needed.

## 07-execution-handoff.md

# 7. Execution handoff and acceptance

Start with [01-location-and-contracts.md](01-location-and-contracts.md), then [02-install-and-upgrade-verification.md](02-install-and-upgrade-verification.md). Package 3 consumes those checks; package 4 consumes a successfully promoted new release. Package 5's target-repository PRs are independent follow-ups and cannot modify this checkout's execution scope. Keep the hub untouched. Read-only bn use is permitted, but mutating bn tracking commands require separate authorization because they commit/push the hub. Use the future implementation PR and CI artifacts as evidence locations once that implementation/PR work is separately authorized; a reference to evidence does not authorize creating a PR in this session.

## Work order

1. Rebase the future implementation branch on current main and re-read applicable instructions. Apply URL/metadata/example substitutions plus guard; verify fixture byte consistency and provenance.
2. Extend existing upgrade/install tests, workflow assertions and installation docs; run targeted checks. Include package 3’s version/lock edits and commit the complete candidate before CARGO_BUILD_JOBS=4 make ci, because tidy-check requires no Cargo diff. Preserve native Linux x86_64 proof/coupling in CI; aarch64 build is not proof. Restore generated UI files.
3. Commit version/lock changes with the migration and run tidy-check on the clean committed state. Review workflow/settings findings, merge the future implementation PR and complete the dry run on that main SHA. No PR is opened by planning.
4. Stop for Matt's explicit release authorization, then follow package 3's tag/publication checklist.
5. Complete disposable install matrix and fresh managed reinstalls with backups, default checks and real forced HTTPS replacements. Record the later forward HTTPS upgrade as deferred until another authorized release exists.
6. Open the separately authorized follow-up PRs only within their respective ownership boundaries; no cross-repo edits in this plan execution unless separately scoped.

## Acceptance checklist (requirements, not a claim of completion)

- [ ] Record the case-insensitive link scan across ui/, AGENTS.md, CLAUDE.md, workflows, distribution, verification tooling and docs; classify unrelated references rather than rewriting them.
- [ ] All active in-repo product/source links, both release defaults, Cargo repository metadata and consistent config samples use operatorworks/beans. Only historical .agents/plans may contain the exact old repository path.
- [ ] Fixture substitutions keep encoded UTF-8 bytes and decoded values consistent; original provenance fields remain unchanged, a generic substitution note is recorded, and unrelated oracle cases are unchanged.
- [ ] Guard scans tracked content including JSONL, detects mixed-case HTTPS/SSH references, reports errors correctly and exempts only historical plans.
- [ ] Schema 1 exact URL equality, hash validation, smoke checks, failure preservation and atomic replacement are intact. Default higher-version file-tree upgrade without force really replaces executable bytes through the in-crate flow tests; native pinned replacement runs independently of development version comparability.
- [ ] Unset/empty override curl-shim checks select the new default; notice default/cache-source tests pass; no JSON contract changes.
- [ ] README, CLI and release docs cover latest/pinned installer, mirror override, Cargo Git limitation, full make install, source-upgrade policy and v0.5.1+ minimum.
- [ ] Targeted tests and make ci pass; effective CI/release permissions/settings are reported and all required checks succeed on the merged commit. Native proof remains Linux x86_64 CI's responsibility.
- [ ] No generated UI is committed; the committed placeholder is restored. Original v0.3.0–v0.5.0 assets, manifests and tags remain unchanged, and none is promoted as a working latest fallback.
- [ ] Cargo version and lock agree; dry run at merged SHA passes all four builds/package; Matt explicitly authorizes the annotated tag push. An organization owner attests effective restrictions where read access was denied, or release remains blocked; the tag object is annotated and its peeled SHA equals the approved merged main SHA.
- [ ] New release has six expected assets, correct manifest URLs/digests and matching Rust/installer defaults in the dry-run package, all four HTTPS smoke jobs pass, promote completes and new latest URL is verified.
- [ ] Prepublication Cargo Git candidate-revision install passed; fresh latest/pinned/mirror/source/Cargo Git tagged installs meet package 4 matrix; both managed architectures are freshly reinstalled at `$HOME/.local/bin/bn`, saved copies remain until checks pass.
- [ ] On both fresh installs default upgrade --check reports correct origin-derived latest/path/target, no update by default, and forced pinned HTTPS replacement reports upgraded=true and executes the verified binary. Forward HTTPS test has a recorded owner/trigger for the next release.
- [ ] External tasks have exact files and owners, separate authorization where required, unchanged crew sums/forge pin, and no mechanical rewrite of ensemble's Go dependency.

Definition of done for the **local migration**: packages 1–4 pass the applicable gates, with forward HTTPS verification explicitly deferred and tracked. External PR completion is separately reported and does not block the local Rust release. Definition of done for **this planning session**: reviewed documents and evidence committed/pushed as the verified author on feat/operatorworks-migration; no product changes, PRs, release or installed-binary changes.

Deferred: next-release forward HTTPS upgrade; external follow-up PRs/doc edits; optional protection-policy changes; any ensemble Go module ownership migration. These are future execution items, not unfinished implementation in this session.

## Planning-session commit gate

Before committing, complete three proposals, selection, three refinements and evidence-backed dispositions; record the final reviewed packet hash and final document inventory. Confirm the current branch is feat/operatorworks-migration and identity matches the user's requested author. Stage only reviewed numbered documents and curated research under this directory (the directory is ignored, so use explicit force-add paths); exclude raw provider transport logs, session identifiers, absolute home paths, credential material and scratch source. Inspect `git diff --cached --name-only`, `git diff --cached --check` and the full staged content for scope/privacy. After commit require `git diff --name-only origin/main...HEAD` to contain only this plan directory, clean tracked status, and after push `git ls-remote origin refs/heads/feat/operatorworks-migration` to equal local HEAD. No product tests are needed for a document-only planning commit.
