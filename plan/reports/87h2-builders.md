# Step 87h2: builders of the other suites (report)

Run on 2026-12-02 by one session on Opus 5.5 at `high`, in the workspace
`../deduxit-wt-step-fixup-45-1f3d3d`, from `plan/87-refactor.md` (87h2,
wave H, beside 87h1 and 87h4, no panel, changes the API) and the briefs
`plan/notes/briefs-87/common.md` and `87h2.md`, on cores 8 to 11
(`MemoryMax=8G`, four jobs and test threads), and cores 2 and 3 for the
target sets by the planning session's leave. The chain began on
`yulpvslu` and is rebased onto 87h1's head `zlortpox`, as the planning
session asked. Part P6 of the signed proposal, its rows for ordinary
logic, lambda-terms and the rule files; findings F-4a-02, F-arch-05,
F-5a-02, F-5a-03, F-5a-04, F-5b-03, F-5b-04 and F-4a-07.

## What landed

Nine changes of code and records, then this report with the target
sets' files `bench/targets/87h2.csv` and `net-87h2.csv`:

- **`ytzyvvql` Build ordinary formulas, terms and derivations from code,
  and list LK's and LJ's rules** (F-4a-02, F-arch-05's ordinary row,
  F-4a-07).
- **`nqxlxkwv` Build a rule file's derivation with typed ids, and say
  where positions go** (F-5b-04, F-5b-03).
- **`yzszykqn` Build lambda-terms from code, walk their nodes and types,
  and print a type** (F-5a-02, F-5a-03, F-5a-04, F-arch-05's lambda row).
- **`lovnqrwz` Hold an atom built from shared terms to the default
  limits**: the planning session's requirement from 87h1's review, and
  the fresh review's second finding (the lists' members' vector).
- **`zmqvvovl` Hold a built derivation's quantifier terms to the default
  limits**, **`ltlvysnn` Refuse a typing's type printed over another
  term by its documented panic** and **`vrvwkyum` Say that a premise's
  member whose zone fixes its place takes no position**: the fresh
  review's first, third and fourth findings.
- **`tukzxrur` Share the bound on a built atom's key between the linear
  and ordinary builders**: after the rebase onto 87h1, `linear::Formulas`
  calls the root's `Interner::key_within` in place of its own copy (its
  field `unfolded`, `applied` and `digits` are gone), as the planning
  session asked.
- **`ntwtzyqr` Resolve the doc links the builders' imports made
  redundant or broke** (found by `cargo doc` with private items).

Each carries its changelog lines (`[Unreleased]`: "What breaks" for the
rule files' ids and the lambda atom's id, "Added" for the rest) and its
rules file (`core-ordinary.md`, `cli.md`, `core-rules.md`,
`core-lambda.md`, `core.md`'s list of marked types). The guide for AI
models (`skills/deduxit/reference.md`, section 16) and the manual's rule
file chapter (`docs/src/rules.md`, the order of positions) say what a
user needs.

### Ordinary logic

- `ordinary::Formulas` has the shape agreed with 87h1 for
  `linear::Formulas` (the brief's last section): `atom(name)`,
  `add(node)`, `function(name, &args)` (a constant without arguments),
  `variable(index)` (the bound variable by de Bruijn index, 0 the
  innermost; its doc example builds `∀x. p(x) ⊢ p(a)`),
  `predicate(name, &args)`, `equality(left, right)`, `forall(name,
  body)` and `exists(name, body)`. The crate-private forms were behind
  `any(test, parse)`; the public ones are in every build.
  `binder(forall, body, name)` stays crate-private for the two callers
  with a computed quantifier (the copy between arenas, the JSON reader);
  the other callers (equality's axioms, the tests) use `forall` and
  `exists`.
- `eigenvariable(number)` is added: a derivation's `∀R` and `∃L` name an
  eigenvariable term, and without it no user could build one.
- The readers are the linear sequent's names: `symbols()`, `fo_terms()`,
  `atom_predicate(atom)`, `arguments(args)`, plus `binder_name(id)` and
  `term_text(t)` (made public; it prints a bound variable `#0`).
- `function`, `predicate` and `equality` refuse a term id of another
  arena (`Error::IndexOutOfBounds`, `Space::Term`): the verdict on
  F-4a-02 found the crate-private forms passed it to the interner
  unchecked. They also refuse a full term or list table, or a list
  whose members would take the flat vector of members past `u32`
  (`Refusal::Index`, `Space::Term`), and an arity past `u32`.
- `predicate` and `equality` refuse an atom whose key, its arguments
  written out, passes the default `Limits::terms` or `memory_bytes`
  (`Refusal::Terms`, `Refusal::Memory` in `Phase::Read`): an atom is
  keyed by its text, and forty calls of `function` sharing their parts
  (`t = f(t, t)`) named a key of 2⁴¹ bytes (87h1's review, relayed by
  the planning session). The bound is `Interner::key_within` at the root
  (`core/src/terms.rs`), each term's size computed once and cached in
  the interner (terms are only added to one), so the linear builder can
  share it once 87h1 lands. The parser and the equality axioms take
  `make_function`, `make_predicate` and `make_equality`, without the new
  checks: a text bounds its keys, and the `read-tptp` journey pays
  nothing.
  `variable` and `eigenvariable` stay infallible as agreed: each call adds
  one term at most, so the `u32` ids would need some 100 GiB of terms to
  wrap (said at the declaration).
- `Inference::new(left, right, rule)` with `with_principal(side,
  position)`, `with_premises(ids)` and `with_term(t)`, and
  `Derivation::new(logic, formulas, left, right, inferences)`. `new` runs
  the JSON reader's shape checks (ids in range, a premise before its
  inference, a tree with its root last, an open goal a leaf, every
  formula closed, and every quantifier's term within the default limits
  written out, `Interner::term_within`, as the JSON reader holds every
  term) and marks the value untrusted, so `term` checks it
  before reading it, as for a document. A shape fault is
  `IndexOutOfBounds` for an index, `LooseVariable` for a free variable,
  and `InvalidDerivation` for the tree (the reader says `Error::Json`
  there; a builder's call is no document). `from_parts` stays the crate's
  trusted path.
- `Rule::ALL` and `Rule::STEPS` (the rules a step takes) are public
  slices, and `Rule::spellings(self)` is the one table of ASCII
  spellings, the first the one to show (a word, or `->` and `~`, never
  one with `\`). `FromStr` reads it in place of the private `ASCII`
  table. The command's `interact` builds its rule list and spellings from
  `Rule::STEPS` and the first spelling (`ordinary::ascii`,
  `ordinary_rules`), so its two copies are gone; its logic filter stays
  in the command, as the verdict on F-4a-07 allows. The command's output
  is unchanged: `listed_rules_read_back` and the readme test pass.

### Rule files

- `rules::Node::premises` is `&[NodeId]`, `Node::scope` a `ScopeId`, and
  `Derivation::scope(parent: ScopeId)`; `NodeId::new` and `ScopeId::new`
  are public, and `Derivation::of(&calculus)` takes the name and the zone
  count from a calculus (the finding's suggestion; the session's
  `derived_with` and the module's doc example use it).
- The crate's builders pass the ids they were given: natural
  deduction's translation, `from_ordinary`, `from_tableau`, the modal
  calculus's emitter, the written tableau's review, the session and the
  JSON reader (which converts the document's indices once). The stored
  `Entry` and the checker keep `u32`: no public path reads them, and
  87h4 changes `check.rs`, which this step does not touch.
- The order of a rule's positions is said on `Calculus::positions` (the
  compiled `Rule` of `rules` is crate-private, so the public place is
  the calculus's; departs from the brief's word "on `Rule`") and in the
  manual's chapter: a member whose zone fixes its place takes none, in
  the conclusion or a premise (the zone holds it alone, or is a
  sequence with at most one context); otherwise every member of the
  conclusion takes one, and a premise's where its zone is a sequence or
  it has a variable not bound by then; the conclusion's first, zone by
  zone, then each premise's. The finding's `Calculus::needs` iterator is
  not added.

### Lambda-terms

- `lambda::Parts` is public, `#[non_exhaustive]` with public fields,
  `Parts::new(calculus)`, and push helpers `atom`, `ty`, `variable`,
  `type_variable` and `node` that return the new id (`node` makes the
  node the whole term); `Term::from_parts(parts, &limits)` is public.
  Both are in every build (`read.rs` was behind `serialize`; it needs no
  serde, and `poly::needs` and `names_variable` lost their gates). This
  is the builder: the term's arenas are built in order, and one check at
  the end gives the guarantees the JSON reader gives (types interned,
  atoms of one name merged, names checked, no loose bound index). Its
  errors are those a document with the same parts gets, `Error::Json`
  among them (named in the report's open points).
- Every id (`TermId`, `VarId`, `TypeId`, `TypeVarId`) has `new`, and a
  type's atom is a new `lambda::AtomId` (`Type::Atom { atom: AtomId }`),
  as P6's "breaks" column names; the JSON form is unchanged (`serde
  transparent`).
- The walks: F-5a-03's verdict counted three node walks and one type walk
  written several times. An earlier step (87c5) had already made
  `Node::variables`, `map_variables`, `Type::operands` and
  `map_operands` the module's one walk each; this step makes them public
  and turns the subterm walk (`operands(node, f)`, `renumber`) into the
  public `Node::operands()` (an iterator) and `Node::map_operands(f)`,
  with every caller moved (the read-backs' `finish`, the checker's uses
  pass and scope pass, the stepper, the reader's shape check, the
  drawing). No recursion: each is one `match`.
- `Term::show_type(ty)` and `Typing::show_type(&term, ty)` return a
  `lambda::ShownType` with `Display` (default notation and limits, a
  refusal written in angle brackets, as `Term`'s `Display`) and
  `write(out, &options, &limits)`. The length bound is the printer's
  own (`type_lengths`, factored out of `Printer::new`), so a type that
  shares its operands is refused before anything is written;
  `a_type_past_the_bound_is_refused_unwritten` pins it. A typing's types
  name the checked term's atoms and type variables, so `ShownType`
  checks, before anything is printed, that the term given has every one
  the types up to `ty` name, and panics otherwise, as its docs say
  (`a_typing_s_type_over_another_term_is_refused`).

## The net

- **The gate** (capped, cores 8 to 11) passed at `tukzxrur`, the head
  before the doc-link commit, which changes comments alone: Clippy on
  the workspace and on the core crate without `parallel`, the tests
  (the behaviour lock and the readme test among them), both `cargo hack`
  runs and the ratchet. Every journey is within its ceiling; the closest
  are `lambda-check` +1.74 % and `lambda-reduce` +1.14 %, the subterm
  walk as an iterator (`Node::operands`) in place of the closure, and
  `search-qbf-20-2` +1.33 %, which this step does not reach. Two earlier
  gates failed and were fixed: one ran while an edit was half made, the
  other found `make_predicate` unused without the feature `parse`.
- **`cargo hack check --feature-powerset --depth 2 --tests -p deduxit`**
  passed (the test files `core/tests/rules.rs` and `natural.rs` changed).
- **The target sets** (`bench/targets.sh 87h2`, `bench/net-targets.sh
  87h2`, cores 2 and 3): against `86.csv`, none of 145 rows differs in
  verdict or counters; against `net-86.csv`, none of 64. Run because the
  linear builder now calls the shared bound.
- **`breaks 0.8.0`**: for this step it shows what P6 names and nothing
  else: `rules::Node::premises` (field and builder) takes
  `&[rules::NodeId]`, `rules::Node::scope` is a `ScopeId`,
  `rules::Derivation::scope` takes a `ScopeId`, and
  `lambda::Type::Atom::atom` is a `lambda::AtomId`. Everything else of
  this step is added (the builders, readers, walks, `AtomId`, `Parts`,
  `ShownType`, `Rule::ALL`, `Rule::STEPS`, `Rule::spellings`, the ids'
  `new`, `Derivation::of`). The other lines of the diff are the earlier
  steps' of 0.9.0.
- **The docs**: `cargo doc -p deduxit --all-features --no-deps`, public
  and with private items, under `-D warnings`, clean after `ntwtzyqr`;
  `nix build .#checks.x86_64-linux.manual
  .#checks.x86_64-linux.manual-links` (under the machine lock) passed.
- **Tests added**: `a_first_order_sequent_is_built_and_read` (built
  equals parsed, the readers, a foreign term, a keyword, the shared-term
  key refused), `a_derivation_is_built_from_its_inferences` (`∀L`
  checked, no tree refused, a shared-term witness refused),
  `a_typing_s_type_over_another_term_is_refused`, the type bound in
  `a_type_past_the_bound_is_refused_unwritten`, and the doc examples of
  `Formulas::variable`, `Inference::new`, `Node::operands`, `Parts` and
  `Term::show_type`; `rules_read_from_their_names` reads every spelling
  of `Rule::spellings`.

## The review

`fresh-reviewer` on Opus at `high`, once, from a fresh context, on the
four commits as they stood before the review (it read and did not run
anything, since the gate held the cores). Four findings, all held and
fixed:

1. `Derivation::new` did not bound a quantifier's witness, which the
   check writes out in its instance's key: a term of shared parts made
   `check` write 2⁴¹ terms where the JSON reader refuses the document.
   Fixed in `zmqvvovl` (`Interner::term_within`), with a test.
2. The flat vector of the lists' members could pass `u32` through the
   public builders (32 GiB of lists), and the starts would wrap and make
   two lists one. Fixed in `lovnqrwz` (`term_room` refuses it); no test,
   since the witness needs 32 GiB.
3. `Typing::show_type` with another term than the one checked panicked
   on an index, undocumented. Fixed in `ltlvysnn`: the check before
   printing, the documented panic, a test.
4. The positions' doc said a premise's member alone in its zone takes a
   position (natural deduction's `→E` takes none), and the manual left
   out "with at most one context". Fixed in `vrvwkyum`.

## Decisions and departures

- The agreed order `forall(name, body)`: 87h1's code had `(body, name)`
  for a while; the planning session confirmed the brief's order, and
  87h1 follows it.
- `eigenvariable(number)` is added beyond the agreed shape, since a
  built `∀R` or `∃L` needs an eigenvariable term (departs from the brief,
  additively).
- `Derivation::new`'s fault for inferences that are no tree is
  `Error::InvalidDerivation`, not the reader's `Error::Json`: a call is
  no document. `Term::from_parts` keeps the reader's errors, `Error::Json`
  among them (below).
- The command keeps its logic filter of the rules (`ordinary_rules`), as
  the verdict on F-4a-07 allows; the list and the spellings are the
  library's.
- The positions' order is said on `Calculus::positions`, not on a public
  `Rule` (there is none in `rules`), and no `Calculus::needs` is added.

## What the next steps must know

- **87h4 (errors)**: `Term::from_parts` answers a built term's shape
  faults with `Error::Json` ("not a lambda-term of deduxit's wire form:
  …", code `json`), the reader's error, since the check is shared. A
  front end building terms would want a malformed error without "wire
  form"; P12 may give the shape faults a variant of their own.
- **87h5 (names)**: names this step made and P13 may weigh: `ShownType`,
  `Parts`, `make_function`/`make_predicate`/`make_equality`
  (crate-private), `Rule::STEPS`, `Rule::spellings`, `fo_terms` (the
  linear sequent's name for the same reader).
- **87h8 (one path per type)**: `ordinary::Formulas` and
  `linear::Formulas` now read alike; `terms::Interner::key_within` and
  `term_within` are the one bound on a built key or term.
- The lambda journeys pay for the iterator walk (+1.74 % and +1.14 %,
  within the ceilings); a later step that needs room there can give the
  checker's uses pass a closure walk again.
