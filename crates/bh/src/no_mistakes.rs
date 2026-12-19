//! no-mistakes adapter: the pre-push validation gate for a repo.
//!
//! Confirmed against no-mistakes v1.106.1. It is a local git proxy that
//! validates a branch and opens or updates a PR; it never merges. Bulkhead
//! uses the AXI (agent) interface:
//!
//! - `no-mistakes axi run --intent-file <f> --yes --wait <d>` validates the
//!   branch and drives the pipeline, auto-resolving eligible gates.
//! - `no-mistakes axi status` prints the current branch's run, including its
//!   `pr:` URL.
//! - `no-mistakes axi handoff` hands a green PR to reviewers.
//!
//! `BULKHEAD_NOMISTAKES_BIN` overrides the binary.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use anyhow::{Context, Result, bail};

/// A thin client over the `no-mistakes` CLI.
#[derive(Debug, Clone)]
pub struct NoMistakes {
    bin: PathBuf,
    child_env: Vec<(String, String)>,
}

impl NoMistakes {
    /// Builds a client for a given binary.
    pub fn new(bin: impl Into<PathBuf>) -> Self {
        Self {
            bin: bin.into(),
            child_env: Vec::new(),
        }
    }

    /// Builds the default client, honoring `BULKHEAD_NOMISTAKES_BIN`.
    pub fn from_env() -> Self {
        let bin = std::env::var_os("BULKHEAD_NOMISTAKES_BIN")
            .map_or_else(|| PathBuf::from("no-mistakes"), PathBuf::from);
        Self::new(bin)
    }

    /// Adds an explicit variable to every child process (used by tests).
    pub fn with_child_env(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.child_env.push((key.into(), value.into()));
        self
    }

    /// Runs the gate for the branch checked out in `worktree` and returns its
    /// combined output.
    ///
    /// A non-zero exit is expected when the run parks at a gate, so it is not
    /// treated as a transport failure; the caller inspects the output.
    pub fn run(&self, worktree: &Path, intent_file: &Path, wait: Duration) -> Result<String> {
        let wait = format!("{}s", wait.as_secs());
        let output = self
            .command(worktree)
            .args(["axi", "run", "--intent-file"])
            .arg(intent_file)
            .arg("--yes")
            .arg("--wait")
            .arg(wait)
            .output()
            .context("running no-mistakes axi run")?;
        Ok(combined(&output.stdout, &output.stderr))
    }

    /// Reads the current branch's run status.
    pub fn status(&self, worktree: &Path) -> Result<String> {
        let output = self
            .command(worktree)
            .args(["axi", "status"])
            .output()
            .context("running no-mistakes axi status")?;
        Ok(combined(&output.stdout, &output.stderr))
    }

    /// Hands a green PR to reviewers.
    pub fn handoff(&self, worktree: &Path) -> Result<()> {
        let output = self
            .command(worktree)
            .args(["axi", "handoff"])
            .output()
            .context("running no-mistakes axi handoff")?;
        if !output.status.success() {
            bail!(
                "no-mistakes axi handoff failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        Ok(())
    }

    fn command(&self, cwd: &Path) -> Command {
        let mut command = Command::new(&self.bin);
        command.current_dir(cwd);
        command.envs(self.child_env.iter().map(|(key, value)| (key, value)));
        command
    }
}

/// Extracts the first `pr: "<url>"` value from AXI TOON output.
pub fn parse_pr(output: &str) -> Option<String> {
    output.lines().find_map(|line| {
        let (key, value) = line.trim().split_once(':')?;
        if key.trim() != "pr" {
            return None;
        }
        let url = value.trim().trim_matches('"');
        url.starts_with("http").then(|| url.to_owned())
    })
}

fn combined(stdout: &[u8], stderr: &[u8]) -> String {
    let mut text = String::from_utf8_lossy(stdout).into_owned();
    let errors = String::from_utf8_lossy(stderr);
    if !errors.trim().is_empty() {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(errors.trim_end());
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_pr_url_from_toon() {
        let output = "run:\n  status: completed\n  pr: \"https://github.com/o/r/pull/11\"\n";
        assert_eq!(
            parse_pr(output).as_deref(),
            Some("https://github.com/o/r/pull/11")
        );
    }

    #[test]
    fn ignores_a_missing_or_empty_pr() {
        assert!(parse_pr("run:\n  status: running\n").is_none());
        assert!(parse_pr("  pr: \"\"\n").is_none());
    }
}
