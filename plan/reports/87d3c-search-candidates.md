# Step 87d3c: the race's set-up once, the classical refuter's propagation (report)

Run on 2026-11-28 by one session on Opus 5.5 at `high`, in the workspace
`../deduxit-wt-step-87c1-64a1a5`, from `plan/87-refactor.md` (87d3, the
two candidates it held for the planning session's word, given) and the
briefs `start-87-common.md` and `start-87d3c.md`, on `qxmnppuy`
(fixup-41), on cores 7 to 9, the target sets on cores 2 and 3 (the
planning session's slot). The panel on F-1c-13 (argument and
counterexamples on Opus at `high`, integers on Sonnet at `high`), the
fresh reviewer on Opus at `high`. Nothing pushed.

## What landed

**F-2a-08, the race's set-up once** (`yuyzntss`, `vvswnovx`,
`xkysyqnp`): `race`, the command's default search from three threads on,
made the fragment, the intuitionistic reading and the dispatch (with a
Horn program's reading) in `engine_for`, again in `answer_goal`, and a
third time on the pool's thread. Now `SetUp` holds the occurrences, the
fragment and the reading, `SetUp::prepare` makes the task and the
engine, and `search_task` is `answer_goal` after its set-up; `race`
makes the set-up once, decides from its engine whether to race, hands
the one `Task` to both sides (the dispatch reads `Options::engine`
alone, never the jobs the sides differ in), and charges the reading once
to the whole. The plain path (`prove_goal`, `decide_goal`) and
`engine_for` are as they were.

- The journey `race-set-up` (new: `chain/24576` in intuitionistic mode
  on four threads, the pool never added, the stop true at the first
  poll, so only the set-up runs): 31 514 329 instructions and 43
  allocations before, 19 479 421 and 41 after (−38 %), the ceiling
  lowered in a commit of its own. The search itself is untouched: no
  target set runs the race (they run one thread), and the target sets
  (below) match.

**F-1c-13, the classical refuter's propagation** (`vulrknvl`,
`qsryputl`, `wsopzsxr`): the verdict asked to measure first. On random
3-SAT shapes `⊢ ?(l ⊗ l ⊗ l), …` (four triples an atom, the search at
copy bound 1, so the refuter decides) the old refuter answered in
milliseconds below about 40 atoms and ran out of its bound of 2²⁶ above:
of two seeds each at 50, 60 and 80 atoms, five ended unknown although
satisfiable (`s50_2` needed 0.8 s of unbounded work), and the
unsatisfiable ones, tautologies, took up to 16.7 s to exhaust. So the
refuter does reach its bound on real shapes, and the change was made.

- The refuter (`classical.rs`, `search`) still backtracks over the atoms
  by index, false before true, evaluating the reading in three values;
  where it is open, `propagate` walks the open terms below the open
  members (a worklist, each term at most twice) and gives each literal
  the value falsity needs (every member false, both operands of an "or",
  the open operand of an "and" whose other is true), to a fixpoint, on a
  trail undone with the decision it followed; and it branches on the
  least atom of an open literal the propagation saw. Each propagated
  value holds in every falsifying extension, and an atom no open term
  holds cannot change the reading, so the first assignment found is the
  old refuter's, the least in its order: the printed refutation is
  unchanged where both end within the bound
  (`propagation_finds_what_backtracking_finds`, against `plain`, the old
  algorithm kept for the tests, on 400 random sequents of every
  connective and 40 triple sets).
- Units: an evaluation counts the terms reached and the goal's members
  (a member may repeat a term: the integers panel's witness, a clause
  list repeated a thousand times, took 11 s under the bound in both
  versions); a propagation counts what it visited, checked against its
  most before. Buffers are made at their full size, charged
  `width * 27 + goal.len() * 12 + atoms * 42` bytes.
- Gains, release build, one core: the 3-SAT shapes of 50 to 80 atoms
  all decided in at most 0.02 s (five more refuted, the tautologies
  exhausted in 0.01 s); the counterexamples panel's batches of 120
  shapes 1.5–2.6 s to 0.1–0.2 s at 2²⁶, 7.7–34.1 s to 0.3 s at 2³⁰, and
  40 shapes 385 s to 0.1 s at 2³⁶; `⊢ a₀, …, a₉₉₉₉` unknown before,
  refuted at once now. The journey `refute-classical` (new, 176 triples
  over 44 atoms, a shape the old refuter decided within its bound):
  219 644 679 instructions and 268 allocations before, 3 248 637 and
  260 after (68 times fewer).
- Losses: near the bound a refutation the old refuter reached can need
  more units now (`⊢ ?(a ⊗ b), ?(~a ⊗ ~b)` at `--classical-work` 32 to
  45, refuted from 46); a memory bound of a few hundred KiB that the old
  refuter's buffers fitted can refuse the new ones (27 bytes a term
  against 6). Both are in the changelog's entry and `core-search.md`.
- **The bench families**, `run --all-families --timeout 5`: 195 rows,
  no mismatch, verdicts identical to the base (`xkysyqnp`) on every row,
  on the first and on the final version. None of them leans on the
  refuter.
- **The target sets** (`vvyrupku`, `bench/targets/87d3c.csv`,
  `net-87d3c.csv`), on the refuter's first version: no verdict and no
  counter differs from `86.csv` (145 rows decided alike) and `net-86.csv`
  (64). The refuter's work is not in the search's counters, and its later
  changes touched only the refuter; no row of either set ends at it.

## The panel and the reviewer

- **Argument** (Opus): the invariant holds (each propagated value in
  every falsifying extension, the trail exact, termination, `done <=
  work`), on the first version. One qualification, kept: an open node
  costs more units, so near the bound a refutation can become unknown
  (its witness above), which the changelog and the rules now say.
- **Integers** (Sonnet): the buffers grew by doubling past the charge
  (1.53 times at 4 100 atoms; now made at full size); the members were
  not in the cost (now counted); `done.saturating_add(cost) > work`
  overflowed at `work = u64::MAX` (now a checked addition; unreachable
  in time). A test of the memory refusal and the largest bound added.
- **Counterexamples** (Opus): 16 680 random sequents in eight modes
  against its own truth-table reference, no differing assignment, no
  refutation of a tautology, families identical. One refutation: on
  `⊢ a₀ ⊗ b₀, …` of 3 000 pairs with the search unknown, the first
  version (a propagation over every term, branching on any atom) doubled
  the units and lost the default bound's refutation. The worklist and
  the branching on open literals won it back (refuted again, and the
  journey's seeds as before).
- **The reviewer** (Opus), on the final refuter: the refuter sound (a
  scratch differential test of 60 000 cases, roots and goals off the
  roots, against `plain` and a brute force of the least assignment, all
  equal; buffers within the charge; the 32 to 46 units confirmed; the 20
  LLTP rows of the target sets that end at a copy bound rerun on both
  builds, all still unknown). Four findings, fixed:
  - F-2a-08 changed the memory accounts: the reading charged once to the
    whole and held through the verdict gave each side of the default
    bias a larger share, and moved a verdict at a tight bound (`x0,
    !(x0 -o (x1 & y)), … |- x300`, 300 links, `-i --jobs 4 --pool-after
    1000s --memory-limit 2606800B`: provable before, unknown after).
    Each side now charges the reading to its own account while it
    searches, as before; the witness answers as the base at 2 606 700,
    2 606 800 and 2 606 900 bytes.
  - `core-search.md` named `answer_goal` where `search_task` now runs
    (the race's sides, the handover, the turns); corrected.
  - The changelog said random sequents of 44 atoms "are now refuted":
    six of forty seeds read as tautologies and stay unknown. It now says
    so.
  - The poll before a propagation told the stop its most units, not
    what it did, so a stop summing `Progress::work` ended early. The
    stop is now asked after a propagation with its own units (the bound
    still checked with the most before).

## Net

- `gate` passed on the final chain.
- `breaks 0.8.0`: nothing of this step's. Its three semver failures are
  earlier steps' (the interactive step errors' `reason` field, System
  F's variants, `Workspace::read_own` deprecated), and the diff shows
  `race` and `engine_for` only with their types' paths renamed as since
  87e1. `SetUp`, `search_task` and the refuter are crate-private.
- The ratchet in the gate: `race-set-up` 19 248 888 and `refute-classical`
  3 248 674, both within their ceilings.

## For the next steps

- `race` and `answer_goal` now share `SetUp`; a new pass before the
  dispatch goes there, once.
- The refuter's unit is not the old one: a bound set by hand from old
  measurements means a little less now near its end, and much more
  above it.
