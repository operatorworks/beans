#!/bin/sh
# Fixed-build acceptance test. Build first, then isolate every runtime input.
set -eu
cd "$(dirname "$0")/.."
exec python3 -IS - <<'PY'
import http.client
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import tempfile
import time

build = subprocess.run(["cargo", "build", "--locked", "--bin", "bn", "--message-format=json-render-diagnostics"],
                       stdout=subprocess.PIPE, text=True, check=True)
artifacts = (json.loads(line) for line in build.stdout.splitlines())
[binary] = [row["executable"] for row in artifacts if row.get("reason") == "compiler-artifact"
            and row["target"]["name"] == "bn" and row.get("executable")]

def interrupted(signum, frame):
    raise SystemExit(128 + signum)

for signum in (signal.SIGTERM, signal.SIGHUP):
    signal.signal(signum, interrupted)

with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    hub = root / "hub"
    remote = root / "origin.git"
    env = dict(PATH=os.environ["PATH"], HOME=tmp, BEANS_HOME=str(root / "beans"),
               BN_NO_UPDATE_CHECK="1", GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=os.devnull,
               GIT_ALLOW_PROTOCOL="file", GIT_TERMINAL_PROMPT="0",
               GIT_AUTHOR_NAME="Acceptance", GIT_COMMITTER_NAME="Acceptance",
               GIT_AUTHOR_EMAIL="acceptance@example.invalid", GIT_COMMITTER_EMAIL="acceptance@example.invalid")

    def run(*args):
        return subprocess.check_output(args, cwd=root, env=env, text=True, stderr=subprocess.DEVNULL).strip()

    def git(directory, *args):
        return run("git", "-C", directory, *args)

    run("git", "init", "--bare", "--initial-branch=main", remote)
    run("git", "init", "--initial-branch=main", hub)
    git(hub, "remote", "add", "origin", str(remote))
    project = hub / "projects" / "demo"
    (project / "issues").mkdir(parents=True)
    (project / "beans.toml").write_text('name = "demo"\nprefix = "demo"\n')
    git(hub, "add", ".")
    git(hub, "commit", "-qm", "Seed project")
    git(hub, "push", "-u", "origin", "main")
    for opts in [[], ["--push"]]:
        assert git(hub, "remote", "get-url", *opts, "--all", "origin") == str(remote)
    def ref():
        return git(remote, "rev-parse", "refs/heads/main")
    seed = ref()
    assert git(hub, "rev-parse", "HEAD") == seed and not git(hub, "status", "--porcelain")
    launch = root / "launch"
    log = root / "startup"
    with log.open("wb") as diagnostics:
        server = subprocess.Popen([binary, "--hub", hub, "--project", "demo", "serve",
                                   "--port", "0", "--launch-url-file", launch], cwd=root, env=env,
                                  stdout=subprocess.DEVNULL, stderr=diagnostics)
    try:
        for _ in range(120):
            if server.poll() is not None:
                sys.exit("candidate startup failed")
            ready = re.search(rb"^Serving http://127\.0\.0\.1:(\d+)$", log.read_bytes(), re.M)
            if ready and launch.exists():
                port = int(ready[1])
                delivery = re.fullmatch(rf"http://127\.0\.0\.1:{port}/#bn-token=([a-f0-9]{{64}})\n", launch.read_text())
                if delivery:
                    break
            time.sleep(.05)
        else:
            sys.exit("candidate readiness timed out")

        def check(method, route, expected, *, authority=True, origin=True, auth=True, media=True, report=True):
            before = ref()
            headers = {"Host": f"127.0.0.1:{port}" if authority else "invalid.example",
                       "Origin": f"http://127.0.0.1:{port}" if origin else "http://invalid.example",
                       "Content-Type": "application/json" if media else "text/plain"}
            if auth:
                headers["X-Bn-Token"] = delivery[1]
            client = http.client.HTTPConnection("127.0.0.1", port, timeout=4)
            client.request(method, route, json.dumps({"title": "Acceptance control"}) if method == "POST" else None, headers)
            response = client.getresponse()
            status = response.status
            response.read()
            client.close()
            after = ref()
            if report:
                print(method, route.replace("/demo/", "/:project/"), status,
                      "advanced=" + ("yes" if before != after else "no"), flush=True)
            assert before == seed and status == expected
            if expected == 201:
                assert git(remote, "rev-list", "--parents", "-1", after).split() == [after, seed]
                assert "Acceptance control" in git(remote, "grep", "-F", "Acceptance control", after, "--", "projects/demo/issues/")
            else:
                assert after == seed and not git(hub, "status", "--porcelain")

        health = "/api/health"
        issues = "/api/projects/demo/issues"
        check("GET", health, 200, report=False)
        check("GET", health, 421, authority=False)
        check("POST", issues, 421, authority=False)
        check("GET", issues, 421, authority=False)
        check("POST", issues, 403, origin=False)
        check("GET", issues, 401, auth=False)
        check("POST", issues, 415, media=False)
        check("POST", issues, 201)
    finally:
        server.terminate()
        try:
            server.wait(timeout=5)
        except subprocess.TimeoutExpired:
            server.kill()
            server.wait()
PY
