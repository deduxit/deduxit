---
paths:
  - "core/src/linear/lltp.rs"
  - "core/src/linear/mist.rs"
  - "core/src/linear/families.rs"
  - "core/src/tptp.rs"
---

# deduxit core: the benchmark inputs

Loaded, beside `core.md`, when the LLTP reader, the `.spec` reader or
the generated families are read or changed; the harness that runs them is
`bench.md`'s.

## Benchmark inputs: LLTP, `.spec` and the families

- **`lltp::read`** (feature `parse`) turns an LLTP file into `axioms ⊢
  conjecture` by assembling text for the crate's own parser
  (`parse::unquoted`, which reads no quoted name: TPTP's quotes mean
  something else, so `"a"` in a file is refused as before): the
  library's connectives and precedences (`*` over `|` over `&` over `+`
  over `-o`, prefix `!`/`?`, postfix `^`) are this crate's, checked on
  every mixed-operator formula of the library. Lines from `%` on are
  comments; the status (`Status::Theorem`, or `NonTheorem` for
  `Non-Theorem` and `CounterSatisfiable`) is the first `Status (intuit.)`
  or `Status (linear)` comment's, else the first plain one's, because the
  translated ILLTP problems carry the classical source's `Status` first
  (39 files, the excluded middle among them, would read as theorems);
  a status for the logic that claims neither (`Open`, `Unsolved`) is no
  claim, and the plain one does not stand in for it (120 of ILTP's
  first-order problems say `Theorem` plainly and `Open` intuitionistically;
  no propositional ILTP or LLTP file reads otherwise for it);
  roles other than `axiom`, `hypothesis`, `lemma`, `theorem` (the last
  two claimed true, so hypotheses; ILTP's first-order problems use
  `lemma`) and `conjecture`, an
  annotation after the formula, an empty formula (it read as an empty
  succedent and was decided) and a second conjecture
  (`Error::SeveralConjectures`, naming it; joined right of `⊢` the two
  read as their par) are refused, in `tptp::clauses`, which
  `ordinary::read_tptp` shares. `clauses`' flag `cnf` (`read_tptp`'s
  alone) takes TPTP's `cnf(name, role, clause).` beside `fof`, each
  hypothesis recorded with whether it is a `cnf` clause, the role
  `negated_conjecture` a hypothesis there and `conjecture` refused;
  `lltp::read` passes `false`, so an LLTP file of `cnf` is refused as
  before ("expected `fof(`"). A file without a conjecture is refused
  by `lltp::read` alone: `read_tptp` reads it as the hypotheses'
  refutation, nothing right of `⊢`, as TPTP means it (182 of ILTP's
  first-order problems), and refuses a file of no formula at all, which
  an empty or cut file is. A `-` between two name
  characters is part of the name unless it starts `-o` (and `-o` between
  two name characters, `a-ob`, is refused: a name to the library's
  convention and `a ⊸ b` to this crate's, H6; no file of the LLTP or
  ILTP libraries has one) and becomes
  `‿` (`tptp::HYPHEN`, crate-private since 0.9.0, `lltp::read`'s docs
  name the character), a `.` there becomes `·` (`tptp::DOT`), since the
  Petri nets name places `P-start_1_1` and `merge.s00001061.input` and
  this crate's identifiers hold neither. The mode
  is not in the file: the caller decides (the harness by the `ILL`
  directory). A header's status is the library's claim, not a fact: the
  statuses of translated problems are those of the intuitionistic source.
- **`mist::read`** (feature `parse`) turns a coverability problem in
  Mist's `.spec` format into a Horn program for affine mode, built as an
  arena of its own (pushed without sharing, then `Sequent::from_parts`
  and `optimize`, so it is shared as the parser leaves a sequent; the
  one-sided formulas the parser would give `rules, params, tokens |-
  goal`, in that order, with every root but the goal an antecedent,
  though the arena's order is its own, the goal built before the
  parameters and tokens, so neither `linear::Formulas` nor
  `Sequent::new` builds it, `core-sequents.md`), every token of a counter
  one shared literal: written out as text, a 6 KB file of one long name
  and a count of 49 million asked for 49 GB before any limit (the second
  panel's finding). A rule's guards and updates are merged as sorted
  lists, since one rule may update tens of thousands of counters: a rule `guards -> updates`
  becomes `!(in -o out)`, `in` taking from each counter the most of its
  guard and its decrement (a decrement without a guard still needs the
  tokens: counters do not go below zero) and `out` giving that less the
  decrement plus the increment; an initial `x = k` is `k` tokens, `x >=
  k` is `k` tokens and `!x` (any number more); the target's lines are a
  disjunction of conjunctions, so one line is the goal itself and several
  are clauses `!(line -o goal)` to a fresh atom (`goal`, else `goal_1`,
  …), which in affine mode is covered exactly when a line is. Every form
  of the qcover suite's 176 files is read (guards `x >= k`, updates `x' =
  x ± k`, init `=` and `>=`, `#` comments, a comma at the end of a line
  or at the start of the next joining the two, as the bug-tracking files
  write their initial markings, an `invariants` section, which is
  skipped); rules and targets are kept sparse, since a file declares up
  to 66 950 counters and 213 625 rules; a count of `k` is `k` occurrences
  of an atom, so the tokens are summed before the arena is built and a
  problem with more than the limit is `Refusal::Occurrences`
  (`read(text, &limits)` within `limits.occurrences`, the command
  `--occurrence-limit`): a 40-byte file asked for 20 million tokens,
  617 MiB, before the limit counted (the panel's finding); an update from another counter, a counter updated twice,
  a counter given twice in `init` (`x >= 1, x = 3` was read as `x >= 3`,
  neither constraint), and the names `top` and `bot` (units in this
  syntax) are refused. Every `Error::Spec` of the sections is led by its
  line (`Reader::placed`, the line of the last token read: each check
  fails at or right after the token it names, so a new check keeps to
  that or places its error itself); "no target" has none, and a counter
  named by a keyword is the shared `Error::AtomName` (`name::check`),
  which `placed` passes through without a line, since the variant has no
  place for one. The
  expected result is the first line's `#expected result: safe|unsafe`,
  which only 12 of the suite's files state (`Safety::Unsafe` is
  provable). The mode is not in the file: a coverability question is
  affine, the harness runs it intuitionistic affine, and the command
  makes the flags' mode affine for every `.spec` input.
- **The readers' values compare** (0.9.0, P21): `lltp::Problem`,
  `mist::Problem` and `families::Instance` derive `PartialEq` and `Eq`
  over their fields, the sequent's equality being the arena's as stored.
- **`families`** (every build: no feature since 0.9.0, the generators
  building through `linear::Formulas`; its errors `FamilySize` and
  `FamilyIndex` are ungated with it): `FAMILIES` lists the benchmark
  families, each a name, a summary, default sizes, instances per size,
  the sizes it takes (`least`, `powers_of_two`) and a generator `(size,
  index) → Instance` (sequent, mode, `provable`, `copies`);
  `Family::instance` refuses a size the generator has no instance of
  with `Error::FamilySize`, and an index past `instances` with
  `Error::FamilyIndex`, before it runs (a generator asserts its
  precondition, which a caller's size reached as a panic, F6), and
  generates without an occurrence bound, a large size being the
  caller's to ask for. Every generator builds through `linear::Formulas`
  (the private `Build`, whose calls cannot fail on what a generator
  makes) and `Sequent::new`, which lays the arena out as the parser did
  the text each wrote until 0.9.0: an instance is that text's sequent
  byte for byte (87h1 compared every size of `sizes` and `growth`). A
  generator that writes a chain mirrors the text's grouping: `a * b * c`
  is `Build::chain` grouped to the left, and partition's half `(b * … *
  c * …)` one chain, not two (the one slip that comparison found).
  A family's `provable` comes from the problem it encodes
  (subset sums, QBF evaluation, 3-Partition by construction) or from a
  construction argument written at the generator, never from an engine,
  so that an engine disagreeing is a finding. Random families seed
  SplitMix64 from the size and index. The encodings are public
  (`three_partition`, `three_partition_mll`, `partition`, `qbf`,
  `counter`, `wide`, `mix`), and the engines' tests use them instead of
  private copies. The QBF encoding sequences quantifiers with key atoms:
  `∃x` is `((~tx ⅋ ~kx) ⊕ (~fx ⅋ ~kx)) ⅋ (kx ⊗ S)`, so the rest `S` can
  only be focused once the choice released `~kx`; `∀x` is `(~tx & ~fx) ⅋
  S`; a clause is the `⊕` of `(tx ⊗ ⊤)`/`(fx ⊗ ⊤)`, and the matrix their
  `&`. `mix` wraps each tensor pair in `⊕ 0` because in MLL the count
  equation refutes the bare pairs at once.
- **The first-order families** (`lambek-fo`, `chain-fo`, `witness-fo`)
  are constructed families of several shapes, the index naming the
  shape (`instances` counts them; their summaries say which is which),
  each verdict argued at its generator. `lambek-fo` translates Lambek
  sequents built as a private `Lambek` tree by Moot and Piazza's clauses
  (positions `i0`, …, `in` constants, bound variables `v1`, … each
  fresh), intuitionistic; its verdicts are argued on the translation
  itself (the positions are distinct constants, and in cut-free MILL1
  every atom of the conclusion's instance meets one of equal arguments),
  so they hold without the embedding's theorem, which
  `lambek_translations_keep_the_planar_verdicts` checks against the
  planar search on the Lambek originals at sizes 2 to 5 (the test parses
  them with `Order::Cyclic`). `chain-fo` is classical with `copies` n
  and `witness_depth` n − 1 (the last binding is sⁿ⁻¹(z), and the
  default depth 64 cut the family at 128 before): its unprovable shape
  `p(b)` rests on a classical countermodel and ends at the copy bound,
  `provable: false`, which `summary` counts as undecided, never as a
  mismatch. `witness-fo` is intuitionistic so that LinearOne runs its
  MILL1 shapes (#2, #3); the MALL1 shapes (#0, #1) are the plan's.
- **The growing sets** (`Family::growth`, `Family::claim`): a family
  with a claim has sizes from easy to past what every engine that admits
  it decides in the nights' minute, geometric where the time grows
  polynomially and by one where it grows exponentially (one step would
  jump from milliseconds past the limit). The claim is a sentence of
  what the growth shows, written from measured rows, never from
  expectation alone: six first drafts were wrong against the rows (the
  net engine's strength on `wide-m1`, where the inverse method forced is
  faster still; the focused engine "exponential" on `counter`, which is
  about cubic; `pigeonhole` #1 "refuted at once", which waits for the
  backward search; the loop check refuting `reach-fo` #1, which it does
  only without the family's copy bound; the inverse method "filling its
  memory" on `counter`, where it runs out of time; the deepening
  repeating k + 2 levels of `chain`, where the proof is at about k/2 + 1
  and the memo makes the levels cost nothing). A growing set must be monotone (a larger instance of
  a shape no easier), since the harness skips a configuration's larger
  sizes after a run at its limit: a random family gets no growing set.
  The five families added for claims are argued at their generators:
  `contraction` (Franzén's SYJ203 and SYJ209 in ILL; #1 by the forgetful
  map to ILTP's SYJ209 and a two-world Kripke model), `pigeonhole`
  (Cook's SYJ202 in intuitionistic affine MALL; #1 classically false),
  `euler` (Euler tours on the square of a cycle, not Chaudhuri's complete
  graphs, whose edges grow too fast for a curve; a proof of `x, E ⊢ y`
  is a trail), `duplicate` (#0 intuitionistic, #1 the same sequent
  classical, so that the classical provers run it too), and `reach-fo`
  (its copies are n + 1: the first edge's copy ends the branch of n
  nested clause uses; size 1 is a loop).
- **The wide families start at one pair**: `wide(0, _)` is the empty
  sequent, unprovable without Mix, which `least: 0` had marked provable.
- **`Family::instance` refuses an index from `instances` on**
  (`Error::FamilyIndex`), because past it a generator still answers and
  its `provable` may be wrong (`contraction` at index 2 is #0's provable
  sequent marked unprovable). A generator that gains a shape raises
  `instances` with it, or the new shape stays unreachable.
- **`batch-families`'s input is a list of names** (`BATCHED` in
  `bench/src/journeys/mod.rs`): a family added later stays out of the
  journey, so that its ceiling keeps measuring the same batch.
- **`Instance::witness_depth`** is the depth under which a proof
  exists, `None` where the default serves; `verdicts_as_constructed`
  and the harness's child apply it as they apply `copies`. A family
  whose witnesses deepen with its size sets it, or its larger sizes end
  at the witness depth instead of measuring the engine.
- **The sizes** of the first-order families go up to where the default
  limits are reached (the command's 2 s, the recursion limit of 2 048):
  `lambek-fo/512` #0 and #2 meet the recursion limit (#2 after 3.9 s),
  `chain-fo/512` meets it at about 1.5 s, `witness-fo/10#3` takes 2.7 s
  and `/12#3` passes 10 s; every other shape is fast at every size.

## Decisions

The author's answers for the release (`plan/notes/api.md` §14), which
the fixes implement and later rounds judge against. Where a bullet above
still describes code that a decision changes, the decision holds, and
the commit that lands it rewrites that bullet.

- **A file with several conjectures is refused**, naming the second (the
  LLTP reader, as `ordinary::read_tptp`). No file of the libraries has
  several, and conjoining them would carry TPTP's meaning into linear
  logic by a guess.
- **A `.spec` file is affine, from the file**: its question is
  coverability, and a mode flag that contradicts it is refused.
