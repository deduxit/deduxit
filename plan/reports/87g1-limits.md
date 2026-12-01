# Step 87g1: `Reason`, refusals and the meter in `limits` (report)

Run on 2026-12-01 by one session on Opus 5.5 at `high`, in the workspace
`../deduxit-wt-step-87g1-e0ae26`, from `plan/87-refactor.md` (87g1, wave
G, the first step of part 2, no panel) and the briefs
`plan/notes/briefs-87/common.md` and `87g1.md`, on cores 4 to 9 and,
from the meters' gate on, 2 to 15 (the planning session's word). The
base is `xqyrsurr` (main with the brief). P3's first row and P7;
findings F-arch-01, F-4d-14, F-arch-03, F-6a-03, F-2a-10, F-5a-05.

## What landed

- **`ouklqusv` Move Reason to limits, beside Refusal** (P3's first
  row, F-arch-01, F-4d-14): `Reason` is defined in `core/src/limits.rs`
  and re-exported at the root (`deduxit::Reason`); `linear::Reason` and
  `linear::search::Reason` are gone, and every user in the crate, the
  command, the harness and the tests imports it from there. Its private
  printer of byte counts (`Bytes`) moved with it; `as_set`, which reads
  the linear search's options, stays in `linear/search/outcome.rs` as a
  free function. Its docs link the search options by path, and its
  first line says it is every suite's reason. The doc test of
  `reasons_read_back` reads the doc from its new file.
- **`ryrnlttr` Make the refusals' constructors, Progress::new and a work
  meter public** (P7, F-arch-03, F-6a-03): `Refusal::stopped`, `work`
  and `memory`, `Progress::new`, and `limits::Meter` (`new`,
  `asking_at_once`, `tick`, `ask`, `done`), each doc saying it is for
  engines; a doc example and a unit test of the meter. The 93 struct
  expressions that built a `Work`, `Memory` or `Stopped` refusal by
  hand (found by the compiler: a temporary field made every expression
  fail with E0063 and every pattern with E0027) call the constructors;
  none is left outside `limits.rs` (`grep` of the remaining
  `Refusal::{Work, Memory, Stopped} {` finds patterns only).
- **`mtpzslqo` Count the checks' work through limits::Meter** (P7,
  F-2a-10, F-5a-05): the private meters of
  `ordinary/countermodel/semantics.rs` (with `finite.rs` and
  `kripke.rs`), `modal/model.rs`, `rules/check.rs` and `lambda/check.rs`,
  the reduction's `Budget` in `lambda/reduce.rs`, and the front door's
  check of a saturated set or a basis count through `Meter`. The inverse
  method's turn (`Turns::take`) calls the search's `poll` in place of
  its copy of it (`poll` takes an unsized stop for it).
- **`lqkspkxr` Inline the work meter's tick into every loop**: see the
  ratchet below.
- **The records commit**: the changelog (the break, the additions, the
  countermodel check's cadence, the migration table with its first
  row), `core.md` (the layout, the root's re-exports, the rule that a
  front end builds no error with the engines' exception, a bullet on
  the one meter), `core-search.md`, `core-rules.md`, `core-modal.md`,
  `core-ordinary.md`, `core-lambda.md` (the three meters and their
  units), and the module doc of `limits`.

## What a stop sees

- **Kept exactly**: the rule files' checker (asks once 4 096 units
  passed since its last ask, and at every node through `Meter::ask`);
  the modal model check (asks at its first unit too: `asking_at_once`;
  its first tick is never zero units, since a model has a world); the
  lambda checker (its stop is the plain `FnMut() -> bool` of
  `limits::counting`, given to `tick` as `|_| stop()`, so it still
  tells one unit a poll and the polls as `done`); the reduction (`|_|
  stop(Progress::new(Phase::Reduce, 1, done))`, the caller's node
  count); the front door's check of a set or a basis (a `Meter` without
  a bound and with `every` 0 asks at every poll, and the bound is tested
  after the ask, so the stop is told the poll that passes the bound
  too, as before). Each refuses past the work bound before it asks, as
  each did.
- **Changed, as the planning session decided (answer (a), 2026-12-01)**:
  the ordinary countermodel check asked at each multiple of 4 096
  evaluations and told the stop 4 096; it now asks once 4 096 have
  passed since its last ask and tells it those. Its asks move by at
  most an atom's arity each; its verdicts, refusals, unit and work bound
  are unchanged. One line of the changelog says so. The ratchet's
  journeys stayed within their ceilings with it (`ordinary-models` and
  `ordinary-kripke` moved by under 0.01 %).

## Departures

- **The search's poll keeps `Counted`** (departs from the brief's "it
  replaces … the front door's copies"; agreed by the planning session):
  `poll` and the turn's stop count into the threads' shared `Work`
  through `Counted`, which batches its additions to an atomic; a
  one-thread `Meter` cannot hold that count. The turn now calls `poll`,
  so the two copies are one; the third, the check of a set or a basis,
  counts through `Meter`.
- **The lambda enumerator keeps `Search::tick`**: it tests the memory
  bound between the work bound and the ask, so `Meter::tick` would move
  the memory refusal after a fired stop; and its `Progress` (`work`
  `POLL`, `done` the work) is the third unit F-5a-05 names, left for
  the decision on the units (`core-lambda.md`).
- **No name changed beyond the paths**: `Reason`, `Meter` and the
  constructors keep the names the signed proposal gives them.

## The net

- **The gate** at each commit that touches code, capped (cores 4 to 9,
  then 2 to 15): `ouklqusv` passed after one fix (the doc check of
  `reasons_read_back` read `outcome.rs`); `ryrnlttr` passed after one fix
  (Clippy's `missing_errors_doc` on `tick` and `ask`); `mtpzslqo`,
  `lqkspkxr` and the records commit passed: Clippy on the workspace and
  the core crate, warnings denied; `cargo test --workspace`, 39 suites;
  both `cargo hack` runs; the ratchet. An import tidy (two `use
  crate::limits` lines merged into one in 27 files) was folded into
  `ouklqusv` after its gate; the gates of the later commits cover the
  same lines.
- **The target sets**, on cores 2 and 3 (given by the planning session)
  at `mtpzslqo`: `bench/targets/87g1.csv` against `86.csv`, no verdict
  differs and none of the 145 problems decided alike differs in a
  counter, nothing lost or gained; `net-87g1.csv` against `net-86.csv`,
  likewise for its 64. `lqkspkxr` changes inlining alone.
- **The ratchet**, instructions against the ceilings, at the base (the
  first gate) and at the head; every other journey moved by less than
  0.25 %:

  | journey | base | head | ceiling | head against ceiling |
  |---|--:|--:|--:|--:|
  | lambda-check | 7 588 815 | 7 640 855 | 7 588 815 | +0.69 % |
  | lambda-reduce | 30 817 289 | 30 829 424 | 30 802 732 | +0.09 % |
  | rules-check | 15 611 140 | 15 579 871 | 15 602 054 | −0.14 % |

  With `Meter::tick` inlined at LLVM's choice, lambda-check was +1.27 %
  (and lambda-reduce +0.22 %); `#[cold]` on `ask` did not help it and
  cost lambda-reduce. Under callgrind, against the base, the checker's
  `check`, `Pass::bind` and `Pass::sum` each take one instruction more
  per tick (24 000, 12 000 and 16 000), which is the 52 000. No count
  fell from this step by more than 0.2 %, so no ceiling was lowered.
- **`breaks 0.8.0`**: cargo-semver-checks fails four lints, three of
  them earlier steps' and in the changelog (a `reason` field renamed,
  System F's variants, a deprecation); this step's is `enum_missing`:
  `deduxit::linear::search::Reason` and `deduxit::linear::Reason`. In
  cargo-public-api's diff, the 168 lines of `linear::search::Reason`
  (and the 25 of `linear::Reason`) are removed and the same 168 are
  added under `limits::Reason`, equal line for line; added besides:
  `Refusal::stopped`, `work` and `memory`, `Progress::new`, and
  `limits::Meter` with its methods and derived traits. Nothing else of
  this step: P3's first row and P7 name all of it.
- **Docs**: `cargo doc` of the core crate with every feature, public
  and private items, `-D warnings`: clean.

## The reviewer

`fresh-reviewer` (Opus 5.5 at `high`, read-only, while the last gate
ran) found one thing, answered in the records commit: the changelog's
new entry said the constructors' refusals end the command with exit
status 3, which is not true of a PNG or PDF render's memory refusal in
`seq print` (exit 2); the parenthetical is gone. It confirmed, each
against the code replaced: the rule files' checker, the modal check
(the first tick is never zero units), the lambda checker and reduction,
the front door's check and the turn's `poll` keep what their stop sees;
the 93 conversions keep every argument in its place (`herbrand/search.rs`
included, whose fields were written in another order); no hand-built
refusal of the three kinds is left; one path for `Reason`, its variants,
names, settings and text equal to the old; the docs say they are for
engines; the records are true of the code. It did not check the
ratchet's numbers.

## What the next steps must know

- `deduxit::Reason` is defined in `limits`; the migration table in the
  changelog's `[Unreleased]` ("Moved and renamed") has its first row,
  and each later step of part 2 adds its own there.
- `limits::Meter` is the work count of every one-thread check. A caller
  that must tell its stop other units than the meter's gives `tick` a
  closure that makes them (the lambda checker and reduction do); a new
  engine should tell the meter's own. `tick` is `#[inline(always)]` on
  purpose (`core.md`).
- Inside the crate a `Work`, `Memory` or `Stopped` refusal is built
  through its constructor only; a struct expression of one is a slip.
- The lambda suite's units (F-5a-05) and the enumerator's own meter wait
  for a decision on what a caller's stop is told; `core-lambda.md` says
  where each is.
