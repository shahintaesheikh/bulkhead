#!/usr/bin/env bash
# Shared checks for bulkhead. CI runs these same subcommands so local and
# pipeline results stay identical.
#
# Usage: scripts/ci.sh {fmt|clippy|test|typecheck|build|all}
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

cmd="${1:-all}"
case "$cmd" in
  fmt) rust_fmt ;;
  clippy) rust_clippy ;;
  test) rust_test ;;
  typecheck) ext_typecheck ;;
  build) build_release ;;
  all)
    rust_fmt
    rust_clippy
    rust_test
    ext_typecheck
    build_release
    ;;
  *)
    echo "usage: $0 {fmt|clippy|test|typecheck|build|all}" >&2
    exit 2
    ;;
esac
