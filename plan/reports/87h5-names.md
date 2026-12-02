# Step 87h5: names (report)

Run on 2026-12-02 by one session on Opus 5.5 at `high`, in the workspace
`../deduxit-wt-step-fixup-45-1f3d3d`, from `plan/87-refactor.md` (87h5,
wave H, after 87h2, 87h3 and 87h4, no panel, renames) and the briefs
`plan/notes/briefs-87/common.md` and `87h5.md`, alone on cores 4 to 15
(`MemoryMax=16G`, twelve jobs and test threads). The chain began on
`pqnumsov/0` (`6de8ca24`, `ci/step-87h3@origin`; a race left `pqnumsov`
divergent for a minute, and the planning session kept that side) and is
on main's `yqzpwwyu` (87h3 with a formatting fix of
`core/tests/engines.rs`). Part P13 of the signed proposal, the author's answers that widen
it (rename anything a new name makes clearer; the linear suite's `Term`
and `TermId` become `Node` and `NodeId`), and the findings F-1a-05,
F-4e-01, F-4f-06, F-4a-13, F-5a-06 and F-7a-03, each read with its
verdict.

## What landed

Six changes, then this report:

- **`ynnspmvn` Rename the linear suite's `Term` and `TermId` to `Node`
  and `NodeId`** (section 13, answered): a linear formula's node has
  the name the ordinary and modal arenas give theirs, with `node`,
  `nodes` and `operands` for `term`, `terms` and `subterms` on
  `Sequent`, `Formulas`, `Forest` and the node (`operands` as
  `lambda::Node::operands`; the crate-private pair is `operand_pair`),
  and the module `linear::sequents::term` is `node`. A linear proof's
  node, which held the name, is **`ProofNode`** (`ProofNodeId`): it is
  one rule applied in a proof, and every other suite's `Node` is a node
  of a formula or a term, so the word alone no longer tells a proof's
  apart; `Step` is the session's, `Inference` the derivation's and
  `Rule` the rule's own, so the plain compound is the one free and
  clear name. Three files that hold both an ordinary and a linear node
  name the linear one `Linear` by alias (`ordinary/translate.rs`,
  `notation`, the Rocq library's table); `fo_terms` keeps its name (its
  values are terms). JSON keys are unchanged (`terms`, `nodes`).
- **`swqozlmr` Name the verbs alike across the suites** (F-1a-05's
  verbs, F-4e-01, F-4f-06, F-4a-13): `linear::Sequent::atom(name)`, the
  lookup, is `find_atom` (`atom(name)` makes an atom in every suite's
  `Formulas`); `is_complete` is `is_finished` on the linear and the
  ordinary session (the command's `Driven` trait follows), the linear
  session's `proof(&limits, stop)` is `finished`, the rule-file
  session's `goals()` an iterator, `goal(id)` a `Result` (`StepFault::
  NoGoal` for a foreign id, open or closed node as before), `members`
  likewise, and `derivation_goals` is `derivation_ids`; the four
  transformation pairs are `X` and `X_within` (`compare`, `herbrand`,
  `interpolate`, `normalize`), as `prove` and `decide`. The rule-file
  session's `undo` keeps `Option<Undone>`, as F-4e-01's verdict says: a
  forward step taken back reopens no goal. The fuzz targets follow.
- **`uxqtykwn` Rename the linear `Side` to `Position`** (F-1a-05):
  `Input` and `Output` are positions, the word `Reading::position` and
  every text use, and `ordinary::Side` (`Left`, `Right`) keeps its name.
  The two `Sign`s stay: each is the usual word in its suite (a literal's
  sign, a tableau's sign), and they never meet in one signature.
- **`szxlwolz` Say the quoted keyword's hint in the command's words**:
  "a keyword stays a keyword in quotes: choose another name", in place
  of fixup-47's sentence about symbols, which only the web page makes.
- **`nyvzxsvs` Read every named value by the library's one name, in
  kebab case** (P13's JSON row, F-5a-06, F-7a-03): below.
- **`plrvrzyr` Bless the behaviour lock**: `prove --help` and `interact
  --help` list `--structural`'s values in the library's order and
  `--fragment`'s in kebab case, the first-order ones among them; `term
  reduce --format json` writes `normal-order` at level 32.

Every rename is a row of the changelog's migration table (25 rows), and
the changelog's "What breaks" has two bullets for the JSON names and the
flags.

## The JSON names

- **Which names**: the values a user types or picks by name, that is
  every enum with a public `NAMES` that a flag or a settings key reads.
  Of those only `lambda::Calculus` (`untyped_linear`, `untyped_affine`,
  `system_f`, `system_f_linear`, `system_f_affine`) and `Strategy`
  (`normal_order`, `applicative_order`) were snake case, as the brief
  says; they are kebab case now in `NAMES`, `name()`, `FromStr` and serde.
  Tags of tagged forms (`kind`, `fault`, `event`), verdicts
  (`not_valid`) and error codes stay snake case like the keys: they are
  the form's grammar, not names a user types, P12 kept the codes so,
  and the web client reads about 30 of them (the planning session's
  decision, recorded in `core-sequents.md`'s decisions).
- **The wire**: a term whose calculus has a `-` and every reduction are
  written at level 32 (`wire::RELEASE_0_9`, its doc and the module's
  table); 31 is written by nothing now (`POLYMORPHIC` went, as 10 has no
  constant), `UNTYPED` stays 30 for `untyped`. The old spelling is a
  serde `alias` on each variant, so a document below 32 reads (the
  idiom for a renamed variant; the alias reads the old word at any level,
  which costs nothing and is what a settings file would need, though no
  settings key holds a calculus or a strategy). `wire.schema.json` and
  `core/tests/stability.rs`'s `the_calculi_and_strategies_of_before_read`
  (a 0.8.0 term of `system_f` at level 31 reads and writes back as
  `system-f` at 32; `applicative_order` reads) pin it.
- **One name per value** (`core.md`): `Schedule`, `IllSyntax`,
  `view::Layout`, `view::Structural`, `ClassicalSides`, `Compact`,
  `MathFont` and `rocq::Kernel` gained `NAMES`, `name()`, `FromStr`
  (through `name::named`) and `ALL` where they had none;
  `every_named_value_has_one_name` (`core/tests/serialize.rs`) holds the
  nineteen types the command reads to `ALL` and `NAMES` in one order,
  `name`, `FromStr` and the JSON form one word, kebab case.
- **The command** (F-7a-03): the 19 mirror enums and their `From`
  impls are gone; a flag reads `named::<T>(T::NAMES, T_HELP)`, a
  `PossibleValuesParser` over the library's names mapped through
  `FromStr`, with the command's words per name in the library's order
  (`--help` keeps its words; the possible values follow the library's
  order, which moves `--structural`'s and the term commands'
  `--calculus` lists, `simple` no longer first: departs from the plan's
  "every output but the names", an order the library's names bring). `--fragment`
  reads `Fragment::NAMES` in kebab case (`mll-with-units`, and the
  first-order fragments the settings key could already hold), in any
  case, the JSON's spelling and `mll-units` as aliases (F-7a-03's
  `--fragment "MLL with units"` reads now). The value enums left
  (`Format`, `SequentFormat`, `InputFormat`, `CoresArg`, `Tree`,
  `ClausesArg`, `ProofFormatArg`, `AnswerFormat`) are the command's own
  choices. `cli.md` says so.

## Names the earlier steps left to this one

Each decided, the reason given:

- **Kept**: `terms::{FoTerm, FoTermId, Symbol, Args}` (87g2): `terms::Term`
  would meet `lambda::Term` and `rules::Term` in one `use` list, and the
  `Fo` says which terms these are; `lambda::ShownType` (as
  `rules::Shown`), `lambda::Parts` (what `Term::from_parts` takes),
  `ordinary::Rule::STEPS` and `Rule::spellings` (87h2, each says what it
  holds); `fo_terms` (87h2: the arena's first-order terms, and with the
  formula nodes called nodes now, "terms" is unambiguous); `RefusedStep`
  (87h4); `Decider`, `Found`, `Search::Given`, `Counter::WORK_ONLY`,
  `Error::GoalBelowQuantifier`, `Outcome::is_checked` (87h3, each reads
  as what it is; `is_checked` as `NormalForm::is_checked`);
  `ProofStructure::is_complete` (every literal linked, a property of a
  linking, not a session's end); the error variants (87h4 named them
  after their codes; `Check` and `Refutation` have several codes by
  their content).
- **Renamed**: `linear::Side` to `Position` (above).
- **The quoted keyword's hint**: reworded (above).

## What the web client must change when it moves its pin

Nothing it reads breaks (grep of `../deduxit.github.io/src`, read only):
it names the calculi `simple`, `linear` and `affine` (one word, so
unchanged), runs no reduction, and reads no `Term`/`Node` type or
renamed call; the JSON keys and the tags it reads (`not_valid`,
`recursion_limit`, `one_sided`, the fragments' names) are unchanged.
When it offers System F or the untyped calculi it passes `system-f`,
`untyped-linear` and so on, and a stored document of 0.8.0 with
`system_f` still reads.

## The net

- **The gate** (`gate`, capped on cores 4 to 15, `MemoryMax=16G`):
  passed on the chain before the review's fixes and again on the head
  (`plrvrzyr`): Clippy (the workspace, then the core crate without
  `parallel`), the tests, the behaviour lock among them, both `cargo
  hack` runs and the ratchet. Every journey within its ceiling; the
  counts did not move with this step (`search-qbf-20-2` 487 895 581,
  12 instructions over 87h3's head; `lambda-check` +1.74 % and
  `lambda-reduce` +1.14 % over their ceilings are 87h2's iterator walk,
  as its report says; `session-rules` −0.07 %, its goals now an iterator
  where it collected a `Vec`). The cache model's misses moved on
  `ordinary-ljt` and `session-rules`, no failure.
- `cargo hack check --feature-powerset --depth 2 --tests -p deduxit`
  (test files' imports changed): passed, `-D warnings`.
- **The fuzz targets build** (`nix develop .#fuzz -c cargo check
  --manifest-path fuzz/Cargo.toml --bins`): passed, after `json_session`
  and `session_steps` took `is_finished` and `finished`.
- **Nix checks** under the machine lock: `manual`, `manual-links`,
  `web-wasm-tests`, `doc`, `doc-private` on the chain before the fixes,
  and `wire-schema`, `manual`, `manual-links`, `doc`, `doc-private` again
  on the head: all passed. `cargo doc` with `-D warnings` (private items
  too) found three links the renames left (`Self::proof`,
  `Sequent::term`, a redundant `FromStr` target), fixed before.
- **The target sets** (cores 2 and 3, the planning session told):
  `bench/targets/87h5.csv` against `86.csv`: no verdict differs and
  none of the 145 rows decided alike on one thread differs in a counter
  (against `87h3.csv` the same); `net-87h5.csv` against `net-86.csv`:
  no verdict and none of the 64 rows' counters.
- **`breaks 0.8.0`**: below.

## The fresh review

`fresh-reviewer` on Opus at `high`, once, on the chain before the fixes
below. Seven findings, each answered:

1. **A 0.8.0 reduction failed its `reduces` check** (the check compared
   the whole document, `version` 30 and `normal_order` included): the
   stored output is compared as this build writes it (`written_now`,
   `protocol/lambda.rs`), pinned in `protocol/tests.rs`
   (`an_untyped_term_is_reduced_and_typed_at_its_principal_type`).
2. **A workspace naming `applicative-order` in a recipe stayed at level
   19**, which a 0.8.0 reader would take and refuse at a run: such a
   workspace is written at 32 (`holds_new_names`, `workspace/form.rs`),
   pinned by `a_strategy_s_new_name_raises_the_level`.
3. **`core/tests/wire/level-32.txt` had no lambda document**: a term of
   System F joined it, read by `the_thirty_second_level_reads`.
4. **Stale levels** in the schema's descriptions, the guide, and
   `core-protocol.md`, `core-lambda.md`, `core-sequents.md`: corrected.
5. **`core.md`'s naming rule overclaimed** (fragments, engines and
   systems are names of another kind): reworded.
6. **Two private doc links** named the short form where the shim is the
   long one's: corrected.
7. **`term --help` lists the calculi in the library's order**: kept, and
   said above; the migration table's count corrected to 25.

The fixes are folded into the commits they belong to (`swqozlmr`,
`nyvzxsvs`).

## `breaks 0.8.0`

Run on the chain before the review's fixes (exit 0; 13 448 lines, the
rest other steps' of part 2). What it shows of this step, each a row of
the migration table:

- cargo-semver-checks: `enum_missing` `linear::Term` (at its three
  paths), `linear::proofs::Node`, `linear::Side` (three paths);
  `struct_missing` `linear::TermId` (three paths),
  `linear::proofs::NodeId`, `linear::sequents::term::Atom`;
  `module_missing` `linear::sequents::term` (with `term::Kind`);
  `function_missing` `compare_default`, `herbrand_default`,
  `interpolate_default`, `normalize_default`; `inherent_method_missing`
  the linear session's `proof` and `is_complete`, the ordinary
  session's `is_complete`, `rules::Interactive::derivation_goals`,
  `linear::Sequent::{terms, term, atom}`, `Forest::term`, and the proof
  node's `principal`, `members`, `premises`, `name` (now `ProofNode`'s);
  `function_parameter_count_changed` `normalize`, `compare`, `herbrand`,
  `interpolate` (the short forms took the old names).
- cargo-public-api's diff: the same, and under "Changed" the four
  short forms' signatures; `Calculus::NAMES` and `Strategy::NAMES` keep
  their type with new values; the rule-file session's `goals`, `goal`
  and `members` take new return types; "Added" holds `ProofNode`,
  `Position`, `find_atom`, `is_finished`, `finished`, `derivation_ids`,
  the `_within` forms and the eight types' `ALL`, `NAMES`, `name` and
  `FromStr`.

Nothing it shows of this step falls outside P13, the author's widening
of it (rename where clearer) and section 13's answer.

## Departures and open points

- **The kebab case's reach**, decided by the planning session after the
  work (its answer was queued behind this session's turn): kebab case
  for the values a user types or picks by name, each enum with a public
  `NAMES` that is a flag or settings value; keys, tags, verdicts,
  refutation kinds and error codes stay snake case. The rule is a bullet
  of `core-sequents.md`'s decisions; the target sets ran on cores 2 and
  3 with its leave.
- **`term --help`'s and `--structural`'s possible values follow the
  library's order** (departs from the plan's "every output but the
  names"; the lock pins `--structural`'s, the readme test none).
- The bindings' session views keep their keys `complete` and `finished`
  (87h7's).

## What the next steps must know

- **87h7 (the session over JSON)**: the bindings still write their own
  views of the sessions, with the key `complete` for the linear and the
  ordinary session (`web/src/calls.rs`, `web/src/ordinary.rs`) and
  `finished` for a rule file's (`web/src/rules.rs`); left as they are,
  since a key is the client's and 87h7 makes the session's wire form.
  It should take the library's verbs: `goals`, `goal`, `is_finished`,
  `finished`, `derivation_ids`. The three sessions share those, not their
  addressing (side and position, position, member numbers) nor `undo`'s
  type (`Option<Undone>` in rule files). `close_all` exists on the linear
  session alone (F-4f-06 thought it worth giving the others).
- **87h8 (one path per type)**: `linear::Node` is the formula's node and
  `linear::ProofNode` the proof's, at `linear::` and their modules;
  `linear::Position` is at `linear::` and `linear::occurrences::`.
- **87i1 (the suite under the verb)**: a new flag that names a library
  value takes `named::<T>(T::NAMES, HELP)`, never a mirror enum; the
  `--mode` flag it adds can read `Mode::NAMES` the same way.
- **87j1**: `every_named_value_has_one_name` needs `sat`, `svg` and
  `rocq` (`MathFont`, `Kernel`, `Method`'s `sat`); a feature renamed
  there renames its gate.
- **Tags stay snake case** (`kind`, `fault`, verdicts, codes): a later
  step that wants them kebab is a wire change of its own with the client
  (about 30 places read them).
