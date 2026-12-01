# fixup-40: check of an outcome whose countermodel and image disagree

A fixup: report in `plan/reports/fixups.md` (a section "fixup-40").
Read `/tmp/linlog-handoff/start-87-common.md`. It changes what `check`
confirms, so **the panel** (argument on what a confirmed outcome claims;
counterexamples over outcomes with a countermodel and an image, edited
and not), the reviewer at the end on Opus at `high`.

## The defect

fixup-39 found it (`plan/reports/fixups.md`, fixup-39's text and
follow-up): `check` (the command) of an outcome that carries a
countermodel of one sequent, which the model check refuses, and an
image of another sequent confirms the image's refutation; its line names
that, but the outcome as a whole is confirmed though its two pieces of
evidence are about different sequents. `check` has no problem to tie an
outcome to, so it must tie the outcome's pieces to each other.

## What to do

Answer unknown (exit 3) where a countermodel is present and refused, or
translate the countermodel's sequent and compare it with the image's
(as ids, not as text: fixup-39 found that the text comparison of sides
breaks on renamed binders) and confirm only when they agree. Choose by
what `check` already does elsewhere and say why. A test of the
disagreeing outcome that fails before; the honest outcomes unchanged
(compare across many, as fixup-38 did); the manual, the guide and the
changelog where the behaviour changes.

## Where you work

Your workspace from fixup-39: `jj new lkpuszrx` (fixup-39, rebased onto
main, in CI soon). **Your cores: 7-9.** Beside you: 87f1 (messages; if
`check`'s message for this case is in its list, leave the wording to it
and tell me), 87d3a and 87d3b (the candidates). "fixup-40: done, head
…" at the end.
