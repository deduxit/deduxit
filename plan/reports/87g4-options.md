# Step 87g4: one options value per front door, no default logic in the library (report)

Run on 2026-12-01 by one session on Opus 5.5 at `high`, in the workspace
`../deduxit-wt-step-87g1-e0ae26`, from `plan/87-refactor.md` (87g4, wave
G, no panel) and the briefs `plan/notes/briefs-87/common.md` and
`87g4.md`, on cores 2 to 15 (`MemoryMax=16G`). The base is `swwotmmt`
(87g3 reviewed). Parts P4 and P2 of the signed proposal; findings
F-arch-02, F-4b-15, F-4c-04, F-8-10, F-2a-12 and F-4a-03.

## What landed

Five changes on `sqznqutt` (the planning session's `xoyomvtt`, which
gates the serialize tests' imports by `interactive`, and 87g5's brief,
on `swwotmmt`, where this step began), in order:

- **`lzyrvynn` Take one ordinary::Options per call of ordinary logic,
  and name no logic, mode or system by default**: P4 and P2 in the
  library, the command, the bindings, the harness and the fuzz target
  `ordinary_decide`, with their tests, the wire level 32 and the
  workspace's upgrade, the manual (settings, workspace), the guide, the
  changelog's `[Unreleased]` and migration table.
- **`roqprvlv` Name the bounds' new settings keys in the four flags'
  help**: the help of `--path-length`, `--restricted-backtracking`,
  `--model-size`, `--model-worlds` and the behaviour lock's
  `help-prove` and `help-interact` (the lock's only change), a commit of
  its own.
- **`kztkoqkr` Record the options of ordinary logic and the library's
  lack of defaults in the rules**: `core.md`, `core-ordinary.md`,
  `core-search.md`, `core-batch.md`, `core-protocol.md`,
  `core-workspace.md`, `core-lambda.md`, `cli.md`, `web.md`, and the tab's
  table in `plan/web/README.md`.
- **`zuqwsvyn` Import the view's options from deduxit::view in the fuzz
  targets**: a fault 87g3's move left (departs from the plan: found
  here, not this step's change); `proof_views` and `session_steps` did
  not build, and build now. This step also found that
  `core/tests/serialize.rs` did not build without `interactive` and made
  the same fix as `xoyomvtt`, which the planning session made from
  87g3's CI; on the rebase onto it that commit became empty and is
  gone.
- **the report** (this file) with the target sets' files
  `bench/targets/87g4.csv` and `net-87g4.csv`.

### P4: one `ordinary::Options` per call

- `ordinary::Options` holds `logic`, `translation`, `method`, the four
  bounds that only ordinary logic's methods read (`path_length`,
  `restricted_backtracking`, `model_size`, `model_worlds`, with their
  `with_` methods and `DEFAULT_PATH_LENGTH` 8, `DEFAULT_MODEL_SIZE` 6,
  `DEFAULT_MODEL_WORLDS` 4) and `embedding: linear::search::Options`
  (`with_embedding`), the options of the linear search the embedding
  runs. The name `embedding` is the proposal's; it says what reads it.
- The four fields, their builders and constants are gone from
  `linear::search::Options`. Nothing under `core/src/linear` names the
  module `ordinary` (`grep -rn "ordinary::\|crate::ordinary\|super::ordinary" core/src/linear`
  prints nothing); the word stays in prose in three places (the
  parser's hint that `->` is ordinary logic's arrow, and "an ordinary
  step" twice in the session's inversion docs), which name no item.
- Every public call of ordinary logic takes `&ordinary::Options` alone,
  with no linear options beside it: `decide_within(&sequent, &options,
  &limits, stop)`, `connection::decide(&sequent, &options, …)` and
  `models::decide(&sequent, &options, …)` (both lost their `logic`
  argument too: the options name it), `negative::compare(&sequent,
  &negative::Options, &ordinary::Options, …)`, `resolution::clauses_of`,
  `normal::normalize` and `NormalForm::check`, `interpolant::interpolate`
  and `interpolant::interpolant`, and the session's `close` and `hint`
  (which lost their `translation` argument: it is the options'). A call
  that decides in a logic of its own reads only the bounds and the
  embedding of what it is given (the crate-private
  `Options::deciding(logic, method)`), and its docs say so: a normal
  form's claims (classical), the comparison's two sides, an
  interpolant's halves, the session's goals (the session's logic; its
  own method, the embedding for a propositional goal; the caller's
  translation).
- `lambda::inhabit` takes no options, as before: it builds
  `ordinary::Options::new(Logic::Intuitionistic)` (the library's
  bounds), and `enumerate`'s decisions the same. No linear options
  beside it, so nothing of P4 is left for it.
- `rules::Interactive::close` and `hint` (natural deduction's search)
  keep `&linear::search::Options`: the embedding's options are all they
  read, they are no call of ordinary logic, and P4 does not list them.
  They put the options into `ordinary::Options::with_embedding`.
- `ordinary::Options` is no longer `Copy`, `Hash` or serde (nothing
  wrote it apart from `Settings`, which now holds its own type); a
  call site that copied it clones it. The command's `decide::Read`
  boxes it (Clippy's `large_enum_variant`: 288 bytes with the linear
  options inside).

### P2: no default logic, mode or system

- `ordinary::Logic`, `linear::Mode` and `modal::System` have no
  `Default`; neither have `ordinary::Options` and `modal::Options`.
  `ordinary::Options::new(logic)` and `modal::Options::new(system)` are
  the constructors (`modal::Options` stays serde, its `system` now
  required).
- **The batch's mode**: `batch::Options::mode` and `Problem::mode` are
  `Option<Mode>`, `None` by default, and `batch::prove` answers a
  problem with neither `Error::InvalidOption` (key `mode`), tested by
  `a_problem_without_a_mode_is_answered_with_an_error`. Why this and not
  `Options::new(mode)` or a mode in every `Problem`: `Settings` holds
  `batch::Options` and must have a `Default` (every front end starts
  from it), and the command reads `batch.mode` from a settings file
  (`a_file_is_the_library_s_settings`): so the field stays, without a
  default. The library's `run`, which the command calls, never reads
  it.
- **`Settings`**: `Settings::ordinary` is a new `settings::Ordinary`
  (`translation`, `method` and the four bounds, `Default` the
  command's: none of them), without a logic: each call names it, and
  the command never read the file's `ordinary.logic`.
  `Settings::ordinary_options(logic)` makes a call's options from it,
  `search` as the embedding's. `batch.mode` is `null` by default.
- The bindings' `about` publishes no default for the linear, ordinary
  and modal suites' parameter (`web/src/calls.rs`). The rules and
  lambda suites keep their calculus's default (`LJ`, `simple`): the
  brief names a logic, a mode or a system.

### The settings keys and the wire level

- The settings keys of the four bounds moved under `ordinary`:
  `ordinary.path_length`, `ordinary.restricted_backtracking`,
  `ordinary.model_size`, `ordinary.model_worlds`. A settings file with
  the old keys, or with `ordinary.logic`, is refused as any unknown key
  is. Reading the old names for one release is not the idiom here: the
  settings are `deny_unknown_fields` throughout, 0.9.0 renames keys
  anyway (87i1, P5), and a one-release alias is code with no reader
  (no aliases before the API settles). `Reason::setting` names the new
  keys, and the command's `--help` too.
- **A stored document did change** (departs from the brief's
  expectation that the settings carry no wire level): a workspace keeps
  each recipe's and record's settings, the projection of `Settings` on
  what the operation reads, and every recipe that read `search` (a
  linear proof, an ordinary decision, interpolation or resolution) held
  the four keys there, which this build's `Settings` refuses at a run.
  So `wire::LEVEL` is 32 (`wire::ORDINARY_SETTINGS`, the first bump of
  part 2, which 87g5 adds to): a workspace is written at 32 where a
  recipe or record holds one of the four under `ordinary` (a reader of
  0.8.0 would refuse them), else at 19 as before; a document below 32 is
  upgraded as it is read (`workspace/form.rs`, `upgrade`): the four
  leave `search` in every recipe (the nodes' and the log's) and record
  and go under `ordinary` where the operation reads them now, and a
  record's bound names the new key. `the_json_form_reads_back_as_written`
  reads the 0.8.0 form of a document back to this build's bytes, every
  record current (it fails with the upgrade switched off).
- The protocol's ordinary decision, interpolation and resolution read
  `search` and the four `ordinary.*` keys (`DECIDE_READS`,
  `RESOLVE_READS`), never `ordinary.translation` or `.method`, which
  are their parameters. `the_names_list_every_operation_and_kind_once`
  now holds every key an operation reads to a key of
  `Settings::default()`'s JSON, in place of a list of prefixes.

### The front ends keep what they do

- **The command**: every flag sets the same value it did; the four
  flags set `settings.ordinary`, and the command's calls take
  `settings.ordinary_options(logic)` (`settings::ordinary`), with the
  run's own search options as the embedding's where a batch's plan runs
  one job (`decide_natively`, `by_default`), as they passed `run.search`
  before. The interpolation's method and translation stay the logic's
  defaults (`with_method(None)`, `with_translation(None)`), as before.
  **Its one default the library dropped is named once**:
  `settings::BATCH_MODE` (classical), the mode of a batch's entry where
  neither a mode flag nor the file's `batch.mode` names one.
- **The bindings' tab**: its `search` was `search::Options::default()`,
  so its four bounds were the library's 8, 6 and 4, not the command's
  none; `tab::defaults()` now names them under `ordinary` (the
  `ordinary::Options` constants), the one place. `close` and `hint` take
  `settings.ordinary_options(logic)`. The six calls that built default
  linear options (F-8-10: translate, interpolate, normalize, resolve,
  the clauses, the table and tableau) build `ordinary::Options::new`,
  the same values: passing the tab's settings there would change the
  page's answers, which the verdict on F-8-10 separates from the API
  break and this step does not do.
- The harness's runs and journeys pass the values they passed (the
  connection prover's and the model search's unbounded runs, the
  journeys' deterministic embedding).

## The net

- **The gate** at `lzyrvynn` and at the head: passed at both (Clippy on the workspace and on the core crate without `parallel`, the tests, both `cargo hack` runs, the ratchet); the gates ran on `swwotmmt`, before the rebase onto `xoyomvtt`, whose only change of code is the serialize test's two imports, which this chain carried as well.
- **The tests** (`cargo test --workspace`): every test passes at the
  head; the behaviour lock and README's, the manual's and the guide's
  examples unchanged but for the four keys in two help files.
- **`cargo hack check --feature-powerset --depth 2 --tests -p deduxit`**
  passes at the head on `xoyomvtt` (78 runs, warnings denied).
- **The bindings under Node** (`nix build
  .#checks.x86_64-linux.web-wasm-tests`, under the lock): every test
  passes (29, 4, 2, 20, 4, 9, 5, 3, 1 and 1 in its suites).
- **The manual's checks** (`manual`, `manual-links`, under the lock):
  pass at the head, with `doc-private`; a first build refused the public rustdoc's link to the crate-private `wire::ORDINARY_SETTINGS`, written in words since.
- **The fuzz targets** build (`nix develop .#fuzz -c cargo check
  --manifest-path fuzz/Cargo.toml --bins`).
- **Both target sets** (`bench/targets.sh 87g4`, `bench/net-targets.sh
  87g4`, cores 2 and 3, no build of mine beside, the planning session
  told before and after): `summary --against bench/targets/86.csv
  bench/targets/87g4.csv --counters`: no verdict differs, and of the 145
  problems both decide alike on one thread none differs in a counter;
  `net-87g4.csv` against `net-86.csv` likewise for its 64.
- **The ratchet**, the base `swwotmmt` and the head measured in this
  same workspace: one journey moved by 0.05 % or more,
  `workspace-run` 3 049 471 to 3 053 987 instructions (+0.15 %, 3 heap
  blocks more: the writer's test for the level reads each recipe's
  settings). Nothing fell, so no ceiling is lowered. The ordinary
  journeys that stand far below their ceilings (`ordinary-pigeons`
  −3.1 %, `session-ordinary` −2.1 %) stood there at the base too.
- **`breaks 0.8.0`**: this step's lines, under cargo-semver-checks:
  `ordinary::Options` no longer derives `Copy` and `Hash`; the parameter
  counts of `ordinary::decide_within`, `models::decide`,
  `interpolant::interpolate`, `connection::decide` and the session's
  `Interactive::close` and `hint`; `linear::search::Options`'
  `DEFAULT_PATH_LENGTH`, `DEFAULT_MODEL_SIZE`, `DEFAULT_MODEL_WORLDS`,
  its four `with_` methods and its four fields removed;
  `ordinary::Options::with_logic`, `with_translation`, `with_method` no
  longer `const` (the struct holds the linear options, whose pool is
  dropped at run time). Under cargo-public-api's diff, beside those:
  `Default` removed from `linear::Mode`, `modal::System`,
  `ordinary::Logic`, `ordinary::Options`, `modal::Options`; serde removed
  from `ordinary::Options`; `modal::Options`' `Deserialize` without the
  `Default` bound; the new signatures of `negative::compare`,
  `resolution::clauses_of`, `normal::normalize`, `NormalForm::check`,
  `interpolant::interpolant`; `batch::Options::mode` an `Option<Mode>`
  and `with_mode(Option<Mode>)`; `Settings::ordinary` a
  `settings::Ordinary`, `Settings::with_ordinary(settings::Ordinary)`;
  added: `ordinary::Options::{new, embedding, with_embedding, the four
  fields and their with_ methods, the three DEFAULT_ constants}`,
  `modal::Options::new`, `settings::Ordinary` with its six fields and
  `with_` methods, `Settings::ordinary_options`. `batch::prove`'s line
  changed only in how rustdoc spells the search options' path
  (`linear::Options` for `linear::search::Options`), the same type. All
  of it is P4's and P2's; nothing else of this step shows.

## What the web client must change when it moves its pin

When `deduxit.github.io` moves its pin past this chain:

- **`about`'s parameters**: the linear, ordinary and modal suites'
  `parameters[0]` have no `default` any more (the rules and lambda
  suites keep theirs). Make `default` optional in `About`
  (`src/lib/api.ts:63`, `default?: string`), and change the two tests
  that read it: `src/lib/suites.test.ts:41` (a new tab's start equals
  `about`'s default: compare with the page's own start, or only for the
  suites that still name one) and `src/lib/modal.test.ts:38`
  (`parameters[0].default` is `"K"`: drop it, K stays first in
  `values`). The page's own starts (`suites.ts`, `start`) are the
  defaults now; nothing else of the client reads `default`.
- **`about`'s `level`** is 32.
- **Settings**: the client sends no `search.path_length`,
  `search.restricted_backtracking`, `search.model_size`,
  `search.model_worlds` and no `ordinary.logic` (grep of `src/`), so no
  stored setting changes. The tab's settings (`defaults()`) now have
  `ordinary` with the translation, method and the four bounds (8, 6, 4,
  as before under `search`) and no `logic`, and `batch.mode` `null`; the
  page reads only `limits.work` of them.
- **Workspaces**: a stored or linked workspace of 0.8.0 (level 19)
  reads as before (`workspace_open`, `read_trusted`: the four keys
  moved on reading, its records kept); one with a decision, an
  interpolation or a resolution of ordinary logic is written at level
  32, which a module of 0.8.0 refuses, so the client does not roll its
  pin back past this chain without dropping such documents.

## Records

- The changelog's `[Unreleased]`: four entries under "What breaks"
  (one options value per call; no default logic, mode or system;
  `Settings::ordinary` and the moved keys; the wire level 32) and the
  bindings' `about`, six rows of the migration table, the 0.8.0 fix's
  line that named the old keys updated; the earlier "The wire level is
  31" headline reworded, since the level is 32 now.
- The manual: `settings.md` (the four keys under `ordinary`, no logic in
  the settings, `batch.mode` `null`, where the bounds apply),
  `workspace.md` (level 19 or 32).
- The guide (`skills/deduxit/reference.md`): `ordinary::Options::new`
  and the call's one options value, `decide_within`'s signature, the
  transformations' signatures, the workspace's level, `modal::Options::new`.
- The rules: listed under `kztkoqkr` above; `core.md` lists
  `settings::Ordinary` among the marked types and says how the linear
  suite names no other suite now.
- The help: the four flags name their keys under `ordinary`.

## Reviewer

`fresh-reviewer` (Opus 5.5 at `high`) read the chain as it stood before
the last commits (`lzyrvynn`, then with the rules and the fuzz fix) with
the brief. It compared every call site's options before and after (the
core's calls, the protocol, the command's native decisions, the batch,
the session, the transformations, the bindings and the tab, the
harness, the fuzz targets) and found none that reaches an engine with
other values; it found the workspace's upgrade complete (nodes, the
log's swaps, records, a record's bound) and the `reads` lists right.
Its findings, each answered:

1. The guide still stated the old signatures of `negative::compare`,
   `normal::normalize`, `resolution::clauses_of` and
   `interpolant::interpolate`: corrected in `lzyrvynn`.
2. The guide and the workspace's rustdoc said level 19 alone: corrected
   (19, or 32 where a node decides, interpolates or resolves an
   ordinary sequent).
3. The new line of `settings.md` said `ordinary` applies only under
   `--logic`, but `seq translate`, `seq normalize`, `interpolate` and
   `resolve` read the bounds too (its witness: a settings file with
   `ordinary.path_length` 1 turns `seq translate` of a first-order
   sequent unknown): the page now says the translation and the method
   apply under `--logic` and the bounds wherever an ordinary sequent is
   decided, and `cli.md` says so too. (Before this step the same was
   true of `search.path_length`.)
4. The behaviour lock's change was inside the code commit: split out as
   `roqprvlv`, with the help text it follows and a body saying why.

Its question, whether `lambda::inhabit` should take `&ordinary::Options`:
answered under "What the next steps must know". Its note on the client's
two tests is in the section on the client. The rustdoc of the
`Serialize` impl linked the crate-private `wire::ORDINARY_SETTINGS`,
which the manual-links check (the site's rustdoc) refused; the doc says
level 32 in words now (found by the check, not the reviewer).

## What the next steps must know

- **87g5 adds to level 32** (`wire::ORDINARY_SETTINGS` is 0.9.0's
  level so far): its forms go at 32, and the constant's name and
  `wire.rs`'s row widen to what it adds; the workspace's `upgrade`
  (`workspace/form.rs`) is where a document below 32 is brought up, and
  a later move of a settings key adds to it.
- **87i1** (P5, the settings per suite): `settings::Ordinary` is the
  start of the `ordinary` table, and `Settings::ordinary_options(logic)`
  takes `search` as the embedding's options; when `search` becomes the
  linear suite's table, the embedding's options need a home of their own
  (most likely `ordinary.embedding`), and the protocol's `DECIDE_READS`
  and `RESOLVE_READS` follow. The command's one named default is
  `settings::BATCH_MODE`; the logic, mode and system defaults P1 gives
  the subcommands go beside it. The tab names its bounds in
  `tab::defaults()`.
- **F-8-10's behaviour change is not done**: the bindings' six
  transformations still decide with the library's bounds and the linear
  search's defaults, not the tab's settings (now named, `Options::new`);
  passing the tab's would change what the page answers, a step of its
  own.
- **`lambda::inhabit` takes no options**: the brief's "follows" is read
  as its internals following (it builds `ordinary::Options::new` and
  passes no linear options). If it should take `&ordinary::Options`, that
  is an addition for P13 or 87h.
- `ordinary::Options` is 288 bytes now (the linear options inside):
  pass it by reference, box it in an enum (`cli/src/decide.rs`'s
  `Read`).
