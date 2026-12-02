# Step 87h4: errors a front end can act on (report)

Run on 2026-12-02 by one session on Opus 5.5 at `high`, in the workspace
`../deduxit-wt-step-fixup-45-1f3d3d`, from `plan/87-refactor.md` (87h4,
wave H, beside 87h1 and 87h2, no panel, changes the API and JSON forms)
and the briefs `plan/notes/briefs-87/common.md` and `87h4.md`, on cores
8 to 11 (`MemoryMax=8G`, four jobs and test threads). The chain began
on `qsrqtmso` (main with 87h1 and fixup-49, then 87h2 and its review)
and is rebased onto main's `vtusvxpt` (87h2 landed with its 32-bit
Clippy fix), as the planning session asked; the net ran there.
Part P12 of the signed proposal; findings F-6a-15, F-5b-05, F-4e-06,
F-6a-13 and F-8-05, each read with its verdict; and the brief's two
"Also" sections (87h1's families gate, 87h2's `Term::from_parts`).

## What landed

Seven changes, then this report:

- **`yypxuymx` Build the generated families without the feature parse**
  (87h1's "Also"): no `cfg` on `linear::families`, on
  `Error::FamilySize` and `FamilyIndex` or their arms; the sentence left
  the crate docs' feature list and the manual's feature table. One test
  of the families (the Lambek translations, which parse their originals)
  and its helper keep `parse`.
- **`suvrvwnt` Name Error's variants after their stable codes**
  (F-6a-13): `Version` → `UnsupportedVersion`, `Model` →
  `InvalidModel`, `Structure` → `InvalidStructure`, `InvalidRefutation`
  (clauses) → `InvalidClauseRefutation`, `Reduction` →
  `ReductionRejected`, `Unsupported` (Rocq) → `NoCertificate`. Every
  code is unchanged. The verdict's correction holds: `Check`,
  `Refutation`, `Net` and `Refused` have several codes by their content
  and keep their names, so the reader's trap of `Refutation` beside
  `InvalidRefutation` is gone by the clauses' rename. Six rows of the
  changelog's migration table; `core.md` states the naming rule.
- **`xxrukvyl` Refuse a step with one error and one code in every
  session** (F-4e-06): `Error::Step(RefusedStep)`, `RefusedStep`
  (root, non-exhaustive) `Linear(linear StepError)`, `Ordinary(ordinary
  StepError)` (both behind `interactive`) and `Calculus(Box<StepFault>)`
  (a rule file's session, natural deduction among them, and a
  refutation of clauses by hand). `Error::OrdinaryStep` and
  `StepRefused` are gone; the code is `step` in every session, where a
  rule file's and a refutation's was `step_refused`. Messages, kinds and
  `details` are unchanged (each reason writes its own form: `kind` for
  the two sessions' `StepError`, `fault` for a `StepFault`). `From` the
  three reasons into `Error`. The manual's schema, the guide, the
  bindings' docs and tests follow. A workspace whose record holds a
  refusal is written at level 32 (below).
- **`lxqrxqqv` Name the world, node, rule or symbol of a checker's fault
  as data** (F-6a-15, F-5b-05): `InvalidModel` and `Countermodel` gain
  `world`, `InvalidStructure` `world` and `symbol`,
  `InvalidDerivation` `node`, `InvalidCalculus` `rule`, each an
  `Option`, `None` where the fault has no such place; `details` writes
  them (`null` for none). The message is the `reason` text as before.
  Every site that builds one sets the place it knows: the Kripke
  forcing check (the world that breaks the logic's condition, the world
  above that fails growth, the world where the arrows go round, the
  model's world for a sequent not refuted), the modal truth check (the
  frame fault's first world, the model's world), the finite structure's
  up-front pass (the constant, function or predicate), the Kripke
  structure's (its world and symbol), the rule-file checker (the node,
  and the root for a root inside a scope), the LK and LJ checker and
  `Derivation::new` (the inference), the converters `from_ordinary` and
  `from_tableau` (the inference or node), and the calculus compiler (the
  rule, where its fault is wrapped with the rule's name). A
  `Countermodel` made from an `InvalidModel` or `InvalidStructure`
  keeps the world. Focused tests: the forcing check's world
  (`ordinary/countermodel/mod.rs`), the finite structure's symbol
  (`finite.rs`), and in `core/tests/rules.rs` the failing node and the
  calculus's rule.
- **`nrznmuvq` Refuse built lambda-term parts with an error of their
  own** (87h2's "Also"): `Error::MalformedTerm { reason }` (code
  `malformed_term`, kind malformed, "not a lambda-term: …") from
  `Term::from_parts`; the JSON reader turns it into `Error::Json` with
  the same words, so a document's error is as before
  (`a_document_that_is_no_term_is_refused` unchanged,
  `built_parts_that_are_no_term_are_malformed` new).
- **`rnknvvyq` Build the bindings' refusals with the library's
  constructors** (F-8-05): `Error::unknown_name(what, name, known)`,
  `Error::json(form, message)`, `Error::invalid_option(key, message)`
  and `rocq::Unsupported::NoEvidence` (last, fieldless enum rule).
  `Failure::refused` is gone; every refusal the bindings wrote by hand
  (`web/src/calls.rs`, `ordinary.rs`, `rules.rs`, `workspace.rs`,
  `web-tab/src/lib.rs`, `web-render/src/lib.rs`) is the library's error
  written by its `Serialize`: an `unknown_name` lists `details.known`.
  The `no_countermodel` code of `ordinary_model_drawing` and
  `ordinary_model_certificate` is the protocol's `invalid_option` with
  key `inputs` (the verdict's choice between the two: the bindings take
  the protocol's code, so `core-protocol.md`'s "No new error code"
  stands). The bindings' refusals of a document stay `json` (a test and
  the client read that code), their messages now the library's ("not a
  workspace action of deduxit's wire form: …"); a side that is neither
  `left` nor `right` is `unknown_name` and a goal or position that is no
  integer from 0 to 2³² − 1 `invalid_option` naming it (both were
  `json`, whose words, "not a … of deduxit's wire form", would call
  valid input a broken document: the review's sixth finding).
  `Failure::json` stays: it writes a serde_json error with its line and
  column, which the library's `Json` has no place for.
- **`umpnoswu` Pin a workspace whose record holds a refusal at wire
  level 32**: `core/tests/wire/level-32.txt` gains a third line, read and
  written back by `the_thirty_second_level_reads`.

## The wire level

An error written alone has no level. The documents that hold an error's
form: a workspace's record (`End::Refused`, the error's JSON as text)
and first-order resolution's `not_read_back` (at 32 already). A
workspace with any refused record is now written at
`wire::RELEASE_0_9` (32), since its error forms are 0.9.0's (one code
for a refused step, a fault's place in `details`); the rule is any
refused record, not only one whose form changed, since the record holds
the error as text and telling the forms apart would mean parsing it.
A 0.8.0 workspace read and written again with a refused record goes to
32. `wire.rs`'s row, `core-workspace.md`, the manual's workspace chapter
and the guide say so.

The command's own records that hold an error stay at their level:
`check --format json` (level 1, `Checked`'s `error`) and a batch
record's `"verdict": "error"`. Their error forms only gain keys in
`details` (`world`, `node`, `rule`, `symbol`), and a key an older reader
may ignore raises no level (`wire.rs`'s rule); the code that changed,
`step`, cannot reach them, since neither holds a session's step. A
workspace record can, which is why it alone moves (the review's fourth
point, a question it left to the planning session).

## What does not change

Every code but `step_refused` (gone into `step`, as F-4e-06 asks) and
the bindings' `no_countermodel` (now the protocol's `invalid_option`),
every kind, and every library message. The command's output: the
behaviour lock passes untouched (`core/tests/lock.rs`,
`cli/tests/lock.rs`, README's and the manual's examples). The bindings'
messages of their own refusals change to the library's words.

## The net

All at the head on `vtusvxpt`, cores 8 to 11 unless said:
- **The gate** passes (`systemd-run … taskset -c 8-11 nix develop -c
  gate`): Clippy (the workspace and the core crate with its defaults),
  `cargo test --workspace` (39 test binaries, every one ok; the behaviour
  lock untouched), both `cargo hack` runs, and the ratchet within every
  ceiling. Its largest rises: lambda-check +1.74 %, search-qbf-20-2
  +1.33 %, lambda-reduce +1.14 %, render-typst +1.12 %; no ceiling was
  lowered (none fell past its tolerance). Its note on cache misses
  (ordinary-ljt, session-rules) is no failure.
- **The tests in every pair of features** (`cargo hack check
  --feature-powerset --depth 2 --tests -p deduxit`, warnings denied):
  78 sets pass, after one fix (`RefusedStep`'s import in
  `core/tests/rules.rs` under `interactive`).
- **The target sets** (cores 2 and 3, the planning session's leave):
  `bench/targets/87h4.csv` against `86.csv`, no verdict differs and 0 of
  145 problems decided alike differ in any counter; `net-87h4.csv`
  against `net-86.csv`, none differs and 0 of 64.
- **`breaks 0.8.0`**: of its list (every part-2 step so far), this
  step's lines are what P12 names: `Error::Version`, `Model`,
  `Structure`, `InvalidRefutation`, `Reduction` and `Unsupported`
  renamed, `OrdinaryStep` and `StepRefused` folded into
  `Step(RefusedStep)` (whose payload changed type), the new fields
  `world`, `symbol`, `node` and `rule`, `MalformedTerm`, `RefusedStep`,
  `rocq::Unsupported::NoEvidence`, `From<StepFault> for Error` and the
  constructors `unknown_name`, `json` and `invalid_option`. Nothing of
  the families shows (lifting a gate adds nothing to the API with every
  feature).
- **Nix checks** under the machine lock: `wasm` (Clippy for 32 bits),
  `web-wasm-tests`, `doc-private`, `manual`, `manual-links` and
  `wire-schema` all build.

## The fresh review

`fresh-reviewer` on Opus at `high`, once, before the last gate. Its
findings and what became of each:
1. `lambda::read::FORM` unused without `serialize` (the gate's `cargo
   hack` found it too): gated, in `nrznmuvq`.
2. `wire.rs`'s level-32 row lacked the workspace with a refusal: added,
   in `xxrukvyl`.
3. The manual's workspace chapter and the guide gave a closed list of
   what puts a workspace at 32: both name a refused run now, in
   `xxrukvyl`.
4. The command's `check --format json` and batch records hold errors at
   level 1: kept, with the reason under "The wire level" above (only
   keys added; `step` cannot reach them). The planning session may
   decide otherwise.
5. `RefusedStep` missing from `core.md`'s list of marked types: added.
6. The bindings' `json` refusals of a side word and of a number read as
   a broken document: now `unknown_name` and `invalid_option`; the
   refusals of a document keep `json` and the library's words.

It found every message, kind and code unchanged where it should be,
every place named right, the `Details` arms, `CODES` and the schema in
agreement, and the level-32 pin read back byte for byte.

## What the web client must change when it moves its pin

Nothing it reads breaks (grep of `../deduxit.github.io/src`, read only):
- it branches on none of `step_refused`, `no_countermodel`,
  `no_certificate` or `unknown_name`, and reads no `details.known`;
- it reads `json` for an opened document (`state.tsx:1171`), which the
  bindings keep;
- `ModelCheck.tsx` reads `invalid_model` and strips "the Kripke model is
  wrong: " from the message (`kripke.ts`, `refusalWords`), both
  unchanged.

What it may take up: `details.world` of an `invalid_model` (the world to
mark in the model editor, in place of reading it from the sentence),
`details.node` of an `invalid_derivation` and `details.rule` of an
`invalid_calculus` in the custom calculus editor, and `details.known` of
an `unknown_name`.

## Departures and open points

- **The place as fields, not a fault enum per checker.** P12 says "a
  structured fault for each checker"; each checker's faults stay text,
  with the world, node, rule or symbol beside them as data, as
  `IllTyped`'s `node` and `span` and `InvalidClauseRefutation`'s `step`
  already were (F-5b-05's verdict asks exactly that). An enum of every
  fault of the Kripke, structure, rule-file and calculus checks would be
  some sixty variants and was not asked by the brief's "names its
  world, node or rule as data, prints as today's message" (departs from
  the plan only if P12 meant enums).
- The shared term evaluator of the two structure checks
  (`countermodel/semantics.rs`) passes no symbol: its faults are behind
  the up-front pass, which names them first.
- `Failure::json` keeps writing its own form (above).

## What the next steps must know

- 87h5 (names) renames on top of these: the variants named after codes
  are the rule now (`core.md`), and `RefusedStep` is a new root name it
  may reconsider with the session names.
- A new fault of the four checkers sets its place where it knows one.
- A front end builds its own refusals through `Error::unknown_name`,
  `json` and `invalid_option` (`core.md`'s decisions, `web.md`).
