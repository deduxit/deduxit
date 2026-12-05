#!/usr/bin/env bash
# deduxit © Fabian Lukas Grubmüller 2026
# Licensed under the EUPL

# The comparison of deduxit with the other provers (bench/TOOLS.md): every
# problem of the LLTP library (intuitionistic and classical), qcover's
# coverability problems, the generated families, and the ILTP library's
# propositional and first-order problems of ordinary logic (classical and
# intuitionistic), run by every tool whose fragment covers it, each run
# measured by BenchExec's runexec under one time and memory limit. The same script runs on the author's machine and
# in the CI job; nothing in it is specific to a machine.
#
#   bench/comparison.sh [--out DIR] [--shard K/N] [--cores LIST]
#                       [--default-cores LIST] [--timeout S] [--memory BYTES]
#                       [--quick] [--growing]
#
# --shard K/N    this job's share of the problems (every N-th, from the K-th)
# --cores LIST   one stream of sequential runs per core, comma-separated
#                (default: the first core this process may use); each stream
#                takes every problem of its share with every sequential tool
# --default-cores LIST  the cores of the stream of deduxit's default, which
#                runs a pool beside its first thread: CPU lists separated by
#                `/', one stream each (default: none, the column left out)
# --timeout S    the time limit of every run (default 60): CPU time for a
#                tool on one thread, wall-clock time for deduxit's default
# --memory B     the memory limit of every run in bytes (default 4 GiB)
# --quick        three problems of each source only: a check that every
#                tool runs
# --growing      the growing sets of the families instead of the libraries
#                (`deduxit-bench run --growing`: a tool's run refused or at
#                the limit skips that shape's larger sizes), each stream
#                taking whole shapes; with --quick the first two sizes of
#                each growing set
#
# It builds the flake's `comparison' package (and `lltp', `qcover', `iltp'
# and `iltp-first-order' for the libraries), runs the streams side by side, joins their rows into
# DIR/runs.csv, and writes DIR/ranking.md (`deduxit-bench ranking') and
# DIR/figures/ (bench/plots.py; with --growing also the time against size).
# A stream's file is resumed when the script runs again on the same DIR.
#
# What keeps it fair (bench/TOOLS.md, "How the comparison is fair"): every
# tool runs every problem of a stream on that stream's core, one after the
# other, so tools are compared on the same core under the same load; the
# limit is CPU time; and a tool's series of growing sizes stops at the first
# size it does not decide (`--stop-series`), the same rule for every tool,
# which makes a long limit fit a night or two.
set -euo pipefail

out=bench/comparison
shard=1/1
cores=
default_cores=
timeout=60
memory=$((4 << 30))
quick=
growing=
while [ $# -gt 0 ]; do
  case $1 in
  --out)
    out=$2
    shift
    ;;
  --shard)
    shard=$2
    shift
    ;;
  --cores)
    cores=$2
    shift
    ;;
  --default-cores)
    default_cores=$2
    shift
    ;;
  --timeout)
    timeout=$2
    shift
    ;;
  --memory)
    memory=$2
    shift
    ;;
  --quick) quick=1 ;;
  --growing) growing=1 ;;
  *)
    echo "unknown option $1" >&2
    exit 2
    ;;
  esac
  shift
done

root=$(cd "$(dirname "$0")/.." && pwd)
mkdir -p "$out"
out=$(cd "$out" && pwd)
build() { nix build --no-link --print-out-paths "$root#$1"; }
tools=$(build comparison)
if [ -z "$growing" ]; then
  lltp=$(build lltp)
  qcover=$(build qcover)
  iltp=$(build iltp)
  iltp_first_order=$(build iltp-first-order)
fi
export PATH="$tools/bin:$PATH"
export DEDUXIT_COMPARISON_TOOLS="$tools/share/deduxit-comparison/tools.json"
# The commit the tools were built from, where the caller knows it.
export DEDUXIT_COMMIT=${DEDUXIT_COMMIT:-${GITHUB_SHA:-}}

sequential=deduxit,maude-ill,maude-cll,click-and-collect,llprover-cll,llprover-ill,lintap,linearone,sympli,lolli,apll-ll,apll-ill
# The tools of ordinary logic, which read TPTP, and the logics: the ILTP
# pass's.
ordinary=deduxit,intuit,intuitr,leancop,nanocop,nanocopi,ileancop
logics=classical,intuitionistic
# Each stream runs three passes: the small sets first, then the
# intuitionistic library, whose Petri nets come last, so that a night that
# ends early leaves Petri nets for the next, then ILTP's problems of
# ordinary logic (none with --growing).
iltp_pass=()
if [ -n "$growing" ]; then
  small=(--growing)
  large=()
  if [ -n "$quick" ]; then
    # Each growing set's first two sizes, from the families' listing.
    small=()
    while read -r family sizes; do
      small+=(--family "$family=$sizes")
    done < <(deduxit-bench families | awk '
      /^[^ ]/ { name = $1 }
      /^  growing \(/ { split(substr($2, 2), s, ","); print name, s[1] "," s[2] }')
  fi
else
  small=(--lltp "$lltp/CLL" --spec "$qcover/stable/benchmarks" --all-families)
  large=(--lltp "$lltp/ILL")
  # Every tool finds a first-order problem's includes above it; $TPTP
  # names the library's root as well, by TPTP's convention.
  iltp_pass=(--tptp "$iltp/Problems" --tptp "$iltp_first_order/Problems"
    --logics "$logics")
  if [ -n "$quick" ]; then
    small=(--lltp "$lltp/CLL/misc" --spec "$qcover/stable/benchmarks/mist" --family mix=4 --family chain=16)
    large=(--lltp "$lltp/ILL/ILLTP-SYJ-01/SYJ101+1.p" --lltp "$lltp/ILL/ILLTP-SYN-01")
    iltp_pass=(--tptp "$iltp/Problems/SYJ/SYJ101+1.p" --tptp "$iltp_first_order/Problems/SYN/SYN036+1.p"
      --logics "$logics")
  fi
fi
# The job's shard of N, which its streams split once more.
k=${shard%/*} n=${shard#*/}
[ -z "$cores" ] && cores=$(taskset -cp $$ | sed -E 's/.*: ([0-9]+).*/\1/')
IFS=, read -ra streams <<<"$cores"
IFS=/ read -ra defaults <<<"$default_cores"

# One stream: the i-th of `count' parts of the job's share with some tools,
# pinned to cores. Shard i·n + k of count·n is every (count·n)-th problem
# from that place: together the parts are the share, whatever the count.
stream() {
  local name=$1 cpus=$2 tools=$3 index=$4 count=$5 ordinary_tools=$6 pass
  for pass in small large iltp; do
    local file="$out/$name-$pass.csv" resume=() sources with=$tools
    [ -s "$file" ] && resume=(--append --resume)
    case $pass in
    small) sources=("${small[@]}") ;;
    large) sources=("${large[@]}") ;;
    iltp)
      sources=("${iltp_pass[@]}")
      with=$ordinary_tools
      ;;
    esac
    [ ${#sources[@]} = 0 ] && continue
    TPTP=${iltp_first_order:-} taskset -c "$cpus" deduxit-bench run --tools "$with" "${sources[@]}" \
      --shard "$((index * n + k))/$((count * n))" \
      --timeout "$timeout" --memory-limit "$memory" --stop-series \
      --output "$file" "${resume[@]}" --work "$out/work-$name" 2>>"$out/$name.log"
  done
}

# The package's thermal throttling so far, as "EVENTS MILLISECONDS"; the
# counters of CPU 0 are the whole package's.
throttling() {
  local dir=/sys/devices/system/cpu/cpu0/thermal_throttle
  if [ -r "$dir/package_throttle_count" ]; then
    echo "$(cat "$dir/package_throttle_count") $(cat "$dir/package_throttle_total_time_ms")"
  else
    echo "0 0"
  fi
}
read -r throttled_before throttled_ms_before < <(throttling)
started=$(date -Iseconds)

pids=()
for i in "${!streams[@]}"; do
  stream "seq-$k-$((i + 1))" "${streams[$i]}" "$sequential" "$i" "${#streams[@]}" "$ordinary" &
  pids+=($!)
done
for i in "${!defaults[@]}"; do
  stream "default-$k-$((i + 1))" "${defaults[$i]}" deduxit-default "$i" "${#defaults[@]}" deduxit-default &
  pids+=($!)
done
status=0
for pid in "${pids[@]}"; do
  wait "$pid" || status=1
done
read -r throttled_after throttled_ms_after < <(throttling)
echo "$started to $(date -Iseconds): cores $cores, default ${default_cores:-none}, limit ${timeout} s;" \
  "the package throttled $((throttled_after - throttled_before)) times for" \
  "$(((throttled_ms_after - throttled_ms_before) / 1000)) s" >>"$out/starts.txt"
{
  head -n 1 "$out/seq-$k-1-small.csv"
  for f in "$out"/seq-*.csv "$out"/default-*.csv; do
    [ -f "$f" ] && tail -n +2 "$f"
  done
} >"$out/runs.csv"
deduxit-bench ranking "$out/runs.csv" >"$out/ranking.md"
python3 -I "$root/bench/plots.py" comparison "$out/runs.csv" "$out/figures"
if [ -n "$growing" ]; then
  python3 -I "$root/bench/plots.py" growth "$out/runs.csv" "$out/figures"
fi
exit "$status"
