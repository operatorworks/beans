//! Durable caller reservations and immutable, Git-published operation results.
use super::{Hub, MutationResult, Operation};
use crate::domain::{error::ErrorCategory, frontmatter::Error};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Publication {
    NotApplied,
    LocalOnly,
    Unknown,
    Published,
    Rejected,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Receipt {
    pub operation_id: String,
    pub intent_digest: String,
    pub local_commit: Option<String>,
    pub remote_ref: String,
    pub publication: Publication,
    pub remote: String,
    pub recovery_instructions: String,
    pub retryable: bool,
    pub recovery: Vec<String>,
    pub result: Value,
    pub recovery_env: std::collections::BTreeMap<String, Vec<u8>>,
}
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Record {
    pub operation_id: String,
    pub intent_digest: String,
    pub nonce: String,
    pub output: Value,
    pub apply_started: bool,
    pub had_effects: bool,
    pub completed: bool,
}
impl Record {
    pub(super) fn check(&self, existing: &Self) -> Result<(), Error> {
        if existing.operation_id != self.operation_id
            || existing.intent_digest != self.intent_digest
        {
            return Err(
                Error::new("operation ID reused with mismatched intent digest".into())
                    .categorized(ErrorCategory::OperationConflict),
            );
        }
        Ok(())
    }
}
pub(super) fn record_path(id: &str) -> PathBuf {
    PathBuf::from(".bn-operations").join(format!("{id}.json"))
}
pub(crate) fn validate_id(id: &str) -> Result<(), Error> {
    if id.is_empty()
        || id.len() > 128
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
    {
        return Err(Error::new(
            "operation ID must contain 1 to 128 ASCII letters, digits, hyphens or underscores"
                .into(),
        ));
    }
    Ok(())
}
fn state_name(id: &str) -> String {
    format!("operation-{id}.json")
}
fn random_id() -> Result<String, Error> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|e| Error::new(e.to_string()))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}
pub(super) fn backoff(attempt: u8) -> Result<(), Error> {
    let mut bytes = [0; 2];
    getrandom::fill(&mut bytes).map_err(|e| Error::new(e.to_string()))?;
    let cap = 100u64 << attempt.min(3);
    std::thread::sleep(std::time::Duration::from_millis(
        25 + u64::from(u16::from_ne_bytes(bytes)) % cap,
    ));
    Ok(())
}
impl Hub {
    fn pending_operation_records(&self) -> Result<Vec<Record>, Error> {
        let remote = self.remote_ref();
        let paths = self.git(&[
            "diff",
            "--name-only",
            &format!("{remote}...HEAD"),
            "--",
            ".bn-operations",
        ])?;
        let mut records = Vec::new();
        for path in paths.lines() {
            let Some(id) = path
                .strip_prefix(".bn-operations/")
                .and_then(|p| p.strip_suffix(".json"))
            else {
                return Err(Error::new("invalid operation result path".into()));
            };
            validate_id(id)?;
            if let Some(record) = self.operation_record(id)? {
                records.push(record);
            }
        }
        Ok(records)
    }
    /// A completed remote intent may supersede only one proven equivalent local
    /// commit. This is result reconciliation, never permission to replay an old run.
    pub(super) fn reconcile_completed_operations(&self, caller: Option<&str>) -> Result<(), Error> {
        for local in self.pending_operation_records()? {
            let Some(remote) = self.operation_record_at(&local.operation_id, &self.remote_ref())?
            else {
                continue;
            };
            if let Err(e) = local.check(&remote) {
                if caller == Some(local.operation_id.as_str()) {
                    return Err(e);
                }
                return Err(e.context(format!("pending operation {} conflicts with origin; reconcile retained history",local.operation_id).as_bytes()).categorized(ErrorCategory::GitConflict));
            }
            if !local.completed || !remote.completed {
                return Err(
                    Error::new("partial operation requires manual reconciliation".into())
                        .categorized(ErrorCategory::GitConflict),
                );
            }
            let head = self.git(&["rev-parse", "HEAD"])?;
            if self.operation_commit(&local.operation_id)? != head
                || self.owned_head(&local.nonce)?.as_ref() != Some(&head)
                || !self.worktree_clean()?
            {
                return Err(Error::new("equivalent remote operation exists but unrelated local history requires manual reconciliation".into()).categorized(ErrorCategory::GitConflict));
            }
            self.git(&["reset", "--hard", "--quiet", &self.remote_ref()])?;
            self.save_operation(&remote)?;
            self.clear_journal()?;
        }
        Ok(())
    }
    pub(super) fn protected_operations(&self) -> Result<Vec<Record>, Error> {
        self.pending_operation_records()
            .map(|records| records.into_iter().filter(|r| r.had_effects).collect())
    }
    pub(super) fn check_rebased_operations(
        &self,
        before: &str,
        records: &[Record],
    ) -> Result<(), Error> {
        for record in records {
            let folded = self
                .operation_record(&record.operation_id)?
                .is_some_and(|r| r.nonce == record.nonce)
                && !self.operation_effect_present(record)?;
            if folded {
                if !self.worktree_clean()? {
                    return Err(Error::new(
                        "hub changed while checking rebase; preserve files and reconcile manually"
                            .into(),
                    )
                    .categorized(ErrorCategory::GitConflict));
                }
                // Restore the exact pre-rebase history, including all unowned
                // commits. The attempted transform must not publish a lost event.
                self.git(&["reset", "--hard", "--quiet", before])?;
                return Err(Error::new(format!("rebase folded authored effect for operation {}; restored pre-rebase history; reconcile the distinct events manually", record.operation_id)).categorized(ErrorCategory::GitConflict));
            }
        }
        Ok(())
    }

    /// A receipt-only diff must not hide Git folding an identical authored event
    /// into another writer's commit. Re-evaluate that invocation's own event.
    pub(super) fn operation_effect_present(&self, record: &Record) -> Result<bool, Error> {
        self.operation_effect_present_at(&record.operation_id, "HEAD")
    }
    fn operation_effect_present_at(&self, id: &str, revision: &str) -> Result<bool, Error> {
        let sha = self.operation_commit_at(id, revision)?;
        let out = self
            .raw_git(
                [
                    "diff-tree",
                    "--no-commit-id",
                    "--name-only",
                    "-r",
                    &sha,
                    "--",
                    ".",
                    ":(exclude).bn-operations",
                ],
                "diff-tree",
            )?
            .checked("diff-tree")?;
        Ok(!out.stdout.is_empty())
    }

    pub(super) fn operation_record(&self, id: &str) -> Result<Option<Record>, Error> {
        self.operation_record_at(id, "HEAD")
    }
    pub(super) fn operation_record_at(
        &self,
        id: &str,
        revision: &str,
    ) -> Result<Option<Record>, Error> {
        let path = record_path(id);
        let path = path.to_string_lossy();
        let tree = self
            .raw_git(["ls-tree", "-z", revision, "--", &path], "ls-tree")?
            .checked("ls-tree")?;
        if tree.stdout.is_empty() {
            if self
                .raw_git(["log", "-1", "--format=%H", revision, "--", &path], "log")?
                .checked("log")?
                .stdout
                .is_empty()
            {
                return Ok(None);
            }
            return Err(Error::new("immutable operation evidence was removed from history's current tree; reconcile manually".into()).categorized(ErrorCategory::GitConflict));
        }
        let split = tree
            .stdout
            .iter()
            .position(|b| *b == b'\t')
            .ok_or_else(|| Error::new("invalid operation tree entry".into()))?;
        let metadata = &tree.stdout[..split];
        let name = &tree.stdout[split + 1..];
        if name != [path.as_bytes(), &[0]].concat() || !metadata.starts_with(b"100644 blob ") {
            return Err(Error::new(
                "operation record must be an ordinary immutable file".into(),
            ));
        }
        let oid = std::str::from_utf8(&metadata[b"100644 blob ".len()..])
            .map_err(|e| Error::new(e.to_string()))?;
        let out = self
            .raw_git(["cat-file", "blob", oid], "cat-file")?
            .checked("cat-file")?;
        let record: Record = serde_json::from_slice(&out.stdout)
            .map_err(|e| Error::new(format!("invalid operation record: {e}")))?;
        if record.operation_id != id {
            return Err(Error::new(
                "operation record identity differs from its path".into(),
            ));
        }
        Ok(Some(record))
    }
    /// Saved scope/output permits adapters to validate retries after deletion.
    pub fn saved_operation_result(&self, id: &str) -> Result<Option<Value>, Error> {
        validate_id(id)?;
        let _lock = self.lock()?;
        if let Some(record) = self.operation_record(id)? {
            return Ok(Some(record.output));
        }
        if self.no_sync {
            return Ok(None);
        }
        self.preflight()?;
        self.git(&["fetch", "--quiet", "origin"])?;
        self.operation_record_at(id, &self.remote_ref())
            .map(|record| record.map(|r| r.output))
    }
    pub(super) fn operation_commit(&self, id: &str) -> Result<String, Error> {
        self.operation_commit_at(id, "HEAD")
    }
    fn operation_commit_at(&self, id: &str, revision: &str) -> Result<String, Error> {
        self.git(&[
            "log",
            "-1",
            "--format=%H",
            revision,
            "--",
            &record_path(id).to_string_lossy(),
        ])
    }
    pub(super) fn read_journal(&self) -> Result<Value, Error> {
        serde_json::from_slice(&self.state.read("op-journal.json")?)
            .map_err(|e| Error::new(format!("invalid recovery journal: {e}")))
    }
    pub(super) fn check_operation_namespace(&self, recovered: bool) -> Result<(), Error> {
        let journal = if recovered {
            Some(self.read_journal()?)
        } else {
            None
        };
        let allowed = journal
            .as_ref()
            .and_then(|j| j["operation_id"].as_str())
            .map(record_path);
        let mut changed = std::collections::BTreeSet::new();
        for args in [
            vec!["diff", "--name-only", "-z", "HEAD", "--", ".bn-operations"],
            vec![
                "ls-files",
                "--others",
                "--exclude-standard",
                "-z",
                "--",
                ".bn-operations",
            ],
            vec![
                "ls-files",
                "--others",
                "--ignored",
                "--exclude-standard",
                "-z",
                "--",
                ".bn-operations",
            ],
        ] {
            use std::os::unix::ffi::OsStringExt;
            let out = self.raw_git(args, "status")?.checked("status")?;
            for bytes in out.stdout.split(|b| *b == 0).filter(|p| !p.is_empty()) {
                changed.insert(PathBuf::from(std::ffi::OsString::from_vec(bytes.to_vec())));
            }
        }
        for path in changed {
            if allowed.as_ref() != Some(&path)
                || journal.as_ref().is_none_or(|j| {
                    !j["staged_tree"].is_string()
                        && !(j["paths"].is_array()
                            && j["operation_id"].as_str().is_some_and(|id| {
                                self.operation_record(id).ok().flatten().is_none()
                            }))
                })
            {
                return Err(Error::new(format!("immutable operation evidence changed at {}; restore or reconcile it before retry",path.display())).categorized(ErrorCategory::GitConflict));
            }
        }
        Ok(())
    }
    pub(super) fn check_replay_validation(&self) -> Result<(), Error> {
        if self.state.exists("replay-validation.json")? {
            let record: Value = serde_json::from_slice(&self.state.read("replay-validation.json")?)
                .map_err(|e| Error::new(e.to_string()))?;
            return Err(Error::new(format!("operation {} has unresolved replay validation; preserve the journal and reconcile the hub manually before removing replay-validation.json",record["operation_id"])).categorized(ErrorCategory::GitConflict));
        }
        Ok(())
    }
    pub(super) fn begin_replay_validation(&self, record: &Record) -> Result<(), Error> {
        self.state.write("replay-validation.json", &serde_json::to_vec(&json!({"operation_id":record.operation_id,"nonce":record.nonce,"head":self.git(&["rev-parse","HEAD"])?})).map_err(|e|Error::new(e.to_string()))?)
    }
    pub(super) fn finish_replay_validation(&self) -> Result<(), Error> {
        self.state.remove("replay-validation.json")
    }
    pub(super) fn adopt_operation_reservation(&self, id: &str) -> Result<(), Error> {
        if let Some(record) = self.operation_record(id)? {
            self.save_operation(&record)?;
        }
        Ok(())
    }
    pub(super) fn check_rebased_relationships(
        &self,
        before: &str,
        invalid: &std::collections::BTreeSet<(String, String)>,
        enabled: bool,
    ) -> Result<(), Error> {
        if enabled && !crate::ops::issues::relationship_errors(&self.dir)?.is_subset(invalid) {
            if !self.worktree_clean()? {
                return Err(Error::new(
                    "hub changed during relationship validation; preserve files".into(),
                )
                .categorized(ErrorCategory::GitConflict));
            }
            self.git(&["reset", "--hard", "--quiet", before])?;
            return Err(Error::new("rebase introduced an invalid dependency or parent cycle; restored original history; reconcile manually".into()).categorized(ErrorCategory::GitConflict));
        }
        Ok(())
    }
    /// Restore a verified staged snapshot without folding later hand edits into
    /// the nonce-bearing operation. Deletions remain index facts, not pathspecs
    /// that must still exist in the worktree.
    pub(super) fn recover_operation_record(&self) -> Result<bool, Error> {
        let journal = self.read_journal()?;
        let Some(id) = journal["operation_id"].as_str() else {
            return Ok(false);
        };
        validate_id(id)?;
        let mut reserved: Record = serde_json::from_slice(&self.state.read(&state_name(id))?)
            .map_err(|e| Error::new(e.to_string()))?;
        let path = record_path(id);
        use std::os::unix::ffi::OsStringExt;
        let paths: Vec<Vec<u8>> = if journal["paths"].is_array() {
            serde_json::from_value(journal["paths"].clone())
                .map_err(|e| Error::new(e.to_string()))?
        } else {
            Vec::new()
        };
        let mut owned = Vec::new();
        for bytes in paths {
            let path = PathBuf::from(std::ffi::OsString::from_vec(bytes));
            if path.is_absolute()
                || path
                    .components()
                    .any(|c| !matches!(c, std::path::Component::Normal(_)))
            {
                return Err(Error::new("unsafe recovery staging path".into()));
            }
            owned.push(path);
        }
        if let Some(tree) = journal["staged_tree"].as_str() {
            let completed = self
                .operation_record_at(id, tree)?
                .ok_or_else(|| Error::new("staged result evidence is missing".into()))?;
            reserved.check(&completed)?;
            if !completed.completed || Some(completed.nonce.as_str()) != journal["nonce"].as_str() {
                return Err(Error::new("staged result ownership mismatch".into()));
            }
            owned.push(path);
            let mut check = vec![
                std::ffi::OsString::from("diff"),
                "--exit-code".into(),
                tree.into(),
                "--".into(),
            ];
            check.extend(owned.iter().map(|p| p.as_os_str().to_owned()));
            self.raw_git(check,"diff")?.checked("diff").map_err(|e|e.context(b"owned recovery paths changed after staging; preserve hand edits and reconcile manually").categorized(ErrorCategory::GitConflict))?;
            let trees = self.git(&[
                "log",
                "--format=%T",
                "--",
                &record_path(id).to_string_lossy(),
            ])?;
            if trees.lines().any(|value| value == tree) {
                self.clear_journal()?;
                return Ok(true);
            }
            if journal["base_head"].as_str() != Some(self.git(&["rev-parse", "HEAD"])?.as_str()) {
                return Err(Error::new("history changed after staging; preserve unrelated commits and reconcile manually".into()).categorized(ErrorCategory::GitConflict));
            }
            if journal["amend"].as_bool() == Some(true)
                && self.git(&["log", "-1", "--format=%(trailers:key=Bn-Run,valueonly)"])?
                    != completed.nonce
            {
                return Err(Error::new("recovery cannot amend unrelated HEAD".into())
                    .categorized(ErrorCategory::GitConflict));
            }
            let mut reset = vec![std::ffi::OsString::from("reset"), tree.into(), "--".into()];
            reset.extend(owned.iter().map(|p| p.as_os_str().to_owned()));
            self.raw_git(reset, "reset")?.checked("reset")?;
            self.commit_paths(
                journal["subject"]
                    .as_str()
                    .unwrap_or("bn: recovered operation"),
                Some(&completed.nonce),
                Some(&owned),
                journal["amend"].as_bool().unwrap_or(false),
            )?;
            if self.git(&["rev-parse", "HEAD^{tree}"])? != tree {
                return Err(Error::new(
                    "recovery commit differs from the verified snapshot; reconcile manually".into(),
                )
                .categorized(ErrorCategory::GitConflict));
            }
            self.clear_journal()?;
            return Ok(true);
        }
        if self.operation_record(id)?.is_some() {
            return Ok(false);
        }
        reserved.completed = false;
        reserved.output = Value::Null;
        crate::gitops::write_hub_file(
            &self.dir,
            &path,
            &serde_json::to_vec(&reserved).map_err(|e| Error::new(e.to_string()))?,
        )?;
        owned.push(path);
        let mut add = vec![
            std::ffi::OsString::from("add"),
            "-f".into(),
            "-A".into(),
            "--".into(),
        ];
        // Missing paths already staged as deletions need no second git add.
        for path in owned {
            if self.dir.join(&path).exists()
                || !self
                    .raw_git(
                        [
                            std::ffi::OsStr::new("ls-files"),
                            std::ffi::OsStr::new("--"),
                            path.as_os_str(),
                        ],
                        "ls-files",
                    )?
                    .checked("ls-files")?
                    .stdout
                    .is_empty()
            {
                add.push(path.into_os_string());
            }
        }
        if add.len() > 4 {
            self.raw_git(add, "add")?.checked("add")?;
        }
        Ok(false)
    }
    fn save_operation(&self, record: &Record) -> Result<(), Error> {
        self.state.write(
            &state_name(&record.operation_id),
            &serde_json::to_vec(record).map_err(|e| Error::new(e.to_string()))?,
        )
    }
    fn receipt(&self, record: &Record, publication: Publication) -> Receipt {
        let completed = self
            .operation_record(&record.operation_id)
            .ok()
            .flatten()
            .filter(|r| record.check(r).is_ok());
        let commit = completed
            .as_ref()
            .and_then(|_| self.operation_commit(&record.operation_id).ok())
            .filter(|s| !s.is_empty());
        Receipt {
            operation_id: record.operation_id.clone(),
            intent_digest: record.intent_digest.clone(),
            local_commit: commit,
            remote_ref: format!("refs/heads/{}", self.branch),
            publication,
            remote: "origin".into(),
            recovery_instructions: match publication {
                Publication::Published => "Publication confirmed; retry with this ID and identical intent returns the saved result.",
                Publication::Rejected => "This ID already names another intent. Use the original intent to retrieve its result, or choose a new ID for a new mutation.",
                _ if completed.as_ref().is_some_and(|r| r.completed) => "Run recovery argv to publish retained history, then repeat the original mutation with this operation ID and identical intent.",
                _ if record.apply_started || completed.is_some() => "Stop writers and inspect preserved files and op-journal.json. Recovery argv preserves and publishes partial work; it cannot prove completion. Retry this ID only after a complete operation record is recovered; never use a new ID blindly.",
                _ => "Fix the reported pre-Apply error and retry the original mutation with this operation ID and identical intent.",
            }.into(),
            retryable: publication != Publication::Rejected && (completed.as_ref().is_some_and(|r| r.completed) || (completed.is_none() && !record.apply_started)),
            recovery: if matches!(publication, Publication::Published | Publication::Rejected | Publication::NotApplied) {
                vec![]
            } else if self.dir.to_str().is_none() {
                vec!["bn".into(), "--branch".into(), self.branch.clone(), "sync".into()]
            } else {
                vec![
                    "bn".into(),
                    "--hub".into(),
                    self.dir.to_string_lossy().into_owned(),
                    "--branch".into(),
                    self.branch.clone(),
                    "sync".into(),
                ]
            },
            recovery_env: if !matches!(publication, Publication::Published | Publication::Rejected | Publication::NotApplied) && self.dir.to_str().is_none() {
                use std::os::unix::ffi::OsStrExt;
                [("BEANS_HUB".into(), self.dir.as_os_str().as_bytes().to_vec())].into()
            } else { Default::default() },
            result: completed.map(|r| r.output).unwrap_or(Value::Null),
        }
    }
    fn save_receipt(&self, receipt: &Receipt) -> Result<(), Error> {
        self.state.write(
            &format!("receipt-{}.json", receipt.operation_id),
            &serde_json::to_vec(receipt).map_err(|e| Error::new(e.to_string()))?,
        )
    }
    pub(super) fn mutate_receipted(
        &self,
        op: &mut dyn Operation,
        operation_id: Option<&str>,
    ) -> Result<MutationResult, Error> {
        let id = match operation_id {
            Some(id) => id.to_owned(),
            None => random_id()?,
        };
        validate_id(&id)?;
        let intent = json!({"schema":1,"actor":self.actor,"intent":op.intent()});
        let digest = format!(
            "sha256:{}",
            Sha256::digest(serde_json::to_vec(&intent).map_err(|e| Error::new(e.to_string()))?)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        );
        let mut record = Record {
            operation_id: id,
            intent_digest: digest,
            nonce: random_id()?,
            output: Value::Null,
            apply_started: false,
            had_effects: false,
            completed: false,
        };
        let _lock = self.lock().map_err(|e| e.with_receipt(json!(Receipt {
            operation_id:record.operation_id.clone(),intent_digest:record.intent_digest.clone(),local_commit:None,
            remote:"origin".into(),remote_ref:format!("refs/heads/{}",self.branch),publication:Publication::Unknown,
            retryable:false,recovery:vec![],recovery_env:Default::default(),result:Value::Null,
            recovery_instructions:"The hub lock was unavailable; durable state was not inspected. Wait for the other writer, then retry this ID and original intent. Do not assume it was never applied.".into()
        })))?;
        let run = (|| {
            self.check_replay_validation()?;
            let committed = self.operation_record(&record.operation_id)?;
            if let Some(existing) = &committed {
                record.check(existing)?;
                if !existing.completed {
                    return Err(Error::new(
                        "operation has preserved partial effects; reconcile manually before retry"
                            .into(),
                    )
                    .categorized(ErrorCategory::GitConflict));
                }
            }
            let name = state_name(&record.operation_id);
            if self.state.exists(&name)? {
                let previous: Record = serde_json::from_slice(&self.state.read(&name)?)
                    .map_err(|e| Error::new(e.to_string()))?;
                // An authoritative completed record can replace an unapplied
                // provisional reservation. Invocation ownership is always fresh.
                if committed.is_none() || previous.apply_started {
                    record.check(&previous)?;
                }
                if previous.intent_digest == record.intent_digest {
                    record.apply_started = previous.apply_started;
                }
                if record.apply_started && self.operation_record(&record.operation_id)?.is_none() {
                    return Err(Error::new("interrupted operation: inspect preserved files and journal, run receipt recovery sync, then retry the same operation ID; do not repeat with a new ID".into()));
                }
            }
            self.save_operation(&record)?;
            self.legacy_gate()?;
            self.preflight()?;
            self.commit_strays()?;
            if !self.no_sync {
                match self.git(&["fetch", "--quiet", "origin"]) {
                    Ok(_) => {
                        self.reconcile_completed_operations(Some(&record.operation_id))?;
                        self.rebase()?;
                    }
                    Err(e)
                        if matches!(
                            e.category(),
                            Some(
                                crate::domain::error::ErrorCategory::GitTimeout
                                    | crate::domain::error::ErrorCategory::GitCleanup
                                    | crate::domain::error::ErrorCategory::GitSignaled
                            )
                        ) =>
                    {
                        return Err(e.context(b"initial fetch stopped before Apply"));
                    }
                    Err(e) => crate::gitops::diagnostics::warning(
                        b"bn: fetch failed, working offline: ",
                        &e,
                    ),
                }
            }
            if let Some(existing) = self.operation_record(&record.operation_id)? {
                record.check(&existing)?;
                // A repeated ID returns the recorded output without running Apply.
                if !existing.completed {
                    return Err(Error::new(
                        "operation has preserved partial effects; reconcile manually before retry"
                            .into(),
                    )
                    .categorized(ErrorCategory::GitConflict));
                }
                op.restore_result(existing.output.clone())?;
            }
            record.apply_started = true;
            self.save_operation(&record)?;
            self.mutate_inner(op, &record)
        })();
        match run {
            Ok(mut result) => {
                let mut receipt = self.receipt(
                    &record,
                    if result.pushed {
                        Publication::Published
                    } else {
                        Publication::LocalOnly
                    },
                );
                if !result.sha.is_empty() {
                    receipt.local_commit = Some(result.sha.clone());
                }
                receipt.result = op.result();
                self.save_receipt(&receipt)
                    .map_err(|e| e.with_receipt(json!(receipt)))?;
                result.receipt = Some(receipt);
                Ok(result)
            }
            Err(e) => {
                let publication = if e.category() == Some(ErrorCategory::OperationConflict) {
                    Publication::Rejected
                } else if record.apply_started
                    || self
                        .operation_record(&record.operation_id)
                        .ok()
                        .flatten()
                        .is_some()
                {
                    Publication::Unknown
                } else {
                    Publication::NotApplied
                };
                let mut receipt = self.receipt(&record, publication);
                if e.category() == Some(ErrorCategory::GitConflict) {
                    receipt.retryable = false;
                    if receipt.recovery.is_empty() {
                        if let Some(dir) = self.dir.to_str() {
                            receipt.recovery = vec![
                                "bn".into(),
                                "--hub".into(),
                                dir.into(),
                                "--branch".into(),
                                self.branch.clone(),
                                "sync".into(),
                            ];
                        } else {
                            use std::os::unix::ffi::OsStrExt;
                            receipt.recovery = vec![
                                "bn".into(),
                                "--branch".into(),
                                self.branch.clone(),
                                "sync".into(),
                            ];
                            receipt.recovery_env.insert(
                                "BEANS_HUB".into(),
                                self.dir.as_os_str().as_bytes().to_vec(),
                            );
                        }
                    }
                    receipt.recovery_instructions = "Stop writers and reconcile the preserved local commits with origin manually before running recovery argv. Automatic replay is blocked; do not substitute a new operation ID.".into();
                }
                let error = match self.save_receipt(&receipt) {
                    Ok(()) => e,
                    Err(save) => save.context(e.as_bytes()),
                };
                Err(error.with_receipt(json!(receipt)))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reservations_require_both_identity_and_digest_to_match() {
        let record = Record {
            operation_id: "a".into(),
            intent_digest: "sha256:intent".into(),
            nonce: "nonce".into(),
            output: Value::Null,
            apply_started: false,
            had_effects: false,
            completed: false,
        };
        let mut changed = record.clone();
        changed.nonce = "another invocation".into();
        assert!(record.check(&changed).is_ok());
        changed.intent_digest = "different".into();
        assert_eq!(
            record.check(&changed).unwrap_err().category(),
            Some(ErrorCategory::OperationConflict)
        );
        changed = record.clone();
        changed.operation_id = "other".into();
        assert!(record.check(&changed).is_err());
    }
}
