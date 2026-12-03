---
paths:
  - "core/**"
---

# deduxit core: the crate, and where its rules are

Loaded when any file under `core/` is read or changed. This file holds what is
true of the whole crate; the invariants of each module are in a file of
their own, which loads beside this one when a file of that module is
read or changed, so a session reads the rules of the code it touches and no others.
A note for the rules goes into the file of its module, one point per
bullet; one that two modules need lives in one file and the other names
it; only what holds for the whole crate goes here.

| file | loads for | what it holds |
|---|---|---|
| `core-sequents.md` | `sequents/`, the first-order terms `terms.rs`, the walk and the printers' table `notation/` and the names `name.rs` at the root, `parse/`, `fragment.rs`, `serialize/`, the parse, serialize, stability, first-order and lock tests | the arena and its order, negation normal form, terms, kinds, binders and predicates, fragments and modes, the parser, the JSON forms of every value |
| `core-forest.md` | `occurrences/` | the occurrence forest (numbering, the bound on its size, literal lists), `OccSet`, the intuitionistic reading, the intuitionistic sequent as written (`IllSequent`) and how outputs are raised, the classical sequent as written (`ClassicalSequent`, `Written`) |
| `core-proofs.md` | `proofs/mod.rs`, `canonical.rs`, `check/`, `oracle.rs`, `cut/` | proof terms and their invariants, the checker: its one pass, its memory bound, its integers, the one-succedent condition; cut elimination on terms |
| `core-derivations.md` | `proofs/derivation/`, `size.rs`, `fmt.rs`, `multiset.rs`, `interactive/`, the root's `view.rs` and `session.rs` | the derivation view, the size estimate, the bounds of `ViewOptions`, the compact view, the two-sided view of a classical derivation (`TwoSided`), the text tree, interactive proving |
| `core-search.md` | `search/mod.rs` and the front door's `interface.rs`, `dispatch.rs`, `engine.rs`, `options.rs` and `outcome.rs`, the root's `memory.rs`, `work.rs`, `additive.rs`, `reference.rs`, `reference_fo.rs`, `refutation/` (the refutations and their checks) but its `saturated.rs` | the front door (`prove_goal`, the crate's engines' interface `BuiltIn`, an outside engine's `Decide` and `prove_with`, the check of every proof and refutation, `Outcome` and `Decider`, `Options`, refutations and their check, the weighted count, the dispatch, where every engine polls its stop), the memory bound, the work count, the additive path, the test-only reference provers, propositional and first-order |
| `core-focus.md` | `search/focus/`, `search/counts.rs`, `search/bias.rs`, `search/generate.rs` | the focused engine, one- and two-sided: the atom bias, dyadic sequents, the copy bound and the memo, the two searches of the default bias, the arena, counts, interchangeable occurrences, the split search, recursion, allocation |
| `core-inverse.md` | `search/inverse/`, `search/refutation/saturated.rs` | the inverse method: rules as terms with holes, what a derived sequent stands for, the evaluation that mirrors the checker, every filter that removes a sequent and why it removes none a proof needs, the tries, its limits and work, and the check of its refutation by a saturated set |
| `core-horn.md` | `search/horn/` | the Horn engine: the shape it reads as a Petri net and why its refutations are sound in every mode, places, classes and dead transitions, the sparse markings, the frontier and the backward search beside it, coverability in affine mode and its trie, the state equation and its exact check, sharing memory and time, its limits, the proof read off a firing sequence |
| `core-nets.md` | `nets/`, `search/net.rs`, `search/essential.rs`, `search/planar.rs` | proof structures, the correctness criteria (switchings, essential nets, planarity), MELL nets with boxes, sequentialization, the net engines |
| `core-parallel.md` | `search/parallel.rs`, `search/focus/parallel.rs`, `search/net.rs` | the pool, stops, cube-and-conquer, the shared memo and arena, the net engine's cubes, what a pool promises |
| `core-export.md` | `export/`, `proofs/style.rs`, the root's `view.rs`, the export test and snapshots | the options values, the one signature, rule labels, notations, the packages' limits, Typst's own layout, fonts, SVG, PNG, PDF, Rocq |
| `core-batch.md` | `search/batch.rs` | many sequents in one call: the order of results, the workers and the stream, how the batch's memory bound is shared |
| `core-inputs.md` | `lltp.rs`, `mist.rs`, `families.rs`, the root's `tptp.rs` | the LLTP reader, the `.spec` reader of coverability problems and the generated families |
| `core-lambda.md` | `lambda/` | lambda-terms: the calculus and its source, the term's data (a variable is its id), matching premises by member, the structural rules, the DAG and the printer's bound, the refusals, the type checker (one rule per node, the uses counted over the DAG, capture by name), the text syntax and the JSON reader |
| `core-rules.md` | `rules/`, `serialize/rules.rs`, the rules and natural deduction tests | calculi given as data: the rule file and its checks, the generic derivation (terms, nodes, scopes), the checker by matching and its bounds, the built-in rule files (LK, LJ, LM, LL, the tableau, natural deduction) and their cross-checks |
| `core-ordinary.md` | `ordinary/` | ordinary logic: its syntax and TPTP reader, the translations as one pattern table, the read-back to LK and LJ, its checker, the certificate over `Prop`, the goal state of LK and LJ |
| `core-modal.md` | `modal/`, `serialize/modal.rs` | modal logic: the arena and its syntax, the systems from K to S5 as closed sets of frame conditions, the JSON level read from the content, the model check, the labelled calculus, the tableau with its blocking and its bounds, the derivation emitted, the outcome and its check |
| `core-protocol.md` | `protocol/` | the suites' protocol: kinds, operations and promises as data, the registry, the runs and checks over JSON, why `reads` is a cache key |
| `core-workspace.md` | `workspace/` | the workspace: values linked by operations, records as the cache and their key, states computed, the edit log with undo and redo, the bounds as refusals, the JSON form and what reading it checks again, the reference test |

## Layout

The root holds what every suite shares: `errors`, `limits`, `settings`,
`wire`, `export`, `serialize` and `hash`, the first-order terms
`terms` (public: `FoTerm`, `FoTermId`, `Symbol`, `Args`, `Eigen` and
`SymbolFault`; the tables `FirstOrder` and `Interner` crate-private, the
linear suite naming its own by alias in the crate-private
`linear::sequents::fo`), the formula walk and the printers' table
`notation` (public: `Walk` and `Visit`; `Stop`, `Stops`, `Notation`,
`Atoms` and `TEXT` crate-private), the reader of TPTP-style clauses
`tptp` (behind `parse`; public: `Status`, the reader `clauses`
crate-private, which `linear::lltp` and `ordinary::read_tptp` share),
how every suite's derivation is drawn `view` (public: `ViewOptions`,
`TextOptions`, `Labels`, `OpenGoal`, `Structural`, `Layout` and
`InfId`; the label markup's parser `parts`, `plain` and its marks
crate-private; `ViewOptions`' linear fields keep their types,
`Compact`, `Sides` and `ClassicalSides`, in `linear::proofs`; the trait
the outputs draw through is `export::Drawn`, crate-private), what the
sessions share `session` (behind `interactive`; public: `GoalId`,
`Inverted` and the session's `Options`; `rules::GoalId` is still the
rule files' own), the check of names `name` (crate-private), the unifier of the interactive sessions' open
witnesses `unify` (crate-private, behind `interactive`: a `Unifier` over
any store of terms, `unify::Terms`), the walks over a proof in progress
`goal_tree` (crate-private, behind `interactive`: `subtree`,
`postorder`, the history walk `added` and the graft's `grafted`, over
each inference's premises, which the linear and ordinary goal states
share, and the two sessions' `derivation_within`'s bound and stop
`may_build` and renumbering `places`), the reader of a witness typed as
text `witness` (crate-private, behind `interactive`: the tokens, the
stack of open applications and the refusals, each session resolving
names through `witness::Witnesses`), and the suites beside each
other: `linear` (`core/src/linear/`), `ordinary`, `modal` and `lambda`, and
`rules`, the calculi given as data (its built-in rule files behind
`serde`, which reads them), which belongs
to no suite, `protocol` (behind its feature), what each suite offers
as data, and `workspace` (behind the same feature), values linked by
those operations. The
linear suite is `linear` with `sequents`, `parse`, `fragment`,
`occurrences`, `proofs`, `search`, `nets`, `lltp`, `mist` and
`families`; the root re-exports `Error`, `ErrorKind`, `Described`,
`Owner`, `ParseError`, `Limits`, `Phase`, `Progress`, `Reason`,
`Refusal`, `Settings` and `Clock`.

- **One path per public item** (0.9.0, P20): a suite's item is at the
  suite's root (`linear::Proof`, `ordinary::Interactive`) or in one
  named module where the root would be crowded or a name repeats
  (`linear::nets`, `linear::search`, `linear::cut`, the readers
  `linear::{families, lltp, mist}`, `ordinary::natural`); a module that
  only defines what its parent re-exports is `pub(crate)` (the linear
  suite's `sequents`, `fragment`, `occurrences`, `proofs` and their
  leaves), and its parent re-exports from it by `pub use`. A shared item
  re-exported at the root is defined in a `pub(crate)` file of its
  module (`limits/{resources, progress, refusal, reason}.rs`,
  `settings/{clock, values}.rs`), which the module names by `pub(crate)
  use` for the crate, so `limits::Limits` is no path; `limits` and
  `settings` stay public for what the root does not hold. A re-export
  through a `pub(crate) use` cannot be made `pub` again (E0364), so a
  root re-export names the defining module's path. The rustdoc JSON's
  paths, walked from the root through every `pub use`, list no item
  twice; a new item keeps it so.

- **What goes to the root is what `ordinary` or `lambda` uses besides
  the linear suite and is no part of the linear calculus**: the error
  family every call returns, the limits and progress every long call
  takes, the settings a front end holds for every suite, the exports
  (which draw an ordinary derivation as they draw a linear one), the
  wire forms (whose level counts the ordinary forms too), the Kripke
  model (`kripke`: the model is data, and each suite's check of it is a
  method of `Model` by that suite's rules, in one place, the modal
  suite's with its frame conditions), the arena of formulas
  (`arena`, crate-private: `Arena<N>` over a node's `Shape`, the nodes
  topological and hash-consed, the atoms by name (each name held once,
  in `atoms`; `names` maps a name's hash to its atom, or to every atom
  of the hash where names collide, which `index_of` compares by name:
  the names as keys cost two allocations an atom, a third of
  `read-tptp`'s heap blocks), the foreign-id and
  `u32` refusals and the occurrence bound, which `ordinary::Formulas`
  and `modal::Formulas` each hold, with behind `parse` the parsers'
  shared text reader `arena::parse`) and the
  crate's serde and hash tables, and the memory account `memory`
  (crate-private: `Account`, `Charged`, `bytes_of`, which the searches
  and checkers of every suite charge, and `table_bytes`, the estimate of
  a hash table's buckets that the focused engine's memo and waiting
  failures charge; the first-order zone and the checker's zones keep
  their own). What `ordinary` and `lambda` use of the
  calculus itself (`Mode`, `Proof`, the search they decide through, the
  occurrences a lambda-term reads) is the linear suite's, and they name
  it as `crate::linear::…`.
- **The linear suite names neither ordinary nor modal logic** (0.9.0;
  a grep of `ordinary::` under `core/src/linear` finds nothing, the
  word only in prose: the parser's hint that `->` is ordinary logic's
  arrow, "an ordinary step"): the printers' table writes ordinary
  sequents too, so it is the root's `notation`, and a shared type has
  its one path at the root, never a re-export under `linear`. It names
  `lambda` where a derivation reads as a lambda-term
  (`Derivation::term`).
- **A new suite is a module beside `linear`**, which takes from the
  root what it shares and names the linear suite by path where it
  embeds into it; an item that a second suite comes to share without
  being linear logic moves to the root then, not before.

The modules: `sequents` (the arena, its terms, `Display` and the
public walk's entry `fmt`, the linear first-order tables' aliases `fo`), `parse`,
`serialize`, `fragment`, `errors` (the one `Error`, `describe` and the
parse error), `limits` (`Limits`, `Progress`, `Refusal` with its constructors for
engines, `Reason`, why any suite's search gave up, and `Meter`), `settings`
(`Clock`, `Settings`, what a front end holds),
`wire` (the wire level, `upgrade`, `Within`, behind `serde`),
`occurrences` (forest, sets, and the intuitionistic `reading`), `proofs`
(terms in `mod.rs`, the check of a proof's instance table and its canonical form `canonical`, `check`, the checker's first implementation `oracle`
for tests only, cut elimination `cut`, `derivation`, `size`, the text tree `fmt`, the linear
rules' labels `style` (private), the crate-private `multiset`, and `interactive` behind
the feature of that name), `search` (the front door in `mod.rs`, the
work count and the helpers for what
threads share in `work`, the count invariants in `counts` and the atom
bias in `bias` (which the focused, Horn and inverse engines, the front
door and the interactive session read), the focused engine in `focus/`
with `arena`, `classes`, `context`, `framed`, `memo`, `schedule`,
`scratch`, `split`, `tests` and `parallel`, the net engine in
`net`, the Horn engine in `horn/` with `reach`, `cover`, `equation`, `proof` and `tests`, the inverse method in `inverse/` with `rules`, `eval`, `index` and `tests`, the refutations and their checks in `refutation/` (the types and `Disproof` in `mod.rs`, their wording in `phrase`, `Disproof::check` with the counts', the assignment's and the count equation's checks in `check`, the check of a saturated set in `saturated` (no code shared with `inverse/`), of a basis in `basis` and the weighted count in `weighted`, none sharing code with an engine), the runtime of the pool in `parallel` behind the feature of that
name, the front door's parts `interface`, `dispatch`, `engine`,
`options` and `outcome`, the additive path in `additive`, the test-only `generate` with its
classical and intuitionistic proof generators and the test-only
`reference` prover), `nets` (structures and
the criterion's front door in `mod.rs`, the graph in `graph`, the
searches and the Yeo test both structures run in `kernel`, the union-find
in `skeleton`, `sequentialize` with the proof assembly both structures
share in `assemble`), `export` (the
walk over a derivation in `notation`, and `latex`, `typst`, `svg` with
`font`, `tree` and `net` behind the feature `export`, `png`, `pdf` and
`rocq` behind the features of those names),
`lambda` (the term's data in `mod.rs`, the read-backs `linear` and
`simple`, the printer `print`, the type checker `check`, the reader of
text `parse` behind that feature and of a document's parts `read`
behind `serde`),
`ordinary` (the decision's vocabulary in `options`, the arena and its
sequents in `formulas`, `parse` behind the
feature of that name, `translate`, the normal forms `normal`, resolution and DPLL `resolution`, `derivation` with the read-back and
its checker, the native engine `ljt`, the connection prover of classical logic `connection`, the decidable classes by grounding `grounding` behind `sat`, the searches for countermodels `models` behind `sat` (the driver, the finite expansion `finite`, the Kripke models' sequent `kripke` and the writer core `encode`), the countermodels and their checks `countermodel` (the Kripke model with its sequent in `mod.rs`, the finite structure that refutes a first-order sequent `finite`, the Kripke model with growing domains `kripke`, what the two share `semantics`), the SAT engine `sat` behind that feature, the truth table `table`, the signed tableau `tableau` behind `interactive`, the review of a tableau written by hand `written` behind `parse`, `serde` and `interactive`, `rocq` behind that feature, `interactive/`, the goal state along the linear session's seams with its invertible rules `invert`, behind that
feature), `modal` (the arena, `system`, `parse` behind the feature of
that name, the frame conditions and the countermodel `model`, the labelled
calculus `calculus`, the tableau `search` and `decide`, the certificates `rocq` behind that feature), `kripke` (the shared Kripke model, `MODEL_CELLS`, and each suite's check of it as a method of `Model`: ordinary logic's `forcing` and `refutes` in `kripke/forcing.rs`, modal logic's `frame_fault` and `truth` in `kripke/truth.rs`, moved from the suites unchanged at 0.9.0; the one root module besides `errors` that names the suites, since its methods take their sequents; a model prints itself only through a suite's `Countermodel`, in that suite's reading), and `lltp`, `mist` and
`families` (`lltp` and `mist` behind `parse`; `families` in every
build since 0.9.0). Users write `deduxit::linear::Sequent`,
`deduxit::linear::Proof`, `deduxit::linear::prove`, `deduxit::Error`,
`deduxit::Limits`, and so on. `hash` and `serialize` are crate-private,
as is `linear::parse`.

## The public API at a glance

Each entry point is described in the file of its module:
- sequents: `Formulas` and `Sequent::new(formulas, left, right)`,
  `"…".parse::<Sequent>()`, `Display`, serde, `fragment()`,
  `occurrences()`; `Fragment`, `Mode` (`core-sequents.md`);
- `Forest::new(&sequent)` and `Forest::within(&sequent, &limits)`
  (`Refusal::Occurrences` past the limit), `Reading::new(&forest)`
  or a `ShapeError` (`core-forest.md`);
- `Proof::new(forest, nodes, root)`, `Proof::build(…, &limits, stop)`
  for an outside engine, `check(mode)`,
  `check_within(mode, &limits, stop)`, and `CheckError::{Invalid, Refused}`
  (`core-proofs.md`);
- `derivation()`, `derivation_within(&view, &limits, stop)` (the view's
  `sides`, one, two or by the proof's mode), `derivation_size(&view, …)`,
  `write_text`;
  `Interactive` (`core-derivations.md`);
- `prove`, `prove_within`, `prove_goal` (on a `Goal`) with `Options` and `Limits`, returning an
  `Outcome` with a `Verdict` (`Proved`, `Unprovable` with a `Disproof`,
  `Unknown` with a `Reason`) and `Statistics`, read through accessors;
  `prove_with` runs an engine from outside the crate (`Decide`, `Found`)
  through the same front door; `Options::engine` forces
  an `Engine`, whose variants describe the engines of the crate-private
  `search::focus`, `search::net`, `search::additive` and `search::horn`,
  `Options::pool` names a `search::Pool` kept across searches
  (`core-search.md`, `core-focus.md`, `core-nets.md`, `core-horn.md`, with `parallel`
  `core-parallel.md`);
- `nets::ProofStructure` over `VertexId`s under a `Criterion`: `new`,
  `from_links`, `link`/`unlink`, `is_correct(stop)`,
  `sequentialize(&limits, stop)`, `from_proof(&proof, criterion,
  &limits, stop)` (`core-nets.md`);
- `export::latex`, `typst`, `svg`, `png`, `pdf`, `rocq`, each with one
  options value and `write(&derivation, &options, out, stop)`, and
  `to_string(&derivation, &options)` beside it but for PNG and PDF
  (`core-export.md`);
- `linear::search::batch::run` and `prove`, many sequents under one options
  value (`core-batch.md`);
- `lltp::read`, `mist::read` and `families` (`core-inputs.md`);
- `ordinary`: `"…".parse::<ordinary::Sequent>()`, `read_tptp`,
  `Sequent::parse_within(text, &limits)`, `read_tptp(text, &limits)`,
  `tptp_text(bytes)` (a file's bytes to `read_tptp`'s text),
  `translate(&sequent, logic, translation, &limits)` to an `Image`,
  `Image::read_back(&proof, &limits, stop)` to a `Derivation` of LK or
  LJ, `Derivation::check(&limits, stop)`, `ordinary::decide` all of it
  in one call, `ordinary::ljt::decide(&sequent, logic, &limits, stop)`
  the native engine, `ordinary::sat::decide` (feature `sat`) the SAT
  engine with its checked `Model`, `export::rocq::ordinary`, and the goal state
  `ordinary::Interactive` (`within`, `rules`, `apply`, `undo`, `close`,
  `hint`, `derivation_within`, `finished`), `ordinary::truth_table` and
  `Tableau::of`, `WrittenTableau::parse_within` and `review`,
  `ordinary::normal::rewrite` and `normalize`,
  `ordinary::resolution::decide`, `Refutation::check` and `check_proof`
  (`core-ordinary.md`);
- `modal`: `"…".parse::<modal::Sequent>()`, `Sequent::parse_within`,
  `System` (the fifteen constants, `with`, `has`, `extends`, `FromStr`)
  and `Condition`; `modal::decide(&sequent, &Options::new(system))` and
  `decide_within(…, &limits, stop)` to an `Outcome` (`Verdict::Valid`
  with a `rules::Derivation` in `modal::calculus(system, &limits)`,
  `NotValid(Some(Counterexample::Kripke(_)))` with a checked
  `modal::Countermodel` where it is small enough to check), and
  `kripke::Model::frame_fault`, `kripke::Model::truth` (`core-modal.md`);
- `rules`: `wire::upgrade::<rules::Calculus, _>` (a rule file; `rules::LK`,
  `LJ`, `LM`, `LL`, `TABLEAU` and natural deduction's `NJ`, `NK`, `NM`
  and variants are built in, `rules::SCHEMA` their JSON Schema),
  `rules::Derivation` (`new`, `terms_mut`, `scope`, `push`, or read from
  JSON), `Derivation::check(&calculus, &limits, stop)`,
  `Derivation::from_ordinary` and `Derivation::natural` (natural
  deduction from LK, LJ and LM), `Interactive::close` and `hint` in
  natural deduction (`core-rules.md`);
- `lambda`: `Derivation::term(&limits, stop)` and
  `ordinary::Derivation::term` to a `lambda::Term`,
  `Term::parse(text, calculus, &limits)`, `wire::upgrade::<Term, _>`,
  `Term::check(&limits, stop)` to a `lambda::Typing` or
  `Error::IllTyped`, `Term::write`/`write_judgement` under
  `lambda::Options`, and `Error::NoTerm` with a `lambda::NoTerm`;
  `lambda::inhabit(&sequent, &limits, stop)` to an `Inhabitation`,
  `lambda::enumerate(&sequent, &InhabitOptions, &limits, stop)` to
  `Inhabitants` with a `Count`; the untyped calculi
  (`Calculus::Untyped`, `UntypedLinear`, `UntypedAffine`),
  `Term::reduce(&ReduceOptions, &limits, stop, each)` to a `Reduction`
  with an `End`, `Strategy::pick`, `Term::write_marked`, and
  `Term::principal_type(&limits, stop)`; System F's calculi
  (`Calculus::SystemF`, `SystemFLinear`, `SystemFAffine`), `Type::Forall`,
  `Bound`, `Variable`, `Node::TypeLambda`, `TypeApply` and
  `Term::type_variables` (`core-lambda.md`).

## Crate-wide rules

**The rustdoc shows deduxit's mark** by URL (`#![doc(html_logo_url,
html_favicon_url)]` at the top of `lib.rs`, the site's
`/logo/square-dark.svg` and `/logo/favicon-32.png`), as README's head and
the Rocq library's README (in its repository, `deduxit/rocq-deduxit`)
show the word mark dēdūxit: the files are the web client's
(CC BY 4.0, its `src/logo/`), never committed here, and their paths there
must stay stable. The lollipop, linlog's mark up to 0.2.0, retired on
2026-11-09; the linear suite has no mark of its own.

**The dictionary line** of the name, approved by the author word for
word, stands under README's mark, in the manual's introduction, in the
crate docs' second paragraph and at the head of the guide's reference:
**dēdūxit** [deːˈduːk.sɪt] *Latin, verb*: "it has derived", the perfect
of *dēdūcō*, to lead down, derive. A rename keeps it unchanged. rustdoc needs its brackets escaped,
`\[…\]`, or it reads them as a link, and its quotes escaped, `\"…\"`, or
its smart punctuation renders them curly (the manual sets
`smart-punctuation = false`); check the bytes of the built page.

**The rustdoc is the library's manual**, published from `main`. What a
user of the crate needs and the code keeps private is said on a public
item: the text syntax on `Sequent` and the ordinary one on
`ordinary::Sequent` (the parsers are private), every JSON
form on its type (`Sequent`, `Proof`, `Outcome`, `ProofStructure`,
`Interactive`, and `ordinary`'s `Sequent`, `Derivation`, `Outcome` and
`Interactive`; `serialize` is private), each engine on its `Engine`
variant (the engine modules are private), the features in the crate
docs, and "Needs the cargo feature" on every feature-gated public module
and item (`doc(cfg)` is unstable on the pinned toolchain). A change to
any of these changes those docs in the same commit. No public module is
left without public items, and `RUSTFLAGS="-W unreachable_pub -W
unnameable_types" cargo check -p deduxit --all-features` stays clean: a
`pub` item is reachable from the root, and a type in a public signature
can be named.

**The front pages name the suites in the page's order** (0.9.0,
87k1, the author's rule that no suite is the main one): the crate docs
open with an example of each suite (ordinary, linear, modal,
lambda-terms), list what each offers under its name and then what they
share, and give each suite a worked section; the shared notions
(errors, limits and stops, `Settings`) are said for every suite; each
suite's module has a front page with an example, and the exports'
module shows a derivation of each suite. A new suite joins each of
those. Every type a program starts from has an example that runs
(P22: each suite's `Sequent`, `Formulas`, `Options`, `Outcome`,
`Interactive`, the derivations, `kripke::Model`, `lambda::Term`,
`rules::Calculus`, `Workspace`, `Limits`, `Settings`, each export's
`write`, `Decide`); a new one gets its example in its commit. Every
`rust` block of the guide and of `docs/src/library.md` must stay a
crate-level doctest (`cli/tests/readme.rs`), so an example the guide
shows is moved within `lib.rs`, never out of it.

**The fuzz targets call the public API from outside the gate**
(`fuzz/`, a workspace of its own on nightly): a commit that changes a
reader's signature changes its target too, and `nix develop .#fuzz -c
cargo check --manifest-path fuzz/Cargo.toml --bins` shows that they
build (the TPTP target stayed broken from the commit that gave
`read_tptp` its limits until a fuzz run found it).

**Every hash table is the crate's** (`crate::hash`: std's tables with
foldhash and a fixed seed): `core/clippy.toml` disallows
`std::collections::HashMap` and `HashSet`, so a new table takes the
crate's hasher; the alias itself and the integration tests, which cannot
reach it, `#[expect]` the lint with their reason. A table's order never
reaches an output, and with the fixed seed every run of a build counts
the same.

**One error family** (`errors/mod.rs`, `limits/`): every public
fallible call answers `Error` or a specific type that converts into it
without loss (`CheckError`, `NetError`, `ShapeError`, `StepError`,
`ParseError`, `rocq::Unsupported`). `Error::kind()` (`ErrorKind`:
malformed, invalid, unsupported, limit, stopped, failed, defect) is one
`match` without a wildcard, so a new variant must say what it is;
`code()` is the stable reason a program branches on, listed in
`Error::CODES` (a new code goes there), and a variant is named after
its code (`InvalidModel` is `invalid_model`) unless it has several by
its content (`Check`, `Refutation`, `Net`, `Refused`; since 0.9.0); `setting()` names the settings
key whose bound refused a call. Every refusal is
`Error::Refused(Refusal)`, or the refusal variant of a specific
type (`CheckError::Refused`, `NetError::Refused`), so nothing that a
bound or the caller's stop ended can be read as a fault. Every variant
that carries data has named fields, but those wrapping a whole
`#[non_exhaustive]` error type of the crate (`Check`, `Net`, `Parse`,
`Rejected`, `ReductionRejected`, `NotIntuitionistic`, `NoCertificate`); `size_of::<Error>()`
stays within 64 bytes (a `const` assertion), larger payloads boxed, and
`Error` is `Send + Sync + 'static` (another).

- **A checker's fault names its place as data** (0.9.0, P12): beside
  the `reason` text, `InvalidModel` and `Countermodel` carry `world`,
  `InvalidStructure` `world` and `symbol`, `InvalidDerivation` `node`,
  `InvalidCalculus` `rule`, each `None` where the fault has none, and
  `details` writes them (`null` for none). The text is still the
  message; a new fault of these checkers sets the place where it knows
  one (the shared term evaluator, `countermodel/semantics.rs`, passes
  `None`: the up-front pass names those symbols first).
- **One refusal of a step** (0.9.0): every session's refused step is
  `Error::Step(RefusedStep)`, code `step`, kind invalid, wrapping the
  session's own reason (`Linear`, `Ordinary`, or `Calculus` with a
  `StepFault` for a rule file and a refutation by hand), whose form is
  the error's `details`; the rule files' code was `step_refused` until
  then.
- **One `describe`** (`errors/describe.rs`): `describe(&owner)` on
  `Error`, `CheckError`, `NetError` and `ShapeError` returns the one
  `Described`, which prints the message with formulas for ids, read
  from an `Owner` (a `Forest`, `Proof`, `Derivation`, `ProofStructure`
  or `Interactive`), with `abbreviated(limit)`, which every writer
  honours for every formula and every list it writes (`errors::describe::
  {Budget, cut}`: a fault's member, a net's vertices, a shape's
  occurrences; a fault's formula left whole printed 134 MB from a proof
  file of 594 bytes). Each type writes itself
  once, `write(f, Option<&Forest>, …)`, which its `Display` calls with
  `None`, so the two cannot drift; `Error::write` adds the prefix of a
  wrapping variant, the same words its `#[error]` has. `Owner` is sealed.
- **Sealed traits** (`Owner`, `wire::Readable`): the supertrait is a
  public trait of the private `crate::sealed` module, named after the
  trait it seals, with `#[expect(unnameable_types, reason = …)]` at it
  (the lint check refuses an unnameable type otherwise), and every
  implementing type of the crate implements both. A method added later
  then needs no default body, and no other crate's type is read as a
  wire form or asked for a forest.
- **No `source()`**: a wrapping variant's message holds the inner
  error's, and the command and the harness print errors with anyhow's
  `{:#}`, which would print a source a second time.
- **The written form** (`serialize/errors.rs`, written only):
  `{"code", "kind", "message", "setting" (only where a bound refused),
  "details"}`, `details` the variant's named fields or the wrapped
  type's own form (`ParseError` derived; `CheckError` with the rule in
  the proof's node form; `Fault`, `ShapeError` and `NetError` each with
  a `kind`; `StepError` and `Refusal` tagged `kind`); a `Described`
  writes the same with the message in formulas. A new variant adds its
  arm to `Details`, which has no wildcard.

**Nothing recurses over a formula.** A sequent read from JSON can be nested
as deep as it is long, and a recursion per level ends the process where
an error is owed. So every walk is a pass over the arena or over the
forest in index order (`fragment`, `optimize`, `Forest`, `Reading::new`,
the engines' `Classes` and `Counts`), or, where a formula is written, a
loop over `notation::Stops` (crate-private): the stops of a formula in the order it is
written (`Enter` a subformula, `Between` the two subformulas of a binary
one, `Exit` a compound one, each with the flag that places brackets), from a stack of its own whose first sixteen
steps are inline, so that an ordinary formula costs no allocation. The
printer of every target and of `Display` (`notation`:
`Notation::term` and `Notation::ill`, `core-export.md`) and the Rocq
printer are each one `match` over those stops, and a new printer is
another: never a function that calls itself. A printer outside the
crate (the harness's translators into other provers' syntax) follows
the public `notation::Walk` instead, which `Sequent::walk(root)` and
`Reading::walk(o)` return: the same stops as `Visit::{Enter(t),
Between(t, index), Exit(t)}` without the flag (a leaf is one `Enter`),
the index that of the operand that follows (1 today), so that a binder
and n-ary connectives fit later without a change of shape; it boxes its
operands' closure, `Send + Sync` (a `const` assertion in `walk.rs`),
one allocation per walk. `Reading::connective(o)`
(`IllConnective`, non-exhaustive) is the one table of what an
occurrence is under its position, which `Notation::ill` matches on too.
`core/tests/depth.rs` runs every walk the public API
offers on formulas nested 50 000 deep, on a thread with a stack of
256 KiB.

**No wildcard arm over the calculus's enums** in `sequents`,
`notation`, `parse`, `occurrences`, `nets`, `export` and `ordinary`: each denies clippy's
`wildcard_enum_match_arm` at its top, so a variant a later step adds to
`Node`, `Kind`, `ProofNode`, `Rule` or `Named` is a compile error at every
arm that must decide it, never a fall into an existing branch (F85: a
binder kept its old index in `optimize`, a quantifier rule reached
NanoYalla's output). A test's catch-all arm takes an `#[expect]` with
its reason.

**A long body takes the stop as `&mut dyn FnMut(Progress) -> bool`**;
its public `impl FnMut` entry is a one-line shim that passes `&mut stop`
(`ordinary::decide_within`, `sat::run`, `ljt::run`, `Image::read_back`,
`Model::forcing`, `svg::write`, `export::judgement`). Each caller's
closure, and each `&mut` a caller adds passing it on, is a type of its
own, so a generic body is compiled once per caller: the web module held
up to six copies of the SAT search (the workspace's calls added callers
through the protocol's `&mut dyn`), and the shims took 129 KB off it at
gzip (54x6's report). The focused engine's front door (`prove_goal`)
was left generic: a change there runs the target set.

Doc examples that parse are fenced with `cfg_attr(feature = "parse", doc =
"```")` and an `ignore` fence otherwise, so `cargo test --no-default-features`
passes; copy that pattern for a new example.

**The engines are behind the default feature `search`** (0.9.0, P24,
F-arch-17; `interactive`, `sat` and `parallel` imply it): the linear
engines (`additive`, `focus`, `horn`, `inverse`, `net`, `essential`,
`planar`, `dispatch`, the pool) and the front door's search passes
(`prove`, `prove_within`, `prove_goal`, `race`, `search_task`,
`prepare`, `Task`, `BuiltIn`), the batch's runner (its `Options` stay:
`Settings` holds them), ordinary logic's `decide` and its methods
(`ljt`, `connection`, `resolution`, `interpolant`, `branch`, the claims'
check of `normal` and `negative::compare`; `Search::Ljt` and
`Connection` are its variants), the modal tableau (`modal::search`,
`decide`) and `lambda::inhabit`; and with them resolution (its
refutations' check too: its clauses come through the normal forms'
claims) and interpolation, which search as they check, and the JSON
reader's arms for an outcome of LJT or the connection prover. What
stays without it is the data model, the readers, the checkers of proofs,
derivations, countermodels and refutations (the linear ones, the classical
refuter and the counts' refutations, which `prove_with` runs after an
outside engine), the exports and the outcome types, so
`linear::search::prove_with` and the outcomes' checks build alone; the
pieces the kept code needed were moved out of engine files
(`goal_fragment` to `search/front.rs`, the modal `Member` and `formula`
to `modal/decide.rs`, `atoms_of` to `ordinary/formulas.rs`). Measured
at 87j1 (deduxit alone, `default-features = false`, cores 10-15): 9.8 s
dev and 26.6 s release without `search`, 13.0 s and 42.6 s with it, the
rlib 125 MB and 20.7 MB against 192 MB and 31.6 MB. A new engine, and an
item only engines use, goes behind it (`#[cfg(feature = "search")]`); a
test that runs a search names `search` in its `cfg` (an integration
test at its top), and so does a doc example's fence (`all(feature =
"parse", feature = "search")`) and a `#[cfg(doc)]` import of a gated
item. No check builds the docs or runs the doc tests without
`search`: after a change of the gating, `cargo doc -p deduxit
--no-deps --no-default-features` and `cargo test -p deduxit --doc
--no-default-features --features parse,serde,export,rocq` show what
the gate cannot (87j1's review found both broken). The dead items of a build without it are found by
`cargo check -p deduxit --no-default-features` and the gate's `cargo
hack` runs, which deny warnings.

**The break against the last release** (`breaks VERSION` in the
devshell, before every release): cargo-semver-checks against the
version on crates.io, then cargo-public-api's diff of both public APIs,
each built as rustdoc JSON with every feature. The first finds new
variants of closed enums, moved discriminants (a downstream `as` cast
of a fieldless enum compiles even when it is `#[non_exhaustive]`, so
inserting a variant before others moves their numbers, so a new
variant of a fieldless enum goes last: `rocq::Unsupported` was put
right at 0.4.0 and 0.5.0, `Basis` and then `Calculus` moved last) and
removed items, but no changed type of a field or signature (it has no such
lint); the diff's "Changed" lists those, and an array constant's
length is one (`Rule::ALL`). The diff shows an impl whose derive's
`where` bound changed as removed and added again: look for it under
"Added" before calling it a break. Every line of both is a bullet of
the changelog's breaking list or is explained as none in the release's
report. cargo-semver-checks' own JSON documents private items and its
baseline's build overwrites the head's `target/doc/deduxit.json`, so the
command builds both APIs afresh. The two lists of types below are
checked the same way: every public enum and every struct with a public
field of the head's JSON, by its `non_exhaustive` attribute, against the
names listed. A marked struct without a public field (`Mode`, the two
`Inference`s, `workspace::Computed`, and from 0.9.0 the linear, ordinary
and modal `Outcome`, `Interpolant` and `NormalForm`, whose fields became
private) is outside the count, though the list names them; the JSON's paths are the defining modules', so a
listed `modal::Verdict` names `modal::decide::Verdict`.

## Decisions

The author's answers for the release (`plan/notes/api.md` §14), which
the fixes implement and later rounds judge against. Where a bullet above
still describes code that a decision changes, the decision holds, and
the commit that lands it rewrites that bullet.

- **The calculus's enums stay exhaustive** (`Node`, `Kind`, `ProofNode`,
  `Rule`, `Verdict`, `Branch`, `Sign`, `Polarity`, `Position`, `Division`
  (the Lambek calculus's two, added at step 35), `terms::FoTerm`
  (a first-order term, added at step 42),
  `ordinary::{Node, Rule, Side}`, `modal::Node` (a modal formula's
  nodes, added at step 65), `lambda::{Node, Type}` (a term's
  nodes and types, added at step 50), `rules::Step` (what justifies a
  node: a rule, a hypothesis, an open goal; added at step 60), and `notation::Visit`, whose enter,
  between and exit describe a walk over any tree); every other public enum, every
  options value and every struct with public fields that a later step
  extends is `#[non_exhaustive]`, and so is every struct-like variant of
  a marked enum (`Error`, `Refusal`, `Fault`, `StepError`, `ShapeError`,
  `NetError`, `Split`, `Advances`): only the mark makes a downstream
  pattern write `..` and refuses its struct expression, so that a later
  step adds a field without a break (named fields alone do not: a
  pattern that names every field stops compiling). A data-carrying
  variant has named fields, unless it wraps a whole `#[non_exhaustive]`
  error or refutation type or is an option's value written as one JSON
  scalar. A new variant of a closed enum is a planned 0.y bump, so a
  downstream `match` fails to compile when the calculus grows instead of
  falling into a wildcard arm. A front end therefore never builds an
  error of the library: it asks the call that does (`nets::exist`,
  `Interactive::goal`). Two exceptions: a front end's own refusal of a
  word or a document it reads goes through `Error::unknown_name`,
  `Error::json` and `Error::invalid_option` (0.9.0, P12, F-8-05: the
  bindings wrote those forms by hand, without their details), and an
  engine's: `Refusal::stopped`,
  `work` and `memory`, `Progress::new` and `limits::Meter` are public so
  that an engine written outside the crate refuses and polls as the
  crate's own do, their docs saying they are for engines; inside the
  crate every refusal of those three kinds is built through them, never
  as a struct expression.
- **A value a front end names has one name** (0.9.0, P13): `ALL` and
  `NAMES` in one order, `name()`, `FromStr` (through `name::named`,
  `Error::UnknownName` with the names) and the serde form are the same
  word, in kebab case; the command's flags read `NAMES` (`cli.md`), so
  a name the JSON writes is a flag's value. `every_named_value_has_one_name`
  (`core/tests/serialize.rs`) holds every type the command reads through
  `named`; a new one joins it. Three are names of another kind: a
  fragment's (`"MLL with units"`, which the verdict line prints; the flag
  reads it in kebab case), an engine's (`Engine::NAMES`, kebab case
  already) and a modal system's (`KD45`, the literature's). A renamed value keeps its old spelling as a serde `alias`
  for the documents below the level that renamed it. Tags of tagged
  forms (`kind`, `fault`), verdicts and error codes are snake case, as
  the keys are: they are the form's grammar, not names a user types.
- **One meter of work** (`limits::Meter`): count units, refuse past
  `limits.work` before asking, ask the stop once `every` units passed
  since its last ask (`asking_at_once` for a check that asks at its
  first unit too, as the modal model check does), `ask` at a point of
  the caller's own (the rule files' checker at every node). The
  ordinary countermodel check, the modal model check, the rule files'
  checker, the lambda-term checker and reduction and the front door's
  check of a set or a basis count through it. A caller that tells its
  stop other units than the meter's (the lambda checker: a poll counted
  as one unit through `counting`; the reduction: a node count) does so
  through the closure it gives `tick`, so what its stop sees did not
  change. `tick` is `#[inline(always)]`: inlined only by LLVM's choice,
  the lambda checker's journey paid 1.3 % (about two instructions a
  tick); inlined, it pays about one. What stays outside it: the
  search's `Counted` (one count shared by threads, `core-search.md`)
  and the lambda enumerator's `Search::tick`, which tests the memory
  bound between the work bound and the ask. A public list of an open enum's values (`ALL`,
  `Fragment::NAMED`) is a slice, never an array, whose length is part of
  its type and would change with a new value.
- **The marked ones** (every public enum and every struct with a public
  field, each `#[non_exhaustive]`, and `workspace::Computed`, marked
  though its fields are private: 264 at 0.9.0 (120 enums and 144
  structs), 240 at 0.8.0, 217 at 0.7.0, 196 at
  0.6.0, 186 at 0.5.0, 146 at 0.4.0, 119 at 0.2.0 and 81 at 0.1.0; the
  closed are the nineteen above at 0.9.0, 0.8.0, 0.7.0 and 0.6.0, eighteen at 0.5.0, seventeen at 0.4.0, fifteen at
  0.2.0 and thirteen at 0.1.0; both lists checked against
  the rustdoc JSON with every feature by a script, see "The break against
  the last release" below): `Bias`, `CheckError`, `Clock`, `Counter`,
  `Criterion`, `EigenCause`, `Engine`, `Error`, `ErrorKind`, `IllSyntax`,
  `InputOptions`, `Limits`, `Named`, `NetError`, `NotTaken`, `Options`,
  `Order`, `Outcome`, `ParseError`, `Parts`, `Phase`, `Placed`,
  `Placement`, `Progress`, `Reason`, `Refusal`, `Refutation`, `Settings`,
  `ShapeError`, `Size`, `SplitCause`, `Statistics`, `Step`, `StepError`
  (`EigenCause` and `SplitCause` added at step 87f1); `settings::Ordinary`
  (added at step 87g4); `settings::Linear` (added at step 87i1); `view::{Labels,
  Layout, OpenGoal, Structural, TextOptions, ViewOptions}` and
  `session::{Inverted, Options}` (moved from `linear` at step 87g3);
  `export::{Drawable, Form, Styles}`,
  `export::latex::Options`, `export::pdf::{Date, Options}`,
  `export::png::Options`, `export::rocq::{Kernel, Options, Unsupported}`,
  `export::svg::{Advances, Conclusions, Font, MathFont, NetDrawing,
  NetLook, NetPreset, Premises, Style, WhyNot}`, `export::typst::{Layout,
  Options}`; `families::{Family, Instance}`; `limits::{Bound, Space}`;
  `lltp::Problem`; `tptp::Status`; `mist::{Problem, Safety}`;
  `nets::cut::{Elimination, Reduction, Step}`;
  `occurrences::IllConnective`; `lambda::{Calculus, Notation, NoTerm,
  Options}` (added at step 50), `lambda::Parts` (added at step 87h2), `lambda::{Count, InhabitOptions,
  Inhabitation, Inhabitants}` (added at step 71b), `lambda::{End,
  ReduceOptions, Reduction, Step, Strategy}` (added at step 84); `ordinary::{Evidence, Logic, Method, Options,
  Outcome, Problem, Search, Target, Translation, Verdict}` (`Evidence`
  and `Search` added at step 54s); `ordinary::interactive::{Applicable,
  BindingFault, Candidate, Closed, Context, Hint, Needs, Status, Step,
  StepError}` (`BindingFault`, `Candidate` and `Status` added at step
  81); `Backwards`, `StepFault` and
  `WitnessFault` at the root (added at step 81), `RefusedStep` (added at
  step 87h4);
  `ordinary::interpolant::{Interpolant, Interpolation, Partition}` and
  `ordinary::negative::{Agreement, Comparison, Options,
  Translation}` (added at step 63t);
  `ordinary::normal::{Checked, Claim, Form, NormalForm, Options,
  Promise, Rule, Step}` (added at step 70a);
  `ordinary::resolution::{Bound, Event, Method, Options, ProofFormat,
  Resolution, Resolvent, Statistics, Verdict}` (added at step 70b),
  `ordinary::resolution::Equality` (added at step 78c); `ordinary::ljt::{Outcome,
  Statistics}` (added at step 54); `ordinary::sat::{Outcome,
  Statistics}` (added at step 54s); `kripke::{Model, World}`,
  `ordinary::Countermodel` (added at step 55b);
  `ordinary::{End, Sign, Signed}` (added at step 56a);
  `ordinary::{Evaluation, FiniteCountermodel, Structure}` and
  `ordinary::grounding::{Outcome, Statistics}` (added at step 75d);
  `ordinary::connection::{Outcome, Statistics}` (added at step 75b);
  `ordinary::models::{Outcome, Statistics}` (added at step 76a);
  `ordinary::herbrand::{Herbrand, Instance, Options, Statistics}` (added
  at step 77b); `ordinary::resolution::first_order::{Answer, FirstOrder,
  Inference, Literal, Statistics, Step}` (added at step 78b);
  `ordinary::{KripkeCountermodel, KripkeStructure, KripkeWorld}` (added at
  step 76b); `ordinary::Counterexample` and `modal::Counterexample`
  (added at step 87g5);
  `ordinary::{Standing, TableauReview}` (added at step 68a);
  `protocol::{Call, Check, Class, Cost, Kind, Limit, Operation,
  Parameter, Part, Produced, Promise, Role, Status, Verdict}` (added at
  step 63a); `workspace::{Cause, Computed, End, NodeView, Ran, State,
  What}` and `limits::{Held, WorkspaceLimits}` (added at step 63g-b);
  `modal::Condition` (added at step 65a); `modal::{Countermodel,
  Evidence, Frame, Options, Outcome, Statistics, Verdict}` (added at
  step 65b);
  `rules::{Node, Term}` (added at step 60; `Associativity`,
  `Discipline` and `Fixity`, crate-private since 0.9.0), `rules::FitchOptions` (added at step 62),
  `rules::{Applicable, Apply, Derive, Undone}` (added at steps 61 and
  62), `rules::{Candidate, Status}` (added at step 81),
  `ordinary::natural::{Closed, Hint, Hinted}` (added at step 83 under
  `rules`, moved at 0.9.0); `proofs::{ClassicalRule,
  ClassicalSides, Compact, Dyadic, Fault, Invalid, Refused, Sides}`;
  `proofs::interactive::{Applicable, Closed, Needs, Split, TermNode,
  Witness}`, `proofs::interactive::{Candidate, Status}`
  (added at step 81), `proofs::interactive::{Hint, Hinted}` (added at
  step 87h7);
  `proofs::cut::{Case, Elimination, End, Options, Reduction, Step,
  Strategy}`;
  `search::Found` (added at step 87h3); `linear::{Document,
  DocumentForm}` and `nets::Net` (added at step 87h6);
  `search::{Basis, Cadence, Classical, Equation, Jobs, Marking, OneSided,
  OneSidedSymbol, RefutationFault, Saturated, Schedule, Stable,
  StateEquation, Unbalanced, UnbalancedSymbol}`; `search::batch::{Answer,
  Cores, Options, Plan, Problem}`; `terms::SymbolFault`. A new public type joins one of the two lists in its commit.
- **One error family**: every public fallible call returns `Error` or a
  specific type that converts into it without loss. `ErrorKind` has seven
  kinds: malformed, invalid, unsupported, limit, stopped, failed and
  defect. Every specific type that can be refused carries the refusal as
  a variant of its own. Only `invalid` says a claim is wrong, so a
  refusal never reads as a fault, and the harness and the exit statuses
  tell the kinds apart.
- **Every long call takes `&Limits` and `stop: impl FnMut(Progress) ->
  bool`**, with no `Stop` trait; a closure that ignores the progress is
  `|_| false`. One rule serves every long call, and a front end without
  a clock reads its deadline from the work done; a trait's wrapper for
  progress closures does not infer. The author's answers of 2026-11-09
  add printers without either, bounded by the default `Limits`: the
  exports' `to_string`, `Display` for `lambda::Term`; and
  `Settings::stop(elapsed)`, the command's stop as a closure.
- **Owned values, borrowed views**: `Sequent`, `Forest`, `Proof`,
  `Disproof`, `ProofStructure` and `Interactive` own their data;
  `Derivation`, `Reading` and `Goal` borrow; no `Arc` in a public type.
  An owned value is serialized and sent to a worker without lifetimes in
  the bindings, and no journey shows the clone.
- **An item without a caller waits for one** (`Limits::BROWSER`,
  `Settings::browser()`): it is additive later, and the first release
  promises no unmeasured numbers. The checked builder of linear
  sequents waited for one until 0.9.0 (`linear::Formulas`, R59's
  substance in the shape the other suites have; its callers the
  families and the embedding of ordinary logic).
- **Lints**: clippy's `unwrap_used`, `expect_used` and `panic` stay off,
  since the code trusts its own invariants and the fuzzers decide whether
  input panics. `pedantic` is cleared in the area each site falls in,
  each lint turned on in the commit that fixes its last site; a cast
  goes through `try_from` or an `#[expect]` that gives the reason.
