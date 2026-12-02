# Check a proof or a refutation

`deduxit check` verifies a proof file with the proof checker alone,
without searching. The proof file is what `prove linear --format json` writes.
`check` reads it from its argument, from `--file`, or from standard
input:

```console
$ deduxit prove linear --format json "A |- A" > identity.json
$ deduxit check -q --file identity.json
valid proof of ⊢ ~A, A (classical)
$ deduxit prove linear --format json "A |- A" | deduxit check --format json
{"version":1,"verdict":"valid","mode":"classical"}
```

The file states its mode, and `check` checks in that mode. A `--mode`
that names another mode is an error.

`check` reads what `prove ordinary --logic` writes too, and a derivation of LK
or LJ: it checks the derivation by the rules of its calculus, and the
translated sequent's proof or refutation where the embedding found one.
Its JSON then names the `logic` in place of the `mode`. A file that holds
nothing to check (a clausal proof's counts, a "not valid" of LJT or the
SAT solver, an unknown) gets exit status 3 ([Ordinary
logic](ordinary-logic.md#json-output)). So does a "not valid" of a
first-order sequent that rests on the translated sequent's refutation:
the translation may lose a first-order proof, so that refutation
leaves the sequent open, as `prove` says. The translated sequent's
refutation confirms a "not valid" only as the refutation of the whole
translated sequent, in the translation's mode, beside no evidence of
another sequent: a countermodel that is right, or too large to check,
must be of the sequent the translation comes from. Otherwise the answer
is exit status 3, since two pieces of evidence about two sequents
confirm neither. A wrong countermodel is invalid (exit status 1). The
same holds for a valid outcome: a derivation is confirmed beside the
translated sequent's proof only where the proof is of the derivation's
sequent, translated as the file says. Evidence counts only where it
shows the claim in the outcome's own logic: a derivation in that logic
or a weaker one (minimal, then intuitionistic, then classical), a truth
table only in classical logic, and an image only where it is that
logic's or the claim follows from it anyway. Minimal logic writes `⊥` as
the atom `false` and intuitionistic logic as `0`, so a refutation of a
minimal image that holds `⊥` confirms no intuitionistic claim, and a
proof of an intuitionistic image that holds `⊥` no minimal one.

A derivation in a calculus you give as a rule file is checked by
`check` as well ([Check a derivation in your own rules](rules.md)).

## Exit status and limits

`check` exits with 0 for a valid proof, 1 for an invalid one, and 3 when
a limit stopped the check before a verdict. A crafted proof file can
make the check slow, so it has the time limit of `prove`, two seconds by
default (`--timeout none` lifts it), counted from the start of the
command, and `--work-limit N` bounds its work. In JSON, an invalid or
unknown verdict carries the library's error object.

## Check a refutation

The outcome of an unprovable sequent holds its refutation, the reason
the verdict line gives. `check` verifies it without the search, in the
mode the file states, since a refutation is a claim about that mode
alone. Each kind of refutation has a check: an unbalanced atom, a count
with copies of one sign, the count equation, a Horn program's state
equation, a classical assignment, a saturated set and the basis of a
backward search over a Horn program's markings. The exit status is
0 for a refutation that holds and 1 for one that does not. "The search
was exhaustive" rests on the search alone and has no check, so it exits
with 3, as does a check stopped by the time limit:

```console
$ deduxit prove linear --mode intuitionistic --format json "a, a -o b, !(b -o b * c), !(b -o d) |- b * d" | deduxit check
valid refutation of a, a ⊸ b, !(b ⊸ (b ⊗ c)), !(b ⊸ d) ⊢ b ⊗ d (intuitionistic): the state equation of the Petri net has no solution, so no firing of its clauses yields the goal's atoms: weighting each a by 2, b by 1, d by 1 and the clauses used once by weights of their own, no clause that can fire raises the weighted count of the atoms, and the goal asks it raised
$ deduxit prove linear --mode affine --format json "!(a * a -o b * b * b), a, a, a |- b * b * b * b" | deduxit check
valid refutation of !((~a ⅋ ~a) ⅋ ((b ⊗ b) ⊗ b)), a, a, a ⊢ ((b ⊗ b) ⊗ b) ⊗ b (classical affine): read as a Petri net, the goal's target cannot be covered: a backward search from it saturated, and none of the 3 markings it kept is at most the initial marking
$ deduxit prove linear --format json "A & B |- A * B" | deduxit check; echo "exit $?"
unknown: the refutation of A & B ⊢ A ⊗ B (classical) is not checked: a refutation of kind `exhausted` rests on the search and has no check
exit 3
```

With `--format rocq`, a refutation that holds is written as its Rocq
certificate, as `prove` writes it ([Check a certificate in
Rocq](rocq.md)).

## Draw the checked proof

`check` draws a valid proof in any format `prove` writes, and `--net`
draws its proof net ([Draw a proof net](proof-nets.md)). `--no-verdict`
leaves the verdict line out, and `--abbreviate N` shortens long
sequents in the verdict line and the error report to N characters
(`none` for the whole text).
