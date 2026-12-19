//! Shipping a task through its repo's pre-push gate.
//!
//! `no-mistakes` validates the task's branch and opens or updates a PR. It
//! never merges, so `bh ship` stops at an open PR and `bh land` merges it
//! later, behind the captain's approval.

use std::fs;
use std::time::Duration;

use anyhow::Result;
use bh_core::{RepoId, TaskId};

use crate::clock;
use crate::fsx;
use crate::no_mistakes::{self, NoMistakes};
use crate::paths::BulkheadPaths;
use crate::task;

/// What a ship did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShipReport {
    /// The task that was shipped.
    pub task_id: TaskId,
    /// The PR the gate opened or updated, if it reached that step.
    pub pr_url: Option<String>,
    /// The gate's combined output, for the orchestrator or captain.
    pub output: String,
}

/// Validates the task's branch through no-mistakes and records the PR.
pub fn ship(
    paths: &BulkheadPaths,
    no_mistakes: &NoMistakes,
    repo: &RepoId,
    task_id: &TaskId,
    wait: Duration,
) -> Result<ShipReport> {
    let mut task = task::load_task(paths, repo, task_id)?;
    let directory = task::task_dir(paths, repo, task_id);
    let intent_file = directory.join("intent.txt");
    fsx::write_atomic(&intent_file, &intent(paths, repo, task_id, &task.title))?;

    let output = no_mistakes.run(&task.worktree, &intent_file, wait)?;
    let pr_url = no_mistakes::parse_pr(&output).or_else(|| {
        no_mistakes
            .status(&task.worktree)
            .ok()
            .and_then(|text| no_mistakes::parse_pr(&text))
    });

    if pr_url != task.pr_url {
        task.pr_url = pr_url.clone();
        task.updated_at = clock::now();
        task::save_task(paths, repo, task_id, &task)?;
    }

    Ok(ShipReport {
        task_id: task_id.clone(),
        pr_url,
        output,
    })
}

/// The gate intent: the backlog body when there is one, else the title.
fn intent(paths: &BulkheadPaths, repo: &RepoId, task_id: &TaskId, title: &str) -> String {
    let backlog = paths
        .repo_home(repo)
        .join("backlog")
        .join(format!("{task_id}.md"));
    let raw = fs::read_to_string(&backlog).unwrap_or_default();
    let body = bh_core::frontmatter::parse(&raw)
        .map(|(_, body)| body)
        .unwrap_or(raw);
    let body = body.trim();
    if body.is_empty() {
        title.to_owned()
    } else {
        body.to_owned()
    }
}
