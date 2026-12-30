#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
COUNTS="100 500 1500"
NOESIS_BIN="noesis"
QUARTZ_DIR="${QUARTZ_DIR:-}"
OUT_JSON=""
WORKDIR=""
RUNS=1
KEEP_WORKDIR=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --counts)
      COUNTS="$2"
      shift 2
      ;;
    --noesis-bin)
      NOESIS_BIN="$2"
      shift 2
      ;;
    --quartz-dir)
      QUARTZ_DIR="$2"
      shift 2
      ;;
    --out-json)
      OUT_JSON="$2"
      shift 2
      ;;
    --workdir)
      WORKDIR="$2"
      KEEP_WORKDIR=1
      shift 2
      ;;
    --runs)
      RUNS="$2"
      shift 2
      ;;
    --help|-h)
      echo "Usage: $0 [--counts \"100 500 1500\"] [--noesis-bin <path>] [--quartz-dir <path>] [--runs <n>] [--out-json <path>] [--workdir <dir>]"
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      exit 2
      ;;
  esac
done

if ! command -v python3 >/dev/null 2>&1; then
  echo "python3 is required" >&2
  exit 1
fi

if ! command -v "$NOESIS_BIN" >/dev/null 2>&1 && [[ ! -x "$NOESIS_BIN" ]]; then
  echo "noesis binary not found: $NOESIS_BIN" >&2
  exit 1
fi
NOESIS_RESOLVED="$(command -v "$NOESIS_BIN" 2>/dev/null || readlink -f "$NOESIS_BIN")"

if [[ -z "$WORKDIR" ]]; then
  WORKDIR="$(mktemp -d -t noesis-bench.XXXXXX)"
fi
mkdir -p "$WORKDIR"

cleanup() {
  if [[ "$KEEP_WORKDIR" -eq 0 && -d "$WORKDIR" ]]; then
    rm -rf "$WORKDIR"
  fi
}
trap cleanup EXIT

QUARTZ_ENABLED=0
QUARTZ_STAGE=""
QUARTZ_NODE_MODULES_BYTES=0
if [[ -n "$QUARTZ_DIR" && -d "$QUARTZ_DIR" && -f "$QUARTZ_DIR/quartz/bootstrap-cli.mjs" && -d "$QUARTZ_DIR/node_modules" ]]; then
  if command -v node >/dev/null 2>&1; then
    QUARTZ_ENABLED=1
    QUARTZ_STAGE="$WORKDIR/quartz-stage"
    mkdir -p "$QUARTZ_STAGE"
    for item in package.json quartz quartz.config.ts quartz.layout.ts quartz.styles tsconfig.json globals.d.ts index.d.ts; do
      if [[ -e "$QUARTZ_DIR/$item" ]]; then
        cp -a "$QUARTZ_DIR/$item" "$QUARTZ_STAGE/$item"
      fi
    done
    ln -s "$(readlink -f "$QUARTZ_DIR/node_modules")" "$QUARTZ_STAGE/node_modules"
    QUARTZ_NODE_MODULES_BYTES="$(du -sb "$QUARTZ_DIR/node_modules" | awk '{print $1}')"
  fi
fi

NOESIS_BIN_BYTES="$(stat -c%s "$NOESIS_RESOLVED")"
RESULTS_NDJSON="$WORKDIR/results.ndjson"
: > "$RESULTS_NDJSON"

measure_cmd() {
  local cwd="$1"
  local label="$2"
  shift 2
  python3 - "$cwd" "$label" "$@" <<'PY'
import json
import os
import resource
import subprocess
import sys
import time

cwd = sys.argv[1]
label = sys.argv[2]
cmd = sys.argv[3:]

has_gnu_time = os.path.isfile("/usr/bin/time") and os.access("/usr/bin/time", os.X_OK)
start_ns = time.perf_counter_ns()
if has_gnu_time:
    proc = subprocess.run(
        ["/usr/bin/time", "-v", *cmd],
        cwd=cwd,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
        text=True,
    )
    elapsed_ms = (time.perf_counter_ns() - start_ns) / 1_000_000.0
    max_rss_kb = 0
    for line in proc.stderr.splitlines():
        if "Maximum resident set size" in line:
            try:
                max_rss_kb = int(line.split(":")[-1].strip())
            except ValueError:
                pass
            break
    if proc.returncode != 0:
        sys.stderr.write(f"command failed ({label}): rc={proc.returncode}\n{proc.stderr}\n")
        sys.exit(proc.returncode)
else:
    proc = subprocess.Popen(
        cmd,
        cwd=cwd,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
    )
    _, status, rusage = os.wait4(proc.pid, 0)
    elapsed_ms = (time.perf_counter_ns() - start_ns) / 1_000_000.0
    rc = os.waitstatus_to_exitcode(status)
    max_rss_kb = int(rusage.ru_maxrss)
    if rc != 0:
        err = proc.stderr.read().decode("utf-8", errors="replace") if proc.stderr else ""
        sys.stderr.write(f"command failed ({label}): rc={rc}\n{err}\n")
        sys.exit(rc)

print(json.dumps({
    "label": label,
    "wall_ms": round(elapsed_ms, 2),
    "peak_rss_mib": round(max_rss_kb / 1024.0, 2),
}))
PY
}

dir_bytes() {
  local target="$1"
  if [[ -d "$target" ]]; then
    du -sb "$target" | awk '{print $1}'
  else
    echo 0
  fi
}

echo "Starting benchmark (counts: $COUNTS, runs: $RUNS, quartz: $QUARTZ_ENABLED)"

for count in $COUNTS; do
  CORPUS="$WORKDIR/corpus-$count"
  python3 "$SCRIPT_DIR/generate_corpus.py" --count "$count" --out "$CORPUS" --clean >/dev/null

  NOESIS_OUT="$WORKDIR/noesis-out-$count"
  NOESIS_CFG="$WORKDIR/noesis-$count.toml"
  cat > "$NOESIS_CFG" <<EOF
[site]
title = "Bench $count"
base_url = "https://example.com"
locale = "en-US"

[media]
optimize_images = false
orphan_media = "keep"
transcode_wav = false

[modules]
enabled = false
title = "Modules"
subtitle = "Practice"
institution = "Benchmark"

[profiles.default]
vault_root = "$CORPUS"
output_dir = "$NOESIS_OUT"
EOF

  NOESIS_COLD_JSON="$WORKDIR/noesis-cold-$count.ndjson"
  : > "$NOESIS_COLD_JSON"
  for run_idx in $(seq 1 "$RUNS"); do
    rm -rf "$NOESIS_OUT"
    measure_cmd "$WORKDIR" "noesis-cold-$count-$run_idx" "$NOESIS_RESOLVED" build --config "$NOESIS_CFG" --force >> "$NOESIS_COLD_JSON"
  done
  NOESIS_INC_JSON="$(measure_cmd "$WORKDIR" "noesis-inc-$count" "$NOESIS_RESOLVED" build --config "$NOESIS_CFG")"
  NOESIS_OUT_BYTES="$(dir_bytes "$NOESIS_OUT")"

  python3 - "$count" "$NOESIS_COLD_JSON" "$NOESIS_INC_JSON" "$NOESIS_OUT_BYTES" "$NOESIS_BIN_BYTES" >> "$RESULTS_NDJSON" <<'PY'
import json, statistics, sys
count = int(sys.argv[1])
cold = [json.loads(line) for line in open(sys.argv[2]) if line.strip()]
inc = json.loads(sys.argv[3])
out_bytes = int(sys.argv[4])
bin_bytes = int(sys.argv[5])
print(json.dumps({
    "tool": "noesis",
    "notes": count,
    "cold_ms": round(statistics.median(r["wall_ms"] for r in cold), 2),
    "cold_rss_mib": round(statistics.median(r["peak_rss_mib"] for r in cold), 2),
    "inc_ms": inc["wall_ms"],
    "inc_rss_mib": inc["peak_rss_mib"],
    "output_bytes": out_bytes,
    "output_mib": round(out_bytes / (1024 * 1024), 2),
    "footprint_bytes": bin_bytes,
    "footprint_mib": round(bin_bytes / (1024 * 1024), 2),
    "runs": len(cold),
}))
PY

  if [[ "$QUARTZ_ENABLED" -eq 1 ]]; then
    QUARTZ_OUT="$WORKDIR/quartz-out-$count"
    QUARTZ_COLD_JSON="$WORKDIR/quartz-cold-$count.ndjson"
    : > "$QUARTZ_COLD_JSON"
    for run_idx in $(seq 1 "$RUNS"); do
      rm -rf "$QUARTZ_OUT" "$QUARTZ_STAGE/.quartz-cache"
      measure_cmd "$QUARTZ_STAGE" "quartz-cold-$count-$run_idx" node ./quartz/bootstrap-cli.mjs build -d "$CORPUS" -o "$QUARTZ_OUT" >> "$QUARTZ_COLD_JSON"
    done
    QUARTZ_INC_JSON="$(measure_cmd "$QUARTZ_STAGE" "quartz-inc-$count" node ./quartz/bootstrap-cli.mjs build -d "$CORPUS" -o "$QUARTZ_OUT")"
    QUARTZ_OUT_BYTES="$(dir_bytes "$QUARTZ_OUT")"

    python3 - "$count" "$QUARTZ_COLD_JSON" "$QUARTZ_INC_JSON" "$QUARTZ_OUT_BYTES" "$QUARTZ_NODE_MODULES_BYTES" >> "$RESULTS_NDJSON" <<'PY'
import json, statistics, sys
count = int(sys.argv[1])
cold = [json.loads(line) for line in open(sys.argv[2]) if line.strip()]
inc = json.loads(sys.argv[3])
out_bytes = int(sys.argv[4])
fp_bytes = int(sys.argv[5])
print(json.dumps({
    "tool": "quartz",
    "notes": count,
    "cold_ms": round(statistics.median(r["wall_ms"] for r in cold), 2),
    "cold_rss_mib": round(statistics.median(r["peak_rss_mib"] for r in cold), 2),
    "inc_ms": inc["wall_ms"],
    "inc_rss_mib": inc["peak_rss_mib"],
    "output_bytes": out_bytes,
    "output_mib": round(out_bytes / (1024 * 1024), 2),
    "footprint_bytes": fp_bytes,
    "footprint_mib": round(fp_bytes / (1024 * 1024), 2),
    "runs": len(cold),
}))
PY
  fi
done

python3 - "$RESULTS_NDJSON" "$OUT_JSON" <<'PY'
import json, sys

rows = [json.loads(line) for line in open(sys.argv[1]) if line.strip()]
out_json = sys.argv[2]

if out_json:
    with open(out_json, "w", encoding="utf-8") as fh:
        json.dump(rows, fh, indent=2)

print("")
print("| Notes | Tool | Cold (ms) | Cold RSS (MiB) | Incremental (ms) | Inc RSS (MiB) | Output (MiB) | Footprint (MiB) |")
print("| ---: | :--- | ---: | ---: | ---: | ---: | ---: | ---: |")
for r in rows:
    print(
        f"| {r['notes']} | {r['tool']} | {r['cold_ms']:.1f} | {r['cold_rss_mib']:.1f} | "
        f"{r['inc_ms']:.1f} | {r['inc_rss_mib']:.1f} | {r['output_mib']:.2f} | {r['footprint_mib']:.2f} |"
    )

by_notes = {}
for r in rows:
    by_notes.setdefault(r["notes"], {})[r["tool"]] = r

speedups = []
for notes, tools in sorted(by_notes.items()):
    if "noesis" in tools and "quartz" in tools and tools["noesis"]["cold_ms"] > 0:
        n, q = tools["noesis"], tools["quartz"]
        speedups.append(
            f"- {notes} notes: cold {q['cold_ms'] / n['cold_ms']:.1f}x faster, "
            f"RSS {q['cold_rss_mib'] / n['cold_rss_mib']:.1f}x lower, "
            f"incremental {q['inc_ms'] / max(n['inc_ms'], 0.1):.1f}x faster"
        )
if speedups:
    print("")
    print("Speedup summary (Noesis vs Quartz):")
    print("\n".join(speedups))
PY
