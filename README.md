# beans

`bn` (beans) is a git-backed issue tracker and wiki for humans and coding
agents. Issues, prompts, docs, memories, requests, plans, and session handoffs are markdown files with YAML frontmatter
in one git repository, the hub, cloned at `~/.beans/hub`. Every `bn` command
that changes something makes one commit and pushes it, so git is the source
of truth across machines and every change has an author, a time, and a
reason.

The hub is a valid Obsidian vault: issues are notes, `blocked_by` and
`parent` are wikilinks that show up in the graph view, and docs are plain
markdown pages. It also reads well on GitHub without `bn`.

`bn serve` runs a local web app over the hub: an issues board grouped by
workflow status, an issue page with rendered markdown, blockers, children,
backlinks, and log, a dependency graph, a wiki with a page tree and
backlinks, and search. Edits made in the UI go through the same commit
pipeline as the CLI, and edits made in an editor show up in the UI within a
second.

## Install

The latest-release command below requires v0.5.1 or newer to have been promoted
to latest. Before the first compatible promotion, use the source-build path below.

```bash
curl -fsSL https://github.com/operatorworks/beans/releases/latest/download/install.sh | sh
```

The installer downloads the prebuilt `bn` for Linux or macOS on x86_64 or
aarch64, verifies its SHA-256 against the release manifest and installs it into
`$HOME/.local/bin`. It needs `curl`, `awk` and one of `sha256sum`, `shasum` or
`openssl`, never uses `sudo` and never edits shell profiles. `BN_INSTALL_DIR` selects another directory and
`BN_INSTALL_VERSION=vX.Y.Z` installs that release instead of the latest. Linux
binaries are static and need no particular libc. Windows is not supported.

```bash
bn upgrade            # replace this binary with the latest release
bn upgrade --check    # report only
```

`bn upgrade` manages installer-installed binaries; `--version vX.Y.Z` installs
a specific release, which is also the rollback. Restart a running `bn serve`
afterwards. It is unrelated to `bn update <id>`, which edits an issue. Remove
bn with `rm "$HOME/.local/bin/bn"`.

To build from source instead:

```bash
# From a source checkout with Rust 1.98.1 and Node 24:
CARGO_BUILD_JOBS=4 make release-build
# Install the same complete app into Cargo's configured bin directory:
CARGO_BUILD_JOBS=4 make install
# Equivalent direct Cargo install, after building the UI:
make ui-install ui-build
CARGO_BUILD_JOBS=4 cargo install --locked --path .
```

`bn` needs system `git` on PATH. Assets are embedded during compilation;
`make build` works without Node using the committed placeholder, while
`make release-build` and `make install` embed the complete board and wiki.
Prebuilt binaries are published on
[GitHub Releases](https://github.com/operatorworks/beans/releases); no package
registry release exists. `bn upgrade` protects recognized Cargo bin directories and build-tree paths
unless forced; rebuild source installations to update them. Custom install roots
can fall outside this path detection.

Official GitHub manifest installs and upgrades require **v0.5.1 or newer**. Earlier
official release manifests contain retired-origin URLs and cannot be used by the current
installer/updater. Keep those historical assets unchanged.

For v0.5.0 and earlier installed binaries, use a fresh installer; their compiled
default updater uses the retired origin.

For a pinned install, fetch the installer from that tag:

```bash
curl -fsSL https://github.com/operatorworks/beans/releases/download/v0.5.1/install.sh -o install.sh
BN_INSTALL_VERSION=v0.5.1 sh install.sh
```

For a file mirror, place all four raw
assets in `$mirror/releases/download/v0.5.1/`, then generate the manifest with
that exact mirror base and populate both pinned and latest routes:

```bash
(
set -eu
: "${mirror:?set the mirror directory containing the release assets}"
: "${dest:?set the install destination}"
mirror=$(cd "$mirror" && pwd -P)
mkdir -p "$mirror/releases/latest/download"
python3 -S distribution/manifest.py --tag v0.5.1 \
  --base-url "file://$mirror/releases" --dir "$mirror/releases/download/v0.5.1" \
  --output "$mirror/releases/download/v0.5.1/bn-manifest.json"
cp -f "$mirror/releases/download/v0.5.1/bn-manifest.json" "$mirror/releases/latest/download/"
BN_RELEASE_BASE_URL="file://$mirror/releases" BN_INSTALL_DIR="$dest" sh distribution/install.sh
)
```

Clone `https://github.com/operatorworks/beans.git` and check out the desired
release tag, or the pushed candidate SHA before tagging, for a full source install. For a v0.5.1 checkout,
`CARGO_BUILD_JOBS=4 make install VERSION=v0.5.1` explicitly embeds that version. Direct Cargo Git installation is a CLI-only
alternative with the committed placeholder UI:

```bash
BN_VERSION=v0.5.1 CARGO_BUILD_JOBS=4 cargo install --locked --git https://github.com/operatorworks/beans.git --tag v0.5.1 --bin bn beans
```

Use `make install` for the complete board/wiki. Maintain source/Cargo installs
by rebuilding from source. The recognized Cargo bin directories are
`$CARGO_HOME/bin` and `$HOME/.cargo/bin`.

## Quick start

```bash
bn init git@github.com:you/beans-hub.git       # clone the hub repository
cd ~/git/myapp                               # the project is the repository you are in
issue=$(bn create "Fix the login redirect" -p 1 -l bug)
prompt=$(printf 'Review the redirect fix and record evidence.\n' | bn prompt create "Review login redirect" --to reviewer --issue "$issue" --stdin)
BN_ACTOR=reviewer bn prompt inbox
BN_ACTOR=reviewer bn prompt update "$prompt" --claim
BN_ACTOR=reviewer bn prompt update "$prompt" --status completed --note "reviewed in the linked issue"
bn ready                                     # issues with no open blockers
bn update "$issue" --claim
bn close "$issue" -r "shipped in 4c1d2e"
bn plan init "Add authentication" --output ./auth-plan
bn plan validate ./auth-plan
bn plan put ./auth-plan
bn serve --host 127.0.0.1 --port 3000          # leave this running in its terminal
# Open http://127.0.0.1:3000 in your browser; use a second terminal for bn prime.
bn prime                                     # the rules, for agents
```

## Hub layout

```text
~/.beans/
├── config.toml                  actor, hub.remote, hub.branch, fetch.throttle, git policy
├── cache/                       legacy evidence only
├── .beans-state/hub/            clone-scoped lock, stamps, operation journal
└── hub/                         git clone; one Obsidian vault
    ├── beans.toml               [workflow] [types] [ids]
    ├── docs/                    hub-wide wiki
    ├── memories/                hub-wide memories
    └── projects/<name>/
        ├── beans.toml           name, prefix, remotes
        ├── issues/<id>-<slug>.md
        ├── prompts/<id>-<slug>.md
        ├── requests/<id>-<slug>.md
        ├── archive/<YYYY>/<id>-<slug>.md
        ├── docs/
        ├── memories/<key>.md
        ├── handoffs/<id>-<slug>.md
        ├── handoffs/archive/<YYYY>/<id>-<slug>.md
        ├── plans/<id>-<slug>/plan.md
        └── templates/<type>.md
```

The complete [CLI command/flag reference](docs/cli.md) covers output, exit codes and shell/browser integration; the [server reference](docs/server.md) covers HTTP, rendering and filesystem security.

The file format is specified in [`docs/format.md`](docs/format.md); `bn`
preserves every key, comment, and line it does not own, so hand edits in
Obsidian or any editor are first class. The next `bn` command commits them
as `bn: hand edits`.

Requests are durable project-scoped Markdown artifacts: use `bn request
create`, then `bn request link` to associate work. Their fixed lifecycle is
managed from the CLI; `bn serve` offers read-only browsing, search, and issue
relationship summaries.

Prompts are one-off instructions or delegations between actor identities. Use
`bn prompt create` to send one, `bn prompt inbox` to discover addressed work,
and claim it before acting. Prompts are coordination records, not reusable
templates and not authorization. No authentication is performed for `from`,
`to`, or `claimed_by`. Requests capture desired project outcomes; issues execute and
track durable work; prompts may link one issue without becoming a dependency;
handoffs preserve continuation context for a later session. Plans describe and
bind structured execution, while docs and memories retain reference knowledge;
none is an implicit prompt inbox. Prompt browsing in `bn serve` is read-only.

Plans can track execution without changing their authored lifecycle: publish a
bundle, create its issues, run `bn plan link PLAN NODE ISSUE`, then `bn sync`
and `bn plan status PLAN --json`. A stale `plan put` is rejected; retrieve and
merge the latest bundle rather than overwriting newer bindings.

## Development

```bash
make ci               # UI and native checks: UI tests and build, vet, lint, Rust tests, build, tidy check, distribution tests
make build            # bin/bn embedding whatever ui/dist holds
cargo build --locked
scripts/manual-prompt-journey.sh  # disposable bare hub, two homes/clones, CLI + read-only HTTP
```

The prompt journey uses only a `mktemp` directory, cleans it on exit, and never
reads or writes the user's Beans home. Set `BN_BIN=/absolute/path/to/bn` to
exercise another binary.

Decisions and their reasons are in [`docs/decisions.md`](docs/decisions.md).
`AGENTS.md` and `CLAUDE.md` are the instructions for AI coding agents.

## License

MIT. See [LICENSE](LICENSE).

Clone identity, process budgets, failure recovery and diagnostic timings are
documented in [Git write coordination](docs/git-coordination.md).
