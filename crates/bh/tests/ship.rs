//! Shipping a task through the no-mistakes gate.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use bh::herdr::Herdr;
use bh::no_mistakes::NoMistakes;
use bh::paths::BulkheadPaths;
use bh::repo::DetectedRepo;
use bh::treehouse::Treehouse;
use bh::{attach, init, ship, task};
use bh_core::{RepoId, TaskId};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures")
        .join(name)
}

#[test]
fn ship_runs_the_gate_and_records_the_pr() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = BulkheadPaths {
        home: tmp.path().join("bulkhead"),
        global_agent: tmp.path().join("pi-agent"),
    };
    fs::create_dir_all(paths.global_agent.join("themes")).unwrap();
    fs::write(paths.global_agent.join("auth.json"), "{}").unwrap();
    fs::write(paths.global_agent.join("AGENTS.md"), "# g").unwrap();
    fs::write(paths.global_agent.join("settings.json"), "{}").unwrap();

    let root = tmp.path().join("bulkhead");
    fs::create_dir_all(&root).unwrap();
    let repo = DetectedRepo {
        root,
        origin: None,
        id: RepoId::from("bulkhead"),
    };
    init::init(&paths, &repo).unwrap();

    let herdr_state = tmp.path().join("herdr-state");
    let herdr = Herdr::new(fixture("fake-herdr"), "bulkhead").with_child_env(
        "FAKE_HERDR_STATE",
        herdr_state.to_string_lossy().into_owned(),
    );
    attach::ensure(&paths, &herdr, &repo).unwrap();

    let th_state = tmp.path().join("th-state");
    let treehouse = Treehouse::new(fixture("fake-treehouse")).with_child_env(
        "FAKE_TREEHOUSE_STATE",
        th_state.to_string_lossy().into_owned(),
    );

    let backlog = paths.repo_home(&repo.id).join("backlog");
    fs::create_dir_all(&backlog).unwrap();
    fs::write(backlog.join("t-1.md"), "# Ship me\n\nDo the thing.\n").unwrap();
    let task_id = TaskId::from("t-1");
    task::spawn(&paths, &herdr, &treehouse, &repo, &task_id).unwrap();

    let nm_state = tmp.path().join("nm-state");
    let no_mistakes = NoMistakes::new(fixture("fake-no-mistakes")).with_child_env(
        "FAKE_NOMISTAKES_STATE",
        nm_state.to_string_lossy().into_owned(),
    );

    let report = ship::ship(
        &paths,
        &no_mistakes,
        &repo.id,
        &task_id,
        Duration::from_secs(1),
    )
    .unwrap();
    assert_eq!(
        report.pr_url.as_deref(),
        Some("https://github.com/example/repo/pull/11")
    );

    let loaded = task::load_task(&paths, &repo.id, &task_id).unwrap();
    assert_eq!(
        loaded.pr_url.as_deref(),
        Some("https://github.com/example/repo/pull/11")
    );

    let calls = fs::read_to_string(nm_state.join("calls.log")).unwrap();
    assert!(calls.contains("axi run --intent-file"), "{calls}");
    assert!(calls.contains("--yes --wait 1s"), "{calls}");
}
