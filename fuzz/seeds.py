"""Writes the golden inputs of docs/spec/cases as a starting corpus for both fuzz targets.

Usage: python3 fuzz/seeds.py    (from the repository root; writes fuzz/corpus/, which is ignored)
"""

from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# The order of the formats in fuzz_targets/collapse.rs.
FORMATS = ["perf", "dtrace", "recursive", "guess", "sample", "vtune", "vsprof", "xctrace", "ghcprof"]


def main() -> None:
    corpus = {name: ROOT / "fuzz" / "corpus" / name for name in ("collapse", "flamegraph")}
    for directory in corpus.values():
        directory.mkdir(parents=True, exist_ok=True)
    written = 0
    for path in sorted((ROOT / "docs/spec/cases").glob("*/*.in*")):
        kind = path.parent.name
        data = path.read_bytes()
        if kind in FORMATS:
            target, head = "collapse", bytes([FORMATS.index(kind)])
            # The same once more as a long input, for several threads.
            (corpus[target] / f"long-{kind}-{path.name}").write_bytes(bytes([135 + FORMATS.index(kind)]) + data)
        else:
            target, head = "flamegraph", bytes([written % 256, written % 16, written % 8])
        (corpus[target] / f"{kind}-{path.name}").write_bytes(head + data)
        written += 1
    if written == 0:
        raise SystemExit("no golden inputs found")
    print(f"{written} seeds")


if __name__ == "__main__":
    main()
