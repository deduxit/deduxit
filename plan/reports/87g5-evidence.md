# Step 87g5: the Kripke model in one place, and the evidence inside the verdict (report)

Run on 2026-12-01 and 02 by one session on Opus 5.5 at `high`, in the
workspace `../deduxit-wt-step-87g1-e0ae26`, from `plan/87-refactor.md`
(87g5, wave G, panel) and the briefs `plan/notes/briefs-87/common.md`
and `87g5.md`, on cores 2 to 15 (`MemoryMax=16G`). The base is
`mnvyollv` (87g4 reviewed). P3's row for `kripke` and P11 of the signed
proposal; findings F-arch-21, F-4a-12, F-arch-13, F-arch-23, F-2a-09,
F-1c-03, F-4d-13, F-4b-04 and F-4c-05. F-6b-10 is not done (below).
The workspaces `../deduxit-wt-87g5-gate`, `-panel` and `-base` (jj
workspaces `wt-87g5-*`) hold only the gates' and the panel's build
trees and empty changes, for the housekeeping.

## What landed

Nine changes on `mnvyollv`, in order (with this report, ten):

- **`qzmzurps` Put the Kripke model's checks and MODEL_CELLS in
  deduxit::kripke** (P3, F-arch-21, F-4a-12): `kripke.rs` became
  `kripke/` with the model (`mod.rs`), ordinary logic's check
  (`forcing.rs`: `Model::forcing`, `refutes`, `Forcing`) and modal
  logic's (`truth.rs`: `Model::frame_fault`, `truth`, `Truth`), each
  moved unchanged from `ordinary/countermodel/mod.rs` and
  `modal/model.rs`; `MODEL_CELLS` is `kripke::MODEL_CELLS`. `Frame` and
  `CHECKED` stay modal logic's (frame conditions are that suite's
  notion). The model's docs say what the arrows are in each suite's
  reading. `kripke::Model` lost its `Display`, which was ordinary
  logic's reading ("below"): each suite's `Countermodel` prints the model
  in its own words (`Model::order` and `Model::relation`, crate-private),
  and the command's own modal printer `worlds_text` went. The command's
  text output is byte for byte what it was (the lock, the panel).
- **`xlwtpzzx` Say on the verdicts and refutations what each value has
  passed** (F-arch-23, F-2a-09, F-1c-03, F-4d-13): docs only, on
  `linear::Verdict`, `Outcome::checked` (a read or built outcome's flag
  is the document's word), `Refutation` (every kind but `Exhausted` is a
  certificate `Disproof::check` verifies), `Exhausted`, `Disproof::new`
  (unchecked) and the four countermodel types (their fields are claims
  `check` checks; inside a verdict a search returned they passed it).
- **`ooyqzpqo` Carry the countermodel inside Verdict::NotValid** (P11,
  F-arch-13): `ordinary::Verdict::NotValid(Option<Counterexample>)` and
  `modal::Verdict::NotValid(Option<Counterexample>)`; the outcomes'
  fields and the engines' (`sat::Outcome::model`,
  `grounding::Outcome::structure`, `models::Outcome::{structure,
  kripke}`) went. `Counterexample::check` runs the check of its kind;
  `Verdict::counterexample()`, `Counterexample::{kripke, structure,
  kripke_structure}` and `From` each countermodel type. The ordinary and
  modal `Verdict` docs say which values are certificates and which a
  search's word.
- **`tvxvsprq` Keep a normal form's and an interpolant's results
  private** (F-4b-04): accessors, and `NormalForm::unchecked(form,
  sequent, steps, result)`.
- **`wvpwtxrr` Give a first-order refutation's read-back as a Result**
  (F-4c-05): `Answer::Refuted { refutation, derivation: Result<Box<Derivation>, Error> }`.
- **`txvwmwxk` Write a first-order refutation's read-back error in the
  error's form**: `not_read_back` is the library's error form at wire
  level 32; the constant `RELEASE_0_9` (was `ORDINARY_SETTINGS`) and its
  row name every form 0.9.0 changed; the behaviour lock's
  `resolve-paramodulation-json` changes for that alone (the commit says
  why); the manual's JSON Schema and `resolution.md` follow.
- **`kwtqvwxv` Pin the forms of wire level 32**: `core/tests/wire/level-32.txt`
  (a level-32 workspace, read back byte for byte, and the first-order
  resolution, written again byte for byte) and `the_thirty_second_level_reads`.
- **`mumkmppr` Record the countermodel in the verdict and the moved
  model checks in the text**: the changelog's breaking entries (and a
  line under "Changed" for the docs) and twelve rows of the migration
  table, the guide's library passages, and the rules files `core.md`,
  `core-ordinary.md`, `core-modal.md`, `cli.md`.
- **`woqlpzxy` Lower the ratchet's ceilings where the counts fell**: a
  commit of its own (below).

### Decisions (each marked where it departs)

- **The name `Counterexample`**, the proposal's suggestion: `Evidence`
  is what `Valid` carries, `Countermodel` is already the name of a
  variant's type in each suite (`ordinary::Countermodel`,
  `modal::Countermodel`), and `Refutation` is linear logic's and
  resolution's. One enum per suite, the same name and shape, not one
  shared at the root: a root enum would name ordinary and modal types,
  and only `errors` names every suite. Variants `Kripke`, `Structure`,
  `KripkeStructure` (ordinary) and `Kripke` (modal), each boxed, each
  marked `#[non_exhaustive]` with the enum.
- **The outcomes' JSON is unchanged** (departs from the plan's
  "*changes JSON forms*" for the outcomes): the ordinary outcome already
  has one key per kind (`countermodel`, `structure`, `kripke_structure`)
  and the reader refused each beside another verdict, so the forms
  already have the enum's shape; one tagged key would have cost every
  front end a migration for nothing it can say. The reader now also
  refuses two of the keys at once (no release wrote such a document).
  The JSON forms that change at level 32 in this step: first-order
  resolution's `not_read_back` (F-4c-05). I told the planning session
  this at the start; no answer came before the end.
- **The model's methods in one place.** The checks moved into
  `kripke/` as methods of `Model` (the brief's "in `deduxit::kripke`,
  each method once"), not onto each suite's `Countermodel` (F-arch-21's
  own proposal), so `kripke` names both suites' sequents in its
  signatures: the one root module besides `errors` that does
  (`core.md` says so). `Model::refutes` stays public beside
  `ordinary::Countermodel::check`, which calls it (removing it is not
  named by the proposal).
- **`Interpolant` has no unchecked constructor** (an interpretation of
  "a constructor of an unchecked value", checklist item 4): its check is
  the two decisions it holds, and it never had a `check` a value from
  elsewhere could go through, so there was no use to keep; a constructor
  would hold outcomes it does not have. `NormalForm::unchecked` keeps
  the use the private fields removed.
- **A paramodulation step's read-back stays `Error::ReadBack`** (kind
  defect, code `read_back`), though it is a known limit, not a fault:
  making it another error changes the command's text (`resolve` prints
  the error's message) and the JSON's code, which this step must keep.
  A follow-up for 87h or 87i.
- **F-6b-10 (LaTeX and Typst tables of propositional and modal
  countermodels) is not done**: it is in the plan's list of findings but
  not in the brief's "What it is for", it is additive (four new
  functions, snapshots, the export check, the manual's format chapter,
  the guide and the command's `--format latex|typst` on a "not valid"),
  and it touches nothing this step's parts change. I asked the planning
  session at the start; no answer came. A step of its own, or 87h.

## The net

- **`gate`** at each commit that touches code, each in a workspace of
  its own: `qzmzurps` passed (before a later fix of two doc links of its
  module docs, which no part of the gate reads; the private docs' build
  below covers them), `ooyqzpqo` passed, `tvxvsprq` passed (Clippy, the tests and both
  `cargo hack` runs in one run, whose ratchet I spoiled by moving its
  workspace, and the ratchet in a run of its own), `wvpwtxrr`,
  `txvwmwxk`, `kwtqvwxv` and the head `woqlpzxy` passed (`xlwtpzzx` and
  `mumkmppr` are docs and text, the head's gate covering them).
  The manual's example `prove --logic intuitionistic --format latex
  --timeout 10s '~(forall x. p(x)) |- exists x. ~p(x)'`
  (`docs/src/ordinary-logic.md:853`) needs about 14 s on one of cores
  9 to 15 in a debug build, on the base's code as on the head's: the
  readme test failed there on three runs (`tvxvsprq` twice, `wvpwtxrr`
  once) and passed on cores 2 to 8, so the gates ran there. It is the
  model search's time, not this step's (a note for the planning session:
  the example wants `machine` or a longer limit).
- **`cargo hack check --feature-powerset --depth 2 --tests -p deduxit`**
  at the head: 78 of 78, no warning (a first run found `iltp.rs`'s
  import of `Counterexample` unused without `sat`, fixed in `ooyqzpqo`).
- **Nix checks** under the machine lock at the head: `wire-schema` (130
  documents, 29 of 118 forms, 0 failures), `web-wasm-tests`, `manual`,
  `manual-links` and `doc-private` passed (a first run found three
  links of module docs to the moved methods and one to
  `Verdict::NotValid(_)` unresolved, fixed in `qzmzurps` and
  `ooyqzpqo`). `cargo doc -p deduxit --all-features --no-deps` with
  `-D warnings` is clean, with and without private items.
- **The target sets** were not run: nothing under `core/src/linear`
  changed but two doc comments (`search/outcome.rs`,
  `search/refutation/mod.rs`), and nothing the linear suite calls
  changed (the moved checks are ordinary and modal logic's).
- **The ratchet** passed at every gate, within every ceiling. The base
  `mnvyollv` and the head measured beside each other on this machine
  (`ratchet`, the same build flags): every journey within 0.05 % but
  `ordinary-sat-classical`, 21 006 962 to 21 031 180 instructions
  (+0.12 %, the SAT method's model now carried in its verdict). The
  rises over the ceilings the gates print (`refute-classical` +1.7 %,
  `search-qbf-20-2` +1.3 %, `render-typst` +0.9 %, `lambda-check`
  +0.7 %) stand at the base too. `ratchet --lower` at the head lowered
  the ceilings of the journeys more than 0.3 % below them (`woqlpzxy`),
  all of them as far below at the base (`ordinary-pigeons` −3.1 %,
  `race-set-up` −2.8 %, `session-ordinary` −2.1 %, `batch-families`
  −1.8 %, `workspace-run` −1.4 %, `ordinary-models` −1.4 %, and others).
- **The behaviour lock**: one file changed,
  `resolve-paramodulation-json` (`txvwmwxk`, its message says why);
  every other output of the command is byte for byte as before (the
  lock and the readme test at each gate, and the counterexamples
  member's 18 000 side-by-side calls).
- **`wire::upgrade` and the stability test**: `level-32.txt` holds a
  workspace read back byte for byte and the first-order resolution
  written again byte for byte; every earlier level's file reads as
  before.

## The panel and the reviewer

Run on the chain's head (`mumkmppr` before the fixes below), each in a
workspace of its own, the counterexamples member against a build of the
base beside it.

- **Argument** (`panel-argument`, Opus, `high`): the moved checks are
  the same code but `NodeId(id as u32)` → `NodeId::new(id)`, the same
  cast; the ordinary printer is byte for byte the old `Display`, the
  modal one the old `worlds_text` but for a `⊥` no modal model reaches
  (`shape` refuses `falsity` first); at every producer and reader of a
  countermodel the same model is computed, with the same checks and
  stop calls in the same order, attached to "not valid" alone.
  **Finding**: the reader's refusal of a countermodel beside another
  verdict said "a countermodel" for all three keys, where it named the
  key ("a structure", "a Kripke structure"). Answered: the three
  messages are back (`ooyqzpqo`), with
  `an_outcome_holds_one_countermodel_of_one_kind`, which pins them and
  the new two-key refusal, which no test covered.
- **Counterexamples** (`panel-counterexamples`, Opus, `high`): both
  commands side by side on about 18 000 calls (`prove` in every logic,
  method and system, text and JSON, `check` of each build's outcomes by
  both, ordinary and modal model checks with cycles, loops, duplicate
  arrows, missing worlds and `falsity`, first-order models, `resolve`,
  `interpolate`, `seq normalize`, `interact --logic … close`, `term
  inhabit`, `grade`, the batch, the workspace), and an independent
  Python Kripke checker on 5 000 models that agreed with both builds. No
  verdict and no model check's answer changed; `resolve`'s JSON changed
  as claimed (1 of 161 first-order inputs). **Findings**: (1) the same
  message as above, answered; (2) a hand-edited ordinary outcome with
  two countermodel keys, which both builds' `check` read before (the
  first by key order), is now an error (exit 2), and `grade` calls it
  an answer that does not read (exit 1, was unknown, exit 3). Kept: the
  type holds one countermodel, and no release wrote such a file; the
  changelog says what `check` and `grade` now answer (departs from
  "behaviour is kept", for malformed documents alone). Differences in
  counters of searches a time limit stopped, and in the embedding's
  counters on one thread from run to run, were the same within each
  build.
- **Integers** (`panel-integers`, Sonnet, `high`): worlds, arrows and
  `world` at 0, len, len + 1, `u32::MAX − 1`, `u32::MAX` through every
  moved method, the `MODEL_CELLS` boundary (2 097 152 worlds of a
  64-formula sequent accepted, 2 097 153 refused with the same bytes as
  the base) and the memory bound, the printers with a world past the
  model, the reader's keys, and `NormalForm::unchecked` with every id at
  `u32::MAX` over about 1 000 calls of `claims` and `check`: no wrap, no
  panic, the moved checks byte-identical to the base, `unchecked`'s ids
  refused or unused. No finding. It could not run `web-core-wasm32`
  (refused by the classifier); by reading, every product the moved
  checks index with is below `MODEL_CELLS` (2²⁷) before it is formed.
- **Fresh reviewer** (`fresh-reviewer`, Opus, `high`, on
  `mnvyollv..woqlpzxy`): nothing breaks soundness or behaviour; it ran
  the command's lock and readme tests. **Findings**: (1) the manual and
  the schema called `read_back` a kind (it is the code; its kind is
  `defect`): fixed in `txvwmwxk`; (2) `ordinary::Verdict::NotValid`'s
  docs left out the connection prover among the searches whose "not
  valid" has no countermodel: fixed in `ooyqzpqo`; (3) F-6b-10 is not
  done: recorded above, the planning session's call.

## `breaks 0.8.0`

At the head, against 0.8.0 (it shows every step of 0.9.0 so far; this
step's lines, all named by P3's `kripke` row and P11):

- `ordinary::Verdict::NotValid` and `modal::Verdict::NotValid` changed
  kind (a unit variant now holds `Option<Counterexample>`);
  `ordinary::Counterexample` and `modal::Counterexample` added.
- `ordinary::MODEL_CELLS`, `ordinary::Forcing` and `modal::Truth`
  missing (now `kripke::MODEL_CELLS`, `kripke::Forcing`,
  `kripke::Truth`); `impl Display for kripke::Model` removed.
- Fields removed: `ordinary::Outcome::{countermodel, structure,
  kripke}`, `modal::Outcome::countermodel`, `sat::Outcome::model`,
  `grounding::Outcome::structure`, `models::Outcome::{structure, kripke}`,
  `first_order::Answer::Refuted::not_read_back` (and its `derivation`
  changed type).
- `NormalForm::{form, sequent, steps, result, checks}` and
  `Interpolant::{first, second, first_outcome, second_outcome}` no longer
  public fields (cargo-semver-checks reports them as removed and as
  "now doc-hidden"); the methods of those names and
  `NormalForm::unchecked` added.

Nothing else on its list comes from this step (its other failures, 16 in
all with one minor, are 87g1 to 87g4's: `Reason`, `notation`, `terms`,
`view`, `session`, `ordinary::Options`, the defaults).

## The wire level

Level 32 (`wire::RELEASE_0_9`, which 87g4 opened as `ORDINARY_SETTINGS`)
gets one form from this step: first-order resolution's `not_read_back`,
the error's object (`{"code", "kind", "message", "details"}`) where
level 29 wrote its message. The ordinary and modal outcomes keep their
keys, by the planning session's decision (2026-12-02, unattended): one
key per kind of countermodel, which the reader refuses two of or one
beside another verdict, is the externally tagged form serde gives an
enum, and it spares the client a change. First-order resolution's
document is written only (`FirstOrder` has no reader, as at 0.8.0), so
`wire::upgrade` has no reader of it and none of 0.8.0's
`not_read_back` string to keep; a document of 0.8.0 holding it is read
by no call before or after this step. F-6b-10 is out of this step by the
same decision, to be scheduled as a step of its own after wave G.

## What the web client must change when it moves its pin

Nothing, for this step's changes. It reads `countermodel` (`model`,
`world`, `worlds`) of ordinary and modal outcomes
(`src/lib/ordinary.ts`, `transforms.ts`, `modal.ts`, `written.ts`,
`islands/*`) and nothing of `structure`, `kripke_structure` or
`not_read_back`; those keys and their forms are unchanged but
`not_read_back`, which no call of the bindings the client makes returns
outside a workspace's `ordinary.resolve` of a first-order sequent, and
the client reads no key of that document. The bindings' calls and
answers are unchanged. A workspace or a resolution document written at
level 32 is read by the module the client pins with it.

## What the manual's JSON Schema says now

`docs/src/wire.schema.json`: first-order resolution's `not_read_back` is
`{"$ref": "#/$defs/error"}` (the error's form, described), the entry
written at level 29, or 32 where it holds that key. The ordinary and
modal outcomes' entries are unchanged.

## What the next steps must know

- Every "not valid" holds its countermodel: write
  `Verdict::NotValid(Some(Counterexample::…))` or `NotValid(None)`, never
  a field beside it; `Verdict::with_counterexample` (crate-private)
  attaches an engine's model to its "not valid" only.
- `kripke::Model` prints only through a suite's `Countermodel`; the
  modal reading takes the failing world (`Model::relation`).
- `NormalForm` is built outside the crate only by `unchecked`;
  `Interpolant` only by `interpolant` and `interpolate`.
- Wire level 32 is `wire::RELEASE_0_9`: a later step of 0.9.0 that
  changes a form adds it to that constant's row and to
  `core/tests/wire/level-32.txt`.
