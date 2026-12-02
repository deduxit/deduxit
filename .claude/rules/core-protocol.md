---
paths:
  - "core/src/protocol/**"
---

# deduxit core: the suites' protocol

Loaded, beside `core.md`, when a file of `core/src/protocol/` is read or
changed: what each suite offers as data (kinds, operations, promises)
and the functions that read, summarize, run and check them over JSON.
The design is `plan/notes/63g-design.md` (sections 3 and 11); the
workspace graph builds on it.

- **Layout.** `mod.rs`: the types (`Kind`, `Operation`, `Parameter`,
  `Promise`, `Call`, `Produced`, `Limit`, `Check`, `Part`, `Status`,
  `Verdict`) with their constructors, the trait `Suite`, the free
  front doors over `Registry::all()` (`suites`, `shared`, `operation`,
  `kind`, `read`, `summary`, `run`, `check`, `statement`, `catalogue`),
  the promises and the shared lists of settings keys; `registry.rs` the
  `Registry` value (0.9.0, P14): the one list of suites, in the page's
  order (ordinary, linear, modal, lambda, rules; `ALL`), and the lookups
  over it; `linear.rs`, `ordinary.rs`, `rules.rs`, `modal.rs`,
  `lambda.rs` one suite each, public modules since 0.9.0 (P25): the
  suite's type with `only`, a constant per operation, a private `kind`
  module of its kinds; `shared.rs` the renderings no suite owns
  (`drawing`, `text`, `certificate`, `term`), never stored, and the
  export's `Format` with its two lists (`TEXT_FORMATS`,
  `DRAWN_FORMATS`, each gated by the features); `session/` step-by-step
  proving over JSON (below). The feature `protocol`
  needs `serde`, `parse` and `interactive` and brings `serde_json`,
  since values cross as JSON text; the renderings' operations are behind
  `svg` and `rocq`, a format behind `latex` or `typst`.
- **A value is a document with its `version`** where its kind's form is
  a wire form, and a statement is the sequent's document with `logic`
  (ordinary) or `mode` (linear) beside its keys (`#[serde(flatten)]`),
  which the sequent's reader ignores, so it raises no level. A linear
  statement may hold an intuitionistic sequent's document (told by
  `hypotheses`); what the protocol writes is one-sided. The protocol's
  own forms (`rules.sequent`, `ordinary.interpolant`, the renderings)
  carry no `version`. `Kind::form` names the entry of the manual's
  schema (`docs/src/wire.schema.json`) the value matches.
- **`reads` is a cache key**: the workspace keeps a run for the
  settings an operation reads, so a key missing from `reads` is a wrong
  answer from the cache, and a key too many only a miss. List every key
  the called functions read, the readers' `limits.occurrences` and
  `limits.terms` included; a key that names an object (`search`) stands
  for all its keys. When an operation's code comes to read another key,
  add it. The time limits are no part of it: a stop leaves no output.
  An ordinary decision, interpolation and resolution read `search` (the
  embedding's options) and the four bounds under `ordinary`
  (`DECIDE_READS`, `RESOLVE_READS`), never `ordinary.translation` or
  `ordinary.method`, which are their parameters (`deciding` clears
  them); `the_names_list_every_operation_and_kind_once` holds every key to a key of
  `Settings::default()`'s JSON.
  A check runs its operations under the call's settings, so its result
  depends on what they read.
- **The check of `decides` re-checks the outcome's evidence**: a
  derivation, a Kripke countermodel, a finite structure, a Kripke model
  with growing domains (`kripke`), each by its own check; only an
  outcome with none of them is `Recorded`. The evidence is held to the
  input first (part `sequent`, `of_input`: each side a multiset of
  formulas, compared as ids after `ordinary::transfer::ids_in` copies
  the evidence's sides into a copy of the input's arena, since texts
  differ where a printer names a binder apart from an eigenvariable of
  the derivation's arena, `∀a_1`; the hypotheses allowed any of the
  equality axioms the decision adds, `⊥` for an empty right side
  outside classical logic), and a derivation's own logic must prove in
  the input's (`proves_in`: an LK derivation claimed intuitionistic
  passed its own check), since a workspace file can claim any output for
  a search and the evidence names its own sequent and logic.
  `linear.prove` and `modal.decide` hold theirs the same way (part
  `sequent`): the proof's or refutation's sequent written as the input's,
  not of a goal, in the input's mode; the modal outcome's sequent written
  as the input's, in its system.
- **A check never calls a fault what a bound left open**: a promise
  between two verdicts (`same_verdict`) with one side unknown is `Open`,
  the decided side `Held`; only two decided verdicts that differ fail.
  `protocol::check` hands the caller's stop to the runs it asks for
  (one stop through a `RefCell`, since the check's own work and its runs
  take turns).
- **An interpolant is held to its input**: reading its value checks that
  each half holds the formula where it belongs (last right of ⊢ in the
  first, first left of ⊢ in the second, the same text as `formula`) and
  is claimed in its logic, so no check indexes past an end; the check of
  `interpolates` compares the halves with the input's parts by the
  partition (`halves_fit`, as multisets of formulas' texts) before the
  atoms and the two decisions.
- **An input of several kinds is told by its keys** (`input` in each
  suite: `verdict` an outcome, `history` a session, `links` a net,
  `vertices` a net with boxes), since a `Call` carries values and not
  their kinds; the kind found must be one the operation's `from` lists
  (`takes`), and a linear outcome, which the proof's reader takes too,
  is no `linear.proof` (`proof_of`).
- **An ordinary outcome valid by a clausal proof has no reader** (its
  counts hold no proof): `summary` (`outcome_verdict`) and the check of
  `decides` read its keys alone, `logic` among them so that a linear
  outcome is refused; every other ordinary outcome goes through its
  reader, and that check is `Recorded`. A check
  of a refutation the checker calls uncertified (an exhausted search) is
  `Recorded` too.
- **A check's errors**: kind `invalid` or `defect` is `Failed`, `limit`
  or `stopped` is `Open`, any other is returned (`ordinary::checked`).
  A check that needs a search asks for it through `Ask`, so a caller
  with a cache answers it from there; `protocol::check` runs it
  directly.
- **The registry is written once** (`Registry::made`): the names of the
  suites, of the suites with a statement, of every operation and kind
  (the suites' in order, then the shared) are read off the suites and
  kept for the program's life, once per distinct list (`kept`: an
  `UnknownName` borrows them `'static`), so no list can drift from the
  suites (0.8.0's `KINDS` named no lambda kind). `Registry::new` refuses
  two suites, operations or kinds of one name (`InvalidOption`, key
  `suites`). A workspace holds its registry (`core-workspace.md`), and
  `Registry::check` asks its runs of the same registry.
- **`Suite` is open** (the design's choice, F-arch-10): an outside suite
  makes its statics with `Kind::new`, `Operation::new`,
  `Parameter::new`, `Promise::new`, answers `Produced::new` and
  `Check::whole`/`Check::of`; `an_outside_suite_joins_a_registry` runs
  one through a registry and a workspace. A method added to `Suite`
  needs a default body. `parameter` and `statement` are the statement's
  (`None` and an `InvalidOption` key `suite` by default, as `rules`
  keeps them).
- **No new error code**: an unknown operation, kind, format or half is
  `UnknownName` (its `known` lists are the registry's), a call with
  another number of inputs or bad parameters `InvalidOption` (keys
  `inputs`, `parameters`, `logic`, `goal`, `which`), a value of another
  form `Json`.
- **`linear.goal`** builds the goal's sequent from the session's arena
  (`Sequent::from_parts`, then `optimize`), its inputs first with
  `antecedents` their number in an intuitionistic mode, so that the
  reading takes the sides as they were; a goal holding instances of
  quantified formulas (members past the forest) is refused.
- **A run is a function of its key only on one thread**
  (`Settings::deterministic`); the tests run under it.
- **The modal suite** (`modal.rs`): a statement is the modal sequent's
  document with `system` (and `text`), which `protocol::statement("modal",
  text, system, …)` makes; `modal.decide` is `modal::decide_within`
  (its `Limit` from the outcome's `Reason`), `modal.derivation` the valid
  outcome's `rules::Derivation` (`NoDerivation` otherwise), checked in
  `modal::calculus(system)` under `proves`; `modal.draw` the
  countermodel's drawing or the derivation's tree, `modal.export` the
  tree in LaTeX or Typst (no text format: the library writes no text of
  a calculus given as data; the command's node lines are its own);
  `modal.countermodel` the outcome's model as a `modal.model`
  (`kripke_model`, `InvalidOption` key `inputs` where it has none);
  `modal.evaluate` (a statement and a model, parameter `world`) the
  protocol's own `modal_evaluation`, `frame` (condition and worlds) where
  the arrows fail the system, else `holds`, `failing` and `values`;
  `modal.calculus` the system's rule file, which step 66 starts sessions
  from. The check of
  `decides` is `Outcome::check` (`Recorded` for a not-valid outcome
  whose model was too large to check, `None` for an unknown). Its
  kinds' forms are the schema's `modal_statement` and `modal_outcome`.
- **The normal forms** (`ordinary.nnf`, `cnf`, `dnf`, `tseitin`,
  `plaisted_greenbaum`) take a classical statement to a classical
  statement (`InvalidOption` key `logic` otherwise), instant, reading
  the sizes, `limits.work`, `limits.memory_bytes` and
  `limits.form_occurrences`. Each check fails part `logic` first for an
  output claimed in another logic (`a ∨ ¬a` claimed intuitionistically
  is no normal form of the classical one). The check of `equivalent` holds the given
  output to the input (`normal::NormalForm::claims` copies the input into
  the output's arena); the check of `equisatisfiable` makes the form
  again, since the output carries no definitions, compares the texts
  (part `form`), then decides the remade form's claims (`extends`,
  `restricts`). Each claim is asked as `ordinary.decide` with `{"method":
  "sat"}` where the build has `sat`, so a cache that answers it holds the
  clausal proof's verdict.
- **`ordinary.resolve`** (a classical statement to `ordinary.resolution`,
  the `resolve --format json` document, form `clause_resolution`):
  parameters `method`, `form` (cnf, tseitin, plaisted-greenbaum),
  `clauses`, `steps` (bounds, `null` for none). The check of `decides`
  makes the clauses again from the input without the normal form's
  check (`normal::rewrite`), compares them (part `clauses`), then checks
  the refutation (read through the level-22 reader) or the model.
- **`ordinary.resolve` at first order** (feature `sat`): a first-order
  statement takes `first_order::resolve` (parameters: saturation and the
  default form only, else `InvalidOption` key `parameters`); its output
  is the level-29 document, which `summary` and the check tell from the
  propositional one by its parsed top-level key `clausal`
  (`first_order_document`; a substring once sent an atom named
  `clausal` to the wrong reader). A given `□` is a refutation of no
  step there too. The check makes
  the clauses again (`first_order::clauses_of`), compares their texts
  (part `clauses`), replays each step by `Clauses::infer` comparing its
  clause's and unifier's texts (part `refutation`, ending at `□`), and
  holds a derivation to the input and checks it. A saturated output is
  `Limit` `incomplete`. The replay asks the stop at each step and a stop
  leaves part `refutation` `Open`: a workspace's run has no clock
  (F-8-12); a binding cut at 4 096 bytes matches the document's whole
  one (`same_bindings`).
- **`ordinary.instances`** (feature `sat`; a classical statement to
  `ordinary.instances`, the `herbrand --format json` document, form
  `herbrand`): parameter `depth` (`null` for none); its `Limit` is the
  reason's name and setting, as `limit_of` gives them (`witness_depth`
  at the depth, `incomplete` over a finite universe). The check of `decides` reads
  the document's `derivation` (with `version` added) through the
  derivation's reader, holds its sequent to the input's (part
  `sequent`, formulas' texts as multisets) and checks it; an unknown is
  `None`, a valid one without a derivation `Recorded`.
- **The lambda suite** (`lambda.rs`): a `lambda.term` is a statement,
  the term's document (form `typed_term`) with `text`, which
  `protocol::statement("lambda", text, calculus, …)` makes; a type is an
  `ordinary.sequent` claimed in intuitionistic logic (`InvalidOption`
  key `logic` otherwise), its formulas left of `⊢` the free variables.
  `lambda.check` writes the term's document with `typing` and
  `judgement` (form `lambda_typing`, the record `term check` writes
  less `deduxit` and `verdict`); its check of `well_typed` compares the
  output's term with the input's and its `typing` with the checker's.
  `lambda.inhabit` and `lambda.enumerate` write the level-24 documents;
  their checks read each term, check it and hold it to the type with
  `lambda::has_type`; an `empty` answer is `Recorded` (its countermodel
  was checked by the engine, or LJT's search was exhaustive).
  A `lambda.term` may be untyped (`protocol::statement("lambda", text,
  "untyped", …)`, level 30). `lambda.reduce` (parameters the serde
  form of `lambda::ReduceOptions`: `strategy`, `steps`, `nodes`) writes
  the level-32 `lambda.reduction`; its check of `reduces` reduces again
  under the call's parameters and compares the documents, the stored one
  as this build writes it (`written_now`: a 0.8.0 reduction, at level 30
  with `normal_order`, is the same reduction).
  `lambda.infer` writes the term typed at its principal type as a
  `lambda.term` (so `lambda.check` and `lambda.draw` take it); its check
  of `principal` checks the output and infers again. `lambda.render`
  writes a `lambda.term` to the shared kind `term` (`term_value`, as
  `linear.term` and `ordinary.term`), reading `CHECK_READS`; the stored
  forms of an inhabitation and a reduction keep no `text` or `judgement`
  (adding them would make a stored value depend on `lambda`, a key their
  `reads` do not list, and break the check of `reduces`, F-8-09's
  verdict), so the web module renders each listed term through it.
- **`ordinary.draw`, `export` and `certificate` hold the derivation to
  `limits.derivation_bytes`** (`drawable`, by
  `ordinary::Derivation::drawn_bytes`): a decided outcome's derivation
  is built within the memory bound whatever its drawn size, so the bound
  their `reads` list is applied here, where nothing upstream applies it
  (`a_drawing_past_the_derivation_bound_is_refused`).
- **Models**: `ordinary.draw` and `ordinary.certificate`
  take an outcome with a `structure` or a `kripke` model (the
  export functions of each), and `ordinary.export` takes an outcome
  with any countermodel, propositional or first-order (`from` gained
  `ordinary.outcome`), writing it as text (its `Display`, after its
  check), a LaTeX or a Typst table (`model_table`). `modal.export`
  writes the tree alone; the modal model's table has no operation.
- **Each operation and kind of this crate carries its own functions**
  (0.9.0, P25): an `Operation` its `runner`, its `checker` (`None`:
  nothing to check, `Status::None`) and the `kinds` of its suite it
  takes or makes, a `Kind` its `reader`, all crate-private and skipped
  by serde; `Operation::new` and `Kind::new` leave them empty, so an
  outside suite runs through its own trait methods. A built-in suite's
  `Suite::run`, `check` and `summary` are `Offered`'s, which find the
  operation or kind among those offered and call its function, so no
  function names every operation and a registry of suites made with
  `only` links only their operations' code. That is what the web module
  is built on: the page's registry took 164 KB off it at gzip (87j2's
  report). A `match` on an operation's name in a suite would undo it.
- **`only` and the kinds it offers**: `Ordinary::only(&[…])` (and its
  kin) is a `const fn` that panics, at compile time in a `static`, on an
  operation of another suite or one without a runner; its kinds are the
  ones its operations' `kinds` name, in that order, made at the first
  ask and kept for the program (`Offered::kinds`, a `OnceLock`); the
  suite with every operation keeps `KINDS` in its own order. A kind of
  another suite an operation names (`modal.calculus` makes a
  `rules.calculus`) is that suite's, so it is not among them. A check
  that asks for an operation needs it in the registry: `ordinary.translate`
  asks `ordinary.decide`, `ordinary.embed` `linear.prove`.
- **`Workspace::in_registry` names every field**: `..Self::default()`
  would build `Registry::all()` and link every operation into a program
  that names its own registry (the web module did, until 87j2).
- **Adding an operation**: a constant of the suite's module with its
  runner, its checker and its kinds, its place in the suite's
  `OPERATIONS`, a schema entry for a new kind's form (a new kind: a
  constant in `kind` with its reader, in `KINDS`), the manual's chapter
  (`docs/src/protocol.md`), and a test. A new suite: a public module
  here with its type, `only` and its constants, `Suite` implemented
  over `Offered` (`parameter` and `statement` if it reads text), one
  entry in `registry.rs`'s `ALL` in the page's order, a row of the web
  module's `served`, and the web module's registry (`web/src/shared.rs`)
  if the page runs it.
- **An input of several linear kinds is told by
  `linear::Document::form_of`** (0.9.0, F-8-16), the keys' one table:
  `input` and `net_of` pick the reader by it as their probes did and
  read any other form as a proof or a structure, so the errors of a
  wrong input stay 0.8.0's, the probe's form name too (`linear value`,
  `proof structure`; `a_wrong_linear_input_gets_the_proof_s_error`).
  Reading by `Document::read` instead would answer another reader's
  error (a sequent's for `{"version": 1}`), the fresh review's finding.
- **Step-by-step proving is the trait `Session`** (`session/`, 0.9.0,
  P14, F-arch-12): `start`, `view`, `candidates`, `apply`, `undo`,
  `close`, `hint` over a session's document and `&Settings`, offered by
  `Suite::session` (default `None`) and `Registry::session`, which
  refuses a suite without one (`InvalidOption` key `suite`). `mod.rs`
  holds the trait, `SessionError` and the forms the three share
  (`Changed`, `{"session", "view", …}`; `Judged`, a candidate; `Automatic`,
  the invertible run's `inverted` and `inverted_refused`; `inverting`,
  the smaller of the memory and derivation bounds); `linear.rs`,
  `ordinary.rs`, `rules.rs` one session each, with the suite's further
  calls as inherent methods of its public unit type. The forms are the
  web module's as they stood at 0.8.0 (moved, the bindings' tests
  running them), but the views' `finished`, which was `complete` in the
  linear and the ordinary view: a key of an answer, no stored form, so
  no wire level. A new session's view keeps the shared keys (`layout`,
  `finished`, `steps`, `goals` with `goal`, `inferences`).
- **A session's error keeps the session's formulas** (`SessionError`):
  the linear session describes its step errors with the session as
  `Owner` (`SessionError::described`), so the web page's message names
  formulas; `written()` is that JSON, `error()` the plain error. A
  document a call reads beside the session (a step, a place, a rule
  file's statement) is `Error::json` with its form's name (`step`,
  `place`, `statement`, `positions`).
- **The stop reaches every long step**: `start` and `apply` invert with
  `invert_all_within`/`invert_within`, `close`, `hint`, `fill` and
  `close_all` search with it, and `close` checks a refutation with it;
  a rule file's `start` and `apply` run nothing long and ignore it.
