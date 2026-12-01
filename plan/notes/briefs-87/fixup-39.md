# fixup-39: grade accepts a "not valid" answer to a valid problem

A fixup, and a soundness defect of `grade` (it marks a wrong answer
correct): **the panel** (argument on what `grade` must establish before
"correct"; counterexamples over answers to valid and invalid problems,
edited and not; integers if a bound is involved), the reviewer at the
end on Opus at `high`. Report in `plan/reports/fixups.md` (a section
"fixup-39").

## The defect

fixup-38's counterexamples member found it, in the base build too
(`plan/reports/fixups.md`, fixup-38's follow-up; its witness
`/tmp/claude-1000/panel-cx-f38/w/grade-aa-propimage.json`): the
embedding outcome of `a |- b` carrying a countermodel of `a ⊢ a` that
the model check refuses for its size grades "correct" as an answer to
`a |- a`. After a refused countermodel, the image's refutation is
checked without being tied to the problem's sequent.

## What to do

Make "correct" for a "not valid" answer require evidence tied to the
problem: the image's sequent must be the problem's translation (checked,
not trusted), or `grade` answers unknown when the countermodel is
refused and nothing else ties the answer to the problem. Look for the
same untied path in `check` (fixup-38 just changed its first-order
side) and in the workspace's and the protocol's grading, and close each.
A test of the witness that fails before (it must not grade correct), and
the neighbouring honest answers unchanged. The manual's `grade` chapter,
the guide and the changelog (Fixed) where the behaviour changes.

## Where you work

Your workspace from fixup-38: `jj new zwuwwqpn` (fixup-38, rebased onto
main, in CI soon). **Your cores: 7-9.** Beside you: 87e2 (the ordinary
session and `ordinary/mod.rs`, moving), 87d3a and 87d3b (the
candidates). "fixup-39: done, head …" at the end.
