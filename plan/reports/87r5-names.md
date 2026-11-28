# Step 87r5: the Rocq library's names, one per notion (report)

Run on 2026-11-28 by one session on Opus 5.5 at `high`, from
`plan/87-refactor.md` (87r5, the Rocq library beside part 2), F-9-17
and section 10 of `plan/notes/audit/api-proposal.md`, and the planning
session's briefs `start-87-common.md` and `start-87r5.md`, on cores 13
to 15. The library's side in the workspace `../rocq-deduxit-wt-87r5`
from `main@origin`; deduxit's side (this report) in
`../deduxit-wt-fixup-30-3e23c4` from `vtrqtsqn` (87f2). The panel's
argument member and the reviewer on Opus at `high`.

## What landed

In rocq-deduxit, two commits: `tptkzoxt`, one name and shape per notion,
and `tszwkxwl`, what the reviewer found still in two names or shapes.

- **A Boolean equality test `X_eqb` has `X_eqb_spec : reflect (a = b)
  (X_eqb a b)`**, as `Linear.Formulas.formula_eqb_spec` had. The modal
  checker's one-way `formula_eqb_eq` and `item_eqb_eq` are now
  `reflect` lemmas `formula_eqb_spec` and `item_eqb_spec`, and the
  first-order countermodel checker's iff `nats_eqb_eq` is
  `nats_eqb_spec`. Every `eqb` of the library has its `_spec` now.
- **A membership test `m` has `m_iff : m v l = true <-> In v l`**:
  `Base.Lists.mem_In` is `mem_iff`; the modal checker's one-way `mem_in`
  is `mem_iff`; `FirstOrderCheck`'s two one-way lemmas `holds_in` and
  `in_holds` are one, `holds_iff`.
- **Membership of a number is `Base.Lists.mem` everywhere**
  (`tszwkxwl`): `KripkeCheck.mem`, `FirstOrderCheck.kmem` and
  `Countermodel.among` were aliases of it, each with a lemma of its own
  (`mem_In`, `kmem_In`, `among_in`); the checkers call `Lists.mem` and
  their proofs `Lists.mem_iff`. That is F-9-07's "one `mem` with one
  lemma", which F-9-17's verdict counts as the membership half.
- **`TermsCheck.term_eqb_iff`** is folded into `term_eqb_spec`'s proof
  (`tszwkxwl`), so term equality has one lemma.
- **`Countermodel.reflect_iff` is `iff_of_eqb`** (`tszwkxwl`): it hid
  the standard library's `Bool.reflect_iff`, a different statement, from
  every file that imports the module.
- **An instance of a `Deduxit.Base` lemma keeps the base's name**:
  `FirstOrderClassical.existsb_false_in` is `existsb_false`, as
  `FirstOrderKripke`'s instance already was.
- **LK's cut is `kcut_r`**, `lj`'s `cut_r` with a `k`, as every other
  rule of `lk` is `lj`'s name with a `k` (departs from the plan, below).
- The changelog's `[Unreleased]` lists every renaming in a table, old
  name and new, and says that no certificate uses any of them;
  `rocq.md` has the scheme as a bullet of its own.

In deduxit, nothing changes but this report: no certificate, test, rule
or page names any of the renamed lemmas (`grep` over `core`, `cli`,
`docs`, `skills`, `.claude` and README), so the exporter writes what it
wrote, and the certificates' interface (README's section and
`tests/Interface/`, which 87r1 made) is unchanged.

## Departures

- **LJ's cut keeps `cut_r`** (departs from the plan, which proposed `cut`
  or a side's suffix): `cut` is the field of `Intuitionistic.Calculus.rules`
  that certificates write (`{| Calculus.explosion := …; Calculus.cut :=
  … |}`), and a constructor of the same module cannot share it. `cut_r`
  is also the linear calculus's name for the cut, so the notion has one
  name in `ll` and `lj`; LK's `kcut` was the inconsistent one, and moved.
- **Membership is an iff, equality a `reflect`**: the finding asked
  `reflect` lemmas for both. Every use of a membership lemma reads it as
  an iff (`apply mem_iff in H`), the standard library states membership
  so (`existsb_exists`, `forallb_forall`), and `Base`'s lemma was one
  already; a `reflect` for membership would have changed every use for
  no proof's gain.

## The net

- **The library's `nix flake check`** at `tptkzoxt` and again at
  `tszwkxwl`, under the machine
  lock (`--max-jobs 2 --cores 6`): all checks passed, every Rocq the opam
  file admits, the interface, README's examples, the theorems'
  assumptions closed, the bridges, the conventions and the spelling.
- **deduxit's `rocq-deduxit` and `rocq-deduxit-library`** against the
  workspace at both heads (`--override-input rocq-deduxit
  git+file:///home/tux/Projects/own/rocq-deduxit-wt-87r5`): pass, "112
  certificates, each closed under the global context".
- **No exporter snapshot moved**: the exporter is unchanged, so there was
  nothing to rebless.
- deduxit's gate, `breaks` and the target sets do not apply: no line of
  deduxit's code changed.

## The panel and the reviewer

**panel-argument** (Opus 5.5, high) stated the invariant from the code
first (the trusted files' definitions and constructor types, the 53
theorems of the interface and `tests/Assumptions.v` with their
elaborated statements, each closed, every renamed lemma implying the
old, no old name left), then built the tree before and after in a
scratch copy and compared `Check`, `Print Assumptions`, `Print lk`,
`lk_ind` and `Print Module` of all 40 modules item by item: the claim
holds. The 53 theorems are identical and closed; the one trusted file
touched is `FirstOrderCalculus.v` at `kcut_r`, whose type is the old
constructor's; every module item outside the changelog's rows is byte
identical, and the rows match the diff. Asked again at `tszwkxwl`,
it found the same: the 53 theorems identical and closed, the module
diff exactly the table's fourteen rows, and every definition that called
a removed alias (`absurd_at`, `well_formed`, `le`, `refutes` in
`KripkeCheck`; `absurd_at`, `above_ok`, `kwell_formed`, `kle`,
`krefutes` in `FirstOrderCheck`; `meets`, `refutes` in `Countermodel`)
of the same type, its body the old one with the alias unfolded, so
`vm_compute` computes the same; no new name is one of the standard
library's.

**fresh-reviewer** (Opus 5.5, high) confirmed both departures' reasons
and the table, and found three things, all answered in `tszwkxwl`:

- `term_eqb_iff` was still a lemma beside `term_eqb_spec`: folded.
- `KripkeCheck.mem`, `kmem` and `among` were three names of one
  function, and `kmem_iff` and `among_iff` instances of `mem_iff` under
  other names, against the rule the step wrote: the aliases and their
  lemmas are gone.
- `Countermodel.reflect_iff` hid `Bool.reflect_iff`, which the new rule
  tells a proof to use: renamed `iff_of_eqb`.

Its question, whether `teigens_occurs` and `ieigens_occurs` (`In a
(teigens t) <-> toccurs a t = true`, the Boolean side second) are a
second shape of membership: they relate a list function to an
occurrence test, not a membership test to `In`, so the scheme does not
cover them; left as they are.
