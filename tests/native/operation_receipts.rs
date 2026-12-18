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
