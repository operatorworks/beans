use super::{Hub, io_error};
use crate::domain::{error::ErrorCategory, frontmatter::Error};
use crate::gitops::push::{PushFailure, PushOutcome};
use beans_kernel::retry::{AttemptBudget, take_push_attempt};
use std::fs;
impl Hub {
    pub fn raw_git<I, S>(&self, args: I, phase: &str) -> Result<crate::gitops::GitOutput, Error>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<std::ffi::OsStr>,
    {
        self.executor.run(Some(&self.dir), args, phase)
    }
    pub fn git(&self, args: &[&str]) -> Result<String, Error> {
        let phase = if args == ["rebase", "--abort"] {
            "cleanup"
        } else {
            let mut index = 0;
            while args.get(index) == Some(&"-c") {
                index += 2;
            }
            args.get(index).copied().unwrap_or("unknown")
        };
        let out = self.raw_git(args, phase)?.checked(phase)?;
        String::from_utf8(out.stdout)
            .map(|s| s.trim().to_owned())
            .map_err(|_| {
                Error::new("Git semantic output is not UTF-8".into())
                    .categorized(ErrorCategory::GitFailure)
            })
    }
    pub(super) fn push(&self) -> Result<(), PushFailure> {
        let args = [
            "push",
            "--porcelain",
            "origin",
            &format!("HEAD:refs/heads/{}", self.branch),
        ];
        let out = self.raw_git(args, "push").map_err(PushFailure::Failed)?;
        let outcome = crate::gitops::push::classify_push(&out, &self.branch);
        match outcome {
            PushOutcome::Published => Ok(()),
            PushOutcome::Contention => {
                Err(PushFailure::Contention(out.checked("push").unwrap_err()))
            }
            PushOutcome::Failed => Err(PushFailure::Failed(out.checked("push").unwrap_err())),
        }
    }
    pub(super) fn worktree_clean(&self) -> Result<bool, Error> {
        Ok(self
            .raw_git(["status", "--porcelain", "-z"], "status")?
            .checked("status")?
            .stdout
            .is_empty())
    }
    pub fn preflight(&self) -> Result<(), Error> {
        self.preflight_using(|args, phase| self.raw_git(args, phase))
    }
    pub(super) fn preflight_using(
        &self,
        run: impl Fn(&[&str], &str) -> Result<crate::gitops::GitOutput, Error>,
    ) -> Result<(), Error> {
        for marker in ["rebase-merge", "rebase-apply", "MERGE_HEAD"] {
            if self.dir.join(".git").join(marker).exists() {
                return Err(Error::new(
                    "hub has an interrupted rebase or merge; abort it and retry".into(),
                )
                .categorized(ErrorCategory::GitConflict));
            }
        }
        let output = run(&["symbolic-ref", "--short", "-q", "HEAD"], "symbolic-ref")?;
        if output.status.code() == Some(1) {
            return Err(Error::new(
                "hub is on a detached HEAD; checkout the configured hub branch".into(),
            )
            .categorized(ErrorCategory::GitConflict));
        }
        let branch = String::from_utf8(output.checked("symbolic-ref")?.stdout).map_err(|_| {
            Error::new("invalid Git branch bytes".into()).categorized(ErrorCategory::GitFailure)
        })?;
        let branch = branch.trim();
        if branch != self.branch {
            return Err(Error::new(format!(
                "hub is on {branch}, expected {}; checkout the configured hub branch",
                self.branch
            ))
            .categorized(ErrorCategory::GitConflict));
        }
        Ok(())
    }
    pub(super) fn commit(&self, subject: &str, nonce: Option<&str>) -> Result<(), Error> {
        self.commit_paths(subject, nonce, None, false)
    }
    pub(super) fn commit_paths(
        &self,
        subject: &str,
        nonce: Option<&str>,
        paths: Option<&[std::path::PathBuf]>,
        amend: bool,
    ) -> Result<(), Error> {
        let name = self.actor.replace(['\n', '\r', '<', '>'], " ");
        let name = if name.trim().is_empty() {
            "bn"
        } else {
            name.trim()
        };
        let mut args: Vec<std::ffi::OsString> = [
            "-c",
            "user.name=bn",
            "-c",
            "user.email=bn@localhost",
            "commit",
            "--quiet",
            "-m",
            subject,
        ]
        .into_iter()
        .map(Into::into)
        .collect();
        if let Some(nonce) = nonce {
            args.extend(["-m".into(), format!("Bn-Run: {nonce}").into()]);
        }
        args.extend(["--author".into(), format!("{name} <bn@localhost>").into()]);
        if amend {
            args.push("--amend".into());
        }
        if let Some(paths) = paths {
            args.extend(["--only".into(), "--".into()]);
            args.extend(paths.iter().map(|p| p.as_os_str().to_owned()));
        }
        self.raw_git(args, "commit")?.checked("commit")?;
        Ok(())
    }
    pub(super) fn clear_journal(&self) -> Result<(), Error> {
        if self.state.exists("op-journal.json")? {
            if let Ok(journal) = self.read_journal()
                && let Some(nonce) = journal["nonce"].as_str()
                && nonce.len() == 32
                && nonce.bytes().all(|b| b.is_ascii_hexdigit())
            {
                self.git(&["update-ref", "-d", &format!("refs/bn/recovery/{nonce}")])?;
            }
            self.state.remove("op-journal.json")?;
        }
        Ok(())
    }
    pub(super) fn commit_strays(&self) -> Result<(), Error> {
        self.remove_owned_temps()?;
        let recovered = self.state.exists("op-journal.json")?;
        self.check_operation_namespace(recovered)?;
        let clean = self.worktree_clean()?;
        let journal = if recovered {
            Some(self.read_journal()?)
        } else {
            None
        };
        // Ordinary status hides ignored authored files. A returned path list is
        // recovery evidence even when staging failed before the index changed.
        let returned_paths = journal.as_ref().is_some_and(|j| j["paths"].is_array());
        let ignored = if clean && recovered {
            !self
                .raw_git(
                    [
                        "ls-files",
                        "--others",
                        "--ignored",
                        "--exclude-standard",
                        "-z",
                    ],
                    "ls-files",
                )?
                .checked("ls-files")?
                .stdout
                .is_empty()
        } else {
            false
        };
        if clean && !returned_paths && !ignored {
            return Ok(());
        }
        if recovered && self.recover_operation_record()? {
            // Completed snapshot recovery commits only its verified paths.
            // Subsequent hand edits are saved separately, without its nonce.
            if self.worktree_clean()? {
                return Ok(());
            }
        }
        self.git(&["add", "-A"])?;
        let diff = self.raw_git(["diff", "--cached", "--quiet"], "diff")?;
        if diff.status.code() == Some(0) {
            return Ok(());
        }
        if diff.status.code() != Some(1) {
            return Err(diff.checked("diff").unwrap_err());
        }
        self.commit(
            if recovered {
                "bn: recovered partial operation"
            } else {
                "bn: hand edits"
            },
            None,
        )?;
        Ok(())
    }
    pub(super) fn abort_rebase(&self, original: &Error) -> Result<(), Error> {
        self.git(&["rebase", "--abort"])
            .map(|_| ())
            .map_err(|abort| {
                let prefix = [
                    original.as_bytes(),
                    b"; bounded rebase abort failed; preserve files and resolve manually",
                ]
                .concat();
                let error = abort.context(&prefix);
                if matches!(
                    original.category(),
                    Some(
                        ErrorCategory::GitTimeout
                            | ErrorCategory::GitSignaled
                            | ErrorCategory::GitCleanup
                    )
                ) {
                    error.categorized(original.category().unwrap())
                } else {
                    error
                }
            })
    }
    pub(super) fn rebase(&self) -> Result<(), Error> {
        let before = self.git(&["rev-parse", "HEAD"])?;
        let protected = self.protected_operations()?;
        let invalid = if protected.is_empty() {
            Default::default()
        } else {
            crate::ops::issues::relationship_errors(&self.dir)?
        };
        if let Err(e) = self.git(&["rebase", "--quiet", &self.remote_ref()]) {
            self.abort_rebase(&e)?;
            let error = e.context(
                b"hub local commits conflict with origin; preserved local history; run bn sync",
            );
            return Err(if error.category() == Some(ErrorCategory::GitFailure) {
                error.categorized(ErrorCategory::GitConflict)
            } else {
                error
            });
        }
        self.check_rebased_operations(&before, &protected)?;
        self.check_rebased_relationships(&before, &invalid, !protected.is_empty())
    }
    pub(super) fn remote_ref(&self) -> String {
        format!("origin/{}", self.branch)
    }
    pub(super) fn ahead(&self) -> Result<usize, Error> {
        self.git(&[
            "rev-list",
            "--count",
            &format!("{}..HEAD", self.remote_ref()),
        ])?
        .parse()
        .map_err(|_| {
            Error::new("cannot determine local commit count".into())
                .categorized(ErrorCategory::GitFailure)
        })
    }
    pub(super) fn owned_head(&self, nonce: &str) -> Result<Option<String>, Error> {
        if self.ahead()? != 1 {
            return Ok(None);
        }
        let trailer = self.git(&["log", "-1", "--format=%(trailers:key=Bn-Run,valueonly)"])?;
        if trailer != nonce {
            return Ok(None);
        }
        self.git(&["rev-parse", "HEAD"]).map(Some)
    }
    pub(super) fn nonce_present(&self, nonce: &str) -> Result<bool, Error> {
        let messages = self.git(&["log", "--format=%(trailers:key=Bn-Run,valueonly)"])?;
        Ok(messages.lines().any(|line| line.trim() == nonce))
    }
    pub(super) fn remove_owned_temps(&self) -> Result<(), Error> {
        for (relative, evidence) in crate::gitops::hub_file::owned_orphans(&self.dir)? {
            let args = [
                std::ffi::OsStr::new("ls-files"),
                std::ffi::OsStr::new("-z"),
                std::ffi::OsStr::new("--"),
                relative.as_os_str(),
            ];
            let output = self.raw_git(args, "ls-files")?.checked("ls-files")?;
            if output.stdout.is_empty() {
                crate::gitops::hub_file::remove_registered_orphan(&self.dir, &relative, &evidence)?;
            }
        }
        Ok(())
    }
    pub fn initialize(&self, remote: &str) -> Result<(), Error> {
        crate::gitops::diagnostics::operation(
            self.executor.policy.diagnostics,
            "initialize",
            || self.initialize_inner(remote),
        )
    }
    pub(super) fn initialize_inner(&self, remote: &str) -> Result<(), Error> {
        let _lock = self.lock()?;
        self.legacy_gate()?;
        if self.dir.exists() {
            return Err(Error::new(format!(
                "hub path already exists: {}",
                self.dir.display()
            )));
        }
        if let Some(p) = self.dir.parent() {
            fs::create_dir_all(p).map_err(io_error)?;
        }
        let args = [
            std::ffi::OsStr::new("clone"),
            std::ffi::OsStr::new("--"),
            std::ffi::OsStr::new(remote),
            self.dir.as_os_str(),
        ];
        self.executor.run(None, args, "clone")?.checked("clone")?;
        let head = self.raw_git(["rev-parse", "--verify", "HEAD"], "rev-parse")?;
        if head.status.success() {
            self.git(&["checkout", "--quiet", &self.branch])?;
        } else {
            if head.status.code() != Some(128)
                || head.stderr.trim_ascii() != b"fatal: Needed a single revision"
            {
                return Err(head.checked("rev-parse").unwrap_err());
            }
            self.git(&[
                "symbolic-ref",
                "HEAD",
                &format!("refs/heads/{}", self.branch),
            ])?;
            crate::gitops::write_file(&self.dir.join("README.md"), b"# Beans hub\n")?;
            crate::gitops::write_file(
                &self.dir.join("beans.toml"),
                b"# Shared Beans configuration\n",
            )?;
            self.git(&["add", "-A"])?;
            self.commit("bn: initialize hub", None)?;
            let mut budget = AttemptBudget::for_mutation();
            if take_push_attempt(&mut budget) {
                self.git(&[
                    "push",
                    "--quiet",
                    "origin",
                    &format!("HEAD:{}", self.branch),
                ])?;
            }
        }
        Ok(())
    }
}
