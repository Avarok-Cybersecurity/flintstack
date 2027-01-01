#!/usr/bin/env bash
# Records real programs at work with Linux perf and writes each recording as `perf script` text, the
# input of the `real-*` workloads. Virtual machines have no hardware counters, hence `cpu-clock`.
#
# Usage: scripts/bench/record.sh <output-dir>     (Linux, with sudo; needs perf, git, python3, sqlite3)
set -euo pipefail

out=${1:?usage: record.sh <output-dir>}
root=$(cd "$(dirname "$0")/../.." && pwd)
mkdir -p "$out"
out=$(cd "$out" && pwd)
work=$(mktemp -d)
trap 'rm -rf "${work:?}"' EXIT

sudo sysctl -q kernel.perf_event_paranoid=-1 kernel.kptr_restrict=0 kernel.perf_event_mlock_kb=65536

# record <name> <perf options...> -- <command...>
record() {
  local name=$1 options=()
  shift
  while [ "$1" != -- ]; do options+=("$1"); shift; done
  shift
  echo "recording $name: $*"
  (cd "$work" && perf record -q -e cpu-clock "${options[@]}" -o "$work/$name.data" -- "$@" > /dev/null)
  perf script -i "$work/$name.data" > "$out/$name.perf" 2> "$work/$name.log" || { cat "$work/$name.log" >&2; exit 1; }
  rm "$work/$name.data"
  printf '%s: %s bytes, %s samples\n' "$name" "$(wc -c < "$out/$name.perf")" "$(grep -c '^$' "$out/$name.perf")"
  [ -s "$out/$name.perf" ] || { echo "nothing was recorded" >&2; exit 1; }
}

# The Rust compiler, building this library and the benchmark with inferno in it.
export CARGO_TARGET_DIR="$work/target"
cargo fetch --locked --manifest-path "$root/bench/Cargo.toml"
record rustc -F 499 -g -- cargo build --release --locked --manifest-path "$root/bench/Cargo.toml"

# git, reading the whole history of a public repository.
git clone -q --bare https://github.com/BurntSushi/ripgrep "$work/repo"
record git -F 1999 -g -- git -C "$work/repo" log --stat --patch 14.1.1

# The Python interpreter, compiling its own standard library to bytecode.
stdlib=$(python3 -c 'import sysconfig; print(sysconfig.get_path("stdlib"))')
cp -r "$stdlib" "$work/stdlib"
record python -F 999 -g -- python3 -m compileall -q -f "$work/stdlib"

# SQLite: two million rows, an index, a sort. Stacks from debug information, as cargo flamegraph asks.
cat > "$work/rows.sql" <<'SQL'
create table t(a integer, b text);
with recursive n(i) as (select 1 union all select i + 1 from n where i < 2000000)
  insert into t select (i * 7919) % 1000003, hex(i * 31) from n;
create index by_b on t(b);
select count(*), sum(a) from (select * from t order by a, b);
select substr(b, 1, 3) as k, count(*) from t group by k order by 2 desc limit 5;
SQL
record sqlite -F 499 --call-graph dwarf,16384 -- sqlite3 :memory: ".read $work/rows.sql"

# Everything that runs on the machine, the kernel included, while the compiler works.
rm -rf "${work:?}/target"
record machine -F 199 -a -g -- cargo build --release --locked --manifest-path "$root/bench/Cargo.toml"
