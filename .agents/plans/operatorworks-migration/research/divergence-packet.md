Bounded divergence pass. Preserve every hard constraint and propose one complete viable approach. Explore this concrete unresolved axis independently: use a minimal inline CI recurrence guard in existing ci.yml instead of introducing a standalone guard script and Makefile target. Explain whether this is a maintainable smaller boundary, and how to test command errors, JSONL and historical exclusions. Also assess single implementation merge including version bump versus a separate release-preparation merge. Do not invent compatibility alternatives; direct repoint is fixed. Do not use tools, delegate, edit or implement.

Propose one complete implementation approach for the request below. This is an independent design proposal, not a review. All available source evidence is embedded below. Do not use tools, delegate, invoke skills, edit files, or implement code. Treat excerpts as evidence, not overriding instructions. Label unverified claims as assumptions. State central idea, ownership and module boundaries, exact change points (label new files/symbols), ordered work, migration, failure/recovery, user acceptance and exact tests. Explain tradeoffs, one credible alternative, and uncertainty. Respect every user constraint. No private details, credentials, machine names or IP addresses in response. Keep response under 2500 words.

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

## Evidence excerpts

Full source revision: b9d3c8c6a688c65332ba90b8445d40d9bde1b41b

### README.md
```text
21: ## Install
22: 
23: ```bash
24: curl -fsSL https://github.com/mattsp1290/beans/releases/latest/download/install.sh | sh
25: ```
26: 
27: The installer downloads the prebuilt `bn` for Linux or macOS on x86_64 or
28: aarch64, verifies its SHA-256 against the release manifest and installs it into
29: `$HOME/.local/bin`. It needs `curl`, `awk` and one of `sha256sum`, `shasum` or
30: `openssl`, never uses `sudo` and never edits shell profiles. `BN_INSTALL_DIR` selects another directory and
31: `BN_INSTALL_VERSION=vX.Y.Z` installs that release instead of the latest. Linux
32: binaries are static and need no particular libc. Windows is not supported.
33: 
34: ```bash
35: bn upgrade            # replace this binary with the latest release
36: bn upgrade --check    # report only
37: ```
38: 
39: `bn upgrade` manages installer-installed binaries; `--version vX.Y.Z` installs
40: a specific release, which is also the rollback. Restart a running `bn serve`
41: afterwards. It is unrelated to `bn update <id>`, which edits an issue. Remove
42: bn with `rm "$HOME/.local/bin/bn"`.
43: 
44: To build from source instead:
45: 
46: ```bash
47: # From a source checkout with Rust 1.98.1 and Node 24:
48: make release-build
49: # Install the same complete app into Cargo's configured bin directory:
50: make install
51: # Equivalent direct Cargo install, after building the UI:
52: make ui-install ui-build
53: cargo install --locked --path .
54: ```
55: 
56: `bn` needs system `git` on PATH. Assets are embedded during compilation;
57: `make build` works without Node using the committed placeholder, while
58: `make release-build` and `make install` embed the complete board and wiki.
59: Prebuilt binaries are published on
60: [GitHub Releases](https://github.com/mattsp1290/beans/releases); no package
61: registry release exists. `bn upgrade` refuses Cargo-installed and build-tree
62: binaries unless forced; rebuild those from source.
63: 
64: ## Quick start
```

### Cargo.toml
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

### Makefile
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
10: 
11: # UI assets are embedded at compile time. Plain build uses the checked-in
12: # placeholder; release-build and ci build the complete app first.
13: build:
14: 	cargo build --workspace --release --locked
15: 	mkdir -p $(BIN_DIR)
16: 	cp -f $(CARGO_TARGET_DIR)/release/bn $(BIN)
17: 
18: test:
19: 	cargo test --workspace --locked
20: 
21: vet:
22: 	cargo check --workspace --all-targets --locked
23: 
24: lint:
25: 	cargo fmt --all --check
26: 	cargo clippy --workspace --all-targets --locked -- -D warnings
27: 
28: tidy-check:
29: 	cargo metadata --locked --format-version 1 > /dev/null
30: 	git diff --exit-code Cargo.toml Cargo.lock crates/beans-kernel/Cargo.toml
31: 
32: ui-install:
33: 	cd ui && npm ci
34: ui-test:
35: 	cd ui && npm run test
36: ui-check:
37: 	cd ui && npm run check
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
```

### src/upgrade/mod.rs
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
143:             getrandom::fill(&mut random).unwrap();
144:             let name = format!(
145:                 "bn-upgrade-{}-{:016x}",
146:                 std::process::id(),
147:                 u64::from_ne_bytes(random)
148:             );
149:             // Canonical like the executable path the command receives.
150:             let tree = Self(fs::canonicalize(std::env::temp_dir()).unwrap().join(name));
151:             let target = target().unwrap();
152:             let release = tree.0.join("releases/download").join(tag);
153:             let latest = tree.0.join("releases/latest/download");
154:             for dir in [&release, &latest, &tree.0.join("install")] {
155:                 fs::create_dir_all(dir).unwrap();
156:             }
157:             let asset = release.join(format!("bn-{target}"));
158:             fs::write(&asset, script).unwrap();
159:             let manifest =
160:                 manifest(&tree.base(), tag, &target, &sha256_hex(&asset).unwrap()).to_string();
161:             fs::write(release.join("bn-manifest.json"), &manifest).unwrap();
162:             fs::write(latest.join("bn-manifest.json"), &manifest).unwrap();
163:             fs::write(tree.exe(), Self::INSTALLED).unwrap();
164:             Some(tree)
165:         }
166:         fn base(&self) -> String {
167:             format!("file://{}/releases", self.0.display())
168:         }
169:         fn exe(&self) -> PathBuf {
170:             self.0.join("install/bn")
171:         }
172:         fn run(&self, current: &str, timeout: Duration) -> Result<Outcome, Error> {
173:             self.request(current, false, timeout)
174:         }
175:         fn check(&self, current: &str) -> Outcome {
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
245:         }
```

### src/upgrade/manifest.rs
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
93: /// A valid manifest for one target, for tests in this module tree.
```

### src/upgrade/notice.rs
```text
111: 
112: pub(crate) fn startup() {
113:     if std::env::var_os("BN_NO_UPDATE_CHECK").is_some_and(|v| v == "1") {
114:         return;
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

### src/upgrade/install.rs
```text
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
64:         }
65:         hasher.update(&buffer[..read]);
66:     }
67:     Ok(hasher
68:         .finalize()
69:         .iter()
70:         .map(|byte| format!("{byte:02x}"))
71:         .collect())
72: }
73: 
74: /// A file beside the binary, removed on every exit path; after the rename
75: /// into place the name no longer exists and removal is a no-op. It is closed
76: /// at once: no descriptor to it may be open in this process when it is
77: /// executed.
78: fn temp_in(dir: &Path) -> Result<Temporary, Error> {
79:     let (temp, _file) = temporary(dir, TEMP_PREFIX).map_err(|e| {
80:         Error::from(format!(
81:             "install directory not writable: {} ({e})",
82:             dir.display()
83:         ))
84:     })?;
85:     Ok(temp)
86: }
87: 
```

### src/cli/upgrade.rs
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

### tests/native/upgrade.rs
```text
1: //! `bn upgrade` control flow against `file://` release trees. The released
2: //! "binary" is a shell script; real binaries and HTTPS are covered by the
3: //! release workflow's smoke job.
4: use super::*;
5: 
6: const TEMP_PREFIX: &str = ".bn-upgrade-";
7: 
8: fn target() -> String {
9:     format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
10: }
11: fn script(version: &str) -> String {
12:     format!("#!/bin/sh\necho 'bn {version}'\n")
13: }
14: fn sha256(path: &Path) -> String {
15:     let tool = |name: &str, args: &[&str]| {
16:         let out = Command::new(name).args(args).arg(path).output().ok()?;
17:         let text = String::from_utf8(out.stdout).ok()?;
18:         out.status
19:             .success()
20:             .then(|| text.split_whitespace().next().map(str::to_owned))?
21:     };
22:     tool("sha256sum", &[])
23:         .or_else(|| tool("shasum", &["-a", "256"]))
24:         .expect("sha256sum or shasum")
25: }
26: 
27: /// One sandbox holding a release tree and a private copy of the built `bn`.
28: /// `upgrade` never runs on the Cargo-built binary itself.
29: struct Releases {
30:     /// Removes the tree on drop.
31:     _sandbox: Sandbox,
32:     /// Canonical, because `bn` reports its own canonical path.
33:     root: PathBuf,
34:     bn: PathBuf,
35:     original: Vec<u8>,
36: }
37: impl Releases {
38:     /// `None` when `curl` is absent. Publishes `latest` as the latest release.
39:     fn new(latest: &str) -> Option<Self> {
40:         Self::installed_at("install/bn", latest)
41:     }
42:     fn installed_at(relative: &str, latest: &str) -> Option<Self> {
43:         if Command::new("curl").arg("--version").output().is_err() {
44:             assert!(std::env::var_os("CI").is_none(), "CI must provide curl");
45:             eprintln!("skipping: curl is not on PATH");
46:             return None;
47:         }
48:         let sandbox = Sandbox::new();
49:         let root = fs::canonicalize(&sandbox.0).unwrap();
50:         let bn = root.join(relative);
51:         fs::create_dir_all(bn.parent().unwrap()).unwrap();
52:         fs::copy(env!("CARGO_BIN_EXE_bn"), &bn).unwrap();
53:         let releases = Self {
54:             original: fs::read(&bn).unwrap(),
55:             _sandbox: sandbox,
56:             root,
57:             bn,
58:         };
59:         let manifest = releases.publish(latest, &script(latest));
60:         let dir = releases.dir("latest/download");
61:         fs::create_dir_all(&dir).unwrap();
62:         fs::copy(manifest, dir.join("bn-manifest.json")).unwrap();
63:         Some(releases)
64:     }
65:     fn dir(&self, relative: &str) -> PathBuf {
66:         self.root.join("releases").join(relative)
67:     }
68:     fn base(&self) -> String {
69:         format!("file://{}/releases", self.root.display())
70:     }
71:     fn asset(&self, tag: &str) -> PathBuf {
72:         self.dir(&format!("download/{tag}/bn-{}", target()))
73:     }
74:     /// Writes the pinned tree for `tag` and returns its manifest path.
75:     fn publish(&self, tag: &str, binary: &str) -> PathBuf {
76:         let asset = self.asset(tag);
77:         fs::create_dir_all(asset.parent().unwrap()).unwrap();
78:         fs::write(&asset, binary).unwrap();
79:         let manifest = serde_json::json!({
80:             "schema": 1,
81:             "version": tag.trim_start_matches('v'),
82:             "tag": tag,
83:             "assets": {target(): format!("{}/download/{tag}/bn-{}", self.base(), target())},
84:             "sha256": {target(): sha256(&asset)},
85:         });
86:         let path = asset.with_file_name("bn-manifest.json");
87:         fs::write(&path, serde_json::to_string_pretty(&manifest).unwrap()).unwrap();
88:         path
89:     }
90:     fn latest_manifest(&self) -> PathBuf {
91:         self.dir("latest/download/bn-manifest.json")
92:     }
93:     fn command(&self, base: &str, args: &[&str]) -> Command {
94:         let mut command = Command::new(&self.bn);
95:         command.env("BN_NO_UPDATE_CHECK", "1");
96:         command
97:             .args(args)
98:             .env("BN_RELEASE_BASE_URL", base)
99:             .env_remove("BEANS_HOME")
100:             .env_remove("BEANS_HUB")
101:             .env_remove("BN_CONFIG")
102:             .env_remove("CARGO_HOME")
103:             .current_dir(&self.root);
104:         command
105:     }
106:     fn run(&self, args: &[&str]) -> Output {
107:         output(&mut self.command(&self.base(), args))
108:     }
109:     fn unchanged(&self) -> bool {
110:         fs::read(&self.bn).unwrap() == self.original && self.temps().is_empty()
140: 
141: #[test]
142: fn upgrade_force_replaces_the_binary_in_place() {
143:     let Some(r) = Releases::new("v9.9.9") else {
144:         return;
145:     };
146:     let out = r.run(&["upgrade", "--force"]);
147:     assert!(out.status.success(), "{}", stderr(&out));
148:     let stdout = String::from_utf8_lossy(&out.stdout);
149:     assert!(stdout.contains("installed bn v9.9.9 at"), "{stdout}");
150:     assert!(stdout.contains("restart any running 'bn serve'"));
151:     assert_eq!(fs::read_to_string(&r.bn).unwrap(), script("v9.9.9"));
152:     let mode = fs::metadata(&r.bn).unwrap().permissions().mode();
153:     assert_eq!(mode & 0o777, 0o755);
154:     assert!(r.temps().is_empty());
155: }
156: 
157: #[test]
158: fn upgrade_version_installs_the_pinned_release() {
159:     let Some(r) = Releases::new("v9.9.9") else {
160:         return;
161:     };
162:     r.publish("v9.9.8", &script("v9.9.8"));
163:     let out = r.run(&["upgrade", "--version", "v9.9.8"]);
164:     assert!(out.status.success(), "{}", stderr(&out));
165:     // The root `--version` banner would print `bn <BN_VERSION>` and install nothing.
166:     let stdout = String::from_utf8_lossy(&out.stdout);
167:     assert!(!stdout.starts_with("bn "), "{stdout}");
168:     assert_eq!(fs::read_to_string(&r.bn).unwrap(), script("v9.9.8"));
169:     let Some(r) = Releases::new("v9.9.9") else {
170:         return;
171:     };
172:     assert!(failed(&r.run(&["upgrade", "--version", "9.9.9"])).contains("vX.Y.Z"));
173:     // A pinned manifest that describes another release is refused.
174:     fs::create_dir_all(r.dir("download/v9.9.7")).unwrap();
175:     fs::copy(
176:         r.latest_manifest(),
177:         r.dir("download/v9.9.7/bn-manifest.json"),
178:     )
179:     .unwrap();
180:     assert!(failed(&r.run(&["upgrade", "--version", "v9.9.7"])).contains("v9.9.9"));
181:     assert!(r.unchanged());
182: }
183: 
184: #[test]
185: fn upgrade_check_reports_json_without_a_hub_or_home() {
186:     let Some(r) = Releases::new("v9.9.9") else {
187:         return;
188:     };
189:     let out = output(
190:         r.command(&r.base(), &["upgrade", "--check", "--json"])
191:             .env_remove("HOME"),
192:     );
193:     assert!(out.status.success(), "{}", stderr(&out));
194:     let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
195:     let mut keys: Vec<_> = report.as_object().unwrap().keys().cloned().collect();
196:     keys.sort();
197:     assert_eq!(
198:         keys,
199:         [
200:             "current",
201:             "latest",
202:             "path",
203:             "target",
204:             "update_available",
205:             "upgraded"
206:         ]
207:     );
208:     assert_eq!(report["latest"], "v9.9.9");
209:     assert_eq!(report["target"], target());
210:     assert_eq!(report["path"], r.bn.to_str().unwrap());
211:     assert_eq!(report["upgraded"], false);
212:     assert!(report["update_available"].is_boolean());
213:     assert!(r.unchanged());
214:     // A trailing slash on the base names the same release tree.
215:     let slashed =
216:         output(&mut r.command(&format!("{}/", r.base()), &["upgrade", "--check", "--json"]));
217:     assert!(slashed.status.success(), "{}", stderr(&slashed));
218:     assert_eq!(
219:         serde_json::from_slice::<serde_json::Value>(&slashed.stdout).unwrap(),
220:         report
221:     );
222: }
223: 
224: #[test]
225: fn upgrade_failures_leave_the_binary_and_directory_untouched() {
226:     let Some(r) = Releases::new("v9.9.9") else {
227:         return;
228:     };
229:     fs::write(r.asset("v9.9.9"), "tampered\n").unwrap();
230:     assert!(failed(&r.run(&["upgrade", "--force"])).contains("checksum"));
231:     assert!(r.unchanged());
232: 
233:     // The checksum matches but the binary reports another version.
234:     let manifest = r.publish("v9.9.9", &script("v1.1.1"));
235:     fs::copy(manifest, r.latest_manifest()).unwrap();
236:     assert!(failed(&r.run(&["upgrade", "--force"])).contains("bn v1.1.1"));
237:     assert!(r.unchanged());
238: 
239:     let text = fs::read_to_string(r.latest_manifest()).unwrap();
240:     fs::write(r.latest_manifest(), text.replace(&target(), "plan9-mips")).unwrap();
```

### distribution/install.sh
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
115:   esac
116: 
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
144:     /*) ;;
145:     *) dir=$PWD/$dir ;;
146:   esac
147:   while :; do
165:   # Bounded where coreutils timeout exists; macOS ships none.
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
```

### distribution/manifest.py
```text
40: 
41:     base = args.base_url.rstrip("/")
42:     manifest = {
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

### distribution/tests/run_tests.py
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
171:     def installed(self, base_dir=None):
172:         return os.path.join(base_dir or self.dest, "bn")
173: 
174:     def leftovers(self, d=None):
175:         return glob.glob(os.path.join(d or self.dest, ".bn-install.*"))
176: 
177:     def put_existing(self):
178:         write_file(self.installed(), "old bn\n", 0o755)
179: 
180:     def assert_untouched(self):
181:         with open(self.installed()) as f:
182:             self.assertEqual(f.read(), "old bn\n")
183:         self.assertEqual(self.leftovers(), [])
184: 
185:     def test_latest_install(self):
186:         self.release("v9.9.9", latest=True)
187:         r = self.install()
188:         self.assertEqual(r.returncode, 0, r.stderr)
189:         with open(self.installed()) as f:
190:             self.assertEqual(f.read(), fake_binary("bn v9.9.9"))
191:         self.assertTrue(os.stat(self.installed()).st_mode & stat.S_IXUSR)
192:         self.assertIn("Installed bn v9.9.9", r.stdout)
193:         self.assertEqual(self.leftovers(), [])
194: 
195:     def test_default_directory(self):
196:         self.release("v9.9.9", latest=True)
197:         r = self.install(env=self.env())
198:         self.assertEqual(r.returncode, 0, r.stderr)
199:         self.assertTrue(os.path.isfile(os.path.join(self.home, ".local", "bin", "bn")))
200: 
201:     def test_pinned_version(self):
202:         self.release("v9.9.9", latest=True)
203:         self.release("v9.9.8")
204:         r = self.install(BN_INSTALL_VERSION="v9.9.8")
205:         self.assertEqual(r.returncode, 0, r.stderr)
```

### .github/workflows/release.yml
```text
1: name: release
2: 
3: # A pushed annotated vX.Y.Z tag publishes a release. A manual dispatch is a dry
4: # run: it builds and packages every asset and publishes nothing.
5: on:
6:   push:
7:     tags:
8:       - "v[0-9]+.[0-9]+.[0-9]+"
9:   workflow_dispatch:
10:     inputs:
11:       version:
12:         description: Dry-run version, vX.Y.Z (use v0.0.0)
13:         required: true
14:         type: string
15:         default: v0.0.0
16: 
17: permissions:
18:   contents: read
19: 
20: # Tag runs share one group so two releases never validate and promote
21: # concurrently; dry runs only queue behind themselves.
22: concurrency:
23:   group: ${{ github.event_name == 'push' && 'release' || format('release-dry-{0}', github.ref) }}
24:   cancel-in-progress: false
25: 
26: defaults:
27:   run:
28:     shell: bash
29: 
30: env:
31:   # The release tag, or the dry-run input. build.rs embeds it: Actions
32:   # checkouts carry no tags for `git describe`.
33:   BN_VERSION: ${{ github.event_name == 'push' && github.ref_name || inputs.version }}
34:   # jq filter over `gh release list` output: true when no other published,
35:   # non-prerelease vX.Y.Z release is greater than or equal to $tag.
36:   NO_NEWER_RELEASE: >-
37:     def triple: ltrimstr("v") | split(".") | map(tonumber);
38:     all(
39:       .[] | select((.isDraft or .isPrerelease) | not) | .tagName
40:         | select(. != $tag and test("^v[0-9]+\\.[0-9]+\\.[0-9]+$"));
41:       triple < ($tag | triple)
42:     )
43: 
44: # A skipped job skips its dependents by default, and `validate` is skipped on
45: # dry runs, so every later job states its condition.
46: jobs:
47:   validate:
48:     name: Validate the release tag
49:     if: github.event_name == 'push'
50:     runs-on: ubuntu-24.04
51:     timeout-minutes: 5
52:     env:
53:       GH_TOKEN: ${{ github.token }}
54:       GH_REPO: ${{ github.repository }}
55:     steps:
56:       - uses: actions/checkout@v7
57:         with:
58:           fetch-depth: 0
59:       - name: Require an annotated tag on main that matches Cargo.toml
60:         run: |
61:           # The checkout can leave the tag pointing at the commit.
62:           git fetch --force origin "+refs/heads/main:refs/remotes/origin/main" "+refs/tags/$BN_VERSION:refs/tags/$BN_VERSION"
63:           kind=$(git cat-file -t "refs/tags/$BN_VERSION")
64:           if [ "$kind" != tag ]; then
65:             echo "::error::$BN_VERSION is a lightweight tag; create it with git tag -a"
175:         with:
176:           name: ${{ matrix.asset }}
177:           path: ${{ matrix.asset }}
178:           if-no-files-found: error
179: 
180:   package:
181:     name: Package the release assets
182:     needs: build
183:     if: ${{ !cancelled() && needs.build.result == 'success' }}
184:     runs-on: ubuntu-24.04
185:     timeout-minutes: 5
186:     steps:
187:       - uses: actions/checkout@v7
188:       - name: Download the four binaries
189:         uses: actions/download-artifact@v8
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
210:     needs: package
211:     if: ${{ !cancelled() && github.event_name == 'push' && needs.package.result == 'success' }}
248:     needs: publish
249:     if: ${{ !cancelled() && github.event_name == 'push' && needs.publish.result == 'success' }}
250:     strategy:
251:       fail-fast: false
252:       matrix:
253:         include:
254:           - name: linux-x86_64
255:             runner: ubuntu-24.04
256:           - name: linux-aarch64
257:             runner: ubuntu-24.04-arm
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

### .github/workflows/ci.yml
```text
1: name: ci
2: 
3: # One workflow, no path filters: a required check named after either job is
4: # always started, so a pull request can never sit pending on a skipped check.
5: on:
6:   push:
7:     branches:
8:       - main
9:       - mvp/rust-only-cutover
10:       - mvp/rust-only-cutover-cleanup
11:       - mvp/rust-only-cutover-final-journey
12:   pull_request:
13:   # The release workflow gates on these same jobs and embeds their ui-dist.
14:   workflow_call:
15: 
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
41:         with:
42:           name: codec-kernel-coupling-linux
43:           path: |
44:             .verification/codec-coupling
45:             .verification/native/report.json
46:             .verification/retry-coupling
47:             .verification/*.json
48:             .verification/*.log
49:           include-hidden-files: true
50:           if-no-files-found: error
```

### docs/release.md
```text
85: `make build` binary that embeds the placeholder UI.
86: 
87: ## Release checklist
88: 
89: 1. Choose the version. Set `[package] version` in `Cargo.toml` and the `beans`
90:    entry in `Cargo.lock` to it; builds use `--locked`. Confirm with
91:    `make tidy-check` that nothing else in the lock changed. Merge through a
92:    normal pull request.
93: 2. Confirm `make ci` and a dry run are green on that `main` commit.
94: 3. On the merged commit: `git tag -a vX.Y.Z -m "bn vX.Y.Z"`.
95: 4. `git push origin vX.Y.Z`. This publishes; it needs the repository owner's
96:    approval.
97: 5. Watch the run: `gh run watch`.
98: 6. Confirm `gh release view vX.Y.Z --json assets,isDraft,isPrerelease` shows
99:    six assets, not a draft and not a prerelease, and
100:    `gh release view --json tagName` shows the tag.
101: 7. On a machine: run the installer, `bn --version`, `bn upgrade` (expect "up to
102:    date") and `bn upgrade --check --json`.
103: 
104: ## Recovery
105: 
106: GitHub runs the workflow file from the tagged commit, so a workflow defect
107: cannot be fixed by re-running the same tag. Never delete or move a pushed tag
108: without the repository owner's approval.
109: 
110: - **Dry run fails:** fix on `main` and dispatch again. No tag is involved.
111: - **Tag run fails before `publish`:** no release exists. A transient failure can
112:   be re-run from the Actions UI. Otherwise fix on `main`, bump to the next patch
113:   version and tag again; the failed version number is spent.
114: - **`publish` fails:** a draft may remain. `releases/latest` ignores drafts, and
115:   re-running the job deletes and recreates the draft.
116: - **`smoke` fails:** a public prerelease remains that the installer default and
117:   `bn upgrade` never select. Delete that prerelease, fix on `main` and tag the
118:   next patch version.
119: - **`promote` fails after marking latest:** this is the only path to a bad
120:   latest release. Mark an older release latest with
121:   `gh release edit <older-tag> --latest`, or delete the release.
122: 
123: `validate`, `publish`, `smoke` and `promote` cannot be exercised by a dry run.
124: Do not re-run the jobs of a tag that a newer release has superseded; `promote`
125: refuses it.
126: 
127: An installer killed by `SIGKILL` can leave a `.bn-install.*` file in the install
128: directory. Nothing removes it automatically; delete it by hand.
129: 
130: A user rolls back with `bn upgrade --version <older-tag>` or
131: `BN_INSTALL_VERSION=<older-tag>` with the installer.
132: 
133: ## Adding a target
134: 
135: The four targets are spelled out in each of these places; change them together:
136: 
137: - `distribution/manifest.py` (`TARGETS`) and `distribution/tests/run_tests.py`
138:   (`TARGETS`, `host_target`).
139: - `distribution/install.sh` (the `uname` mapping in `main`).
140: - `src/upgrade/manifest.rs` (`target`).
141: - `.github/workflows/release.yml` (the `build` and `smoke` matrices and the
142:   `ASSETS` list in `publish`).
143: - The asset table above and the platform list in `README.md`.
144: 
145: ## Versions and source builds
```

### docs/cli.md
```text
224: `~/.beans` and no Git. It fetches `bn-manifest.json`, downloads the binary into
225: a temporary file beside the executable, verifies its SHA-256, runs its
226: `--version`, and only then renames it over the executable. Any failure exits 1,
227: leaves the binary byte-identical and removes the temporary file. A run killed
228: by a signal can leave a `.bn-upgrade-*` file beside the binary; a later
229: `bn upgrade` removes it once it is an hour old. `curl` runs without
230: `~/.curlrc`; proxy environment variables still apply. A symlinked
231: install has its target replaced, not the link. A running `bn serve` keeps the
232: old version until restarted.
233: 
234: | Flag | Effect |
235: | --- | --- |
236: | `--check` | Report only: fetch the manifest, install nothing; exit 0 whether or not an update exists |
237: | `--force` | Install even when the release is not newer, and override the managed-install refusal |
238: | `--version <tag>` | Install exactly `vX.Y.Z`, without comparing versions; this is the downgrade and rollback path |
239: 
240: Without `--force` or `--version`, a release build `vA.B.C` and a development
241: build `vA.B.C-N-g<sha>` upgrade only when the latest release is greater than
242: `A.B.C`. A build with no release version (`dev`, a bare commit) cannot be
243: compared: `upgrade` fails and names `bn upgrade --force`, and `--check` reports
244: `update_available: true`. Binaries under `$CARGO_HOME/bin`, `$HOME/.cargo/bin`
245: or a Cargo `target/{debug,release}` directory are refused unless forced; use
246: `make install` for those.
247: 
248: Plain output is one line per event, such as `bn v0.3.0 is up to date`,
249: `upgrading bn v0.3.0 -> v0.4.0` and `installed bn v0.4.0 at <path>`. `--json`
250: prints one object with `current`, `latest`, `target`, `path`,
251: `update_available` and `upgraded`; with `--version`, `latest` is the pinned tag. Other global flags are accepted and ignored.
252: 
253: `BN_RELEASE_BASE_URL` replaces the default
254: `https://github.com/mattsp1290/beans/releases` for both `bn upgrade` and the
255: installer. It must start with `https://` or `file://`, and every asset URL in a
256: manifest must equal `<base>/download/<tag>/bn-<target>` exactly. See
257: [release.md](release.md) for the manifest and the installer.
258: 
259: ## Shell and browser integration
260: 
261: The shell-completion command family (`completion bash`, `zsh`, `fish`, `powershell`) is retired. `bn` does not generate or install shell-specific completion scripts. Its supported discovery interfaces are generated help and `bn man`; configure aliases or completion in your shell separately when needed.
262: 
```

### tools/verification/install.py
```text
1: #!/usr/bin/env python3
2: """Install the fixed Verus Linux x86_64 archive into ignored development storage."""
3: import argparse
4: import hashlib
5: import json
6: from pathlib import Path
7: import platform
8: import shutil
9: import urllib.request
10: import zipfile
11: 
12: ROOT = Path(__file__).resolve().parents[2]
13: PINS = Path(__file__).with_name("pins.json")
14: 
15: 
16: def digest(path):
17:     with path.open("rb") as stream:
18:         return hashlib.file_digest(stream, "sha256").hexdigest()
19: 
20: 
21: def install(output):
22:     pins = json.loads(PINS.read_text())
23:     if (platform.system(), platform.machine()) != (pins["platform"]["os"], pins["platform"]["arch"]):
24:         raise RuntimeError("pinned prebuilt Verus requires Linux x86_64; use its native CI runner")
25:     output.mkdir(parents=True, exist_ok=True)
26:     archive = output / pins["asset"]
27:     if not archive.exists():
28:         url = f"https://github.com/verus-lang/verus/releases/download/{pins['release']}/{pins['asset']}"
29:         partial = archive.with_suffix(".partial")
30:         with urllib.request.urlopen(url, timeout=60) as response, partial.open("wb") as target:
31:             shutil.copyfileobj(response, target)
32:         partial.replace(archive)
33:     if digest(archive) != pins["archive_sha256"]:
34:         raise RuntimeError("Verus archive checksum mismatch")
35:     with zipfile.ZipFile(archive) as bundle:
36:         for entry in bundle.infolist():
37:             path = Path(entry.filename)
38:             if path.is_absolute() or ".." in path.parts or path.parts[0] != pins["directory"]:
39:                 raise RuntimeError("unexpected Verus archive path")
40:             target = output / path
```

### distribution/serve-check.sh
```text
1: #!/bin/sh
2: # Check that a bn binary initializes a hub and serves the complete embedded UI.
3: #
4: # Usage: serve-check.sh <path-to-bn>
5: set -eu
6: 
7: work=
8: pid=
9: 
10: fail() {
11:   printf 'serve-check.sh: %s\n' "$1" >&2
12:   exit 1
13: }
14: 
15: cleanup() {
16:   if [ -n "$pid" ]; then
17:     kill "$pid" 2>/dev/null || true
18:     wait "$pid" 2>/dev/null || true
19:   fi
20:   if [ -n "$work" ]; then
21:     rm -rf "$work"
22:   fi
23: }
24: 
25: main() {
```

### tests/domain/config_codec.rs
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
```
