//! Treehouse adapter: pooled task worktrees.
//!
//! Confirmed against treehouse v3.1.8:
//!
//! - `treehouse get --lease --lease-holder <task> -b bh/<task> --no-fetch`
//!   (run from the repo root) leases a worktree and prints its absolute path.
//! - `treehouse return <path> --force` cleans, resets and returns it.
//!
//! `BULKHEAD_TREEHOUSE_BIN` overrides the binary.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use bh_core::TaskId;

/// A thin client over the `treehouse` CLI.
#[derive(Debug, Clone)]
pub struct Treehouse {
    bin: PathBuf,
    child_env: Vec<(String, String)>,
}

impl Treehouse {
    /// Builds a client for a given binary.
    pub fn new(bin: impl Into<PathBuf>) -> Self {
        Self {
            bin: bin.into(),
            child_env: Vec::new(),
        }
    }

    /// Adds an explicit variable to every child process (used by tests).
    pub fn with_child_env(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.child_env.push((key.into(), value.into()));
        self
    }

    fn command(&self) -> Command {
        let mut command = Command::new(&self.bin);
        command.envs(self.child_env.iter().map(|(key, value)| (key, value)));
        command
    }

    /// Builds the default client, honoring `BULKHEAD_TREEHOUSE_BIN`.
    pub fn from_env() -> Self {
        let bin = std::env::var_os("BULKHEAD_TREEHOUSE_BIN")
            .map_or_else(|| PathBuf::from("treehouse"), PathBuf::from);
        Self::new(bin)
    }

    /// Leases a worktree for a task and returns its absolute path.
    pub fn claim(&self, repo_root: &Path, task: &TaskId) -> Result<PathBuf> {
        let output = self
            .command()
            .arg("get")
            .arg("--lease")
            .arg("--lease-holder")
            .arg(task.as_str())
            .arg("--no-fetch")
            .arg("-b")
            .arg(format!("bh/{task}"))
            .current_dir(repo_root)
            .output()
            .context("running treehouse get --lease")?;

        if !output.status.success() {
            bail!(
                "treehouse get --lease failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }

        let path = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if path.is_empty() {
            bail!("treehouse get --lease returned no worktree path");
        }
        Ok(PathBuf::from(path))
    }

    /// Cleans, resets and returns a worktree to the pool.
    pub fn release(&self, worktree: &Path) -> Result<()> {
        let output = self
            .command()
            .arg("return")
            .arg(worktree)
            .arg("--force")
            .output()
            .context("running treehouse return")?;

        if !output.status.success() {
            bail!(
                "treehouse return failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        Ok(())
    }
}
