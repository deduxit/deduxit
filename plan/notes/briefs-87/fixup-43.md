# fixup-43: not-valid certificates over Prop in time linear in their size

A fixup that changes certificates: **the panel** (argument on the
statements' identity and the proof's soundness; counterexamples
compiling certificates; integers on the size estimate), the reviewer at
the end on Opus at `high`. Report in `plan/reports/fixups.md` (a section
"fixup-43").

## The defect

fixup-37's follow-up (`plan/reports/fixups.md`, fixup-37, "Compile time"):
the not-valid certificates over `Prop`, now proved by evaluation, still
take Rocq superlinear time on long or deep formulas (an implication
3 000 deep: over 120 s; 3 000 atoms on the right: about 18 s), partly
because Rocq retypes each suffix's type. fixup-37 measured that naming
the pieces helps (`refine ((fun y => _) (v _))` with the used names
cleared: the 1 000-deep implication from 4.94 s to 0.68 s) and proposed
naming each suffix by a local definition so each type is checked once.

## What to do

Make the proof's size and Rocq's time linear in the formula's size,
keeping every statement word for word (`falsified` in
`core/src/ordinary/rocq/mod.rs`, fixup-37's `evaluated`). Measure the
shapes fixup-37 listed (deep implications, long conjunctions and
disjunctions on either side, at n = 250, 1 000 and 3 000) and its three
slow certificates, before and after, under the machine lock on your
cores. Keep `falsified_bytes` an upper bound of the text, with its test.
The `rocq`, `check-certificate` and `export` nix checks, the snapshots
reblessed in a commit of their own, the manual's Rocq chapter where it
states a time, the changelog. Opus 5.5 at `high`.

## Where you work

Your deduxit workspace: `jj new vokownmk` (87r5's report and the lock
move, stacked on fixup-41, in CI soon). **Your cores: 13-15.** Beside
you: 87d3b (other suites' candidates), fixup-42 (`ordinary/formulas.rs`)
and 87d3c (the race's set-up, the classical refuter). "fixup-43: done,
head …" at the end.
