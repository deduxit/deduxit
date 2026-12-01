# fixup-38: check of a hand-edited not_valid outcome of a first-order sequent

A fixup: report in `plan/reports/fixups.md` (a section "fixup-38").
Read `/tmp/linlog-handoff/start-87-common.md`. It changes what a check
accepts, so **the panel** (argument on what `check` claims; the
counterexamples member over outcomes of first-order sequents, edited and
not), and the reviewer at the end on Opus at `high`.

## The defect

fixup-33's argument member found it (`plan/reports/fixups.md`, fixup-33's
follow-ups): deduxit writes an ordinary first-order sequent whose
embedding image is unprovable as **unknown**, since the translation may
lose proofs at first order (`ordinary::incomplete`). But `check` of a
hand-edited outcome that says `not_valid` for such a sequent confirms it
(exit 0) by the image's linear refutation: a true lemma about the image,
not about the sequent. `serialize/ordinary.rs` takes "not valid" over an
unprovable image at any order. No wrong answer was found, but `check`
then says more than it knows.

## What to do

Make `check` answer as `prove` does: for a first-order sequent, a
`not_valid` resting only on the image's refutation is not confirmed
(refuse it with a plain message, or answer unknown, exit 3: choose by
what `check` already does for a claim it cannot confirm, and say why).
A `not_valid` resting on a checked first-order countermodel (a finite
structure or a Kripke model) stays confirmed. A test of the hand-edited
case that fails before; the manual's `check` chapter, the guide and the
changelog where the behaviour changes.

## Where you work

Your workspace from fixup-37: `jj new wqwmqpsr` (fixup-37, rebased onto
main, in CI soon). **Your cores: 7-9.** Beside you: 87e2 (the ordinary
session and `ordinary/mod.rs`, moving: if `serialize/ordinary` or the
check's file is in its moves, rebase after it or ask me), 87d3a and
87d3b (the candidates). "fixup-38: done, head …" at the end.
