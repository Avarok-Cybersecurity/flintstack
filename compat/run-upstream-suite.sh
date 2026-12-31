#!/usr/bin/env bash
# Runs the test files of inferno 0.12.8, unmodified, against flintstack.
#
# Only the tests and their data are fetched, at pinned commits, into the work directory; the
# library's own source is not. The tests are never committed here and are not meant to be read:
# only their names and results are printed. They are built in a scratch package named `inferno`
# that re-exports flintstack and builds flintstack's program under the original's program names.
#
# Usage: compat/run-upstream-suite.sh <work-dir>
set -euo pipefail

COMMIT=929be68e19a27da062623c6da5255e8b96faebbc
DATA_COMMIT=57207afbe114e3d50c6c7aef93d3206ef76cf6e2

work=${1:?usage: run-upstream-suite.sh <work-dir>}
root=$(cd "$(dirname "$0")/.." && pwd)
mkdir -p "$work"
work=$(cd "$work" && pwd)

fetch() { # directory url commit pattern...
  local dir=$1 url=$2 commit=$3
  shift 3
  [ -d "$dir/.git" ] || git init -q "$dir"
  git -C "$dir" config remote.origin.url "$url"
  git -C "$dir" sparse-checkout set --no-cone "$@"
  git -C "$dir" fetch -q --depth 1 --filter=blob:none origin "$commit"
  git -C "$dir" checkout -q --force "$commit"
}
fetch "$work/tests-source" https://github.com/jonhoo/inferno "$COMMIT" '/tests/'
fetch "$work/data-source" https://github.com/jonhoo/FlameGraph "$DATA_COMMIT" '/test/' '/example-*'

shim=$work/shim
mkdir -p "$shim/src"
rm -rf "$shim/tests" "$shim/flamegraph"
cp -R "$work/tests-source/tests" "$shim/tests"
cp -R "$work/data-source" "$shim/flamegraph"
printf 'pub use flintstack::*;\n' > "$shim/src/lib.rs"
{
  cat <<TOML
[package]
name = "inferno"
version = "0.12.8"
edition = "2021"
publish = false

[features]
default = ["multithreaded", "nameattr"]
multithreaded = ["flintstack/multithreaded"]
nameattr = ["flintstack/nameattr"]

[dependencies]
flintstack = { path = "$root" }
log = "0.4"

[dev-dependencies]
assert_cmd = "=2.1.1"
flate2 = "=1.1.9"
maplit = "=1.0.2"
pretty_assertions = "=1.4.1"
rand = { version = "0.10", features = ["thread_rng"] }
rgb = "0.8"
serde = "1.0.145"
testing_logger = "=0.1.1"

[workspace]
TOML
  for name in collapse-{perf,dtrace,xctrace,sample,vtune,vsprof,ghcprof,guess,recursive} flamegraph diff-folded; do
    printf '\n[[bin]]\nname = "inferno-%s"\npath = "%s/src/main.rs"\n' "$name" "$root"
  done
} > "$shim/Cargo.toml"

cd "$shim"
set +e
cargo test --no-fail-fast --tests >"$work/output.txt" 2>&1 </dev/null
set -e
grep -E '^(test |test result|error(\[|:))' "$work/output.txt"
