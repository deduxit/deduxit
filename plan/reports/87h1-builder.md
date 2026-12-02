# Step 87h1: the linear sequent's builder (report)

Run on 2026-12-02 by one session on Opus 5.5 at `high`, in the workspace
`../deduxit-wt-step-87g1-e0ae26`, from `plan/87-refactor.md` (87h1, wave
H, no panel) and the briefs `plan/notes/briefs-87/common.md` and
`87h1.md`, on cores 4 to 7 (`MemoryMax=8G`), the target sets on 2 and 3
by the planning session's leave. Part P6's linear rows of the signed
proposal; findings F-1a-01, F-1a-08, F-1b-09, F-2a-03 and F-4a-16. The
base was `zytutxwp`; the chain is rebased onto `main` at `mpqwlvsl`
(fixup-48's notes; neither 87h2 nor 87h4 had landed).

## What landed

Nine changes, in order:

- **`ynsqpuzo` Add the linear sequent's builder**: `linear::Formulas`
  and `Sequent::new(formulas, left, right)` (`sequents/formulas.rs`),
  the empty sequent `Sequent::default()`; the embedding of ordinary
  logic (`ordinary/translate.rs`) builds its image through it, its
  private `Builder` and struct expression gone.
- **`qwonmxtr` Build the families through the builder**: every
  generator and public encoding of `families.rs` builds with a private
  `Build` over `Formulas` in place of writing text and parsing it.
- **`mykowpzl` Open the proof's build, a goal's occurrences and axiom
  partners to engines**: `Proof::build(forest, nodes, root, &limits,
  stop)` public (F-1b-09), `Goal::occurrences` public (F-2a-03),
  `Forest::dual_literals` public (F-1a-08), each with an example.
- **`vpzotwnu` Test the linear builder's refusals.**
- **`xuoztzmq` Record the linear sequent's builder in the changelog and
  the rules**: `[Unreleased]` (a break, an addition, a migration row),
  `core.md`, `core-sequents.md`, `core-inputs.md`, `core-proofs.md`,
  `core-search.md`, `core-forest.md`, `core-ordinary.md`.
- **`ylwppsln` Put the quantifier's name first in the linear builder**:
  the planning session's amendment, `forall(name, body)`.
- **`rylutkqo` Say what Proof::build counts as work** (the review's
  third finding).
- **`rnxrovkk` Make every sequent outside sequents/ through one
  constructor, and bound the builder's atom names** (the review's first
  and second findings).
- **the report** (this file) with `bench/targets/87h1.csv` and
  `net-87h1.csv`.

## The builder

- `linear::Formulas` is the shared `arena::Arena<Term>` (hash-consed,
  atoms by name) with the first-order `Interner` made at the first
  quantifier, term or atom with arguments. The shape agreed with 87h2
  through the planning session: `atom(name)`, `add(term)`, `dual(id)`
  (linear only), `function(name, args)`, `variable(index)`,
  `predicate(name, args)`, `equality(left, right)` (kept: the linear
  parser reads `s = t` and `s != t`), `forall(name, body)`,
  `exists(name, body)`; readers `term`, `terms`, `len`, `is_empty`,
  `atom_name`, `atom_names`, `is_first_order`, `binder_name`. Names are
  composed to NFC and checked by `name::check`; foreign ids are
  `IndexOutOfBounds`; a symbol of two arities or roles `Error::Symbol`;
  past `Forest::MOST` terms `Refusal::Occurrences`, as the parser and
  the embedding refused.
- `Sequent::new(formulas, left, right)` negates `left` through `dual`,
  refuses a formula with a variable no quantifier binds
  (`LooseVariable`, the user's id), and lays the arena out as the parser
  does (`Layout`): one walk over the roots with a visited mark, so it
  costs the terms reached, not the unfolding; terms in postorder at
  their first place, atoms numbered at their first leaf, the
  first-order tables interned anew in the parser's order (which
  differs per shape: `core-sequents.md` lists it). A built sequent is
  `==` to the parsed one whatever order the formulas were built in,
  occurrence ids included. One exception, documented: two quantifiers
  that differ only in their variable's name are one term, named by the
  first call that made it, where the text keeps the first name it
  reads.
- The recorded sketch `Sequent::builder()` with `finish(&Limits)` is not
  taken (P6): the builder takes no `Limits`, as the other suites'
  `Formulas` take none. What would need a bound is an atom's name, the
  canonical text of its arguments written out, which shared terms make
  exponential (the review's first finding: 41 calls asked for 2⁴¹
  bytes). `predicate` and `equality` refuse a key whose arguments unfold
  past the default `Limits::terms` (`Refusal::Terms`) or
  `Limits::memory_bytes` (`Refusal::Memory` in `Phase::Read`), as the
  JSON reader bounds its keys; each term's size is computed once as the
  terms come. Ordinary logic's `predicate`, made public by 87h2, has the
  same exposure (the planning session has it for 87h2's brief).
- `Sequent::from_parts` (crate-private, in `sequents/`) is now the one way
  to a `Sequent` outside its module but for tests' literals: the parser,
  the JSON and ILL readers, the session's handover, the two searches'
  sequents of a goal, the protocol and the `.spec` reader. The brief
  asked that no struct expression of `Sequent`'s fields stay outside
  `sequents/`; the review found three (the parser, `search/mod.rs`,
  `search/net.rs`), and the readers, the handover and the ILL reader had
  more.

## The crate's two workarounds

- **The families** build through the builder; every instance is the
  sequent its text gave, byte for byte (below). One generator needed
  care: partition's half was `(b * … * c * …)`, one chain grouped to
  the left, not `(b * …) * (c * …)`; the comparison found it.
- **The embedding** (F-4a-16) builds through `Formulas::add_term` and
  `keyed` (unchecked keys: an ordinary first-order key is no
  identifier) and the crate-private `Sequent::laid_out`, which keeps the
  build order and the first-order tables the translation copies from the
  ordinary arena at the same indices, which the read-back maps by index.
  `Sequent::new` would lay those out anew. The verdict's condition ("use
  the builder if it covers this") is met that way.
- **`mist.rs`'s arena** keeps its own unshared push arena, now made a
  `Sequent` through `Sequent::from_parts`, not through `Formulas`
  (departs from the plan). Through `Formulas` (hash-consing each term,
  then `laid_out`) its sequent stayed byte for byte, but `read-spec` rose
  +25.1 % instructions and +20.1 % blocks over its ceiling; moving the
  arena out of `laid_out` brought the blocks back, the instructions
  stayed +20.5 % (each term hashed at creation and again in `optimize`).
  Its layout is not the parser's either (the goal is built before the
  parameters and tokens), so `Sequent::new` would reorder the arenas and
  atoms of 115 of qcover's 177 problems: an output change the brief
  does not allow. Back on its own arena `read-spec` is +0.33 %.
- The families stay behind `parse` (departs from F-1a-01's value, "the
  generated families no longer need the parser"): their errors
  `Error::FamilySize` and `FamilyIndex` are gated on `parse` in
  `errors/mod.rs`, which 87h4 rewrites beside this step. Lifting the gate
  is a small follow-up after 87h4: remove the `cfg` on `families` in
  `linear/mod.rs` and on the two variants and their arms, and the
  sentence in the crate docs' feature list.

## The engine's side

- `Proof::build(forest, nodes, root, &limits, stop)`: what `new` does,
  the first-order instance table included, within `limits.work` and
  asking `stop` (a `Meter` in `Phase::Search`: building an engine's
  proof is the end of its search). `reach` now tells its poll the nodes
  passed since its last call; the work counted is the first pass's nodes
  and the second pass's up to its last poll (the doc says so, the
  review's third finding). The front door keeps its own path,
  `Proof::polled`, which asks its stop at the same nodes as before; the
  Kani harness's closure takes the new argument (`|_| false`). A proof of
  two polls' length is refused at a work bound of 1 000, stopped at the
  second ask, and built whole without either (`build_counts_its_work_
  and_asks_the_stop`).
- `Goal::occurrences()`: the roots in the forest's order for the
  conclusion, the members as given otherwise (F-2a-03 asked for the
  members; this one reader holds them, repeats and all).
- `Forest::dual_literals(x, y)`: public, with an example.

## The net

- **Byte for byte**: a program outside the crate (in the scratchpad,
  against the crate by path) hashed, before any change and after each,
  the JSON and `Debug` of every family instance at every size of
  `sizes`, `growth` and the four least, every index (451 instances);
  `mist::read` of qcover's 177 `.spec` problems; and the linear image of
  ILTP's 274 propositional problems and every fourth of its 2 670
  first-order ones under every logic and translation that decides it
  (4 368 images). All 5 314 lines equal after the last change.
- **The builder against the parser**: 4 000 random propositional and
  4 000 random first-order sequents (units, every connective, `-o`,
  `~`, `!`, `?`, quantifiers with shadowing, predicates, nested
  functions, constants, equalities), each built in a random order of
  sides and operands, equal to the parsed text
  (`a_built_sequent_is_the_parsed_one`,
  `a_built_first_order_sequent_is_the_parsed_one`), and unchanged by
  `optimize`.
- **The gate**: passed at `rnxrovkk` on cores 4 to 7 (Clippy, the
  workspace's tests, both `cargo hack` runs, the ratchet). Its first run
  at `xuoztzmq` failed in `cargo hack`: `Sequent::from_parts` was dead
  with `parse` alone once mist no longer called it; later the one
  constructor of every reader.
- **`cargo hack check --feature-powerset --depth 2 --tests -p deduxit`**:
  clean (the new unit tests build the sequent they need through
  `Formulas`, no parser).
- **The target sets** against `bench/targets/86.csv` and `net-86.csv`,
  run at `ylwppsln` and again at `rnxrovkk` (`bench/targets/87h1.csv`,
  `net-87h1.csv`, the second run): no verdict differs, and of the 145
  and 64 problems decided alike on one thread none differs in any
  counter.
- **The ratchet**: every journey within its ceiling's tolerance. The
  largest rises: `search-qbf-20-2` +1.33 %, `render-typst` +1.12 %,
  `search-chain-64-intuitionistic` +0.44 %, `search-chain-128` +0.37 %
  (the family journeys build their instance inside the count, now
  through the builder), `read-spec` +0.33 % (+25.1 % while mist went
  through `Formulas`), `read-text` +0.12 %, `batch-families` −0.01 %.
  The largest fall is `search-chain-fo-32` −0.11 %; no ceiling is
  lowered.
- **`deduxit-bench run --all-families --timeout 5`**: 195 runs, no
  `MISMATCH`.
- **`breaks 0.8.0`**: what this step adds to it is P6's linear rows
  alone (below).

## The review

`fresh-reviewer` on Opus at `high` read the chain at `ylwppsln` against
the brief, P6 and the five findings. Three findings, all taken:

1. An atom's name grows with its arguments written out, so 41 builder
   calls over shared terms asked for a name of 2⁴¹ bytes, with no bound
   (fixed in `rnxrovkk`, above).
2. Three struct expressions of `Sequent` outside `sequents/` (the parser,
   both searches' sequents of a goal), against the brief's "no struct
   expression … left outside `sequents/`" and the rules line written for
   it (fixed in `rnxrovkk` with the readers' and the handover's too).
3. `Proof::build`'s doc said every node counts twice; the second pass
   counts up to its last poll (fixed in `rylutkqo`).

It checked and found sound: the layout's order and first-order interning
against the parser's for every shape, the builder's checks (no public
path to a sequent that fails `check`), every family generator against
its removed text, mist's and the embedding's byte identity, `Proof::build`
and `polled`, and the public changes against P6.

## What `breaks 0.8.0` shows

cargo-semver-checks names `linear::Sequent::new` (and its path under
`linear::sequents`) twice: its parameters went from 0 to 3
(`function_parameter_count_changed`, `method_parameter_count_changed`)
and it is no longer `const` (`inherent_method_const_removed`).
cargo-public-api's diff removes `pub const fn Sequent::new() -> Self`
and adds `Sequent::new(Formulas, Vec<TermId>, Vec<TermId>) ->
Result<Self, Error>`, `linear::Formulas` (its methods, `Clone`, `Debug`,
`Default`), `Proof::build`, `Goal::occurrences` and
`Forest::dual_literals`. All are P6's linear rows; the changelog's
breaking list and migration table name the one break. The rest of the
output is earlier steps' (the moved paths of wave G and 87g4's options).

## For the next steps

- **87h2**: `ordinary::Formulas`'s public `predicate` needs the same
  bound on an atom's key (`key_within` in `sequents/formulas.rs`
  computes each term's unfolded terms and bytes once, as terms come).
  The shape is the one above; `ordinary::Formulas::binder(forall: bool,
  …)` becomes `forall(name, body)` and `exists(name, body)`.
- **87h3**: the engine page can build its sequents with `Formulas` and
  `Sequent::new` (no parser needed for the engine's own goals), its proof
  with `Proof::build`, read a goal with `Goal::occurrences` and pair
  literals with `Forest::dual_literals`.
- **87h5** renames `Term` and `TermId` to `Node` and `NodeId`: in
  `sequents/formulas.rs` the names are the type's alone (`Term::…`,
  `TermId`), and the arena traits `Shape for Term` and `Id for TermId`
  sit there, so the rename is mechanical.
- **After 87h4**: the families' `parse` gate can go (above).
