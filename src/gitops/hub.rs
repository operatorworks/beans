//! Shared native Git transaction boundary. Failed effects are retained for sync.
use super::push::PushFailure;
use crate::domain::{error::ErrorCategory, frontmatter::Error};
use beans_kernel::retry::{
    AttemptBudget, RetryAction, RetryFacts, decide_retry, take_push_attempt,
};
use std::path::{Path, PathBuf};

pub trait Operation {
    /// Canonical typed caller intent, excluding generated IDs and timestamps.
    fn intent(&self) -> serde_json::Value;
    fn result(&self) -> serde_json::Value {
        serde_json::Value::Null
    }
    fn restore_result(&mut self, _value: serde_json::Value) -> Result<(), Error> {
        Ok(())
    }

    fn subject(&self) -> String;
    /// After a retry changes ancestry, the Git boundary verifies whether this
    /// invocation's nonce-bearing commit survived. Missing is distinct from a
    /// different writer's identical patch; adapters must reapply their own event.
    fn after_rebase(&mut self, _operation_present: bool) {}
    /// Re-read affected documents on every call; return only relative staged paths.
    fn apply(&mut self, hub: &Path) -> Result<Vec<PathBuf>, Error>;
}
#[derive(Debug, Default)]
pub struct MutationResult {
    pub sha: String,
    pub pushed: bool,
    pub message: String,
    pub receipt: Option<super::Receipt>,
}
pub struct Hub {
    pub dir: PathBuf,
    state: super::state::HubState,
    legacy_cache: PathBuf,
    pub executor: super::GitExecutor,
    pub branch: String,
    pub actor: String,
    pub no_sync: bool,
    pub operation_id: Option<String>,
    pub throttle: std::time::Duration,
}
#[path = "channel_refresh.rs"]
mod channel_refresh;
#[path = "hub_git.rs"]
mod hub_git;
#[path = "hub_state.rs"]
mod hub_state;
#[path = "receipt.rs"]
mod receipt;
pub(crate) use receipt::validate_id as validate_operation_id;
pub use receipt::{Publication, Receipt};
impl Hub {
    fn apply_commit(
        &self,
        op: &mut dyn Operation,
        record: &receipt::Record,
        replay: bool,
    ) -> Result<Option<String>, Error> {
        let nonce = &record.nonce;
        let existing = self.operation_record(&record.operation_id)?;
        if let Some(existing) = &existing {
            record.check(existing)?;
            if !existing.completed {
                return Err(Error::new(
                    "operation has preserved partial effects; reconcile manually before retry"
                        .into(),
                )
                .categorized(ErrorCategory::GitConflict));
            }
            if !replay || existing.nonce != record.nonce {
                op.restore_result(existing.output.clone())?;
                return Ok(Some(self.operation_commit(&record.operation_id)?));
            }
        }
        let journal = serde_json::json!({"subject": op.subject(), "nonce": nonce, "operation_id": record.operation_id});
        self.state.write(
            "op-journal.json",
            &serde_json::to_vec(&journal).map_err(|e| Error::new(e.to_string()))?,
        )?;
        let validating = replay && existing.as_ref().is_some_and(|r| r.nonce == record.nonce);
        if validating {
            self.begin_replay_validation(record)?;
        }
        // Failure retains journal and partial files. Never reset/clean unrelated files.
        let at = std::time::Instant::now();
        let apply = op.apply(&self.dir);
        super::diagnostics::emit(
            self.executor.policy.diagnostics,
            "apply",
            "apply",
            at.elapsed(),
            super::diagnostics::result(&apply),
            None,
        );
        let paths = apply.map_err(|e| {
            if validating {
                e.context(b"replay validation failed; publication is quarantined")
                    .categorized(ErrorCategory::GitConflict)
            } else {
                e
            }
        })?;
        if paths.iter().any(|p| {
            p.is_absolute()
                || p.components()
                    .any(|c| !matches!(c, std::path::Component::Normal(_)))
        }) {
            return Err(Error::new("operation returned unsafe staging path".into()));
        }
        use std::os::unix::ffi::OsStrExt;
        let mut journal = serde_json::json!({"subject":op.subject(),"nonce":nonce,"operation_id":record.operation_id,"paths":paths.iter().map(|p|p.as_os_str().as_bytes()).collect::<Vec<_>>(),"staged":false});
        self.state.write(
            "op-journal.json",
            &serde_json::to_vec(&journal).map_err(|e| Error::new(e.to_string()))?,
        )?;
        // Stage every explicitly owned authored path first, including ignored
        // destinations. A staging failure must never leave a completed result.
        if !paths.is_empty() {
            let mut args = vec![
                std::ffi::OsString::from("add"),
                "-f".into(),
                "-A".into(),
                "--".into(),
            ];
            args.extend(paths.iter().map(|p| p.as_os_str().to_owned()));
            self.raw_git(args, "add")?.checked("add")?;
        }
        let authored = self.raw_git(["diff", "--cached", "--quiet"], "diff")?;
        let staged_changes = match authored.status.code() {
            Some(0) => false,
            Some(1) => true,
            _ => return Err(authored.checked("diff").unwrap_err()),
        };
        journal["staged"] = serde_json::json!(true);
        self.state.write(
            "op-journal.json",
            &serde_json::to_vec(&journal).map_err(|e| Error::new(e.to_string()))?,
        )?;
        let mut completed = record.clone();
        completed.completed = true;
        completed.output = op.result();
        completed.had_effects = if validating {
            let effects = self.raw_git(
                [
                    "diff",
                    "--cached",
                    "--quiet",
                    "HEAD^",
                    "--",
                    ".",
                    ":(exclude).bn-operations",
                ],
                "diff",
            )?;
            match effects.status.code() {
                Some(0) => false,
                Some(1) => true,
                _ => return Err(effects.checked("diff").unwrap_err()),
            }
        } else {
            staged_changes
        };
        if !staged_changes
            && existing
                .as_ref()
                .is_some_and(|r| r.output == completed.output)
        {
            if validating {
                self.finish_replay_validation()?;
            }
            self.clear_journal()?;
            return Ok(None);
        }
        let path = receipt::record_path(&record.operation_id);
        crate::gitops::write_hub_file(
            &self.dir,
            &path,
            &serde_json::to_vec(&completed).map_err(|e| Error::new(e.to_string()))?,
        )?;
        self.raw_git(
            [
                std::ffi::OsStr::new("add"),
                std::ffi::OsStr::new("-f"),
                std::ffi::OsStr::new("--"),
                path.as_os_str(),
            ],
            "add",
        )?
        .checked("add")?;
        // diff --exit-code's 1 means differences; all other errors are fatal.
        let out = self.raw_git(["diff", "--cached", "--quiet"], "diff")?;
        match out.status.code() {
            Some(0) => return Ok(None),
            Some(1) => (),
            _ => return Err(out.checked("diff").unwrap_err()),
        }
        let amend = validating;
        if amend && self.git(&["log", "-1", "--format=%(trailers:key=Bn-Run,valueonly)"])? != *nonce
        {
            return Err(Error::new(
                "current operation is no longer HEAD; preserve unrelated history".into(),
            )
            .categorized(ErrorCategory::GitConflict));
        }
        let tree = self.git(&["write-tree"])?;
        journal["staged_tree"] = serde_json::json!(tree);
        journal["amend"] = serde_json::json!(amend);
        journal["base_head"] = serde_json::json!(self.git(&["rev-parse", "HEAD"])?);
        self.state.write(
            "op-journal.json",
            &serde_json::to_vec(&journal).map_err(|e| Error::new(e.to_string()))?,
        )?;
        self.git(&["update-ref", &format!("refs/bn/recovery/{nonce}"), &tree])?;
        self.commit_paths(&op.subject(), Some(nonce), None, amend)?;
        if self.git(&["rev-parse", "HEAD^{tree}"])? != tree {
            self.begin_replay_validation(record)?;
            return Err(Error::new("commit hook changed the verified operation snapshot; preserve history and reconcile manually".into()).categorized(ErrorCategory::GitConflict));
        }
        if validating {
            self.finish_replay_validation()?;
        }
        // Staging recovery ends at a verified commit. Publication uncertainty
        // lives in the immutable result and receipt, which survive rebasing.
        self.clear_journal()?;
        self.git(&["rev-parse", "HEAD"]).map(Some)
    }
    pub fn mutate(&self, op: &mut dyn Operation) -> Result<MutationResult, Error> {
        super::diagnostics::operation(self.executor.policy.diagnostics, "mutate", || {
            self.mutate_receipted(op, self.operation_id.as_deref())
        })
    }
    pub fn mutate_with_id(
        &self,
        op: &mut dyn Operation,
        id: Option<&str>,
    ) -> Result<MutationResult, Error> {
        super::diagnostics::operation(self.executor.policy.diagnostics, "mutate", || {
            self.mutate_receipted(op, id)
        })
    }
    fn mutate_inner(
        &self,
        op: &mut dyn Operation,
        record: &receipt::Record,
    ) -> Result<MutationResult, Error> {
        let nonce = &record.nonce;
        let mut budget = AttemptBudget::for_mutation();
        let mut result = MutationResult::default();
        let mut replay = false;
        loop {
            if let Some(sha) = self.apply_commit(op, record, replay)? {
                result.sha = sha;
            } else if !self.no_sync && self.ahead()? == 0 {
                self.clear_journal()?;
                result.pushed = true;
                return Ok(result);
            }
            if self.no_sync {
                self.clear_journal()?;
                result.message = "committed locally (--no-sync)".into();
                return Ok(result);
            }
            if !take_push_attempt(&mut budget) {
                return Err(Error::new(format!(
                    "push rejected three times; change retained locally {}; run bn sync",
                    result.sha
                ))
                .categorized(ErrorCategory::GitFailure));
            }
            super::diagnostics::emit(
                self.executor.policy.diagnostics,
                "push_attempt",
                "push",
                std::time::Duration::ZERO,
                "started",
                Some(usize::from(3 - budget.remaining())),
            );
            match self.push() {
                Ok(_) => {
                    self.clear_journal()?;
                    result.pushed = true;
                    return Ok(result);
                }
                Err(PushFailure::Failed(e)) => {
                    return Err(e.context(format!("change committed locally as {}; publication failed; remote outcome may be unknown; run bn sync", result.sha).as_bytes()));
                }
                Err(PushFailure::Contention(_cause)) => {
                    if decide_retry(RetryFacts {
                        operation_present: false,
                        head_is_operation: false,
                        local_commits: usize::MAX,
                        owned_by_run: false,
                        push_attempts: usize::from(3 - budget.remaining()),
                    }) == RetryAction::Exhausted
                    {
                        return Err(Error::new(format!(
                            "push rejected three times; change retained locally {}; run bn sync",
                            result.sha
                        ))
                        .categorized(ErrorCategory::GitFailure));
                    }
                    receipt::backoff(3 - budget.remaining())?;
                    self.git(&["fetch", "--quiet", "origin"])?;
                    let before = self.git(&["rev-parse", "HEAD"])?;
                    let all_protected = self.protected_operations()?;
                    let protected: Vec<_> = all_protected
                        .iter()
                        .filter(|r| r.nonce != record.nonce)
                        .cloned()
                        .collect();
                    let invalid = if all_protected.is_empty() {
                        Default::default()
                    } else {
                        crate::ops::issues::relationship_errors(&self.dir)?
                    };
                    let validating_rebase = self
                        .operation_record(&record.operation_id)?
                        .is_some_and(|r| r.nonce == record.nonce);
                    if validating_rebase {
                        self.begin_replay_validation(record)?;
                    }
                    let rebase = self.git(&["rebase", "--quiet", &self.remote_ref()]);
                    if rebase.is_ok() {
                        self.check_rebased_operations(&before, &protected)?;
                        self.check_rebased_relationships(
                            &before,
                            &invalid,
                            !all_protected.is_empty(),
                        )?;
                        result.sha = self.git(&[
                            "log",
                            "-1",
                            "--format=%H",
                            &format!("--grep=^Bn-Run: {nonce}$"),
                        ])?;
                        let present =
                            self.nonce_present(nonce)? && self.operation_effect_present(record)?;
                        op.after_rebase(present);
                        replay = self
                            .operation_record_at(&record.operation_id, &self.remote_ref())?
                            .is_none();
                        if !replay && validating_rebase {
                            self.finish_replay_validation()?;
                        }
                        continue;
                    }
                    let rebase_error = rebase.unwrap_err();
                    self.abort_rebase(&rebase_error)?;
                    if validating_rebase {
                        self.finish_replay_validation()?;
                    }
                    if matches!(
                        rebase_error.category(),
                        Some(
                            ErrorCategory::GitTimeout
                                | ErrorCategory::GitCleanup
                                | ErrorCategory::GitSignaled
                        )
                    ) {
                        return Err(rebase_error
                            .context(b"retry rebase interrupted; local history preserved"));
                    }
                    // Abort is verified before facts permit any discard.
                    self.preflight()?;
                    if !self.worktree_clean()? {
                        return Err(Error::new(
                            "hub changed during retry; preserve files and run bn sync".into(),
                        )
                        .categorized(ErrorCategory::GitConflict));
                    }
                    let head = self.git(&["rev-parse", "HEAD"])?;
                    let count = self.ahead()?;
                    let owned = self.owned_head(nonce)?;
                    let facts = RetryFacts {
                        operation_present: owned.is_some(),
                        head_is_operation: owned.as_ref() == Some(&head),
                        local_commits: count,
                        owned_by_run: owned.is_some(),
                        push_attempts: usize::from(3 - budget.remaining()),
                    };
                    match decide_retry(facts) {
                        RetryAction::DiscardOwnedAndReplay => {
                            self.git(&["reset", "--hard", "--quiet", &self.remote_ref()])?;
                            self.adopt_operation_reservation(&record.operation_id)?;
                            if self.operation_record(&record.operation_id)?.is_some() {
                                self.clear_journal()?;
                            }
                            result.sha.clear();
                            op.after_rebase(self.nonce_present(nonce)?);
                            replay = true;
                        }
                        _ => {
                            return Err(Error::new(
                                "hub conflict: preserved unowned local commits; run bn sync".into(),
                            )
                            .categorized(ErrorCategory::GitConflict));
                        }
                    }
                }
            }
        }
    }
    pub fn sync(&self) -> Result<(), Error> {
        super::diagnostics::operation(self.executor.policy.diagnostics, "sync", || {
            self.sync_inner()
        })
    }
    fn sync_inner(&self) -> Result<(), Error> {
        let _lock = self.lock()?;
        self.check_replay_validation()?;
        self.legacy_gate()?;
        self.preflight()?;
        self.commit_strays()?;
        let mut budget = AttemptBudget::for_mutation();
        while take_push_attempt(&mut budget) {
            self.git(&["fetch", "--quiet", "origin"])?;
            self.reconcile_completed_operations(None)?;
            self.rebase()?;
            super::diagnostics::emit(
                self.executor.policy.diagnostics,
                "push_attempt",
                "push",
                std::time::Duration::ZERO,
                "started",
                Some(usize::from(3 - budget.remaining())),
            );
            match self.push() {
                Ok(()) => {
                    self.clear_journal()?;
                    return Ok(());
                }
                Err(PushFailure::Failed(e)) => {
                    return Err(e.context(b"sync publication failed; local history preserved"));
                }
                Err(PushFailure::Contention(_cause)) => receipt::backoff(3 - budget.remaining())?,
            }
        }
        Err(
            Error::new("sync push failed after three attempts; local history preserved".into())
                .categorized(ErrorCategory::GitFailure),
        )
    }
}
fn io_error(e: std::io::Error) -> Error {
    Error::new(e.to_string())
}
