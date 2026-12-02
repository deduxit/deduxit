# Step 87h8: one path per type, the unused public items, the common traits (report)

Run on 2026-12-02 by one session on Opus 5.5 at `high`, in the workspace
`../deduxit-wt-step-fixup-45-1f3d3d`, from `plan/87-refactor.md` (87h8,
wave H, last; no panel; changes the API) and the briefs
`plan/notes/briefs-87/common.md` and `87h8.md`, on cores 4 to 11
(`MemoryMax=12G`, eight jobs and test threads, as the planning session's
message set them; the target sets on 2 and 3 with its leave). The chain
is on `nssopmrw` (main with 87h6, 87h7's deduxit half and its review,
then the brief). P20 and P21 of the signed proposal, the themes B7 and B8
of `findings.md` with each finding's verdict, F-arch-09, and the earlier
steps' notes on paths.

## What landed

Four changes of code, then the records:

- **`oyuryklp` Move ordinary logic's part of the rule files into
  ordinary** (F-arch-09): `rules/ordinary.rs` and `rules/tableau.rs` are
  `ordinary/calculus/` (`terms_of`, `Derivation::from_ordinary`,
  `from_tableau`), `rules/natural.rs` and `rules/search.rs` are the new
  public `ordinary::natural` (`Derivation::natural`, the session's
  `close` and `hint`), each as inherent methods of `rules::Derivation`
  and `rules::Interactive` written in `ordinary` (the verdict's way), so
  those calls keep their paths. Their answers `Closed`, `Hint` and
  `Hinted` are `ordinary::natural::{…}` (they were added after 0.8.0, so
  no migration row). The session's `open`, `premise_bindings` became
  crate-visible for it. `rules` names no suite in code but
  `rules::built_in`, which makes a `G3` name into `modal::calculus`
  (87h6's; left, named in `core-rules.md`).
- **`uxxknuul` Give the shared limits and settings one path, at the
  root**: `limits.rs` is `limits/` with `resources.rs` (`Limits`),
  `progress.rs` (`Progress`, `Phase`), `refusal.rs`, `reason.rs`, and
  `settings.rs` is `settings/` with `clock.rs` and `values.rs`, each
  `pub(crate)`; the root re-exports from them and `limits` and
  `settings` stay public for `Meter`, `Space`, `Bound`, `Held`,
  `WorkspaceLimits`, the constants and `settings::Ordinary`.
- **`yosqywsx` Give each public item of the linear suite one path**
  (P20, F-1a-04, F-1b-08, F-3-08, F-2c-14): `sequents`, `fragment`,
  `occurrences`, `proofs` and their leaves are `pub(crate)`; every item
  of theirs is at `linear::`, the session's `Applicable`, `Candidate`,
  `Closed`, `Hint`, `Hinted`, `Needs`, `Split`, `Status`, `TermNode`,
  `Witness` beside `Interactive` as ordinary logic's are at `ordinary::`,
  and `IllConnective`, `IllFormula`, `Polarity`, `Dyadic`, `Fault`,
  `Invalid`, `Refused`, `Compact`, `Sides`, which had only a nested path;
  `linear::cut` is cut elimination on terms (a name `Step`, `Options`
  repeats); the nets' types are at `linear::nets` only; the front door
  (`prove`, `prove_within`, `prove_goal`, `Goal`, moved to the new
  `search/front.rs`, and `Options`, `Outcome`, `Verdict`, `Statistics`,
  `Disproof`, `Refutation`, `Engine`, `Bias`, `Counter`, `NotTaken`) is
  at `linear::` only, re-exported from `search`'s `pub(super)` modules,
  and `linear::search` keeps the engine interface, the refutations'
  parts, `Jobs`, `Cadence`, `Schedule`, `Pool`, `race`, `prove_with` and
  `batch`. Every caller of the workspace, the fuzz targets, the manual
  and the guide name the new paths (a rewriter of `use` trees and
  paths, then rustfmt; the doc examples' `use` lines merged by base).
  The rustdoc JSON walked from the root lists no item twice (81 items
  had two or three paths at the base).
- **`rlnwxrxy` Give the common traits and small signatures, and hide
  what no user needs** (P21, P20's second half, B8, F-6a-12, F-4a-14,
  F-4a-15): below.
- **`voyulskr` Record one path per type and the common traits in the
  rules**, and the report (this file) with the target sets' rows.

The changelog's `[Unreleased]` has a bullet per break, the Added entry
for the traits, and rows of the migration table for every moved path
(`uxxknuul`, `yosqywsx`).

### P21 and the small signatures

- **Equality** (F-1b-10, F-3-05, F-4a-17, F-2c-16): `PartialEq` and `Eq`
  for `linear::Proof` and `linear::Forest` (derived; a proof's doc says
  it follows the arena's numbering, so a first-order proof read back from
  JSON may differ, the verdict's caveat), `linear::nets::ProofStructure`
  (forest, criterion, the new `sorted_links()`, sorted cut links; the
  `Display` and three tests now take `sorted_links()`), the `Formulas`
  and `Sequent` of ordinary and modal logic and `linear::Formulas` (the
  shared `arena::Arena`'s nodes and names in order, and the first-order
  tables, binders' printing names included, as `linear::Sequent`'s
  derived equality already counted them: the decision F-4a-17's verdict
  asked for), and `lltp::Problem`, `mist::Problem`,
  `families::Instance` (derived). The modal pair is beyond P21's list;
  F-4a-17's verdict names it, and the suites read alike with it.
  `MellStructure` has none: its vertices are renumbered per
  construction (`core-nets.md`).
- **`notation::Walk` is `Send + Sync`** (F-1a-20): the boxed closure's
  bound, held by a `const` assertion in `walk.rs`.
- **`#[non_exhaustive]`** on `Reason::PathLength`, `ModelSize` and
  `KripkeSize` (F-2a-05).
- **`race` reads its threads from the options** (F-2a-04):
  `options.threads()` (so `Jobs::Auto` resolves as `prove_goal`'s does)
  where the argument was; the command, the harness and the journey set
  `with_jobs(n)` on the race path. The callers' branch between racing
  and not stays, as the verdict said.
- **`ordinary::Derivation::sequent` returns the `Sequent`** (F-4a-09),
  over a clone of the arena; `sides()` is the old pair, which the crate's
  own code reads. Every reader and `Derivation::new` check the
  conclusion closed (the verdict's question), so the value is a sequent
  `Sequent::new` would have taken; `from_parts` is the crate's trusted
  path. The command's `image_untied` builds its sequent through it.
- **Borrowing** (F-1b-11, F-1a-13): `Proof::with_instances(forest,
  &instances, …)`; `IllSequent::into_sequent` and
  `ClassicalSequent::into_sequent` take the forest's sequent through the
  crate-private `Forest::into_sequent` instead of a clone.
- **The earlier steps' note (87h3): `ordinary::Outcome` and
  `modal::Outcome` read as `linear::Outcome` does**: their fields are
  `pub(crate)` behind `verdict()`, `into_verdict()`, `logic()`,
  `search()` and `verdict()`, `into_verdict()`, `sequent()`, `system()`,
  `statistics()`. One call was needed for the command's classical
  default, which adds the solver's model to the embedding's "not valid":
  `ordinary::Outcome::with_countermodel(found, &limits, stop)`, which
  checks the model in the outcome's logic first (the command passes the
  run's limits and never stops it; where the check refused, the outcome
  stays as it was, which a model already checked by the solver does not
  meet). About 160 reads in the command, the bindings, the harness, the
  tests, the fuzz targets and the doc examples changed from field to
  call. (departs from the plan: P21 names no accessors; the brief left
  the note to this step "each decided and said".)

### The 82 items nothing outside the core named

The criterion: crate-private unless a public signature names the item
(then hiding it is a compile error or an unnameable type), or the
manual, the guide or the rustdoc (`core.md`: "the rustdoc is the
library's manual") documents a use for it. 50 stay public for a
signature, 22 for a use the rustdoc documents (the preludes, the
versions to install, a bound a refusal names, a default), `ordinary::FALSE`
because the command names it now; 7 went or became crate-private; 2 were
renamed at 87h5. (departs from the plan: the brief reads "the manual or
the guide"; counting the rustdoc kept the 22, which its docs name as a
caller's to use. The planning session may narrow it.)

| item (inventory's path) | what became of it | why |
|---|---|---|
| `ParseError` | public | the payload of `Error::Parse` |
| `export::rocq::DEDUXIT_PRELUDE`, `DEDUXIT_TWO_SIDED_PRELUDE`, `DEDUXIT_FIRST_ORDER_PRELUDE`, `DEDUXIT_FIRST_ORDER_TWO_SIDED_PRELUDE`, `DEDUXIT_REFUTATION_PRELUDE`, `DEDUXIT_FIRST_ORDER_REFUTATION_PRELUDE`, `DEDUXIT_KRIPKE_PRELUDE`, `DEDUXIT_FIRST_ORDER_MODEL_PRELUDE`, `DEDUXIT_MODAL_PRELUDE`, `DEDUXIT_MODAL_COUNTERMODEL_PRELUDE`, `NANOYALLA_PRELUDE` (11) | public | `rocq::Options::prelude` and each writer's docs name them as the text a certificate starts with, which a caller that writes several certificates into one file gives once (documented use) |
| `export::rocq::MOST_DOMAIN`, `MOST_ENTRIES` | public | `Unsupported::LargeModel` and `write_structure`'s docs name them as the bounds a refusal reports (documented use) |
| `export::rocq::NANOYALLA` | public | the version of the kernel to install, beside the public `DEDUXIT`; the flake reads it (documented use) |
| `export::svg::NetPreset` | public | `NetLook`'s docs and its JSON name it: the names a settings file writes (documented use) |
| `export::typst::CURRYST`, `FITCHCRAFT` | public | the package versions a standalone document imports, which a user installs (documented use; the flake reads both) |
| `export::typst::CURRYST_HEIGHT` | public | `typst::Layout::Auto` and the module's docs name it (documented use) |
| `export::typst::PAGE` | public | `typst::Options::default`'s docs name it as the default page (documented use) |
| `export::typst::Length` | public | the type of `typst::Options`' fields |
| `lambda::Inhabitants` | public | returned by `lambda::enumerate` |
| `lambda::TypeId`, `TypeVarId`, `VarId` | public | in `lambda::Node`, `Type`, `Term`, `Parts`, `Typing`, `Variable` |
| `limits::Space` | public | in `Refusal` and `Error` |
| `linear::Counter` | public, `linear::Counter` | `Engine::counters`, `Decider`, `modal::Statistics`, `ordinary::Search` |
| `linear::Division` | public, `linear::Division` | in `Named` |
| `linear::FrameId` | public, `linear::FrameId` | in `Instances` |
| `linear::NotTaken` | public, `linear::NotTaken` | in `Error::EngineRefused` |
| `linear::ShapeError` | public, `linear::ShapeError` | in `Error`, `Fault`, `Reading`, the nets' errors |
| `linear::families::three_partition`, `three_partition_mll` | public | the module's docs list the encodings as public, for tests and other provers (documented use) |
| `linear::lltp::DOT`, `HYPHEN` | removed | aliases of the crate-private `tptp::{DOT, HYPHEN}`; `lltp::read`'s docs name the characters |
| `linear::nets::Scratch` | public | `ProofStructure::scratch` and `is_acyclic` |
| `linear::occurrences::IllFormula` | public, `linear::IllFormula` | returned by `Reading` |
| `linear::occurrences::Polarity` | public, `linear::Polarity` | `Kind::polarity` |
| `linear::proofs::Dyadic` | public, `linear::Dyadic` | in `Fault` and `Invalid` |
| `linear::search::Basis`, `Marking`, `OneSidedSymbol`, `Stable`, `StateEquation` | public | the parts of `Refutation`'s variants |
| `linear::search::RefutationFault` | public | in `Error` |
| `linear::search::batch::Cancel` | public | the argument of `batch::run`'s work and `Results::canceller` |
| `linear::search::engine_for` | removed | no caller; `race` asks `Engine::parallel` of its own set-up |
| `linear::sequents::SymbolFault` | public, `terms::SymbolFault` (87g2) | in `Error` |
| `linear::sequents::Walk` | public, `notation::Walk` (87g2) | returned by `Sequent::walk` and `Reading::walk` |
| `modal::CHECKED` | public | `kripke::Model::frame_fault`'s docs name it (documented use) |
| `modal::Frame` | public | in `kripke::Model` |
| `ordinary::BindingFault` | public | in `ordinary::StepError` |
| `ordinary::FALSE` | public | the command names it (`cli/src/check.rs`) and the docs of minimal logic |
| `ordinary::Signed`, `TableauNode` | public | in `Tableau` |
| `ordinary::TableauReview` | public | returned by `WrittenTableau::review` |
| `ordinary::Target` | public | returned by `Translation::target` |
| `ordinary::equality::with_reflexivity` | crate-private | no caller outside the crate, no documented use |
| `ordinary::herbrand::herbrand_default` | gone at 87h5 | renamed `herbrand` |
| `ordinary::interpolant::Interpolant` | public | returned by `interpolant` and in `Interpolation` |
| `ordinary::normal::Promise` | public | in `normal::Form` |
| `ordinary::normal::normalize_default` | gone at 87h5 | renamed `normalize` |
| `ordinary::resolution::ClauseText`, `LiteralText` | public | returned by `Clauses` |
| `ordinary::resolution::Literal` | public | in `Clause`, `Clauses`, `Event` |
| `ordinary::resolution::Resolvent` | public | in `Refutation` |
| `ordinary::resolution::first_order::Literal` | public | in `first_order::Clause` |
| `protocol::Ask`, `Call` | public | the arguments of `Suite`'s methods, which an outside suite implements |
| `protocol::Catalogue`, `Operation`, `Parameter`, `Part`, `Produced`, `Promise`, `Role` | public | in `Registry`'s and `Suite`'s signatures and each other's fields |
| `rules::Associativity`, `Discipline`, `Fixity` | crate-private | in no public signature; the rule file's JSON names their words, which its schema documents |
| `workspace::Computed`, `Edit`, `NodeView` | public | returned by `Workspace`'s methods |

Beyond the 82: `ordinary::Options::method()` is crate-private (F-4a-14:
it answered wrongly at first order; the guide now says `method_for`),
`ordinary::CONNECTION_WORK` is `pub(crate)` (F-4a-15: it was `pub` in a
private module, unreachable), `ParseError::reserved` (always false) is
gone with its `Display` arm (F-6a-12), and `core-sequents.md`'s stale
line about reserved words is corrected.

### The earlier steps' notes on paths, decided

- 87h3, `ordinary::Outcome` and `modal::Outcome`: accessors (above).
- 87h5, `linear::Node`, `ProofNode`, `Position`: at `linear::` only, as
  every item of the suite (`linear::sequents::node::Node` and
  `linear::occurrences::Position` went).
- 87h6, the protocol's free functions beside `Registry`'s methods:
  kept. They are no types; each is `Registry::all()`'s short form, as
  `prove` is `prove_within`'s, and the bindings and the command call
  them.
- 87h7, the session types at `protocol::` only: they were, and the
  linear `Hint` and `Hinted` are at `linear::` now (no other path).
- F-6a-06's verdict: `Owner` and `Described` stay at the root (the root
  error's `describe` returns `Described`; moving them under `linear`
  would make the root's API name the suite), `StepFault` and `Backwards`
  stay (the verdict rejected moving them).

## The net

- **The gate** (capped, cores 4 to 11): passed, 1 380 tests, clippy on
  the workspace and on the core crate alone, both `cargo hack` runs,
  the ratchet within every ceiling, on the final head after the
  review's fixes. Two runs failed first and were fixed in their
  commits: the guide's and the manual's copy of the crate's engine
  example wrapped at another width than the doctest
  (`rust_examples_are_doctests`), and `with_reflexivity` unused without
  `sat` once crate-private.
- **`cargo hack check --feature-powerset --depth 2 --tests -p deduxit`**
  (test imports changed): clean on the final head, after `prove_goal`'s
  re-export took the gate `any(all(test, feature = "parse"), feature =
  "interactive")` (unused in a test build without `parse` before).
- **`RUSTFLAGS="-W unreachable_pub -W unnameable_types"`**: clean.
- **rustdoc** with warnings denied, public and private items: clean
  (three links fixed, one to the now crate-private `Options::method`).
- **The target sets** (cores 2 and 3): `bench/targets/87h8.csv` against
  `86.csv`: no verdict differs, 0 of the 145 problems both decide alike
  differ in a counter; `net-87h8.csv` against `net-86.csv`: 0 of 64.
- **The ratchet's search journeys** (the planning session asked, since
  the front door moved): the ratchet run at the base (`nssopmrw`, in a
  workspace of its own) against the gate's at the head, instructions:
  every `search-*` journey within 0.07 % (`search-wide-m2-256` +0.063 %,
  `search-qbf-20-2` −0.001 %, `search-chain-128` −0.002 %,
  `search-chain-64-intuitionistic` +0.006 %, `race-set-up` +0.000 %);
  the code moved, it did not change. Elsewhere at most ±0.45 % but
  `lambda-inhabit` −1.05 %, layout noise of a crate whose modules moved;
  every journey within its ceiling, and none lowered here.
- **`breaks 0.8.0`**: run (26 910 lines, the whole 0.9.0 cycle). This
  step's part, from the rustdoc JSON of `nssopmrw` and the head compared
  item by item (each item by its one path, its methods, fields,
  variants and trait impls):
  - gone or crate-private: `linear::lltp::{DOT, HYPHEN}`,
    `linear::search::engine_for`, `ordinary::equality::with_reflexivity`,
    `rules::{Associativity, Discipline, Fixity}`, `ParseError::reserved`,
    `ordinary::Options::method`; the modules `linear::{sequents,
    fragment, occurrences, proofs}` and their leaves;
  - moved (one path each; the rows of the migration table): every item
    of those modules to `linear::`, `linear::proofs::cut` to
    `linear::cut`, the nets' types to `linear::nets::` alone, the front
    door's items to `linear::` alone, `limits::{Limits, Phase, Progress,
    Reason, Refusal}` and `settings::{Clock, Settings}` to the root alone,
    `rules::{Closed, Hint, Hinted}` to `ordinary::natural::` (new
    module);
  - changed signatures: `linear::search::race` (no thread count),
    `Proof::with_instances` (`&Instances`),
    `ordinary::Derivation::sequent` (a `Sequent`), `Reason::{PathLength,
    ModelSize, KripkeSize}` (`#[non_exhaustive]`), `ordinary::Outcome`'s
    and `modal::Outcome`'s fields (private, read by the new accessors);
  - added: `Eq`/`PartialEq` on `linear::{Proof, Forest, Formulas}`,
    `linear::nets::ProofStructure`, `{ordinary, modal}::{Formulas,
    Sequent}`, `linear::{lltp, mist}::Problem`, `families::Instance`;
    `ProofStructure::sorted_links`, `ordinary::Derivation::sides`,
    `ordinary::Outcome::with_countermodel`, the outcomes' accessors.

  Nothing else: every line is a part of P20, P21, F-arch-09 or the
  earlier steps' notes the brief gave this step.
- **The marked ones** (`core.md`), counted again on the head's rustdoc
  JSON with every feature: 264 marked (269 at the base: `rules::
  {Associativity, Discipline, Fixity}` went private, and the two
  outcomes have no public field now), 19 closed enums at both, no
  struct with a public field unmarked.
- **The fuzz targets build** (`nix develop .#fuzz -c cargo check
  --manifest-path fuzz/Cargo.toml --bins`).
- **Nix checks** under the machine lock: `manual`, `manual-links`,
  `web-wasm-tests`, `doc` and `doc-private` built (the full flake check
  is the planning session's, on GitHub's runners).

## The reviewer

`fresh-reviewer` on Opus at `high`, once, on the five changes, from the
brief and the diffs. No behaviour change: it checked `race`'s count for
every `Jobs` value and caller, `Derivation::sequent` in the command's
`image_untied` (every derivation there passed `closed` already),
`solver_model`'s second check of the model (deterministic, the same
limits, no stop, so it cannot refuse what the first passed), the
`into_sequent` moves, each equality's fields (`partner`, `live`,
`literals`, the graph and skeleton are functions of the compared ones;
`Formulas` compares the tables without the printer's cache), the JSON of
`ParseError`, and walked the rustdoc JSON (559 items, none at two
paths) and the reachability lints. Five faults of text, all fixed in the
change they belong to:
1. The migration table's rows of 87h5 named targets this step made
   private (`linear::proofs::ProofNode`, `linear::sequents::node::Node`,
   `linear::occurrences::Position`, …): they name `linear::…` now.
2. The rustdoc named dead paths in text: `limits`' table of long calls
   (`search::prove_within`, `proofs::cut::step`), `Reason`'s links
   (`search::Options::copies`), `Settings`' doc: `linear::…` now.
3. `axiom_count`'s doc said `Derivation::sequent` gives id lists: it is
   `sides()`.
4. `core.md`'s list of marked types still had `rules::{Closed, Hint,
   Hinted}`: `ordinary::natural::…` now.
5. `ordinary::natural` was public with no public item in a build with
   `serialize` but not `interactive` and `parse` (core.md: no public
   module without public items): it is public only with all three, a
   private module otherwise.
Outside this chain it noted that the guide (`reference.md`, from
2026-11-14) names an `outcome.model` that no type has; left for 87k1.

## What the next steps must know

- **One path per item is now a rule** (`core.md`, "One path per public
  item"): a new item of a suite goes into a `pub(crate)` module and is
  re-exported at the suite's root or in its one named module; a shared
  item re-exported at the root is defined in a `pub(crate)` file. A
  re-export through `pub(crate) use` cannot be made `pub` again
  (E0364), so a root re-export names the defining module.
- **The crate's own code still names the private paths**
  (`crate::linear::proofs::…`, `crate::linear::search::Options`): they
  stay valid inside the crate, and nothing outside sees them.
- **87i1 and 87k1**: the manual's and the guide's examples use
  `linear::{…}` for the front door and `linear::nets::…` for nets; the
  command's own imports were rewritten the same way.
- **87j1 (features)**: `ordinary::natural` is behind `serialize`, its
  search behind `interactive` and `parse`, as `rules` was.
- **A rewriter** of `use` trees and `deduxit::`/`crate::` paths was
  written for this step (outside the repository); the merge of `use`
  lines must not cross a `#[cfg]` line, which the first version did.
