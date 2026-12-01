# fixup-35: the TPTP reader refuses four ILTP problems

A fixup, not a step: report in `plan/reports/fixups.md` (a section
"fixup-35"), one row in the step log is mine. Read
`/tmp/linlog-handoff/start-87-common.md` for the net, the records and
the rules of the workspace; the panel is not needed unless the fix
touches how a formula is built rather than how it is read.

## The defect

87c9's baseline found that `deduxit prove --input-format tptp` refuses
four of ILTP's first-order problems: `GEJ056+1`, `GEJ056+2`, `GEJ057+1`
and `GEJ057+2` (`nix build .#iltp-first-order -o
bench/iltp-first-order`, then `bench/iltp-first-order/Problems/GEJ/`),
with "expected a bound variable or a constant" at character 80 of a long
line. Find which TPTP construct the reader does not take (the TPTP
syntax at the version the reader follows; read the grammar, not memory),
and read it, with a test of the smallest formula that fails today.
Check that the four problems now parse and that no other ILTP problem's
reading changes (the reader's tests, and a run of the reader over all
2 670 problems before and after, comparing what each parses to or its
error). If the construct is one deduxit cannot express, the error names
it plainly instead, and the report says so.

## Where you work

Your workspace from 87c4: `jj new tuxxnwsr` (87c4, in CI now). **Your
cores: 10-12.** Beside you: 87c5 (`core/src/ordinary/` walks and
copies), 87c6 (`core/src/linear/` proofs) and 87c9b (`cli/`). Keep to
the TPTP reader and its tests; if the reader shares code 87c5 is
rewriting, change the least you can and say so. The reviewer at the
end on Opus at `high`. "fixup-35: done, head …" at the end.
