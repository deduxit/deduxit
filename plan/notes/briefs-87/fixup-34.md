# fixup-34: the library's default gives the model search a turn under a clock

A fixup that changes how a search is ordered: **the panel** on the
change of `decide_within`, the reviewer at the end on Opus at `high`.
Report in `plan/reports/fixups.md` (a section "fixup-34"). Read
`/tmp/linlog-handoff/start-87-common.md` for the net and the records.

## The defect

87c9b found it (`plan/reports/87c9b-command.md`, "F-7b-05 held"): the
library's default for first-order ordinary sequents,
`ordinary::decide_within`, runs the model search only after the
embedding ends unknown **without being stopped**. Under a time limit
the embedding nearly always runs to the stop, so the model search never
runs: on ILTP's first-order problems at 2 s, the 474 rows the command's
own order refutes by the model search (207 classical, 267
intuitionistic) would turn unknown. The command keeps its own order for
that reason (`cli/src/decide.rs` and `ordinary::natively`:
`first_order_share`, `by_connection`, `Race`, `races_the_embedding`,
`model_first`).

## What to do

1. Change `decide_within` so the model search gets a turn under any
   stop, for example a work budget for the embedding before the model
   search, or the model search first within a work budget, as the
   connection prover has `CONNECTION_WORK`. Choose by measurement, keep
   the library deterministic (no clock: the library reads none), and say
   in its docs what order it uses and why.
2. Then make the command take the library's default for first-order
   sequents, in place of its own branch, as F-7b-05 asked. 87c9b's
   parked change `psvsuuvz` shows one way to do that half.
3. Measure with 87c9's baseline: `bench/command-first-order.py BIN
   bench/iltp-first-order/Problems AFTER.csv 13,14,15` (a release build
   of your head, nothing built beside it; `nix build .#iltp-first-order
   -o bench/iltp-first-order` first) against
   `bench/defaults/command-first-order-before.csv`. A decided verdict
   that flips is a bug and stops the fixup (tell me). The model search's
   474 refutations must come back; report what is gained and lost by
   method and logic.
4. The manual's Kripke example (`prove --logic intuitionistic --format
   latex '~(forall x. p(x)) |- exists x. ~p(x)'`) keeps its two-world
   countermodel. The behaviour lock, the manual and the guide change
   only where an answer changes, in the same commit as the output.

## Where you work

Your workspace from 87c5: `jj new yqumnktz` (87c5, in CI now). **Your
cores: 13-15.** Beside you: 87e4 (`linear/search/focus/`), 87e6 (the
nets, the MELL drawing) and 87d1 (the checker's per-leaf state, the SVG
strings, lltp, mist). "fixup-34: done, head …" at the end.
