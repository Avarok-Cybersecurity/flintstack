#!/usr/bin/env bash
# Builds and tests real projects that use inferno, with that one dependency line pointed at
# flintstack and nothing else changed. Each project is fetched at a pinned commit into the work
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
  FLINTSTACK_PATH="$root" FLINTSTACK_VERSION="$version" python3 -I "$root/compat/swap-dependency.py" "$dir/Cargo.toml"
  git -C "$dir" --no-pager diff --stat
  read -ra cargo_args <<<"$args"
  (cd "$dir" && cargo "${cargo_args[@]}")
  if (cd "$dir" && cargo tree -i inferno >/dev/null 2>&1); then
    echo "::error::$name still builds inferno itself" >&2
    exit 1
  fi
  echo "$name: ok"
  ran=$((ran + 1))
done <<<"$projects"
[ "$ran" -gt 0 ] || { echo "no project matched" >&2; exit 1; }
echo "$ran dependent project(s) pass"
