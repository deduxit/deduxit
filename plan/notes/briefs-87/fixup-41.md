# fixup-41: check's untied pieces, the logic relabelled and the valid side

A fixup about what `check` confirms: **the panel** (argument on what a
confirmed outcome claims; counterexamples over hand-edited outcomes of
every logic), the reviewer at the end on Opus at `high`. Report in
`plan/reports/fixups.md` (a section "fixup-41").

## The defects (both on `main` before fixup-40 too)

fixup-40's follow-ups (`plan/reports/fixups.md`, fixup-40):
1. **An image of one logic claimed in another**: `false |- a` decided
   *not valid* in minimal logic (cbn), relabelled intuitionistic, is
   confirmed by `check`, though `false |- a` is valid intuitionistically.
   That confirms a false claim. The outcome holds no ordinary sequent to
   translate again.
2. **The valid side**: `check_derivation` checks the derivation and then
   the image's proof in its own mode, and nothing ties the two sequents.

## What to do

`check` must never confirm a claim it has not tied to its sequent:
where it cannot tie, it answers unknown (exit 3). For 1, first look
for a tie within today's wire form: whether the image tells which
translation made it (the translations of minimal and intuitionistic
logic differ, for instance in how `⊥` is read), or whether the outcome
names enough of its sequent. Use it if it is sound. Otherwise answer
unknown for the cases the image cannot settle, even if some honest
outcomes become unknown. Count them over honest outcomes in the
report, and name the part 2 change that would restore them: the
ordinary sequent in the outcome. For 2, tie the derivation's sequent to
the image's (as ids, through the translation), or answer unknown.
Tests of both witnesses that fail before; the manual, the guide and the
changelog where the behaviour changes.

## Where you work

Your workspace from fixup-40: `jj new kmnukzoz` (fixup-40, rebased onto
main, in CI soon). **Your cores: 7-9.** Beside you: 87f1 (messages,
nearly done), 87d3a and 87d3b. "fixup-41: done, head …" at the end.
