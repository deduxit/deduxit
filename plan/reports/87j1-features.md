# Step 87j1: the features (report)

Run on 2026-12-02 by one session on Opus 5.5 at `high`, in the workspace
`../deduxit-wt-step-fixup-45-1f3d3d`, from `plan/87-refactor.md` (87j1,
wave J, no panel; changes the features) and the briefs
`plan/notes/briefs-87/common.md` and `87j1.md`, on cores 10 to 15
(`MemoryMax=8G`, six jobs and test threads; 87i1 beside on 4 to 9). The
chain was made on `xszylxnv` (main with wave H, 87h8 and its review)
and rebased onto `kuvnumpo` (87h8's treefmt fix) at the planning
session's word before the last gate. P24 of the
signed proposal, theme I1 (F-arch-22, F-6a-17, F-6a-04, F-arch-16,
F-arch-17) with each verdict, and the author's answer to section 13: the
feature with the data model and the checkers without the engines is added
now.

## What landed

Four changes, each with its records (changelog, manual, crate docs, rules
files, CLAUDE.md):

- **`lqlkttrw` Merge the features latex, typst and svg into one feature
  export** (F-arch-22): every `cfg` on the three is `feature = "export"`,
  the `any(…)` of them collapsed by script and read by hand; `png` and
  `pdf` turn it on; the manifests of the command, the web module, the
  tab's crate and the harness name `export`; the compat crate `linlog`
  keeps its 0.2.0 names, each now `deduxit/export`; `modules/checks.nix`'s
  `wasm` check lists it. Seven default features where there were nine.
- **`zpxutvqx` Take the rule forms out from behind serialize** (F-6a-04,
  F-arch-16 with its verdict's three points): the forms of a rule file
  (`CalculusForm`, `ConnectiveForm`, `ZoneForm`, `RuleForm`,
  `PremiseForm`, `PatternForm`, `SequentForm`) moved from the private
  `serialize/rules.rs` to `rules/form.rs`, their serde behind `cfg_attr`
  and the hand-written readers (`Once`, `Nested`, `DEPTH`) behind the
  feature; `rules` and modal logic's `calculus`, `search`, `decide` and
  Rocq certificates build without serde, and so do the rules' drawings,
  Fitch proofs and the session (with `interactive` and `parse`). The
  built-in rule files (`LK` … `NM_DEFINED`, `BUILT_IN`, `NAMES`,
  `SCHEMA`) are JSON text and stay behind the feature, with
  `ordinary::natural` and `ordinary::written`; the crate docs say both.
  Not a break (it adds builds); a line under "Changed".
- **`ostrlulx` Name the JSON feature serde** (F-6a-17, C-SERDE): the
  feature `serde = ["dep:serde"]`, every `cfg` and every doc's "feature
  `serialize`", the manifests, the guide's feature list (which also still
  named `latex`, `typst`, `svg`) and the rules files; the private module
  `serialize` keeps its name. The compat crate keeps `serialize`, mapped
  to `deduxit/serde`.
- **`uuupwnzy` Put the engines behind a default feature search**
  (F-arch-17, the author's answer to section 13). Measured first, below;
  the name and the set:
  - **`search`**, on by default (a feature that removes things would not
    be additive); `interactive`, `sat` and `parallel` turn it on, and
    `protocol` through `interactive`.
  - **Behind it**: the linear engines (`additive`, `focus`, `horn`,
    `inverse`, `net`, `essential`, `planar`, the dispatch, the pool) and
    the front door's search passes (`prove`, `prove_within`,
    `prove_goal`, `race`, `search_task`, `prepare`, `Task`, `Finished`,
    `BuiltIn`, `Engine::implementation`), the batch's runner (its
    `Options` stay: `Settings` holds them), ordinary logic's `decide`,
    `decide_within`, `gives_way`, `EVIDENCE_WORK` and the methods `ljt`,
    `connection`, `resolution`, `interpolant`, the claims' check of
    `normal` (`NormalForm::check`, `normalize`, `normalize_within`) and
    `negative::compare` (`Comparison`, `Agreement`), the `Search`
    variants `Ljt` and `Connection`, the modal tableau and `decide`,
    `lambda::inhabit` and `enumerate`, and their JSON forms.
  - **Without it**: the data model, the readers, every checker, the
    exports, the outcome types and their checks, and
    `linear::search::prove_with` with the passes it runs after an outside
    engine (the checks, the counts' refutations, the classical refuter).
    Three pieces moved out of engine files for that: `goal_fragment` to
    `search/front.rs`, modal logic's `Member` and `formula` to
    `modal/decide.rs` (`Outcome::check` reads them), `atoms_of` to
    `ordinary/formulas.rs` (the normal forms and the protocol read it).
  - Every gated public item says "Needs the cargo feature `search` (on by
    default)"; the dead items of a build without it were found by the
    compiler's own dead-code warnings and gated by script, and the tests
    that run a search name `search` in their `cfg` (six integration
    tests at their top, the unit-test modules at theirs).

## The measurement (F-arch-17's "measure first")

deduxit alone (`cargo clean -p deduxit`, dependencies built), three
builds each, cores 10 to 15, six jobs, 87i1 building on 4 to 9 beside:

| build | dev, ms | release, ms | rlib dev | rlib release |
|---|---|---|---|---|
| `--no-default-features` at the base (before `search`) | 13 291, 13 562, 12 754 | 41 199, 41 994, 41 937 | 192 329 546 | 31 586 166 |
| `--no-default-features --features search` | 12 978, 13 271, 12 949 | 42 567, 42 869, 41 684 | 192 414 538 | 31 593 162 |
| `--no-default-features` (no engines) | 8 224, 9 816, 10 394 | 29 058, 26 648, 25 884 | 125 050 180 | 20 749 276 |

So the engines are about a quarter of the dev build (median 9.8 s
against 13.0 s; the dev runs without them were noisy), 38 % of the
release build (26.6 s against 42.6 s) and 35 % of the library's size.
That is not small, which is why the set is the whole of every suite's
search rather than the linear engines alone: the ordinary, modal and
lambda searches all call into them.

## The net

- **The gate** (`gate`, capped on 10 to 15) passed on the head: clippy
  (the workspace, the core crate alone), the workspace's tests, both
  `cargo hack` runs, the ratchet within its ceilings.
- **The tests in every pair of features**: `cargo hack check
  --feature-powerset --depth 2 --tests -p deduxit` passed (62 sets).
- **Nix checks** under the machine lock: `features`, `features-tests`,
  `wasm`, `doc`, `doc-private`, `manual`, `manual-links`,
  `web-wasm-tests` all built.
- **The fuzz targets** build (`nix develop .#fuzz -c cargo check
  --manifest-path fuzz/Cargo.toml --bins`).
- **`breaks 0.8.0`**: this step adds only `feature_missing` for `latex`,
  `typst`, `svg` and `serialize` (the migration table's two rows); the
  public API with every feature is otherwise as before it (the items
  moved are crate-private).
- **The target sets** (cores 2 and 3 with the planning session's
  leave, on the chain rebased onto `kuvnumpo`): `bench/targets.sh 87j1`
  against `bench/targets/86.csv`, no verdict differs and none of the 145
  problems both decide on one thread differs in a counter;
  `bench/net-targets.sh 87j1` against `net-86.csv`, no verdict differs
  and none of the 64 differs in a counter.
- **The web module's budget**: `nix build .#checks.x86_64-linux.budget`
  passed.
- **Docs and doc tests without `search`** (after the review):
  `cargo doc -p deduxit --no-deps --no-default-features` with no
  feature, `serde`, and `parse,serde,export,rocq` builds; `cargo test
  -p deduxit --doc --no-default-features` with `parse`, `parse,serde`
  and `parse,serde,export,rocq` passes.
- **The last gate and treefmt** on the head (after the review's fixes):
  `gate` passed (the ratchet within its ceilings; its note of cache
  misses moved on `ordinary-ljt`, `search-chain-fo-32` and
  `session-rules` is no failure), and `nix build
  .#checks.x86_64-linux.treefmt` passed.

## The reviewer's findings

`fresh-reviewer` on Opus at `high`, once, on the four commits before
the rebase. It confirmed the default build unchanged (every new `cfg` a
no-op there, the moves byte for byte, the serde attributes only wrapped
in `cfg_attr`), the renames complete and the docs and changelog matching
the manifest, and found:

1. **Without `search`, `cargo doc` and `cargo test --doc` did not
   compile**: two `#[cfg(doc)]` imports (`front.rs`'s `BuiltIn`,
   `options.rs`'s `prove`) named gated items. Fixed (gated with them);
   a downstream crate with `default-features = false` documents its
   dependencies, so this mattered beyond the crate.
2. **Doc examples that search were fenced on `parse` alone**: 46 failed
   with `parse,serde,export,rocq` and no `search`. Fixed: each fence
   names `search` too (`all(feature = "parse", feature = "search")`).
3. **The break was not in the changelog's breaking list**: a build
   with `default-features = false` that named neither `interactive` nor
   `sat` lost every engine. Fixed: a bullet saying to add `search`.
4. **The guide's list of default features lacked `search`.** Fixed.
5. **The docs overstated what stays without `search`**: resolution
   (with its refutations' check, whose clauses come through the normal
   forms' claims), interpolation and the JSON reader of an outcome of LJT
   or the connection prover are behind it. Answered in the docs (the
   crate docs, the manual, the changelog, `core.md`) rather than the
   code: ungating resolution's check would mean dividing its module from
   its search and the normal forms' claims, a change of its own.

Each fix went into `uuupwnzy`; `core.md` now says that no check builds
the docs or runs the doc tests without `search`, and which two commands
do.

## Departures

- **Not every checker stays without `search`** (departs from the plan,
  which says "the checkers"): resolution's refutation check, the
  interpolant read off a derivation and the reader of an outcome of LJT
  or the connection prover are behind it, since their modules hold their
  searches too (resolution's clauses come through the normal forms'
  claims, which decide). The docs say so; dividing them is left open.
- One choice the brief left open: the built-in rule files stay behind
  `serde` (the verdict of F-arch-16 asked for it), so `ordinary::natural`
  and `ordinary::WrittenTableau` need serde too.

## What the next steps must know

- **A new engine, and an item only engines use, goes behind `search`**
  (`core.md`); the build without default features denies warnings in
  the gate's `cargo hack` runs, so a forgotten gate shows there.
- **A test that runs a search names `search`** in its `cfg`; the unit
  test modules that do were gated whole, so a test in one of them that
  needs no search runs only with `search` (no check runs tests without
  it).
- **Doc examples** that call a search are fenced on `search` as well;
  no check builds the docs or the doc tests without it, so a change of
  the gating runs the two commands `core.md` names.
- **Resolution, interpolation and the reader of LJT's and the connection
  prover's outcomes need `search`**: their checks are not apart from
  their searches yet; dividing them is a candidate for later (the
  review's fifth point).
- **87j2** (the web module's registry) builds on these names: the web
  module enables `export`, `search` and `serde` by name.
