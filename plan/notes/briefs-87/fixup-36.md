# fixup-36: a deeply shared term checked with no term limit

A fixup: report in `plan/reports/fixups.md` (a section "fixup-36").
Read `/tmp/linlog-handoff/start-87-common.md` for the net and the
records. The reviewer at the end on Opus at `high`; the panel only if
the fix changes what a check accepts (it should not: it is about time
and memory after a refusal).

## The defect

87c5's integers member found it (`plan/reports/87c5-walks-copies.md`,
"The panel"), equal on `main` before 87c5: `deduxit check
--term-limit none` of a first-order countermodel (or proof) whose term
is shared as a deep DAG takes time and memory doubling per level
**after the work refusal**: at depth 30 it took 29 s. A refusal should
end the work at once; something keeps unfolding the DAG after the work
bound has refused (an error path that writes or walks the term as a
tree, or a size estimate that unfolds it).

## What to do

Find the smallest input that shows it (the member's scratchpad from
87c5's session may still hold its generator: `ls
/tmp/claude-1000/*/*/scratchpad`), find the walk that unfolds the DAG
after the refusal, and make it stop at the refusal or walk the DAG
shared. A test pins it: a deep shared term under `--term-limit none`
and a small work limit answers within a bound of time that does not
grow with the depth (assert on the work or the nodes visited, not on
wall time). The refusal's text and exit status stay as they are.

## Where you work

Your workspace from 87e5: `jj new lozrkyxm` (87e5, stacked on 87d2,
which waits for a CI fix: you will rebase once more when it lands).
**Your cores: 10-12.** Beside you: fixup-34 (ordinary's decision),
fixup-33 (the classical Rocq certificate: leave `ordinary/rocq.rs`
alone) and 87d3a (the linear candidates, the nets' shims). "fixup-36:
done, head …" at the end.
