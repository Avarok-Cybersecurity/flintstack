#!/usr/bin/env bash
# Builds and tests real projects that use inferno, with that one dependency line pointed at
# flintstack and nothing else changed. Its tests run first with inferno and then with flintstack, and
# every test has to end the same way. Each project is fetched at a pinned commit into the work
# directory and is never committed here.
#
# Usage: compat/run-dependents.sh <work-dir> [name ...]     (default: every project)
set -euo pipefail

work=${1:?usage: run-dependents.sh <work-dir> [name ...]}
shift
root=$(cd "$(dirname "$0")/.." && pwd)
version=$(awk -F'"' '/^\[/{p=($0=="[package]")} p && /^version *=/{print $2; exit}' "$root/Cargo.toml")
[ -n "$version" ] || { echo "no version in Cargo.toml" >&2; exit 1; }

# name | repository | commit | cargo arguments that enable and exercise inferno
projects='pprof-rs|https://github.com/tikv/pprof-rs|8d6c5cd2fddaa732d54262f3440df680cf871e1d|test --features flamegraph
flamegraph|https://github.com/flamegraph-rs/flamegraph|da9049c9a28a3a0e9f82f9134c8c2fa5866a06e5|test
dua-cli|https://github.com/Byron/dua-cli|7d6341390da970f56225d659dbfbe1be66598f10|test --bin dua'

wanted() { [ "$#" -eq 1 ] && return 0; local n=$1; shift; printf '%s\n' "$@" | grep -qx "$n"; }

# outcomes <dir> <file> <cargo arguments...>: one sorted `test NAME ... RESULT` line per test.
outcomes() {
  local dir=$1 file=$2
  shift 2
  (cd "$dir" && cargo "$@" --no-fail-fast 2>&1) | tee "$file.log" | grep -E '^(error|test )' || true
  { grep -oE '^test [^ ]+ (- .* )?\.\.\. (ok|FAILED|ignored)' "$file.log" || true; } | sort > "$file"
  grep -q '^test result:' "$file.log" || { echo "::error::the tests did not run; see above" >&2; exit 1; }
}

# graph <dir> <file>: what its `flamegraph` program draws from a perf recording, without the script
# element. A stand-in for perf prints one of our golden inputs. Linux only: elsewhere it calls others.
graph() {
  (cd "$1" && cargo build -q --bin flamegraph)
  printf '#!/bin/sh\nexec cat "%s"\n' "$root/docs/spec/cases/perf/all.in" > "$work/perf"
  chmod +x "$work/perf"
  PERF="$work/perf" "$1/target/debug/flamegraph" --perfdata "$work/perf" --deterministic -o "$2.full" >/dev/null
  perl -0777 -pe 's/<script.*?<\/script>//sg' "$2.full" > "$2"
  grep -q '<rect' "$2" || { echo "::error::no graph was drawn" >&2; exit 1; }
}

mkdir -p "$work"
ran=0
while IFS='|' read -r name repo commit args; do
  wanted "$name" "$@" || continue
  dir="$work/$name"
  if [ ! -d "$dir/.git" ]; then
    git init -q "$dir"
    git -C "$dir" remote add origin "$repo"
  fi
  git -C "$dir" fetch -q --depth 1 origin "$commit"
  git -C "$dir" checkout -q --force "$commit"
  read -ra cargo_args <<<"$args"
  echo "$name with inferno"
  outcomes "$dir" "$work/$name.inferno" "${cargo_args[@]}"
  drawn=no
  [ "$name/$(uname)" = flamegraph/Linux ] && drawn=yes
  [ "$drawn" = no ] || graph "$dir" "$work/$name.inferno.svg"
  FLINTSTACK_PATH="$root" FLINTSTACK_VERSION="$version" python3 -I "$root/compat/swap-dependency.py" "$dir/Cargo.toml"
  git -C "$dir" --no-pager diff --stat
  echo "$name with flintstack"
  outcomes "$dir" "$work/$name.flintstack" "${cargo_args[@]}"
  diff "$work/$name.inferno" "$work/$name.flintstack" || { echo "::error::$name: tests differ" >&2; exit 1; }
  if [ "$drawn" = yes ]; then
    graph "$dir" "$work/$name.flintstack.svg"
    cmp "$work/$name.inferno.svg" "$work/$name.flintstack.svg" || { echo "::error::$name: graphs differ" >&2; exit 1; }
    echo "$name: draws the same graph, $(grep -o '<rect' "$work/$name.flintstack.svg" | wc -l | tr -d ' ') rectangles"
  fi
  if (cd "$dir" && cargo tree -i inferno >/dev/null 2>&1); then
    echo "::error::$name still builds inferno itself" >&2
    exit 1
  fi
  echo "$name: the same $(wc -l < "$work/$name.flintstack" | tr -d ' ') tests end the same way," \
    "$(grep -c ' ok$' "$work/$name.flintstack" || true) pass"
  ran=$((ran + 1))
done <<<"$projects"
[ "$ran" -gt 0 ] || { echo "no project matched" >&2; exit 1; }
echo "$ran dependent project(s) work the same"
