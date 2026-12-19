# Unit 15 — no-mistakes Integration and `bh ship`

- **Milestone:** — (follow-up to the live run)
- **Depends on:** Unit 07
- **Boundary:** the `no-mistakes` adapter, a new `bh ship` step, and the `land` correction.

## Goal

Make bulkhead actually drive the installed no-mistakes, which is a pre-push
validation gate that opens a PR — not a merger.

## Deliverables

1. `bh::no_mistakes::NoMistakes` over the AXI interface: `axi run
   --intent-file <f> --yes --wait <d>`, `axi status`, `axi handoff`, plus
   `parse_pr`.
2. `bh::ship::ship`: writes the task's intent, runs the gate in its worktree,
   records the PR URL on `meta.toml`, and stops.
3. `bh ship <task> [--wait <secs>]`.
4. `bh land` merges via gh-axi in both remote modes; it no longer calls a
   nonexistent `no-mistakes land`.
5. A `bh_ship` tool in the extension; `fake-no-mistakes` models AXI.

## Design

### Ship validates, land merges

no-mistakes never merges. `bh ship` runs the gate for the task's branch (intent
from the backlog body), which validates and opens or updates the PR, and writes
the PR URL to `meta.toml`. `bh land` then merges that PR through gh-axi behind
the captain's approval, exactly as for `direct-pr`.

### Driving gates

`ship` passes `--yes` so the pipeline fixes eligible findings and accepts
results on its own, bounded by `--wait` (default 480s). A run that parks on a
gate the pipeline cannot resolve returns without a PR; `bh ship` prints the
gate output instead of pretending success.

### PR discovery

AXI has no `--json`; `parse_pr` reads the first `pr: "<url>"` line from the
run output, falling back to `axi status`.

## Out of Scope

- Merging (still `bh land`, captain-approved).
- CI monitoring and handoff as part of ship; those are no-mistakes-side.

## Verify

- [ ] `ship` runs `axi run --intent-file … --yes --wait …` in the task's
      worktree and records the parsed PR URL on `meta.toml`.
- [ ] `land` in `no-mistakes` mode merges via gh-axi and tears down.
- [ ] `parse_pr` reads a URL and ignores a missing one.
- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
      `cargo test --workspace` and `tsc --noEmit` pass.
