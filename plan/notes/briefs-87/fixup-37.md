# fixup-37: the ordinary Rocq writers in a directory, then not-valid certificates proved by evaluation

A fixup in two parts: report in `plan/reports/fixups.md` (a section
"fixup-37"). Read `/tmp/linlog-handoff/start-87-common.md`. **The panel**
for part 2 (certificates); the reviewer at the end on Opus at `high`.

## Part 1: 87e5's held move (moves only)

87e5 moved ordinary logic's countermodels into a directory but held back
the Rocq writers until fixup-33 left them: move `ordinary/rocq.rs` to
`ordinary/rocq/mod.rs` and `ordinary/rocq_models.rs` to
`ordinary/rocq/models.rs` (and `export/rocq/mod.rs`'s path to them), one
commit, nothing public moved, the certificates' snapshots byte for byte.
87e5's report (`plan/reports/87e5-countermodels-and-refutation-checks.md`,
"Left") names it.

## Part 2: the defect

fixup-33's counterexamples member found it (`plan/reports/fixups.md`,
fixup-33's follow-ups): two propositional not-valid certificates over
`Prop` that the base writes alike (classical by the SAT method, and
minimal under `--linear`; 607 bytes and less) ran Rocq's `tauto` past
8 GB after the `specialize` and were killed after 35 and 52 minutes; a
third compiled after 17 minutes. The statements are true. Prove them by
evaluation instead (`cbv` with the assignment, or a reflected evaluation),
so they compile quickly; keep the statements word for word. The inputs
are in that member's scratch (`/tmp/claude-1000/panel-cx-f33/work/
slow1112.seq`, `slow1600.seq`). The `rocq`, `check-certificate` and
`export` nix checks under the machine lock, the snapshots reblessed in a
commit of their own that says why, the compile time of the two before
and after in the report, the manual's Rocq chapter and the changelog
where a certificate's text changes.

## Where you work

Your workspace from fixup-33: `jj new lozrkyxm` (87d2 and 87e5, which
wait for 87d2's sandbox Clippy fix below them; your move needs 87e5's
countermodel directory, and the stack rebases itself when the fix lands;
fixup-33, in CI on its own, touches only the command).
**Your cores: 7-9.** Beside you: fixup-34 (ordinary's decision),
fixup-36 (the JSON reader's keys) and 87d3a (87d2's sandbox Clippy fix,
then the linear candidates). "fixup-37: done, head …" at the end.
