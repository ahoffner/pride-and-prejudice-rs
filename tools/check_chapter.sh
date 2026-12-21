#!/usr/bin/env bash
# Check one chapter in isolation: builds a scratch crate containing only the
# Regency prelude and the given chapter, then runs its unit tests, doctests
# (including compile_fail doctests) and clippy. Safe to run while other
# chapters are mid-edit.
#
# Usage: tools/check_chapter.sh <N>
set -euo pipefail
N=$(printf "%02d" "$((10#$1))")
ROOT=$(cd "$(dirname "$0")/.." && pwd)
FILE=$(ls "$ROOT"/src/volume_*/chapter_"$N".rs)
SCRATCH=$(mktemp -d /tmp/pp_check_"$N"_XXXX)
mkdir -p "$SCRATCH/src"
cat > "$SCRATCH/Cargo.toml" <<TOML
[package]
name = "pride_and_prejudice"
version = "1.8.13"
edition = "2024"
[dependencies]
TOML
cat > "$SCRATCH/src/lib.rs" <<RS
#![warn(missing_docs)]
//! scratch
#[path = "$ROOT/src/regency/mod.rs"]
pub mod regency;
#[path = "$FILE"]
pub mod chapter;
#[test]
fn scene_runs() { (chapter::CHAPTER.scene)(); assert_eq!(chapter::CHAPTER.number, $((10#$N))); }
RS
export CARGO_TARGET_DIR=/tmp/pp_check_target_"$N"
cd "$SCRATCH"
echo "== chapter $N: cargo test =="
cargo test --quiet 2>&1 | grep -v "^$" | tail -25
echo "== chapter $N: clippy =="
cargo clippy --quiet --all-targets -- -D warnings 2>&1 | tail -30 && echo "clippy: clean"
echo "== chapter $N: Austen fidelity =="
python3 "$ROOT/tools/austen_fidelity.py" "$((10#$N))" || true
rm -rf "$SCRATCH"
