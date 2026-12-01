# Step 87g3: `view` and `session` (report)

Run on 2026-12-01 by one session on Opus 5.5 at `high`, in the workspace
`../deduxit-wt-step-87g1-e0ae26`, from `plan/87-refactor.md` (87g3, wave
G, no panel) and the briefs `plan/notes/briefs-87/common.md` and
`87g3.md`, on cores 2 to 11 (`MemoryMax=16G`). The base is `vsmtqyyk`
(87g2 with its review and this brief). P3's rows for `view`, `session`
and `Labels::Table`; findings F-1b-01, F-arch-07, F-4e-03, F-4f-09,
F-1b-04 and F-5a-09.

## What landed

- **`osqywwto` Move the view's and the sessions' shared types to root
  modules view and session** (F-1b-01, F-arch-07, F-4e-03, F-4f-09):
  - `core/src/view.rs` holds `InfId`, `ViewOptions`, `Layout`,
    `Structural` (from `linear/proofs/derivation/view.rs`), `TextOptions`
    (from `linear/proofs/fmt.rs`), `Labels` and `OpenGoal` (from
    `linear/proofs/style.rs`), public at `deduxit::view` alone, and the
    label markup's parser and marks (`parts`, `plain`, `superscript`,
    `RUN`, `LITERAL`, `RAISED`, crate-private), with the markup's
    description as the module's docs.
  - `ViewOptions`' linear fields keep their types where they were:
    `Compact`, `Sides` and `ClassicalSides` stay in `linear::proofs`
    (they say how a linear derivation is unfolded; the brief names the
    seven types and no more). `ViewOptions::two_sided(&Proof)` stays a
    crate-private method written in the linear module.
  - The trait `Drawn` is crate-private in `export` (`export/drawn.rs`,
    `crate::export::Drawn`); `linear::proofs::style` is private and holds
    the linear rules' label tables, `Labels::markup(Named)` and the
    linear `Drawn` impl.
  - `core/src/session.rs` (feature `interactive`) holds `GoalId` (from
    the linear session's module), `Inverted` and `Options` (from
    `invert.rs`), public at `deduxit::session` alone; their docs name
    both sessions.
  - Every import of the crate, the command, the bindings, the harness
    and the tests follows; `linear`, `linear::proofs`,
    `linear::proofs::derivation` and `linear::proofs::interactive`
    re-export none of them (grep: no `pub use` of any of the ten names
    anywhere in `core/src`).
  - No rename: `view::ViewOptions` and `view::TextOptions` read twice
    "view"/"options", but `Options` alone would clash in every file that
    also imports a suite's `Options`, and the names are the ones every
    caller knows.
- **`plootops` Key a label table by the rule's name, so every suite's
  drawing takes it** (F-1b-04, F-5a-09), the one change of behaviour:
  - `Labels::Table(BTreeMap<String, String>)`, keyed by the name a
    derivation's steps write; `Labels::given(name)` (crate-private) looks
    it up.
  - Linear rules: by `Named::name`, then by any key that `Named::spelled`
    (the non-allocating core of `Named::from_str`) reads as the rule, so
    every key 0.8.0 took (`-oL`, `&L1`, `*`, …) reaches the same rule.
    Labels of the linear derivations are therefore unchanged with any
    table that 0.8.0 read; `every_label`'s snapshots and the behaviour
    lock are unchanged.
  - LK and LJ: `ordinary::Rule::name`; lambda-terms: the `NAMES` column
    of the calculus (`→I`, `⊗E`); rule files: the rule's name in the file,
    a discharging rule's label being the user's label followed by its
    marks (`Drawing::named`: per label the rule and where its marks
    begin).
  - `Drawn::markup` returns `Option<Cow<str>>`, for that concatenation
    alone; every other implementor borrows.
  - The doc comments of `latex`, `typst`, `svg` and
    `ordinary::Derivation::write_text` that said a table leaves LK and LJ
    upright now say it applies.
  - Tests (`core/tests/export.rs`), one per suite:
    `a_label_table_reaches_a_linear_derivation` (by name and by `-oL`,
    the other rules upright; the classical two-sided view from
    `zwklskkt` on),
    `a_label_table_reaches_a_derivation_of_lj` (`→L`),
    `a_label_table_reaches_a_typing_derivation` (`→I`),
    `a_label_table_reaches_a_derivation_in_a_rule_file` (NJ's `→I`, its
    mark `³` kept, `∨E`'s marks untouched).
- **`xulqmosr` Say in the styles' help that a label table names the
  rules of every suite**: the `--style` long help no longer lists the
  linear rules as the only keys; the behaviour lock's four help files
  (`help-check`, `help-interact`, `help-prove`, `help-seq-print`) change
  in that line alone, a commit of its own.
- **`qomnkmlo` Record the root modules view and session and the
  labels' reach**: the changelog's `[Unreleased]` (two bullets under
  "What breaks", ten rows of the migration table, one bullet under
  "Changed"), the manual (`output-formats.md`: what RULE is, and an
  example of `labels.table.→R=⊃I` on an LJ derivation, which the readme
  test runs; `library.md`: where the view is set), the guide for AI
  models (`reference.md`: the key's reach, the two modules, the
  `view::ViewOptions::structural` path), and the rules files (`core.md`'s
  layout, its table and its two lists of marked types; `core-export.md`
  on `Drawn`, the markup's home and a bullet on the table's key;
  `core-derivations.md`, `core-ordinary.md`, `core-lambda.md`; the paths
  of `core-export.md` and `core-derivations.md` take the root's
  `view.rs` and `session.rs`; `claude-infra.md`'s list).
- **`zwklskkt` Label the classical two-sided view by a table too**
  (the planning session's decision, below): `TwoSided`'s `markup` looks
  a table up by `ClassicalRule::name` through `Labels::linear`, which the
  linear rules' lookup now shares; `a_label_table_reaches_a_linear_derivation`
  checks `⊗L` and `*L` there; the docs of `Labels::Table`,
  `core-export.md`, `core-derivations.md` and the changelog's "Changed"
  line follow. The gate passed at the head.
- **`qzwkyywu` Take the last of two spellings of one linear rule in a
  label table, as 0.8.0 did** (the reviewer's second finding, below):
  the scan over spellings runs from the table's end, and
  `a_label_table_reaches_a_linear_derivation` keys `par` and `|` and
  expects the latter's label.

## Departures and decisions

- **The classical two-sided view takes a table too** (decided by the
  planning session, unattended, after this session's first report, which
  had left it upright under the brief's "a linear drawing must not
  change with any labels"; that sentence was meant for the drawings that
  already took a table): its rules' names (`⊗L`, `⊸L`, `⅋R`, `~L`) are
  those a user labels, and the linear ASCII spellings of the names it
  shares reach it as they reach the linear rules (`Labels::linear`, one
  lookup for both). Its open goal stays unlabelled. Commit `zwklskkt`
  below.
- **An unknown key is kept and unused** (the brief's default, but its
  premise differs from the code): in 0.8.0 a key that no linear rule
  had was refused when the JSON or `--style labels.table.RULE=LABEL` was
  read (`Named`'s reader). A refusal cannot stay: a rule file's names are
  known only once the file is read, so the reader cannot tell a typo
  from a rule file's rule; and refusing at the drawing a key the drawn
  derivation lacks would refuse a settings file whose one table serves
  several suites (the page and the command keep one `styles` value).
  So a table now reads any key, which the changelog says under
  "Changed".
- **No JSON form changed, so `wire::LEVEL` stays 31**: the table is
  still `{"table": {RULE: LABEL}}`; it is part of the styles and
  settings, which carry no wire version; every table 0.8.0 wrote reads
  as before (its keys were `Named::name`s or spellings `Named::spelled`
  reads). What changes is that more keys are accepted. The web client
  (`deduxit.github.io`) sets no label table (grep of `src/`), so its
  stored settings read unchanged and it needs nothing.
- **`rules::GoalId` stays the rule files' own type** (F-4e-03 names it):
  P3's row moves the linear `GoalId`, and merging the rule-file
  session's into it belongs with P14's one description of the sessions.

## The net

- **The gate** at each commit that touches code, capped (cores 2 to 11,
  16 GiB; 2 to 15 and 14 jobs from the last run on, the planning
  session's word): passed at `osqywwto` (after one run that failed on
  two doctests still naming `linear::ViewOptions`, fixed before the
  commit), at `plootops`, at `qomnkmlo`, whose code is `xulqmosr`'s
  (that commit's code is a doc comment; the gate ran the readme test over
  the new manual example and the lock over the new help), at
  `qzwkyywu`, and at the head `zwklskkt`.
- **Docs**: `cargo doc -p deduxit --all-features --no-deps`, public and
  with private items, `-D warnings`: clean at the move and at the head.
- **Features**: `cargo check -p deduxit --no-default-features` alone and
  with `interactive`, `latex`, `serialize`, `svg`, all targets, clean;
  the gate's two `cargo hack` runs cover the rest.
- **Nix checks**, under the machine lock: `manual`, `manual-links` and
  `web-wasm-tests` (the bindings' imports changed) built and passed at
  the head.
- **The target sets**, on cores 2 and 3 (announced to the planning
  session before and after), at `qomnkmlo` (`qzwkyywu` touches the label
  lookup alone, which no search reaches): `bench/targets/87g3.csv`
  against `86.csv`, no verdict differs and none of the 145 problems
  decided alike differs in a counter; `net-87g3.csv` against
  `net-86.csv`, likewise for its 64.
- **The ratchet**, instructions at the base and at the head measured in
  this same workspace, at the head `zwklskkt` (the base checked out here for the run: in another
  workspace's path the counts of identical code moved by up to 1 % on
  the small journeys, the paths being part of the binary), every journey
  that moved by 0.05 % or more:

  | journey | base | head | change |
  |---|--:|--:|--:|
  | render-latex | 5 762 027 | 5 765 962 | +0.07 % |
  | render-typst | 4 766 045 | 4 768 346 | +0.05 % |

  The label of an inference is a `Cow` now; nothing else of a journey's
  path changed. Nothing fell, so no ceiling is lowered; every journey is
  within its tolerance (`render-typst` stands at +0.89 % over its
  ceiling, +0.84 % at the base). At `qomnkmlo` and `qzwkyywu` the two
  stood at +0.10 % and +0.09 %, and no other journey moved by 0.05 %.
- **`breaks 0.8.0`**: this step's lines are, under cargo-semver-checks,
  `enum_missing` (`Labels`, `OpenGoal` at `linear::proofs` and
  `linear::proofs::style`, `Structural`, `Layout` at `linear::proofs`
  and `linear::proofs::derivation`), `struct_missing` (`InfId` and
  `ViewOptions` at `linear`, `linear::proofs` and
  `linear::proofs::derivation`; `TextOptions` at `linear::proofs`;
  `GoalId` at `linear`, `linear::proofs` and
  `linear::proofs::interactive`; `Inverted` and `Options` at
  `linear::proofs::interactive`) and `module_missing`
  (`linear::proofs::style`); in cargo-public-api's diff, those items
  removed and added at `view::` and `session::`, `Labels::Table`'s key
  (`String` for `Named`), and every signature that names one of them
  under its new path (the exports' `labels` fields and `with_labels`,
  the sessions' calls taking `GoalId` and `ViewOptions`, `Settings`'
  `interactive`). Nothing else of this step; the other lines are
  earlier steps' and in the changelog.
- **Checklist greps**: `grep -nE "^pub (struct|enum)" core/src/view.rs
  core/src/session.rs` lists the ten types; `Drawn` is `pub(crate)` in
  `export/drawn.rs`; no `pub use` of any of them in `core/src`.

## The reviewer

`fresh-reviewer` on Opus 5.5 at `high`, on the chain `osqywwto` to
`qomnkmlo`, with the brief and the session's four decisions to judge.
Two findings, both reproduced and answered:

- **The guide said `prove --help` lists the rules' names**
  (`skills/deduxit/reference.md`), which the new help no longer does.
  Answered in `xulqmosr`, the help's commit: the sentence says it lists
  every option.
- **Two ASCII spellings of one linear rule** (`par` and `|`, the only
  such pair) took the first in the table's order, where 0.8.0's map
  keyed by `Named` kept the last (the front ends read a table through a
  sorted JSON value): `--style labels.table.par=x --style
  labels.table.|=y` labelled `⅋` `x` at the head and `y` in 0.8.0.
  Answered in `qzwkyywu` with a test; since every rule's name sorts
  after its spellings, "the last key that names the rule" is 0.8.0's
  choice in every case.

It found the rest sound: the index-to-name tables of every suite, the
rule files' `named` offsets, the outputs without a table, `TwoSided`,
the moved paths (none left under `linear`), the migration table, the
four tests (each can fail), and decisions 1, 3 and 4.

## What the next steps must know

- `deduxit::view` and `deduxit::session` are the paths; the linear
  suite's `ViewOptions` fields `Compact`, `Sides`, `ClassicalSides` are
  still in `linear::proofs`. 87g4 (one options value per front door)
  meets `ViewOptions` at its new path.
- `rules::GoalId` is still separate from `session::GoalId` (P14).
- 87g5 is still the first step to change a JSON form (the wire level).
