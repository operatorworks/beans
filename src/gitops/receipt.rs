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
}
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Record {
    pub operation_id: String,
    pub intent_digest: String,
    pub nonce: String,
    pub output: Value,
    pub apply_started: bool,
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
    /// A receipt-only diff must not hide Git folding an identical authored event
    /// into another writer's commit. Re-evaluate that invocation's own event.
    pub(super) fn operation_effect_present(&self, record: &Record) -> Result<bool, Error> {
        let sha = self.operation_commit(&record.operation_id)?;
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
        let path = record_path(id);
        let spec = format!("HEAD:{}", path.display());
        let exists = self.raw_git(["cat-file", "-e", &spec], "cat-file")?;
        if !exists.status.success() {
            // A missing path is distinct from an interrupted Git process.
            if exists.status.code() == Some(128) {
                return Ok(None);
            }
            exists.checked("cat-file")?;
        }
        let out = self.raw_git(["show", &spec], "show")?.checked("show")?;
        serde_json::from_slice(&out.stdout)
            .map(Some)
            .map_err(|e| Error::new(format!("invalid operation record: {e}")))
    }
    pub(super) fn operation_commit(&self, id: &str) -> Result<String, Error> {
        self.git(&[
            "log",
            "-1",
            "--format=%H",
            "--",
            &record_path(id).to_string_lossy(),
        ])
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
                _ if completed.is_some() => "Run recovery argv to publish retained history, then repeat the original mutation with this operation ID and identical intent.",
                _ if record.apply_started => "Stop writers and inspect preserved files and op-journal.json. Recovery argv preserves and publishes partial work; it cannot prove completion. Retry this ID only after a complete operation record is recovered; never use a new ID blindly.",
                _ => "Fix the reported pre-Apply error and retry the original mutation with this operation ID and identical intent.",
            }.into(),
            retryable: publication != Publication::Rejected && (completed.is_some() || !record.apply_started),
            recovery: if matches!(publication, Publication::Published | Publication::Rejected | Publication::NotApplied) {
                vec![]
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
        };
        let _lock = self
            .lock()
            .map_err(|e| e.with_receipt(json!(self.receipt(&record, Publication::NotApplied))))?;
        let run = (|| {
            let name = state_name(&record.operation_id);
            if self.state.exists(&name)? {
                let previous: Record = serde_json::from_slice(&self.state.read(&name)?)
                    .map_err(|e| Error::new(e.to_string()))?;
                record.check(&previous)?;
                record = previous;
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
                    Ok(_) => self.rebase()?,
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
                } else if record.apply_started {
                    Publication::Unknown
                } else {
                    Publication::NotApplied
                };
                let receipt = self.receipt(&record, publication);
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
