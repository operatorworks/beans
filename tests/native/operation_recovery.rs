use super::*;

fn issue_note(id: &str) -> beans::ops::IssueMutation {
    beans::ops::IssueMutation::new_at(
        beans::vault::Resolved {
            project: b"demo".to_vec(),
            ..Default::default()
        },
        id.into(),
        beans::ops::IssueChange::Note("Identical durable event".into()),
        "Native Tester".into(),
        None,
        time::OffsetDateTime::from_unix_timestamp(1_800_000_000).unwrap(),
    )
}
fn native_hub(s: &Sandbox) -> Hub {
    Hub::new(
        s.path("home/hub"),
        s.path("cache"),
        "main".into(),
        "Native Tester".into(),
        false,
        Duration::ZERO,
    )
    .unwrap()
}
#[test]
fn recovered_operation_does_not_absorb_and_discard_later_hand_edits() {
    let s = initialized();
    let hub = native_hub(&s);
    hook(&hub, "pre-commit", "exit 1");
    let args = [
        "--json",
        "--operation-id",
        "recover-shared",
        "create",
        "Same recovery",
    ];
    assert!(!s.cli(&args).status.success());
    fs::remove_file(hub.dir.join(".git/hooks/pre-commit")).unwrap();
    fs::write(hub.dir.join("hand-written.md"), "preserve exactly\n").unwrap();
    let other = s.clone_hub(&s.path("remote.git"), "other");
    let mut other_args = vec!["--hub", other.dir.to_str().unwrap()];
    other_args.extend(args);
    assert!(s.cli(&other_args).status.success());
    assert!(hub.sync().is_err());
    assert_eq!(
        fs::read_to_string(hub.dir.join("hand-written.md")).unwrap(),
        "preserve exactly\n"
    );
    let owned = hub
        .git(&[
            "log",
            "-1",
            "--format=%H",
            "--",
            ".bn-operations/recover-shared.json",
        ])
        .unwrap();
    assert!(
        !hub.git(&["show", "--format=", "--name-only", &owned])
            .unwrap()
            .contains("hand-written.md")
    );
}
#[test]
fn completed_delete_snapshot_recovers_staged_deletion() {
    let s = initialized();
    let created = parsed(&s.cli(&["--json", "create", "Delete target"]));
    let id = created["id"].as_str().unwrap();
    let hub = native_hub(&s);
    hook(&hub, "pre-commit", "exit 1");
    let args = ["--json", "--operation-id", "recover-delete", "delete", id];
    assert!(!s.cli(&args).status.success());
    fs::remove_file(hub.dir.join(".git/hooks/pre-commit")).unwrap();
    hub.sync().unwrap();
    assert!(
        beans::vault::Index::load(&hub.dir)
            .unwrap()
            .issue_by_id(id.as_bytes())
            .is_none()
    );
    let retry = s.cli(&args);
    assert!(
        retry.status.success(),
        "{}",
        String::from_utf8_lossy(&retry.stderr)
    );
    assert_eq!(parsed(&retry)["receipt"]["publication"], "published");
}
#[test]
fn ignored_returned_paths_recover_an_incomplete_identity_after_add_failure() {
    let s = initialized();
    s.ok(&["project", "create", "demo"]);
    let hub = native_hub(&s);
    fs::write(
        hub.dir.join(".git/info/exclude"),
        "projects/demo/issues/*ignored.md\n",
    )
    .unwrap();
    fs::write(hub.dir.join(".git/index.lock"), "fixture lock").unwrap();
    assert!(
        !s.cli(&[
            "--json",
            "--operation-id",
            "ignored-partial",
            "create",
            "Ignored"
        ])
        .status
        .success()
    );
    fs::remove_file(hub.dir.join(".git/index.lock")).unwrap();
    assert_eq!(hub.git(&["status", "--porcelain"]).unwrap(), "");
    hub.sync().unwrap();
    let other = s.clone_hub(&s.path("remote.git"), "other");
    let retry = s.cli(&[
        "--hub",
        other.dir.to_str().unwrap(),
        "--json",
        "--operation-id",
        "ignored-partial",
        "create",
        "Ignored",
    ]);
    assert!(!retry.status.success());
    assert_eq!(
        beans::vault::Index::load(&other.dir)
            .unwrap()
            .project_issues(b"demo", true)
            .len(),
        1
    );
    let record: Value = serde_json::from_slice(
        &fs::read(other.dir.join(".bn-operations/ignored-partial.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(record["completed"], false);
}
#[test]
fn publication_contention_preserves_previously_completed_events() {
    let s = initialized();
    let created = parsed(&s.cli(&["--json", "create", "Earlier event"]));
    let id = created["id"].as_str().unwrap();
    let mut a = native_hub(&s);
    let mut b = s.clone_hub(&s.path("remote.git"), "other");
    a.no_sync = true;
    b.no_sync = true;
    a.mutate_with_id(&mut issue_note(id), Some("earlier-A"))
        .unwrap();
    b.mutate_with_id(&mut issue_note(id), Some("earlier-B"))
        .unwrap();
    hook(
        &a,
        "pre-push",
        &format!("git -C '{}' push -q origin main", b.dir.display()),
    );
    a.no_sync = false;
    let error = a
        .mutate_with_id(&mut issue_note(id), Some("earlier-A"))
        .unwrap_err();
    assert!(error.to_string().contains("folded"), "{error}");
    assert_eq!(error.receipt().unwrap()["retryable"], false);
    let remote = Command::new("git")
        .arg("-C")
        .arg(s.path("remote.git"))
        .args(["cat-file", "-e", "HEAD:.bn-operations/earlier-A.json"])
        .output()
        .unwrap();
    assert!(!remote.status.success());
}
#[test]
fn corrective_replay_after_two_races_keeps_two_events_and_one_bound_commit() {
    let s = initialized();
    let created = parsed(&s.cli(&["--json", "create", "Two races"]));
    let id = created["id"].as_str().unwrap();
    let a = native_hub(&s);
    let mut b = s.clone_hub(&s.path("remote.git"), "other");
    b.no_sync = true;
    b.mutate_with_id(&mut issue_note(id), Some("two-B"))
        .unwrap();
    hook(
        &a,
        "pre-push",
        &format!(
            "if test ! -f '{}'; then touch '{}'; git -C '{}' push -q origin main; elif test ! -f '{}'; then touch '{}'; echo later > '{}/later.txt'; git -C '{}' add -A; git -C '{}' -c user.name=Other -c user.email=other@example.test commit -qm later; git -C '{}' push -q origin main; fi",
            s.path("one").display(),
            s.path("one").display(),
            b.dir.display(),
            s.path("two").display(),
            s.path("two").display(),
            b.dir.display(),
            b.dir.display(),
            b.dir.display(),
            b.dir.display()
        ),
    );
    let first = a
        .mutate_with_id(&mut issue_note(id), Some("two-A"))
        .unwrap();
    assert!(first.pushed);
    let retry = a
        .mutate_with_id(&mut issue_note(id), Some("two-A"))
        .unwrap();
    assert_eq!(first.sha, retry.sha);
    let index = beans::vault::Index::load(&a.dir).unwrap();
    assert_eq!(
        index
            .issue_by_id(id.as_bytes())
            .unwrap()
            .log
            .iter()
            .filter(|e| e.event.as_bytes() == b"Identical durable event")
            .count(),
        2
    );
}
#[test]
fn conflicting_history_does_not_reject_a_fresh_caller_identity() {
    let s = initialized();
    let a = s.clone_hub(&s.path("remote.git"), "a");
    let b = s.clone_hub(&s.path("remote.git"), "b");
    assert!(
        s.cli(&[
            "--hub",
            a.dir.to_str().unwrap(),
            "--no-sync",
            "--operation-id",
            "contested",
            "create",
            "Local"
        ])
        .status
        .success()
    );
    assert!(
        s.cli(&[
            "--hub",
            b.dir.to_str().unwrap(),
            "--operation-id",
            "contested",
            "create",
            "Remote"
        ])
        .status
        .success()
    );
    let output = s.cli(&[
        "--hub",
        a.dir.to_str().unwrap(),
        "--json",
        "--operation-id",
        "fresh",
        "create",
        "Independent",
    ]);
    assert!(!output.status.success());
    let value = parsed(&output);
    assert_eq!(value["receipt"]["operation_id"], "fresh");
    assert_eq!(value["receipt"]["publication"], "not_applied");
    assert!(value["error"].as_str().unwrap().contains("contested"));
    assert_eq!(
        value["receipt"]["recovery"]
            .as_array()
            .unwrap()
            .last()
            .unwrap(),
        "sync"
    );
}
#[test]
fn losing_intent_reservation_can_retrieve_the_authoritative_winner() {
    let s = initialized();
    let a = native_hub(&s);
    let b = s.clone_hub(&s.path("remote.git"), "other");
    let winner = parsed(&s.cli(&[
        "--hub",
        b.dir.to_str().unwrap(),
        "--json",
        "--no-sync",
        "--operation-id",
        "same-race",
        "create",
        "Winner",
    ]));
    hook(
        &a,
        "pre-push",
        &format!("git -C '{}' push -q origin main", b.dir.display()),
    );
    let losing = s.cli(&["--json", "--operation-id", "same-race", "create", "Loser"]);
    assert!(!losing.status.success());
    let retry = s.cli(&["--json", "--operation-id", "same-race", "create", "Winner"]);
    assert!(
        retry.status.success(),
        "{}",
        String::from_utf8_lossy(&retry.stderr)
    );
    assert_eq!(parsed(&retry)["id"], winner["id"]);
}
#[test]
fn lock_timeout_does_not_read_or_assert_existing_operation_state() {
    let s = initialized();
    let mut hub = native_hub(&s);
    hub.executor.policy.lock_timeout = Duration::ZERO;
    hook(&hub, "pre-commit", "exit 1");
    assert!(
        !s.cli(&["--operation-id", "locked", "create", "Existing"])
            .status
            .success()
    );
    fs::remove_file(hub.dir.join(".git/hooks/pre-commit")).unwrap();
    for completed in [false, true] {
        if completed {
            hub.sync().unwrap();
        }
        let lock = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(hub.lock_path())
            .unwrap();
        assert_eq!(
            unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) },
            0
        );
        let mut op = beans::ops::IssueMutation::new(
            beans::vault::Resolved {
                project: b"demo".to_vec(),
                ..Default::default()
            },
            String::new(),
            beans::ops::IssueChange::Create {
                title: "Existing".into(),
                kind: "task".into(),
                priority: 2,
                description: None,
            },
            "Native Tester".into(),
            None,
        );
        let error = hub.mutate_with_id(&mut op, Some("locked")).unwrap_err();
        let receipt = error.receipt().unwrap();
        assert_eq!(receipt["publication"], "unknown");
        assert_eq!(receipt["retryable"], false);
        assert!(receipt["local_commit"].is_null());
    }
}
#[test]
fn removed_operation_evidence_cannot_reapply_a_completed_note() {
    let s = initialized();
    let created = parsed(&s.cli(&["--json", "create", "Immutable"]));
    let id = created["id"].as_str().unwrap();
    let args = [
        "--json",
        "--operation-id",
        "immutable-note",
        "note",
        id,
        "Only once",
    ];
    assert!(s.cli(&args).status.success());
    let hub = s.path("home/hub");
    let before = git(&hub, &["rev-parse", "HEAD"]);
    fs::remove_file(hub.join(".bn-operations/immutable-note.json")).unwrap();
    assert!(!s.cli(&args).status.success());
    assert_eq!(git(&hub, &["rev-parse", "HEAD"]), before);
    git(
        &hub,
        &["restore", "--", ".bn-operations/immutable-note.json"],
    );
    assert!(s.cli(&args).status.success());
    let index = beans::vault::Index::load(&hub).unwrap();
    assert_eq!(
        index
            .issue_by_id(id.as_bytes())
            .unwrap()
            .log
            .iter()
            .filter(|e| e.event.as_bytes() == b"Only once")
            .count(),
        1
    );
}
#[test]
fn global_memory_identity_ignores_unrelated_repository_discovery() {
    let s = initialized();
    let args = [
        "--json",
        "--operation-id",
        "global-memory",
        "remember",
        "--global",
        "--key",
        "memo",
        "test",
    ];
    let first = parsed(&s.cli(&args));
    let repo = s.path("unrelated");
    fs::create_dir(&repo).unwrap();
    git(&repo, &["init", "--initial-branch=main"]);
    git(
        &repo,
        &[
            "remote",
            "add",
            "origin",
            s.path("remote.git").to_str().unwrap(),
        ],
    );
    let output = Command::new(env!("CARGO_BIN_EXE_bn"))
        .args([
            "--hub",
            s.path("home/hub").to_str().unwrap(),
            "--actor",
            "Native Tester",
        ])
        .args(args)
        .current_dir(&repo)
        .env("BEANS_HOME", s.path("home"))
        .env("BN_NO_UPDATE_CHECK", "1")
        .env_remove("BEANS_PROJECT")
        .env_remove("BN_CONFIG")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(parsed(&output)["commit"], first["commit"]);
}

struct RejectReplay {
    calls: usize,
}
impl Operation for RejectReplay {
    fn intent(&self) -> Value {
        json!({"test":"replay-validation"})
    }
    fn subject(&self) -> String {
        "bn: validation probe".into()
    }
    fn apply(&mut self, hub: &Path) -> Result<Vec<PathBuf>, Error> {
        self.calls += 1;
        if self.calls > 1 {
            return Err(Error::new("updated base rejects operation".into()));
        }
        fs::write(hub.join("probe.txt"), "owned effect\n").unwrap();
        Ok(vec!["probe.txt".into()])
    }
}
#[test]
fn failed_replay_validation_cannot_be_bypassed_by_retry_sync_or_another_mutation() {
    let s = Sandbox::new();
    let remote = s.remote(true);
    let hub = s.clone_hub(&remote, "a");
    let other = s.clone_hub(&remote, "b");
    race_hook(&s, &hub, &other, false, false);
    let error = hub
        .mutate_with_id(&mut RejectReplay { calls: 0 }, Some("blocked-replay"))
        .unwrap_err();
    assert_eq!(error.receipt().unwrap()["retryable"], false);
    assert!(hub.state_path().join("replay-validation.json").exists());
    let mut retry = RejectReplay { calls: 0 };
    assert!(
        hub.mutate_with_id(&mut retry, Some("blocked-replay"))
            .is_err()
    );
    assert_eq!(retry.calls, 0);
    assert!(hub.sync().is_err());
    assert!(hub.mutate(&mut Append::new("unrelated")).is_err());
    let absent = Command::new("git")
        .arg("-C")
        .arg(remote)
        .args(["cat-file", "-e", "HEAD:.bn-operations/blocked-replay.json"])
        .output()
        .unwrap();
    assert!(!absent.status.success());
}
#[test]
fn dependency_cycle_after_rebase_never_becomes_a_published_saved_result() {
    let s = initialized();
    let first = parsed(&s.cli(&["--json", "create", "A"]));
    let second = parsed(&s.cli(&["--json", "create", "B"]));
    let a = first["id"].as_str().unwrap();
    let b = second["id"].as_str().unwrap();
    let hub = native_hub(&s);
    let other = s.clone_hub(&s.path("remote.git"), "other");
    let marker = s.path("edge-raced");
    hook(
        &hub,
        "pre-push",
        &format!(
            "test ! -e '{}' || exit 0\ntouch '{}'\nBN_NO_UPDATE_CHECK=1 BEANS_HOME='{}' BN_ACTOR='Native Tester' '{}' --hub '{}' --project demo dep add '{}' '{}'",
            marker.display(),
            marker.display(),
            s.path("other-home").display(),
            env!("CARGO_BIN_EXE_bn"),
            other.dir.display(),
            b,
            a
        ),
    );
    let args = ["--json", "--operation-id", "edge", "dep", "add", a, b];
    let output = s.cli(&args);
    assert!(!output.status.success());
    assert_eq!(parsed(&output)["receipt"]["retryable"], false);
    assert!(!s.cli(&args).status.success());
    assert!(hub.sync().is_err());
    let verify = s.clone_hub(&s.path("remote.git"), "verify");
    assert!(
        beans::vault::Index::load(&verify.dir)
            .unwrap()
            .cycles()
            .is_empty()
    );
}

#[test]
fn completed_publication_retry_rebases_without_retaining_a_stale_staging_journal() {
    let s = initialized();
    let hub = native_hub(&s);
    hook(&hub, "pre-push", "exit 1");
    let args = [
        "--json",
        "--operation-id",
        "staging-ended",
        "create",
        "Publish later",
    ];
    let first = s.cli(&args);
    assert!(!first.status.success());
    assert!(!hub.state_path().join("op-journal.json").exists());
    assert!(
        hub.git(&["for-each-ref", "--format=%(refname)", "refs/bn/recovery/"])
            .unwrap()
            .is_empty()
    );
    let other = s.clone_hub(&s.path("remote.git"), "other");
    fs::write(other.dir.join("unrelated.md"), "remote change\n").unwrap();
    other.git(&["add", "-A"]).unwrap();
    git(&other.dir, &["commit", "-m", "unrelated change"]);
    other.git(&["push", "origin", "main"]).unwrap();
    let retry = s.cli(&args);
    assert!(!retry.status.success());
    assert_eq!(parsed(&retry)["receipt"]["retryable"], true);
    fs::remove_file(hub.dir.join(".git/hooks/pre-push")).unwrap();
    hub.sync().unwrap();
    let published = parsed(&s.cli(&args));
    assert_eq!(published["id"], parsed(&first)["receipt"]["result"]["id"]);
    assert_eq!(published["receipt"]["publication"], "published");
    assert_eq!(
        fs::read_to_string(hub.dir.join("unrelated.md")).unwrap(),
        "remote change\n"
    );
}

#[test]
fn channel_saved_result_failure_preserves_uncertain_delivery_and_recovery() {
    let s = initialized();
    let channel = parsed(&s.cli(&["--json", "channel", "create", "receipt-room"]));
    let hub = native_hub(&s);
    hook(&hub, "pre-push", "exit 1");
    let args = [
        "--json",
        "--operation-id",
        "channel-receipt",
        "channel",
        "send",
        channel["id"].as_str().unwrap(),
        "--key",
        "same",
        "-d",
        "Keep this message",
    ];
    let first = s.cli(&args);
    let second = s.cli(&args);
    for output in [&first, &second] {
        assert!(!output.status.success());
        let value = parsed(output);
        assert_eq!(value["delivery"], "uncertain");
        assert!(value["retry"].as_str().unwrap().contains("same channel"));
        assert_eq!(value["receipt"]["publication"], "unknown");
        assert_eq!(value["receipt"]["retryable"], true);
    }
    assert_eq!(parsed(&first)["id"], parsed(&second)["id"]);
    assert_eq!(
        parsed(&first)["receipt"]["local_commit"],
        parsed(&second)["receipt"]["local_commit"]
    );
    fs::remove_file(hub.dir.join(".git/hooks/pre-push")).unwrap();
    hub.sync().unwrap();
    assert_eq!(parsed(&s.cli(&args))["delivery"], "published");
}
