use super::*;
use serde_json::{Value, json};

fn parsed(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: stdout={} stderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}
fn initialized() -> Sandbox {
    let s = Sandbox::new();
    let remote = s.remote(true);
    s.ok(&["init", remote.to_str().unwrap()]);
    s
}
#[test]
fn caller_id_restores_create_result_and_rejects_changed_intent_in_any_clone() {
    let s = initialized();
    let args = [
        "--json",
        "--operation-id",
        "create-one",
        "create",
        "Equal titles are allowed",
    ];
    let first = parsed(&s.cli(&args));
    assert_eq!(first["receipt"]["publication"], "published");
    assert_eq!(first["receipt"]["operation_id"], "create-one");
    let second = parsed(&s.cli(&args));
    assert_eq!(first["id"], second["id"]);
    assert_eq!(first["commit"], second["commit"]);
    let head = git(&s.path("home/hub"), &["rev-parse", "HEAD"]);
    for extra in [vec!["--label", "changed"], vec!["--priority", "1"]] {
        let mut changed = args.to_vec();
        changed.extend(extra);
        let output = s.cli(&changed);
        assert!(!output.status.success());
        assert!(
            parsed(&output)["error"]
                .as_str()
                .unwrap()
                .contains("intent digest")
        );
    }
    assert_eq!(head, git(&s.path("home/hub"), &["rev-parse", "HEAD"]));
    let clone = s.path("other-clone");
    git(
        &s.0,
        &[
            "clone",
            s.path("remote.git").to_str().unwrap(),
            clone.to_str().unwrap(),
        ],
    );
    let mut other = vec!["--hub", clone.to_str().unwrap()];
    other.extend(args);
    assert_eq!(parsed(&s.cli(&other))["id"], first["id"]);
    let distinct = parsed(&s.cli(&[
        "--json",
        "--operation-id",
        "create-two",
        "create",
        "Equal titles are allowed",
    ]));
    assert_ne!(distinct["id"], first["id"]);
}
#[test]
fn publication_failure_has_stdout_receipt_and_retry_publishes_original_result() {
    let s = initialized();
    let hub = Hub::new(
        s.path("home/hub"),
        s.path("cache"),
        "main".into(),
        "Native Tester".into(),
        false,
        Duration::ZERO,
    )
    .unwrap();
    hook(&hub, "pre-push", "exit 1");
    let args = [
        "--json",
        "--operation-id",
        "offline-create",
        "create",
        "Retain this result",
    ];
    let failed = s.cli(&args);
    assert!(!failed.status.success());
    let receipt = parsed(&failed)["receipt"].clone();
    assert_eq!(receipt["publication"], "unknown");
    assert_eq!(receipt["retryable"], true);
    assert!(receipt["local_commit"].as_str().is_some());
    assert_eq!(
        receipt["recovery"],
        json!(["bn", "--hub", hub.dir, "--branch", "main", "sync"])
    );
    fs::remove_file(hub.dir.join(".git/hooks/pre-push")).unwrap();
    let retried = parsed(&s.cli(&args));
    assert_eq!(retried["receipt"]["publication"], "published");
    assert_eq!(retried["id"], receipt["result"]["id"]);
    assert_eq!(retried["commit"], receipt["local_commit"]);
}
#[test]
fn local_only_receipt_survives_sync_and_repeated_note_does_not_duplicate_log() {
    let s = initialized();
    let first = parsed(&s.cli(&[
        "--json",
        "--no-sync",
        "--operation-id",
        "local",
        "create",
        "Local receipt",
    ]));
    assert_eq!(first["receipt"]["publication"], "local_only");
    s.ok(&["sync"]);
    let retried = parsed(&s.cli(&[
        "--json",
        "--operation-id",
        "local",
        "create",
        "Local receipt",
    ]));
    assert_eq!(retried["id"], first["id"]);
    let id = first["id"].as_str().unwrap();
    let args = [
        "--json",
        "--operation-id",
        "note-once",
        "note",
        id,
        "Exactly once",
    ];
    assert!(s.cli(&args).status.success());
    assert!(s.cli(&args).status.success());
    let shown = parsed(&s.cli(&["--json", "show", id]));
    assert_eq!(
        shown["log"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["event"] == "Exactly once")
            .count(),
        1
    );
}
struct Partial {
    calls: usize,
}
impl Operation for Partial {
    fn intent(&self) -> serde_json::Value {
        serde_json::json!({"test_operation":self.subject()})
    }
    fn subject(&self) -> String {
        "partial".into()
    }
    fn apply(&mut self, hub: &Path) -> Result<Vec<PathBuf>, Error> {
        self.calls += 1;
        fs::write(hub.join("partial.txt"), "authored bytes").unwrap();
        Err(Error::new("injected stop after write".into()))
    }
}
#[test]
fn interrupted_apply_reservation_blocks_automatic_reapplication() {
    let s = Sandbox::new();
    let remote = s.remote(true);
    let mut hub = s.clone_hub(&remote, "hub");
    hub.operation_id = Some("partial".into());
    let first = hub.mutate(&mut Partial { calls: 0 }).unwrap_err();
    assert_eq!(first.receipt().unwrap()["retryable"], false);
    let mut retry = Partial { calls: 0 };
    let error = hub.mutate(&mut retry).unwrap_err();
    assert!(error.to_string().contains("interrupted operation"));
    assert_eq!(retry.calls, 0);
    assert_eq!(
        fs::read_to_string(hub.dir.join("partial.txt")).unwrap(),
        "authored bytes"
    );
}
#[test]
fn commit_failure_can_be_recovered_without_reapplying_completed_effect() {
    let s = initialized();
    let hub = Hub::new(
        s.path("home/hub"),
        s.path("cache"),
        "main".into(),
        "Native Tester".into(),
        false,
        Duration::ZERO,
    )
    .unwrap();
    hook(&hub, "pre-commit", "exit 1");
    let args = [
        "--json",
        "--operation-id",
        "commit-stop",
        "create",
        "Completed apply",
    ];
    let failed = s.cli(&args);
    assert!(!failed.status.success());
    assert_eq!(parsed(&failed)["receipt"]["retryable"], false);
    fs::remove_file(hub.dir.join(".git/hooks/pre-commit")).unwrap();
    s.ok(&["sync"]);
    let retried = s.cli(&args);
    assert!(
        retried.status.success(),
        "{}",
        String::from_utf8_lossy(&retried.stderr)
    );
    assert!(
        parsed(&retried)["id"]
            .as_str()
            .is_some_and(|id| !id.is_empty())
    );
    assert_eq!(
        beans::vault::Index::load(&hub.dir)
            .unwrap()
            .project_issues(b"demo", true)
            .len(),
        1
    );
}

fn concurrent_creates(same_id: bool) {
    let s = initialized();
    let count = if same_id { 2 } else { 8 };
    let hubs: Vec<_> = (0..count)
        .map(|i| s.clone_hub(&s.path("remote.git"), &format!("writer-{i}")))
        .collect();
    for (i, hub) in hubs.iter().enumerate() {
        hook(
            hub,
            "pre-push",
            &format!(
                "touch '{}/arrived-{i}'\nwhile test \"$(find '{}' -maxdepth 1 -name 'arrived-*' | wc -l)\" -lt {count}; do sleep 0.01; done",
                s.0.display(),
                s.0.display()
            ),
        );
    }
    let results = std::thread::scope(|scope| {
        let handles: Vec<_> = hubs
            .iter()
            .enumerate()
            .map(|(i, hub)| {
                let s = &s;
                scope.spawn(move || {
                    let op_id = if same_id {
                        "same".to_string()
                    } else {
                        format!("writer-{i}")
                    };
                    let args = [
                        "--hub",
                        hub.dir.to_str().unwrap(),
                        "--json",
                        "--operation-id",
                        &op_id,
                        "create",
                        "Identical title",
                    ];
                    let output = s.cli(&args);
                    let first = parsed(&output);
                    if !output.status.success() {
                        assert!(first["receipt"]["local_commit"].is_string(), "{first}");
                        assert_eq!(first["receipt"]["retryable"], true);
                    }
                    (op_id, first)
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .collect::<Vec<_>>()
    });
    let mut ids = std::collections::BTreeSet::new();
    for (hub, (op_id, first)) in hubs.iter().zip(results) {
        let output = s.cli(&[
            "--hub",
            hub.dir.to_str().unwrap(),
            "--json",
            "--operation-id",
            &op_id,
            "create",
            "Identical title",
        ]);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let value = parsed(&output);
        let original = if first["id"].is_string() {
            &first["id"]
        } else {
            &first["receipt"]["result"]["id"]
        };
        assert_eq!(&value["id"], original);
        ids.insert(value["id"].as_str().unwrap().to_owned());
    }
    assert_eq!(ids.len(), if same_id { 1 } else { 8 });
    let check = s.clone_hub(&s.path("remote.git"), "check");
    assert_eq!(
        beans::vault::Index::load(&check.dir)
            .unwrap()
            .project_issues(b"demo", true)
            .len(),
        ids.len()
    );
}
#[test]
fn eight_push_racers_keep_receipts_and_same_id_recovery_never_duplicates() {
    concurrent_creates(false);
}
#[test]
fn simultaneous_same_id_creates_converge_to_one_result() {
    concurrent_creates(true);
}

#[test]
fn explicit_plan_id_keeps_retry_payload_and_returns_original_receipt() {
    let s = initialized();
    s.ok(&["project", "create", "demo"]);
    let draft = s.path("draft");
    s.ok(&[
        "plan",
        "init",
        "Retry plan",
        "--output",
        draft.to_str().unwrap(),
    ]);
    let before = fs::read(draft.join("plan.md")).unwrap();
    let args = [
        "--json",
        "--operation-id",
        "plan-once",
        "plan",
        "put",
        draft.to_str().unwrap(),
    ];
    let first = s.cli(&args);
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert_eq!(fs::read(draft.join("plan.md")).unwrap(), before);
    let second = s.cli(&args);
    assert!(
        second.status.success(),
        "{}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(parsed(&first)["commit"], parsed(&second)["commit"]);
}

#[test]
fn publication_only_retry_stays_restore_only_after_contention() {
    let s = initialized();
    let created = parsed(&s.cli(&["--json", "create", "Note target"]));
    let id = created["id"].as_str().unwrap();
    let mut hub = Hub::new(
        s.path("home/hub"),
        s.path("cache"),
        "main".into(),
        "Native Tester".into(),
        true,
        Duration::ZERO,
    )
    .unwrap();
    let resolved = beans::vault::Resolved {
        project: b"demo".to_vec(),
        ..Default::default()
    };
    let note = |seconds| {
        beans::ops::IssueMutation::new_at(
            resolved.clone(),
            id.into(),
            beans::ops::IssueChange::Note("Once despite contention".into()),
            "Native Tester".into(),
            None,
            time::OffsetDateTime::from_unix_timestamp(seconds).unwrap(),
        )
    };
    hub.mutate_with_id(&mut note(1_800_000_000), Some("publication-only"))
        .unwrap();
    let competitor = s.clone_hub(&s.path("remote.git"), "other");
    race_hook(&s, &hub, &competitor, false, false);
    hub.no_sync = false;
    let result = hub
        .mutate_with_id(&mut note(1_800_000_001), Some("publication-only"))
        .unwrap();
    assert!(result.pushed);
    let index = beans::vault::Index::load(&hub.dir).unwrap();
    assert_eq!(
        index
            .issue_by_id(id.as_bytes())
            .unwrap()
            .log
            .iter()
            .filter(|e| e.event.as_bytes() == b"Once despite contention")
            .count(),
        1
    );
}

#[test]
fn initial_and_sync_rebases_cannot_publish_a_folded_distinct_event() {
    let s = initialized();
    let created = parsed(&s.cli(&["--json", "create", "Fold target"]));
    let id = created["id"].as_str().unwrap();
    let mut a = Hub::new(
        s.path("home/hub"),
        s.path("cache"),
        "main".into(),
        "Native Tester".into(),
        true,
        Duration::ZERO,
    )
    .unwrap();
    let b = s.clone_hub(&s.path("remote.git"), "other");
    let note = || {
        beans::ops::IssueMutation::new_at(
            beans::vault::Resolved {
                project: b"demo".to_vec(),
                ..Default::default()
            },
            id.into(),
            beans::ops::IssueChange::Note("identical event".into()),
            "Native Tester".into(),
            None,
            time::OffsetDateTime::from_unix_timestamp(1_800_000_000).unwrap(),
        )
    };
    a.mutate_with_id(&mut note(), Some("event-A")).unwrap();
    let original = a.git(&["rev-parse", "HEAD"]).unwrap();
    b.mutate_with_id(&mut note(), Some("event-B")).unwrap();
    a.no_sync = false;
    let error = a.mutate_with_id(&mut note(), Some("event-A")).unwrap_err();
    assert!(error.to_string().contains("folded"), "{error}");
    assert_eq!(error.receipt().unwrap()["retryable"], false);
    assert_eq!(a.git(&["rev-parse", "HEAD"]).unwrap(), original);
    assert!(a.sync().unwrap_err().to_string().contains("folded"));
    assert_eq!(a.git(&["rev-parse", "HEAD"]).unwrap(), original);
    let absent = Command::new("git")
        .arg("-C")
        .arg(s.path("remote.git"))
        .args(["cat-file", "-e", "HEAD:.bn-operations/event-A.json"])
        .output()
        .unwrap();
    assert!(!absent.status.success());
}

#[test]
fn offline_same_id_results_converge_and_unrelated_history_is_preserved() {
    for unrelated in [false, true] {
        let s = initialized();
        let a = s.clone_hub(&s.path("remote.git"), "offline");
        let b = s.clone_hub(&s.path("remote.git"), "online");
        if unrelated {
            fs::write(a.dir.join("unrelated.txt"), "keep this commit").unwrap();
            git(&a.dir, &["add", "-A"]);
            git(&a.dir, &["commit", "-m", "unrelated"]);
        }
        let local = s.cli(&[
            "--hub",
            a.dir.to_str().unwrap(),
            "--json",
            "--no-sync",
            "--operation-id",
            "offline-race",
            "create",
            "Same offline intent",
        ]);
        assert!(local.status.success());
        let before = a.git(&["rev-parse", "HEAD"]).unwrap();
        let winner = parsed(&s.cli(&[
            "--hub",
            b.dir.to_str().unwrap(),
            "--json",
            "--operation-id",
            "offline-race",
            "create",
            "Same offline intent",
        ]));
        let retry = s.cli(&[
            "--hub",
            a.dir.to_str().unwrap(),
            "--json",
            "--operation-id",
            "offline-race",
            "create",
            "Same offline intent",
        ]);
        if unrelated {
            assert!(!retry.status.success());
            assert_eq!(parsed(&retry)["receipt"]["retryable"], false);
            assert_eq!(a.git(&["rev-parse", "HEAD"]).unwrap(), before);
            assert_eq!(
                fs::read_to_string(a.dir.join("unrelated.txt")).unwrap(),
                "keep this commit"
            );
        } else {
            assert!(
                retry.status.success(),
                "{}",
                String::from_utf8_lossy(&retry.stderr)
            );
            assert_eq!(parsed(&retry)["id"], winner["id"]);
            assert_eq!(
                beans::vault::Index::load(&a.dir)
                    .unwrap()
                    .project_issues(b"demo", true)
                    .len(),
                1
            );
        }
    }
}

#[test]
fn rejected_fresh_clone_intent_does_not_poison_the_original_identity() {
    let s = initialized();
    let original = parsed(&s.cli(&["--json", "--operation-id", "existing", "create", "Correct"]));
    let other = s.clone_hub(&s.path("remote.git"), "other");
    let wrong = s.cli(&[
        "--hub",
        other.dir.to_str().unwrap(),
        "--json",
        "--operation-id",
        "existing",
        "create",
        "Wrong",
    ]);
    assert!(!wrong.status.success());
    let right = s.cli(&[
        "--hub",
        other.dir.to_str().unwrap(),
        "--json",
        "--operation-id",
        "existing",
        "create",
        "Correct",
    ]);
    assert!(
        right.status.success(),
        "{}",
        String::from_utf8_lossy(&right.stderr)
    );
    assert_eq!(parsed(&right)["id"], original["id"]);
}

#[test]
fn ignored_owned_files_and_result_records_are_published_together() {
    let s = initialized();
    fs::write(
        s.path("home/hub/.git/info/exclude"),
        "projects/demo/issues/*ignored.md\n.bn-operations/\n",
    )
    .unwrap();
    let output = s.cli(&["--json", "--operation-id", "ignored", "create", "Ignored"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value = parsed(&output);
    let other = s.clone_hub(&s.path("remote.git"), "check");
    assert!(
        beans::vault::Index::load(&other.dir)
            .unwrap()
            .issue_by_id(value["id"].as_str().unwrap().as_bytes())
            .is_some()
    );
    assert_eq!(
        parsed(&s.cli(&["--json", "--operation-id", "ignored", "create", "Ignored"]))["id"],
        value["id"]
    );
}

#[test]
fn git_lookup_failure_never_authorizes_duplicate_apply() {
    let s = initialized();
    let original = parsed(&s.cli(&["--json", "--operation-id", "lookup", "create", "Existing"]));
    let other = s.clone_hub(&s.path("remote.git"), "other");
    let tools = s.path("lookup-tools");
    fs::create_dir(&tools).unwrap();
    let wrapper = tools.join("git");
    for phase in ["ls-tree", "cat-file"] {
        fs::write(&wrapper,format!("#!/bin/sh\nfor arg in \"$@\"; do if test \"$arg\" = {phase}; then echo 'fatal: unable to read tree' >&2; exit 128; fi; done\nexec /usr/bin/git \"$@\"\n")).unwrap();
        fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755)).unwrap();
        let before = other.git(&["rev-parse", "HEAD"]).unwrap();
        let output = s.cli_env(
            &[
                "--hub",
                other.dir.to_str().unwrap(),
                "--json",
                "--no-sync",
                "--operation-id",
                "lookup",
                "create",
                "Existing",
            ],
            &[
                ("BN_ACTOR", "Native Tester"),
                ("PATH", &format!("{}:/usr/bin:/bin", tools.display())),
            ],
        );
        assert!(!output.status.success());
        assert_eq!(other.git(&["rev-parse", "HEAD"]).unwrap(), before);
        assert!(
            beans::vault::Index::load(&other.dir)
                .unwrap()
                .issue_by_id(original["id"].as_str().unwrap().as_bytes())
                .is_some()
        );
    }
}

#[test]
fn close_suggestions_are_saved_with_the_original_result() {
    let s = initialized();
    let blocker = parsed(&s.cli(&["--json", "create", "Blocker"]));
    let blocker = blocker["id"].as_str().unwrap();
    s.ok(&["create", "Dependent", "--blocked-by", blocker]);
    let args = [
        "--json",
        "--operation-id",
        "close-suggestions",
        "close",
        blocker,
        "-r",
        "done",
        "--suggest-next",
    ];
    let first = parsed(&s.cli(&args));
    let second = parsed(&s.cli(&args));
    assert_eq!(first["next_ready"].as_array().unwrap().len(), 1);
    assert_eq!(first["next_ready"], second["next_ready"]);
    assert_eq!(first["commit"], second["commit"]);
}

#[test]
fn explicit_batch_restore_is_rejected_before_any_target_changes() {
    let s = initialized();
    s.ok(&["project", "create", "demo"]);
    let file = s.path("handoff.md");
    fs::write(&file, "continuation\n").unwrap();
    let a = s
        .ok(&["handoff", "create", "--file", file.to_str().unwrap()])
        .trim()
        .to_owned();
    let b = s
        .ok(&["handoff", "create", "--file", file.to_str().unwrap()])
        .trim()
        .to_owned();
    s.ok(&["handoff", "archive", &a, &b]);
    let head = git(&s.path("home/hub"), &["rev-parse", "HEAD"]);
    let output = s.cli(&[
        "--operation-id",
        "restore-two",
        "handoff",
        "restore",
        &a,
        &b,
    ]);
    assert!(!output.status.success());
    assert_eq!(git(&s.path("home/hub"), &["rev-parse", "HEAD"]), head);
    assert_eq!(git(&s.path("home/hub"), &["status", "--porcelain"]), "");
}

#[test]
fn plan_writeback_failure_retains_the_published_receipt() {
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let s = initialized();
    s.ok(&["project", "create", "demo"]);
    let draft = s.path("draft");
    s.ok(&[
        "plan",
        "init",
        "Read only draft",
        "--output",
        draft.to_str().unwrap(),
    ]);
    fs::set_permissions(&draft, fs::Permissions::from_mode(0o555)).unwrap();
    let output = s.cli(&["--json", "plan", "put", draft.to_str().unwrap()]);
    fs::set_permissions(&draft, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(!output.status.success());
    let value = parsed(&output);
    assert_eq!(value["receipt"]["publication"], "published");
    assert_eq!(value["local_revision_refreshed"], false);
}

#[test]
fn native_hub_path_recovery_environment_is_lossless_and_executable() {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let s = Sandbox::new();
    let remote = s.remote(true);
    let old = s.clone_hub(&remote, "old");
    let raw = s.0.join(std::ffi::OsString::from_vec(b"hub-\xff".to_vec()));
    fs::rename(&old.dir, &raw).unwrap();
    let hub = Hub::new(
        raw.clone(),
        s.path("cache"),
        "main".into(),
        "Native Tester".into(),
        true,
        Duration::ZERO,
    )
    .unwrap();
    let mut op = beans::ops::IssueMutation::new(
        beans::vault::Resolved {
            project: b"demo".to_vec(),
            ..Default::default()
        },
        String::new(),
        beans::ops::IssueChange::Create {
            title: "Native path".into(),
            kind: "task".into(),
            priority: 2,
            description: None,
        },
        "Native Tester".into(),
        None,
    );
    let result = hub.mutate_with_id(&mut op, Some("native-path")).unwrap();
    let receipt = result.receipt.unwrap();
    assert_eq!(
        receipt.recovery_env["BEANS_HUB"],
        raw.as_os_str().as_bytes()
    );
    let output = Command::new(env!("CARGO_BIN_EXE_bn"))
        .args(&receipt.recovery[1..])
        .env(
            "BEANS_HUB",
            std::ffi::OsString::from_vec(receipt.recovery_env["BEANS_HUB"].clone()),
        )
        .env("BEANS_HOME", s.path("home"))
        .env("BN_NO_UPDATE_CHECK", "1")
        .env_remove("BN_CONFIG")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn sync_publishes_partial_identity_as_incomplete_and_other_clones_cannot_reapply() {
    let s = Sandbox::new();
    let remote = s.remote(true);
    let a = s.clone_hub(&remote, "a");
    a.mutate_with_id(&mut Partial { calls: 0 }, Some("partial-global"))
        .unwrap_err();
    a.sync().unwrap();
    let b = s.clone_hub(&remote, "b");
    let mut retry = Partial { calls: 0 };
    let error = b
        .mutate_with_id(&mut retry, Some("partial-global"))
        .unwrap_err();
    assert_eq!(retry.calls, 0);
    assert_eq!(error.receipt().unwrap()["retryable"], false);
    assert_eq!(error.receipt().unwrap()["publication"], "unknown");
    assert!(error.receipt().unwrap()["local_commit"].is_string());
    let record: Value = serde_json::from_slice(
        &fs::read(b.dir.join(".bn-operations/partial-global.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(record["completed"], false);
}

#[path = "operation_recovery.rs"]
mod recovery;
