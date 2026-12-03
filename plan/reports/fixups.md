# Fixups: the side sessions beside the steps

A fixup session takes loose ends that are not a step of the plan:
reviewers' findings not worth a step, proposals the author accepted,
and `plan/later.md` items. It runs in a free slot beside the step chain
and is named `fixup-NN` (the author, 2026-11-20), outside the steps'
numbering. Sessions 54x to 54x9 were the same kind under the number of
step 54; their reports are in `plan/reports/54x-proposals.md`. The count
goes on from there, so the first fixup is `fixup-10`.

## Session fixup-10: KD4's cost

Opus 5.5 at `high`, in the workspace `../deduxit-wt-step-58a-610ed3`, from the brief
`/tmp/linlog-handoff/start-fixup-10.md` (first named 54x10), on 2026-11-20 and 21. Cores 7-9,
the panel on 13-15. The orchestrator paused it once at 22:33 for the machine's stop and resumed
it the next day.

### Outcome

- **The modal search keeps a cache of world keys across branches in K4, KD4 and S4.** The panel's
  KD4 sequent (`⊢ ◇((q → (◇⊤ ↔ ⊥)) → □□(p → q)), (◇¬◇(s ↔ q) → ⊤) → ◇(((p ↔ □□s) ∧ ◇(◇s ↔
  ◇q)) ↔ s)`) went from 20 469 073 units (3.8 s) to 58 100 units (4.5 ms). Its countermodel
  is checked.
- On three generated sets (64 500 decisions), every verdict is the same. In the other twelve
  systems every row's units are the same. In K4, KD4 and S4 the totals fall in units and in time
  on every set, but single rows got slower, up to 29 times on small ones (below).
- The panel found no unsound answer. It found three bound faults, all fixed (`tnpoypmo`,
  `vksyopzx`): an uncharged graft, an unpolled n³ copy, and an uncounted quadratic merge.

### The research and the choice

Read for this session, by a research sub-agent (Sonnet 5.5, high), from the papers' texts:
- **Goré and Nguyen**, "EXPTIME tableaux with global caching for description logics with
  transitive roles, inverse roles and role hierarchies", TABLEAUX 2007 (LNAI 4548): an and-or
  graph with one node per exact content (Alg. 2, step 2g; Prop. 1). Transitivity is handled by
  copying the transitive role's universal formulas into the successor, so a node's content
  decides its subproblem. Statuses are set only on irrevocable evidence (Fig. 5: an and-node is
  unsat when one successor is), and the rest is sat at the end: unsat is a least fixpoint, sat
  the greatest (Lemmas 5-7, Thm. 2, Cor. 1 EXPTIME).
- **Goré and Widmann**, "Sound global state caching for ALC with inverse roles", TABLEAUX 2009:
  "Caching unsatisfiable nodes is sound across different and-trees, but caching satisfiable
  nodes can only be done within the same and-tree." Their CADE 2009 (PDL) and IJCAR 2010 (PDL
  with converse, Def. 4) give an open node its dependencies (`prs`, potential rescuers among
  its ancestors) and keep "closed" irrevocable.
- **Horrocks and Patel-Schneider**, AISC 1998, §3: cache the satisfiability of a node by its
  initial label, "completely determined by this set" when no inverse roles exist. **Horrocks
  and Sattler** (arXiv cs/0005013, §6.5): that fails with inverses. **Ding and Haarslev**, DL
  2006, Lemma 1: subset reuse of a sat entry under a back-propagation analysis (inverse roles).
- **Nguyen and Szałas**, arXiv 0904.0721 (PDL), Alg. 1″, Thm. 6.7, §7: or-nodes by
  backtracking, simple nodes cached globally across it; a fully expanded subgraph is decided
  whatever the rest. This is the closest match to a depth-first search over branches.
- Not read: Goré, Kupke and Pattinson (TACAS 2010, IJCAR 2010; abstract only), Donini and
  Massacci (AIJ 2000; seen only as cited by Goré and Nguyen: unsat sets cached for good, sat sets
  only on the current branch). No paper on global caching specific to K4, KD4 or S4 was found.

The choice, with the alternatives argued:
- **The key.** In K4, KD4 and S4 nothing flows back or sideways, so a world's own formula plus
  the `□` true and `◇` false that reach it decide its part of the branch: Horrocks and
  Patel-Schneider's "initial label". Keys are matched exactly, as Goré and Nguyen's nodes are.
  Subset reuse (sat) and superset reuse (unsat) are sound by monotonicity but need a scan of the
  entries per new world; exact matching found 57 to 78 keys behind thousands of worlds on the
  sequents measured, so it was enough.
- **Per search, not per branch.** Both sides live as long as the search. Per branch would lose
  exactly the repetition across branches that costs KD4.
- **Unsat entries.** Sound across branches, as Goré and Widmann state. An entry is taken from a
  closed part whose needed set stays inside the key (`learn`'s argument). The catch here is
  ours: a "valid" must come with a derivation of calculus rules, and a branch closed by the
  cache has none. Replaying the earlier proof under a renaming does not work in general, because
  the boxes the key holds may sit at other worlds in the new context, so the derivation would
  need other `Trans` steps. Instead, a proof that rests on an unsat entry is searched again
  without them. The verdict then never rests on the unsat side, and that side can only cost
  time.
- **Sat entries.** Sound only once final (Goré and Widmann; Nguyen and Szałas §7). Here an
  entry is final when the world's part is finished and every waiting world in it is blocked
  inside the part, so its model needs nothing outside. Entries that depend on a blocker outside
  (Goré and Widmann's dependencies, Goré and Nguyen's greatest fixpoint) were not built: on the
  sets measured the finished-inside entries were enough. Each sat entry stores its worlds as a
  model fragment. The countermodel grafts it, and the model check decides the result as before.
- **The order.** A finished part is well defined only if a world's part is searched before the
  search leaves it. The oldest-first order of 65b interleaves all parts, so in K4, KD4 and S4
  the worlds are now made in depth. Two walks were measured. Making all of a world's witnesses
  before entering any of them was worse on every set (below), so the newest unfinished world
  acts next.

### What landed

Four commits on `main@origin`: `znvtknry` (the cache, its tests, `core-modal.md`, the changelog,
the `later.md` section removed), `tnpoypmo` (the integers member's fixes) and `vksyopzx` (the
argument member's fix, and two docs it found overstated). All of it is in
`core/src/modal/search.rs`. Only K4, KD4 and S4, the systems that block, take the new path.
- **Why only those three.** The sat side needs a part that depends on its key alone, and in the
  symmetric and euclidean systems formulas flow back to older worlds. The other systems have no
  repetition that costs: they end by modal depth or in one cluster, and none of them showed
  KD4's cost on the panel's 630 150 decisions.
- **The walk in depth** (`deepest`, `make`, `Branch::open`): the newest unfinished world makes a
  world for its first demand, or by `Ser`, unless it is blocked. A world that makes none is
  popped, and its part is it and every later world.
- **The key** (`keyed`): the own formula, and the `□` true and `◇` false at the maker and at the
  worlds that see it.
- **The sat side** (`keep`, `Entry`, `Piece`, `Blocked::Cached`, the graft in `model`):
  - An entry holds direct arrows, and a part kept on this branch stands as its entry.
  - Every waiting world must be blocked inside the part.
  - Entries are charged, taken only where `Account::spares` allows, and never released.
  - Grafts of one entry share its worlds, and their atoms are charged.
- **The unsat side** (`learn` in `fold`, `refuted`, the `cached` step) and the rerun (`run`,
  `rests_on_cache`).
- **Tests** (`search_tests.rs`):
  - `a_finished_world_stands_for_a_world_with_its_key`: a hit, its countermodel checked, in
    the three systems;
  - `a_key_that_closed_once_closes_again_and_the_proof_is_made_anew`: an unsat hit, then the
    rerun and a checked derivation;
  - `kd4_decides_the_panels_sequent_by_the_cache`: within 2²⁰ units.

### Measurements

Every figure is from release builds on one core (7), from a scratch harness (`decide_within`,
work bound 2²⁴, in the scratchpad). The baseline is the library at `okrtouwo` (main@origin when
the session started).

**The panel's sequents** (the command, `--stats`):

| sequent | system | before: units, time | after: units, time |
|---|---|---|---|
| the 37-node witness above | KD4 | 20 469 073, 3.85 s | 58 100, 4.5 ms |
| same | S4 | 38 903, 6.0 ms | 15 403, 1.7 ms |
| `⊢ □(□□q ↔ r) → ◇□(□◇q ↔ r)` | KD4 | 104 708, 13 ms | 5 071, 0.4 ms |
| same | S4 | 7 516, 0.6 ms | 2 123, 0.3 ms |
| `□(□(p ↔ q) ↔ □q ∨ p) ⊢ ◇□◇(p ∧ q), q` | KD4 | 162 207, 31 ms | 5 286, 0.4 ms |
| same | S4 | 1 813, 0.3 ms | 1 007, 0.2 ms |

In K4 all three are decided in 4 to 7 units, before and after.
The 50-node original of the witness was not on disk, so it was not measured.

**Generated sets** (random formulas over four atoms; `gen:SEED:N:DEPTH`, one or two formulas
right of `⊢`). Each cell gives the total units and the total time in milliseconds,
before → after:

| set | K4 | KD4 | S4 |
|---|---|---|---|
| `gen:2:3000:5`, 15 systems | 275 903 → 215 991; 31.7 → 26.4 | 781 742 → 507 707; 85.7 → 54.6 | 369 857 → 321 716; 52.8 → 48.6 |
| `gen:3:1000:6`, 15 systems | 799 608 → 210 067; 57.7 → 14.5 | 8 544 342 → 546 216; 572 → 38.3 | 1 228 060 → 244 854; 71.1 → 24.4 |
| `gen:4:1500:7`, three systems | 1 608 417 → 841 913; 166 → 54.5 | 4 031 752 → 3 149 282; 371 → 172 | 2 511 686 → 829 599; 196 → 63.5 |

- **Verdicts:** none differs among the 64 500 decisions. No countermodel the old code had is lost
  (no row is "not valid" without a model where it had one).
- **The other twelve systems:** every row's units are equal. Their times moved 5 to 15 %
  downwards because they ran later on a quieter core, which is noise.
- **Single rows got slower**, most by a few units: the keys' scans are counted.
  - `gen:2`: 1 533, 2 263 and 1 802 of 3 000 rows in K4, KD4 and S4.
  - The largest ratios are on small rows:
    - row 275 of `gen:4`: KD4 1 382 → 39 654, S4 961 → 27 909;
    - row 916: K4 390 → 8 589;
    - row 266: KD4 47 182 → 556 737 (a deep part searched before a sibling that closes at
      once, which the old breadth-first order met first);
    - row 61 of `gen:3`: KD4 and K4 695 → 3 260 (valid, a rerun).
- **Two walks were measured before one was kept.** Walk A, kept: a new world acts at once. Walk
  B: a world makes all its witnesses before entering any. B was worse everywhere:
  - `gen:3`, KD4: 3.05M units for B, 0.58M for A;
  - `gen:4`, KD4: 7.05M for B, 3.50M for A;
  - `gen:2`: B above the baseline in units in all three systems.
- **Without the unsat side** (walk A, sat side only), row 275 of `gen:4` took 576 078 units in KD4.
  There 78 keys repeated over 2 801 worlds, and no sat entry was hit, so the unsat side was added.
- **Chains** (the integers member's witnesses, K4, before → after fixes, against the old code):
  - 1 000 worlds of 300 atoms: 282M units, 6.4 s, against 253M, 6.3 s;
  - 2 000 worlds: 2.09G, 57 s, against 1.90G, 56 s;
  - longest gap between polls: 5 ms or less.

### The panel's findings

On `znvtknry`, then `tnpoypmo` for the members still running. All three ran at `high`, on cores
13-15.

**`panel-integers`** (Sonnet 5.5, core 15) found three bound faults, all fixed in `tnpoypmo`:
1. **A graft's atoms were neither charged nor counted.** With 400 worlds grafting one entry of
   25 000 atoms under 64 MiB, the search peaked at 688 MB and answered "not valid" without a
   model; the old code refused at the bound.
   - Now each grafted world's atoms are charged at 48 bytes each (the names a model holds) and
     counted.
   - The same input is refused at the bound, at a peak of 140 MB (106 MB of it the input).
2. **The walk's unwinding was unpolled, and `keep` copied each part's closed arrows**: n³/5
   units on a K4 chain, paid in one tick at the end. The longest gap was 1.4 s at 1 000 worlds and
   4.3 s at 2 000, and a 300M work bound stopped at 477M.
   - Now an entry holds direct arrows, and a part kept on this branch stands as its entry, so
     a world is copied once along a branch.
   - The walk ticks after every pop.
   - The longest gap is now 5 ms or less; the units and time are within 11 % and 2 % of the old
     code.
3. **Entries were charged 1.2 to 1.35 times too little** (vector capacity, the struct, the
   allocator). They are now charged with capacities and per-piece overhead.
- **Checked sound:** the `own` encoding and its decoding, the indices, keys sharing one `Rc`,
  the rerun's cumulative work and its refusal at every work bound from 20 to 66 on a rerun
  witness, and `rewind` to exactly the entries.
- **Noted, a refusal and not a fault:** a 1 000-world chain of one atom takes 452M units against
  238M, so a 300M work bound now refuses where the old code decided.

**`panel-counterexamples`** (Opus 5.5, cores 13-14): **no refutation.**
- About 1.08 million decisions over both commits, against the old code, its own Kripke
  evaluator and frame check (150 random frames of 1 to 5 worlds per "valid"), the order of the
  systems, and panics and defect errors.
- On `znvtknry`: 31 500 decisions used the cache, 5 400 reran, 9 300 models shared a graft, and
  2 700 had entries within entries.
- On `tnpoypmo`: 13 000 models had shared grafts and 12 000 nested entries.
- No wrong verdict, no model failing its check, no defect.
- **One decision the old code made is now refused:** a valid KD4 sequent (`⊢ ◇((q → (◇s ↔ ⊥))
  → ¬□□(r → s)), ((◇¬◇(r ↔ s) → □q) → ◇(((r ↔ □□q) ∧ ◇(◇p ↔ ◇p)) ↔ (s ↔ q)))`). Its rerun's
  derivation has 2 233 inferences against the old 444, so at work 2 000 000 the derivation's
  check passes its own work bound (`Refusal::Work`, allowed by `decide_within`'s docs). At 2·10⁷
  it is valid. Recorded under what is left.

**`panel-argument`** (Fable 5.2): **no way to a wrong verdict**, a failing model or a `cached`
step in a derivation, in either commit.
- **Confirmed:** the key's sufficiency for formulas; the walk's part being exactly the
  descendants; the sat entry being a model of the key in any context (shared grafts a
  bisimulation, nesting well founded); `learn`'s flattening argument; the rerun; the twelve
  other systems unchanged.
- On `tnpoypmo`, answering my two questions: direct arrows closed by the worklist give the
  branch's relation within a part, and a kept part standing as its entry keeps the ancestors'
  demands realised. A kept world's entry is built from this branch's own worlds; a world whose
  `keep` found the key taken is copied world by world.
- **Finding 1, fixed in `vksyopzx`:** a waiting world's borrowed arrows were deduplicated by a
  scan per arrow, counted as linear and unpolled inside `keep`. With 16 384 waiting worlds and a
  blocker of 4 096 children, the longest gap was 6.4 s.
  - `keep` now merges two sorted lists and asks the stop after each waiting world.
  - The gap on that input is now 17 ms; on `r` = 2 048 it was 1.9 s and is 14 ms.
- **Finding 2, in `znvtknry` and closed by `tnpoypmo`:** the candidate entry was built uncharged.
  The peak was 1.48 GiB under 1 GiB, and is now 369 MiB.
- **Docs that overstated the key:** "two worlds with one key start the same search" is true of
  formulas, not of blocking. Corrected in `vksyopzx`, in `keyed`'s doc and the module doc.
- `learn`'s doc leaves out two facts that hold: a later sibling in the proof writes a `◇` true
  or `□` false at an older world, which the test refuses; and a `cached` leaf's older edges
  collapse to `o R o`, which drops out as `Trans` does.

### The reviewer's findings

`fresh-reviewer` (Fable 5.2) read the chain `main@origin..vksyopzx`, the brief and the code, and
ran a differential test against the old `search.rs`: about 66 000 sequents, all fifteen systems,
and memory bounds of 40 000 and 200 000 bytes. It found no wrong verdict and no `cached` step in a
derivation. Three findings:
1. **The other twelve systems refused at a memory bound where they decided before.** `bytes()`
   charged every system's split clone for a key (`48·words + 104` a world for `32·words + 80`).
   - In T at 200 000 bytes, a sequent went from "not valid" (1 889 units) to `MemoryLimit`;
     36 of 72 000 rows were alike.
   - Held. The estimate is as before outside K4, KD4 and S4 (`mmtmpstq`), and the witness decides
     again: "not valid", 1 889 units, model checked.
2. **The report section was not in the chain yet.** Held: this section, committed with the chain.
3. **A test's doc comment and name referred to the panel** (writing rule 2). Held: renamed
   `kd4_decides_a_sequent_of_repeated_worlds_by_the_cache`, its comment rewritten (`mmtmpstq`).

### Checks

- **Modal tests:** 32 pass (`cargo test -p deduxit --lib modal`), the three new ones among them,
  after every commit.
- **Workspace:** `cargo test --workspace` passes at `znvtknry` (README's, the manual's and the
  guide's examples included: no printed output changed).
- **Clippy** with warnings denied: clean after every commit.
- **The gate** (capped, cores 7-9) passed at `znvtknry` and again on the rebased chain at
  `vksyopzx`, its ratchet within the ceilings. The misses note on `search-chain-128` and
  `check-qbf-20-2` is not a failure, and those journeys are not modal.
- **`nix flake check`** under the machine lock: "all checks passed!" at the report's commit
  `wlktzrpv`. The first run failed on `treefmt` alone: edits made from the shell had skipped the
  formatter. `nix fmt` changed three lines of `search.rs`, folded into `mmtmpstq`.
- **The panel's and the reviewer's witnesses** were rerun on the fixes, with the figures above.

### Departures

- **A walk in depth in K4, KD4 and S4** (departs from the design, which kept 65b's oldest-first
  order). A finished part needs it. It costs single rows up to 29 times on small sequents, though
  the totals fall.
- **A rerun without the unsat side** where a proof rests on it (departs from the design: the
  brief asked for the cache, not for a second run). It is ours, so that every "valid" keeps a
  derivation of calculus rules.
- **Exact keys only**, no subset or superset reuse, and no sat entry that depends on a blocker
  outside its part (the research's alternatives, argued above).
- **No public counter** of cache hits. `Statistics` is unchanged, and `Counts::cached` and
  `Counts::refuted` are crate-private, read by the tests. A `--stats` line would change the
  command's output, the manual and the guide; it would be a question for the author.

### What is left

- **Rows the walk makes slower**: the sequents above, and the valid KD4 sequent whose rerun's
  derivation is five times the old one's (a refusal at work 2·10⁶ where the old code decided).
  - A walk that met a closing sibling first without breaking the finished parts would answer
    both.
  - So would a replay of an unsat entry's proof under a renaming. It needs other `Trans` steps
    when the key's boxes sit at other worlds, which is why it was not built.
  - Neither is in `plan/later.md`: they are for when a user meets one.
- **The 50-node original** of the panel's witness was not on disk and was not measured.

## Session fixup-11: the renderers' module

Opus 5.5 at `high`, in the workspace `../deduxit-wt-step-58a-610ed3` and the client's checkout,
from the brief `/tmp/linlog-handoff/start-fixup-11.md` (`plan/later.md`, "The web module's size
after the workspace", its second point), on 2026-11-21. Cores 7-9, the client's e2e on 13-15.

### Outcome

- **deduxit** (`nvpuqykz`): the PNG and PDF renderers are a WebAssembly module of their own.
  - `web-render/` is the crate `deduxit-web-render`, a cdylib with the one call `render(svg,
    format, font, settings)`, the old `calls::render` moved whole: the same settings read over the
    same tab's defaults, the same error JSON, its tests moved with it plus one for its failures.
  - `web-tab/` is `deduxit-web-tab`, a library alone: the tab's defaults and overlay (`tab.rs`
    less `STACK_BYTES`) and `Failure`, which both modules need. `web/src/tab.rs` re-exports it and
    keeps `STACK_BYTES`, which its `build.rs` sets.
  - `web/` drops `render` and the library's `png` and `pdf` features.
  - `modules/web.nix` builds each module by a cargo of its own (built together, cargo would
    unify the library's features and compile the bindings with `png` and `pdf`), puts both
    modules and their glue in the package `deduxit-web` with one `THIRD-PARTY-NOTICES.txt`, a
    section per module, and runs the three crates' tests under Node and Clippy for wasm32;
    `web-features` validates both modules. `modules/budget.nix` checks each module under its own
    ceiling. `modules/workspace.nix` adds the crates to the `web` part and selection, so
    `clippy-web`, `test-web` and `test-debug-assertions-web` cover them.
  - Docs: `web.md`, `flake.md`, CLAUDE.md, the manual's architecture table and status page, the
    guide for AI models, the plan's call table and the changelog.
- **The client** (`stkwzklo`): the worker imports `deduxit_web_render.js` on the first `render`
  request and keeps the promise (`loadRenderers`); one that fails to load is dropped, so the next
  export tries again, and the request is answered with `the PNG and PDF renderers did not load:
  …`, which the export menu shows as it shows every failure. The service worker puts the
  renderers' two files in `LATER` (the build fails unless it finds two), so it does not fetch
  them at install and caches them when first asked, as it does a chosen font. The new e2e test
  in `tests/offline.spec.ts` exports SVG, LaTeX, Text and Session under the service worker and
  finds no request for either file and none in its cache; then PNG, PDF and PNG fetch each file
  once, and the cache holds both. The About dialog's notices line says "modules".

### Why a shared crate

The renderers need the tab's settings reader and the error form. Three ways were tried or
weighed:
- **A dependency on `deduxit-web`** would link every `#[wasm_bindgen]` export of the bindings
  into the renderers' cdylib (rustc exports every upstream `#[no_mangle]` symbol of a cdylib),
  and gating them behind a feature breaks as soon as cargo unifies features.
- **`#[path]` includes of `tab.rs` and `failure.rs`** worked, but cargo-shear (the `shear` check)
  does not follow them: it called `serde_json` a misplaced dependency and listed the bindings'
  files as unlinked. Dropped.
- **A crate both depend on** (`deduxit-web-tab`) is the usual way, and the one taken. Its cost
  is a third manifest and `STACK_BYTES` staying in the bindings.

### Measurements

The modules at `gzip -9`, from the nix packages:

| | the bindings' module | the renderers' module | both |
|---|---:|---:|---:|
| before (`main@origin`, `nklpmrvn`) | 3 913 893 | none | 3 913 893 |
| after (`morwkrov`) | 2 438 116 | 1 639 598 | 4 077 714 |

Raw after `wasm-opt`: 10 979 011 bytes before, 7 192 062 and 4 382 359 after. The two modules
together are 164 KB more than the one before: what both carry (the standard library, serde and
serde_json, the reader of the whole settings and the library's error writing). The renderers'
module was 1 609 148 until the reviewer's finding below made it read every key of the settings.
It is resvg, usvg, krilla, skrifa, rustybuzz, write-fonts, zune-jpeg, the PNG decoder and the
filters; the tab's settings reader was 20 KB raw of it before that finding (twiggy). The brief's figure of 3 903 905 is the day before; `main@origin` had 3 913 893.

The budget's ceilings: the bindings' 2 500 000 (from 3 950 000), the renderers' 1 700 000; the
lock's packages 175 (two crates more), under 180.

The worker's time to its first answer (the island's `about` on mount), by a Playwright script
(not committed; it wraps `Worker` in an init script and takes the time from the worker's creation
to its first message), each run a fresh browser context with service workers blocked, Chromium on
cores 13-15, the sites built by nix (the client at `vyxlolom` with deduxit at `nklpmrvn`, and
the client at `stkwzklo` with deduxit at `nvpuqykz`). The client has no measure of its own.

| served | before, median of 5 | after, median of 5 |
|---|---:|---:|
| from disk, uncompressed (twice) | 102 ms, 105 ms | 84 ms, 86 ms |
| at gzip -9, 10 Mbit/s per response | 3 176 ms | 1 992 ms |

Runs: from disk 129, 101, 110, 102, 90 and 123, 105, 105, 103, 91 before; 120, 83, 89, 83, 84
and 108, 86, 82, 86, 84 after. Throttled 3198, 3176, 3176, 3175, 3176 before; 2013, 1990, 1992,
1990, 1992 after. The throttle is per response, so parallel requests each get 10 Mbit/s; the
module is the largest by far, so the figure is about its download. The timings were taken at
`nvpuqykz`; the later commits change only the renderers' module, which the first answer does not
load.

### Commits

- deduxit: `nvpuqykz` the renderers' module, `unyuwpyu` the same settings in both modules (the
  reviewer's finding), `morwkrov` the renderers' ceiling, then this report.
- The client: `stkwzklo`.

### Checks

- deduxit: the gate passed at `nvpuqykz` and at `unyuwpyu` (cores 7-9). `web-package`, `budget`,
  `web-features`, `web-wasm-tests` and `web-clippy-wasm32` passed at `nvpuqykz`; `web-package`,
  `web-wasm-tests` and `budget` again at `unyuwpyu`. `nix flake check` passed at `nvpuqykz` and
  at the head (below).
- `a_feature_s_keys_are_read` was seen to fail with the tab crate's first feature list
  (`serialize`, `svg`) and to pass with the bindings' list.
- The client, against this workspace (`--override-input deduxit git+file:///…`): `lint` (Biome
  and `astro check`, no errors), `tests` (716 passed), `e2e` in the dev shell on cores 13-15 (365
  passed, the new test among them), and its `nix flake check` (all checks, `e2e`, `licences` and
  `csp` among them) at `stkwzklo` with deduxit at `unyuwpyu`.

### The reviewer

`fresh-reviewer` (Fable 5.2, medium) on both chains:
- **Finding: the renderers' module refused settings the old `render` took.** It built the library
  with `png`, `pdf`, `serialize` and `svg` alone, and `Settings` refuses an unknown key: without
  `interactive` the key `interactive` is unknown, without `sat` the method `sat`. The tests did not
  see it, since the renderers' tests depend on the bindings, which turn every feature on.
  Answered in `unyuwpyu`: `deduxit-web-tab` takes the bindings' features but `png` and `pdf`, and
  its test `a_feature_s_keys_are_read` runs under Node in a cargo of its own, where the features
  are the tab crate's alone. The page sends neither key to `render` today.
- **Question: a failed dynamic `import()` may stay failed for the worker's life** in some
  browsers, so "the next export tries again" holds for the module's file but perhaps not for its
  glue. Not tested here; the client's rules and the loader's comment now say so. The worker is
  never wedged: the request gets its error answer, and a cancel or a crash starts a new worker.

### Departures and what is left

- **The tab's settings and the error form moved to a crate of their own**, `deduxit-web-tab`, a
  third crate the brief did not name (departs from the design: the brief named a crate beside
  `web/` or a second target of it). A second cdylib target of one package does not exist in
  cargo, and the reasons for the shared crate are above.
- **The renderers' module keeps an 8 MiB stack** (`web-render/build.rs`), the bindings', since
  the renderers ran on it inside them; it costs nothing at download.
- Not done: a throttled timing inside a real browser profile with the service worker (the
  measure blocks it, so every run downloads); a measure on a phone.

### What the client's lock bump needs

The client's commit `stkwzklo` needs deduxit's package with `deduxit_web_render.js` and
`deduxit_web_render_bg.wasm`: against the pinned deduxit its worker's import fails to resolve
(`astro check` reports it, and the build fails). So the lock moves to a deduxit `main` that holds
`nvpuqykz` to `morwkrov` in the same push as `stkwzklo`, or before it: `nix flake update deduxit`
in the client, then its `nix flake check`. The client's pin is behind deduxit's `main` today
(`c40a994f`, 0.6.0's package); its checks passed here against 0.7.0 and this chain, so nothing
else in the bump is known to break.

## Session fixup-12: three latent faults

Three entries of `later.md` that a reviewer had found by reading. Each now has a test: two were
faults and are fixed, the third no longer held and a check now holds it. Opus 5.5 at high, cores
7-9, on `main@origin` `yunvyupu`.

### What each test showed

- **A first-order table with binders and no atoms: a fault, fixed in `upmnxlsv`.** A JSON sequent
  `⊢ ∀x. (a ⅋ ~b)` written with plain atom names and a `binders` key has `fo.atoms` empty and
  `fo.binders` not, so `FirstOrder::is_empty` is false. `join_first_order` then took its own atom
  count from `self.fo.atoms.len()`, which is 0. With `⊢ p(c), q` added, it printed
  `⊢ ∀x. (p(c) ⅋ ~q), p(c), q`: the sequent's atoms read the other side's table. `add_cut` is
  the same. The test `a_table_of_binders_alone_joins_by_its_atoms` (`core/tests/first_order.rs`)
  failed so before the fix. It covers `add` both ways round and `add_cut`. Neither side's tables
  can tell the count, so `add` and `add_cut` now pass their atom count from before the extension.
  The other side's count is then the rest. A sequent joined to such a table the other way round
  kept its names before too (an atom without a table entry gets its own name), and the test pins
  that.
- **LJ's one-premise ¬L in the Rocq writer: a fault, fixed in `pytzrzwn`.** The derivation
  `a ⊢ ¬¬a` (axiom, LK's one-premise `¬L` to `a, ¬a ⊢`, `¬R`) read from a level-8 document passes
  `Derivation::check` in LJ and in LK. In LJ the writer wrote `let k : ~ a := h in (premise)`,
  LK's continuation, of type `a` where `False` was due. `nix run .#check-certificate` refused it:
  "The term "h'1" has type "a" while it is expected to have type "False"." The LK certificate
  passed ("proved, with the excluded middle (classic) as its one axiom"). The LJ arm is now
  `h (premise)`. Rocq accepts it ("proved, with no axiom"), and the LK certificate is byte for
  byte the same. The test `ordinary_certificate_of_the_unary_negation_rules`
  (`core/tests/export.rs`) pins both as `core/tests/snapshots/ordinary_negation_{lj,lk}.v`, which
  the flake's `rocq` check compiles. Minimal logic refuses the form (its right side would be
  empty). The lambda read-back (`lambda/simple.rs`) already applied `¬A` to the premise's term.
- **`cargo test -p deduxit` without `parallel`: no warning left, a check added in `sxklpwvs`.**
  `cargo clippy -p deduxit --all-targets -- --deny warnings`, `cargo test -p deduxit --no-run` and
  the same Clippy with `--no-default-features` printed no warning at `yunvyupu`. The warnings in
  `search/focus/tests.rs` and `search/reference_fo.rs` were fixed since step 49a. Most likely the
  `wasm` check kept them out: it runs Clippy with `--all-targets` and every feature but
  `parallel`, warnings denied, for wasm32. Nothing held the host's default build. So a flake check
  `clippy-core-default` (Clippy on the core crate and its tests with the default features, from
  `core` and `core-tests`) and the same line in the gate now hold it, so the full check still holds
  every part of the gate. It built in 13 s on the shared dependencies, and the gate line took
  about 15 s on warm dependencies. CI runs it in the group `rest`.

### The reviewer

`fresh-reviewer` (Fable 5.2, medium) on the three commits, from reading (the gate held the target
directory): no finding that breaks correctness or the brief. It traced the old `join_first_order`
to the changelog's wrong text. It also argued that a one-premise `¬L` in LJ always has an empty
right side (its premise holds `A` right of `⊢`), so `h (premise)` is a term of `False` wherever
the checker accepts it. It noted that the report section was still to come, and that the "about
15 s" was unverified. That figure is the measured Clippy run above.

### The checks

- The gate (with its new line) at `sxklpwvs`: passed. Before that it passed at `upmnxlsv`. A run
  at `pytzrzwn` failed on the new snapshot test, whose standalone certificate ends with a newline
  that the snapshot helper trims from the file only. That is fixed in `pytzrzwn` (`trim_end`).
- `nix build .#checks.x86_64-linux.clippy-core-default`: passed.
- `nix run .#check-certificate` on both certificates, before and after the fix, as above.
- `nix flake check` at `sxklpwvs`, under the machine lock: all 47 checks passed, among them
  `rocq`, which compiled the two new snapshots, and the new `clippy-core-default`.

### Left open

Nothing of the three entries. The signing hook signed every commit.

## Session fixup-13: TPTP names and the command's costs

Opus 5.5 at `high`, the conversation of 74c and 74d, in the workspace
`../deduxit-wt-step-58b-8c0bbc`, cores 10 to 12, on 74d's `zyvpyomm`.
Nothing was pushed.

### Outcome

The three items landed, one commit each:

| change | subject |
|---|---|
| `ovstsxkv` | Rename TPTP names this syntax keeps for itself, or uses in two roles, on reading |
| `kwxpkskr` | Leave out an ordinary derivation's tree in check --tree never |
| `mmktqzrk` | Inline a TPTP problem's includes in the command |
| `sztmxwxm` | Answer the review of fixup-13 |

- **Item 1, TPTP names renamed** (the planning session's decision of
  2026-11-21): `ordinary::read_tptp` reads a file again when its reading
  was refused for a keyword name (`Error::AtomName` of an identifier:
  `par`, `true`, `exists` …) or for a name in two roles
  (`SymbolFault::Role`), with that name renamed: a keyword gets `_`
  after it, a function symbol `_f`, each with more `_` until no word of
  the file is it (`Renames::fresh`). One name more per try, so the tries
  end. The parser applies a keyword's new name only in the atom's error
  path (`renamed_atom`) and in the cold first-order paths
  (`symbol_name`), a function symbol's in term position alone, so a file
  that needs no renaming reads exactly as before. Tests: `reads_tptp`
  (a keyword atom, a keyword argument whose `_` name is taken, both
  orders of a function and a predicate of one name, a keyword predicate
  under a quantifier, each printed and read back in the native syntax)
  and `false_is_no_atom_of_the_sequent`, whose refusal of `false` is
  now a renaming to `false_` (the behaviour the test pinned was meant to
  change; its point, that the atom never is minimal logic's false,
  holds). **The LLTP reader renames nothing** (departs from the brief,
  which named both readers): its syntax is the linear one, where `top`
  and `bot` are the units LLTP's own files write (`lcm_*.p`,
  `nonconserv*.p`), so renaming them would change those problems.
- **Item 2, `--tree never`**: the size estimate was not the cost: `check`
  of an ordinary derivation ignored `--tree never` and wrote the whole
  tree (the size is computed only for a terminal's fit, which `never`
  turns off). `check_derivation` now leaves the derivation out under
  `never` before any view of it is made, as `prove` already did. A deep
  derivation (5 000 nested `∀R`, 700 KB) checked with `--tree never` in
  6.9 s in a debug build, where it ran past 300 s before (the check
  itself is the 6.9 s); the output without the flag is unchanged
  (`derivation_limit_and_tree_switch` pins the verdict line alone).
- **Item 3, `include` in the command**: `io::included` inlines each
  `include('NAME').` from `$TPTP`, where set, then the problem's
  directory and each above it (the working directory's for a problem
  given as the argument or on standard input), on a stack of its own,
  refusing a missing file by name, an include of itself through others
  and a nesting past 32; the batch inlines per entry with the entry's
  path. `tptp_includes_are_read` pins the three cases. The manual's
  TPTP section and the guide say so.

### ILTP's first-order problems, before and after

`deduxit-bench run --tptp bench/iltp-first-order/Problems --logics
intuitionistic,classical --engines auto --timeout 2`, three shards on
cores 10 to 12:

| rows | at 74d | after the renaming |
|---|--:|--:|
| refused, equality | 3 356 | 3 460 |
| refused, first_order | 1 580 | 1 732 |
| proved | 103 | 104 |
| unprovable | 34 | 34 |
| unknown, timeout | 3 | 2 |
| error, a keyword name | 156 | 0 |
| error, a name in two roles | 104 | 0 |
| error, a variable no quantifier binds | 4 | 8 |

No verdict disagrees with a status. The 130 problems refused for their
names read now (76 reach the first-order refusal, 52 the equality one,
and two more show the library's own fault): the four left with errors,
GEJ056+1, GEJ056+2, GEJ057+1 and GEJ057+2, use a variable outside its
quantifier in their conjecture (`(! [L,M] : …) => (? [X] : … apt(X,L)
…)`), a fault of the files. The last column is the run after the
review's answers; one run between them had one problem more at the time
limit, by day.

### The measurements (D17)

The ratchet at `ovstsxkv`: `read-tptp` 33 667 473 → 33 695 629 (+0.08 %;
0.99 % over its ceiling, inside the tolerance), the atom's `?` turned
into a `match` whose error arm is the renaming; `read-lltp` 28 412 648,
unchanged. `read-json` read 12 283 897 where 74d's gate read 12 226 553:
the base moved under the chain (fixup-12 on `main`), and no change of
this session touches the JSON reader.

### The reviewer's round

`deduxit-review-fixup-13` (`fresh-reviewer`, Fable 5.2 at `medium`)
found that the LLTP reader's reason for renaming nothing holds, the
retries end, `$true` and `$false` stay, function symbols are renamed in
term position alone, the include reader is a bounded stack honouring
`$TPTP`, and `--tree never` changes nothing else. Its five findings,
each answered in `sztmxwxm` with a test:

1. **A keyword that is also a constant** (`par | q(par)`) stayed
   refused: the second retry's key was the keyword's new name, which the
   lookup by the file's word never found. A function's new name is now
   looked up under the keyword's new name (`⊢ par_ ∨ q(par__f)`).
2. **Freshness compared raw words with names in NFC**, and split words
   at combining marks: `é` written decomposed could make a new name equal
   to the file's other function. Words are cut by `XID_Continue` and
   compared in NFC, and every lookup is by the NFC name.
3. **`check --lambda --tree never` lost the lambda-term line**: the early
   return came before it. The tree alone is left out now.
4. **A problem named relative to the working directory** (`--file x.p`)
   never searched the directories above its own: the path is made
   absolute first.
5. **A test's doc comment on the wrong test** (74c's insertion put
   `ordinary_session`'s above the tests inserted before it): moved
   back.

### What was checked, and by what

- The gate at `ovstsxkv`, at `mmktqzrk` (which covers `kwxpkskr`, whose
  own run picked up item 3's edits half-way and failed on them) and at
  `sztmxwxm`, capped on cores 10 to 12.
- `nix build` of the checks `manual` and `manual-links` at `mmktqzrk`.
- The ILTP pass before and after (above), and the deep derivation's
  `check --tree never` timed before and after.
- `nix flake check` at the last commit, after the rebase: in the
  session's last message.

## Session fixup-14: the session's leftovers

Opus 5.5 at `high`, the session that was 74e, in the workspace
`../deduxit-wt-step-58a-610ed3`, cores 7 to 9, on `ktsrqsps` (74e), rebased at the end onto `wrnxnzrk`.
Nothing was pushed.

### Outcome

| change | subject |
|---|---|
| `yqsnzmmn` | Show a binding only through the inferences that hold its witness |
| `wsklvkyy` | Hold a typed witness and every instance to the bound on terms |
| `qsvuwtsx` | Answer the review of fixup-14 |
| `ukmypmlo` | Read a session's open witnesses through one walk |
| `nttvtsyp` | Raise the web module's budget for the ordinary session's open witnesses |

This report is the change after them.

- **A binding shows itself only where its witness is** (the 74e panel's
  finding 6). `Witnesses` keeps, per open witness, the inferences
  registered as showing it (`holders`) and, per inference, the witnesses
  it is registered under (`registered`). An inference is registered when
  it is recorded and when a binding changes it, and forgotten when an
  undo truncates it, so a witness's set holds every inference that shows
  it and every one a binding of it changed. `bind` walks the sets of the
  witnesses its axiom bound, `undo` those of the witnesses it unbound;
  the reader registers each inference under the witnesses its shown form
  holds and those its form as made reaches through the bindings
  (`reached`), so an undo of a binding read from a document finds every
  inference too.
  - The same states and documents as the walk over every inference:
    `a_binding_shown_through_its_holders_is_the_walk_s` runs 90 random
    sessions in LK, LJ and LM over eight first-order sequents (open
    witnesses, fillings, undos, documents read back), and after every
    step `walked_differs` rebuilds each inference from its form as made
    under all the bindings and compares, and checks every closed
    inference. With the undo's walk cut short by one inference the test
    fails at once.
- **A typed witness and every instance held to the bound on terms** (the
  74e reviewer's note). `instance_within` predicts, before `instantiate`
  builds anything, the arena's measure after the instance by the measure
  a document's reader takes (`arena_terms`): each atom of the body that
  holds a bound variable makes at most one atom more, every bound
  variable counted as the witness's size. A typed witness whose text
  names more symbols than the bound is refused before it is made. Both,
  and a binding past the bound (74e's `uswrllmz`), are the new
  `StepError::Terms { terms, limit }`, whose message says to start with
  a higher bound (the binding said "the axiom cannot fill the open
  witnesses: …" before, which an eigenvariable's step would have read as
  a fault of a witness). `an_instance_is_held_to_the_bound_on_terms`:
  a witness of five symbols under a bound of four, an instance past a
  bound of five, and 74e's reviewer's session under every bound from 3
  to 7, whose document reads back under the same bound whatever steps
  the bound let through. 74e's `a_binding_is_held_to_the_bound_on_terms`
  had a bound of 2 below its own sequent's measure; it has 8 now, where
  the instances pass and the filling (11) is refused.

### The timings

The 74e integers member's probe (a session of N conjuncts under an `∃`,
each closed by a filling axiom, beside W atoms), release builds of
`ktsrqsps` (before) and `yqsnzmmn` (after) on core 7:

| N | W | axioms before | axioms after | undo all before | undo all after | read back before | read back after |
|--:|--:|--:|--:|--:|--:|--:|--:|
| 200 | 100 | 2.36 s | 0.059 s | 2.44 s | 0.006 s | 0.15 s | 0.20 s |
| 400 | 100 | 9.46 s | 0.139 s | 10.1 s | 0.013 s | 0.31 s | 0.42 s |
| 400 | 400 | 127.8 s | 1.85 s | 134.3 s | 0.064 s | 3.04 s | 4.19 s |

- An axiom at 1 200 steps of width 100 went from 24 ms to 0.35 ms, and
  the session's time from quadratic to about linear in its length
  (what is left grows with the goal's width: `scope`, `unifies` and the
  arena's measure are per step, over integers).
- Reading back costs about a third more: the reader registers every
  inference, walking its form as made and its shown form.
- The rest of the probe's 10.7 s at W = 400 is the probe's own search of
  each goal's formulas by their printed text.

### The ratchet

The gate at `wsklvkyy` counted `read-json` at 12 283 897 and `read-tptp`
at 33 812 683, above 74e's gate (12 226 553 and 33 743 026) and within
the tolerance. Neither journey reaches the session's code. Counted in
one build environment (`ratchet --only … --keep`), `ktsrqsps` gives
12 286 633 and 33 835 879 and `wsklvkyy` 12 283 897 and 33 812 683: the
fixup moves nothing (its counts are a little lower, the per-function
differences the allocator's and two addresses of one function); the
rise against 74e's gate is the base's, fixup-13 being in it, and the
build's.

### The web module's budget

The full check at the report's first commit failed one check, `budget`:
the bindings' module at 2 502 257 bytes at `gzip -9`, over its ceiling
of 2 500 000 (set that morning at 2 438 116, before 74c to fixup-14's
first-order session). `ukmypmlo` folds two walks the reader used
(`largest_meta`, `holds_open_witness`) into `metas_in`, which saved 149
bytes (2 502 108); `nttvtsyp` raises the ceiling to 2 560 000 with that
figure and what earned it, in `modules/budget.nix` and `web.md`, as the
file's own rule asks. (departs from the brief, which kept this session
to the session's code: the ceiling is a line of `modules/`.)

### The reviewer's round

`deduxit-review-fixup-14` (`fresh-reviewer`, Fable 5.2) read both
commits against the brief and the rules, argued the holders complete
(an undo returns to an earlier state with a superset of its
registrations; `reached` under the final bindings covers every prefix)
and the prediction an upper bound of the reader's measure, and ran a
differential fuzz of its own: 3 000 rounds of 60 actions over seven
sequents in the three logics under bounds from 4 to 43 (typed and open
witnesses, axioms, undos, documents read back and the session continued
from them): 1 530 fillings, 13 063 reads, 19 713 refusals at the bound,
35 388 undos, no difference from the walk, no reader refusal, no panic.
Its two findings, answered in `qsvuwtsx`:

1. **A session started past the bound** (`p(f(f(f(f(c))))) ⊢ q` under
   a bound of 3) wrote, with no step taken, a document its reader
   refused: `within` never measured the sequent. It refuses such a
   sequent now (`Refusal::Terms`), so the changelog's "a session writes
   no document its reader refuses" holds.
2. **The rules file named `StepError::Terms`** for the typed witness's
   text refusal, which is `StepError::Witness`; corrected, and the test
   pins the variant.

### What was checked, and by what

- The gate at `wsklvkyy` (covers `yqsnzmmn`), capped on cores 7 to 9:
  passed.
- Clippy, the core session's and the command's tests at `qsvuwtsx`.
- Clippy, the core tests and `cargo hack check --each-feature` at
  `yqsnzmmn`; clippy and the core and command tests at `wsklvkyy`.
- The timings above, both builds' sources swapped in one workspace (the
  probe kept out of the tree).
- `nix flake check` under the machine lock at the report's first
  commit: every check but `budget` passed (above); at the last commit:
  in the session's last message.
- The budget check alone (`nix build .#checks.x86_64-linux.budget`)
  after `ukmypmlo`: 2 502 108 bytes.

## Session fixup-15: shared terms walked once

Opus 5.5 at `high`, in the workspace `../deduxit-wt-step-58b-8c0bbc`
(75a's and 75c's conversation), cores 10 to 12, from 75c's report
("Left"): R2's input, `p0(a), ∀x. (p_k(x) → p_{k+1}(f(x, x))) ⊢ ∃y.
p_n(y)`, exponential in the connection provers' shared term code.
Nothing was pushed.

### What landed

- `pwnxvtom`: every walk of a shared term visits each part once.
  - `connection/terms.rs`: `occurs`, `unify`, `equal` and `ground` keep
    a set of the parts (or pairs) visited once a walk passes 64 visits
    (`Seen`), so a small term costs no set.
  - The classical read-back's `available` and `skolem_eigens` do the
    same; its `convert` already had a memo, and the intuitionistic
    read-back's walks were made graph walks in 75c.
  - Both read-backs build each instance once (`instances`). An atom is
    keyed by its text, so every build writes its arguments out in full,
    and 75c's binder children had lost the intuitionistic memo (R2 at
    n = 16: 2.6 s at the base, 0.04 s now).
  - `connection/sizes.rs`, `TermBudget`: an instance is held to
    `limits.terms` before it is built, by the measure a document's
    reader takes (the atoms' arguments unfolded, summed). Past it the
    read-back is `Refusal::Terms`, before an atom of gigabytes is
    written.
- `kyvlvztt`: the fresh review's two faults, fixed (below).
- No changelog line: the connection provers are new since 0.7.0.

### Timings

R2 at `--timeout 2s`, `--method connection`, one thread, release
builds of the base (`pupmmwkr`) and of `kyvlvztt`, cores 10 to 12,
under an 8 GiB scope; wall time and peak memory:

| n | classical before | classical after | intuitionistic before | intuitionistic after |
|--:|---|---|---|---|
| 16 | derivation bound, 0.03 s | derivation bound, 0.04 s | time limit, 2.04 s | unknown, 0.04 s |
| 20 | derivation bound, 0.14 s | derivation bound, 0.09 s | time limit, 3.02 s | unknown, 0.13 s |
| 22 | derivation bound, 0.55 s | derivation bound, 0.35 s | time limit, 3.85 s | unknown, 0.39 s |
| 24 | derivation bound, 2.01 s, 0.5 GB | terms bound, 0.53 s | time limit, 14.9 s | terms bound, 0.51 s |
| 26 | unknown, 7.66 s, 2.0 GB | terms bound, 0.54 s | time limit, 55.9 s, 2.0 GB | terms bound, 0.00 s |
| 30 | killed at 8 GiB, 50 s | terms bound, 0.56 s | killed at 8 GiB, 21 s | terms bound, 0.00 s |

- "Derivation bound" and "terms bound" are the refusals of the default
  `--derivation-limit` (64 MiB) and `--term-limit` (50 million): from
  n = 16 the derivation's atoms, written out, pass 64 MiB, and from
  n = 24 they unfold past 50 million terms, which any reader of the
  derivation would refuse. So no default bound lets R2 at n = 26 be
  proved: the answer within the time limit is the refusal, given before
  the long atoms are built. With both bounds lifted the classical
  prover proves n = 23 in 0.76 s; at n = 26 it stops at the time limit
  inside one instance's build (5.5 s at a 5 s limit), which no poll
  reaches.
- The intuitionistic search finds no proof of R2 at any n (unknown, as
  at the base): its read-back or prefixes reject what the classical
  search finds; not looked into further.
- The reviewer measured n = 100 and 400 at 0.5 to 0.6 s classically and
  at most 0.16 s intuitionistically, n = 1000 within 1.6 s.

### Verdicts

ILTP's first-order problems at 2 s, `--engines connection`, three
shards on cores 10 to 12: classical with the base build and with
`kyvlvztt`, intuitionistic with `kyvlvztt` beside 75c's last run
(`iltpfo75c5`, the base's code). Both logics decide the same problems
(600 classical, 1 of them not valid; 155 intuitionistic), with no
verdict against a status, no error but the TPTP reader's four (GEJ056,
GEJ057), and no row past 2.4 s. A run at `pwnxvtom` had two
intuitionistic rows at 4.4 s (GEJ054+2, GEJ055+1), which both builds
end at 2.0 s run alone and the run at `kyvlvztt` did not repeat: load.

### Fresh review

`fresh-reviewer` (Fable 5.2, `high`) at `pwnxvtom`. Point 3 (R2
answered within 2 s at n = 26 and beyond) held: n = 26 to 400 refused
by the terms bound in 0.5 to 0.6 s classically and at most 0.16 s
intuitionistically, n = 1000 and 3000 within the limit. Three faults,
all fixed in `kyvlvztt`:
- **`unify` and `equal` skipped a pair never visited.** The pair's key
  was where each side's arguments start, and a constant's empty list
  starts where the next pattern's arguments do, so `(a, a)` stood for
  `(f(x), f(x))`. Past the first 64 visits unification then skipped
  `f`'s arguments: a valid sequent (`r(a), ∀x. t(g(f(x), a, k⁷⁰(e)), x),
  …`) read back an open branch (`Error::ReadBack`), and its not-valid
  form went from 0.07 ms to 891 ms intuitionistically. The key is now
  the symbol, the start, the length and the copy; the test
  `a_shared_part_is_named_whole_and_the_terms_bound_is_exact` fails on
  the old key.
- **The terms bound refused instances that fit.** `check` counted every
  atom of the body with a bound variable, also those the arena held:
  `p(f⁴(c)), ∀x. (p(x) → q) ⊢ q` was refused at a limit of 6 to 9 (its
  measure is 6), and R2 at n = 23 at 50.3 million terms where its
  measure is 33.6. Now each instance atom is found by the terms' ids
  and the atoms' symbols and arguments (never by its text), and counts
  only where the arena lacks it; both answer valid. The reviewer's
  question (an atom shared at two binder depths under a frame of two
  terms) is met by walking the body by node and depth.
- **The test's doc comment** claimed a proof in both logics; it now
  says what the test checks.

### Checks

- `cargo test --workspace` and `cargo clippy --workspace --all-targets
  -- --deny warnings` at both commits.
- The gate passed on the chain rebased onto `main@origin` (`mqxtzrzn`,
  75d landed): `ordinary-pigeons` at +1.88 % of its ceiling, within the
  tolerance (+1.83 % before the rebase; the journey is propositional,
  which this change does not reach).
- `nix flake check` under the machine lock at the report's commit
  (02:15 to 02:33): every check passed. Only this line changed after.

## Session fixup-16: the glue's licence and non-UTF-8 TPTP

Opus 5.5 at `high`, in the workspace `../deduxit-wt-step-58b-8c0bbc`
(the conversation of 75a, 75c and fixup-15), cores 10 to 12, from 75d's
two questions for the author, decided by the planning session
unattended. Nothing was pushed.

### What landed

- `oqylutum`: **`modules/_provers/ileancop_main.pl` is under the GPL.**
  It follows leanCoP 2.1's `leancop_main.pl` closely, and leanCoP's
  archive states "License: GNU General Public License" in every file
  without a version, which lets any version be chosen: the header's
  second line is `SPDX-License-Identifier: GPL-3.0-or-later`, followed by
  why, and that it is benchmark glue in no crate. The `conventions` check
  did not read Prolog or OCaml files at all; it now reads `.pl` and
  `.ml` too, and names this one file's licence line in a `case` (the
  four other `.pl` files and the `.ml` file keep the EUPL's, and a run
  with the glue's line put back to the EUPL's fails the check).
  Recorded in CLAUDE.md's conventions, `flake.md` and `bench/TOOLS.md`.
- `vupwskro`: **TPTP files whose comments are not UTF-8 are read.**
  `io::read_tptp` (the command's problem and its includes, and the
  batch's TPTP files) decodes the bytes with `tptp_text`: valid UTF-8 as
  it is; otherwise a byte that is no UTF-8 inside a `%` comment stands as
  U+FFFD, and one anywhere else (a formula, a quoted
  name, a string) is refused as "line N holds a byte that is not UTF-8
  outside a comment". The harness's `text_of` does the same in place of
  its lossy reading of every byte. All 107 of ILTP's first-order
  problems without equality that are not UTF-8 now read (`prove --logic
  classical` on each: none refused). Tests in `cli/tests/cli.rs`
  (`tptp_comments_need_not_be_utf8`, an included file too) and the
  harness's; the manual's TPTP section, the guide and the changelog say
  so.
- **The decoder is in two places**, the command's and the harness's: the
  harness depends on the core library alone, and the core's `read_tptp`
  takes text, so a shared one would be a new public function (bytes in,
  text out, or `read_tptp` taking bytes). An API change goes to the
  author: **recommended**, a public `ordinary::read_tptp_bytes(&[u8],
  &Limits)` (or `read_tptp` over `impl AsRef<[u8]>`), which the command,
  the harness and a library user reading ILTP from disk would share.
- The core's TPTP reader takes no `/* */` comment at all (a file with
  one is "not a TPTP problem"); ILTP writes `%` comments alone, and the
  decoders know the reader's `%` comments alone (the review's finding).

### Fresh review

`fresh-reviewer` (Fable 5.2, `high`) at both commits. Points 1 and 2
held: the archive's licence line as the header says; the header rule
applied by hand to the 418 sources it globs; every input path of a
TPTP file (a file, standard input, a batch, `--isolate`, JSON,
`seq print`) reads a `%` comment's byte, and a byte in a formula, a
quoted name or an included file is refused with the right line; the
decoder alone on 2 million random byte strings never panicked, gave
`from_utf8_lossy`'s text whenever it accepted and never refused valid
UTF-8; every other input still refuses text that is not UTF-8. Two
false texts, fixed in `vupwskro`:
- `bench.md`'s comparison bullet still said the command refuses the 107
  files; it now says they are read, and that the run of 2026-11-21
  converted them.
- `tptp_text`'s and `text_of`'s docs said the reader skips `/* */`
  comments, which it does not; the decoders now know `%` comments
  alone, as the reader does.
- Left as it is: `bench/COMPARISON.md` records the run of 2026-11-21,
  when the command refused the files.

### Checks

- `cargo test --workspace` and `cargo clippy --workspace --all-targets
  -- --deny warnings`; the gate passed before the review's text fixes
  (`ordinary-pigeons` +1.88 %, within the tolerance), clippy and the
  TPTP tests after them; the 107 files read again on the final build.
- `nix build .#checks.x86_64-linux.conventions`: passed, and failed with
  the glue's line put back to the EUPL's.
- `nix flake check` under the machine lock at the report's commit
  (02:57 to 03:06), on the chain rebased onto `main@origin`: every check
  passed. Only this line changed after.

## Session fixup-17: one TPTP decoder

Opus 5.5 at `high`, in the workspace `../deduxit-wt-step-58b-8c0bbc`
(the conversation of 75a, 75c, fixup-15 and fixup-16), cores 10 to 12,
from fixup-16's recommendation, decided by the planning session
unattended. Nothing was pushed.

### What landed

- `zvpusorn`: **`ordinary::tptp_text(&[u8]) -> Result<Cow<str>,
  Error>`** (feature `parse`, beside `read_tptp`): a file's text for
  `read_tptp`, UTF-8 borrowed as it is, a byte that is no UTF-8 in a `%`
  comment read as U+FFFD, one elsewhere `Error::Tptp` ("line N holds a
  byte that is not UTF-8 outside a comment", kind malformed, code
  `tptp`). The command's `io::read_tptp` and the harness's `text_of`
  call it and lose their copies. Its doc comment has an example that
  runs; the crate docs' feature list, the guide's library section, the
  changelog's Added and the rules name it.
- **The shape departs from the brief's `read_tptp_bytes(bytes,
  limits)`**, as the brief allowed when argued: both callers inline a
  file's `include('NAME').` lines between decoding and parsing, from
  files the library cannot read (it reads none), so a function from
  bytes to a `Problem` would serve neither; the decoding is the shared
  step. A library user writes `read_tptp(&tptp_text(&bytes)?, &limits)`.
  `Cow` keeps the common case (UTF-8) a borrow; the name says what it
  returns, as `read_tptp` says what it reads.
- **`breaks 0.7.0`**: the diff of both public APIs names the change once,
  under Added (`pub fn deduxit::ordinary::tptp_text(&[u8]) -> …`); its
  one semver failure is the quantifiers' new variants of `Node` and
  `Rule`, already in the changelog's breaking list.

### Fresh review

`fresh-reviewer` (Fable 5.2, `high`) at `zvpusorn`. Decoding is
identical: the removed copy against `tptp_text` on 2 million random byte
strings, equal text on every accepted one, borrowed exactly when UTF-8,
every refusal `Error::Tptp`, no panic. The argument for the shape held
(a bytes-to-`Problem` call could not sit between decoding and the
callers' inlining of includes), the doc example ran, and the public API
changed by the one addition. Two findings:
- **The refusal gained the library error's prefix**: `cannot read FILE:
  not a TPTP problem: line 2 holds …` where it read `cannot read FILE:
  line 2 holds …`, and a batch's record for such an entry now carries
  the library's `error` object (code `tptp`, kind malformed). Kept: it is
  the library's kind of error the brief asked for, and the old line was
  never released (fixup-16's reading is under Unreleased); no lock file
  or manual page quotes it.
- **"stands as"** in the public doc comment, which `writing.md` lists:
  now "is read as", in `zvpusorn`.

### Checks

- `cargo test --workspace` (the doc example among them) and `cargo
  clippy --workspace --all-targets -- --deny warnings`; the gate passed
  (`ordinary-pigeons` +1.88 %, within the tolerance); `breaks 0.7.0` as
  above.
- `nix flake check` under the machine lock at the report's commit, on
  the chain rebased onto `main@origin`: every check passed. Only this
  line changed after.

## Session fixup-18: LJT's leftovers

Opus 5.5 at `high`, in the workspace `../deduxit-wt-step-58b-8c0bbc`
(the conversation of 75a, 75c and fixups 15 to 17), cores 10 to 12,
from the entries step 54 left in `plan/later.md`. Nothing was pushed.

### What landed

- `nvqpvtmu`: **"limit of 0 B"**, traced. The Horn engine's memory
  refusal read its own account's limit; in the command's race that
  account is a part of the whole (`Account::part_of`: the bound less the
  input), so on an input near the bound it was zero, and the line said
  "the memory limit of 0 B was reached" under `--memory-limit 1MiB`
  (witness: `!(a0 -o a1), …, !(a19999 -o a20000), a0 |- a20000`, `-i`).
  The focused engine, the additive path and the inverse method applied
  `Reason::as_set` (the option's bound) themselves; the Horn and the
  essential engines did not. `conclude` now applies it to every engine's
  unknown, one place. `the_memory_limit_named_is_the_one_given` pins the
  line. The entry said "through the embedding, not traced"; the
  embedding's own engines named the right bound on every input tried.
- `mknsnsnv`: **the verdict line says why the default gave way**: where
  the SAT solver (or LJT) stops at a bound and the embedding decides,
  `prove`'s line ends `; the SAT solver gave no verdict: REASON, and the
  embedding took over`, a derivation past the bound written as "its
  derivation passes the --derivation-limit of L". Not for `Incomplete`: at first order grounding passes every
  sequent outside its classes on, and a note there said nothing a user
  can act on (it showed on the manual's first-order example). The
  batch's lines and the JSON say nothing of it. The manual's example
  (`a -> b, b -> c |- a -> c` under `--derivation-limit 1KiB`) and the
  guide say so; ILTP's SYJ202+1.004 shows it at the default bounds.
- `znzozxtz`: **`ordinary::Derivation::term` never panics**: each
  `expect` of the read-back (a hypothesis out of scope, a premise, an
  operand, an equivalence's implication or `⊥` missing, the LK-only
  arm, an empty results stack) is `Error::ReadBack` naming the
  inference (`unreadable`), a defect, since the checker refuses each and
  the crate makes none; the quantifier arms stay `unreachable!` behind
  `propositional`'s door; a pass before the walk refuses a derivation
  with no inference or a premise that does not come before its
  inference. The `# Panics` section was already gone (a derivation from
  JSON is checked first since 54a's follow-up); a test builds eleven
  broken derivations by hand
  (`a_derivation_the_read_back_cannot_read_is_refused`).
- `vnmxktzy`: **`check` reads derivations of LK and LJ**, propositional
  ones too (an LJT outcome, an embedding's LK outcome and a bare LJ
  derivation checked by hand; `cli/tests/cli.rs` and the lock's
  `check-ordinary` pin it): the entry was stale and is gone.
- Each closed entry is out of `plan/later.md`; the changelog has a line
  for the first three.

### Fresh review

`fresh-reviewer` (Fable 5.2, `high`). Points 2 (the memory bound
named, under `-j 1`, `-j 3` and the race, the JSON too; the old binary
prints "0 B" on the test's input) and 4 (`check` of every method's
outcome and bare derivation, a changed rule refused) held. Five
findings, all fixed in the commits named:
- **The gave-way line printed a running count as the estimate**: the
  refusal's `estimate_bytes` is where the read-back stopped, so
  `--derivation-limit 1129` after "estimated at 1128 bytes" was refused
  again ("estimated at 1464"). The line names the limit alone now
  (`mknsnsnv`).
- **The manual's example sat under "`--method sat` reports the bound
  instead:"**, which it does not show; it follows the default's
  sentence now (`mknsnsnv`).
- **The read-back still indexed a premise past the end** (and an empty
  derivation's root, and looped on a premise naming its own inference),
  through `from_parts` alone: a pass before the walk refuses each
  (`znzozxtz`), and the rules' sentence lists them.
- **Seven of the new refusals had no test**: six more cases in the
  test (a premise past its inference, a principal past its sequent, an
  axiom with nothing right, `∨R` without a principal, `¬L` without `⊥`
  in the arena, a cut whose first premise has nothing right); the second
  operand's has none, being the first operand's in shape.
- **`term`'s doc contradicted itself** ("a derivation the crate made …
  which the crate never makes"): reworded.

### Checks

- `cargo test --workspace` and `cargo clippy --workspace --all-targets
  -- --deny warnings` after each commit and after the review's fixes;
  the gate passed on the chain rebased onto `main@origin`
  (`onzrmpum`) before the review's fixes, `ordinary-pigeons` at its
  ceiling (+0.00 %, raised in `vpwowvor`).
- `nix flake check` under the machine lock at the report's commit
  (04:33 to 04:50), on the chain rebased onto `main@origin`: every
  check passed. Only this line changed after.

## Session fixup-19: the verdict past the drawing's limit

Opus 5.5 at `high`, in the workspace `../deduxit-wt-step-58b-8c0bbc`
(the conversation of 75a, 75c and fixups 15 to 18), cores 10 to 12,
from the brief `/tmp/linlog-handoff/start-fixup-19.md`: the pigeonhole
entry's first way (the planning session's decision, unattended) and
the comparison script's ILTP pass. Nothing was pushed.

### What landed

- `ywwvtxow`: **a derivation of LK or LJ is bounded by memory, and
  `--derivation-limit` only what is drawn.** Every reader back (the
  embedding's `linear_derivation`, unfolded with `derivation_bytes`
  lifted, and its LK read-back; LJT's `Lj`; the SAT read-back; the
  classical connection read-back, now `Refusal::Memory`; the
  intuitionistic `Emit`) charges its inferences to `memory_bytes` and
  compares nothing with `derivation_bytes`. The command gates the
  drawing instead (`Written::drawn_bytes` in `show.rs`, by the new
  public `ordinary::Derivation::drawn_bytes`, the size estimate's
  measure): past the limit the drawing is left out with "the derivation
  is not written: its N inferences are estimated at X drawn, over the
  limit of Y; prove --format json writes it, …", the verdict and its
  exit status kept, in every drawn format, `--output`, the batch's
  directory and `check`. Three places still read `derivation_bytes` on
  purpose, from the review: the intuitionistic default keeps LJT's
  derivation only where its drawing fits (`ljt::decide_drawable`), the
  tableau method builds its tableau within it (it is what the method
  shows), and the protocol's `ordinary.draw`, `export` and
  `certificate` refuse a drawing past it (`drawable`). The manual's
  limits table and `commands.md`, `--help`, the guide, the changelog,
  `limits.rs`'s table and the rules say what each bound governs; the
  manual's gave-way example uses `--work-limit 6` now, since
  `--derivation-limit` no longer makes the default give way.
- `krpumtzr`: the lock's `help-prove.txt` and `help-check.txt`, the
  only lock files the change moved.
- `lkwyqolo`: **`bench/comparison.sh` runs ILTP as its third pass**:
  both packages (`iltp`, `iltp-first-order`) in classical and
  intuitionistic logic with the tools of ordinary logic (deduxit,
  intuit, intuitR, leanCoP, nanoCoP, nanoCoP-i, ileanCoP; the default's
  stream with `deduxit-default`), resumed and sharded as the other
  passes, empty under `--growing`; `--quick` takes SYJ101+1 and SYN036+1.
  The dry run found intuit and intuitR answering a parse error on a
  first-order problem: `tools::Ordinary` has `first_order`, false for
  those two, and such a run is `refused`/`fragment`. `plan/later.md`
  keeps the pigeonhole entry's second way (shared subderivations checked
  once) and gains the review's follow-up on LJT's preference (below).

### Measurements

All on core 10 (the ILTP runs on 10 to 12), release builds of
`pmoppnoz` ("before") and of the chain ("after"; "fixed" after the
review's fixes).

ILTP's SYJ202 in intuitionistic logic at the default bounds (2 s):

| size | before, `-q` | after, `-q` | after, JSON |
|---|---|---|---|
| 4 | unknown (embedding, time limit at copy bound 9) | valid, 0.09 s, 26 MB | 2.5 MB |
| 5 | unknown: the search ended, the time limit came before the check | valid, 2.11 s, 143 MB | 10.9 MB |
| 6 | the same | valid, 2.20 s, 453 MB | 136 MB, 2.65 s |

The drawn tree: at size 4 the default leaves it out ("its 20223
inferences are estimated at 68.7 MiB drawn, over the limit of 64.0
MiB"); with `--derivation-limit none` both builds draw it, 95.9 MB of
text in 0.25 s; at sizes 5 and 6 the drawing reaches the time limit and
is left out ("the time limit of 2s was reached"), the verdict kept.
Size 5 and 6 take the whole limit because the default's LJT search for
a derivation it may prefer runs on (1 019 980 sequents, 5 s, against
the solver's 28 ms), older than this chain and now a `later.md` entry.

ILTP's 274 propositional problems in the three logics at 2 s
(`--engines auto`, three shards), before against after (before the
review's fixes): 757 decided against 761 (755 and 756 within the
2 s; the rest a little past it). Gained six: SYJ202+1.004, .005 and
.006 in intuitionistic and minimal logic. Two classical rows went the
other way, SYJ202+1.010 and SYJ208+1.010; run three times with each
build, each build loses one run in three at the limit (1.85 to 2.11 s):
noise at the edge. The fixed build again: 761 decided, 756 within the
limit, nothing lost against the chain before the fixes, the same two
edge rows against `pmoppnoz`, and the decided rows' time summed 8.8 s
against 18.8 s (LJT's translation now stops at the drawing's bound).
`summary --strict` passes all three runs: no row against a status, no
error, no disagreement.

The comparison script's dry run (`--quick --timeout 2 --cores 10`,
built under the machine lock in 3 min, run in 3 min, exit 0):
`seq-1-1-iltp.csv` has 28 rows (2 problems, 2 logics, 7 tools) and
`ranking.md` its group "ILTP (ordinary logic)"; with the `first_order`
flag, intuit and intuitR are refused SYN036+1 and prove SYJ101+1.

### Fresh review

`fresh-reviewer` (Fable 5.2, `high`). Points 2 (every drawing path
leaves the drawing out with the verdict and exit 0 kept, JSON at any
size, `--lambda` under its own bound), 4 (the shards partition, the
flag refuses only intuit and intuitR, `--growing` skips the pass) and 5
(`cargo hack check --each-feature`, `drawn_bytes` documented) held.
Its findings, all fixed in `ywwvtxow` unless named:
- **The default no longer drew 19 ILTP derivations it drew before**
  (SYJ201 from size 6, SYJ206 at 11 to 14): LJT's derivation, unbounded,
  displaced the one read off the SAT search (SYJ201+1.020: 184 826
  inferences, 14.7 GiB drawn, where the one read off is 11.7 MB of
  text; JSON 427 KB before, 310 MB). `prefer_ljt` now takes LJT's only
  where its drawing fits `derivation_bytes`, LJT's translation stopping
  past it (`decide_drawable`; `ljt_is_preferred_where_its_drawing_fits`).
  The fixed build writes the same bytes as before on SYJ201+1.006 and
  .020 and SYJ206+1.012, and gives SYJ202+1.004 its "valid" in 0.06 s
  (it drew no derivation before either).
- **The embedding's read-back charged nothing for its LK inferences**: a
  classical negation has no image, so each rule under d negations adds
  d inferences, each holding the whole sequent (2 000 hypotheses under
  20 000 negations reached 6.3 GB at a 1 GiB bound). `Out` charges each
  inference and the linear derivation beside it, and the chain asks the
  stop (`the_read_back_keeps_to_the_memory_bound`, whose linear proof
  unfolds within the bound its read-back passes).
- **The protocol drew a decided derivation of any size** (its `reads`
  name `derivation_bytes`, nothing applied it):
  `drawable` (`a_drawing_past_the_derivation_bound_is_refused`).
- **The tableau method still refuses past `--derivation-limit`**, against
  the new texts: they name the exception now (the method shows its
  tableau, which its steps build).
- **Stale text**: the changelog's fixup-18 line ("a derivation past
  `--derivation-limit` among them"), `limits.rs`'s table and the field's
  doc, LJT's and the SAT method's `# Errors` (`Refusal::Output`), the
  named method's advice to raise `--derivation-limit` (now only for a
  refusal of that bound), `gave_way`'s unreachable arm and its rules
  line, the line's "--format json writes it" under `check` (now
  "prove --format json"), `commands.md`'s "in every format … is not
  built", the guide's "made within its limits", and the comment that
  deduxit needs `$TPTP` for includes (every tool finds them above the
  problem; `lkwyqolo`).

### Checks

- `cargo clippy --workspace --all-targets -- --deny warnings` and
  `cargo test --workspace` after each commit and after the review's
  fixes (39 test binaries); the lock moved only in `help-prove.txt` and
  `help-check.txt`, reblessed in `krpumtzr`; the harness's tests on the
  `first_order` flag; shellcheck on the script.
- The gate passed twice: on the chain before the review, and on the
  fixed chain rebased onto `main@origin` (`rqqlsulk`). The ratchet:
  `ordinary-pigeons` +1.03 % over its ceiling's count (the read-back's
  charge per inference), within the 2 % tolerance; every other journey
  within it, misses moved on `search-chain-128` and `check-qbf-20-2`
  (a notice, not a failure).
- `nix flake check` under the machine lock at the report's commit
  (06:28 to 06:44), on the chain rebased onto `main@origin`: every
  check passed. Only this line changed after.

## Session fixup-20: LJT's preference within a bound

Opus 5.5 at `high`, in the workspace `../deduxit-wt-step-58b-8c0bbc`
(the conversation of 75a, 75c and fixups 15 to 19), cores 10 to 12,
from the entry fixup-19's review added to `plan/later.md`. Nothing was
pushed.

### What landed

- `zrkmnxmv`: **where the SAT solver has decided, the intuitionistic
  default gives LJT at most 2¹⁴ sequents** (`sat::PREFER_SEQUENTS`) to
  find the derivation it prefers, and past them keeps the derivation read
  off the search. `ljt::decide_preferred` takes that bound beside the
  drawing's (`Bounds`, replacing fixup-19's `decide_drawable`); it caps
  LJT's search alone, not `limits.work`, which also bounds the check's
  inferences and would have refused large derivations kept today.
  `ljt::decide` and `by_ljt` are unchanged. The size: every derivation
  the default kept from LJT on ILTP took at most 3 440 sequents
  (SYJ206+1.009), while LJT takes 1 019 980 sequents and 5 s on
  SYJ202+1.005; 16 384 sequents cost LJT under 0.1 s.
  `ljt_is_given_up_where_its_search_runs_long` builds SYJ202+1.005 (the
  file's sequent: the same solver counters and formulas) and holds the
  searches' polls under 2 000: 762 with the bound, 24 217 without it (it
  fails then, after 55 s in a debug build). The manual, the guide, the
  changelog and the rules say so; the `later.md` entry is gone, and one
  found on the way takes its place (below).

### Measurements

Release builds of `tutwkxpq` (before) and the commit (after), core 10
for single runs, 10 to 12 for the ILTP runs.

| `prove -q --logic intuitionistic` | before | after |
|---|---|---|
| SYJ202+1.004 | 0.06 s | 0.04 s |
| SYJ202+1.005 | 2.12 s | 0.05 s |
| SYJ202+1.006 | 2.20 s | 0.49 s |
| SYJ202+1.007, .008 | unknown at 2 s | the same |

The drawings fixup-19 kept are the same bytes (SYJ201+1.003, .006 and
.020, SYJ206+1.009 and .012, by hash). Through the command on all 274
problems in intuitionistic and minimal logic at 2 s (548 runs, JSON):
the same 237 valid, 272 not valid, 35 unknown, 4 without output (below),
the same 186 derivations kept from LJT, every decided outcome the same
size; 96.4 s against 88.2 s in all.

ILTP's propositional rows at 2 s in the three logics (`--engines auto`,
three shards): 763 decided, all within the limit, against 761 (756
within it); nothing lost, the two classical edge rows of fixup-19
(SYJ202+1.010, SYJ208+1.010) back, which this change does not touch
(classical logic never runs LJT). On the 761 rows both decide, the time
summed: intuitionistic 6.19 s to 2.10 s, minimal 8.47 s to 4.04 s,
classical 4.55 s and 4.61 s. `summary --strict` passes.

**Found on the way** (older than this chain, now in `plan/later.md`):
`prove --format json` writes nothing on standard output for an unknown
the time limit ended in the read-back or check (SYJ202+1.007 and .008:
the line on standard error, exit 3, no outcome).

### Fresh review

`fresh-reviewer` (Fable 5.2, `high`). Criteria 1 (no verdict changed:
the same 548 rows, `-q` and JSON, every decided outcome byte-identical,
the summed time 16.60 s to 8.15 s), 2 (the bound is LJT's search's
alone), 4 (the texts) and 5 (no dead item in four feature sets) held.
Two findings, both fixed in `zrkmnxmv`:
- **The test's generator was not ILTP's SYJ202+1.005**: its flat
  disjunctions read nested to the left, the file's to the right (202
  conflicts against 184; LJT 1.76 million sequents against 1.02). The
  generator nests to the right now and gives the file's sequent; the
  test still fails without the bound (24 217 polls). Its comment on
  LJT's polls named one cadence of two.
- **A sentence of the rules was false**: "on ILTP LJT gave one or was
  refused at the derivation bound within 0.3 s on every valid problem"
  (fixup-19's); removed.

It noted, outside the commit, that `--no-default-features --features sat
--tests` warns of `Derive::Ljt`, a variant `#[cfg(test)]` whose tests
need `parse`; no gate run builds that combination.

### Checks

- `cargo clippy --workspace --all-targets -- --deny warnings` and
  `cargo test --workspace` (39 binaries) before the review, clippy on
  core and the two tests after its fixes (a test and a rule line).
- The gate passed on the commit before the review's fixes; the ratchet's
  `ordinary-pigeons` +1.03 %, as at fixup-19 (the embedding's journey,
  which this change does not reach).
- `nix flake check` under the machine lock at the report's commit
  (07:23 to 07:40), on `main@origin` (`lqwqkxor`): every check passed.
  Only this line changed after.

## Session fixup-21: JSON for a late unknown

Opus 5.5 at `high`, in the workspace `../deduxit-wt-step-58b-8c0bbc`
(the conversation of 75a, 75c and fixups 15 to 20), cores 10 to 12,
from what fixup-20 found. One question went to the planning session
(the library change below), answered within the hour. Nothing was
pushed.

### What landed

- `rpxwmqly`: **a bound or the stop that ends the read-back or a check
  after the search decided is an unknown with that reason and the
  search's statistics**, as a bound that ends the search was (the
  planning session's decision, unattended). `ordinary::decide::ended`
  maps `Refusal::{Stopped, Memory, Work, Index}` to their reasons and
  leaves every other error as it is. LJT, the SAT solver in all three
  logics (its read-back, LJT after it, the clausal proof's check, the
  model's check), both connection provers and the model checks of the
  truth table and the tableau answer through it. So `prove --format
  json` writes an outcome where it wrote nothing (SYJ202+1.007 and .008
  at 2 s: `"verdict":"unknown","reason":{"kind":"stopped"}` with the
  solver's statistics, exit 3), the batch writes an unknown record where
  it wrote an error record, and a named method's bound there is exit 3,
  not 2. The command keeps the line "the search ended, but the time
  limit … before its answer was checked" through `Ended::after_search`:
  the stop closure notes a poll outside `Phase::Search` (LJT and the SAT
  solver only, whose read-back follows the search; on SYJ202+1.007 the
  read-back ran out of memory and the stop fired in LJT's search after
  it, so the firing poll's phase alone said nothing). `check`'s JSON
  already wrote an unknown record; the protocol's `ordinary.decide` now
  writes these outcomes too. Pinned by `a_stop_after_the_search_is_an_unknown`
  (the library), `every_decided_outcome_reads_back` (the protocol) and
  a `--work-limit 5 --format json` case in `ordinary_logic` (the
  command). The `# Errors` sections, the manual's JSON section, the
  guide, the changelog and the rules say so; the `later.md` entry is
  gone.
  - **Departs from the decision:** the embedding's read-back in
    `ordinary::decide` keeps its refusal. Beside a proved image an
    unknown verdict is a document the outcome's reader refuses (the
    review's finding: a workspace edit lost); the command's own race
    answers with `Evidence::Image` there, as before. A truth table or a
    tableau that a bound ends while it is built (the tableau's until
    its derivation is checked) stays an error too: its outcome holds
    the table or the tableau, which is not there.
- `qznvnnuy`: **`Derive::Ljt` is `#[cfg(all(test, feature =
  "parse"))]`**, and the `features` check runs `cargo hack check
  --each-feature --tests` beside its two runs: 283 s to 345 s in the
  sandbox (rebuilt both under the lock). It found two more test-only
  items under one feature alone, fixed: `goal_tree`'s test module
  (`serialize`) and a protocol test's closure (`rocq`). Every pair with
  its tests takes eight minutes on three cores and fails in more places
  (tests that assume features they do not name), so pairs build no
  tests; `plan/later.md` lists what failed.

### Fresh review

`fresh-reviewer` (Fable 5.2, `high`). Soundness held: `ended` maps only
the four bounds, defects stay errors, `prefer_ljt` and `by_ljt` keep
their behaviour, `gives_way` gives way in the same cases, and the
workspace still refuses a run its stop ended; the command's JSON, text
and batch held on SYJ202+1.007; `cargo hack check --each-feature
--tests` passed all 15 sets. Findings, all fixed in `rpxwmqly`:
- **The embedding's new unknown was a document the reader refuses**
  (`workspace apply … ordinary.decide --set method=embedding
  --work-limit 50` on a chain of 100 negations: the edit lost): reverted
  at that site, the departure above; `every_decided_outcome_reads_back`
  fails with the reverted code back.
- **The tableau's check after its search, and the manual's sentence**:
  its derivation's check refused at a bound stays an error, since the
  tableau is built from that derivation; the manual says so now, and
  its model check's stop is an unknown, as the table's.
- **Stale texts**: the rules on `gives_way` and on `--method ljt`'s
  refusals, `by_native`'s and the intuitionistic connection prover's
  `# Errors`.
- **The harness wrote `stopped` for a table's late stop** where it
  writes `timeout` (`bench/src/ordinary.rs`): one `unknown` mapping for
  its three sites now.

### Checks

- `cargo clippy --workspace --all-targets -- --deny warnings` and
  `cargo test --workspace` (39 binaries) after each commit and after the
  review's fixes; `cargo hack check --each-feature --tests` (15 sets,
  warnings denied).
- The gate passed on the chain before the review's fixes
  (`ordinary-pigeons` +1.03 %, as since fixup-19).
- `nix flake check` under the machine lock at the report's commit
  (08:58 to 09:16), on `main@origin` (`tvmvslwk`): every check passed,
  the `features` check with each feature's tests among them. Only this
  line changed after.

## Session fixup-22: tests in every pair of features

Opus 5.5 at `high`, in the workspace `../deduxit-wt-step-58b-8c0bbc`
(the conversation of 75a, 75c and fixups 15 to 21), cores 10 to 12,
from the entry fixup-21 added to `plan/later.md`. Nothing was pushed.

### What landed

- `mrnxrxny`: **`cargo hack check --feature-powerset --depth 2 --tests
  -p deduxit` passes, warnings denied.** The first full run (175 s warm)
  failed in two pairs, then a third file under the second; each test or
  test-only item now carries the `cfg` of its uses:
  - the linear session's `inferences()`, `serialize`'s and its tests':
    `any(feature = "serialize", all(test, feature = "parse"))`;
  - `tableau.rs`'s tests import `Interactive` and `expand` under
    `serialize`, as the one test that uses them is;
  - `tests/serialize.rs`: its three session tests and the session part of
    `wire_levels` under `interactive`, with their imports;
  - `tests/natural.rs` skips the tableau under `interactive` (the old
    filter named a variant that exists only there), and
    `tests/rules.rs`'s methods are one array with cfg'd elements (its
    `let mut` was unused without `sat` and `interactive`).
  The integration tests keep their files' `#![cfg(…)]` with inner
  `cfg`s, not `required-features`: `serialize.rs`, `natural.rs` and
  `rules.rs` each hold tests that need only `parse` and `serialize`
  beside ones that need `interactive` (and `latex`), so a whole-file
  requirement would skip tests or split the files (the reviewer agreed).
  No feature is turned on for tests alone (`core/Cargo.toml` untouched).
- **No test lost**: `cargo test -p deduxit --all-features -- --list`
  gives the same 923 tests before and after, line for line; every new
  gate is `interactive`, in the default features and in `test-core`'s.
- **The check**: `features-tests` (`modules/checks.nix`), the pairs with
  their tests on the crate with its integration tests (`core` and
  `core-tests`), in a CI group of its own (`modules/ci.nix`); `features`
  keeps its two runs without tests (fixup-21's `--each-feature --tests`
  is covered, each feature alone being among the pairs' sets).
  `flake.md` and CLAUDE.md say so. The `later.md` entry is gone.

### The check's cost and the decision

In the sandbox under the lock (`--max-jobs 4 --cores 8`): `features`
283 s before fixup-21, 345 s with each feature's tests; the pairs with
the unit tests added to it, 600 s. CI's `features` job took 8.2 min for
the 283 s check (`plan/reports/ci-speed.md`), about 1.6 times the local
build, so 600 s would have been about 16 minutes against the longest
job's 9: twice CI's wall time. Split, `features` takes 296 s (about 8
minutes in CI) and `features-tests` 373 s (about 10), each on a runner
of its own, so CI's wall time grows by a minute at most, for one more
runner. What it catches: a test or test-only item that breaks a pair's
test build, which no other check builds (fixup-21's `Derive::Ljt` was
one; this session fixed five); with a fault of `tests/rules.rs` put back
it fails, as it should.

### Fresh review

`fresh-reviewer` (Fable 5.2, `high`): the run passes (78 sets, no
warning), no test is lost, each gate is its uses' `cfg`, the inner
`cfg`s are right for these files, the matrix evaluates. One finding,
fixed in `mrnxrxny`:
- **The check built no integration test**: its source was the part
  `core`, without `core/tests` (in the part `core-tests` alone), so in
  the sandbox `--tests` built the library's unit tests only, and the
  rules and comments claimed more (fixup-21's `--each-feature --tests`
  had the same gap). It takes `core-tests` now: 336 s became 373 s, and
  the check fails with `tests/rules.rs`'s old `let mut` put back.

### Checks

- `cargo test -p deduxit --all-features -- --list` before and after;
  the pairs with tests in the workspace (66 s warm, exit 0); clippy with
  the default features.
- The gate passed on the commit before the review's fix (which touched
  `checks.nix` alone): `ordinary-pigeons` +1.03 %, as since fixup-19.
- `nix flake check` under the machine lock at the report's commit
  (10:15 to 10:32), on `main@origin` (`uzkwvksz`): every check passed,
  `features-tests` among them. Only this line changed after, and the
  chain was rebased onto `zuwuvsum`, which adds plan files alone.

## Session fixup-23: the first-order defaults' open items

Opus 5.5 at `high`, in the workspace `../deduxit-wt-step-58b-8c0bbc`
(the conversation of 75a, 75c, fixups 15 to 22, 77a, 77b and 78b),
cores 10 to 12, from the brief `/tmp/linlog-handoff/start-fixup-23.md`,
the open items of 76a and 76b. Nothing was pushed.

### What landed

- `uzlvorpo`: **the library's default connection prover is bounded by
  work.** On a first-order classical sequent with no method given
  (`within`, and `by_grounding`'s fallback where grounding gives way) the
  prover searches within `CONNECTION_WORK`, 2²⁶ of its steps, or the
  caller's lower bound (`connected_by_default`, `connection_limits`),
  and past it gives way to the embedding and the model search, as at any
  other bound. The command calls the prover directly under its time
  share and is unchanged.
- `orltvzsn`: **on one thread the model search goes first** for a
  first-order intuitionistic or minimal sequent with no method given
  (`models_beside`, `model_first` in `cli/src/ordinary.rs`), within its
  grace (`model_grace`, 5% of the time limit), and the embedding takes
  the rest. `prove` calls it where it does not race (`--jobs 1`,
  `--deterministic`), and the batch for every such entry, so an entry
  answers as `prove --deterministic` does, which the batch's rules ask;
  with more threads `prove` keeps its race. Before, both left such a
  sequent to the embedding alone, which answers unknown on what it
  cannot prove. The manual's ordinary-logic chapter says so.

### The measurement

The harness's `--engines auto` (the library's whole default call) on
ILTP's 2 670 first-order problems, classical, 2 s, three shards pinned
to cores 10, 11 and 12.

- **First, before 78a landed** (the 1 730 equality problems refused),
  with a bound of 2²⁵: no verdict lost, eight gained by the bound (the
  embedding proved SYN067+1 and SYN349+1, the model search refuted
  SYN414+1 and six NLP problems once the prover gave way). The most work
  a theorem took was 20 539 978 steps (GEJ012+2).
- **After the rebase onto 78a** (equality decided with its axioms; the
  `before` rows `main@origin` at `luxmwxss`), 2²⁵ **lost two theorems**:
  SET024+1 and SET108+1, which the prover proves with the axioms in
  38 670 474 and 42 723 414 steps (1.2 s and 1.3 s). The bound is now
  2²⁶, 1.57 times the most.
- **The committed bound** (`bench/defaults/connection-work-iltp-first-order-{before,after}-{1,2,3}.csv`):

  | | proved | not valid | unknown |
  |---|--:|--:|--:|
  | before | 1 003 | 103 | 1 560 |
  | after | 1 006 | 103 | 1 557 |

  No verdict lost and none against a status. The three gained (GEJ019+2,
  GEJ048+1, SET616+3) are the prover finishing just under 2 s where it
  timed out just over before: timing. At 2 s the bound changes no
  verdict, since no row reaches 2²⁶ steps within the limit; it acts
  where the library runs without a clock. On the 1 106 rows decided
  alike the time is 67.8 s before and 66.0 s after in all, the median
  ratio 0.98 (the machine ran other sessions' checks meanwhile).
- **The brief's sequent** (irreflexive, transitive, serial): before, the
  default was still in the prover at 90 s and had no end in sight; after,
  it gives way at the bound and ends unknown (the embedding's
  `incomplete`) in 102 s on core 10. A step there costs ten times what it
  costs on GEJ012+2, so a bound in steps that keeps every theorem is
  minutes there; a bound that counted the unifier's work, closer to
  time, would cut it, and is a change of the prover's measure (left
  open).

### Fresh review

`fresh-reviewer` (Fable 5.2, `medium`). No wrong verdict and no lost
theorem (the CSVs checked row by row; the caller's work bound kept; the
bound also caps the derivation's check, which could refuse only a
derivation of more inferences than the bound, an unknown that gives way, never
a wrong verdict; the batch's lines and JSON equal `prove --deterministic`'s
on three sequents; `prove` with more threads still races). Three
findings, all fixed:
- **`prove` on one thread ignored the first Ctrl-C during the model
  search's grace**, which ran before the handler was installed: the
  process died with no verdict line. It installs the handler first now
  (the first Ctrl-C gives "unknown … interrupted", exit 3).
- **The grace ran without the terminal notice**: it starts one now.
- **The library test passed without the change**: it ran under a
  caller's bound that the old code already passed on. It now also holds
  `connection_limits` to the default's own bound where the caller sets
  none.
- The report's "eleven gained" counted three timing rows; the first run
  is described as eight gained by the bound. (The review read the chain
  before the rebase onto 78a and the bound's raise to 2²⁶.)

### Checks

- `cargo clippy --workspace --all-targets -- --deny warnings` and
  `cargo test --workspace` (39 binaries) after each commit and the
  review's fixes; the behaviour lock unchanged.
- The gate's first run was stopped: the rebase onto 78a changed the
  tree under it. The full check holds its parts.
- `nix flake check` under the machine lock at the report's commit
  (21:07 to 21:29), on `main@origin` (`luxmwxss`, 78a's code with it):
  every check passed. Only this line changed after.

## Session fixup-24: the shift's spelling and Herbrand's bounds

Opus 5.5 at `high`, in the workspace `../deduxit-wt-step-58a-610ed3`
(the conversation of 75b, 75d, 76a to 76c and 77c), cores 7 to 9, from
`/tmp/linlog-handoff/start-fixup-24.md`: 77c's note on rocq-deduxit's
comments and 78b's panel's two items "not fixed, recorded". Nothing was
pushed.

### What landed

- rocq-deduxit `vxkypqzt` (1ff01e02): **the comments write the
  double-negation shift with its brackets**, `(∀x. ¬¬p(x)) → ¬¬(∀x.
  p(x))`, in `FirstOrderKripke.v`'s module header and `Chain` section,
  README and CHANGELOG (Unreleased); `.claude/rules/rocq.md` says why
  (deduxit's syntax reads the unbracketed spelling as another formula).
  No statement or proof changed. The planning session pushes it and
  moves deduxit's lock.
- `uqtvmqxv`: **Herbrand's instance search and its read-back keep to
  the memory bound** (`herbrand.rs`, shared by `herbrand` and
  first-order `resolve`).
  - The read-back charges the arena it grows (`ArenaSize`, `NODE` 192
    bytes a formula, measured about 160 with the maps), after each
    instance and each inference's replacement, the whole arena at the
    start; each inference (twice its size for the list's doubling, each
    vector with the allocator's header and rounding); and the frames
    waiting on its stacks.
  - The instance search charges each instance and the arena it grows
    (8⁸ instances of an eight-variable clause ran past 4 GB under the
    default 1 GiB, counted only against the occurrences, in the base
    too).
  - The solver and the read-back get the bound less what the instances
    and the arena hold (`Search::rest`), the solver also less the
    propositional copy it reads; a memory refusal names the bound the
    caller gave.
  - `sides` allocates each side exactly: collected from a filter, the
    sides held up to twice their length (119 MB of a 173 MB peak, by
    massif).
  - Test `the_read_back_keeps_to_the_memory_bound` (300 nested `∀`: a
    derivation by default, the clausal proof under 4 MiB), and
    `a_bound_or_the_stop_ends_the_search_for_its_reason` now checks the
    bound named at fourteen bounds (it failed with the share named).
- `rtvzszsy`: **a witness set per quantifier** (`Build::given`, cached
  per formula). A kept ground instance gives a `∀` hypothesis's or `∃`
  goal's variable the values all its atoms agree on (`match_terms`); an
  instance with an atom the body cannot match comes from another
  formula. The step order: the given witnesses, then a rule of two
  premises that closes one at once, then every other witness, then the
  other rules of two premises. The given values are among the uniform
  set, which follows them, so a short or wrong set costs order only.
  The manual's resolution example and the guide's Herbrand example show
  the shorter derivations (15 to 11 and 5 to 3 inferences). Test
  `each_quantifier_takes_the_witnesses_its_instances_give`;
  `the_read_back_asks_the_stop` in `first_order.rs` stops at the third
  step now (its six instances close in six).
- `xqpwqumk`: the lock's two first-order outputs, whose derivations are
  shorter (verdicts, instances and refutations unchanged), a commit of
  its own.

### Measurements

Peak RSS (the process starts at 11 MB), release builds of the base
`nwnrnrsu` and the head:

| input | command, bound | base | head |
|---|---|---|---|
| 1 500 nested `∀` over one atom (78b's witness) | `herbrand`, 128 MiB | 261 MB, derivation | 91 MB, clausal proof |
| the same | `resolve`, 128 MiB | 263 MB | 93 MB |
| the same | `herbrand`, default | 261 MB, 3 001 inferences | 262 MB, the same |
| 300 hypotheses `∀x. pᵢ(x)` | `herbrand`, 128 MiB | 93 MB, derivation | 96 MB, derivation |
| six nested `∀` over six constants | `herbrand`, 128 MiB | (not run) | 131 MB, clausal proof |
| `q(c1..c40), ∀x1 x2 x3. p(x1,x2,x3)` (64 040 instances, kept whole) | `herbrand`, 128 MiB | 205 MB | 162 MB |
| `q(c1..c20), ∀x1..x4. p(x1..x4)` | `herbrand`, 80 MiB | 143 MB | 105 MB, unknown at 80 MiB |

The last two stay above the bound by 10 to 17 MB past the process's
base: the solver's own accounting and the parts of the arena charged by
estimate. Neither is a regression.

The witness set, on nested quantifiers over constants (inferences, or
time):

| input | base | head |
|---|---|---|
| three nested `∀` over three constants, `herbrand` | 175 | 34 |
| four, `herbrand` (kept set whole, past `MOST_CUT`) | 1 729 | 1 729 |
| six over six, `resolve` | 60 s | 0.01 s |

ILTP's first-order problems through `herbrand` (`--timeout 2s`, three
at a time on cores 7 to 9): 2 670 problems, of which 1 840 end in the
reader's parse error (`!`, `=`) in both runs, the same set.

| verdict | base | head |
|---|---|---|
| valid, derivation read back | 326 | 346 |
| valid, clausal proof only | 139 | 119 |
| unknown | 365 | 366 |
| error | 1 840 | 1 839 |

No valid verdict and no derivation lost; 20 derivations gained. The 326
derived in both take 12.4 s instead of 15.7 s and 1 147 354 inferences
instead of 2 854 730, none slower nor longer. The one move between
unknown and error is SYN428+1, in the normal form at the 2 s boundary
(an error at 2 039 ms, the time limit at 2 051 ms).

A first order, with every rule of two premises before the uniform
witnesses, lost SYN549+1's derivation (4 872 inferences in 0.06 s
became a refusal at 598 MB): early splits made every branch repeat the
instances. Only a split that closes a premise at once goes first now,
and SYN549+1 reads back in 2 439 inferences.

### Fresh review

`fresh-reviewer` (Fable 5.2, `high`) on the three commits: no answer
changes to a wrong one; item 1 and item 3 hold (`match_terms` right for
nested terms and repeated variables; 4 300 generated first-order
sequents through `herbrand` and `resolve` against the base: no verdict
or derivation lost, 48 read-backs gained, one base read-back error
fixed). Three findings in item 2, all fixed in `uqtvmqxv`:
- **An unknown at the memory bound named the share**, not the bound
  given (`the memory limit of 9891254 B` under `--memory-limit 80MiB`),
  against `core-search.md`'s rule: `Search::decide` puts the caller's
  bound back, in the outcome and in a refusal.
- **The solver phase overspent**: its propositional copy was uncharged.
  Its share is the rest less the copy now (124 to 105 MB on the
  reviewer's witness under 80 MiB).
- **The doubled inference charge rested on a copy that is not made**,
  and refused 300 hypotheses' derivation under 128 MiB though the
  process held 93 MB. Massif found what the factor had covered by
  accident: the sides' spare capacity. `sides` is exact now, and the
  charge counts the list's doubling and the allocator's blocks; the
  derivation is built under 128 MiB again.

### Checks

- rocq-deduxit: `nix flake check` at `vxkypqzt` passed.
- `cargo clippy --workspace --all-targets -- --deny warnings`, `cargo
  test --workspace` (through the gate) after each change.
- The gate passed on the chain before the rebase (the ratchet under its
  ceilings, `ordinary-pigeons` -0.82 %); clippy and `cargo test
  --workspace` again after the rebase onto `main@origin` (`luxmwxss`,
  78a's equality with it), without a conflict.
- `nix flake check` under the machine lock at the report's commit: the
  first run (21:54 to 22:14) failed in `msrv` alone, an `if let` guard
  in `Search::decide` past the `rust-version` 1.92 (rewritten as a plain
  arm in `uqtvmqxv`); the second run (22:15 to 22:37) passed every
  check. Then the chain was rebased onto `zrpoxqsw` (fixup-23's
  defaults, `decide.rs`, the CLI and the manual; only this report
  conflicted, both sections kept), and clippy and `cargo test
  --workspace` passed there again.

### For the planning session

- **The clausal normal form overruns its bounds on many hypotheses**
  (77a's `normal::rewrite`, outside this fixup): 1 500 hypotheses
  reached 54 GB in 100 s under `seq normalize --to clausal` (an
  uncapped run of mine), 300 reached 561 MB under
  `--memory-limit 256MiB`, and `herbrand` on 1 500 took 67 s under
  `--timeout 10s` there. A fixup's worth.
- ILTP's first-order problems with `=` parsed only after 78a; the
  measurement above is on the base without it.

## Session fixup-25: the clausal normal form within its bounds

Opus 5.5 at `high`, in the workspace `../deduxit-wt-step-58b-8c0bbc`
(the conversation that wrote `normal::rewrite`), cores 10 to 12, from
`/tmp/linlog-handoff/start-fixup-25.md`: fixup-24's note that the
clausal form overran its bounds on many hypotheses. Nothing was pushed.

### The cause

Three costs, none of them the rewriting itself (1 % of `herbrand`'s
time on 1 500 hypotheses, by callgrind):
- **Each law's claim copied the whole result arena** (`law_claim`
  cloned it per equivalence step to build `⊢ C ↔ C'`). The arena grows
  with every step, since each step rebuilds the path to its redex, so
  the check of `n` hypotheses held `n` copies of an arena of `n²`
  nodes: cubic in memory, the 54 GB of 1 500.
- **The first-order printer's setup was per formula**
  (`write_first_order`): a set of every symbol, and `eigen_names`, a
  scan of every term, for each formula printed. The step listing prints
  every step's whole sequent, `n` formulas times `n` steps, so it was
  cubic in time; it ran after the search, outside every bound: the
  base's `herbrand` on 1 500 took 119 s under `--timeout 10s`.
- **The embedding's read-back charged its inferences but not the
  formulas its instances add** to the derivation's arena. A law's claim
  over a deep nest of binders (50 `∀` over a conjunction) held 1.9 GB
  under the default 1 GiB.

### What landed

- `ppomsqvu`: **the printer keeps no per-formula setup.** A clash is a
  lookup in the interner's symbol map (`Formulas::has_symbol`); the
  eigenvariables' names are kept in the interner (`Interner::eigens`),
  computed at the first print and dropped by `Formulas::interner`, the
  one way ordinary code changes the tables (a new interner starts
  without them). The cache sits in the boxed interner: inline in
  `Formulas` it tipped `lambda::Inhabitation`'s variants past Clippy's
  `large_enum_variant`. Test `eigenvariable_names_follow_the_tables`.
- `kuppuuzy`: **the read-back charges the instances it builds**, by
  `ArenaSize` (herbrand's measured estimate, moved to `derivation.rs`),
  after each inference of the first-order path; the propositional loop
  is untouched. Test `the_read_back_charges_the_instances_it_builds`,
  which fails with the charge removed.
- `ynmmkusu`: **the check keeps to its bounds.**
  - A law's claim is built in an arena of its own holding its two
    formulas (`copy_formulas`: nodes and terms operands first on
    explicit stacks, binders with their names, atoms through
    `predicate_atom`, so their keys are made again).
  - The stop is asked before each claim; each decision gets the memory
    the kept checks leave (`left_over`, `checked_bytes` by
    `ArenaSize`), and the kept checks are refused past the bound
    (`kept_within`).
  - A refusal or an unknown at the memory bound names the bound the
    caller gave, with what the kept checks held added to the need
    (`given_refusal`, `given_bound`): the first version kept the
    decision's own need and said "53759984 bytes, more than the memory
    limit of 1073741824 bytes".
  - A memory or work refusal of the LJ attempt gives way to LK, as its
    unknown does: refused, it ended the whole check.
  - Tests `a_law_s_claim_copies_its_formulas_alone` (each claim's arena
    within the nodes its two formulas reach, plus the `↔`) and
    `the_clausal_form_keeps_to_its_bounds` (work and memory in the
    rewriting, memory and the stop in the check).
- `zrtuyvyl`: **the CLI's step listing is bounded**: `steps_text`
  stops at the time limit, at Ctrl-C, or once its text passes
  `--memory-limit`, with `(the steps are cut short after K of N: …)`,
  the claims' lines and the verdict after it; `seq normalize` and
  `herbrand` answer a memory or work refusal as unknown naming the flag,
  as `resolve` does. Test `the_clausal_form_keeps_to_the_memory_limit`.
  The steps hold about as much as their text on hypotheses with short
  names, so the cut fires mostly on long names (the test's 200-letter
  predicates).
- `.claude/rules/core-ordinary.md` (the printer, the read-back, the
  check) and `cli.md` (the listing) record the reasons.

The work bound: the rewriting charges its passes to it (as before);
each claim's decision gets it whole, as the propositional claims do.
What is left of the check's time is the claims' search itself: on 300
hypotheses 54 s, 99.8 % in the connection prover (callgrind on 25), the
last claim's derivation 91 200 inferences. It is bounded by the time and
the stop.

### Measurements

Release builds of the base (`uwuwmwxo`) and the head, each run in a
scope capped at 4 GB on cores 10 to 12 (peak RSS; the process starts
at 11 MB):

| witness | command, bound | base | head |
|---|---|---|---|
| 300 hypotheses `∀x. pᵢ(x)` | `seq normalize --to clausal`, 256 MiB | 56.4 s, 711 MB, checked | 54.0 s, 179 MB, checked |
| the same | the same, default | 56.3 s, 711 MB | 54.3 s, 180 MB |
| the same | `herbrand`, `--timeout 10s` | 1.20 s, 95 MB | 0.37 s, 95 MB |
| 1 500 hypotheses | `seq normalize --to clausal`, 256 MiB, 120 s | killed at the 4 GB cap after 109 s | unknown at 120 s, 125 MB |
| the same | the same, default | killed at the cap after 110 s | unknown at 120 s, 127 MB |
| the same | `herbrand`, `--timeout 10s` | 119 s, 907 MB, valid | 3.2 s, 907 MB, valid |
| `∀x₀…x₁₄₉₉. (q(x₀) ∧ … ∧ q(x₁₄₉₉)) ⊢ q(a)` | `seq normalize`, 256 MiB or default, 120 s | unknown at 120 s, 146 MB | the same |
| the same | `herbrand`, `--timeout 10s` | unknown at 10 s, 22 MB | the same |
| `∀x₀…x₁₄₉₉. p(x₀,…,x₁₄₉₉) ⊢ p(a,…,a)` (78b's witness) | `seq normalize`, 256 MiB or default | 4.1 s, 185 MB, checked | the same |
| the same | `herbrand`, `--timeout 10s` | 1.7 s, 262 MB | 2.0 s, 261 MB |

`herbrand` on 1 500 hypotheses holds 907 MB in both builds under the
default 1 GiB: the instance search's charge, within the bound. The text
it prints is 114 MB, under the bound, so it is not cut; under
`--memory-limit 256MiB` the process peaks at 310 MB, the text beside
the library's charge.

The deep nest under the head (`∀x₀…x₄₉`, a conjunction body), `seq
normalize --to clausal`: 1.9 GB under the default before the read-back
charge, then 546 MB; under 256 MiB 149 MB, unknown at the bound named.

ILTP's first-order problems through `herbrand` (`--timeout 2s`), both
builds per problem on one core, three shards on cores 10 to 12 (both
builds on `uwuwmwxo`, before 78c):

| verdict | base | head |
|---|---|---|
| valid, derivation read back | 543 | 543 |
| unknown | 1 861 | 1 860 |
| error | 266 | 267 |

No answer lost, no derivation lost. The 543 valid in both take 394 s
instead of 452 s, none slower by more than 0.2 s. The one move is
SYN428+1, at the 2 s boundary in both (the time limit at 2.04 s, the
form's bound at 2.01 s), as in fixup-24's run.

### Fresh review

`fresh-reviewer` (Fable 5.2, `medium`) on the four commits, reading
only: no correctness finding (the cache has no stale path, `copy_formulas`
keeps binders, indices, atoms, `=` and refuses eigenvariables as
`transfer` already did, no claim is recorded checked without its
decision, the CLI's arms and the claims' lines after a cut hold). Two
requirements:
- **The report was missing**: this section.
- **The read-back's charge had no test**: the bound tests passed on
  `kept_within` alone. `the_read_back_charges_the_instances_it_builds`
  now pins it (a bound above the inferences, the linear derivation and
  the view's own least bound, below the instances' growth; it fails
  with the charge removed), folded into `kuppuuzy`.

Its question: a stop during the check now drops the steps (`seq
normalize` under `--timeout` prints only `unknown: …`), where the base
printed them with the remaining claims unknown. Intended: `cli.md`
allows it, the claims would all be unknown, and no example shows the
old output.

### Checks

- `cargo clippy --workspace --all-targets -- --deny warnings` and the
  tests after each change.
- The gate passed on the chain before the rebase: the ratchet under
  every ceiling (largest rise +1.61 % on `search-spec-chain`, journeys
  the chain does not touch; `ordinary-pigeons` −0.80 %).
- Rebased onto `main@origin` (`mrlkmlxy`, 78c with it) without a
  conflict.
- Rebased again onto `qoltpvxo` (0.8.0's release chain), the changelog
  entry folded into 0.8.0's normal forms entry, without a conflict.
- `nix flake check` under the machine lock at the report's commit (01:40
  to 02:02): every check passed. Only this line changed after.

### For the planning session

- **The claims' decision of a long clausal form is the check's cost**:
  300 hypotheses take 54 s, almost all of it the connection prover
  deriving the last claim (91 200 inferences). Bounded now; deciding
  the whole-sequent claims through Herbrand's instances and the SAT
  solver (`herbrand` decides the same 300 hypotheses in 0.4 s) would be
  the next step.

## Session fixup-26: the connection prover's setup within its bounds

Opus 5.5 at `high`, keeping the conversation of 78a and 78c, in the
workspace `../deduxit-wt-step-78a-94ff76`, cores 4 to 6, from the brief
`/tmp/linlog-handoff/start-fixup-26.md` on `opqvwylk`. Nothing was
pushed.

### The cause

Profiled with callgrind on smaller witnesses of the same shape (perf
could open no event here):
- **The classical read-back, not the matrix, held the congruence
  witness.** The prover proves a congruence axiom of 1 000 arguments in
  about 0.1 s; the read-back then builds the derivation of LK. It expands
  a branch before making its inference, so a branch of quantifier steps
  (a congruence of 3 000 arguments is a nest of 6 000) was expanded
  whole, each step an instance as large as the rest of the nest, before
  the first `push` asked the stop; and only the inferences were charged,
  not the arena the instances grew (nodes, terms, argument lists of
  3 000 terms, atoms' keys): 20 s and 2.5 GB under `--timeout 2s` and
  the default 1 GiB.
- **The matrix build** asked the stop in its unfolding and every 65 536
  nodes of `free_slots`; `literals_of` and `build` never asked, and
  `literals_of` walked the binder chain once per bound variable,
  quadratic in the nest. `free_slots` polled by node index, so a few
  thousand nodes, each a list of thousands of slots, asked once.
- **The default's test of whether grounding applies** (`grounds`, six
  times a command) was most of the predicate witness's 1.3 s at 0.1 s:
  its normal form counted a node made as one unit, though making a
  quantifier's node copies its body's free variables (thousands long
  in such a nest), and `literal` walked the scopes once per variable.
  2²¹ of those units took about 0.2 s per test.
- The intuitionistic prover's set-up (the same matrix, its prefixes) and
  its read-back, which charges its arena already, kept to the limits on
  both witnesses; it proves neither congruence.

### What landed

- `ouylvzkp`: the read-back asks the stop at every branch it expands
  (`account`, in `expand` and `push`) and charges its arena
  (`arena_bytes`: nodes, terms and lists with their indices, argument
  lists twice, atoms with their keys, every figure twice an entry's size
  for the tables' doubling) and the sides of an inference waiting for its
  premises. The matrix's `literals_of`, `build` and `free_slots` ask the
  stop by the work they do (`free_slots` charges the lists it keeps and
  counts the per-clause ones as work alone), and a variable's binder
  comes from the literal's chain, found once per literal. Tests:
  `the_read_back_asks_the_stop_and_charges_its_arena` (at least as many
  polls as the nest is deep before the first inference; unknown at the
  memory bound under 4 MiB where it proves at the default) and
  `the_matrix_asks_the_stop_by_its_work`.
- `zvwkzyxn`: grounding's normal form polls by `Nnf::work`, `literal`
  reads the scopes through a chain found once per literal, and
  `GROUNDS_WORK` is 2¹⁸ (ILTP's problems in the classes take at most
  25 683 units under the new counting, those outside 755 233; none
  reaches the bound). Test: `the_grounding_test_ends_at_its_work_bound`
  (a predicate's congruence of 500 arguments lies in the class but
  passes the bound; a small sequent still grounds).
- `ponlwnzr`: the rows below (`bench/defaults/connection-setup-iltp-*.csv`),
  the rules notes (`core-ordinary.md`, `bench.md`) and the changelog.

### Measurements

The two witnesses, time and peak RSS, on core 5 under a 4 GiB scope:

| witness | before | after |
|---|---|---|
| congruence 3 000, `--method connection --timeout 2s` | 20.05 s, 2 530 MiB | 2.09 s, 164 MiB |
| the same, intuitionistic | 2.05 s, 293 MiB | 2.07 s, 293 MiB |
| the same, `--timeout 120s --memory-limit 1GiB` | (20 s, 2.5 GB at 2 s) | 6.53 s, 958 MiB, unknown at the bound |
| the same, `--memory-limit 256MiB` | | 2.81 s, 269 MiB, unknown at the bound |
| predicate 4 000, default, `--timeout 0.1s` | 1.29 s, 185 MiB | 0.20 s, 19 MiB |
| the same, `--method connection --timeout 0.1s` | 0.25 s, 141 MiB | 0.11 s, 97 MiB |
| the same, `--method connection --timeout 2s` | 2.03 s, 278 MiB | 2.03 s, 263 MiB |

A congruence of 1 000 arguments still proves (2.9 s, 574 MiB, where it
took 4.5 s). The figures are the final build's, after the review's
fixes. What is left past 0.1 s on the predicate's default is the
six grounding tests (some milliseconds each) and the reading; on a
congruence of 1 000 arguments at 0.1 s, one stretch of about 50 ms
inside a search step.

**ILTP's 2 670 first-order problems through `--engines connection`**,
2 s, classical and intuitionistic, three shards on cores 4 to 6, the
builds one after the other:

| logic | build | proved | not valid | unknown | error |
|---|---|--:|--:|--:|--:|
| classical | before | 935 | 1 | 1 730 | 4 |
| classical | after | 937 | 1 | 1 728 | 4 |
| intuitionistic | before | 249 | 0 | 2 417 | 4 |
| intuitionistic | after | 249 | 0 | 2 417 | 4 |

No verdict lost, none against a status; the two gained (SET591+3,
SET201+3) are theorems proved just under 2 s, timing. The four errors
are GEJ056 and GEJ057's reader errors, in both builds. Every row
decided alike has the same `nodes` and `work` in both builds, so the
search is the same. On those rows the time is 58.0 s before and 54.4 s
after classically (CPU 56.1 s and 52.8 s, the median row 1.004 times)
and 4.62 s and 4.58 s intuitionistically (median 1.009): the set-up's
polls cost nothing measurable. The after rows are the final build's
(the pass ran again after the review's fixes; the first after pass
gave the same verdicts and counters).

### Fresh review

`fresh-reviewer` (Fable 5.2, `high`), on the chain to `ponlwnzr`. The
chains compute the binders and scopes the old walks did; the ILTP rows
have equal counters on every row decided alike; the witnesses as
measured. Four findings, all fixed in `lxyxzllr`:
- **A regression: the inferences that close a branch were charged no
  sides** (high). `push` had stopped charging an inference's sides,
  since `expand` charged them as the step was taken, but the axiom's
  weakenings and `⊤R`/`⊥L`, which `close` pushes itself, never went
  through `expand`: `q0, …, q29999, p ⊢ p` proved at a peak of 1 752 MiB
  under the default 1 GiB, where the base refused at the bound. `push`
  charges every inference's sides again and the `Emit` frame gives back
  what `expand` charged while they waited. Test
  `the_read_back_charges_the_sides_of_an_axiom_s_weakenings`; the
  witness ends at the bound in 0.5 s (1 054 MiB).
- **The matrix still passed the bounds in three places** (medium, as in
  the base). A node's slots were a union per child, each copying the
  growing list: a clause of 200 000 elements ran 33 s at `--timeout
  1s`; now the children's lists are joined, sorted and deduplicated once
  (0.37 s). The slots barred for a matrix kept, per clause, the union of
  the elements after each one, quadratic in memory and counted as work
  alone (791 MiB under `--memory-limit 64MiB`); now a count per slot
  tells which another element has (30 MiB). One literal of 10 000 Skolem
  terms made its patterns before its poll (971 MiB under 64 MiB); it is
  polled per argument now (60 MiB, unknown at the bound).
- **The matrix test did not pin `free_slots`' polls** (low): with them
  reverted it still passed. It now counts a hundred literals under 3 000
  binders (20 polls; with `free_slots` silenced 2, which fails it) and a
  literal of 1 000 Skolem terms (9).
- **The figures of `GROUNDS_WORK` were not the measure it compares**
  (low): `done` counts the normal form and miniscoping together, at most
  52 154 in ILTP's classes (SYJ212+1.010), up to 2 355 202 outside; the
  bound is five times the most, not ten. The docs and the rules say so;
  `grounds` agreed with the unbounded test on all 2 666 problems that
  read.

### Checks

- `cargo clippy --workspace --all-targets -- --deny warnings`, the
  ordinary suite's tests (203), the new tests.
- The gate on the chain before the review: passed (the ratchet's
  journeys none over a ceiling). After the review's fixes and the
  rebase onto `main@origin` (`wxwmmvuy`, 0.8.0's release chain and
  fixup-25): passed again.
- The changelog's entry is in 0.8.0's section, a sentence each in the
  entries of the connection prover and of grounding, both new in 0.8.0.
- `nix flake check` under the machine lock at the report's commit
  (`uorkokwz`): every check passed. Only this line changed after.

## Session fixup-27: every dependency updated

Opus 5.5 at `high`, in the workspace `../deduxit-wt-step-fixup-27-9c5358`
(cores 10 to 15), from the brief `/tmp/linlog-handoff/start-fixup-27.md`
and the `update-deps` skill, in deduxit, rocq-deduxit
(`../rocq-deduxit-fixup27`) and the client (`../deduxit.github.io-fixup27`).
I pushed nothing; the planning session pushed rocq-deduxit and deduxit
as each was ready.

### What landed

rocq-deduxit, on `zxknsvsx` (0.8.0), pushed as `main` at `uytplsqq`
(`20b1a20f`):
- `unszlzrl` keeps shfmt's two-space indent and `-s` explicitly. The new
  treefmt-nix made tabs and no `-s` shfmt's defaults (its `shfmt.nix`
  between `0d6d739a` and `b7b56d3c`), which failed `treefmt` on
  `scripts/opam-install.sh`; the settings are the old defaults written
  out, valid on either lock.
- `xlmlqsws` "flake.lock: Update": nixpkgs 2026-11-06 -> 2026-11-22
  (`4fe25e12` -> `619c39f6`), treefmt-nix 2026-10-13 -> 2026-11-25.
  NanoYalla (`6b1c25ff`) and Yalla (`a1384376`) are their upstream heads
  already. Rocq stays 9.1.1 (the package `rocq9.1-deduxit-0.8.0`).
- `uytplsqq` cachix/install-nix-action v31.11.3 -> v31.11.5.

deduxit, on `tmosnvps`, pushed as `main` at `urzxlzqy` (`a5118a71`) after
the full check on GitHub's runners (run 45721959978):
- `mvkktoxo` "Cargo update": anyhow 1.0.104 -> 1.0.105, clap and
  clap_builder 4.6.7 -> 4.6.10, clap_derive 4.6.7 -> 4.6.9, clap_lex
  1.1.1 -> 1.1.2, ctrlc 3.5.2 -> 3.5.3 (taking nix 0.31.3 -> 0.32.0),
  cc 1.11.2 -> 1.11.3, crc32fast 1.5.5 -> 1.5.6, hashbrown 0.17.1 ->
  0.17.2, pin-project-lite 0.2.17 -> 0.2.18, smallvec 1.16.5 -> 1.16.6,
  walkdir 2.5.0 -> 2.5.1, zlib-rs 0.6.8 -> 0.6.9. The direct
  dependencies among them are anyhow and clap (the command's and the
  harness's) and ctrlc (the command's); the core crate's moved none.
  Every version builds on 1.92 (cargo locked "to highest Rust 1.92
  compatible versions"); `cargo deny check advisories`: ok.
- `xklllltq` keeps shfmt's settings explicitly, as in rocq-deduxit,
  before the lock that needs it.
- `swmolmkm` "flake.lock: Update": crane 2026-11-04 -> 2026-11-18,
  nixpkgs 2026-11-12 -> 2026-11-22 (`2074cc67` -> `619c39f6`),
  rocq-deduxit `e3eecb30` -> `20b1a20f`, rust-overlay 2026-11-14 ->
  2026-11-25, treefmt-nix 2026-10-13 -> 2026-11-25.
- `xrsvquvl` the fuzz nightly 2026-11-13 -> 2026-11-25 (rustc
  1.102.0-nightly `739adecd4`).
- `xwxzvokq` the fuzz workspace's Cargo update: cc 1.11.2 -> 1.11.3;
  `cargo check --bins` on the nightly passed, its advisories ok.
- `urzxlzqy` cachix/install-nix-action v31.11.3 -> v31.11.5 in all seven
  workflows.

rustc is 1.100.0 before and after: rust-overlay's `stable` is still
1.100.0. wasm-bindgen 0.2.130 is the newest release and the
newest `wasm-bindgen-cli_0_2_130` of the new nixpkgs, so its exact pins
stay. Kani 0.68.0 is its latest release, with CBMC 6.11.0 as nixpkgs has
it. `cargo-fuzz` is nixpkgs' 0.13.2.

### Verified

- rocq-deduxit: `nix flake check` at `xlmlqsws` (with the shfmt settings
  under it) passed: the library and its tests on Rocq 9.0 to 9.3, the
  bridges, treefmt, conventions, typos, deadnix, actionlint. `actionlint`
  and `treefmt` again at `uytplsqq`.
- deduxit: the gate passed at the Cargo update and again at the flake
  update (both on cores 10 to 15). At the flake update (with the fuzz and
  actions edits in the tree), 22 flake checks built clean under the lock:
  clippy-core, test-core, doc, wasm, msrv, web-package, web-wasm-tests,
  web-core-wasm32, web-bindgen, budget, features, ratchet, treefmt,
  actionlint, deny, shear, rocq, rocq-deduxit, rocq-deduxit-library,
  export, check-certificate, manual. The full check ran on GitHub's
  runners at `urzxlzqy` and passed.
- The ratchet: no journey over its ceiling before or after either bump.
  Its cache model notes misses moved by more than 5 % and 10 000 on
  search-chain-128 and check-qbf-20-2 in both gates, the Cargo update's
  as well as the flake update's, so neither bump moved them; the note is
  not a failure, and nothing was timed for it.

### Held back

- **resvg** 0.47 (0.50 out): krilla-svg 0.8.1, the newest, still uses
  usvg 0.47, and the PDF path hands resvg's tree to it.
- **skrifa** 0.42.1 (0.50 out): the core crate's dev-dependency that
  `every_table_is_its_font_s` reads the font files with, kept at the
  version krilla 0.8.2 locks (`core-export.md`).
- **minicov** 0.3.8 (0.3.9 out): wasm-bindgen-test 0.3.80 pins it with
  `=0.3.8`, and moves with wasm-bindgen's pin.
- No other major release is open: none of the engines' crates moved, so
  no target set was needed.
- **cachix/install-nix-action v32** (2026-11-20) and v32.1.0
  (2026-11-23) are younger than the fourteen days; v31.11.5
  (2026-11-11) is the newest past them. Every other action is at its
  latest release.

### The client

On `uxtxusrn` (the stack spec's record), not pushed by me:
- `uspuuuyq` the npm dependencies, each at its newest release at least
  fourteen days old (cut-off 2026-11-11 23:10 UTC): astro 7.4.4 ->
  7.4.11, @astrojs/solid-js 7.1.2 -> 7.1.5, solid-js 1.9.18 -> 1.9.19,
  lucide-solid 1.66.0 -> 1.72.0, tailwindcss and @tailwindcss/vite
  4.3.3 -> 4.3.5, vitest 5.0.5 -> 5.1.0, then `npm update` for the
  packages under them and `npm dedupe`. Without the dedupe `npm update`
  raised @axe-core/playwright's peer `playwright-core` (`>= 1.0.0`) to
  1.65.0 beside @playwright/test's 1.64.1, and `typecheck` failed on two
  `Page` types (`tests/accessibility.spec.ts:135`); deduped, one
  playwright-core 1.64.1 remains, as before (363 -> 358 packages).
- `rmzrxzrn` cachix/install-nix-action v31.11.3 -> v31.11.5.
- `tnvosplw` shfmt's settings written out, as in the other two
  repositories (the client follows deduxit's treefmt-nix).
- `nix flake check` passed at `rmzrxzrn` (the npm and actions changes
  together, on the client's current lock); `treefmt` at `tnvosplw`.

Held in the client:
- **The flake update** (deduxit `c3d80cfa` -> `a5118a71`, and with it
  nixpkgs 2026-11-12 -> 2026-11-22): every check passes but `unit`
  (`nix flake check --keep-going`), whose test "offers the forms deduxit
  lists" (`src/lib/clausal.test.ts`) fails: deduxit's `about` now lists
  the five first-order normal forms (prenex, miniscope, skolem,
  herbrand, clausal; `yptmxuux`, `pvqsnwxz`, step 77) and the page's
  `FORMS` (`src/lib/clausal.ts`) the five propositional ones. Offering
  them is new page behaviour with its own words, and step 77's prompt
  makes the page's side step 79's, so it waits for 79a or the author;
  the lock was backed out (`jj restore flake.lock`). The lock that
  passes is one `nix flake update` away once `FORMS` has them.
- **Dropping the Biome override** (`modules/biome.nix`) waits with that
  lock: Biome 2.6.8 of the new nixpkgs is on cache.nixos.org
  (`nix path-info --store https://cache.nixos.org
  /nix/store/5f5f2yvryd768jc4pp2qpvbffyw26gw7-biome-2.6.8` prints it).
  The test the module and `.claude/rules/flake.md` give, `nix path-info
  --store https://cache.nixos.org --inputs-from . nixpkgs#biome`, does
  not answer that question: it tries to copy the derivation to the
  binary cache and failed with HTTP 404 although the output is there. The command to write there is the store path's lookup above
  (`nix eval --raw --inputs-from . nixpkgs#biome.outPath` gives it).
- **@playwright/test** stays 1.64.1: the new nixpkgs' `playwright-driver`
  is still 1.64.1. **@types/node** stays 24.19.2 (24.19.3 and 24.19.4 are
  from 2026-11-25), **typescript** 6.0.3 (6.x's newest), **fast-check**
  4.10.2 (4.10.3 is from 2026-11-18), **@axe-core/playwright** 4.14.0
  (4.14.1 from 2026-11-24); the fontsource packages, @astrojs/check and
  yaml are at their newest.
- **Solid 2.0** (the stack spec's §3.4 check): condition 1 fails,
  `solid-js`'s `latest` is 2.0.4, a stable 2.x, but from 2026-11-25
  (2.0.0 from 2026-11-17), under fourteen days; condition 2 fails,
  @astrojs/solid-js 7.1.6 (its `latest`) peers `solid-js ^1.9.13`. No
  port. No package moved past a version line of §2 (Astro 7.x,
  Tailwind 4.3, TypeScript 6, Vitest 5, Biome 2, npm 11.19.1, Node.js
  24.22.2), and `.npmrc` is as §3.8 has it.
- The client's `flake.nix` says its followed inputs are "all of them
  past the fourteen days an update waits"; deduxit's lock takes
  treefmt-nix and rust-overlay at their newest (2026-11-25), and neither
  repository's skill gates flake inputs by age. A question for the
  author: either the comment goes or deduxit's update holds those
  inputs back too.

### For the author

- The client's flake update and the Biome override's removal wait for
  the page to offer the first-order normal forms (step 79).
- The client's chain (`uspuuuyq`, `rmzrxzrn`, `tnvosplw` on
  `uxtxusrn`) was handed to the planning session to push.
- The fourteen days and the flake inputs, above.

## Session fixup-28: the redesigned page's frame at every size, and Export for every view

Opus 5.5 at `high`, 2026-11-26, from the brief
`/tmp/linlog-handoff/start-fixup-28.md`, in the client workspace `step79a`
(`/home/tux/Projects/own/deduxit.github.io-79a`) on the redesign's head
`svusqksw`, and in the deduxit workspace `deduxit-wt-step-79a-…` on
`main@origin` (this report alone), cores 4 to 9. Nothing pushed; the
client's `main` untouched; no change to the library or the bindings.

### Outcome

The four faults of the frame that 79e's walk left open are gone at their
cause, and Export writes natural deduction, a modal decision and a
lambda-term through their own calls. A second walk at 79e's fifteen sizes,
light and dark, found nothing: no control of the zoom group covered, no
logic outside the stage, no sheet's close button focusable where it is not
drawn, More uncovered, no sideways scroll.

The client's commits on the redesign's chain (change ids, oldest first):
- `lqynnsvr` Keep the bottom box and its notes clear of the zoom group;
- `uvttxyly` Lay the new tab view's logics two by two where the stage is
  narrower than the row of four;
- `rwqnonxp` Keep a sheet's close button out of the tab order where no
  sheet shows it;
- `voytrqrn` Let a compact window under 480 high scroll its page, its rows
  apart;
- `woywszlv` Walk the frame at the window sizes where its regions met, in
  the axe and target-size tests;
- `rozvwqtl` Export natural deduction, modal decisions and lambda-terms
  through their own calls;
- `sskwzpwv` Describe the bottom box beside the zoom, the sheets, the short
  compact frame and Export's views in the client's rules;
- `okuuzlrq` End a long panel above the bottom box, and hide the zoom under
  a phone's sheet (found by the walk);
- `ynvuuuyn` Answer the review (the chain's head).

### Each fault, its cause and its fix

- **The zoom group under the bottom box** (600 to about 890 wide, and with a
  panel open at 840 and wider). Cause: the box was centred on the stage's
  region at up to 560 wide, whatever stood at its sides; the zoom (132
  pixels, at the stage's lower right, 24 from the bottom like the box)
  shared its band once the region was narrower than about 870, and a panel
  in an expanded window narrowed the stage (moving the zoom left) while the
  box stayed centred on the region. Fix: the box is centred where the zoom
  leaves room and otherwise narrows and moves left, its right edge a gap
  from the zoom (`--box-clear`, `--box-width` in `app.css`), from the zoom's
  width, which `Stage.tsx` measures onto the stage's region
  (`--size-zoom`, none while no zoom shows, so the new tab view's box is
  centred as before), and from how far a panel moves the drawing aside
  (`--size-aside`, which the stage's own `right` now takes too). The notes
  are the box's width, so no note covers the zoom either. A short window
  keeps the box at the lower left, as narrow as the zoom needs. At 1280 with
  no panel the box is where it was.
- **The zoom group under a verdict note in a compact window.** Cause: the
  stage ends above the box, but the notes rise from the box over the
  stage's bottom, where the zoom stood 8 from the edge. Fix: the zoom
  stands a gap above the notes (`--size-bottom`, the notes and the box as
  the page measures them). That lifted the popovers' sheets with it
  (`placeOver` put a sheet above the zoom), and axe's walk of a goal's
  reasons at a phone's width found a goal's formulas under the goal menu's
  sheet: a sheet now keeps its old place, above where the zoom stands with
  no note, and the zoom hides while a sheet is open.
- **Panels over the zoom** (found by this session's walk: Export in a short
  window, 844x390 and 640x400, and every compact sheet). Fix: a panel of a
  medium or expanded window ends a gap above the bottom box and its notes
  and scrolls inside (it lay to 10 from the stage's bottom before), and a
  compact window's sheet (a panel, the list of views) hides the zoom while
  it is open, as a popover's sheet does.
- **The new tab view's logics wider than the stage at 600 to 840.** Cause:
  four columns of 184 with their gaps and the view's padding need 51rem
  (816 pixels), and a medium window's stage is 540 to 779 wide (an expanded
  one's from 780). Fix: a container query on the stage lays them two by two
  below 51rem, as the compact window does (departs from the design, below).
- **The sheets' close button focusable where it is not drawn.** Cause:
  `.sheet-close { display: none }` came before `.tool { display:
  inline-flex }` in `app.css` with the same weight, so `.tool` won and the
  button stood in `.panels`' flow under the toggles or a panel. Fix: the
  rule is `.tool.sheet-close`, which outweighs it; a compact window shows
  it as before.
- **More covered at 640x400, rows overlapping at 320x200.** At 640x400 the
  box and its notes reached under the tools' column; with the box clear of
  the zoom (whose column is wider than the tools') they no longer do. At
  320x200 (compact and short) the top row, the views' row, the box and the
  bar need more than 200 pixels: the app now keeps 30rem of height
  (`--size-frame-least`) in a compact window under 480 high and the page
  scrolls up and down, never sideways (WCAG 1.4.10 allows one direction).

### Export for natural deduction, modal and lambda views

The panel tells the view by `kind()` and writes from `subject()`:
- natural deduction (the ordinary suite's `natural` method, its tree view):
  the session `Natural.tsx` keeps (`naturalSession`) through `rules_export`,
  with `view.layout` the tree or the Fitch lines as the toggles show them;
  SVG, PNG and PDF from that SVG, LaTeX and Typst as text. Its panel's own
  LaTeX, Typst and SVG buttons are gone, and the file is
  `deduxit-natural-deduction.tex` (it was `natural-deduction.tex`);
- a modal decision: LaTeX and Typst of a valid outcome's derivation through
  `modal_export`; the pictures through `modal_draw`, which draws the
  derivation or, for a sequent not valid, the countermodel
  (`deduxit-countermodel.svg`); LaTeX and Typst of a sequent not valid say
  that only a valid one has a derivation and point to the picture;
- a lambda-term: LaTeX and Typst of the checked term's typing through
  `lambda_export`, the pictures through `lambda_draw`
  (`deduxit-typing.svg`); a type with no term checked says to enter one.

Text, Session and Rocq say for each of the three that deduxit writes it as
LaTeX, Typst or a picture. The links of a modal or lambda tab hold the
sequent or term alone, as the address bar's do (they never showed before:
the link waited on a session these tabs have not). The Export tool and its
key `E` are open wherever a proof has something to write (`exportable`):
a session, a modal outcome, a lambda tab's term or type; natural
deduction's tool was greyed before.

### Decisions where the guide left a choice

- **The box gives way to the zoom, not the zoom to the box**: the guide puts
  both at the stage's bottom and says nothing of a stage too narrow for
  both; the box keeps its height, its distance from the bottom and its
  centre where there is room, and only its width and place change.
- **A compact window's zoom rises above the notes**, and hides under a sheet:
  the guide's compact layout gives the zoom no place of its own.
- **The panel's height** stops above the box and its notes in a medium or
  expanded window: the guide says a panel lies over the stage there, not
  over the box.
- **Natural deduction's Session entry is off**: the page's session file of
  that proof would hold the sequent, not the natural deduction steps.

### Departures from the design (for the author)

- **The new tab view's logics are two by two on a stage narrower than 51rem**
  (departs from the design, whose medium window keeps the expanded row of
  four): the row is wider than a medium window's stage. An expanded window
  up to about 876 wide lays them two by two too.

### The walk at every size

A Playwright script (`/tmp/claude-fixup-28/walk.mjs`), not a fresh agent: the
page served from a fresh build, at 320x700, 360x740, 390x844, 599, 600, 700,
839, 840 (each x900), 1024x768, 1280x800, 1440x900, 1920x1080, 844x390,
640x400 and 320x200, light and dark, in five states each: the new tab view,
a proof closed with its verdict, Steps open, Export's LaTeX, and a modal
decision's Export. In each it checked every zoom button and More for the
element at their centre, the logics against the stage, every sheet's close
button for being focusable but not drawn, and sideways scrolling. Its first
run found the zoom under Export in a short window (844x390, 640x400) and
under every compact sheet (Steps, Export); fixed in `okuuzlrq`, the second
run found nothing. Screenshots: `/tmp/claude-fixup-28/screens/` (150, the
fifteen sizes, five states, both schemes); the runs' logs
`/tmp/claude-fixup-28/runs/`. Held by eye against the guide at 700 (the
logics two by two), 600 (the box narrowed beside the zoom), 844x390 (a panel
ending above the box) and 390x844 (a modal decision's Export sheet).

### Checks

- `nix flake check` in the client under `flock -o /tmp/linlog-machine.lock`
  with `--max-jobs 2 --cores 6`: "all checks passed!", exit 0, at
  `okuuzlrq` (Vitest 733, e2e 357 passed, none flaky) and again at the
  head `ynvuuuyn` (the same counts, none flaky).
- Before it, on cores 4 to 9 with six workers against a fresh build: the
  whole Playwright suite 357 passed; Vitest 733; Biome and `tsc` clean. The
  new window-size walks and frame tests passed six times over in both
  schemes (48 runs).
- New tests: `tests/frame.spec.ts` (the zoom uncovered at six sizes and
  under Steps and Export, a short window's panel, a phone's sheet hiding
  it; the logics inside the stage at 700, 840 and 1280; the sheet's close
  hidden in a wide window and shown in a compact one; the 320x200 page's
  rows apart and its scrolling); `natural.spec.ts`, `modal.spec.ts`,
  `lambda.spec.ts` (Export of each view, its text, its file, an entry
  deduxit cannot write). `tests/states.ts`: the walk `windowSizes` (six
  states, in the axe and target-size tests at a desktop's and a phone's
  width) and an Export state in the natural deduction, modal and lambda
  walks.
- deduxit: no code change; the report alone.

### The review

`fresh-reviewer` (Fable 5.2 at `medium`) read the chain `lqynnsvr` to
`okuuzlrq` against the brief, the guide's sections, the client's rules and
the bindings' export calls; it ran nothing. It found the box's and the
zoom's arithmetic sound at every size it worked through, the logics, the
close button and the reflow sound, the three calls given settings they
read, the sequent proofs' paths unchanged, and no test weakened. Its
findings and the answers (all in `ynvuuuyn`):
1. *A modal outcome with neither a derivation nor a countermodel (unknown,
   or not valid without one) was offered as a countermodel to draw, and
   `modal_draw` refused the save.* Held: every entry then says deduxit found
   neither, LaTeX and Typst ask for a derivation, the file is
   `deduxit-countermodel` only when there is one. Not tested: no sequent was
   at hand that stops on the budget in the page's search.
2. *`started`'s doc comment sat on `exportable`.* Held; moved.
3. *Natural deduction's picture had no test.* Held: the test saves its SVG
   and reads the Fitch lines in it.
4. Question: *the rules said every new view's link holds the sequent alone,
   but natural deduction's holds the ordinary proof's session.* The
   behaviour is the address bar's (no link holds natural deduction's
   steps); the rules' sentence now says so.
5. Question: *More's rows may lie over the zoom* (a short window's column
   grown by More, a compact bar's third row). Not this chain's: More's
   rows are open until a tool is pressed; left open below.

### Left open

- More's rows open over the zoom group in a short window, and a compact
  bar wrapped to a third row, may cover it while open (the reviewer's
  question; More closes on any tool's press). Not measured.
- A modal outcome with nothing to draw is handled by reading, not by a test.
- What 79e left for the author stands, with this session's departure added
  to "Before approving the page".

## Session fixup-29: Steps named as the literature names them, "Use its proof" up to order, the search's engine said

Opus 5.5 at `high`, 2026-11-26, from the brief
`/tmp/linlog-handoff/start-fixup-29.md`, in the client workspace `fixup-29`
(`/home/tux/Projects/own/deduxit.github.io-fixup-29`) on the client's
`main@origin` (`ynvuuuyn`), and in the deduxit workspace
`deduxit-wt-step-fixup-29-…` on `main@origin` (this report alone), cores 10
to 15. Nothing pushed; no bookmark moved; no change to the library or the
bindings.

### Outcome

The author's three answers that were the client's are built. Steps names
each step by its rule and the formula it acts on ("⊗ on B ⊗ A", "∧R on
b ∧ a", "cut on A ⊗ B"). "Use its proof" is offered for every finished proof
at the top, in the same calculus, whose sequent has the goal's formulas on
each side in any order, and the replay finds each step's formulas in the
goal it acts on. A search that closes goals says which engine did, and the
hint's line names the engine whose proof it follows. The client's full
`nix flake check` passes at the head, `xxslynwr`.

The client's commits (change ids, oldest first):
- `kxvvqqzk` Name each step in Steps by its rule and principal formula;
- `mvprowtp` Offer every proof made apart of the goal's formulas, in any
  order;
- `krkwzlrz` Say which engine the search used: on Close all, a goal's close
  and Hint;
- `xxslynwr` Answer the review: eigenvariables by path, answers for their
  session, ordered calculi (the chain's head).

### What was taken for Steps, and why

A research agent (Sonnet 5.5 at `high`) read thirteen sources, each by its
URL. The textbooks label an inference by its rule alone, beside its line:
the Open Logic Project's sequent calculus chapter (∧L, ∧R, "named for the
main operator"), Pfenning's CMU 15-414 lecture 12 on sequents (∧R, and "the
principal formula of the rule"), Girard's *Proofs and Types*, chapter 5 (R∧,
L1∧, "the principal symbol"), and Wikipedia's sequent calculus page. The
tools say which formula by where the visitor presses or by a position:
Click and coLLecT (a press on a formula picks the rule of its connective),
the Proof Tree Builder paper (arXiv 2303.05865), the Sequent Calculus
Trainer (arXiv 1507.03666), the KeYmaera X cheat sheet ("apply tactic t at
position j"), Lean's tactics chapter of *Theorem Proving in Lean 4* (a
tactic and a hypothesis's name), the Isabelle tutorial (numbered subgoals)
and the Carnap-based forall x guide (a Fitch line cites its rule, then the
lines). No source puts a goal number in a step's label, and every one names
the rule by its connective. KeY's and Logitext's own pages could not be
read, so nothing is claimed from them.

So a step reads as its rule on its principal formula, the term the textbooks
use: "⊗ on B ⊗ A", "∧R on b ∧ a", "ax on b" (an axiom names its formulas),
"cut on A ⊗ B" (the cut formula), with no goal number; that is also the
guide's "each step by its rule and formula". A search's close keeps "The
⟨engine⟩ closed goal N": it has no rule.

### Each change

- **Steps** (`StepsPanel` in `Panels.tsx`). The session document numbers
  formulas and holds no text, so the text is deduxit's own. A linear
  session's steps and cuts are replayed in the worker from the sequent (one
  request, `principals` in `steps.ts`, over `play` with an observer), each
  goal read from the view just before its step; the searches' grafts are
  left out, since no later step lies under one. An ordinary step's goal is
  opened again (`reopen` in `ordinary.ts`, what undo already did) and read
  from `ordinary_view` (`principalTexts`). Until the answer for the session
  shown arrives, a step reads as its rule alone. With quantifiers each
  eigenvariable is written by the path of the step that made it and lettered
  back as the session letters it.
- **"Use its proof"** (`apartFor`, `useApart`, `replayOnto` in `state.tsx`;
  the goal's menu in `Goal.tsx` and `Stage.tsx`). Each candidate's sequent is
  read as deduxit's start writes it (`rootOf`, cached per proof and
  sequent) and matched to the goal's formulas by text and side (`placesOf`),
  as multisets. With several, each reads "Use the proof of ⟨tab⟩"; with one,
  "Use its proof". A proof written in the goal's order replays as before.
  In another order each step's principal formula, and what a split or a cut
  sends to its first premise, are found again in the goal the step acts on
  by their text (`principals` of the source, `principalTexts` for an
  ordinary one): no position is carried over, no substitution and no
  unification is made, and every step still goes through deduxit, so a
  refused replay stays "Not used". Formulas written alike are taken as one
  formula, since they are interchangeable in a proof. In an ordered calculus
  (cyclic, Lambek) a sequent in another order is another sequent, so only
  one in the goal's order is offered.
- **The engine said** (`closedBy`, `engineOf` in `engines.ts`; the line in
  `App.tsx`; the hint's line in `Stage.tsx`). A search that closes goals
  leaves a line over the bottom box, a notice of something done in the
  guide's sense: "Goal 2 closed by the focused search.", "Every goal closed
  by the focused search.", "3 goals closed: 2 by the focused search, 1 by
  the Horn engine.". It goes at the next change or when another search
  starts. The hint's line carries the engine's chip after "Hint.", as a
  goal's note already carried it after its verdict. The engine is the one
  the outcome names: in ordinary logic the image's engine under the
  embedding, and for a first-order goal (closed or hinted by the finite
  model search) the method, which the page now names "finite model search"
  with its sources as deduxit's `models.rs` cites them (McCune's MACE,
  Claessen and Sörensson's Paradox as Reger, Suda and Voronkov 2016 state
  it; taken from deduxit's doc comment, not read in the works).

### Checks

- Vitest: 37 files, 736 tests (new: `principals` read off a session in
  `steps.test.ts`, `closedBy` and `engineOf` in `engines.test.ts`). Biome
  and `tsc` clean; `astro check` 0 errors, 0 warnings.
- Playwright, new or changed: Steps' names in linear and in ordinary logic
  (`prover.spec.ts`, `ordinary.spec.ts`); a proof made apart in another
  order used, and another sequent's proof not offered (`prover.spec.ts`,
  `ordinary.spec.ts`); the same where the goal's eigenvariables take other
  letters, and Steps' letters after a search's graft (`first-order.spec.ts`;
  the first fails with the goal's letters left unconverted, checked once);
  the engine's line after a goal's close and Close all, the hint's chip
  (`prover.spec.ts`, `ordinary.spec.ts`), the finite model search named on a
  countermodel's note (`countermodel.spec.ts`). The hint test's four lines
  now read "Hint. Focused search …": that behaviour was meant to change.
- `tests/states.ts`: Steps named by rule and formula, the goal's menu
  offering two proofs made apart in other orders, and the engine's line on
  the proved state; the axe walks (both schemes, desktop and phone) and the
  target-size walks pass.
- `nix flake check` in the client under `flock /tmp/linlog-machine.lock`
  with `--max-jobs 2 --cores 6`: "all checks passed!", exit 0, at
  `krkwzlrz` (Vitest 736, e2e 360 passed, none flaky), and again at the head
  `xxslynwr` (Vitest 736, e2e 362 passed, none flaky).
- Screenshots at 390x844 and 1280x800, light and dark: the hint's chip, the
  engine's line after Close all, Steps named, the goal's menu with two
  proofs made apart, and the goal closed by one
  (`/tmp/claude-fixup-29/screens/`, 20 files; the script is
  `/tmp/claude-fixup-29/shots.mjs`).

### The review

`fresh-reviewer` (Fable 5.2 at `medium`) read the first three commits
against the brief, the guide's sections and the client's rules; it ran
nothing. It found no fault of soundness (every replayed step goes through
deduxit, and a replay that leaves a goal open is refused). Its findings and
the answers (all in `xxslynwr`):
1. *A proof made apart whose eigenvariables take other letters than the
   goal's (each session letters them in the order its ∀ steps come) was
   found by its text and refused as "Not used".* Held: the source's
   formulas are written with each eigenvariable by the path of the step
   that made it (`byPaths`), and so are the goal's, relative to the goal;
   tested.
2. *Steps' replay leaves the searches' grafts out, so a ∀ by hand after a
   graft's took another letter than the session shows.* Held: the same
   paths, lettered back as the session letters them (`lettered`); tested
   (the hand's ∀ takes `b` after the search's `a`).
3. *Proofs in another order were offered in the ordered calculi (cyclic,
   Lambek), where they are other sequents.* Held: only one in the goal's
   order is offered there.
4. *Steps showed the last answer's formulas, by index, until the new one
   came.* Held: an answer is kept with its session and used only for it.
5. *The doc comment said a step whose replay failed has no formulas; the
   observer had read them before the step.* Held: such a step, and every
   one under it, names nothing now.
- Question: *with the guide off the hint has no line, so no engine.* Kept:
  the hint's words show with the guide on (79b's design), and its ring
  says nothing in words.
- Question: *a closed goal's line stayed over a later search's verdict.*
  Held: a new search takes the line away.
- Question: *an ordinary goal's countermodel is the SAT solver's, while the
  chip names the image's engine.* Kept: the outcome deduxit answers records
  the embedding's search alone; naming the solver needs the bindings to
  record it (below).
- Question: *a cut formula with eigenvariables read "{0.1}" in Steps.*
  Held: lettered as the session letters it.

### Left open

- An ordinary first-order proof made apart in another order whose
  eigenvariables differ is still compared by its letters, and so is "Not
  used" where the letters differ: the ordinary goal state names its
  eigenvariables by number and the page has no path for them. No wrong
  proof follows.
- An ordinary goal's Kripke countermodel names the image's engine: the
  bindings' `ordinary_close` would need to record that the SAT solver found
  the model (deduxit, not this client).
- Two or more "Use the proof of …" buttons share one sign; their names show
  with the guide on and in their hover.

## Session fixup-30: no suite named as the main one

The author's word of 2026-11-26 ("linear logic is not the 'main'
anymore"), `.claude/rules/writing.md` rule 3. Opus 5.5 at `high`, in
`../deduxit-wt-fixup-30-3e23c4`, on `main@origin` (`tttkyssp`).

### What changed where

- `lmxszxrl` README and the manual:
  - README's opening lists the suites in the page's order (ordinary,
    linear, modal, lambda-terms, rule files). "A first proof" leads with
    ordinary logic (`--logic`), then linear logic, then one modal and one
    lambda-term example. The linlog history sentence is gone (it is the
    changelog's), and "other logics" became "in each logic".
  - `docs/src/introduction.md`: the same opening, with each suite linked
    to its chapter. The tour goes one suite at a time: first proof and
    countermodel in ordinary logic (with the exit statuses), then linear
    logic (one-sided trees, `A, B |- A` and `-a`, `-i` and `!A`, the
    `-i` tree dropped, `commands.md` has it), then modal logic (`--system
    T` valid, `--system K` refuted), lambda-terms (`--lambda`, `term
    check`), and calculi of your own (`check --calculus`, `interact
    --calculus`). Export and check are unchanged.
  - `mistakes.md` links `#linear-logic` in place of the removed heading;
    `ordinary-logic.md`'s first line no longer says "also decides …
    propositional"; `architecture.md` lists every suite, not three.
- `mulvomtq` the guide: `SKILL.md`'s description and summary name the
  suites evenly and ordinary logic as first-order; "The logic" comes
  before "Syntax" and starts with `--logic`; quantifiers are said to work
  under `--logic` and in linear logic but for `--cyclic` and `--lambek`;
  the summary names `term check|inhabit` and `check --calculus`, and the
  library line names a module per suite. Budget: description 831
  characters, body 91 lines and 7 986 bytes (cuts: the fragment list after
  `seq fragment`, the web page under Optional, the pointer to section
  19). `reference.md`: the opening, the `--logic` row of section 3 and
  section 13's first sentence say first-order too; section 1 lists every
  command.
- `vmkuxsvu` crate docs: the front page names `ordinary`, `linear`,
  `modal`, `lambda` and `rules`, shows the ordinary module's example
  before the linear one, and orders "What you can do" by suite. The
  `ordinary` module's docs said "propositional" and "Nothing decides
  first-order validity here", false since 0.8.0: corrected from
  `Options::method_for` and `decide`.
- `opynoykl` the crates' descriptions, `CITATION.cff` (abstract and
  keyword order) and `deduxit --help`'s summary, ordinary logic first;
  the core crate's keyword `proof-nets` gave way to `logic`, and
  `linear-logic` moved last in both. One changelog entry (Changed),
  since user-facing descriptions changed.
- `tnmlvstn` the behaviour lock reblessed: `error-no-command.txt`, the
  help's first line, alone.
- `wnrylqsy` CLAUDE.md's opening and its line on the core crate.

### The reviewer

`fresh-reviewer` on Fable 5.2: one finding, held. `SKILL.md` still said
"a SAT solver decides it" of ordinary logic, false at first order
(`prove --logic classical "forall x. p(x) |- p(a)"` answers by the
connection prover): now "`--method` picks how it is decided", folded
into `mulvomtq`. One question, kept: `deduxit --help`'s syntax text below
the summary shows linear syntax first; it follows the real default (no
flag reads linear logic) and says how `--logic` reads ordinary logic.
Everything else checked: every new console block run, the flags,
commands, anchors, section numbers, the module paragraph against the
code, the budget.

### Checks

- `cargo test -p deduxit-cli --test readme`: 7 passed, after the last
  change too.
- The gate at `wnrylqsy` before the reviewer's one-line fix (capped,
  cores 10-12): passed; the ratchet's misses moved on
  `search-chain-128` and `check-qbf-20-2`, a note and never a failure, on
  a change of text alone.
- `nix build .#checks.x86_64-linux.manual
  .#checks.x86_64-linux.manual-links` under the machine lock: built.

### For the author (asked through the planning session)

- `prove` without `--logic` or `--system` reads linear logic, so every
  text introduces ordinary logic with a flag. Recommendation: keep the
  default (scripts and the web page rely on it, and the texts now name
  the flag first); a required logic flag would be the even alternative.
- Left as they are: the reference's sections 2 to 12 and the manual's
  how-to order still give linear logic the most room, and
  `docs/src/syntax.md` is linear logic's syntax with ordinary logic's in
  its own chapter. Evening those out is a restructuring of its own, not
  a wording fix. `docs/src/status.md` keeps its order, as the brief says.

## Session fixup-31: the Kripke check and equality, resolution's read-back bounded

Opus 5.5 at `high`, in `../deduxit-wt-step-82-141614` on `main@origin`
(`supnspsz`), cores 4 to 6 (the panel's on 7 to 9), in the conversation
of steps 82 and 83. Paused 09:18 to 09:40 for the author (the planning
session's "Pause" and "Resume"); the panel's first run was cut there and
run again whole. Nothing pushed; rocq-deduxit unchanged.

### What landed

- `prxrsxml` (F-4d-01, soundness): `KripkeStructure::refutes` reads `=`
  as identity at every world (`Forcing::atom`) and refuses a world that
  lists `=`, as `Structure` does, so a correct model with `=` is still
  accepted (`|- exists x. ~x = a` on a growing domain). The audit's
  witness (one world, no facts, `⊢ a = a`) is refused at the library's
  `check` (`equality_is_identity_at_every_world`), at `deduxit check`
  (`a_kripke_model_does_not_refute_reflexivity`, exit 1, "invalid
  refutation") and at the protocol's re-check
  (`a_forged_kripke_model_with_equality_fails`); all three fail with
  the identity reading switched off. Changelog ("Fixed"), the manual's
  `ordinary-logic.md`, `core-ordinary.md`.
- `vqozxsnq` (the Rocq side): rocq-deduxit's first-order Kripke
  semantics (`FirstOrderKripke`, `FirstOrderCheck`) reads `=` as a plain
  predicate, and the exporter listed no `=` facts, so **every
  certificate of a countermodel of a sequent with `=` true anywhere did
  not compile**, the equality axioms of `prove --format rocq` included
  (`prove --logic classical --format rocq '|- a = b'`: "Unable to unify
  true with false" through `nix run .#check-certificate`). `facts` now
  writes `("=", [e; e])` per element of each world where the sequent
  has `=`. The command's two certificates and two new snapshots
  (`deduxit/structure_equality.v`, `deduxit/countermodel_fo_equality.v`)
  compile, "proved, with no axiom". The audit's forged model would have
  had a certificate that compiles and is true (without the axioms LJ
  does not derive `⊢ a = a`), so nothing false was certified, and the
  library needs no change.
- `xuupvryk` (F-4c-01): the read-back's `mapped_atom` is held to
  `limits.terms` before the key is written (`within_terms`, shared with
  `applied_atom`), each key's memory is charged before it is written
  (`mapped_atom_charged`) and the arena it grew after, the stop is asked
  per instance and per root copied, and `bindings_text` cuts a binding
  at 4 096 bytes with `…` (`Capped`). The protocol's check takes a
  document's whole binding for the cut text (`same_bindings`), so a
  document of 0.8.0 still checks; the manual (`resolution.md`), the
  schema's `unifier` and the guide say the cut. The audit's family under
  `resolve --timeout 1s`, release: n = 20 to 23 end at 1.07 to 1.18 s
  (the read-back stopped), n = 24 and 26 at 0.04 s (the terms bound);
  debug n = 23 at 2.3 s; before, debug n = 22 took 4.6 s and n = 24
  22 s. n = 23 under `--memory-limit 1MiB` is refused in 20 ms and fits a
  20 MB scope. Test `the_read_back_keeps_to_the_bounds_on_shared_terms`:
  its terms half fails with the terms check removed, its memory half with
  the charge removed (it then gets Herbrand's own refusal).
- `kmxoxyxv` (the argument member's older finding): the model search
  on a sequent with `=` in intuitionistic or minimal logic, with
  `--model-size` given and no `--model-worlds`, ran its loop to
  `u32::MAX` levels without asking the stop and then overflowed asking
  for a Kripke model of that many worlds (`prove --logic intuitionistic
  --method models --model-size 2 --timeout 2s '|- a = b \/ ~a = b'`:
  26 s, then a panic). With `=` the levels are the structures' sizes
  alone and the end is `ModelSize` (`equality_ends_at_the_size_bound`);
  the witness now answers unknown in under a millisecond.

### The panel (on `prxrsxml` and `vqozxsnq`)

- `panel-argument` (Fable 5.2, high): the argument holds for both. The
  invariant stated from the code (an accepted model is a Kripke model of
  the equality axioms: shared elements, global constants, tables
  agreeing along the order, so identity is persistent and forces every
  axiom), checked at every site (the evaluator, the up-front passes, the
  callers, `From<Structure>`, minimal logic); the diagonal facts satisfy
  the library's growth check and its reading agrees with the Rust one.
  One older finding, the model search's loop, fixed in `kmxoxyxv`. A
  note: a certificate states the sequent as the countermodel holds it,
  so for a sequent without the axioms Rocq proves the weaker statement
  (`=` uninterpreted); nothing false.
- `panel-counterexamples` (Opus 5.5, high): no counterexample. Its own
  forcing evaluator (recursive, every refusal re-implemented) agreed with
  `refutes` on 3.5 million random models of random sequents with `=`
  (1 to 4 worlds, mutations), and with the protocol on 452 760 forged
  documents; `ordinary::decide` never called a refuted sequent valid
  (13 601 cases); 23 valid sequents with `=` refuted by no model;
  15 forged documents through `deduxit check` answered right. One older
  finding, below.
- `panel-integers` (Sonnet 5.5, high): no refutation. `=` of another
  arity or role is refused by the readers, so the identity arm always
  matches; work and stop counted; the memory charge before any build;
  the exporter's bounds: with `=` a domain of 1 023 elements or more is
  `LargeModel` (the diagonal weighs n(n + 1) against `MOST_WEIGHT`),
  4 096 without, a refusal and never a wrong certificate. Noted:
  `has_equality` is true where the symbol `=` is declared though no atom
  uses it, which can only refuse a certificate earlier.

### The reviewer

`fresh-reviewer` (Fable 5.2, medium), on all five commits: the soundness
fix, the Rocq facts and the model search hold. Four findings on the
read-back, all answered in `xuupvryk`:
- the memory charge came after the key was written (100 to 150 MB
  resident under `--memory-limit 1MiB` at n = 23): now charged before;
- the time limit passed between polls (debug n = 23, 3.5 s at 1 s): a
  poll per root copied added; one key of up to `limits.terms` symbols is
  still written between two polls, 0.18 s past the limit in release,
  1.3 s in debug, as the connection prover's read-back writes one
  instance unpolled (`core-ordinary.md`);
- the test's memory half could pass on Herbrand's refusal: it now asks
  for the read-back's own words and fails without the charge;
- a 0.8.0 document with a long binding failed the protocol's check:
  `same_bindings`, and the manual, schema and guide say the cut.

### Checks

- `cargo clippy --workspace --all-targets -- --deny warnings`: clean.
- `cargo test --workspace` (before `kmxoxyxv` and the review's fixes):
  every binary passed; after them the gate's run.
- The gate at the head (capped, cores 4-6): passed, the tests among it;
  the ratchet's misses moved on `search-chain-128` and `check-qbf-20-2`,
  a note and never a failure, on no search change.
- The Rocq certificates with `=`: four compiled with `nix run
  .#check-certificate` (two the command writes, the two snapshots).
- `nix flake check` at `kmxoxyxv` under the machine lock (cores 4-6):
  all checks passed (`rocq-deduxit` compiling the two new snapshots,
  `wire-schema`, `web-core-wasm32` among them).

### Follow-ups (for the planning session)

- **The protocol's check of `decides` ignores the call's input**
  (the counterexamples member, older than this session): `decides` reads
  the output alone, so a valid derivation or a countermodel of another
  sequent is `Held` (input `|- a = a`, output a structure refuting `|- a
  = b`: `Held`). It needs the input's sequent compared with the
  evidence's (formulas' texts as multisets, as `ordinary.instances`'
  check does), for every kind of evidence. Its own fixup.
- `Error::Structure` says "the finite structure is wrong" for a Kripke
  model too (`deduxit check` of the audit's document).
- The Kripke model search tries no model for a sequent with `=`; with
  the check reading identity it could, at least for identity worlds.

## Session fixup-35: four ILTP problems the TPTP reader refuses

Opus 5.5 at `high`, in `../deduxit-wt-step-82-141614` on `tuxxnwsr`
(87c4), cores 10 to 12, in the conversation of steps 82, 83, 87b2, 87c2
and 87c4. No panel (the fix changes a message, not how a formula is
built). Nothing pushed.

### What the defect is

`GEJ056+1`, `GEJ056+2`, `GEJ057+1` and `GEJ057+2` write their conjecture
as `((! [A,B] : (point(A) & point(B) & dipt(A,B))) => (? [X] : (line(X)
=> ((~ apt(A,X)) & (~ apt(B,X))))))` (and with `L`, `M`): the
quantifier's scope closes before the consequent, which still uses `A`
and `B`. These are free variables of a `fof` formula, which TPTP does
not allow: its language description (tptp.org,
`UserDocs/TPTPLanguage/TPTPLanguage.shtml`, "Annotated Formulae") says
that outside the CNF language every variable must be bound by a
preceding quantification with adequate scope. (Its BNF moved to
`bnf.tptp.org`, which the fetch could not read; the rule is the
description's prose, and a context-free grammar could not state it
anyway.) So the reader's refusal is right and the files are not valid
TPTP; the reader's message only said "expected a bound variable or a
constant", at the word's first letter.

### What landed

- `oyqxutpm` "Name a TPTP variable outside its quantifier's scope, and
  why it is refused": the error spans the whole word and carries a hint,
  "an upper-case word is a variable in TPTP, and no quantifier around it
  binds it: each variable of a fof formula stands inside its
  quantifier's scope". A test of the smallest failing formula,
  `(! [Ab] : p(Ab)) => q(Ab)`, in `reads_tptp_quantifiers` (fails
  before: the old message names `"A"` and has no hint). The changelog
  (`[Unreleased]`, Changed) and `core-ordinary.md` say so.

### Checks

- Every ILTP first-order problem read before and after (`deduxit seq
  print --logic classical --input-format tptp`, both release builds,
  output and status digested per problem): of 2 670, exactly the four
  read differently, by the hint alone; the other 2 666 are byte for
  byte the same, the fifth error among them (an occurrence limit,
  unchanged).
- The parser's tests; `gate` passed (the ratchet's `read-tptp`
  34 275 138 instructions, the same as at `tuxxnwsr`: the path is cold).
  No local `nix flake check`: the planning session runs every flake check
  on GitHub's runners before anything lands (its rule since that day),
  and the one started here was stopped while it waited for the lock.

### The reviewer

fresh-reviewer (Opus 5.5, high; Fable's roles moved to Opus that day):
the code change is sound and the brief is met. The diagnosis holds, the
error is made only where it was, the span is the raw word's bytes (taken
before NFC normalisation), `Clauses::located` keeps the span and the
hint, no retry of `read_tptp` depends on the error's form, and the test
fails without the fix. One false statement in this report, fixed: the
follow-up called a universal closure over the whole formula the intended
statement, which it is not (the antecedent keeps its own `∀A∀B`); the
rules file had the same gap.

### Follow-up (for the author, through the planning session)

The four problems stay refused. ILTP rates them "Theorem" (0.50), so
some provers read them anyway, presumably taking the free variables as
universally closed. That closure does not give the intended statement
("when there are two distinct points, a line connecting them can be
constructed", `∀A∀B. ((point(A) ∧ point(B) ∧ dipt(A,B)) → ∃X. …)`):
closed over the whole formula, the antecedent keeps its own `∀A∀B` and
says that every pair is two distinct points, a different formula and
likely a trivial one where `dipt` is irreflexive (the reviewer's
witness). The files' intended meaning needs the quantifier's scope moved,
an edit of the problem, not a reading. My recommendation: keep refusing
(TPTP's rule, and no reading gives the intended statement), and leave the
four out of the ILTP counts with this reason.

## Session fixup-33: an unknown first-order sequent gets no Rocq certificate

Opus 5.5 at `high`, in `../deduxit-wt-step-87c1-64a1a5` on `nvwqyuvr`
(87e3), cores 7 to 9, in the conversation of steps 87c1, 87c8, 87c7,
87c6, 87e4 and 87e3. Panel (argument and counterexamples, as the brief
asks) and the reviewer. Nothing pushed.

### What the defect is

`prove --logic classical --method embedding --format rocq 'p(a) |-
q(b)'` (87d4's witness, the smallest there is) answers unknown, exit 3:
the image is unprovable, and at first order the translation may lose
proofs (`ordinary::incomplete`). It still wrote the image's classical
assignment as a certificate over `Prop`, `Lemma certificate : ~ (forall
p_28_a_29_ q_28_b_29_ : Prop, p(a) -> q(b))`: `falsified` binds the
atoms by their identifiers and the formula printer writes a first-order
atom by its predicate and terms, so Rocq refused the file. In
intuitionistic and minimal logic the same unknown printed `no
certificate: only a classical assignment …`, the library's refusal of a
refutation that is no assignment.

### What landed

- `ovskpxkq` "Write no Rocq certificate for an unknown first-order
  sequent": `prove.rs` writes nothing for `--format rocq` where the
  command's line says unknown for that reason (`Shown::Nothing`, as for
  every other unknown; under `--linear` too, whose line says unknown as
  well, though its exit status is the image's). The manual's Rocq
  chapter and `status.md` give a certificate to a decided verdict only,
  and the honest certificate of such a sequent's non-validity is the
  first-order one from a checked structure, which the default path
  (grounding, the model search) writes. A test,
  `an_unknown_first_order_embedding_has_no_certificate` (classical and
  intuitionistic), fails before the fix. The changelog's `Fixed` and
  `cli.md` say so; no example of the manual or the guide shows this
  case.

### The net

- The gate at `ovskpxkq`, on cores 7 to 9: "gate: passed" (Clippy,
  all 39 test suites, both `cargo hack` runs, the ratchet).
- `nix build .#checks.x86_64-linux.rocq .#checks.x86_64-linux.check-certificate`
  under the machine lock: both built. `rocq-deduxit` was not run: no
  certificate's text changed, only whether one is written.
- No local `nix flake check` (the planning session's rule).

### The panel

- **Argument** (`panel-argument`, Opus 5.5 at `high`): no break. Every
  path to a certificate over `Prop` (`prove`, the batch, `check`,
  `interact`, the workspace, the protocol, the web bindings) either
  goes through the guarded arm or never meets a first-order arena (the
  classical countermodel path is refused at first order by its check,
  `check` writes the image's linear certificate); a certificate now goes
  with a decided verdict wherever the command writes one; writing
  nothing is right against a statement Rocq would accept, which would
  state only the propositional abstraction under a line that says
  unknown. Two notes, both outside the change (below).
- **Counterexamples** (`panel-counterexamples`, Opus 5.5 at `high`): no
  certificate written for an unknown in about 16 100 inputs (every
  logic and method, `--linear`, the batch, `check` of the outcomes,
  linear sequents in every mode and kernel, atom names that are Rocq's
  words); 6 998 certificates written, each compiled by the flake's
  `check-certificate`, 6 996 accepted. The head and the base agree on
  9 940 deterministic inputs but for the 101 certificates of an unknown
  the head no longer writes (Rocq refused all 101 of the base's) and 256
  `no certificate: …` lines it no longer prints. Its own reference
  (a truth table, Dyckhoff's G4ip) agreed on 2 249 propositional
  verdicts. The two certificates Rocq did not accept are below.

### The reviewer

`fresh-reviewer` (Opus 5.5 at `high`): no finding. It ran the new test
on the old `prove.rs` (it fails, with the refused certificate as the
witness) and on the new (it passes); checked that the guard's condition
is the verdict line's (`decide.rs::finish`, the one place `Searched` is
built) and placed before the old arm, so every other case writes what it
wrote, and ran the neighbouring inputs (propositional not valid in each
logic and under `--linear`, the default path's first-order certificate)
to see them unchanged; and found the records true and the manual, the
guide and the behaviour lock without an example of this output.

### Follow-ups (for the planning session)

- **A certificate over `Prop` can run Rocq out of memory**: two the base
  writes alike (classical by the SAT method, and minimal under
  `--linear`, both propositional and not valid, 607 bytes and less)
  took over 8 GB in `tauto` after the `specialize` and were killed after
  35 and 52 minutes; a third compiled after 17 minutes. The statements
  are true. A proof that rewrites the formula by the assignment
  (`cbv`, or a reflected evaluation) in place of `tauto` would end
  quickly; the inputs are in the counterexamples member's scratch
  (`/tmp/claude-1000/panel-cx-f33/work/slow1112.seq`, `slow1600.seq`).
- **The library's `rocq::write_not_valid` still writes the refused text
  when handed a ground first-order image** (the command no longer does):
  refusing it needs an `Unsupported` variant or a statement over the
  first-order calculus, part 2's matter.
- **`check` confirms a hand-edited `not_valid` outcome of a first-order
  sequent** by the image's linear refutation (exit 0, a true lemma about
  the image), though deduxit writes such an outcome as unknown
  (`serialize/ordinary.rs` takes "not valid" over an unprovable image at
  any order). The argument member could not turn it into a wrong
  answer.

## Session fixup-34: the library's default gives the model search a turn under a clock

Opus 5.5 at `high`, in `../deduxit-wt-fixup-30-3e23c4` on `yqumnktz`
(87c5), cores 13 to 15, in the conversation of 87c3, 87d4 and 87c5. The
panel on the change of `decide_within` (argument and counterexamples on
Opus, integers on Sonnet, all `high`), fresh-reviewer on Opus at `high`.
Nothing pushed.

### The defect

87c9b's F-7b-05: `ordinary::decide_within` ran the model search only
after the embedding ended unknown without being stopped. Under a clock
the provers run until the stop on most sequents they do not prove, so
the model search never ran, and the command kept an order of its own
(time shares, `by_connection`'s race, `races_the_embedding`,
`model_first`).

### Choosing the order by measurement

Everything measured on ILTP's first-order problems at 2 s on cores 13 to
15, with the harness patched for the measurement only (never committed)
to record the units each method's stop is told of; the rows are in the
session's scratch directory.

- **Model search first, within a budget** (the brief's second option)
  does not work. Its units are the solver's decisions, not its
  propagations: on the 474 problems it refutes it spends 25 to 92
  thousand units per ms (the most any needs is 26.7 M, NLP240+1 in
  classical logic, 289 ms), on theorems a median of 4.6 thousand and as
  few as 58 (SYN083+1: 2 s of `batsat`'s `propagate` on 36 atoms). A
  budget that covers the 474 (2²⁵) is seconds on most theorems, so
  every theorem would wait for it. batsat's stop hook sees no
  propagations (its `propagation_budget` has no setter), so a fairer
  unit needs batsat changed: a follow-up.
- **A budget for the embedding before the model search** (the first
  option) works only as part of two rounds: first attempts within small
  budgets (grounding, the connection prover in classical logic, the
  embedding), then the model search within 2²⁵, then the long attempts.
  A theorem the first attempts miss waits for the model search, which is
  what the order costs.
- The budgets came from a simulation over the measured rows (each
  attempt's cost at the row's own rate), then the real run. Per
  attempt: the prover's theorems need at most 2²¹ steps for 812 of
  848 (2²² saves 21 more but leaves SYN324+1's structure no time: its
  prover's 2²¹ steps take 1.7 s); the classical embedding's 60 theorems
  all fit 2²⁰ (its affine image's search costs six times the time per
  unit of the intuitionistic one); the intuitionistic embedding 2²³
  (2²⁴ would leave two Kripke models no time); grounding 2²² of its
  summed units (456 of its 467 classical verdicts and 82 of 90
  intuitionistic ones).
- A first full run without a budget for grounding lost three of the
  474 (SYN514+1, SYN518+1, SYN520+1) and SYJ036+1's theorem: grounding
  ran until the stop or until its node bound at 1.8 s, where the old
  order cut it at 90% of the limit. Grounding now has its first attempt
  too.

### What landed

- `wkkwqwwv` "Give the model search a turn before the long attempts of
  the first-order default" (`core/src/ordinary/decide.rs`): `first_order`
  runs the first attempts (grounding within `FIRST_GROUNDING_WORK`, the
  connection prover within `FIRST_CONNECTION_WORK`, the embedding within
  `first_embedding_work`), the model search within `MODEL_WORK`
  (`model_turn`), the attempts that ended at their budget again
  (`Attempt::Budget`; a caller's lower `limits.work` stays the bound),
  and the model search again where its budget ran out and the embedding
  ends unknown, unstopped. `within_budget` counts grounding's and the
  model search's budgets as the summed `Progress::work` of their polls
  (their preparation and encoding count no `limits.work`). The
  embedding's steps are `embedded`, which both rounds call. No clock and
  no thread: the order is a function of the input. The new constants
  are private (no change of the public API). A test,
  `the_model_search_has_its_turn_before_the_long_attempts`, refutes a
  classical and an intuitionistic sequent (the manual's Kripke example)
  under a stop that stands for a clock; both fail on the old order
  (`Unknown(Stopped)`). `decide_within`'s docs give the order and why,
  and the rules file says why these budgets.
- `tstwmlro` "Decide a first-order sequent by the library's default in
  the command": `natively` hands a first-order sequent with no method
  (and no `--net`) to `decide_within` whole (`by_library`,
  `by_default`, as 87c9b's parked `psvsuuvz` did on an older base); the
  shares, the race, `model_first` and `Deadline::share` are gone. An
  outcome the library decided through the embedding is written with the
  embedding's verdict line and the linear statistics; a refusal is an
  unknown line naming its flag in `prove` and the library's error in a
  batch. The manual's Kripke example names `--timeout 10s`: the README
  test runs a debug build, in which the embedding's first attempt takes
  6.6 s on that sequent (0.3 s in a release build), past the default
  limit. The manual, the guide, `cli.md` and the changelog say the new
  order. The behaviour lock needed no change.

### The measurement

`bench/command-first-order.py BIN bench/iltp-first-order/Problems
AFTER.csv 13,14,15` with a release build of `tstwmlro`, nothing built
beside it, against `bench/defaults/command-first-order-before.csv`; the
after file is `bench/defaults/command-first-order-after.csv`.

- **No decided verdict flipped.** Every one of the 474 refutations the
  model search gave comes back (207 classical, 267 intuitionistic).
- Decided rows: classical 1 290 before, 1 271 after; intuitionistic 859
  before, 861 after.

| logic | method | lost | gained |
|---|---|---|---|
| classical | connection prover, valid | 32 | |
| classical | grounding, valid | 2 | |
| classical | model search, not valid | | 15 |
| classical | SAT solver, valid (timing at the limit) | 1 | 1 |
| intuitionistic | embedding, valid | 42 | 2 |
| intuitionistic | model search, not valid | | 42 |

- The lost theorems need more than their first attempt's budget and
  then wait for the model search's turn, seconds on a theorem: the
  prover's (ALG, GEJ, SET, KRS above all; 3 to 4 M steps, which took
  0.2 to 0.5 s when the prover had 70% of the limit), the intuitionistic
  embedding's (GEJ, SET, KRS above all), and grounding's KRS162+1 and
  SYN723+1 (0.6 s before). The SAT rows are propositional problems at
  the limit whose code did not change (SYJ202+1.010 lost, SYJ208+1.010
  gained).
- The gains are refutations the model search finds now that it runs
  in every logic after the first attempts (NLP and SYN above all), and
  two intuitionistic theorems.
- Times: the classical refutations of the 474 now take a median of
  0.25 s (1.41 s before, after the prover's 70%); the intuitionistic
  ones 0.26 s (0.01 s before: the model search went first on one
  thread), the embedding's first attempt being most of it. One of the
  474 is at the edge: SYN539+1 in intuitionistic logic at 1.99 s
  (1.83 s before), where grounding spends its budget (2²² units take
  1.7 s there) before the model search finds a one-element structure in
  10 ms.

### The panel

Argument and counterexamples on Opus, integers on Sonnet, all `high`,
from the brief in the session's scratch directory.

- **A break, found by all three, fixed.** The embedding's first attempt
  handed its budget to the read-back and to `Derivation::check`, which
  refuses past `limits.work` inferences with `Refusal::Work`, an error
  that `attempt` filed as given way for good: no long attempt, and the
  answer was "the call did the most work allowed, 1048576 units; raise
  it with --work-limit N", a bound the user never set and could not
  lift. Witnesses: a classical chain of 1 200 000 negations (the
  argument member; `--method embedding` proves it in 2.3 s, the head
  said unknown), and intuitionistic sequents whose image's proof is a
  few thousand units and whose derivation of LJ has 9.6 million
  inferences (the other two). Fixed in `wkkwqwwv`: the budget bounds
  the image's search alone, the read-back and the check run under the
  caller's limits (`embedded`'s `(limits, searched)`), with
  `a_budget_bounds_the_embedding_s_search_alone`. The classical witness
  is valid at the head; the intuitionistic one is too by the
  counterexamples member's build of the head.
- **The stop after the model search's turn** (argument): where the
  caller's stop ended the turn, `first_order` went on to the long
  attempts, relying on the stop to fire again, and a long embedding
  translates the whole image before its first poll. Fixed: a stop in
  the turn ends the call with the model search's unknown
  (`Turn::Answer`).
- **`--translation` alone reached the model search** (argument), against
  `--help` ("--translation and --linear name the embedding"): fixed,
  `by_library` takes a sequent with no translation given; with one, the
  command's own embedding decides, as before.
- **`--method`'s help** still described the race (argument): fixed in
  `tstwmlro`; the lock's `help-prove` reblessed in `tnvpowzr`.
- Remarks kept: grounding's polls report `POLL` units whatever a step's
  weight, so its summed budget can overshoot by the weight per poll
  (1.8 times on a nest of 8 000 quantifiers; bounded by the occurrence
  and memory limits, deterministic); a caller's `limits.work` of the
  budget plus one repeats the first attempt in the long one; the order is
  a function of the input on one thread only (a pool's search can end its
  budget at another point); a refusal line names the method the options
  choose, not the one that refused.
- **No wrong verdict** (counterexamples): 858 random first-order
  sequents in three logics, the default against grounding, the
  embedding, the model search and the connection prover, and a
  brute-force classical evaluator on every sequent any method called
  valid; 4 050 runs under stops at many work counts, every verdict equal
  to the unstopped one, at most two polls after a stop, no `WorkLimit` the
  caller did not set; 316 pairs identical twice over; 1 152 runs at work
  limits around the budgets, each naming the caller's value; 154 runs of
  the command's output flags.
- **A follow-up, not this change** (counterexamples): the model search
  returns 0.4 to 1.5 s after its stop fires on SYJ001+1.020 and
  SYJ003+1.013 (no poll after the stop: the time is spent after its
  last poll). `--method models` does the same on the base, and the old
  command's model search ran under the same clock; the default now
  reaches it on every first-order sequent the first attempts leave
  open.

### The reviewer

fresh-reviewer (Opus 5.5, high): the requirements hold. It compared the
two CSVs itself (no flip; all 474 refutations not valid after; every
figure of the table and the changelog as stated; the committed after
file byte for byte the run's) and re-ran the 474 with the head's
release binary at 2 s: all refuted. It found, all fixed:

- the new test starts a thread, which `web-core-wasm32` (WASI) cannot:
  it joins `core32Skipped` in `modules/web.nix`, with the counts in
  `web.md` and `flake.md`;
- `by_library`'s doc gave the model search before the provers;
- `Options::method_for`'s public doc and the test
  `the_default_asks_the_model_search_last` (now `…_model_search`) still
  said the model search runs last;
- four doc comments justified their numbers by the order this change
  removed ("the command's own order", "when the prover had 70% of the
  limit"): reworded to what the numbers measure.

It also noted that the read-back fix could turn a measured row into a
stop as well as a verdict; no row of the after file names a work limit,
so none met it.

### Checks

- The library's tests, the two new ones among them (the first also run
  on the old order, where it fails); the workspace's tests and clippy at
  the head; `gate` passed before the panel's fixes (the ratchet's
  ordinary journeys within their ceilings, as at 87c5), and again at the
  head after the panel's fixes (before the reviewer's, which are docs
  and the wasm32 skip list); `web-core-wasm32` built for the skip list.
  The rustdoc,
  public and private, builds with warnings denied (a link to the private
  `CONNECTION_WORK` in `decide_within`'s docs was replaced by the
  number). `breaks 0.8.0`: none of this change's items in the
  public API's diff; the new constants are private.
- The measurement ran on the build before the panel's fixes. They can
  only turn a first attempt's refused read-back into a verdict, end a
  stopped call sooner, and route `--translation`, which the run does not
  use; so the table stands as a lower bound of the head's verdicts.

## Session fixup-36: a JSON document's atom keys held to the memory bound

Opus 5.5 at `high`, in `../deduxit-wt-step-82-141614` on `lozrkyxm`
(87e5, stacked on 87d2), cores 10 to 12, in the conversation of 87e5.
No panel (no check accepts or refuses anything else: the change is a
refusal at read time). Nothing pushed.

### What the defect is (the brief's premise did not hold)

87c5's integers member found `check --term-limit none --timeout none`
of a first-order document with a deeply shared term taking time and
memory doubling per level "after the work refusal". Reproduced with its
generator (`|- p(t)`, `t = g(t', t')` to depth n, an ordinary outcome
with a one-element structure): with `--work-limit 1000`, 0.19 s, 0.75 s,
2.9 s at depths 22, 24, 26. Callgrind at depth 18: 97 % of the time in
`FirstOrder::atom_key` called from `Tables::read`, the JSON reader. The
time is in the read, before the check, not after the refusal: the
reader writes every atom's key as its full text, and `limits.terms` was
its one bound. Under the defaults it was bounded (the term limit
refuses depth 30 at once, and with it lifted the 2 s time limit ends
the read); with both lifted nothing was, not even the memory limit. So
keeping the refusal's text while cutting the time, as the brief asked,
was impossible; the planning session chose (A): hold the keys to
`limits.memory_bytes` where `limits.terms` is none.

### What landed

`nylxknny` "Hold a JSON document's atom keys to the memory bound, and
read the command's JSON sequents within its flags":
- `Tables::read` (`core/src/serialize/sequents.rs`): after the term
  bound, the keys' bytes as written (`FirstOrder::unfolded_bytes` and
  `applied_bytes`, `first_order.rs`: each name once per term it heads,
  brackets and separators; the largest term's text beside the atoms')
  are held to `limits.memory_bytes`, `Refusal::Memory` in `Phase::Read`
  before any key is written. Applied whatever the term bound (departs
  from the plan, which said only where `limits.terms` is none): the
  reviewer showed that a count of terms is no bound on bytes, a 21 KB
  file whose function symbol has a 10 000-character name passing the
  default term limit and taking 3.9 GB. At the defaults a document is
  refused only where its keys alone would pass 1 GiB.
- The command (`cli/src/io.rs`): `prove`, `seq` and `interact` read a
  JSON sequent within the settings' `limits.terms` and
  `limits.memory_bytes` (`Most::memory_bytes`); before, a linear JSON
  sequent was read within the library's defaults, ignoring
  `--term-limit` and `--memory-limit`, and an intuitionistic one the
  memory flag (the reviewer's first finding; departs from the plan, which
  did not name it, but without it the new refusal could not be raised
  and `--term-limit none` did nothing there). A reader's memory refusal
  names `--memory-limit` (`io::refused`, `check`'s `limit_advice`).
- A test, `a_deep_shared_term_s_keys_are_held_to_memory`
  (`core/tests/serialize.rs`): depth 40 without a term bound and depth 12
  with a 1 000-byte name under the default term bound are refused under
  1 MiB; depths 4 read.
- The changelog (`[Unreleased]`, Fixed, two lines), `core-sequents.md`
  (the keys bounded by the term limit and by memory, a stale line on the
  reader's count corrected), `cli.md` (the JSON sequent's bounds), the
  manual's `--term-limit` paragraph (`docs/src/options.md`).

### Checks

- The command at the head, release build: depth 30 and 40 under
  `--term-limit none --timeout none` refused at once (exit 2, naming
  `--memory-limit`); depth 22 and 26 read and answer as before; the
  reviewer's witnesses: `prove --file lin22.json --term-limit none
  --memory-limit 1MiB`, `prove -i` of the ILL form and `seq fragment`
  refused naming the flag; `prove --file ln26.json --term-limit none`
  no longer refused at the term limit (refused at the memory bound);
  `prove -i --file ill30.json --term-limit none --memory-limit none`
  ends at the time limit; `check lo17.json` (the long name) refused
  under 1 MiB and at the defaults.
- The core's `serialize`, `first_order` and `stability` tests; every
  CLI test (the behaviour lock, README's and the manual's examples);
  clippy on both crates. `gate` passed at the head (the ratchet's
  `read-json` 12 279 707 instructions against 12 279 710, every journey
  within its tolerance).

### The reviewer

fresh-reviewer (Opus 5.5, high), on the first version (the bound only
under `limits.terms` none, counting terms): the refusal is sound (every
unfolded term writes at least a byte), every reader goes through
`Tables::read`, no other path writes keys from a document unbounded,
the defaults unchanged, every command that reaches `limit_advice` has
`--memory-limit`. Two findings, both fixed above: the command's
`prove`, `seq` and `interact` never passed `--term-limit` or
`--memory-limit` to the JSON readers (so the manual's new sentence was
false there, and an intuitionistic file could be refused by a bound no
flag raised); and the count of terms is no bound on the keys' bytes
(long names). The reviewer runs once; the fixes were checked by the
runs above, not reviewed again.

### Later candidate

Keying atoms by structure (the symbol and the argument list's id, which
the interner hash-conses) would make the keys' size the document's and
need neither bound. Every caller keys atoms by text (`atom_key` has
nine), so it is a redesign, not a fixup.

## Session fixup-37: the ordinary Rocq writers in a directory, not-valid certificates proved by evaluation

Opus 5.5 at `high`, in `../deduxit-wt-step-87c1-64a1a5` on `lozrkyxm`,
cores 7 to 9, in the conversation of 87c1, 87c6, 87e4, 87e3 and
fixup-33. Panel on part 2 (argument and counterexamples on Opus at
`high`, integers on Sonnet at `high`), fresh-reviewer on Opus at `high`.
Nothing pushed.

### What landed

- `zrnnszvs` "Move the ordinary Rocq writers into ordinary/rocq/"
  (87e5's held move, moves only): `ordinary/rocq.rs` is
  `ordinary/rocq/mod.rs` and `ordinary/rocq_models.rs` is
  `ordinary/rocq/models.rs`, a `pub(crate)` child module; the export's
  two paths and the rules' paths follow. Nothing public moves; the 47
  export snapshots are byte for byte the same.
- `qxssxsyl` "Prove a not-valid certificate over Prop by evaluation, not
  tauto": `falsified` keeps its statement word for word (`intro H.` and
  `specialize (H True False …).` too) and ends with the script of the new
  `evaluated` in place of `tauto`. Each hypothesis is proved
  (`pose proof (H ltac:(PROVE)) as xN`), then the right-nested
  disjunction of the formulas right of `⊢` is refuted, a tactic per
  subformula along the assignment, written from an explicit stack.
  `falsified_bytes` adds 160 bytes per formula for the script (the
  longest step, an equivalence refuted, is 151 with five 21-byte names).
  With it: a test that the text stays within the estimate (it fails with
  the step at 1 byte), the name counter as `u64`, the manual's example
  and paragraph (`ordinary-logic.md`), the changelog (Fixed), and
  `core-export.md`.
- `kruqqnks` "Rebless the certificates over Prop: proved by evaluation":
  the snapshots `not_valid_lk.v`, `not_valid_lj.v`,
  `not_valid_kripke_lk.v` and the lock's `format-rocq-not-valid.txt`.
  The bless also dropped a trailing blank line of the two
  `ordinary_negation_*.v`; I restored those, since the change does not
  touch them.

### Compile time, before and after

The three inputs fixup-33's counterexamples member found
(`/tmp/claude-1000/panel-cx-f33/work/h3/results.jsonl`, records 1112,
1600 and 1860; five atoms and about fifty connectives each):

| record | before (`tauto`) | after |
|---|---|---|
| 1112 (classical, `--method sat`) | killed at 8 GB after 2 081 s | 0.17 s |
| 1600 (minimal, `--linear`) | killed at 8 GB after 3 104 s | 0.13 s |
| 1860 (classical, `--method sat`) | 1 040 s | 0.17 s |

The reviewer measured 169 and 148 ms for the first two, the
counterexamples member 0.11 to 0.13 s for all three.

Rocq's time is still superlinear in the certificate's size on long or
deep formulas (both panel members, independently). Times at n = 3000:
- a right side of n atoms: about 18 s;
- a conjunction of n atoms on the left: 13.7 s;
- an n-deep nested implication on the left: more than 120 s (170 KB);
- the same at n = 250: 0.77 s against `tauto`'s 42 s.

`tauto` is faster only on flat chains of `/\` or `\/` at n = 500 (0.5 to
0.8 s against 1.3 to 2.2 s). I tried two shapes (my own generator,
`scratchpad/f37/exp/`):
- `refine ((fun y => _) (v _))` with every used name cleared at once
  takes the nested implication at n = 1000 from 4.94 s to 0.68 s;
- every way of casing on a long disjunction (`destruct`, `elim`, a
  `match`, `or_ind`) takes 6 s or far more at n = 2000, flat or nested.

So part of the growth is Rocq retyping each suffix's type. A linear
certificate would name each suffix by a local definition, so each type
is checked once; that is a follow-up below.

### Checks

- 121 certificates of fixup-33's corpus compiled with `check-certificate`,
  each in at most 0.17 s; a broken copy refused.
- `gate` passed at the chain before the panel's fixes, and again at the
  head. The `rocq`, `check-certificate` and `export` nix checks passed,
  under the lock, before the fixes. The fixes change a test, the
  counter's type and texts; no certificate changed, and the snapshots
  are the same.
- The panel:
  - **Argument:** the invariant holds on every arm; the `unreachable!`
    arms are unreachable; names cannot clash; the estimate bounds the
    text. It found the manual's claim of linear time false.
  - **Counterexamples:** about 500 certificates over every method,
    edge case and family. All compiled; every statement was
    byte-identical with the base's. No panic, and no text past its
    limit.
  - **Integers:** the `u32` name counter was unguarded, reachable only
    past an estimate of 214 GiB (now `u64`). No test held the text to
    the estimate (now one), and a test comment was stale (fixed).
- The reviewer: part 1 is a pure move, and every certificate it checked
  is accepted, with its statement unchanged. Three of my texts were
  false, all fixed: the changelog and the rules gave the slow inputs "a
  few hundred atoms" and "over an hour"; a rules line still called the
  sixty-level estimate "just past `isize::MAX`".

### Follow-up

- **Not-valid certificates with local definitions** (fixup): a
  certificate in linear time names each suffix of a long formula by a
  local definition, so that Rocq types each once. Today a 3 000-deep
  formula takes minutes, and the default 64 MiB limit admits far larger
  certificates.

## Session fixup-38: check answers a first-order "not valid" through its image as prove does

Opus 5.5 at `high`, in `../deduxit-wt-step-87c1-64a1a5` on `wqwmqpsr`
(fixup-37), cores 7 to 9, in the conversation of 87c1 to fixup-37. Panel
(argument and counterexamples on Opus at `high`; no integers member, the
change has none), fresh-reviewer on Opus at `high`. Nothing pushed.

### What landed

- `rkyrtlvz` "Answer a first-order not valid through its image as
  unknown in check": in `check_ordinary`, an outcome that says
  `not_valid` over an embedding image whose refutation's sequent is
  first-order is answered unknown, exit 3 (`unchecked_into`, the answer
  `check` already gives to a claim it holds nothing to confirm, such as
  LJT's "not valid"), with the line "unknown: the file says a
  first-order sequent of L logic is not valid by its translation's
  refutation, which leaves the sequent open, since the translation may
  lose its proofs". `prove` writes that case unknown (reason
  `incomplete`), so `check` now answers as `prove` does; before,
  `check_disproof` confirmed it, exit 0, by a refutation true of the
  image and not of the sequent.
  - First-order is the new `first_order`: a quantifier
    (`Fragment::has_quantifiers`) or an atom with arguments, not the
    sequent's first-order tables, which a JSON image can leave out beside
    a quantifier or fill with predicates of no arguments.
  - A structure or Kripke structure beside such an image is not checked:
    nothing ties its sequent to the image's, and `prove` never writes one
    there. Grounding's and the model search's outcomes (no image) keep
    their arms and are confirmed as before.
  - The test `a_first_order_not_valid_by_its_image_is_unknown` (classical
    and intuitionistic edited outcomes, an image stripped of its tables,
    a structure beside the image) fails before: exit 0. The changelog
    (Fixed), docs/src/check.md, docs/src/ordinary-logic.md,
    skills/deduxit/reference.md and `cli.md` say so.

### Checks

- `gate` passed on the final tree (two earlier runs were stopped: the
  panel's fixes changed the tree under them).
- The panel, on the first version (which tested the sequent's
  first-order tables and checked a structure beside the image):
  - **Argument:** two refutations, both fixed. An image whose atoms are
    written as plain names without `symbols` and `binders` reads with
    quantifiers and empty tables, so the guard took it as propositional
    and confirmed it (`forall x. p |- q`, exit 0). A structure beside the
    image was checked against its own sequent: an image of the valid
    `p(a) ⊢ p(a)` with grounding's structure of `p(a) |- q(a)` went from
    exit 3 to exit 0. The changelog's "still confirms" was false.
  - **Counterexamples:** the same two holes, with variants (wire levels,
    intuitionistic Kripke structures, `grade` marking a "not valid"
    answer to `a |- a` correct through a size-refused countermodel and
    an untied structure). Unedited outcomes: 80 sequents in three logics
    under six methods, 1 360 outcomes, `check` alike in both builds and
    never exit 0 for a verdict `prove` did not give; its own evaluator
    agreed with all 334 structures. Propositional outcomes: 1 560 in 12
    configurations, text and JSON, byte for byte the same.
- Every witness file of the panel and the reviewer, against the final
  build: every first-order one exits 3; those that exit 0 (grounding,
  the model search, propositional images) exit 0 in the base too.
- The reviewer (on the second version): the fix sound, the test fails
  without it, the texts true. One finding, fixed: a hand-made
  propositional image with its atoms as nullary predicates was called
  first-order (exit 3 with a false line); `first_order` now tests for
  arguments. It also noted that a forged image refutation of a valid
  first-order sequent is now unknown where it was invalid (exit 1), as
  the brief allows; `grade` then answers such an answer unknown, not
  incorrect.

### Follow-up

- **`grade` accepts a "not valid" answer to a valid problem** (in the
  base build too; the counterexamples member's
  `/tmp/claude-1000/panel-cx-f38/w/grade-aa-propimage.json`): the
  embedding outcome of `a |- b` with a countermodel of `a ⊢ a` that the
  model check refuses for size grades "correct" for `a |- a`. After a
  refused countermodel, the image's refutation is checked without being
  tied to the problem. A fix ties the image's sequent to the problem's
  translation, or answers unknown when the countermodel is refused.

## Session fixup-39: a "not valid" answer stands on evidence tied to the problem

Opus 5.5 at `high`, in `../deduxit-wt-step-87c1-64a1a5` on `zwuwwqpn`
(fixup-38), cores 7 to 9, in the conversation of 87c1 to fixup-38. Panel
(argument and counterexamples on Opus at `high`; no integers member: the
size refusal is the existing model check's, and the change does no
arithmetic), fresh-reviewer on Opus at `high`. Nothing pushed.

### What landed

- `lxpuvqsq` "Hold a not-valid answer's evidence to the problem in grade
  and the protocol":
  - **`grade`**: an ordinary outcome that says "not valid" and has a
    countermodel is graded by `check_countermodel` on that countermodel,
    which `grade` already holds to the problem by its sides; it no
    longer goes through `check_ordinary`, which checked the embedding
    image's refutation unless the countermodel was plainly wrong, so a
    correct or size-refused countermodel handed the verdict to an image
    nothing tied to the problem. The witness (the outcome of `a |- b`
    with a refused countermodel of `a ⊢ a`, graded "correct" for
    `a |- a`) is unknown now; honest answers grade as before, only the
    message is the countermodel's line.
  - **The protocol's `decides`**, which `workspace check` makes again for
    a stored value: `ordinary.decide`'s evidence (derivation,
    countermodel, structure, Kripke structure) is held to the input
    (part `sequent`, `of_input`): each side a multiset of formulas
    compared as ids after `ordinary::transfer::ids_in` copies the
    evidence's sides into a copy of the input's arena, the hypotheses
    allowed any of the equality axioms the decision adds, `⊥` for an
    empty right side outside classical logic; a derivation's own logic
    must prove in the input's (`proves_in`). `linear.prove`'s proof or
    refutation must be of the input's sequent (by text, not of a goal)
    in its mode, `modal.decide`'s outcome of the input's sequent in its
    system.
  - Tests: `a_not_valid_answer_stands_on_its_countermodel` (cli; exit 0
    before, 3 now), `a_decision_s_evidence_is_of_its_input` and
    `every_decision_s_evidence_is_of_its_input` (protocol; `Held` before
    where `Failed` is due). The changelog (Fixed), docs/src/grading.md,
    docs/src/protocol.md (the promise's row), skills/deduxit/reference.md,
    `cli.md` and `core-protocol.md`; the promise's description in the
    catalogue says "of the input's sequent".
- `rvlzsuom` raises `workspace-run`'s ratchet ceiling to 3 137 781
  instructions and 4 390 allocations (from 2 987 650 and 4 211, +5.0 %
  and +4.3 %): the journey's measured part is one `decides` check, which
  now reads the input statement, builds the equality axioms and copies
  the input's arena. The gate failed on it before the raise.

`check` (the command) is left as it is: it has no problem to tie an
outcome to; with a countermodel of one sequent refused and an image of
another it confirms the image's refutation and its line names that
image's sequent, which is true of what it names. Its JSON names no
sequent (as for every `check` record); the argument member would close
it (unknown when a countermodel is refused, or the countermodel's
sequent translated and compared with the image's), a follow-up below.

### Checks

- `gate` passed on the final chain (the run before the raise failed on
  `workspace-run` alone).
- The panel, on the first version (`decides` comparing texts, without
  the derivation's logic, and only for `ordinary.decide`):
  - **Argument:** `grade` holds at every site (valid outcomes need
    `proves_in` and `same_sides` before `check_derivation`; image,
    table and clausal evidence is unknown; a countermodel without `=`
    is held by multiset equality, which is sound since the model check
    refuses first-order arenas). Two refutations in `decides`, both
    fixed: an LK derivation claimed intuitionistic passed (a workspace
    with it printed `check: held`, exit 0, for a sequent that is not
    valid), and honest first-order decisions failed, since the printer
    names a binder apart from the derivation's eigenvariables (`∀a_1`;
    `workspace apply` printed `check: failed`, exit 2).
  - **Counterexamples:** the same logic refutation (excluded middle
    relabelled intuitionistic; an intuitionistic derivation passed as
    minimal), in the base build too. `grade` against its own Python
    reference (Kripke forcing with frame checks, truth tables): 4 300
    countermodel outcomes, mutated and broken, no "correct" without a
    real refutation, no right answer graded incorrect; 600 problem pairs
    graded crosswise in both builds, no difference; 1 986 honest answers
    of every method and kind, 5 958 grades per build, no difference but
    the intended (a padded honest countermodel under 64 KiB is unknown
    where the image graded it correct). 254 honest workspaces held in
    both builds; 4 681 forged ones, one flag (the logic relabel).
- The panel's witnesses against the final build: every forged workspace
  is `check: failed`, exit 1.
- The reviewer (on the second version): `grade` sound, both tests fail
  without the fix, `ids_in` sound (one id only for formulas alike up to
  bound names; a symbol in another role is no match), the ceiling raise
  justified. One finding, fixed after the review: `linear.prove`'s and
  `modal.decide`'s `decides` were not held to their input either (a proof
  of `|- a, ~a` held for `|- a, ~b`, a K countermodel of `[]p |- [][]p`
  for `p |- p`), and the promise text now claimed they were. Its four
  cases are `every_decision_s_evidence_is_of_its_input`; no second
  review ran on that last fix.

### Follow-up

- **`grade` compares an ordinary answer's sides by text** (`same_sides`):
  an honest first-order derivation whose binder an eigenvariable's name
  takes prints `∀a_1` and grades "incorrect" (prove's own JSON for
  `forall a. p(a) |- forall a. p(a)`). Wrong in the safe direction, older
  than this fixup. The protocol compares as ids now; the CLI cannot reach
  `ordinary::transfer`, so a fix needs a public comparison of sequents
  across arenas: an API change, for the author.
- **`check` of an outcome whose countermodel and image disagree** (above):
  answer unknown where a countermodel is present and refused, or tie the
  two.

## Session fixup-40: check confirms an outcome only by evidence of one sequent

Opus 5.5 at `high`, in `../deduxit-wt-step-87c1-64a1a5` on `lkpuszrx`
(fixup-39), cores 7 to 9, in the conversation of 87c1 to fixup-39. Panel
(argument and counterexamples on Opus at `high`), fresh-reviewer on Opus
at `high`. Nothing pushed.

### What landed

- `snvytuvl` "Confirm an outcome in check only by an image refutation
  that stands for it": in `check_ordinary`, a propositional "not valid"
  over an embedding image is confirmed by the image's refutation only
  where `untied` finds nothing wrong:
  - the translation decides the outcome's logic;
  - the refutation refutes the whole image (no goal), in
    `Translation::target().mode`;
  - no structure or Kripke structure stands beside it;
  - a countermodel, right or refused at a bound (a wrong one is answered
    invalid first, as it was), has a sequent that, translated by the
    outcome's logic and translation, prints as the image. A countermodel
    is propositional (its check refuses a first-order arena), so that
    image holds no binder and its text is the formula.

  Otherwise the answer is unknown, exit 3, with the reason. The brief's
  other option, unknown wherever a countermodel is refused, was not
  taken: an honest outcome with a countermodel too large to check and a
  sound image refutation, confirmed today, would have become unknown.
  The test `a_countermodel_of_another_sequent_confirms_nothing` (a right
  countermodel of `c ⊢ d`, the same padded past 64 KiB, a goal, a mode;
  exit 0 before on each, 3 now). The changelog (Fixed), docs/src/check.md,
  docs/src/ordinary-logic.md, skills/deduxit/reference.md, `cli.md`.

### Checks

- `gate` passed on the final tree, and the `msrv` check (the workspace
  on 1.92) after the reviewer's finding.
- The panel, on the first version (the countermodel's translation
  compared with the image, nothing else):
  - **Argument:** the text comparison sound for a propositional image;
    every outcome `prove` writes agrees (60 sequents, all logics and
    translations, the batch). Two holes, both also in the base and
    without a countermodel: a refutation of a goal off the image's roots
    (`a, b |- a`'s image refuted on `⊢ ~b` alone, exit 0) and an image in
    another mode than the translation's (classical, no weakening, for the
    affine translation). A structure beside a propositional image was
    never looked at. The docs said a countermodel of another sequent gets
    exit 3, false for a wrong one (exit 1).
  - **Counterexamples:** the same two holes (56 edited outcomes of valid
    sequents, all exit 0 at the first version, judged by its own truth
    tables). Honest outcomes: 1 248 single outcomes and 1 968 batch
    files, `check` in text and JSON by both builds, byte for byte the
    same. Edits: swapped, reordered, relabelled, padded countermodels,
    1 900 in all, every disagreement unknown at head.
  - All fixed in the final version; every witness file of both members
    but the honest and the linear ones now exits 3.
- The reviewer, on the second version (goal, mode and structure
  closed): honest outcomes again on the final shape, 4 758 single checks
  and 2 600 batch checks against the base, 0 differences; the test fails
  without the fix. Two findings, the first fixed: the arm's `if let`
  guard does not compile on the workspace's 1.92 (`E0658`, only the
  `msrv` check would catch it; a nested `match` now), and a translation
  that does not decide the outcome's logic (cbn's image claimed
  classical) was confirmed, now unknown.

### Follow-up

- **An image of one logic claimed in another that its translation also
  decides** (the reviewer's `/tmp/claude-1000/review-f40/min-as-intu.json`:
  `false |- a` decided in minimal logic by cbn, relabelled intuitionistic,
  confirmed; in the base too). The image alone does not say which of the
  two logics it was made for, and the outcome holds no ordinary sequent
  to translate again; an honest intuitionistic or minimal outcome has no
  countermodel, so requiring one would make them unknown. A full tie
  needs the ordinary sequent in the outcome: a change of the wire form,
  for part 2.
- **The valid side has the same shape**: `check_derivation` checks the
  derivation and then the image's proof in its own mode, and nothing ties
  the two sequents (each confirmed piece true of its own sequent).

## Session fixup-41: check confirms evidence only in the outcome's own logic and of one sequent

Opus 5.5 at `high`, in `../deduxit-wt-step-87c1-64a1a5` on `kmnukzoz`
(fixup-40), cores 7 to 9, in the conversation of 87c1 to fixup-40. Panel
(argument and counterexamples on Opus at `high`), fresh-reviewer on Opus
at `high`. Nothing pushed.

### The tie found in today's wire form

The brief asked first for a tie within today's wire form. There is one,
for the image's logic:
- cbn, cbv and 01 decide both intuitionistic and minimal logic, and
  their two translations differ in `⊥` alone (`translate.rs`,
  `minimal_false`; `¬` and an empty right side use `extra.falsity`).
  Minimal logic writes `⊥` as the atom `false`, which
  `name::check_ordinary` forbids as an ordinary atom, so an image holding
  it is minimal logic's.
- Intuitionistic logic writes `⊥` as `0`. In the one-sided sequent a `0`
  may also be a hypothesis's `⊤` (`true ∧ a` on the left is `0 ⊕ a⊥`),
  so the term list does not tell; the two-sided intuitionistic reading
  does (`reads_zero`).
- An image with neither is of a sequent without `⊥`: the two
  translations write it alike, and the two logics decide it alike (a
  cut-free LJ proof of a `⊥`-free sequent has no `⊥`, so it is an LM
  proof).
- What follows anyway is kept: a minimal image's proof shows the claim
  intuitionistically (minimal valid is intuitionistic valid), and an
  intuitionistic image's refutation shows it minimally.

So no honest outcome had to become unknown: over the session's 3 368
checks of honest outcomes (every logic, method and translation, 87
sequents, first-order and `=` among them) and the counterexamples
member's 4 428 (single calls, first-order, batches), none checks
differently from the base. The ordinary sequent in the outcome (part 2)
would make the tie direct, without reading it off `⊥`, but restores
nothing here.

### What landed

- `qorolslp` "Tie an outcome's image to its logic and its derivation in
  check": `check_ordinary` confirms evidence only where it shows the
  claim in the outcome's own logic and of one sequent:
  - `image_untied` (proof and refutation alike): the translation decides
    the logic, the evidence is of the whole image in the translation's
    mode, and an intuitionistic claim over an image holding the atom
    `false` is untied;
  - a minimal "valid" proved by the image alone must read no `0`;
  - a derivation must be of a logic that proves the outcome's
    (`grade::proves_in`, now shared), with or without an image; beside an
    image proof, the proof must be of the derivation's sequent through
    the translation (`derivation_translates_to`, compared by
    `same_shape`: a walk of both linear sequents' JSON forms from the
    roots, each pair of indices once, binder names left out, since the
    translation reads the derivation's eigenvariables as constants and
    the printer then renames binders, `∀a_1`, which made the text
    comparison fail on honest first-order outcomes);
  - a truth table's valid outcome confirms classical logic alone.
  Otherwise unknown (exit 3) with the reason. The test
  `an_outcome_s_pieces_are_of_its_logic_and_sequent` (the brief's
  `false |- a` relabelled intuitionistic, an intuitionistic image's
  proof claimed minimal, a derivation beside another sequent's image, a
  table relabelled intuitionistic, an LJT derivation relabelled minimal;
  exit 0 before, 3 now). The changelog (Fixed), docs/src/check.md,
  docs/src/ordinary-logic.md, skills/deduxit/reference.md, `cli.md`.

### Checks

- `gate` and the `msrv` check passed on the final tree.
- The session's comparison with the base (`honest41.py`): 3 368 checks,
  text and JSON, 0 differences, on the first version (after two
  regressions it found were fixed: the text comparison of a derivation
  and its image, and a term-list `0` that was a dual `⊤`) and again on
  the final one.
- The panel, on the first version:
  - **Argument:** the `⊥` argument holds for cbn, cbv and 01 (12
    sequents valid intuitionistically and not minimally, each under the
    three, all unknown when relabelled), `same_shape` is α-equivalence of
    the roots and complete on honest outcomes (18 sequents, 7 pairs of
    logic and translation). Two older paths left untied, both fixed: a
    truth table relabelled intuitionistic or minimal, and a derivation of
    another logic without an image (LJT's `false |- a` relabelled
    minimal, the brief's own witness by another path). Three doc
    sentences overstated (rewritten); `same_shape` walked the DAG as a
    tree (memoised).
  - **Counterexamples:** its own reference (truth tables, G4ip, G4ip with
    `⊥` an atom). 27 254 edited outcomes: every one that confirmed a false
    claim was a derivation of another logic without an image (fixed).
    Honest outcomes: 4 428 against the base, 0 differences.
- The reviewer, on the final version: no correctness defect. It forged
  15 minimal claims over intuitionistic images with the derivation
  removed, also without `antecedents` (all unknown), found `same_shape`
  sound against the wire form, compared 1 525 honest outcomes with the
  base (0 differences) and ran each case of the test on both builds
  (exit 0 on the base, 3 on the head; the honest `a |- a` 0 on both).
  One false doc comment, fixed after the gate: `image_untied` said it
  reads `⊥` both ways, where a minimal claim over an intuitionistic image
  is left to `reads_zero`; and `check.md`'s sentence on images now says
  "that holds `⊥`".

### Follow-up

None open from this fixup.

## Session fixup-42: an atom's name held once (F-4a-06)

Run on 2026-11-28 by the 87d3a session (Opus 5.5, `high`), in
`../deduxit-wt-step-84-dc9a99`, from `start-fixup-42.md`, on `tsyuyokn`
(87d3a), cores 4 to 6, the connection pin on 2 and 3 by the planning
session's leave.

### What landed

- **`sprswtul`**: `arena::Arena` (the arena of `ordinary::Formulas` and
  `modal::Formulas`; 87e2 moved it out of `ordinary/`) held every atom
  name twice, in `atoms` and as the key of `names`. Now `names` maps a
  name's hash (foldhash, the crate's fixed seed) to its atom, `Atoms::One`,
  or where names collide to all of them in the order added,
  `Atoms::Many`; `index_of` compares the names, the latest first, so
  `rekey`'s "a key given twice names the later index" holds. `atom`,
  `keyed` and `keyed_index` answer as before, and `atom` still normalizes,
  checks and calls `new` before anything is added. No new dependency
  (departs from the verdict's form: hashbrown's `HashTable` would be one,
  and hashbrown is only in the `pdf` feature's tree, through krilla, so it
  would add itself to the default build and the web module; the table
  keyed by hash needs nothing). A first form with a `next` vector beside
  the map grew `Arena` by 24 bytes, which took
  `lambda::Inhabitation::Empty` (through `ordinary::Countermodel`) past
  Clippy's `large_enum_variant`; boxing that field would change the API,
  so the collision list lives in the map's value and the arena keeps its
  size. Two tests: a collision planted under a name's hash (no two real
  names collide in 64 bits) and `rekey` with a key given twice.
- **`wnwszkwt`**: the ceilings that fell by one percent or more, the
  misses recorded again.
- **`zsvuqtox`**: the connection pin, `bench/targets/connection-fx42.csv`.
- A changelog line under Changed.

### Measured

The ratchet, every journey, before (`tsyuyokn`) and after:

| journey | instructions | heap blocks |
|---|--:|--:|
| `read-tptp` | 32 680 138 → 31 798 627 (−2.70 %) | 12 074 → 8 073 (−33 %) |
| `workspace-run` | 3 142 603 → 3 096 349 (−1.47 %) | 4 390 → 4 254 |
| `ordinary-models` | −1.70 % | 1 416 → 1 386 |
| `ordinary-kripke` | −1.32 % | 863 → 846 |
| `lambda-inhabit` | −1.02 % | 1 288 → 1 283 |
| `ordinary-resolution-first-order` | −0.62 % | 16 772 → 16 619 |
| `ordinary-sat-intuitionistic` | +0.72 % | 124 076 → 124 056 |
| `ordinary-connection-intuitionistic` | +0.28 % | 16 315 → 16 290 |

Every ordinary and modal journey makes fewer blocks; the two rises are
under the tolerance and not in the arena's code (layout).

### The net

- **The connection pin** (cores 2 and 3): 1 312 problems decided alike,
  0 differ in any counter or verdict against `connection-87a.csv`.
- **The gate**: passed (clippy, the tests, both `cargo hack` runs, the
  ratchet within every ceiling), before the reviewer's comment fixes,
  which change no code.
- **The reviewer** (`fresh-reviewer`, Opus, high): the code holds (the
  normalization, the checks and `new` before an atom is added, the
  lookups, `rekey`'s later index, the collision path, the tests can
  fail, no other reader of the map, no pinned `Debug` form). Findings,
  all comments or rules the change made stale: `predicate_atom`'s comment
  and `core-ordinary.md`'s line on it (fixed); the connection read-back's
  `KEY_BYTES` and the first-order resolution read-back's "held twice"
  (the charge kept, now said to be a margin on the side of refusing
  early, since changing it would move where a bound refuses; fixed);
  `ordinary/derivation.rs`'s `ArenaSize::ATOM` ("held twice (its name
  and the key that finds it)", `2 * name.len()`), left: the file is the
  ordinary checker's, 87d3b's to touch.

### Follow-up

- `ArenaSize::ATOM`'s doc in `ordinary/derivation.rs` says an atom's key
  is held twice; the arena now holds it once. The charge over-counts on
  the safe side; its doc wants the same wording as the read-backs'
  (a margin), in 87d3b or after it.

## Session fixup-44: the flake checks' runs of the command within 60 s

Run on 2026-11-28 by the 87d3a session (Opus 5.5, `high`), in
`../deduxit-wt-step-84-dc9a99`, from `start-fixup-44.md`, on `tzxvowun`
(fixup-42), cores 4 to 6.

### What landed

- **`ysytnkur`**: every `deduxit` run in the checks that make files has
  a time limit of 60 s where the command's default of 2 s left a decided
  verdict to a runner's speed (CI's `rocq-deduxit` failed once on 2026-11-28,
  an intuitionistic sequent by the cbn translation stopped at 2 s).
  `rocq-deduxit`, `rocq`, `export` and `check-certificate` (its test,
  not the NanoYalla build) define `deduxit() { command deduxit "$@"
  --timeout 60s; }` after `export HOME`, so every run there and any run
  added later takes it; every call in them is `prove`, `check` or
  `interact`, which all take the flag, and none passed it already.
  `_schema/documents.sh` raises its `t` array from 20 s to 60 s and
  gives it to the runs that lacked it: the `interact` sessions (which
  close goals by a search) and the `term` runs (the reviewer's finding);
  `seq json` takes no time limit and stays as it is. No expected status
  changes: every unknown expected is held by a deterministic bound
  (`--work-limit`, `--copies`, `--node-limit`, the steps), never the
  clock. `dataset` already runs with `--timeout none` and a work limit;
  `bench` runs the harness and makes no file. `flake.md` says the rule.

### The net

- `nix build` under the machine lock of `rocq-deduxit` (112 certificates
  closed under the global context), `rocq`, `export`, `check-certificate`
  and `wire-schema` (130 documents, 0 failures; built again after the
  reviewer's fix): all pass.
- **The reviewer** (`fresh-reviewer`, Opus, high, a light review): every
  call takes `--timeout`, none had it, each function precedes its first
  use, the flag after positionals and in pipelines reads as before, exit
  statuses 1 still pass. One finding: `documents.sh`'s eight `term` runs
  had no limit (nor the old 20 s), which `flake.md`'s new bullet said
  they had: given the array.


## Session fixup-43: not-valid certificates over Prop in time linear in their size

Opus 5.5 at `high`, in `../deduxit-wt-fixup-30-3e23c4` on `vokownmk`,
cores 13 to 15. fixup-37's follow-up. Panel (argument and
counterexamples on Opus at `high`, integers on Sonnet at `high`),
fresh-reviewer on Opus at `high`. Nothing pushed.

### What landed

- `lzolntqs` "Let check-certificate accept a lemma's module of
  definitions": the app took no module at all, on purpose; it now takes
  one top-level module named after a lemma of the file with `'` at its
  end, opened as `Module NAME` at the start of a line, whose entries are
  definitions only and which the file names once (its `End`). Refused: a nested module, a module of another name, a
  module type or functor, an `Axiom`, `Parameter` or lemma inside it, and
  a second reference to it (an `Import`, an `Include` or a rename, the
  argument member's forgery: `Import` let a definition shadow a library
  name the statement uses), and `Module Import` or `Module Export`,
  which import it as it closes with nothing in the `.glob` file (the
  reviewer's forgery). A definition left `Admitted` inside it, and a
  `Declare Module` or `Include` of a library, are caught by the lemma's
  `Print Assumptions`. The check `check-certificate` accepts a not-valid
  certificate over `Prop` and refuses a witness of each of those eleven.
  `flake.md` records what the app accepts and why it is safe.
- `zuwprlvx` "Prove a not-valid certificate over Prop by named
  definitions, in time linear in its size": `falsified` keeps its
  statement and its `intro H. specialize (H True False …).` word for word;
  in place of fixup-37's tactic script (`evaluated`) a module `{lemma}'`
  before the lemma names each subformula the sequent reaches once, in
  the arena's order, numbered from the arena's end so that the numbers
  fall as the definitions come (Rocq took 187 s over 54 000 names
  numbered upwards, 35 s over the same numbered downwards, the
  counterexamples member's witness): `Definition p'N : Prop := …` (a connective over its
  operands' names) and `Definition t'N : p'N := …` where it is true or
  `Definition f'N : ~ p'N := …` where it is false, built from the
  operands' names with every implicit argument given (`@conj`,
  `@or_introl`, `@or_ind`, `@proj1`, `@False_ind`); a right side of
  several formulas is named from its last disjunction out (`r'J`,
  `g'J`); the proof is `exact` of `H` applied to the hypotheses' proofs
  under the right side's refutation, by the module's names (`refuted`).
  Every type Rocq checks is a name or a connective over names, and only
  the application of `H` compares the statement's text, once.
  The estimate counts the module and the proof term exactly: `refuted`
  writes into any `fmt::Write`, and `falsified` runs it first into a
  writer that only counts (`Counted`, linear in the arena) and adds that
  to the statement's estimate (`falsified_bytes`), before anything is
  written. A first version charged 400 bytes per formula (`STEP`), which
  the counterexamples member measured at three times the text: it refused,
  under the 64 MiB default, a certificate of 23.8 MB on a balanced input
  of 170 000 leaves that the tactic script wrote in 5 MB. The test holds
  the estimate between the text and twice it, on a sequent of every
  connective proved and refuted beside a hypothesis of 10⁵ negations
  (names of six digits; the integers member asked for six digits, the
  old test passing with a charge of 150), and on `¬a ⊢` and the empty
  sequent, where the frame has the least room.
  The manual's example and paragraph (`ordinary-logic.md`), the
  changelog (fixup-37's entry, unreleased, rewritten for the module),
  `rocq::Options::form`'s doc, `core-export.md`.
- `wwrpzmmt` "Rebless the certificates over Prop: named definitions": the
  snapshots `not_valid_lk.v`, `not_valid_lj.v`, `not_valid_kripke_lk.v`
  and the lock's `format-rocq-not-valid.txt` (the bless dropped the two
  `ordinary_negation_*.v`'s trailing blank line again; restored).

### The design, and what did not work

- One `exact` of nested `let`s per name: linear to 1 000 formulas, but at
  3 000 (6 000 nested `let`s) Rocq's parser ran out of its stack.
- A `pose` per name, flat: 1.16 s at 1 000, 7.33 s at 3 000, quadratic
  (each tactic pays for the context it grew).
- The `let`s in `refine` blocks of 250 lines: linear (1.45 s at 3 000),
  until the panel's argument member found that the proof term still
  nests every `let` and `Qed` runs out of its stack at some 22 000 lines
  (44 000 `let`s)
  (its witness: a balanced disjunction of 8 192 conjunctions over three
  atoms, a 3.9 MB certificate, inside the 64 MiB default; compiles with
  `ulimit -s 65536`).
- Definitions of a module: no term nests, and the same witness compiles
  in 18.6 s. Global definitions take about 1.4 times the `let`s' time.

### Compile time, before and after

`rocq compile` of the certificate `prove --logic classical --format rocq
--standalone` writes, under the machine lock on cores 13 to 15, the base
`vokownmk` and the head built in release (`scratchpad/f43/measure.py`,
the head's rows `after4` of `runs.csv`, with the exact count and the
numbering from the end):

| shape | before, 3 000 | after, 3 000 | after, 1 000 | after, 250 |
|---|---|---|---|---|
| `a1 -> … -> an -> b ⊢ b` | 0.68 s | 2.17 s | 0.73 s | 0.28 s |
| `((a1 -> a2) -> …) -> an ⊢ b` | 125.55 s | 2.29 s | 0.82 s | 0.29 s |
| `a1 ∧ … ∧ an ⊢ b` | 7.14 s | 1.99 s | 0.76 s | 0.28 s |
| `a1 ∨ … ∨ an ⊢ b` | 0.40 s | 2.46 s | 0.90 s | 0.31 s |
| `⊢ a1 ∧ … ∧ an` | 27.34 s | 2.42 s | 0.89 s | 0.32 s |
| `⊢ a1 ∨ … ∨ an` | 10.50 s | 2.43 s | 0.89 s | 0.33 s |
| `⊢ a1, …, an` | 11.08 s | 2.66 s | 0.96 s | 0.33 s |

The base at 1 000: 0.20, 5.35, 0.97, 0.15, 2.81, 1.36 and 1.37 s.
fixup-33's three slow records (1112, 1600, 1860): 0.07 s before, 0.09 to
0.10 s after. Before the exact count and the numbering from the end the
head took 1.79 to 2.19 s at 3 000 (`after3`): a tenth more here, at
names of four digits; not run again to tell the machine's noise from a
cost. The text is three to eleven times longer (637 KB against
105 KB for the first shape at 3 000, 752 KB against 67 KB for the
disjunction on the left), about 210 bytes per formula, linear. Two shapes
the tactic script took fast (a right-nested chain and a disjunction on
the left, where each step happened to work on a small hypothesis) are
slower, and grow linearly.

### Checks

- The panel, on the version with `let`s in blocks and the 400-byte
  charge:
  - Argument (Opus at `high`): the invariant holds line by line, but the
    proof is one term whose `let`s nest, and `Qed` overflows its stack at
    some 22 000 lines (the witness above); that turned the design to
    definitions. Asked by the planning session to review check-certificate's
    new trust boundary, it found that an `Import` of the module after its
    `End` let a definition `True : Prop := False` prove `~ (True)`: the
    rule that the file names its module once, and the witness.
  - Counterexamples (Opus at `high`): some 6 000 generated sequents over
    every connective, both sides, several lemma names and kernels, each
    certificate compiled and its statement compared with the base's: all
    compile, all statements equal. It measured the charge at three times
    the text (fixed by the exact count), and the numbering upwards at
    five times the time of downwards (fixed). A chain of some 9 000 atoms
    in the statement overflows Rocq's parser, in the base as well
    (follow-up).
  - Integers (Sonnet at `high`): no refutation on the 400-byte charge;
    a wrong comment, and a test that passed with a charge of 150, which
    the six-digit names answered. The exact count replaced that charge
    after its review; the fresh reviewer then checked the count.
- fresh-reviewer (Opus at `high`), on the chain with the exact count:
  1. `check-certificate` failed: its admitted witness looked for
     `t'1 := I`, which the numbering from the end had made `t'2` (the
     witness now matches any number).
  2. `Module Import certificate'.` (and `Module Export`) imported the
     module with no second reference in the `.glob` file, so the panel's
     forgery passed again: the module must now open as `Module NAME` at
     the start of a line, read at the `.glob`'s byte offset, with two
     witnesses.
  3. `falsified_bytes` fell one byte short on `¬a ⊢` and `(a ↔ b) ⊢`
     with false atoms: the frame is 103 bytes, not 100 (`FRAME`, 128, and
     both sequents in the test).
  4. `formulas.len() - 1` underflowed on an empty arena under overflow
     checks (`saturating_sub`; the empty sequent in the test).
  5. The changelog kept fixup-37's entry describing a tactic per
     subformula beside this one; merged into one entry.
  6. `rocq::Options::form`'s doc did not mention the module; and the
     test's comment and the `let` counts were made consistent.
  It reproduced every certificate it wrote (144 hypotheses of every
  connective, lemmas `foo'` and `x'y'`, three lemmas in one file): all
  compile and the app accepts each.
- `nix build` of the checks `rocq`, `check-certificate` and `export`
  under the machine lock: passed, each witness refused for its own
  reason (the admitted definition by `Print Assumptions`, the opened and
  exported module by the new rule, the import by the count). The
  reviewer's two forgeries are refused and its three genuine
  certificates accepted.
- The gate on cores 13 to 15: passed (`gate: passed`).

### Follow-up

- A statement of some 9 000 atoms in one chain overflows Rocq's parser,
  in the base too: the statement is written word for word, so a fix
  names its parts, which changes the statement.
- On a balanced input of 170 000 leaves the head's certificate is 23.8 MB
  and takes 85 s, the base's 5 MB 36 s: the shared tactic script won
  where the formula is shallow and wide.
- check-certificate's hint "write it with deduxit's --standalone" shows
  for any refused file without import lines, also for a standalone
  certificate over `Prop` that needs none (the base's behaviour).

## Session fixup-45: the page's input, its default suite and its type

Run on 2026-12-01 by the fixup-45 session (Opus 5.5, `high`), from
`plan/notes/briefs-87/fixup-45.md`, in the client's workspace
`../deduxit.github.io-fixup-45` made from `rsmzxsry` (the client's `main`),
cores 12 to 15. No file of deduxit changed but this report; nothing pushed.

### What landed in the client (head `mnstoymu`)

- **`unlsppxp` Open a first visit on ordinary logic.** `FIRST` in
  `suites.ts` is classical LK, the calculus the new tab view's "Ordinary
  logic" picks; a visit starts in it when nothing names a suite (the first
  visit, a new tab before any choice, the visit after "Close every
  sequent"), and the toggles fall back to it. A link keeps its suite and a
  link without `u=` stays linear, so every link decodes as before; a
  restored visit keeps its proofs' calculi; each suite's own start (deduxit's
  defaults, `suites.test.ts`) is unchanged. **Tests changed with the
  default**, each keeping its meaning: the shared `start` and a new
  `gotoLinear` choose "Linear logic" on a fresh page (every caller typed a
  linear sequent there), and the specs that opened a fresh page and typed or
  opened a linear sequent use them (`frame`, `invertible`, `offline`,
  `ordinary`'s proof made in a linear tab, `phone`'s ILL drag, `prover`'s
  parse error, hint and guide line, `states`' `proving` and `windowSizes`).
  No assertion was removed.
- **`pxztuosm` Start the new tab view below the toggles.** Ordinary logic's
  two rows of toggles covered the first logic's card on a phone (linear
  logic's one row did too, before); `TogglesPlace` measures its height onto
  the stage's area (`--size-toggles`).
- **`srztotxp` Set typed ASCII in a mono face and symbols in the math
  font.** `--font-formula`: `Formula Mono` (Atkinson Hyperlegible Mono 400,
  latin, 10 KB woff2, npm `@fontsource/atkinson-hyperlegible-mono` 5.3.0 of
  2026-07-19 through the lock's tool, OFL served beside it) limited by
  `unicode-range` to ASCII and Latin-1's letters, then the math font
  Settings chooses. The bottom box, the cut formula, the witness, natural
  deduction's and a calculus of one's own's values, the box's problem and the
  "Try …" buttons' examples take it; drawings and rendered formulas stay the
  math font. `size-adjust: 96%` levels the mono face's x-height (0.50 em)
  with Euler Math's (0.47 em, measured on a canvas).
- **`sswwlpnw` Turn ASCII forms into symbols as typed, with a palette of
  each suite's.** `src/lib/symbols.ts` (the forms of each calculus and
  `replacement`), `src/islands/Symbols.tsx` (`symbolField`, `SymbolBar`,
  `SymbolsDisclosure`), the box's disclosure and card, the cut formula's
  and natural deduction's palettes, `symbols.test.ts`, `symbols.spec.ts`.
- **`wvxxxwlw` Walk the symbols and a goal's proofs made apart on their
  own.** The axe walk "a proof and its popovers" took 19 s alone and passed
  30 s beside three other walks on four cores (the rules' limit is 20 s
  alone): the symbols' states and the proofs made apart are walks of their
  own, in the target-size runs too.

- **`ymlystyz` Set a palette button's symbol in the math font** (the
  planning session's review): an ASCII connective (linear logic's 0, 1, &,
  !, ?, ~) is math, and the mono face's slashed zero read as ∅; the ASCII
  line under it and the field keep their faces (`symbols.spec.ts` reads both
  computed fonts).
- **`mnstoymu` Name the four suites in the text shown before the page
  loads** (the planning session's review): "deduxit works with ordinary
  logic, linear logic, modal logic and lambda-terms in your browser." The
  page's hidden `h1` and its meta description still name linear and ordinary
  logic alone; neither was asked here.

After these two: `tests` 944 pass, `lint` clean (the one hint), and
`symbols.spec.ts` with `accessibility.spec.ts` 104 of 104 at four workers.
One earlier run of the two timed out the walk "a proof and its popovers" at
30 s with the machine at load 15; alone it takes 15.7 to 17.0 s, inside the
rules' 20 s.

### Decisions and their reasons

- **Where the default applies**: as above. Links older than the suites
  were linear, so a link naming no suite stays linear.
- **The input's type: two faces in one plain `<input>`.** A composite font
  family is the lightest technique that keeps native editing: the mono face
  covers only ASCII (`unicode-range`), so the browser sets every other
  character in the next family of the stack, the math font, character by
  character. No highlighting layer under a transparent field (its caret
  drifts once the two faces' advances differ) and no `contenteditable` (IME,
  mobile keyboards, undo and paste all need re-doing there); a plain input
  keeps them, and copy and paste give plain text. Why a web font: Linux's and
  Windows' system monospace faces carry ∀, ⊗ and → themselves, so the
  symbols would never reach Euler, and `local()` faces are not reliable. Why
  Atkinson Hyperlegible Mono: it is made to tell l, I, 1, O and 0 apart, and
  atoms are mostly single letters. Every ASCII character is mono, linear
  logic's `! ? & ~ ^` too (typed, they stay as typed; the reviewer's finding,
  since `~` in ordinary logic is ASCII on its way to ¬). **This amends D25**
  ("Euler Math … nowhere else"): the math font is for what is already math.
  Recorded in the client's `web.md` ("A formula as typed is two faces") and
  `design/redesign.md`'s type table; deduxit's `plan/web/design.md` D25 is
  not changed here, which the planning session may want to add.
- **The replacements follow Lean's rule** (vscode-lean4's abbreviations): a
  form complete at the caret that no longer form extends is replaced at once
  (`->`, `/\`, `-o`, `[]`, `\alpha`); one a longer form may still become
  waits for the next key (`|` before `|-`, `<` before `<>` or `<->`); a
  keyword (`forall`, `exists`, `true`, `false`, `top`, `bot`, `par`) waits
  for the character after it and must be a whole word, so `topic`, `bottom`
  and `falsehood` stay atoms; `forall ` takes its space in, giving `∀x` as
  deduxit prints it. Backspace right after a replacement (`beforeinput`
  `deleteContentBackward`) writes the typed text back and sets a floor, so
  the next key commits it, as the author asked; Ctrl+Z also undoes a
  replacement, since every write goes through
  `document.execCommand("insertText")`, the one call that keeps the browser's
  undo history (MDN: deprecated with no successor; `setRangeText` is the
  fallback). A paste and a drop are never rewritten, and an IME's
  composition is left alone until it ends; then its text is read as typed,
  which phones need (their keyboards compose the letters of `\alpha`).
  MathLive's bare `alpha` would clobber an atom named `alpha`; Lean, Agda and
  Word's Math AutoCorrect all put a backslash before a letter's name.
- **Greek and Hebrew letters**: all 24 Greek letters in both cases and
  `\aleph` `\beth` `\gimel` `\daleth`, by `\name` (no name is a prefix of
  another, so each is replaced as soon as complete). An atom named `beta` or
  `pi` is typed without the backslash. In lambda-terms `\` is also λ, so
  there a letter's name waits as a keyword does: `\pi.` and `\pi:` bind a
  variable `pi`, `\pi` before any other character is π.
- **The forms are one table in the client** (`formsOf`): deduxit's
  `about`/`describe` do not describe the syntax. Lambda-terms' forms follow
  the calculus (simple types: → ∧ ∨ ¬ ↔; linear and affine: ⊸ ⊗ & ⊕ !;
  System F adds ∀, and `/\` is Λ where a term starts and ∧ after an operand;
  untyped: λ and ⊢). `symbols.test.ts` reads a sample of every form through
  deduxit's reader of its suite as typed, as pressed in the palette and as
  ASCII, and requires one statement, in ten calculi.
- **The palette** (WAI-ARIA APG's disclosure and toolbar): the box's
  disclosure button (a keyboard sign, `aria-expanded`) between the field and
  Enter, collapsed on every load; open, a card between the notes and the box
  (after Enter in the focus order, set above the box), with two sentences
  written to `.claude/rules/writing.md` and the feedback and cognitive-load
  skills' advice (one worked example from the suite, one for letters):
  "Type -> and it becomes →, or press a symbol; Backspace right after undoes
  the change. A Greek letter is its name after a backslash: \alpha gives α."
  Then a toolbar (one Tab stop, arrows, Home, End) of 44-pixel buttons, the
  symbol over its ASCII form, named `symbol ascii, name` so that the visible
  text starts the accessible name (WCAG 2.5.3). A press inserts at the caret
  over the selection; the pointer leaves the focus in the field, the keyboard
  gives it back. Open over the stage, the card shortens it (`--size-symbols`)
  and the drawing keeps its middle, as a panel narrows the stage: over it,
  the card left a phone's formula buttons partly covered (axe's target-size
  rule caught it). The cut formula and natural deduction's values have a
  palette of their own after the field. Greek and Hebrew letters have no
  buttons, as the brief allows.

### What deduxit does not read, left out

- ¬ in linear logic (its negations are `~` and `^`).
- The Lambek calculus's `\` and `/` in typed text (`read_as` refuses them;
  the page reads such sequents from a session).
- `true` and `false` in lambda-terms (`false` is also a term there).
- λ as a variable in lambda-terms (the binder).
Every Greek letter in both cases and ℵ ℶ ℷ ℸ read as atoms in ordinary,
linear and modal logic and as variables in untyped lambda-terms
(`symbols.test.ts`). A calculus of one's own's values take the two faces but
no replacements: their syntax is the rule file's.

### The net

- `tests` (Vitest): 38 files, 944 tests pass, `symbols.test.ts` 202 of them.
- `lint` (Biome, `astro check`): no error; one hint, `execCommand`'s
  deprecation, on purpose.
- `e2e` (Playwright, four workers on cores 12 to 15): 392 passed (11.0 min
  on a machine at load 20), after the reviewer's fixes, at the head's tree.
  `symbols.spec.ts` covers: the first visit opens on ordinary logic and a
  link on its own suite; the faces read from Chromium
  (`CSS.getPlatformFontsForNode` on the field's shadow text: in each suite,
  every ASCII glyph in Atkinson Hyperlegible Mono and every symbol in Euler
  Math, the field still an `<input>` named "Sequent"); typing in every suite
  with Backspace and Ctrl+Z; paste and IME composition; the palette by
  keyboard and pointer in every suite; the card keeping clear of the drawing
  on a phone and the drawing coming back; the cut and natural deduction
  palettes; a binder named like a letter. axe and the target-size walks
  cover the open palettes.
- `nix flake check` of the client under the machine lock: passed on the
  four-commit chain before the review ("all checks passed!"; 452 linear and
  62 ordinary problems as deduxit decides them), and again at the head
  `wvxxxwlw` after the review's fixes ("all checks passed!", its sandboxed
  e2e 392 tests).
- **Screenshots** in the built-in browser against the dev server: a phone's
  width (375) light and dark, a desktop's light and dark. Seen: the first
  visit with "Ordinary logic" chosen and the placeholder in the mono face;
  `forall` + space becoming `∀`, `->` becoming → and Backspace giving `->`
  back, a palette press inserting at the caret; the card on a phone wrapping
  into two rows of 44-pixel buttons; the field after Enter in signs with the
  drawing in Euler Math, unchanged. The ordinary toggles covered the first
  logic's card on a phone, fixed (`pxztuosm`).
- **The reviewer** (`fresh-reviewer`, Opus, high) on the four-commit chain,
  six findings, all answered: (1) in lambda-terms `\pi. pi` became
  `π. pi`, which deduxit refuses: a letter's name there now waits, and
  `.` or `:` makes a binder (unit and key tests with its witnesses); (2) the
  palette test reached the toolbar by script and Tab could not reach it: the
  card now follows the box in the DOM, and the test tabs there; (3)
  natural deduction's forward values had neither face nor replacements:
  both now; (4) the rules said the witness replaces: corrected (it is a
  term, the face alone); (5) the brief's palette "beside each formula
  input": the cut formula and natural deduction's values have one now; (6)
  `~` was set as math while still ASCII in ordinary logic: every ASCII
  character is mono now.

### After the planning session's review (2026-12-01)

The planning session tried the page on a local server (Chromium in the
app's browser, desktop and a phone's width) and sent back two fixes, both
in the client's chain: `ymlystyz` sets a palette button's symbol in the
math font (an ASCII connective such as linear logic's `0` read as ∅ in
the mono face's slashed zero), and `mnstoymu` names the four suites in
the page's order in the text shown before the page loads. D25 is amended
in deduxit's `plan/web/design.md`.

## Session fixup-46: the page's input method and its palette, second round

Run on 2026-12-02 by the fixup-45 session (Opus 5.5, `high`), from
`plan/notes/briefs-87/fixup-46.md` and the author's later answer "Math
font throughout" (relayed by the planning session), in the client's
workspace `../deduxit.github.io-fixup-45` on the client's `main`
(`mnstoymu`), cores 12 to 15. No file of deduxit changed but this report;
nothing pushed.

### What landed in the client (head `zruozsoy`)

- **`xxrmxwyu` Type symbols by name, lay their palette over the page, and
  set typed formulas in the math font.**
  - *Spellings*: each symbol is one table entry (`Form`): its accessible
    name, deduxit's ASCII form where it has one, and `names`. A name is a
    whole word as Typst's math mode writes it (`par`, `alpha`, `Alpha`,
    `aleph`), or LaTeX's after a backslash (`\alpha`, `\to`, `\otimes`,
    `\vdash`, `\Box`).
  - *Names turn only as whole words*, at the character after them: no
    letter, digit, `_`, `'` or `\` may stand before the name, and
    `alphabet`, `topic`, `p_1` and `pi'` stay as typed.
  - *Backspace* right after a replacement writes what was typed less its
    last character (`-o` gives `-`, `alpha` and a space `alpha`, `forall`
    and a space `forall`). The floor fixup-45 set is gone, so the next
    trigger turns the text again, as if nothing had been replaced. Any
    other key (but a modifier or a phone's `Unidentified`), a press in the
    field or leaving it ends that state. Ctrl+Z still takes a replacement
    back as one step. A composition is read only once it ends, as before.
  - *The palette lies over the page*: `position: fixed`, placed by CSS
    anchor positioning with `position-try-fallbacks`. Where
    `CSS.supports("position-area")` is false, a script places it at every
    frame while open. The stage's shortening (`--size-symbols`) and the
    drawing's move with it are gone. The bar is the symbols alone (no
    sentence, no ASCII line), each named by what it is, its tip listing
    every spelling. `0`, `1`, `?` and `!` left every palette.
  - *Type*: the mono face, `formula.css`, `--font-formula`, the npm package
    `@fontsource/atkinson-hyperlegible-mono` and its two licence entries
    are gone. A formula as typed is Euler Math, ASCII and all.
- **`lxtwmzmz` Close the symbols on Escape from their button and the
  group's current field** (the reviewer's findings, below).
- **`zruozsoy` Put the cut formula's symbols button beside its field**
  (found by the full e2e run, below).

### Decisions and their reasons

- **The type: the author decided "Math font throughout"** (2026-12-02),
  reversing fixup-45's amendment of D25. Every formula field (the bottom
  box, the cut formula, the witness, natural deduction's values, the box's
  problem, the "Try" examples) is Euler Math, the face Settings chooses.
  The client's `web.md` and `design/redesign.md` say so; **deduxit's
  `plan/web/design.md` still has fixup-45's D25 amendment**, the planning
  session's to revert. Checked in the browser: half-typed ASCII (`p_1 → α
  - forall`, `a ⊸ "α" alpha`, `□p → "β -o`, `λx. α x "`) reads well in
  Euler at a phone's width and a desktop's, light and dark; Euler's `-`
  looks like a minus sign, which reads as the first half of `->` or `-o`.
- **Names added, and left out**:
  - deduxit's keywords where a suite has them: `par`, `top`, `bot`,
    `true`, `false`, `forall`, `exists`. Ordinary and modal logic's ⊤ and
    ⊥ also take `top` and `bot`, as Typst names them.
  - Typst's single words a reader expects: `and`, `or`, `not`, and
    `multimap` for ⊸ (also LaTeX's name).
  - `lambda` is λ, which in lambda-terms is the binder, and in System F
    `Lambda` is Λ.
  - Left out: `implies` and `iff` (Typst's are ⟹ and ⟺, which deduxit does
    not print, and they would teach a wrong Typst name); `box`, `square`
    and `diamond` (shape names, and `box` is no Typst name; `\Box` and
    `\Diamond` are there); `and`, `or`, `not`, `true` and `false` in linear
    logic (two units and two conjunctions each, so ambiguous). A suite
    takes only its own forms' names, so `par` stays a word in ordinary
    logic and `and` in linear logic.
- **LaTeX's names** after a backslash for every connective deduxit prints
  (`\neg \lnot \land \wedge \lor \vee \to \leftrightarrow \top \bot \forall
  \exists \vdash \otimes \parr \oplus \multimap \Box \Diamond \lambda
  \Lambda`), for people used to them. In lambda-terms a backslash and
  letters wait for the next character, since `\to.` binds a variable `to`.
  `\pi.` binds π, as `pi` is π everywhere now, and `\lambda.` binds
  `lambda`.
- **The palette's placement**: CSS anchor positioning is Baseline since
  January 2026 (Chromium 125, Safari 26, Firefox 147), so it is the
  lightest: the browser keeps the card on its anchor through scrolling and
  moves, with no script. The Popover API was not used: its top layer would
  cover the page's own tip (`.tip`), which shows each button's spellings,
  and the card is outside clipping anyway as `position: fixed`.
  - The fallback script looks at every frame while open, as Floating UI's
    `autoUpdate` does in its animation-frame mode, because an anchor may
    move without an event: the cut's dialog is placed after a resize.
  - The bottom box's card stands above the box, its end at the box's end.
    Another field's card goes under its button, or over it, or end-aligned,
    where the window leaves no room.
  - Escape on the card, in its field or on its button closes it, the focus
    back in the field.
  - A press outside closes it. The focus goes back to the field where it
    was in the card or the field and the press landed on nothing; a press
    on a control keeps the focus there. A press on the toggles is outside,
    so choosing a suite closes the card.
- **No hint line**: the first-visit test types the placeholder `a /\ b |- b
  /\ a` and sees `a ∧ b ⊢ b ∧ a`. Typing shows that the field converts, and
  the tips list the spellings.
- **The type's switch**: the brief asked for one place to switch faces.
  With the author's answer there is one face, and `.m-in` (which marks a
  formula as typed) is the math font, as `.m` is.

### Tests changed on purpose

- `symbols.spec.ts`:
  - The faces test now asserts every glyph is Euler Math, half-typed ASCII
    included (it asserted the mono face for ASCII).
  - The typing test asserts that Backspace gives `a -` (it gave `a ->`
    back) and that names turn (it asserted `beta` and `pi` stay).
  - The palette test now expects buttons named `not`, `and`… (they were
    `¬ ~, not`), no help sentence, linear logic's 11 buttons (were 15), the
    tips on focus and hover, and the palette opened again after a suite is
    chosen (choosing one is a press outside).
  - "On a phone the open symbols shorten the stage" is replaced by "the
    open palette lies over the page and moves nothing". It checks that the
    drawing, the box and the stage do not move, the card's place on the
    box, Escape from the card, the field and the button, and a press
    outside with the focus going back.
  - The lambda binder test expects `λπ. π` (it expected `λpi. pi`).
  - The cut and natural deduction tests find buttons by their new names;
    natural deduction's also checks Escape.
  - New: the first visit types the placeholder; "a field's palette follows
    its button" runs twice, once by CSS anchor positioning and once with
    `CSS.supports` saying no, through a window resize.
- `symbols.test.ts`:
  - "Without the backslash a name is an atom" is inverted (names turn now).
  - The floor test is replaced by what Backspace gives back.
  - The read-through now covers every spelling of every form (fourteen
    calculi, 390 cases) and each letter by both spellings.
  - New cases: names, LaTeX names, the whole-word rule, the per-suite rule,
    `\mu` beside `\multimap`, and `\/` in lambda-terms.
- No other test changed.

### The reviewer

`fresh-reviewer` (Opus, `high`) on `xxrmxwyu`, read-only while the cores
ran e2e. Four findings, all fixed in `lxtwmzmz`:
1. Escape did not close the palette while the focus was on its own button
   (the box's Symbols button takes the focus when pressed).
2. In natural deduction, Escape listened on the field focused when the card
   opened, not on the group's field as it is now.
3. In lambda-terms, `\/` followed directly by a letter stayed `\/`. Only a
   backslash and letters wait now, with a unit test of the witness
   `\x:a \/b. x`.
4. The rules said a press outside gives the focus to the field, which
   nothing did. It does now where the press lands on nothing, and the rules
   say exactly when.

### The full e2e run, and the cut's box

The first full run at `xxrmxwyu`: 393 of 394 passed. `cut.spec.ts`'s "a cut
is typed in the tab's syntax…" could not press a goal's formula because the
Cut dialog covered it. **The same test fails at the client's `main`** (3 of
4 runs): fixup-45 put the Symbols button on a row of its own, which made the
dialog taller. Where the stage's top leaves no room above the premises,
`placeOver` clamps the dialog over the goal. `zruozsoy` puts an icon-sized
button beside the field (the bottom box's sign and size), and the test
passed 40 of 40 runs at four workers. The fallback placement flips to the
button's end where the window ends first, as `flip-inline` does.

### The net

- `tests` (Vitest): 38 files, 1150 tests pass (`symbols.test.ts` 408).
- `lint`: no error, one hint (`execCommand`'s deprecation, on purpose).
- `nix flake check` of the client under the machine lock at `zruozsoy`:
  "all checks passed!". Its sandboxed e2e: 393 passed and 1 flaky. axe's
  walk "the frame at the window sizes where its regions met" found the
  "Zoom in" button partly obscured on its first try and passed on the
  retry. That walk never opens the palette, and it passed 16 of 16 runs on
  cores 12 to 15 afterwards. Also in the check: 1150 unit tests, 452
  linear and 62 ordinary problems as deduxit decides them.
- **Browser** (the built-in browser, dev server on cores 12 to 15):
  - A phone's width (375) light: the first visit typing `p_1 -> alpha -
    forall`, giving `p_1 → α - forall`. The ordinary palette over the new
    tab view above the box, nothing moved, and a symbol's tip ("implies:
    type -> or \to").
  - A phone's width dark: linear logic, `-o` then Backspace giving `-`,
    `"alpha"` giving `"α"`, `alpha` and a space then Backspace giving
    `alpha`. The palette of 11 symbols over the page.
  - A desktop's width (1280) light: modal logic, `[]p -> "beta -o` giving
    `□p → "β -o` (`-o` stays: modal logic reads no ⊸). The palette above
    the box, its end at the box's end.
  - A desktop's width dark: lambda-terms, `\x. alpha x "` giving `λx. α x
    "`. A started linear proof with the Cut dialog's palette under its
    button, over the drawing.

### Left for later

- **A quoted name**: today `"alpha"` becomes `"α"`, since the closing quote
  is a trigger. Once fixup-47 gives deduxit quoted names, the client's pin
  move (fixup-48) must make the field leave text inside quotes alone.
- deduxit's `plan/web/design.md` D25: revert fixup-45's amendment (the
  planning session's file).
- A palette button's own tip ("Symbols") lies over the card's first symbol
  while the pointer rests on the button. It goes as the pointer moves;
  left as it is.
- At a phone's width, the new tab view's "About" button sits partly behind
  the bottom box. Seen, not investigated, and not caused here.

## Session fixup-47: quoted names, and names with sub- and superscripts

Run on 2026-12-02 (02:09 to 03:10) by the fixup-47 session (Opus 5.5,
`high`), from `plan/notes/briefs-87/fixup-47.md`, in
`../deduxit-wt-step-87g1-e0ae26` on `lznrntss` (87g5 reviewed), cores 2
to 15. Nothing pushed.

### What landed

- **`rnoqossr` Read quoted names, and names with superscripts and
  subscripts.**
  - One rule of a name's characters, `name::continues_identifier`:
    `XID_Continue`, plus the digits and letters of Unicode's
    superscripts and subscripts (`¹²³`, U+2070 to U+209F without the
    signs and brackets). The letters (`ⁱ ⁿ ₐ…`, and `ᵢ` outside the
    block) were `XID_Continue` already; the digits were not, so `p₁`,
    `A²` were refused before. NFC keeps them, so `p₁` and `p1` are two
    names (the syntax chapter says so). `is_identifier`, which every JSON
    reader asks, takes them too.
  - The scan: `name::continuation_len` (behind `parse`), a 256-entry
    table a byte while the name is ASCII, the Unicode test only from the
    first byte that is not. The linear parser's `identifier`, the shared
    `arena::parse::Text::identifier`, the quoted reader, the `classical`
    scan of intuitionistic text and `ordinary::parse::words` all go
    through the one rule.
  - **A quoted name** `"name"` (`name::quoted`, behind `parse`): the
    identifier inside, wherever a name stands. In the linear parser an
    atom, a predicate, a function symbol, a term and a binder's variable
    (`name_at`, the cold `quoted_operand`); natively in ordinary and
    modal logic (not in TPTP: `Text::quoted`, `quoted_operand`, `name`);
    in lambda-terms a variable, a type atom and a type variable; in a
    witness typed in either session (`witness::unquoted`). A keyword is
    refused quoted too (linear `par top bot forall exists`, ordinary and
    modal `check_ordinary`'s, lambda's `names_variable` and the type
    atoms' `check`/`check_ordinary`), a `ParseError` spanning the quotes
    with the hint `QUOTED_KEYWORD`; `""`, `"a b"`, an unclosed quote and
    `"₁p"` at the character that cannot go on. Spans count the quotes.
    Printing writes no quotes.
  - LLTP reads its sequent through `linear::parse::unquoted`
    (`Parser::quotes` false): a file with `"` is refused as before, at the
    same place (a test pins it).
  - **Lambda-terms keep their subscript rule**: a subscript digit after
    a variable's name is the digit (`x₁` is `x1`, which the printer
    writes `x₁`), so `word` stops at one, and `names_variable` refuses a
    name holding one (a JSON `x₁` would print as `x1`). In System F a
    type's name reads its subscripts as digits too (renamed type
    variables print `X₁`), so a quoted or JSON type name with a
    subscript digit is refused there (`read.rs`'s `indexed_name`); in
    the other calculi a type atom is read whole, subscripts included
    (`p₁`), as atoms print by their letters.
  - Tests: `name`'s (which characters, the quoted reader's faults and
    spans), `core/tests/parse.rs`'s `quoted_and_scripted_names`, the
    ordinary and modal readers' `reads_quoted_and_scripted_names` (TPTP
    refuses `"`), lambda's `quoted_and_scripted_names` (every term read
    back from its typed text) and
    `a_document_s_indexed_type_name_reads_only_where_it_prints_back`, the
    witness's `a_quoted_token_names_what_it_quotes`, LLTP's place. The
    depth and error-position tests are unchanged and pass.
  - Docs: the manual's syntax chapter ("Atoms", with an example that
    runs: `seq print '"alpha", p₁ |- p₁ * A²'`), a line in the ordinary
    chapter, the guide's reference (the summary is at its 8 000-byte
    budget: a clause there put it at 8 040, so the reference alone says
    it), the rustdoc of the three `Sequent` types and `Term::parse`, the
    changelog's `[Unreleased]` "Added", and the rules files
    (`core-sequents.md`, `core-ordinary.md`, `core-lambda.md`,
    `core-inputs.md`).
- **`skoployy` Show the Kripke model's table by the model search alone**
  (the brief's "Also"): the example `prove --logic intuitionistic
  --format latex --timeout 10s '~(forall x. p(x)) |- exists x. ~p(x)'`
  is now `prove --logic intuitionistic --method models --format latex
  '…'`, the same output in 9 ms in a debug build (the default tries the
  provers within their budgets first, about 14 s on the slower cores).
  An example that shows the same in less time, not a longer limit.
- **`koksruxm` Lower the readers' ceilings**: `read-text` 12 591 991 to
  12 287 128 (−2.42 %), `read-lltp` −1.12 %, `read-tptp` −1.38 %.
- **`utwurmkz` Record fixup-47's target sets.**

### The net

- `gate` passed at the head's code (clippy, the tests, both `cargo hack`
  runs, the ratchet). `cargo hack check --feature-powerset --depth 2
  --tests -p deduxit` clean. `nix build` of `checks.manual` and
  `checks.manual-links` under the machine lock: built.
- **The ratchet**, the reading journeys against their ceilings: the
  first version (`find` over a rule with an ASCII path of compares) put
  `read-text` at +4.05 %, past the tolerance; `find` over
  `unicode-ident`'s table then the script test +1.19 %; a byte loop of
  compares +2.35 %; the table, kept: `read-text` −2.42 %, `read-lltp`
  −1.12 %, `read-tptp` −1.38 %, `read-json` +0.13 %, `read-spec`
  +0.31 %. The `'"'` arm of the linear `operand` stands after the
  identifier's guard. Every other journey as it was (`lambda-check`
  +0.69 %, as at the base).
- Target sets: `summary --against bench/targets/86.csv
  bench/targets/fixup47.csv --counters`: no verdict differs, 0 of the
  145 decided rows differ in their counters; `net-86.csv` against
  `net-fixup47.csv`: none differs, 0 of 64.
- `breaks 0.8.0`: 229 checks, 16 failures, the ones 87g5's report
  lists (87g1 to 87g5's); this chain adds or removes no public item
  (doc comments only).
- `cargo test --workspace` passed before the gate as well (README's,
  the manual's and the guide's examples among them).

### The reviewer

`fresh-reviewer` (Opus, `high`) once, on `rnoqossr` and `skoployy`
before the last two fixes. One finding, medium, reproduced: a lambda
type atom with a subscript digit (now a name: `term inhabit 'p₁ -> p₁'`,
a quoted `"a₁"`, a JSON atom `a₁`) printed as text the type reader
refused, and in System F read back as `a1`. Fixed in `rnoqossr` as
above (atoms read whole outside System F, such names refused in it),
with both tests. It checked the rest and found nothing: the linear
parser's spans, LLTP, TPTP, the shared reader, the witness reader, the
rule files' lexer (already takes such characters), lambda variables, the
docs' examples. Criterion 4 (the hot path) it left to the ratchet, which
is above.

### Departures and what the next steps must know

- The guide's summary does not mention quoted names (its budget); the
  reference does. (departs from the brief, which asks both parts of the
  guide; the summary has no room)
- TPTP names (through the shared `Text::identifier`) and LLTP names
  (through the linear parser) now take sub- and superscript digits too:
  one rule for every reader, as the brief asks; no file of either
  library has one, and `"` stays refused in both.
- For fixup-48 (the client): a quoted name is `"` + identifier + `"`
  in every suite's text (linear, ordinary, modal, lambda, a witness),
  never a keyword; `_1`/`^2` after a name may become `₁`/`²` anywhere a
  name stands, but in a lambda-term `x₁` is the variable `x1` (and a
  System F type's name likewise), so the page's conversion there
  changes nothing a user can see in the term read.

## Session fixup-48: the client's pin, and quoted and scripted names as typed

Run on 2026-12-02 by the fixup-45 session (Opus 5.5, `high`), from
`plan/notes/briefs-87/fixup-48.md`, in the client's workspace
`../deduxit.github.io-fixup-45` on the client's `main` (`zruozsoy`),
cores 8 to 15 and then 8 to 11 (the planning session's correction). It
built against deduxit `zytutxwp` through `--override-input
git+file:…?rev=` until `main` moved, then moved the pin. No file of
deduxit changed but this report; nothing pushed.

### What landed in the client (head `unlovqov`)

- **`omxmmkoo` flake.lock: Update deduxit**: `f59ca480` (0.8.0, 2026-11-27)
  to `c13ffe40` (`wpsnzvxs`, wave G and fixup-47); `rocq-deduxit`
  follows to `27d5191a`.
- **`wpmznosz` Take deduxit's about where three suites name no default**
  (87g4's list):
  - `About`'s `default` is optional (`api.ts`).
  - `suites.test.ts` compares the page's start with the default where one
    is named, and otherwise checks that the start is one of the suite's
    values. It is not always the first value: ordinary logic's first is
    `intuitionistic`, and the page starts on `classical`.
  - `modal.test.ts` checks that K is first in the values instead of
    reading `default`.
  - Nothing in the client reads `about`'s `level`, so level 32 needs no
    change. 87g3 and 87g5 asked for nothing.
- **`ktqqrnxs` Keep a quoted word as typed, and write a name's sub- and
  superscripts.**
  - *Quotes*: between a `"` and its closing `"` nothing turns, and the
    closing quote is no trigger. The opening quote is a trigger, so `\"x"`
    gives `λ"x"` and `alpha"` gives `α"`. `"alpha", p_1 |- p_1` starts a
    sequent with the atom `alpha`.
  - *Scripts*: at the trigger, as a name turns, `_` and digits go below
    the line (`p_1` → `p₁`, `q_12` → `q₁₂`) and `^` and digits above
    (`A^2` → `A²`). `^` alone stays linear logic's negation (`A^`). A
    Greek name takes its script (`alpha_1` → `α₁`). Backspace gives back
    what was typed less its last character, as for every replacement.
  - *Index letters*: only `i j k m n` (`p_i` → `pᵢ`), the index letters of
    mathematics. Unicode has 18 of the 26 letters below the line, so
    taking them all would turn `is_a`, `has_x` and `p_max` into another
    name than the one typed.
  - *Not in lambda-terms* (`scripted`): deduxit reads `x₁` as the
    variable `x1`, so `x_1`, a variable of its own, would turn into
    another name.
  - *Tips*:
    - Each Symbols button's tip is 'Symbols; "alpha" in quotes stays a
      word'.
    - A palette symbol's tip ends with `; "and" stays a word` where a name
      of it would turn and deduxit reads it quoted (`quotable`). Not for
      the suite's keywords, which deduxit refuses quoted (`keywordsOf`:
      linear `par top bot forall exists`, ordinary and modal `true false
      top bot forall exists`).
    - No tip on the field itself: the page's tips show on focus too, and
      one there would cover the problem line over the box while one types.
- **`zzrnuqnq` End the new tab view above the bottom box in a compact
  window**, the "About" button partly behind the box (fixup-46's
  report). The cause was the page's own CSS:
  - In a compact window the view reached the window's bottom, under the
    box and the bar of views. Its bottom padding allowed for the box and
    its notes (`--size-bottom`) but not for the bar, so at 375 by 812
    About ended 12 px behind the box, even scrolled to its end.
  - The view now ends where the stage does, above the bar, and scrolls
    there. Its padding allows for the notes that rise from the box over
    the stage, as the zoom's position does.
  - `phone.spec.ts` checks both, with the guide off and with its examples
    showing.
- **`unlovqov` Write the dual of a Greek or scripted atom whole** (the
  reviewer's finding).

### What a document of 0.8.0 does now

- Two scripts in Node load the pinned 0.8.0 module (`dc4azrp7…`) beside the
  new one (built from `zytutxwp`, the same code as `wpsnzvxs`).
- Four workspaces written by 0.8.0 as the page makes them (an ordinary
  proof in classical and intuitionistic logic, a modal decision in T and
  K) open in the new module with identical views.
- Three linear sessions (the documents a link carries, classical and
  intuitionistic) give the same view in both.
- In the built-in browser, a link and a stored proof written by the 0.8.0
  page during fixup-46 opened in the new one. The link codec's own tests
  pass.

### Tests changed on purpose

- `suites.test.ts` and `modal.test.ts`, as above.
- `symbols.test.ts`:
  - `p_1` now turns, so "only a whole name" uses `p_x`.
  - New tests: quotes, scripts, quoted names read as their atoms in every
    suite but the Lambek calculus (lambda-terms as a variable or a type's
    atom), quoted keywords refused, and scripted names read as atoms of
    their own in ordinary, modal and linear logic.
- `symbols.spec.ts`:
  - The same `p_x` change.
  - New checks: quotes and scripts typed, then Enter, starting the
    sequent.
  - The palette symbol's tip and the button's tip now carry the quotes
    phrase.
- `phone.spec.ts` gains the new tab view's test.
- `words.test.ts` gains a scripted and a Greek dual.

### The reviewer

`fresh-reviewer` (Opus, `high`) on `wpmznosz`, `ktqqrnxs` and the first
`zzrnuqnq`, read-only. Three findings:

1. **Medium**: the compact padding of the first `zzrnuqnq` dropped the
   notes, so with the guide on its examples covered About. The flake
   check's e2e had found it too: three phone-width walks timed out, two of
   axe and one of the 44-pixel targets. Fixed in `zzrnuqnq` before the
   review came back, with the padding the reviewer gives, and the phone
   test covers it with the guide on.
2. **Low**: the page wrote a negated atom's dual by matching ASCII name
   characters, so `~p₁` showed as `p⊥₁` in a split's prompt, the hit texts
   and the views' announcement. Greek names were affected since fixup-45.
   Fixed in `unlovqov`, with a unit test.
3. **Low**: the rules said Unicode lacks most subscript letters. It has
   18 of 26; corrected.

Checked and found sound: the quote rule at every edge, `SCRIPTED`
(anchored, linear, no catastrophic backtracking), lambda-terms left out,
`keywordsOf` against deduxit's lists, and the `about` change and its
tests.

### The net

- `tests` (Vitest) against the new module: 38 files, 1154 tests before
  `unlovqov`. `words.test.ts` after it: 8 of 8.
- `lint`: no error, the one hint.
- `nix flake check` of the client at the head `unlovqov`, on the new pin
  and without the override, under the machine lock: "all checks passed!"
  (e2e 395 passed, unit 1154, the CSP, the licences, 452 linear and 62
  ordinary problems as deduxit decides them).
  - An earlier run at the first `zzrnuqnq`, through the override, had 3
    phone-width e2e failures: the reviewer's finding 1, fixed.
- **The first-load budget**: the client has no `budget` check of its own;
  deduxit's (`budget`, on its CI for `wpsnzvxs`) holds the module under
  its ceiling. Measured here at `gzip -9`, the module is 2 987 304 bytes
  at 0.8.0 and 2 921 232 at the new pin, 66 072 bytes (2.2 %) smaller.
- **Browser** (built-in, dev server against the new module):
  - A phone's width, dark: `"alpha", p_1 |- A^2` typed as `"alpha", p₁
    ⊢ A²`, Backspace giving `A^2`, and Enter starting the sequent with
    `alpha` as an atom.
  - A phone's width, light: the new tab view scrolled to its end with
    About above the box.
  - A desktop's width, light: the Symbols tip with the quotes.

### Left for later

- **deduxit's drawing stretches a scripted atom**: `p₁` shows as `p ₁`
  and `A²` as `A ²`, at every width. The SVG sets each text's
  `textLength` from deduxit's own width table, which seems not to know
  the sub- and superscript digits, so the browser spreads the letters to
  fill it. The field shows `p₁` right. A change of the library's export
  (its width table), not of the page.

## Session fixup-49: the drawings' advances of sub- and superscripts

Run on 2026-12-02, 04:37 to 05:02, from
`plan/notes/briefs-87/fixup-49.md` (Opus 5.5, `high`), in the jj
workspace `../deduxit-wt-step-87g1-e0ae26`, cores 4 to 7, on
`vysxvoku` and then rebased onto `zlortpox` (87h1's CI fix). Nothing
pushed.

### What landed (head `uoosuuqo`)

- **`uoosuuqo` Lay out the sub- and superscripts of names at their
  width in every math font.** `core/src/export/svg/font.rs` gains 37
  rows (210 to 247): `¹²³`, the characters of U+2070 to U+209F that
  `name::continues_identifier` takes, and `ᵢ` (U+1D62) and `ⱼ`
  (U+2C7C).
  - Where a font file has the glyph, the entry is its `hmtx` advance:
    STIX Two Math has the digits and `ⁱ ⁿ`, Asana Math those and `ₐ`
    to `ₔ`, Garamond-Math and New Computer Modern `¹²³`, Garamond `ⱼ`.
    Euler Math has none.
  - Where it lacks one, the entry is what Chromium measures for the
    generic `serif` (`getComputedTextLength` at size 1000 in the
    built-in browser): Times New Roman's metrics (Liberation Serif on
    this machine; Chromium's default serif on every desktop), and for
    `⁰ ⁱ ₕ`–`ₜ ⱼ`, which Liberation lacks, the system's fallback (Noto
    Sans here). The test's `SERIF` table holds those values;
    `every_table_is_its_font_s` takes them in place of the file only
    where the file has no glyph, and a new test,
    `every_script_a_name_holds_is_in_the_table`, holds the set to
    `continues_identifier`.
  - Rules (`core-export.md`) and the changelog's `[Unreleased]` entry
    for scripted names say so.
- **(departs from the brief)** `ᵢ` and `ⱼ` are outside U+2070 to
  U+209F, but the page writes them for `_i` and `_j` (fixup-48) and the
  brief's own example is `xᵢ`, which still took 650 without them. The
  four characters Unicode 17 added (U+208F, U+209D to U+209F, which
  unicode-ident 1.0.27 takes) keep the fallback: only Unifont sets them
  here, so there is no advance to measure.

### The measurement

Drawings of `p₁ ⊢ p₁`, `⊢ A² ⊗ xᵢ, x₁₂ⁿ` and `⊢ pⱼ ⊗ qₖ, r₀³ₘ` in each
font (`seq print --format svg --font F`), each `<text>`'s
`textLength` against its length without it, summed per drawing, in
thousandths of an em:

| font | `p₁ ⊢ p₁` before → after | `A² ⊗ xᵢ, x₁₂ⁿ` before → after | `pⱼ ⊗ qₖ, r₀³ₘ` after | no scripts |
|---|---|---|---|---|
| Euler Math | 603 → 1 | 1778 → 5 | 4 | 0, 2 |
| STIX Two Math | 634 → 0 | 1519 → 3 | 3 | 1, 3 |
| Garamond-Math | 603 → 1 | 1777 → 4 | 2 | 0, 2 |
| Asana Math | 702 → 0 | 1780 → 3 | 3 | 0, 2 |
| New Computer Modern | 602 → 0 | 1718 → 4 | 4 | −1, 2 |

So a scripted line is now as close to its natural length as one
without scripts; the screenshot showed `A ² ⊗ x ᵢ` before and `A² ⊗
xᵢ` after.

**The vertical metrics** (fontTools' bounds): every top under `HEIGHT`
890 (STIX `ⁱ` 803, Garamond `¹` 784; the serif fallbacks Noto Serif `²`
825, FreeSerif `⁵` 858). The lowest subscripts: STIX `₆` 238, Asana
`ₐ` 277, Liberation `₈` 208, Noto Serif `ₚ` 240, as low as the fonts'
descenders (STIX `g` 235, Asana `μ` 286), inside `DEPTH` plus the
margin. `Advances::depth` keeps STIX's 235 (`₆` is 3 lower, 0.05 px at
16 px), so no net drawing moves; its doc says so.

### The net

- `gate` (cores 4 to 7, `MemoryMax=8G`): passed. The ratchet's render
  journeys within their ceilings: `render-svg` +0.04 %, `render-latex`
  +0.16 %, `render-typst` +1.12 % (which reads no font table).
- The export snapshots unchanged (the gate's tests; no snapshot holds a
  script).
- `nix build .#checks.x86_64-linux.export` under the machine lock:
  passed.
- No API change, no JSON form.

### PNG and PDF

- PDF, STIX Two Math, `⊢ A² ⊗ x₁₂ⁿ` (`SOURCE_DATE_EPOCH=0`, rasterised
  with pdftoppm): right, the scripts STIX's own.
- PNG, Euler Math, `⊢ A² ⊗ xᵢ, x₁₂ⁿ`: every script is a `.notdef` box.
  PNG, STIX Two Math, the same: right but `ᵢ`, a box.

### The review

`fresh-reviewer` (Opus, `high`) on `uoosuuqo`: the tables right (every
old row unchanged, every new entry the file's `hmtx` where it has the
glyph, sorted, the tests able to fail). Two findings of text, both
fixed in `uoosuuqo`: `Advances::depth`'s doc and the rules called 235
STIX's deepest descender of the table, which `₆` now passes (now "but
the scripts of names"); three texts called every missing glyph's
advance a serif font's, where eleven are the system's fallback, Noto
Sans (reworded).

### Left for later

- **The PNG and PDF of a font without the glyph draw `.notdef`**: the
  command gives a render Euler Math and the style's font only
  (`cli/src/show.rs`, `fonts`), and Euler Math has no script at all, so
  the default PNG of `p₁` shows `p□`. No math font has `ᵢ` or `ₕ` to
  `ₜ`. Recommendation: lay a name's script out as the rule names'
  subscripts are, a lowered or raised digit or letter at `SCRIPT` size
  (`svg::SUPERSCRIPT`'s marks, its own `<text>`), in every font; then
  every renderer, the PNG and PDF included, sets glyphs every math font
  has, and the advances of this fixup are used only by a caller's
  table. A change of the drawing's bytes for scripted names only, which
  the planning session decides.

## Session fixup-50: a name's sub- and superscripts as each export's own scripts

Run on 2026-12-02 from 05:02, from `plan/notes/briefs-87/fixup-50.md`
(Opus 5.5, `high`), in the jj workspace `../deduxit-wt-step-87g1-e0ae26`,
cores 4 to 7, on `wwyryqyl` (87h1, fixup-49 and the brief). Nothing
pushed.

### What landed

- **`pvmwmsns` Write a name's sub- and superscripts as each export's own
  scripts.**
  - `core/src/export/scripts.rs`, crate-private: `script(c)` gives a
    character's place and ASCII digit or letter (`¹²³`, U+2070 to U+209C
    but `ₔ`, which has no ASCII form, and `ᵢ ᵣ ᵤ ᵥ ⱼ`), `pieces` cuts a
    name into its base and each maximal run of scripts (the first
    character is base whatever it is), `write` writes the scripts in a
    target's `Marks`.
  - LaTeX `p_{12}`, `A^{2}{}`, `\mathit{foo}_{1}\mathit{bar}`; Typst
    `p_(12)`, `x_(i j)`, `A^(2)""`. A base of nothing (`{}`, `""`)
    follows a name that ends raised, so that the dual's `^\bot` / `^⊥`
    is no double superscript (pdfLaTeX refuses `A^{2}^\bot`; Typst draws
    `x_(1)^(2)_(3)` with its brackets), and starts a third script. Typst
    needs the space in `x_(i j)`: `ij` is an unknown variable; the space
    adds no width (measured).
  - SVG: the run between `SUBSCRIPT`/`SUPERSCRIPT` marks, letters math
    italic, laid out at `SCRIPT` size lowered or raised. The `<title>`,
    the description and the text output keep the Unicode as written. The
    net estimates count a script as two more pieces, as a raised `⊥`.
  - Rocq: Rocq 9.1.1 reads `₀`–`₉`, `ₐ`–`ₜ` (with `ₔ`), `ᵢ ᵣ ᵤ ᵥ ⱼ` and
    `ⁱ ⁿ` in an identifier, a name starting with one of the letters too,
    and refuses `¹²³⁰⁴`–`⁹` ("Undefined token"; each tested alone with
    `rocq compile`). So NanoYalla's and the certificates over `Prop` keep
    the first set (`p₁₂`, `xᵢⱼ`) and escape the digits as before
    (`A_b2_`); deduxit's kernel writes atoms as strings, which take any
    UTF-8 (`"p₁"` compiles), and is unchanged.
  - Tests: the split's (`names_split_into_base_and_scripts`, every
    script's ASCII form), each writer's name test, `scripted_names`
    (snapshots `scripts.{tex,typ,svg,v}`, `deduxit/scripts.v`,
    `net-scripts.svg`; a sequent's LaTeX, Typst and SVG with `A²`'s dual).
    No snapshot without a script changed.
  - The changelog's entry for scripted names, the manual's
    output-formats paragraph on names, both module docs, the rules.
- **`xzokyvnv` Lower render-latex's ceiling** (5 765 962 to 5 271 384, a
  commit of its own): below.
- **`kvuylyyl` Say that a script starting a name, and ₔ, are written as
  typed**: the review's finding, below.

### What the ratchet found

The first version tested `name.is_ascii()` before the writer: the gate
failed on `render-latex` +6.4 % and `render-typst` +8.8 %. A base build
of `wwyryqyl` in a scratch workspace, both under callgrind: only `atom`
grew, about 19 instructions a name, on a journey of some 130 000 name
characters (`p1` to `p65`). A test per character in a `chars()` loop
cost as much. What holds now: each writer tests for a script in its own
byte pass, only at a byte outside ASCII. LaTeX copies runs of letters
and digits whole and calls `escape` for the rest, which removed a call
per character: `render-latex` 8.6 % under its ceiling, hence the
lowered ceiling. Typst pushes each ASCII byte as it pushed each
character (a run copied whole was a `memcpy` call per name, +3.7 %):
`render-typst` +0.01 % (the base +1.12 %). SVG takes `is_ascii` first:
`render-svg` +0.86 % (the base +0.62 %).

### PNG and PDF in the default font

`deduxit prove --format png` and `--format pdf` (`SOURCE_DATE_EPOCH=0`,
rasterised with pdftoppm) of `p₁₂ * A², xᵢⱼ, x₁²₃ |- (A² * p₁₂) * (xᵢⱼ *
x₁²₃)` in Euler Math, the default, which has none of `₁ ² ᵢ`: every
script set as a smaller digit or letter, no `.notdef` box
(`plan/reports/fixup-50/euler-png.png`, `euler-pdf.png`; fixup-49's
PNG of the same font drew a box for each). The LaTeX and Typst
snapshots compiled and rasterised by hand read the same.

### The net

- `gate` (cores 4 to 7, `MemoryMax=8G`): passed, 1 327 tests; the
  ratchet as above. The gate's second run failed at `cargo hack`:
  `pieces` was dead with `latex` alone once the writers tested bytes
  (now `svg` or the tests); `cargo hack check --feature-powerset --depth
  2 --tests -p deduxit` passed too.
- `nix build .#checks.x86_64-linux.export .#checks.x86_64-linux.rocq
  .#checks.x86_64-linux.rocq-deduxit` under the machine lock: passed
  (`scripts.*` compiled by pdfLaTeX and Typst and rendered by resvg with
  Euler Math alone, `scripts.v` against NanoYalla, `deduxit/scripts.v`
  among 113 certificates closed under the global context).
- No API change, no JSON form.
- After the review: `nix build .#checks.x86_64-linux.manual
  .#checks.x86_64-linux.manual-links .#checks.x86_64-linux.export`
  passed on the final tree; Clippy on the core crate and the manual's
  examples (`cargo test -p deduxit-cli --test readme`) passed.

### The review

`fresh-reviewer` (Opus, `high`) on `pvmwmsns` and `xzokyvnv`: every
writer right for the cases asked (the dual after a raised name, a third
script, a base after a script, `x_(i j)` and the space's width measured
in Typst, the byte loops slicing only at character boundaries, the net
estimates, Rocq's identifiers distinct, no dead item in seven feature
sets), names without scripts byte for byte as before. One finding of
text, fixed in `kvuylyyl`: the latex module doc, the changelog, the
rules and `identifier`'s doc claimed every script, where a script that
starts a name (`ⁿx₀`, `ᵢ`, whose letters are XID_Start) and `ₔ` (no
ASCII letter) stay in the base as typed: pdfLaTeX refuses
`\mathit{ⁿx}_{0}`, Euler Math lacks `ⁿ`, and Rocq gets `x_2094_` for
`xₔ` (valid). The texts now say so; the code is as designed.

### Left for later

- **A script that starts a name, and `ₔ`**, are written as typed: raw
  in LaTeX (pdfLaTeX refuses them) and set in the font in SVG (Euler
  Math lacks them). The page writes neither (it turns `_1` after a
  letter only), so no change was made; a base of nothing before a
  leading script (`{}^{n}x`, `""^(n)`) would cover the first if a user
  needs it.


## Session fixup-51: LaTeX and Typst tables of propositional Kripke and modal countermodels

Run on 2026-12-02 from 06:53 to 07:50, from
`plan/notes/briefs-87/fixup-51.md` (Opus 5.5, `high`), in the jj
workspace `../deduxit-wt-step-fixup-45-1f3d3d`, cores 8 to 11, on
`pqsolyml`, rebased onto `onxtvvoq` (the planning session's doc-link fix)
before the second gate. Nothing pushed. Finding F-6b-10.

### What landed

- **`lnmvpnyw` Write propositional Kripke and modal countermodels as
  LaTeX and Typst tables.**
  - `latex::countermodel(&ordinary::Countermodel, logic, &Options,
    &Limits, stop)` and `latex::modal_countermodel(&modal::Countermodel,
    &Options, &Limits, stop)`, the same two in `typst`, beside
    `structure` and `kripke_structure` and named as SVG's
    `countermodel` and `modal_countermodel`.
  - Each checks the model first, then writes three columns: `world`,
    `above` (ordinary logic: the arrows, sorted and once each, as the
    first-order table and the drawing read them) or `sees` (modal), and
    `forces` (the atoms in the model's order, `⊥` last). The model's
    world is bold, as in the first-order table; the SVG highlights the
    same world. A modal relation's loops and arrows both ways are a list
    of the worlds seen, so no layout is needed.
  - One loop for both targets, `export::kripke_table`, over
    `Text::kripke_head`, `kripke_row` and `KRIPKE_TAIL`. It estimates the
    table before writing anything: 24 bytes per byte of a name (LaTeX's
    longest escape is 23), 32 per atom and per arrow, 64 per row and
    1 KiB for the default preamble. Past `limits.derivation_bytes` it is
    refused as a `drawing`, as the first-order tables are. The stop is
    asked once per world.
  - Snapshots `kripke_independence`, `kripke_minimal` and `kripke_modal`
    in `.tex` and `.typ` (standalone), with assertions on the rows, the
    refusal, the stop, and a model of minimal logic refused in
    intuitionistic logic. Doctests on all four functions. The
    changelog's Added entry.
- **`lpzqrksq` Write a propositional or modal countermodel's table
  under `--format latex` and `typst`.** This changes behaviour, so the
  lock is reblessed in the same commit.
  - `show::model_drawn` now writes the table for `prove --logic` and
    `check` of an ordinary outcome or model. `modal.rs`'s
    `countermodel_shown` does the same for `prove --system`.
  - Both used to leave the model out with "LaTeX and Typst have no
    drawing of a Kripke model".
  - The lock's `format-latex-countermodel` changed. The new
    `modal-typst-countermodel` pins the modal table. `cli.md` is
    updated.
- **`tsynmvnm` Document the countermodel tables of LaTeX and Typst.**
  - The manual: a "Countermodels" section in output-formats, with a
    LaTeX modal example and a Typst intuitionistic one, both run by the
    readme test.
  - The ordinary-logic and modal-logic chapters now name the tables
    where they said LaTeX and Typst draw no model.
  - The guide: the CLI and library sentences of both suites, and an
    example that runs (`prove --system K --format latex`).
  - `core-export.md`: the old reason is corrected. LaTeX and Typst draw
    no graph, so they write a table instead. The new bullet covers the
    tables.
- **`nkxuzoxt` Export a propositional countermodel through the
  protocol's `ordinary.export`.** This answers the review's first
  finding.
  - Before, the operation wrote a first-order model as text or a table
    but sent an outcome with a propositional model to `derivation_of`,
    which refused it with `no_derivation`.
  - Now `model_table` writes a propositional model as text (its
    `Display`, after its check) or a table. The web page reaches this
    through the workspace.
  - The test is `a_propositional_model_is_exported_as_a_table`.
  - `docs/src/protocol.md`'s row says the operation takes an outcome.
    `core-protocol.md` is updated.
  - `modal.export` still writes the tree alone, so the modal table has
    no protocol operation. No first-order table exists there either.
- **`qxxxnuzp` Say that a caller's preamble is outside the table's
  estimate.** This answers the review's second finding. The comment
  and the rules called the estimate an upper bound on the text, but a
  caller's own `preamble` or `page` is written as given, beside the
  bound. That is so for every text target's document, the sequent and
  the first-order tables included.

### The net

- `gate` (cores 8 to 11, `MemoryMax=8G`) passed twice: on the first
  three commits, and on the whole chain after the rebase. The ratchet
  passed. Its note on cache misses (`ordinary-ljt`, `session-rules`)
  is no failure, and this chain does not touch those journeys.
- `cargo hack check --feature-powerset --depth 2 --tests -p deduxit`
  passed after the protocol commit (new `cfg(feature)` items and
  tests).
- `nix build .#checks.x86_64-linux.export .#checks.x86_64-linux.manual
  .#checks.x86_64-linux.manual-links`, under the machine lock, passed on
  the first three commits. The six new snapshots were compiled by
  pdfLaTeX and Typst. The later commits change no snapshot and no link:
  `protocol.md` gained a table cell only.
- `cargo test -p deduxit-cli --test readme --test lock --test cli`
  passed after the rebless.
- `breaks 0.8.0`: this chain adds `latex::countermodel`,
  `latex::modal_countermodel`, `typst::countermodel` and
  `typst::modal_countermodel` under Added. None of its items is under
  Removed or Changed; those entries are earlier steps'. No JSON form
  changed.
- The web bindings offer no first-order table of their own: their only
  model export is `svg::countermodel`. So nothing changed in `web/`, and
  `web-wasm-tests` was not built. The page reaches the tables only
  through the protocol, above.

### The review

`fresh-reviewer` (Opus, `high`) on the first three commits. Confirmed:
- the check comes before anything is written;
- the refusal comes before the head;
- the stop is asked once per world;
- the bold world is the SVG's;
- atom names cannot pass the estimate (names are identifiers, so
  `\`, `"` and `#` cannot occur);
- tables with atoms such as `a_b`, `ξ₂`, `x¹₂`, `foo_bar₁` and
  `a_b_c₃⁴` compiled in both targets;
- every command path that drew a model in SVG now writes the table;
- the change is additive;
- the docs' examples are byte-equal to the output.

Three findings, all fixed:
1. `ordinary.export` gave no propositional table (`nkxuzoxt`).
2. The comment's "upper bound" ignored a caller's preamble
   (`qxxxnuzp`, text only).
3. The changelog said `check` writes the table for "these logics",
   but `check` refuses LaTeX and Typst for a modal outcome or model, as
   it refuses SVG. The entry now says `check` of an ordinary outcome or
   model (in `nkxuzoxt`).

### Left for later

- **`check` of a modal outcome or model in a drawn format** is refused
  ("a modal outcome is checked as text, json or rocq"), for SVG as for
  the tables. `prove --system` writes all of them. Allowing it would be
  a small change of `modal::check_outcome` and `check_model`, if a user
  asks.
- **`modal.export` with a model**: the protocol has no modal table.
  Adding one would mirror `ordinary.export`'s `model_table`.

## Session fixup-52: the toggles over a view's first lines at a phone's width

Run on 2026-12-02 from 14:32 to 14:47, from
`plan/notes/briefs-87/fixup-52.md` (Opus 5.5, `high`), in the client's
workspace `../deduxit.github.io-87h7` moved onto its `main@origin`
(`nqulmvwp`), cores 12 to 15, `MemoryMax=8G`. Nothing pushed.

### The cause

- `.method` is every view drawn in the drawing's place: natural
  deduction, modal logic's view, lambda-terms' view, the truth table,
  the tableau, a calculus of one's own. Its top padding was one row of
  toggles (`--size-toggle-box` and two insets).
- On a phone the toggles wrap to two rows wherever a suite has two
  groups: ordinary logic's method and logic, modal logic's system and
  conditions, lambda-terms' typing and calculus. The second row (56 px
  at 375 wide: 106 against 50) lay over the view's first 46 px, which
  is natural deduction's intro, the modal view's verdict and the
  lambda view's "Well typed" line.
- The new tab view had met the same fault and reads the toggles'
  measured height (`--size-toggles`, which `TogglesPlace` writes onto
  `.stage-area`); `.method` did not. The truth table and the tableau
  show one row (their own view's toggle) and were clear.

### What landed (client)

- **`wxxzvvww` Start a view in the drawing's place below both rows of
  toggles.**
  - `app.css`: `.method`'s `padding-top` is the larger of one row and
    `--size-toggles`, both with the two insets. At a desktop's width the
    toggles are one row, so the two agree and nothing moves; before the
    toggles are measured (`--size-toggles` is `0rem`) the old padding
    holds.
  - `phone.spec.ts`: "the toggles leave the first line of a view in the
    drawing's place clear at a phone's width". It opens natural
    deduction, the truth table, the tableau, a modal countermodel and a
    lambda-term, and at 320, 375 and 412 wide measures the view's first
    line against the toggles' bottom. Before the fix it failed at −46 px
    for natural deduction, modal logic and lambda-terms at all three
    widths (checked twice: on the old rule, and with the old rule set
    back after lambda-terms was added); after it, every gap is 10 px.
  - The client's `web.md`: a bullet beside the new tab view's, saying
    why and that a new `.method` view belongs in the test.

### The net

- In the built-in browser at 375 × 812, light and dark: natural
  deduction's intro and the lambda view clear of the toggles.
- `e2e` (the whole Playwright suite, 4 workers, cores 12 to 15): 396
  passed.
- The client's `nix flake check` (under the machine lock, cores 12 to
  15) on `wxxzvvww`: all checks passed, the e2e check among them.

### The review

`fresh-reviewer` (Opus, `high`) on `wxxzvvww`, from the code and by
hand arithmetic. It confirmed that:
- every `.method` view inherits `--size-toggles` from `.stage-area`;
- the first line clears the toggles by one inset at every width;
- hidden or unmeasured toggles keep the old padding;
- no later rule overrides the top padding;
- the test cannot pass on NaN or on a hidden view;
- −46 px is 70 − (10 + 50 + 6 + 50).

Two findings, both taken:
1. In a course pack's problem, the toggles' place holds the
   `.calc-fixed` note. The note is 38 px high, against one 30 px row,
   so at a desktop's width a truth table, tableau or modal view under
   it now starts about 8 px lower. Before, its first line lay 1.75 px
   below the note; now it lies 10 px below, as under the toggles. The
   change is kept and recorded in the client's `web.md`; nothing else
   moves at a desktop's width.
2. The `web.md` bullet claimed the test measures every such view. The
   test does not open modal logic's Countermodel tab, which the same
   rule covers. The bullet now names the views measured. This was
   folded into `wxxzvvww`, which changed rules text alone, so the
   flake check was not run again.

### Left for later

Nothing. The other element placed one toggle row below the stage's top,
the cut elimination cluster (`.elim`), shows over a view whose toggles
are one row; a throwaway probe (not committed) measured it 8 px below
them at 320, 375, 412, 600, 900 and 1280 wide.

## Session fixup-53: the website's whole dependency update, Solid 2.0 among it

Run on 2026-12-03 from 14:33 to 16:35, and the 1.x workarounds after it to 16:56, from `plan/notes/briefs-87/fixup-53.md`
(Opus 5.5, `high`), in the client's workspace `../deduxit.github.io-fixup-53`
on its `main@origin` (`nwozvvzy`), cores 4 to 15, `MemoryMax=8G`, every nix
build and flake check under the machine lock. Nothing pushed.

### What I read first

- Solid's migration guide, `documentation/solid-2.0/MIGRATION.md` in
  `solidjs/solid` (https://github.com/solidjs/solid/blob/main/documentation/solid-2.0/MIGRATION.md),
  and the docs' pages https://docs.solidjs.com/migration/from-solid-1 and
  https://docs.solidjs.com/migration/data-fetching-from-solid-1.
- The maintainers' guide for agents, which ships in the package: the
  primer `skills/solid-2.0/SKILL.md`
  (https://github.com/solidjs/solid/blob/main/packages/solid/skills/solid-2.0/SKILL.md),
  the cheatsheet `CHEATSHEET.md` (the same text as the skill
  `solid-2.0-cheatsheet`) and `skills/reactivity-diagnostics/SKILL.md`, one
  section per dev diagnostic; https://docs.solidjs.com/llms.txt indexes the
  rest.
- Astro's notes on the integration: the 8.0.0 entry of
  https://github.com/withastro/astro/blob/main/packages/integrations/solid/CHANGELOG.md,
  the renderer's 0.2.0 entry
  (https://github.com/withastro/astro/blob/main/packages/renderers/solid-js/CHANGELOG.md)
  and https://docs.astro.build/en/guides/integrations-guide/solid-js/.
  `client:only` renders with `render()` and no hydration pass; nothing in
  the island's placement changes.
- Each name and signature was checked against the installed types
  (`@solidjs/signals/dist/types/`), and each timing question (what a read
  sees after a write, `createDeferred` against an async memo, `snapshot` on a
  draft) against the installed 2.0.4 in Node before the code relied on it.

### The update

- **npm** (`package-lock.json`, in the port's change `lrzwtzkt`):
  - Past the age gate, the author's agreement: `astro` 7.4.12 -> 7.4.14,
    `@astrojs/solid-js` 7.1.6 -> 8.0.0, `solid-js` 1.9.19 -> 2.0.4, and
    `@solidjs/web` 2.0.4 new. The integration takes `@solidjs/web` as its
    second peer, `@solidjs/vite-plugin` 3.0.1 (new) and `vite` ^8.4.0, so
    `vite` 8.3.8 -> 8.4.1 was needed. It brought `rolldown` 1.2.19 -> 1.3.4,
    the same range astro 7.4.14 takes, and no nested `rolldown`.
  - What their ranges require, younger than the gate too:
    `@astrojs/internal-helpers` 0.13.3, `@astrojs/runtime` 0.1.3,
    `@astrojs/vite-plugin-astro` 0.1.4, `@astrojs/solid-js-renderer` 0.2.0,
    `devalue` 6.0.4, `tinyexec` 1.4.0, `postcss` 8.5.34,
    `@oxc-project/types` 0.160.0, `@solidjs/signals` 2.0.4,
    `@solidjs/compiler` 2.0.3.
  - Kept at the gate: the install with `--min-release-age=0` took `seroval`
    1.8.5, `seroval-plugins` 1.8.1 and `source-map-js` 1.3.0, which no
    range requires. They went back to 1.8.2, 1.8.0 and 1.2.4, each
    installed by name and uninstalled again, which keeps the version.
  - Gone with Solid 1: Babel (`@babel/*`, `babel-preset-solid`,
    `babel-plugin-jsx-dom-expressions`), `vite-plugin-solid`,
    `solid-refresh`, browserslist and their dependencies; the compiler
    is `@solidjs/compiler` (Oxc).
  - npm refused the three Solid packages one at a time (each is the
    other's peer). Uninstalling `@astrojs/solid-js` and `solid-js` by name,
    then installing the three in one command, went through. `flake.md`
    records both ways.
  - Nothing else moved. Every other transitive package is at its newest
    version past the gate within its ranges: a trial `npm update` by name
    of all 318 others, in a scratch copy, changed nothing.
- **Held back**:
  - `@playwright/test` 1.64.1 (1.65.2 is out): it equals nixpkgs'
    `playwright-driver`.
  - `typescript` 6.0.3 (7.0.2): `astro check` cannot use 7 yet.
  - `@types/node` 24 (26): the major of the Node.js it runs on.
- **The client's flake inputs**: none moved. Every one follows deduxit's,
  and deduxit stays at its pin (0.9.0).
- **The client's actions**: none moved. Each pin is already the newest
  release older than the gate. `cachix/install-nix-action` v32.0.0
  (2026-11-20) and v32.1.0 (2026-11-23) are younger than it.

### The port (`lrzwtzkt`)

- Imports moved: `solid-js/store` into `solid-js`, `Portal` and the `JSX`
  type into `@solidjs/web`, `jsxImportSource` `@solidjs/web`. `unwrap`
  became `snapshot`, `onMount` `onSettled`, `<Index>` `<For keyed={false}>`,
  `Ctx.Provider` `<Ctx>`, `tabIndex` and `maxLength` lowercase.
- About 150 store path setters became drafts, by a parser script with the
  `produce` and updater forms done by hand. Where 1.x merged an object set
  at a path, a draft keeps what it must by spreading or `Object.assign`
  (`setWork` in `Natural.tsx`). 1.x deleted a key set to `undefined`, and
  2.0 keeps it, so `unlink` in `Workspace.tsx` deletes it now.
- Every effect is `createEffect(compute, apply)`.
  - `on(…)` mapped to it one for one.
  - The one-function effects were split so that the compute keeps every
    dependency the 1.x effect had, including reads inside helpers:
    `labelTargets` read the tab, the zoom and the drawn rules' hints, and
    `markSteps` the view's entry.
  - An apply's reads of state it does not follow are marked with
    `untrack`, as the types' own example does; they were the reads 1.x's
    `on` left out.
  - Every apply has a block body: one that returns a value halts the
    page.
  - The two async applies (the drawing, the structure's check) run their
    work in a function they start; the drawing drops an overtaken answer
    through the effect's cleanup.
- The 24 `createResource` became `asked(source, ask)` (new
  `src/islands/asked.tsx`): `createDeferred` with `loadingValue: undefined`,
  asked again when the source changes and never when what `ask` reads
  does. Measured against the installed 2.0.4, it never holds the rest of
  the page, keeps the last answer during a refetch, and reports the
  refetch to `isPending`, which is 1.x's resource without Suspense. A
  plain async memo would hold every write of its frame until the worker
  answered. `.loading` became `waiting(answer)`: the first answer or a
  refetch, never while the source asks nothing.
- The pending-call counter takes `ownedWrite`, since a view's `asked`
  starts a worker call inside its computation, and that call updates the
  counter.
- Boolean `aria-*` states go through `aria()` (`ui.tsx`), which writes
  "true" or "false": 2.0 writes a boolean as an attribute present or
  absent, so `aria-pressed={false}` would have dropped the toggle's
  state.
- Cleanups: `onCleanup` inside a ref callback or an `onSettled` throws in
  2.0, and a ref runs unowned. The measuring refs (the bottom box, the
  toggles' place, the zoom group), the symbol card's document listeners
  and the dialog's focus restore now set up in `onSettled` and return
  their cleanup. `symbolField`'s listeners are the field's own and go with
  it.
- `.pk-handout`'s print rule: 2.0's `Portal` puts the sheet straight into
  the body, with no `div` around it, so the rule that hid every other child
  of the body hid the sheet too.

### What the timing changed, found and fixed

A write is seen by reads only after the microtask, and a frame's writes
land together. The tests and the dev server found these, each of which
1.x did differently:
- `state.tsx`:
  - `update` finds its proof in the draft, so a proof added in the same
    frame is found.
  - `save` stores once the frame's writes have landed (`onFlush`);
    `leave` stores at once under the visit's key.
  - `add`, `remove`, `closeChip`, `restore` and the move beside a proof
    each do their change in one draft, `closeChip` reading its chip from
    it (a pack's chips close in one go).
  - `setSettings` takes an updater.
  - `keepOne` opens an empty proof only when the draft has none: after a
    restore, a reload opened a third chip.
  - `prune` reads the shelf through the updater.
  - Undo with the invertible rules no longer counts the marks that
    `dropApart` is taking off.
  - The guard's lock is a plain variable, so a second action in the same
    frame sees the first. Every guarded action applies its caller's
    writes first (`flush()`): the example buttons, `tryText`, a pack's
    problems and a link's parse error each set the text and submitted at
    once, and submitted the old text.
- `Workspace.tsx`: `look` takes the document just written. A link's
  workspace opened nothing, since the view was read of the document
  before. `work` applies the links made just before.
- `Packs.tsx`: `arrive` applies the open pack before its problems, which
  read it; the first problem was never opened.
- `App.tsx`:
  - The close notices land after the close (`notify`, `onFlush`), since
    the effect that clears a notice when the proof shown changes ran
    after them and took the Undo away.
  - The tour starts afresh in an update of its own, since `null` then `0`
    landing together never restarted it.
- `Stage.tsx`:
  - After a step's zoom, the goal is brought into view once the zoom has
    landed. On a phone, after Undo, the goal lay half off the stage, and a
    press on it scrolled the stage sideways.
  - A relaid hit button gets the focus back after the flush.
  - The elimination and the tour's first step start after the update
    that asks for them.
- `KripkeEditor.tsx`: a removed world's focus moves once it is drawn.

### The rules (`wlzxxtlw`)

`island.md` is rewritten from the 2.0 guide and primer: the model, the
1.x and React habits now wrong and how this island meets each (drafts,
`asked`, `notify`, `aria`, refs, `flush` only for interop). `flake.md`
ends the solid-js 1.x pin and astro's hold on vite's rolldown, and
records the gate passed and how the transitive packages were kept to it.
`web.md` names Solid 2.0 and drops the 1.x specifics. `CLAUDE.md` drops
"Solid 2.0 waits". Biome now keeps `@solidjs/*` out of `.ts` and `.astro`
files too. The stack specification's step "a flake check that fails on
any name only 1.x has" is the `typecheck` check: `astro check` fails on
every 1.x import, name and setter form, as it did 428 times before the
port.

In deduxit: the `update-deps` skill no longer names a solid-js 1.x hold.

### The net

- `astro check`: 0 errors, 0 warnings (one hint, `execCommand`, on
  purpose). `biome lint --error-on-warnings`: clean.
- Vitest: 38 files, 1154 tests pass.
- Playwright on a fresh build, four workers, cores 4 to 15: 396 passed
  three times before the review, 397 (with its new test) after it. The whole suite was also run
  against the dev server, to collect Solid's diagnostics the production
  build drops. It left no error and no halt, only `STRICT_READ_UNTRACKED`
  and `UNTRACKED_READ_AFTER_AWAIT` warnings (below). Its 11 failures are
  the dev server's own (the service worker, the built files, the
  policy's hashes).
- The client's `nix flake check` under the machine lock, at the head
  `wlzxxtlw` (`1a22f582d94f`) after the review: "all checks passed!", its
  sandboxed e2e 397 passed, none flaky. Before the review, on the same
  changes without its fixes, it had passed with 395 passed and 1
  flaky. axe's walk of the tools' panels found "Zoom out" partly covered
  on its first try and passed on the retry. That is the same flake
  recorded at fixup-46 (there "Zoom in"); the test passed 20 of 20 runs
  locally after it.
- In the built-in browser, on the production build:
  - At a desktop's width, dark: ordinary logic step by step (∧L, ∧R,
    Close all); linear logic (⅋, ⊗ with its split, the net); modal logic
    (K's countermodel, T valid with its derivation, "Prove step by step"
    beside it in G3T, Ref taken); lambda-terms (a typed term's
    derivation, untyped with its principal type, a reduction step).
  - Light at a phone's width (375 × 812): a reload brought the four
    proofs back, Undo, the rule sheet.
  - Dark at a phone's width: the same steps against the 1.x build served
    beside, measured: the rule sheet at the same place and width in both.
    This found the zoom fault above, which the suite does not.
- **Bundle** (bytes, raw / gzip -9; before is `main`'s build):
  - The island's JavaScript was `App` 456 075 / 137 686, `store`
    32 598 / 12 066 and `client` 992 / 622, together 489 665 / 150 374.
    It is now `App` 470 042 / 144 328, `web` 101 159 / 37 284 (Solid's
    `@solidjs/web` and signals) and `client` 924 / 587, together
    572 125 / 182 199: +31.8 KB at gzip.
  - CSS: 106 836 / 18 381 -> 107 883 / 18 552.
  - The worker: 52 356 / 7 880 -> 52 187 / 7 933.
  - `index.html`: 49 058 / 13 168 -> 49 057 / 13 166.
  - The module is unchanged (deduxit's pin): `deduxit_web_bg.wasm`
    8 123 923 / 2 824 694, the renderers' 4 423 374 / 1 657 998.

### The review

`fresh-reviewer` (Opus, `high`) on both changes, from the diffs, the
installed 2.0 guidance and its own probes against the real store. It
confirmed:
- no `flush()` runs inside an effect, `onSettled` or a computation;
- no apply returns a value;
- the computes keep the 1.x dependencies;
- the setter conversions, `closeChip`, `restore` and Workspace's links
  match 1.x;
- `aria()` covers every `aria-*` state.

Its findings, each taken, folded into the two changes and checked again:
1. `spellcheck={false}` takes the attribute away in 2.0, so the 12
   formula and rule-file fields were spell-checked again (1.x's bundle
   wrote `"false"`, the new one nothing). Now `spellcheck="false"`. The
   rule says so for every attribute whose value is "true" or "false".
2. A sequent opened into a built-in rule-file calculus (an import, or a
   link to such a tab without its session) said "No rules: write the rule
   file first": `fileFor` read the proof before its calculus landed.
   `open`, `setCalculus` and `startText` now apply the calculus first. A
   new test, "a link to a sequent in a rule file deduxit ships starts its
   derivation", fails without the fix and passes with it; it also checks
   the field's `spellcheck`.
3. Undo in resolution by hand read the count of refutations before its
   write and put the focus on a button the undo disabled. It counts what
   it leaves.
4. "+ view -> Model" a second time replaced the model view's seed, whose
   identity the view keeps its model by, so the visitor's model was reset.
   It assigns into the seed again, as 1.x's path setter merged.
5. The resolution view's step mark had moved out of the refutation by
   hand and outlived it, so a view switched to Search was marked again.
   The effect is back inside it.
6. "Start again" reads its label before the view is made again, so its
   notice shows. In 1.x the label read after the update mostly said
   "Update" and the notice did not show; the code meant it to.
7. Two 1.x quirks are gone, kept as they are now, since each matches what
   the code says:
   - a notice set as a path no longer keeps the earlier notice's Undo;
   - closing a pack no longer stores each closed problem's answer as it
     was when the pack opened. 1.x lost the visit's work there.
   The model cell of another sequent now sets the earlier seed aside, as
   its comment says; 1.x kept the first sequent's model against the
   second's.
8. `island.md` said `flush()` is for the workspace alone and that
   `snapshot` is a detached copy. It now lists the three places that
   flush, says a snapshot shares what was not changed and must not be
   changed, and notes that a new object is a new identity.

### The 1.x workarounds (`ynowotoz`)

The author asked (2026-12-03, through the planning session) whether the
island still works around Solid 1.x where 2.0 no longer needs it. I read
every `queueMicrotask`, `setTimeout`, `requestAnimationFrame`, `untrack`,
ref callback, keyed `Show`, effect that writes a signal, store or map copy
and comment that names 1.x, and `island.md`'s notes. The port had already
dropped `batch`, `on`, `produce`, `unwrap` and the path setters. Sources,
cited below by short name:

- **primer**: `skills/solid-2.0/SKILL.md` in the package. Line 44 maps
  `createComputed` to "`createMemo`, split `createEffect`, or
  `createSignal(fn)`"; line 68 says to land a write on its own with
  `onFlush`, "Not `queueMicrotask` or `setTimeout`".
- **cheatsheet**: `CHEATSHEET.md` in the package. Line 75 is the writable
  derived signal `createSignal(() => props.initial)`; line 85 says a read
  sees a write only after the flush; line 490 says a ref runs before the
  element is attached, so layout-dependent work goes in `onSettled`; line
  117 says effects never compare.
- **data fetching**: https://docs.solidjs.com/migration/data-fetching-from-solid-1,
  an effect that fetches into a signal becomes an async computation.

| place | what it worked around | kept or removed | why |
|---|---|---|---|
| `App.tsx`, a new tab's focus | `queueMicrotask` to wait until the tab is drawn | removed: `onFlush` | primer line 68: a microtask may run before the flush; `onFlush` runs after it |
| `Clausal.tsx`, `focusOn` | the same, for the clause just added | removed: `onFlush` | as above |
| `Frame.tsx`, the logic button's focus | the same | removed: `onFlush` | as above |
| `Stage.tsx`, seven focus and scroll sites (focus kept over a redraw, `fitView`, the rules, the witness and cut inputs, the step applied, the goal menu) | the same | removed: `onFlush` | as above |
| `Stage.tsx`, `placeSoon` and the refs of the goal menu, the rules popover, the premises and the cut box | refs that placed their overlay a microtask after mount, when 1.x had attached it | removed: plain refs; the stage's placing effect places them | cheatsheet line 490: a ref runs before attachment; the placing effect already reads what decides the place (the camera, the drawing, what each overlay holds), and runs after the elements exist |
| `Goal.tsx`, the rule card's `placed` ref | the same, for the card over its rule's button | removed: an effect on the hovered rule inside the card's `Show` | cheatsheet line 490; the effect also follows the pointer from rule to rule, which the ref placed only once |
| `Written.tsx` | a ref that filled the element a microtask after mount | removed: an effect on `props.name` | cheatsheet line 490; the effect also redraws when the name changes |
| `Transforms.tsx`, the interpolant's partition | an effect that reset the chosen part when the sequent changed (`createComputed`'s job) | removed: `createSignal(fn)` | primer line 44, cheatsheet line 75 |
| `Custom.tsx`, the form that asks a rule's values | an effect that closed it when the session changed | removed: `createSignal(fn)` | as above |
| `KripkeEditor.tsx`, the worlds' places | an effect that laid the places out again when the count changed | removed: `createSignal(fn)` with the last places as argument | as above; the compute keeps the places dragged until a world is added or removed |
| `Views.tsx`, `TermView` | two signals and an effect that kept the last term while the view was out of date | removed: one memo that returns its last value | primer line 44; a memo's compute gets its last value |
| `Structure.tsx`, the structure's check | an effect that called the worker and wrote the answer, with a flag against a late answer | removed: `asked` (`createDeferred`) and an effect that writes the stage's words | data fetching: an effect plus a fetch is an async computation; a late answer is dropped by the computation itself |
| `RuleHint.tsx`, `RuleHints`'s two effects | effects that copy the hints into module signals | kept | functions outside the component tree read them; a memo would live and die with the component |
| `Clausal.tsx`, `stepCounts` and `built` | maps kept across mounts | kept | the state outlives the component on purpose |
| `Clausal.tsx`, `ByHand`'s `untrack` | the clauses read once as the starting set | kept | a deliberate starting value, which 2.0 also writes with `untrack` |
| `Stage.tsx`, `createRenderEffect` | the drawing moved before the dock, buttons and reasons read it | kept | the render phase still runs before user effects; as a plain effect the dock trailed by a move |
| `Stage.tsx`, `labelHits` | an effect that measures the drawn labels | kept | it reads the DOM, which a memo may not |
| `Packs.tsx`, the restriction effect | an effect that sends the pack's limits to the prover | kept | it acts outside Solid; that is an effect's job |
| `Tour.tsx` and the stage's note, keyed `Show` | content made afresh for each value | kept | the content is meant to be new per step; 2.0 keys `Show` the same way |
| `Tour.tsx`, `Stage.tsx`'s `openCounter`, `requestAnimationFrame` | waiting for layout and paint | kept | the browser's paint, not Solid's flush |
| `Symbols.tsx`, `queueMicrotask`, `requestAnimationFrame`, `setTimeout` | the input method's composition, the palette's place, focus after a click | kept | browser timing (`compositionend` before the input's value), not Solid's |
| debounce timers (saving, the link, the preview, the cut box) and `Panels.tsx`'s URL revoke | waiting for the visitor to stop typing; the download to start | kept | timing the visitor sets, not a render |
| maps in signals copied with `new Map` (`termShown` and others) | a new value for each change | kept | a signal compares by `===` in 2.0 as in 1.x |
| `island.md` | notes on 1.x quirks | rewritten at the port; now also says to wait with `onFlush`, never a microtask, that a memo and a writable derived signal get their last value, and that an overlay is placed in an effect | — |
| deduxit's `web.md`, the narrowed accessor's order | a note on reading a narrowed value after a write | kept as written | the order it asks for is harmless under 2.0 |

New tests hold the behaviour of the removals not yet covered:

- `term.spec.ts`: a λ-term view out of date still shows the term it read.
- `transforms.spec.ts`: a new sequent starts the interpolant from Craig's
  split again.
- `modal.spec.ts`: a step undone closes the form that asks a rule's values.
- `hints.spec.ts`: a rule's card stands over its own button as the pointer
  moves along the row.

The places of the Kripke editor, `Written`, the structure's check and the
overlays were already held (`model-editor.spec.ts`, the about page and the
tour, `countermodel.spec.ts`, `phone.spec.ts`).

The net: `astro check` without errors, Vitest's 1154 tests and the 401 Playwright tests pass, and so does the client's `nix flake check` at `ynowotoz` (1f7a788b0ec5).

### Left for later

- **The dev diagnostics.** The dev server still prints
  `STRICT_READ_UNTRACKED` (about 20 kinds) and `UNTRACKED_READ_AFTER_AWAIT`
  warnings. They come from reads 1.x made once on purpose, in component
  bodies (a prop as a component's initial value, the Kripke editor's
  layout) and in helpers an apply calls, and from reads after an `await`
  in `apartFor`. Behaviour is as in 1.x, and the production build drops
  them. The primer's way is to move each read where it is used, or mark
  it `untrack` where the value is fixed: a pass of its own over the
  island, best with the dev server's list
  (`tests/fixtures.ts` can log them; this session's logging was not
  committed).
- **The island's JavaScript grew by 31.8 KB at gzip** (Solid 2.0's
  runtime). No check holds the page's own bytes; deduxit's `web.md`
  speaks of about 170 KB, now about 182 KB.
- Pre-existing, seen in the browser:
  - A rule-file proof's rail cell says "not started" whatever its steps:
    `stateWords` reads `proof.view`, which such a proof does not have.
  - A plain visit whose newest stored proof has the same session as an
    older one restores the older and leaves the active proof pointing at
    the dropped one, so no chip is chosen. Both are the same under 1.x.
- The author's stack specification (`~/Projects/own/website-stack/stack-spec.md`
  §3.4, "Moving to Solid 2.0") asks that the decisions of the port be
  recorded there and the check removed from the dependency update. That
  is the author's repository; the client's `island.md` holds them for this
  site.

## Session fixup-54: the website's dev warnings under Solid 2.0, and two old faults

Run on 2026-12-03 from 17:42 to 18:18, from `plan/notes/briefs-87/fixup-54.md`
(Opus 5.5, `high`), in the client's workspace `../deduxit.github.io-fixup-53`
on its `main@origin` (`ynowotoz`), cores 4 to 15, `MemoryMax=8G`, the flake
check under the machine lock. Nothing pushed.

### The changes (client)

- `kvmtnupo` "Log Solid's dev diagnostics when the suite runs on the dev
  server":
  - `E2E_DEV=1 e2e` runs the whole suite against `astro dev --ignore-lock`.
    Run by an AI agent, astro 7.4's `dev` starts itself in the background
    (`isRunByAgent`), so Playwright saw its command exit; `--ignore-lock`
    keeps it in the foreground.
  - `tests/fixtures.ts` writes every `[CODE]` report to
    `test-results/solid-diagnostics.jsonl` with its test. The reports name no
    owner and no line here (nothing on the chain is named or located), so an
    init script adds the stack's `/src/` frames (`Error.stackTraceLimit`
    50). The frames are the dev server's transformed modules: I mapped them
    through each module's inline source map, served by the dev server.
- `ozqtuvqq` "Read where Solid 2.0 follows the read, so the dev server
  warns of none". The first dev run printed 3 178 reports
  (`STRICT_READ_UNTRACKED` and `UNTRACKED_READ_AFTER_AWAIT`), from the
  eleven places below. Each was met
  as the package's `reactivity-diagnostics` skill, the primer and the
  cheatsheet say:

  | site | the read | now |
  |---|---|---|
  | `App.tsx`, the fonts | `fonts[name]` in the stage font's apply; `props.fonts` is a reactive proxy | a plain copy under `untrack`: the files are named at build |
  | `Natural.tsx`, the marking | the apply walked `goals()`, `name()`, `markKey` and `marks` | the compute returns the session's snapshot and each open goal's id and key; the apply reads only `marks`, under `untrack` (the cache it writes itself) |
  | `Panels.tsx`, Settings | the search defaults' logic seeded from the proof chosen in the body | a writable derived signal |
  | `Panels.tsx`, the search's settings | the budget seeded from `ui.searchFor` or Settings in the body | `untrack`: what the visitor types holds while the panel is open (see the review) |
  | `KripkeEditor.tsx` | the chosen world seeded from `props.model.world` | `untrack`: the editor opens on that world, the visitor's choice holds through the model's changes as the places do |
  | `ModelCheck.tsx`, `ModelView` | the model seeded from `props.seed.model`, reset by an effect | a writable derived signal on the seed's identity, reading the model untracked (`+ view` assigns into the seed and must not reset the visitor's model); the effect resets the world and the answer |
  | `ui.tsx`, `Words` | `i()` at the top of a `<For>` callback | read in JSX |
  | `Structure.tsx`, a function's cells | `applied(f.name, args)` at the top of a `<For>` callback | a function read in JSX |
  | `Lambda.tsx`, the type's verdict | `inhabitationWords(f())` and the tone at the top of a `<Show>` callback | functions read in JSX |
  | `state.tsx`, `apartFor` and `rootOf` | the candidates, the goal's formulas and the settings read after an `await`, in the stage's `asked` | read first, as snapshots; `rootOf` takes the settings |
  | `state.tsx`, `engines` | the session's sequent and mode read after an `await`, in a panel's `asked` | a snapshot taken first |

  `island.md` has a new section, "Reads, and the dev diagnostics": how to run
  and read them, where a read goes, and the five places `untrack` fixes a
  value and why. The client's `CLAUDE.md` names `E2E_DEV=1`.
- `stypqmul` "Give a rule-file proof's chip and cell the state of its
  derivation": `tone` reads a rule-file proof's `custom.view` (none, open,
  proved) and `openGoals` counts its goals, for the chip's and the cell's
  names, the cell's count and the graph's node. The chip now has its check
  mark once the derivation is finished, as the other suites' chips. Test
  "a rule-file proof's chip and cell say its open goals, then that it is
  proved".
- `rzqtxxlu` "Choose the proof kept when a restore leaves out the one
  chosen": `restore` remembers, for each stored proof left out as open
  already, the proof open in its place, and chooses that one when the shelf
  chose the one left out; an active id that is nowhere falls back to the
  first proof. Test "a visit that brings back two proofs of one session
  chooses the one it keeps".

### The review

`fresh-reviewer` (Opus, `high`) on the four changes, from the diffs, the brief,
the installed 2.0.4 guidance and a Node probe against the installed signals.
One finding, taken:
- The search's settings' budget, made a writable derived signal, followed
  the whole `settings()` object, which is new at every change of a setting:
  a choice of engine in the same dialog reset the budget the visitor had
  typed, and Search then ran at factor 1. 1.x's seed kept it. It is a seed
  read once again, under `untrack` with its reason, and `island.md` says
  why a seed read from `settings()` must not be derived. New test "the
  budget typed in the search's settings holds through a choice of engine"
  (`engines.spec.ts`), which fails with the derived seed (the field back at
  67108864) and passes with the fix. Folded into `ozqtuvqq`.

It confirmed the other moved reads keep their triggers (Settings' logic
cannot change while Settings is open; the model view follows its seed's
identity alone; the marking's compute changes with `played` as before;
`asked` reads `ask` untracked, so reading before the await adds no
trigger), every user of `tone()`, the restore, the two tests and
`island.md`.

### The net

- `astro check` 0 errors, 0 warnings (the one `execCommand` hint);
  `biome lint --error-on-warnings` clean.
- The whole suite on the dev server, at the head after the review: 393
  passed, 11 failed, and **no Solid diagnostic** (a probe that prints `[PROBE_CODE]`
  showed the logger records). The 11 are the dev server's own: About's
  licences, the service worker and the manifest (7), the policy's hashes,
  the Rocq library's redirect, and the font test, which looks for the built
  file names `/fonts/STIXTwoMath-…`. Before the changes the same run had 12
  failures; the twelfth, axe on the frame at the window sizes, passed on
  this run.
- Both new tests fail on a production build without their fixes ("not
  started" for "1 goal open"; `aria-selected` "false") and pass with them.
- The client's `nix flake check` at the head `rzqtxxlu` (`40eb0b4f28c5`)
  under the machine lock: "all checks passed!"; Vitest 1154, Playwright 404
  passed, none flaky. It had passed before the review too (403, none
  flaky).

### The chain (client, on `main@origin` `ynowotoz`)

`kvmtnupo` (`1ea25956ed49`), `ozqtuvqq` (`6613ba0c6012`), `stypqmul`
(`14575e583a43`), `rzqtxxlu` (`40eb0b4f28c5`). Nothing left for later from
the brief.

## Session fixup-55: every dependency, with the age gate's exception

Run on 2026-12-03 from 18:38 to 19:20 (Opus 5.5, `high`), the skill
`update-deps` with its whole scope, from the planning session's message
after the author's "Yes, update now". The author's exception lets in any
release made before 2027-01-01 until 2027-01-15. Workspaces: deduxit in
`../deduxit-wt-step-fixup-45-1f3d3d` on `main@origin` (`nsrlxltl`), the
Rocq library in `../rocq-deduxit-wt-fixup-55` on its `main@origin`
(`wwyomnrz`), the client in `../deduxit.github.io-fixup-55` on its
`main@origin` (`oykmyuxr`). Cores 4 to 15, `MemoryMax=8G`, every flake
check under the machine lock. Nothing pushed.

### deduxit

| change | what |
|---|---|
| `zyyzmpxx` flake.lock: Update | rocq-deduxit `dd1300fb` -> `86ba8514` (its `main`), rust-overlay 2026-12-01 -> 2026-12-03, treefmt-nix 2026-11-28 -> 2026-12-03 |
| `kzlmktmv` Move the fuzz nightly to 2026-12-02 | `modules/fuzz.nix`, the newest nightly in the locked rust-overlay |
| `ppmoxwyv` Move install-nix-action to v32.1.0 and cachix-action to v18.0.0 | the seven workflows |
| this report | |

- **Cargo.lock**: nothing moved. The gate never applied to cargo, so 87y
  had already taken everything. Held, as before: resvg 0.47.0 (0.50.0
  out) and skrifa 0.42.1 (0.50.0) behind krilla 0.8.2 and krilla-svg
  0.8.1, still their latest, and minicov 0.3.8 (0.3.9), which
  wasm-bindgen-test 0.3.80 pins exactly. `cargo deny check advisories`:
  ok.
- **The toolchain**: rustc 1.100.1 before and after. The target sets and
  the ratchet were not needed.
- **nixpkgs** did not move: the channel tarball is the one already
  locked. The exact pins stay: wasm-bindgen 0.2.130 is its latest
  release. Kani 0.68.0 is its latest release. NanoYalla's pin is
  click-and-collect's head.
- **The fuzz workspace**: `cargo update` moved nothing on nightly
  2026-12-02 (rustc 1.102.0-nightly `852931e6d`). `cargo check --bins`
  passes.
- **Actions**: the two majors the gate held.
  - cachix/install-nix-action v31.11.5 -> v32.1.0 (`382a9ed9`). v32.0.0
    drops x86_64-darwin and moves Nix 2.35.6 -> 2.36.0. v32.1.0 adds the
    optional input `install_sha256` and checks the default installer's
    hash. `action.yml` gains only that input.
  - cachix/cachix-action v17 -> v18.0.0 (`982fc1dc`, released
    2026-12-03). It installs a pinned Cachix CLI (1.15.0), refuses
    conflicting inputs, and adds the inputs `cachixVersion` and `host`.
    The workflows set `name`, `authToken`, `skipPush` and `pushFilter`.
    The only conflict v18 refuses among them is `pathsToPush` with
    `pushFilter` (`src/config.ts`), and no workflow sets `pathsToPush`.
  - Every other action was already at its latest release.
  - Neither move has run on CI yet. The first push shows it.
- **Verified**: `nix flake check` on the tree of all three changes, under
  the machine lock: "all checks passed!".

### The Rocq library

| change | what |
|---|---|
| `lzwzpppt` flake.lock: Update | treefmt-nix 2026-11-28 -> 2026-12-03 (nixpkgs, flake-parts and import-tree unchanged) |
| `zsxuplky` Move install-nix-action to v32.1.0 and cachix-action to v18.0.0 | its three workflows (inputs `name`, `authToken`, `skipPush`) |

Yalla's pin is its head (`a1384376`, 2026-04-13), NanoYalla's as above.
Its `nix flake check` on the head: "all checks passed!". deduxit's lock
names the library's `main@origin` (`86ba8514`). It moves to this chain
once the chain is pushed.

### The web client

| change | what |
|---|---|
| `mxrktqkx` Update the npm packages to their latest releases of 2026 | package.json, package-lock.json |
| `szowrlvs` Move install-nix-action to v32.1.0 and cachix-action to v18.0.0 | `ci.yml` (inputs `name`, `skipPush`) |

- **Direct**: @axe-core/playwright 4.14.0 -> 4.14.1, fast-check 4.10.3 ->
  4.11.0, vitest 5.1.1 -> 5.1.2, @types/node 24.19.2 -> 24.19.4 (the
  newest 24).
- **Transitive**, by name, as `flake.md` says, never a bare `npm update`.
  It updated the 380 names in the lock other than the holds, tried first
  in a scratch copy. 44 packages moved within their ranges. None was
  added, removed or nested, so nothing split:
  - sharp 0.35.5 -> 0.35.6 and its platform packages
    (sharp-libvips 1.3.4 -> 1.3.5);
  - @babel/parser, @babel/types and two helpers -> 7.29.17;
  - undici 8.12.4 -> 8.14.0, prettier 3.10.1 -> 3.10.2,
    package-manager-detector 1.9.0 -> 1.10.0;
  - seroval 1.8.2 -> 1.8.5, seroval-plugins 1.8.0 -> 1.8.1 and
    source-map-js 1.2.4 -> 1.3.0: fixup-53 had taken these back to the
    gate;
  - @astrojs/astro2tsx 0.1.5, @types/estree 1.0.11, enhanced-resolve
    5.27.1, lru-cache 11.5.4, sisteransi 2.0.1, stringify-entities
    4.0.5, tinybench 6.2.5.
- **astro**, solid-js, @solidjs/web, @astrojs/solid-js and vite were
  already at their latest.
- **Held**:
  - @playwright/test 1.64.1 (1.65.2 out) equals nixpkgs'
    `playwright-driver`, and playwright and playwright-core go with it;
  - typescript 6.0.3 (7.0.2);
  - @types/node on 24 (26.6.11);
  - the vscode-languageserver packages, which `flake.md` names as the
    ones that split.
- **Its flake inputs**: none moved. Each follows deduxit's, and its
  deduxit pin waits for this chain's push (the planning session's).
- **Verified**: its `nix flake check` on the tree of both changes:
  "all checks passed!", Vitest 1154 of 1154, Playwright 404 passed,
  none flaky.

### Heads

deduxit `ppmoxwyv` (under this report), the Rocq library `zsxuplky`,
the client `szowrlvs`. To push, in this order:
- the Rocq library;
- then deduxit, with `nix flake update rocq-deduxit` if its lock should
  name the new library head;
- then the client's chain and its deduxit pin.
