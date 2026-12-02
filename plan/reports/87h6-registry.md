# Step 87h6: the protocol's registry and the library calls the front ends lack (report)

Run on 2026-12-02 by one session on Opus 5.5 at `high`, in the workspace
`../deduxit-wt-step-87g1-e0ae26`, from `plan/87-refactor.md` (87h6,
wave H, after 87h5, no panel, changes the API) and the briefs
`plan/notes/briefs-87/common.md` and `87h6.md`, alone on cores 4 to 15
(`MemoryMax=16G`, twelve jobs and test threads). The chain is on
`woxxswur` (main with 87h3, 87h5 and its review, and the brief). The
first half of P14 and P15 of the signed proposal, and the findings
F-arch-10, F-arch-11, F-8-06, F-8-13, F-8-16, F-8-04, F-7a-17, F-5b-02,
F-7b-10, F-8-07, F-8-09, F-8-11, F-6a-07, F-8-01, F-7b-14 and F-7b-15,
each read with its verdict.

## What landed

Eight changes of code, then the records and this report:

- **`yyuzuynk` Read a document in one call, tell a linear document by
  its keys, and make a proof's net public** (F-8-04, F-7a-17, F-8-16,
  F-8-01, F-7b-14, P15):
  - `wire::read::<T>(text, &limits)` (feature `protocol`, which brings
    serde_json, as the verdict of F-8-04 asked): `upgrade` and `end()`
    in one call. The protocol's private `document` is it.
  - `linear::Document::read(text, &limits)`, a `#[non_exhaustive]`
    enum (`Sequent`, `IllSequent`, `Proof`, `Outcome`, `Disproof`,
    `Session`, `Net`) told by its keys in one documented order
    (`history`, `links` with `vertices`, `verdict`, `refutation`,
    `nodes`, `hypotheses`), and `kind()`; a test per form
    (`every_form_is_told_by_its_keys`, as F-8-16's verdict asked).
  - `linear::nets::Net` public (`Plain`, `Boxes`) with `Net::of(&proof,
    mode, &limits, stop)` (the choice with the `Placement::Cut`
    fallback, which 87b had made crate-private for the protocol),
    `forest`, `criterion`, `len`, `occurrence`, `links`, `cuts`,
    `is_correct`, `written_in`, `Display`, `Serialize`, `From` each
    structure; `export::svg::proof_net(&net, step, …)` draws either.
  - The protocol's `input` and `net_of` read through `Document`, any
    other form read as a proof or a structure so that the errors are
    0.8.0's. The command's `read_document` and `read_proof` read
    through `wire::read` (`whole`, F-7a-17); its `net_of` calls
    `Net::of`. Every read of a document in the bindings goes through
    `wire::read`, or picks its reader by the document's form; their
    `Probe`, `Ill`, `Boxes` and `Nodes` probes and their own `Net`
    went.
- **`nzkqzqxs` Give the library one table of the built-in calculi by
  name** (F-5b-02, F-7b-10, F-8-07): `rules::BUILT_IN`, `rules::NAMES`
  and `rules::built_in(name, &limits)` (feature `protocol`), which also
  makes `G3` and a system's name into `modal::calculus`. The command's
  and the bindings' tables of thirteen rows and the bindings' `NAMES`
  went; the protocol's three-row lookup reads the table (it is asked
  only for LK, LJ and LM, as both verdicts said). The command still
  matches a name in any case.
- **`vltxqzko` Label the statistics of ordinary logic's methods and the
  modal tableau in the library** (F-7b-15): `ordinary::Search::counters()`
  and `modal::Statistics::counters()`, each counter a `linear::Counter`
  (key, label, meaning) with its value; the command's two hand tables
  went, and the behaviour lock pins every method's `--stats` unchanged.
- **`movnumvz` Give the workspace's states and ends and the id newtypes
  serde forms** (F-8-11, F-6a-07): a `Serialize` written by hand for
  `workspace::{State, Cause, End}` (the page's forms, which a derive
  cannot write, F-8-11's verdict; `states_and_ends_write_the_forms_a_page_reads`);
  `serde(transparent)` serialize and deserialize on `OccId`,
  `VertexId`, `ProofNodeId`, `FrameId`, `linear::NodeId`, `Atom`,
  `FoTermId`, `rules::{NodeId, ScopeId, TermId, GoalId, LineId}`,
  `session::GoalId`, `view::InfId`, `workspace::NodeId`, and serialize
  alone on `ordinary::NodeId` and `modal::NodeId` (they have no public
  constructor, so reading one would be a back door). The bindings'
  `state_of`, `end_of` and the hand maps of `Cost` and `Class` went
  (their `"other"` fallbacks with them), and the error forms
  (`serialize/errors.rs`) write 25 ids by their serde form. The lock,
  `serialize.rs` and `stability.rs` pin the bytes: unchanged.
- **`vusuxrwm` Make the protocol's registry a value in the page's
  order, open to outside suites, with `lambda.render`** (F-arch-10,
  F-arch-11, F-8-06, F-8-13, F-8-09, P14's first half):
  - `protocol::Registry` (`registry.rs`): `all()`, `new(&[suites])`
    (refuses two suites, operations or kinds of one name), `suites`,
    `suite`, `operation`, `kind`, `read`, `summary`, `run`, `check`,
    `statement`, `catalogue`; its name lists are read off the suites and
    kept once per distinct list (the `known` of `UnknownName` is
    `'static`). The static `SUITES`, `OPERATIONS` and `KINDS` went;
    `KINDS` had named no lambda kind (F-arch-11). The free functions
    are `Registry::all()`'s.
  - The order is the page's: ordinary, linear, modal, lambda, rules.
  - `Suite` gains `parameter()` and `statement()` with default bodies
    (an addition, not a break), so `statement` is each suite's; the
    modal suite's label is `Modal`, as the page names it (F-8-06's
    verdict: one name to choose).
  - Constructors for an outside suite (F-arch-10, the record's open
    trait): `Kind::new`, `Operation::new`, `Parameter::new`,
    `Promise::new`, `Produced::new`, `Part::new`, `Limit::new`, `Check::whole`
    and `Check::of` public; `an_outside_suite_joins_a_registry` writes
    one in a test and runs it through a registry and a workspace.
  - The workspace holds its registry: `Workspace::in_registry`,
    `registry`, `read_in`, `read_trusted_in`; every lookup and run of a
    recipe goes through it.
  - F-8-13: one `Format` and two feature-gated lists (`TEXT_FORMATS`,
    `DRAWN_FORMATS`) in `shared.rs`; `lambda.export`'s unknown format
    now lists only what the build writes; `From<&Reason>` and
    `From<&resolution::Bound>` for `Limit` in place of seven hand
    copies.
  - F-8-09: the operation `lambda.render` (a `lambda.term` to the shared
    kind `term`, `reads` the check's), as the verdict narrowed it; the
    bindings' `printed` (inhabit, enumerate, reduce) calls it.
  - The bindings' `about` is the registry's suites with each one's
    label and statement parameter, and what the module serves of it
    (`served`); `describe` follows `about`.
- **`pmprvkvv` Keep the workspace unwind safe**: `breaks 0.8.0`
  showed `Workspace` and `Edit` no longer `UnwindSafe`/`RefUnwindSafe`
  (the registry holds `&dyn Suite`); `Suite` asks `RefUnwindSafe` beside
  `Sync`, and a `const` assertion holds the workspace's auto traits.
- **`rqzupywl` Pick each reader by the document's form, as before, and
  keep a packed workspace's registry** (the fresh review's findings):
  `linear::Document::form_of(text) -> DocumentForm` is the second call
  the brief asked for ("one that tells which document a text is"); the
  protocol's `input` and `net_of` and the bindings' `read`, `read_as`,
  `ill_of` and `net_in` pick their reader by it exactly as their probes
  did, so an outcome given to the bindings' net calls is read as its
  proof again and a malformed input gets 0.8.0's error
  (`a_wrong_linear_input_gets_the_proof_s_error`); `Workspace::pack`
  keeps the registry (`an_outside_suite_joins_a_registry` packs too).
- **`owwppwqn` Mark the proof's `Net` non-exhaustive**: core.md's rule
  for every open public enum; the command refuses a kind it does not
  show (`invalid_option` key `net`) and the bindings' `net_in` one they
  do not draw, so their matches after it are exhaustive.

## What changes for a user

Behaviour kept, but where the brief or a finding named it:
- the protocol's, the catalogue's and `about`'s suites in the page's
  order, and the modal suite's label `Modal` (both the brief's);
- the bindings' six reads that took text after a document refuse it
  (F-8-04 named it), and the `json` error of trailing text, and of a
  text that is no JSON object where a call tells a linear document by
  its keys, is the library's (`details` the form and message) where the
  bindings wrote the line and column;
- `deduxit check` of a document with text after it: "not a derivation
  of deduxit's wire form: trailing characters …", the library's words,
  where the command said "not a derivation in JSON: more follows it"
  (departs from the brief's "every output kept": the brief also asks
  that `read_document` use the library's call, and the library's error
  is the one message; no test or example pinned the old words);
- an unknown kind's error lists lambda-terms' kinds (F-arch-11);
- `lambda.export`'s unknown-format error lists only built formats.

No JSON form changed: no wire level moved. The protocol's `linear.net`
fix of F-8-01 had landed before this step (`net_of_proof`, 87b); here it
became the public `Net::of`.

## What the web client must change when it moves its pin

Read in `../deduxit.github.io/src` (read-only):
- `src/lib/clausal.test.ts:30` reads `about.suites[1].transformations`:
  the ordinary suite is `suites[0]` now; find it by `suite ===
  "ordinary"` instead. Every other read of `about` finds a suite by its
  key (`suites.test.ts`, `modal.test.ts`, `transforms.test.ts`), and the
  label `Modal` is the client's own `suites.ts` name already.
- The workspace view's `state`, `end`, `cost` and `class` keep their
  forms; the `"other"` fallback the bindings wrote for an unknown state
  or cost is gone (no such value exists).
- A refused read of trailing text now throws `json` with `details`
  `{form, message}`: the client branches on `code` alone.

## The net

- **The gate** (Clippy on the workspace and on the core crate without
  `parallel`, `cargo test --workspace`, both `cargo hack` runs, the
  ratchet) passed at `owwppwqn` and again at `rqzupywl`, the code's
  head, with the same counts.
  The ratchet: every journey within its ceiling; the largest moves
  `lambda-check` +1.74 %, `lambda-reduce` +1.14 %, `render-svg` +0.86 %,
  `session-linear` +0.81 % (the protocol's and the export's code moved
  around them; no journey runs this step's new calls), the misses moved
  on four journeys, which the ratchet reports and does not judge.
- **`cargo hack check --feature-powerset --depth 2 --tests -p
  deduxit`**: clean (the test files' imports changed).
- **Clippy per feature set** of the core crate (default, none,
  `protocol`, `protocol,latex`, all): clean; `unreachable_pub` and
  `unnameable_types` with all features: only
  `ordinary::decide::CONNECTION_WORK`, which predates the step.
- **Both target sets** on cores 2 and 3 (the planning session's slot):
  `bench/targets/87h6.csv` and `net-87h6.csv` against `86.csv` and
  `net-86.csv`: no verdict differs, and none of the 145 and 64 rows
  decided alike differs in any counter.
- **The behaviour lock** and README's, the manual's and the guide's
  examples (`cargo test -p deduxit-cli --test lock --test readme`):
  unchanged, `--stats` of every ordinary method and of modal logic
  among them.
- **Nix**, under the machine lock: `web-wasm-tests` (the bindings'
  tests under Node), `budget` (the bindings' module 2 973 946 bytes at
  `gzip -9`, under its 3 020 000; the renderers' 1 655 788),
  `doc` and `doc-private`: passed at `pmprvkvv`, and again at
  `rqzupywl`.

## The fresh review

`fresh-reviewer` on Opus at `high`, once, on the chain up to
`pmprvkvv` with the records. It found four points, each with a
witness, all answered in `rqzupywl` and the records:
1. `Workspace::pack` dropped the registry (a packed workspace of an
   outside suite refused its own recipes and marked the refusal
   current). Fixed, and the test packs.
2. The bindings' net calls refused an outcome document, which the proof
   reader takes, after `net_in` read by `Document::read`. Fixed by
   `form_of` (an outcome is a proof there), with a test.
3. The error of a malformed linear input changed in the protocol and the
   bindings (another kind's reader answered, `{"version": 1}` a
   sequent's error), against the rules file's claim. Fixed in the
   protocol, its probe's form names too, with a test; in the bindings
   the reader is the old one again and only a text that is no JSON
   object gets the library's `json` form, which the changelog says.
4. `linear::Document` did not say it needs the feature `protocol`.
   Fixed, on `DocumentForm` too.

It checked and found sound: the keys' order against every former probe,
`Registry::new`'s duplicate check and `kept`, the workspace's reader
threading its registry, the bytes of `State`, `Cause`, `End` and of the
ids in the error forms, `rules::built_in`'s `G3` reading, `lambda.render`'s
`reads`, the statistics' labels, `about`, and each finding against its
verdict.

## `breaks 0.8.0`

cargo-semver-checks' 21 failures and the public API's diff are the whole
of 0.9.0 so far; of this step's items they show:
- additions: `protocol::Registry` and its methods, the `new`
  constructors of `Kind`, `Operation`, `Parameter`, `Promise`,
  `Produced`, `Part` and `Limit`, `Check::whole` and `Check::of` made
  public, `From<&Reason>` and `From<&resolution::Bound>` for `Limit`,
  `Suite::parameter` and `Suite::statement` (default bodies),
  `Workspace::{in_registry, registry, read_in, read_trusted_in}`,
  `wire::read`, `linear::{Document, DocumentForm}`, `linear::nets::Net`,
  `export::svg::proof_net`, `rules::{BUILT_IN, NAMES, built_in}`,
  `ordinary::Search::counters`, `modal::Statistics::counters`,
  `Serialize` for `workspace::{State, Cause, End}` and serde on the ids;
- one change: `protocol::Suite`'s supertrait `RefUnwindSafe` (in the
  changelog's breaking list);
- the auto-trait failure it showed (`Workspace`, `Edit` no longer unwind
  safe) is answered at `pmprvkvv` by that supertrait, which the `const`
  assertion in `workspace/mod.rs` holds at compile time (the semver run
  was not repeated).

Nothing else of the list is this step's (the other failures are 87g4's,
87g5's, 87h3's and 87h5's, which their reports list).

## Departures and open points

- The command's trailing-text message (above), marked "(departs from the
  brief)".
- F-8-04's other front-end sites are left with their own words: the
  command's `io.rs` sequents, `calculus.rs` rule files, `interact`'s
  `load`, the workspace file and `modal.rs` (each adds its own context
  to a refusal, which the behaviour lock pins in places); the fuzz
  targets and the harness keep `upgrade` (they test or time the reader
  itself).
- F-8-13's `exported()` helper, one function for "write a drawable in a
  format", is not made: the drawables differ per suite (a session, a
  proof, a model, a typing), and the verdict's own correction (a list
  per set of formats) is what landed.
- The bindings' `describe` table `SUITES` stays in its own order;
  `describe` writes `about`'s, the registry's.
- `ordinary::decide::CONNECTION_WORK` is an unreachable `pub` (the
  `unreachable_pub` check, which predates this step).

## What the next steps must know

- **87h7 (the session over JSON)**: `Suite` takes new methods with a
  default body only; `Registry::new` is how the bindings can link the
  suites a page uses (P25); `linear::Document` already tells a session
  from the other linear documents.
- **87h8**: the free functions of `protocol` and `Registry`'s methods
  are two paths to one thing (kept: the free ones are
  `Registry::all()`'s short form); the command keeps a borrowed view
  `Net<'a>` beside the library's `Net` (its elimination borrows each
  step's structure).
- **87i1**: `rules::built_in` makes the `G3…` calculi; the command's
  `calculus.rs` matches built-in names in any case before it.
