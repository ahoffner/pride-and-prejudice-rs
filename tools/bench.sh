#!/usr/bin/env bash
# tools/bench.sh -- compare the 1813 legacy implementation (C) against the
# 1.8.13 rewrite (Rust), end to end, and write BENCHMARKS.generated.md.
#
# Measures, for each workload (whole novel, one chapter, table of contents,
# word statistics):
#   * wall-clock time   hyperfine if installed, else tools/bench_harness.py
#   * peak RSS          wait4(2) rusage via tools/peak_rss.c (as /usr/bin/time -v)
#   * output size       bytes written to stdout
# and, once:
#   * binary size       as built, and stripped
#   * leaks             valgrind --leak-check=full, if valgrind is installed
#   * micro-benchmarks  cargo bench (only with CRITERION=1)
#
# Environment:
#   RUNS=30       timed runs per command
#   WARMUP=3      untimed warmup runs per command
#   CRITERION=0   set to 1 to also run `cargo bench --bench regency`
#   OUT=BENCHMARKS.generated.md
#
# Usage: tools/bench.sh
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
RUNS=${RUNS:-30}
WARMUP=${WARMUP:-3}
CRITERION=${CRITERION:-0}
OUT=${OUT:-$ROOT/BENCHMARKS.generated.md}
TARGET=${CARGO_TARGET_DIR:-$ROOT/target}
HARNESS="python3 $ROOT/tools/bench_harness.py"
WORK=$(mktemp -d /tmp/pp_bench_XXXX)
trap 'rm -rf "$WORK"' EXIT

say() { printf '\033[1m== %s\033[0m\n' "$*" >&2; }

# ---------------------------------------------------------------------------
say "building the 1.8.13 rewrite (cargo build --release)"
cargo build --release --quiet
RUST="$TARGET/release/pride-and-prejudice"

say "building the 1813 legacy implementation (make -C legacy, gcc -O2)"
make -C legacy --quiet CFLAGS="-O2 -Wall -Wextra -std=c99" >&2
C="$ROOT/legacy/build/pride_and_prejudice"

say "checking that the legacy binding is faithful to the manuscript"
"$C" --chapter 1 | cmp - <(cat tools/original/chapter_01.txt; echo) \
    || { echo "legacy --chapter 1 does not match tools/original/chapter_01.txt" >&2; exit 1; }
"$RUST" --chapter 1 >/dev/null

say "building tools/peak_rss (peak RSS helper)"
cc -O2 -o "$WORK/peak_rss" tools/peak_rss.c
export PP_PEAK_RSS="$WORK/peak_rss"
"$PP_PEAK_RSS" true > "$WORK/rss_floor.txt"

# ---------------------------------------------------------------------------
if command -v hyperfine >/dev/null 2>&1; then
    TIMER="hyperfine $(hyperfine --version | awk '{print $2}') (-N, $RUNS runs, $WARMUP warmup)"
    HAVE_HYPERFINE=1
else
    TIMER="tools/bench_harness.py loop timer ($RUNS runs, $WARMUP warmup; hyperfine not installed)"
    HAVE_HYPERFINE=0
fi
say "timer: $TIMER"

# label|args
CASES=(
    "Whole novel|"
    "Single chapter|--chapter 34"
    "Table of contents|--toc"
    "Word statistics|--stats"
)

i=0
for case in "${CASES[@]}"; do
    label=${case%%|*}
    args=${case#*|}
    say "workload: $label ${args:+($args)}"
    # shellcheck disable=SC2086
    {
        if [ "$HAVE_HYPERFINE" = 1 ]; then
            hyperfine -N --style none --warmup "$WARMUP" --runs "$RUNS" \
                --export-json "$WORK/hf_$i.json" \
                -n c "$C $args" -n rust "$RUST $args" >&2
            python3 - "$WORK/hf_$i.json" "$WORK/c_time_$i.json" "$WORK/rust_time_$i.json" <<'PY'
import json, sys
r = json.load(open(sys.argv[1]))["results"]
for res, out in zip(r, sys.argv[2:]):
    # hyperfine 1.x puts the statistics at top level; 2.x under summary.
    s = res if "mean" in res else res["summary"]["time_wall_clock"]
    json.dump({k: s[k] for k in ("mean", "stddev", "min", "max", "median")}, open(out, "w"))
PY
        else
            $HARNESS time --runs "$RUNS" --warmup "$WARMUP" -- "$C" $args > "$WORK/c_time_$i.json"
            $HARNESS time --runs "$RUNS" --warmup "$WARMUP" -- "$RUST" $args > "$WORK/rust_time_$i.json"
        fi
        $HARNESS rss --runs 5 -- "$C" $args > "$WORK/c_rss_$i.json"
        $HARNESS rss --runs 5 -- "$RUST" $args > "$WORK/rust_rss_$i.json"
        $HARNESS bytes -- "$C" $args > "$WORK/c_bytes_$i.json"
        $HARNESS bytes -- "$RUST" $args > "$WORK/rust_bytes_$i.json"
    }
    printf '%s\n%s\n' "$label" "$args" > "$WORK/case_$i.txt"
    i=$((i + 1))
done
NCASES=$i

# ---------------------------------------------------------------------------
say "binary sizes"
strip -o "$WORK/c.stripped" "$C"
strip -o "$WORK/rust.stripped" "$RUST"
printf '{"c": %s, "rust": %s, "c_stripped": %s, "rust_stripped": %s}\n' \
    "$(stat -c %s "$C")" "$(stat -c %s "$RUST")" \
    "$(stat -c %s "$WORK/c.stripped")" "$(stat -c %s "$WORK/rust.stripped")" > "$WORK/binary.json"

# ---------------------------------------------------------------------------
HAVE_VALGRIND=0
if command -v valgrind >/dev/null 2>&1; then
    HAVE_VALGRIND=1
    say "valgrind --leak-check=full"
    for ((i = 0; i < NCASES; i++)); do
        args=$(sed -n 2p "$WORK/case_$i.txt")
        for impl in c rust; do
            bin=$C; [ "$impl" = rust ] && bin=$RUST
            # shellcheck disable=SC2086
            valgrind --leak-check=full "$bin" $args >/dev/null 2> "$WORK/vg_${impl}_$i.log" || true
        done
    done
else
    say "valgrind not installed; skipping leak counts"
fi

# ---------------------------------------------------------------------------
if [ "$CRITERION" = 1 ]; then
    say "cargo bench --bench regency"
    cargo bench --quiet --bench regency 2>&1 | tee "$WORK/criterion.log" >&2
fi

# ---------------------------------------------------------------------------
say "writing $OUT"
CPU=$(awk -F': ' '/model name/ {print $2; exit}' /proc/cpuinfo 2>/dev/null || echo unknown)
python3 - "$WORK" "$NCASES" "$HAVE_VALGRIND" "$TIMER" "$CPU" "$(nproc)" "$(uname -sr)" \
    "$(rustc --version)" "$(cc --version | head -1)" "$RUNS" "$ROOT" > "$WORK/results.json" <<'PY'
import json, os, re, sys, datetime
work, n, have_vg, timer, cpu, cores, kernel, rustc, cc, runs, root = sys.argv[1:]
n = int(n)
ld = lambda p: json.load(open(os.path.join(work, p)))

def vg(path):
    s = open(path).read()
    m = re.search(r"definitely lost: ([\d,]+) bytes in ([\d,]+) blocks", s)
    if m and m.group(1) != "0":
        lost = f"{m.group(1)} bytes in {m.group(2)} blocks"
    else:
        lost = "none (all heap blocks freed)" if "All heap blocks were freed" in s else "0 bytes"
    e = re.search(r"ERROR SUMMARY: (\d+) errors", s)
    return {"lost": lost, "errors": int(e.group(1)) if e else -1}

cases, vgs = [], []
for i in range(n):
    label, args = (open(os.path.join(work, f"case_{i}.txt")).read().split("\n") + [""])[:2]
    entry = {"label": label, "args": args}
    for impl in ("c", "rust"):
        entry[impl] = {
            "time": ld(f"{impl}_time_{i}.json"),
            "max_rss_kib": ld(f"{impl}_rss_{i}.json")["max_rss_kib"],
            "bytes": ld(f"{impl}_bytes_{i}.json")["bytes"],
        }
    cases.append(entry)
    if have_vg == "1":
        vgs.append({"label": label, "c": vg(os.path.join(work, f"vg_c_{i}.log")),
                    "rust": vg(os.path.join(work, f"vg_rust_{i}.log"))})

crit = []
p = os.path.join(work, "criterion.log")
if os.path.exists(p):
    prev = ""
    for line in open(p):
        line = line.rstrip()
        m = re.search(r"time:\s+\[(.*)\]", line)
        if m:
            name = line[: line.index("time:")].strip() or prev
            crit.append((name, m.group(1)))
        elif line.strip() and not line.startswith(("Benchmarking", " ", "Found", "Gnuplot", "change:", "Performance", "No change", "Change within")):
            prev = line.strip()

json.dump({
    "env": {
        "date": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d %H:%M UTC"),
        "cpu": cpu, "cores": cores, "kernel": kernel, "rustc": rustc, "cc": cc,
        "timer": timer, "runs": runs, "tree": root,
    },
    "cases": cases,
    "binary": ld("binary.json"),
    "rss_floor_kib": int(open(os.path.join(work, "rss_floor.txt")).read()),
    "valgrind": vgs,
    "criterion": crit,
}, sys.stdout, indent=1)
PY
$HARNESS report "$WORK/results.json" "$OUT"
cp "$WORK/results.json" "${OUT%.md}.json"
say "done: $OUT"
cat "$OUT"
