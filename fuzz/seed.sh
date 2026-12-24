#!/usr/bin/env bash
# deduxit © Fabian Lukas Grubmüller 2026
# Licensed under the EUPL

# Seeds the fuzz targets' corpora under fuzz/corpus/TARGET with inputs a
# reader accepts, so that the fuzzers start from the inside of each
# format: the sequents of bench/problems, their JSON forms, proofs and
# sessions the command writes, and the problem files of the LLTP, ILTP and
# qcover libraries where they are built (nix build .#lltp -o bench/lltp,
# .#iltp, .#qcover). Run from the repository with the command built:
#
#   cargo build --package deduxit-cli && fuzz/seed.sh
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."
deduxit=${DEDUXIT:-target/debug/deduxit}
corpus=fuzz/corpus
for t in sequent_text ordinary_text tptp lltp spec json_sequent json_proof json_structure json_session json_disproof \
  session_steps proof_views ordinary_decide rule_file json_derivation modal_text json_modal modal_decide \
  lambda_text lambda_inhabit; do
  mkdir -p "$corpus/$t"
done
seed() { # TARGET NAME: standard input into the corpus
  cat >"$corpus/$1/$2"
}

i=0
# The lists the commutative parser reads: the Lambek calculus's
# divisions and the TPTP problem beside them read otherwise.
grep -hv '^#' bench/problems/slow-tests.txt bench/problems/cyclic.txt | cut -d';' -f5 |
  sed 's/^ //' | while read -r s; do
    [ -n "$s" ] || continue
    i=$((i + 1))
    printf '%s' "$s" | seed sequent_text "problem-$i"
    "$deduxit" seq json linear "$s" | seed json_sequent "problem-$i"
    # The first byte of a proof seed is the mode: 0 is classical.
    if out=$(timeout 5 "$deduxit" prove linear --format json --timeout 2 "$s"); then
      {
        printf '\0'
        printf '%s' "$out"
      } | seed json_proof "problem-$i"
    elif [ $? -eq 1 ]; then
      # An unprovable outcome reads as its disproof.
      printf '%s' "$out" | seed json_disproof "problem-$i"
    fi
  done
for s in "A |- A" "A * B |- B * A" "!A |- A * !A" "A & B |- A + B" "|- 1" "0 |-" \
  "A, A -o B |- B" "?A, !~A |-" "|- T, 0"; do
  i=$((i + 1))
  printf '%s' "$s" | seed sequent_text "small-$i"
  "$deduxit" seq json linear "$s" | seed json_sequent "small-$i"
  if out=$("$deduxit" prove linear --format json "$s"); then
    {
      printf '\0'
      printf '%s' "$out"
    } | seed json_proof "small-$i"
  fi
  if out=$("$deduxit" prove linear --mode intuitionistic --format json "$s"); then
    {
      printf '\1'
      printf '%s' "$out"
    } | seed json_proof "small-i-$i"
  fi
  # A session: the mode's byte, the sequent, then steps of three bytes
  # (apply the first rule on formula 0 of goal 0, then close goal 0).
  {
    printf '\0%s\n' "$s"
    printf '\0\0\0\3\0\0'
  } | seed session_steps "small-$i"
  dir=$(mktemp -d)
  printf 'save %s/open.json\nclose\nsave %s/closed.json\n' "$dir" "$dir" |
    "$deduxit" interact linear "$s" >/dev/null 2>&1 || true
  for f in open closed; do
    [ -e "$dir/$f.json" ] && seed json_session "small-$i-$f" <"$dir/$f.json"
  done
  rm -rf "$dir"
done
# A disproof of each kind the counts give: unbalanced, one-sided (an atom
# whose literals below an exponential all have one sign), the equation.
for s in "A |- A * A" "|- ?A, A" "|- A * ~A"; do
  i=$((i + 1))
  { "$deduxit" prove linear --format json "$s" || true; } | seed json_disproof "refuted-$i"
done
s=$("$deduxit" seq json linear "A, A -o B |- B")
printf '{"sequent":%s,"mix":false,"links":[[0,2],[3,4]]}' "$s" | seed json_structure net-1
printf '{"sequent":%s,"mix":true,"links":[[0,2]]}' "$s" | seed json_structure net-2
s=$("$deduxit" seq json linear "A * B |- B * A")
printf '{"sequent":%s,"mix":false,"links":[]}' "$s" | seed json_structure net-3

for s in 'a \/ ~a' 'a -> b, a |- b' '~~a |- a' '(a /\ b) -> (b /\ a)' \
  'a <-> a' '|- ((a -> b) -> a) -> a' 'a, b |- a /\ b' 'T' 'F |-'; do
  i=$((i + 1))
  printf '%s' "$s" | seed ordinary_text "small-$i"
  # The first byte picks the logic and the translation.
  for b in 0 1 2 3 4; do
    {
      printf '%b' "\\00$b"
      printf '%s' "$s"
    } | seed ordinary_decide "small-$i-$b"
  done
done
# Modal sequents: the text, for modal_decide the first byte the system
# (an index of System::ALL: 0 is K, 8 S4, 14 S5), and for json_modal the
# outcomes the command writes in K and S4, valid and not.
for s in '[]p -> [][]p' '[](p -> q) -> []p -> []q' '<>p |- []<>p' '[]p, <>q |- <>(p /\ q)' \
  '|- []p \/ ~[]p' '[]([]p -> p) -> []p' '<>[]p <-> []<>p'; do
  i=$((i + 1))
  printf '%s' "$s" | seed modal_text "small-$i"
  for b in 0 1 2 5 6 8 9 12 14; do
    {
      printf '%b' "\\$(printf '%03o' "$b")"
      printf '%s' "$s"
    } | seed modal_decide "small-$i-$b"
  done
  for system in K S4; do
    { "$deduxit" prove modal --system "$system" --format json "$s" || true; } |
      seed json_modal "small-$i-$system"
  done
done
# Lambda-terms: a text in each calculus (the first byte its index in
# Calculus::ALL: 0 linear, 1 affine, 2 simple), the documents `term
# check` writes, and types for lambda_inhabit (the first byte the depth in
# its low three bits, the terms listed above them).
for t in '\x:a. x' '\f:a -> b. \x:a. f x' 'x : a, f : a -o b |- f x' \
  '\p:a * b. let p be x * y in y * x' '\x:a & b. <snd(x), fst(x)>' '\x:!a. promote x for y in derelict(y)'; do
  i=$((i + 1))
  for b in 0 1 2; do
    {
      printf '%b' "\\00$b"
      printf '%s' "$t"
    } | seed lambda_text "small-$i-$b"
  done
  {
    printf '%b' '\002'
    "$deduxit" term check --format json --calculus linear "$t" || true
  } |
    seed lambda_text "json-$i"
done
for t in 'a -> a -> a' '(a -> a) -> a -> a' 'a /\ b -> b /\ a' '(a -> b) -> (b -> c) -> a -> c' \
  'a, a |- a' '(a <-> b) -> b -> a' '((a -> b) -> a) -> a' 'a \/ b -> b \/ a'; do
  i=$((i + 1))
  {
    printf '%b' '\103'
    printf '%s' "$t"
  } | seed lambda_inhabit "small-$i"
done
# The lambda-terms the wire level's test keeps (level 23, a byte for the
# calculus before each), the manual's and the guide's terms and types,
# and the judgements, types shown, that `term inhabit` and `term
# enumerate` print for those types, which read back as terms. A manual's
# term goes with each calculus whose syntax has it, its bytes before a
# colon; `x * x` is the manual's term that does not check.
grep -E '^[a-z-]+: ' core/tests/wire/level-23.txt | while read -r name json; do
  {
    printf '%b' '\002'
    printf '%s' "$json"
  } | seed lambda_text "${name%:}"
done
for entry in '2:\f:a -> b. \x:a. f x' '01:\x:a. x * x' '012:\x:a. \y:b. x'; do
  i=$((i + 1))
  bytes=${entry%%:*}
  t=${entry#*:}
  for b in $(echo "$bytes" | fold -w 1); do
    {
      printf '%b' "\\00$b"
      printf '%s' "$t"
    } | seed lambda_text "manual-$i-$b"
  done
done
for t in 'a /\ b -> b /\ a' '((a -> b) -> a) -> a' '(a -> a -> b) -> a -> a -> b' \
  '(a -> a) -> a -> a' 'a -> a -> a'; do
  i=$((i + 1))
  {
    printf '%b' '\103'
    printf '%s' "$t"
  } | seed lambda_inhabit "manual-$i"
  # The judgement is the second line of an `inhabited` answer only.
  { "$deduxit" term inhabit "$t" || true; } |
    awk 'NR == 1 && !/^inhabited/ { exit } NR == 2' | while read -r line; do
      {
        printf '%b' '\002'
        printf '%s' "$line"
      } | seed lambda_text "inhabitant-$i"
    done
  { "$deduxit" term enumerate --depth 3 --max-terms 4 "$t" || true; } | tail -n +2 | {
    k=0
    while read -r line; do
      k=$((k + 1))
      {
        printf '%b' '\002'
        printf '%s' "$line"
      } | seed lambda_text "listed-$i-$k"
    done
  }
done
# The modal documents the wire level's test keeps: a sequent and an
# outcome of each verdict.
grep -E '^[a-z-]+: ' core/tests/wire/level-20.txt | while read -r name json; do
  printf '%s' "$json" | seed json_modal "${name%:}"
done
# The built-in rule files, and the derivations and rule file the wire
# level's test keeps.
for f in core/src/rules/calculi/*.json; do
  name=$(basename "$f")
  seed rule_file "$name" <"$f"
done
grep '^calculus-' core/tests/wire/level-15.txt | cut -d' ' -f2- | seed rule_file level-15
grep '^derivation-' core/tests/wire/level-15.txt | while read -r name json; do
  printf '%s' "$json" | seed json_derivation "${name%:}"
done
# A proof's views read the proof files the checker's target starts from.
cp "$corpus"/json_proof/* "$corpus"/proof_views/

# Problem files up to 16 KiB, the longest input the runs take.
files() { # TARGET DIR PATTERN COUNT
  [ -d "$2" ] || return 0
  # head closes the pipe early, which ends sort with SIGPIPE.
  local -
  set +o pipefail
  find -L "$2" -name "$3" -size -16k | sort | head -n "$4" |
    while read -r f; do
      seed "$1" "$(echo "$f" | tr / _)" <"$f"
    done
}
files lltp bench/lltp '*.p' 400
files tptp bench/iltp '*.p' 300
files spec bench/qcover '*.spec' 200
for t in "$corpus"/*; do echo "$(basename "$t"): $(find "$t" -type f | wc -l)"; done
