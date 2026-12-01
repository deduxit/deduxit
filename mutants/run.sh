#!/usr/bin/env bash
# deduxit © Fabian Lukas Grubmüller 2026
# Licensed under the EUPL

# Mutation testing of the code soundness rests on: the checker, the
# readers of untrusted input, the search's front door, the Horn engine's
# refutations and the ordinary layer's checker. A mutant that no test
# notices is a behaviour no test pins.
#
#   mutants/run.sh                     # every batch not done yet, detached
#   mutants/run.sh check mist          # only these batches
#   mutants/run.sh --label round-1     # a later run, beside the baseline
#   mutants/run.sh --compare round-1   # its survivors against the baseline
#
# Each batch is one group of files, tested in two passes: first against
# the tests that exercise it (a nextest filterset), then the mutants that
# survive that once more against the whole workspace suite (cargo-mutants'
# --iterate skips what the first pass caught). What survives both is the
# batch's list, copied to mutants/LABEL/BATCH.txt (LABEL `baseline' by
# default), which a later run under another label compares with. A batch
# whose list exists is done and skipped, so a run that was stopped loses
# at most the batch in flight; cargo-mutants' output stays under
# target/mutation/LABEL/BATCH/ (target/mutants/ is where the cargo
# profile of that name builds).
#
# It runs as the user unit `deduxit-mutants' on cores 6 to 11, three
# mutants at a time, with 24 GiB and no swap for all of it:
# `journalctl --user -fu deduxit-mutants' follows it, `systemctl --user
# stop deduxit-mutants' stops it.
set -euo pipefail
self=$(realpath "$0")
cd "$(dirname "$self")/.."
cores=6-11
jobs=3

# name | files (space-separated globs) | the tests that exercise them
batches=(
  "check|core/src/linear/proofs/check/*.rs core/src/linear/proofs/mod.rs|test(/^linear::proofs::/) | binary_id(deduxit::serialize) | binary_id(deduxit-cli::cli)"
  "parse|core/src/linear/parse/mod.rs|binary_id(deduxit::parse) | binary_id(deduxit::depth) | test(/^linear::(parse|sequents|fragment)::/)"
  "serialize|core/src/serialize/*.rs|binary_id(deduxit::serialize) | binary_id(deduxit::depth)"
  "lltp|core/src/linear/lltp.rs core/src/tptp.rs|test(/^linear::lltp::/) | package(deduxit-bench)"
  "mist|core/src/linear/mist.rs|test(/^linear::(mist|search::horn)::/) | package(deduxit-bench)"
  "ordinary-parse|core/src/ordinary/parse.rs|test(/^ordinary::/) | binary_id(deduxit::depth) | binary_id(deduxit-cli::cli)"
  "ordinary-derivation|core/src/ordinary/derivation.rs|test(/^ordinary::/) | binary_id(deduxit::depth) | binary_id(deduxit-cli::cli) | binary_id(deduxit-cli::readme)"
  "search|core/src/linear/search/mod.rs core/src/linear/search/outcome.rs core/src/linear/search/options.rs core/src/linear/search/engine.rs core/src/linear/search/dispatch.rs core/src/linear/search/interface.rs|test(/^linear::search::/) | binary_id(deduxit::serialize) | binary_id(deduxit-cli::cli)"
  "horn-mod|core/src/linear/search/horn/mod.rs|test(/^linear::(search::(horn|reference)|mist)::/)"
  "horn-equation|core/src/linear/search/horn/equation.rs|test(/^linear::(search::(horn|reference)|mist)::/)"
  "horn-cover|core/src/linear/search/horn/cover.rs|test(/^linear::(search::(horn|reference)|mist)::/)"
  "horn-reach|core/src/linear/search/horn/reach.rs|test(/^linear::(search::(horn|reference)|mist)::/)"
)

if [ "${1:-}" = --compare ]; then
  label=${2:?usage: mutants/run.sh --compare LABEL}
  for list in mutants/"$label"/*.txt; do
    name=$(basename "$list" .txt)
    before=mutants/baseline/$name.txt
    echo "$name: $(wc -l <"$before") surviving before, $(wc -l <"$list") now"
    comm -13 "$before" "$list" | sed 's/^/  new: /'
  done
  exit
fi

if [ "${1:-}" != --inside ]; then
  systemctl --user reset-failed deduxit-mutants.service 2>/dev/null || true
  systemd-run --user --unit=deduxit-mutants --same-dir --collect \
    -p MemoryMax=24G -p MemorySwapMax=0 -p OOMPolicy=continue -p LimitCORE=0 \
    --setenv=PATH="$PATH" "$self" --inside "$@"
  echo "follow it with: journalctl --user -fu deduxit-mutants"
  exit
fi
shift
label=baseline
if [ "${1:-}" = --label ]; then
  label=${2:?--label needs a name}
  shift 2
fi

wanted=("$@")
mkdir -p "mutants/$label" "target/mutation/$label"
for batch in "${batches[@]}"; do
  IFS='|' read -r name files filter <<<"$batch"
  if [ ${#wanted[@]} -gt 0 ] && [[ " ${wanted[*]} " != *" $name "* ]]; then
    continue
  fi
  list=mutants/$label/$name.txt
  if [ -e "$list" ]; then
    echo "$name: done, $(wc -l <"$list") surviving"
    continue
  fi
  args=(--package deduxit --test-workspace true --no-shuffle --colors never
    --jobs "$jobs" --jobserver-tasks 6 --output "target/mutation/$label/$name")
  for f in $files; do args+=(--file "$f"); done
  start=$SECONDS
  # cargo-mutants exits 2 when a mutant survives, 3 on a timeout: both
  # are results, not failures of the run.
  echo "$name: against its tests"
  NEXTEST_TEST_THREADS=2 taskset -c "$cores" \
    cargo mutants "${args[@]}" -- -E "$filter" || [ $? -le 3 ]
  echo "$name: the survivors against the whole suite"
  NEXTEST_TEST_THREADS=2 taskset -c "$cores" \
    cargo mutants "${args[@]}" --iterate || [ $? -le 3 ]
  out=target/mutation/$label/$name/mutants.out
  cat "$out/missed.txt" "$out/timeout.txt" 2>/dev/null | sort >"$list.tmp"
  mv "$list.tmp" "$list"
  echo "$name: $(wc -l <"$list") surviving, $((SECONDS - start)) s"
done
