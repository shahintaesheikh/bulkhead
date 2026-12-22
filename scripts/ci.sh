#!/usr/bin/env bash
# CI calls this helper so local and hosted check commands stay in sync.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

ext_dir="extensions/bulkhead-orch"

rust_fmt() { cargo fmt --all -- --check; }
rust_clippy() { cargo clippy --all-targets -- -D warnings; }
rust_test() { cargo test --workspace; }
ext_typecheck() {
  (cd "$ext_dir" && npm ci && npm run typecheck)
}
build_release() { cargo build --workspace --release; }

case "${1-}" in
  fmt) rust_fmt ;;
  clippy) rust_clippy ;;
  test) rust_test ;;
  typecheck) ext_typecheck ;;
  build) build_release ;;
  *)
    echo "usage: $0 {fmt|clippy|test|typecheck|build}" >&2
    exit 2
    ;;
esac
