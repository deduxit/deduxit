# Step 87h3: the engine interface and the manual's page (report)

Run on 2026-12-02 by one session on Opus 5.5 at `high`, in the workspace
`../deduxit-wt-step-87g1-e0ae26`, from `plan/87-refactor.md` (87h3, wave
H, panel) and the briefs `plan/notes/briefs-87/common.md` and `87h3.md`,
on cores 4 to 7 and 12 to 15 (`MemoryMax=12G`, the planning session's
message), the target sets on 2 and 3 by its leave. P8, P9, P10 and P11's
recommendation of the signed proposal; theme B4; findings F-arch-04,
F-arch-26, F-2a-02, F-2a-13, F-1c-01, F-1c-02, F-2a-09 and unit 4a's
remark on `ordinary::Outcome`. The base was `wlovwsmr` (fixup-50 and its
review); the chain is rebased onto `nvssyqxq` (87h4, fixup-50's doc-link
fix and two rule lines), the conflicts in the changelog, `wire.rs`,
`core/tests/stability.rs` and `core/tests/wire/level-32.txt` resolved
by keeping both sides.

## What landed

Sixteen changes and this report, in order:

- **`oqqrwmuo` Open the engine interface to engines outside the crate**
  (P8, F-arch-04, F-2a-02, F-2a-13): the public trait
  `linear::search::Decide` (`name`, `counters` with a default of
  `Counter::WORK_ONLY`, `admits` answering a `NotTaken` with a default
  that takes every goal, `decide(goal, mode, &options, &limits, &mut
  statistics, stop)`), `Found` (`Proved(Box<Proof>)`,
  `Unprovable(Option<Refutation>)`, `Unknown(Reason)`) and
  `prove_with(&engine, goal, mode, &options, &limits, stop)`.
  `Outcome`'s fields are `pub(crate)` behind `verdict()`,
  `into_verdict()`, `fragment()`, `mode()`, `engine()`, `statistics()`,
  `net()` and `is_checked()`. The engine an outcome names is a
  `Decider` (a built-in `Engine`, an outside engine's name and counters,
  or a name a document gives), and `Engine::Unknown` is gone; the
  outcome's JSON form is unchanged. `Error::EngineRefused`'s `engine` is
  a `Decider`; `NotTaken::explained` takes `&Decider`. `Counter::new`,
  `Counter::affine`, `Counter::WORK`, `Counter::WORK_ONLY`,
  `NotTaken::fragment` and `NotTaken::mode` are public. The crate's own
  engine trait is the crate-private `BuiltIn`; the built-in engines keep
  their loops (the target sets below). Every call site of the command,
  the harness, the bindings, the tests and the docs reads the accessors.
- **`qktzmmyv` Check every refutation the front door returns** (P11's
  recommendation, F-2a-09): `conclude` runs `certified` on the refutation
  it keeps, whichever engine or refuter gave it: `refutation::verify`,
  the body of `Disproof::check` (shared), on the searched forest and the
  goal's occurrences. A refutation the check refuses is
  `Error::Refutation`; `Options::check` off skips it. Only a set's and a
  basis's checks poll.
- **`pzouonxn` Give each refutation an engine can state a constructor**
  (F-1c-02): `Unbalanced::new`, `OneSided::new`, `UnbalancedSymbol::new`,
  `OneSidedSymbol::new`, `Equation::new`, `StateEquation::new`,
  `Classical::new`; `Disproof::of_goal(&members)` public, refusing a
  member past the sequent's occurrences (the crate's own path is
  `with_goal`). `Disproof::check_within` existed already (87b, F-1c-01).
- **`yptsnluu` Test an outside engine through prove_with**:
  `core/tests/engines.rs`, from outside the crate.
- **`vqnmumxv` Make an ordinary outcome of a derivation or a
  countermodel a caller gives** (unit 4a's remark):
  `ordinary::Outcome::of_derivation(derivation, &limits, stop)`,
  `of_countermodel(found, logic, &limits, stop)`, each running the check
  first, and `unknown(logic, reason)`; their search is `Search::Given`,
  written `{"method": "given"}` at wire level 32 (`RELEASE_0_9`, pinned in
  `level-32.txt`), and `Outcome::method()` answers `Option<Method>`.
- **`kmruvqyl` Say in the exports' docs how a derivation of another logic
  is drawn** (P9, F-arch-26): as a `rules::Derivation` through
  `rules::Drawing`; `Drawn` stays private.
- **`ookzylvk` Name an engine a document gives only where serde reads
  one**: a dead-code warning without `serialize` (what the accidental
  flake check below failed on).
- **`zvpwwmoz` Read a goal without a quantifier of its own as
  propositional in the refutations' checks** (the argument and
  counterexamples panels' finding): `check::quantified` asks it of the
  goal, not the forest.
- **`yrxnsoou` Write the manual's page and the guide's section on writing
  your own engine** (P10 and the author's addition): two worked examples
  as crate-level doctests of `core/src/lib.rs` (a backward search for MLL
  through `Decide` and `prove_with` on sequents built with
  `linear::Formulas`, reading `Goal::occurrences`, pairing with
  `Forest::dual_literals`, building with `Proof::build`; Hilbert's
  calculus of implication as a rule file, a derivation built with typed
  ids and checked, then drawn), shown as written in the manual's new
  page `docs/src/own-engine.md` and the guide's `reference.md` ("Writing
  your own engine"); `SKILL.md` points to it within its budget (7 969 of
  8 000 bytes, two sentences tightened). The readme test runs and holds
  all of it.
- **`nomunrun` Record the engine interface and the checked refutations**:
  the changelog (breaking list, migration table, Added, Changed) and
  `core.md`, `core-search.md`, `core-ordinary.md`, `core-export.md`.
- **`ylmvyolq` Saturate a search's count of work** (the integers panel's
  finding): `Counted::add` and `Work::add` saturate.
- **`koyzrlys` Read each occurrence's kind once in the assignment's
  check**.
- **`womuquyn` Say in Found's docs that a set or a basis is the
  refutation of last resort**.
- **`kpnksmuw` Raise refute-classical's ceiling** (below).
- **`mrslsqor` Refuse a goal with a member below a quantifier** (departs
  from the plan: a soundness fix at the front door). The fresh reviewer
  found it; the planning session decided it belongs here. Below.
- **`vkotrzxm` Say in Refutation's docs what a search's refutation
  passed, and name with_check on the page** (the fresh reviewer's
  findings 3 and 4).

## The goals below a quantifier (departs from the plan: a soundness fix at the front door)

A goal off the roots whose member lies below a binder names an atom
with a bound variable, keyed by de Bruijn indices relative to the
member's depth. So one variable can be two atoms and two variables one.
On main (`nvssyqxq`), reached through the public `prove_goal`, `race` or
`prove_with` with `Goal::new` and bare members:
- `|- forall x. (p(x) par forall y. ~p(x))`, members 2 and 4, is the
  provable `⊢ p(x), ~p(x)`: answered unprovable, exhausted by the default
  dispatch and by a saturated set its check accepted with the inverse
  method forced (the fresh reviewer's witness, run on main);
- `|- forall x. p(x), forall y. ~p(y)`, members 1 and 3, is `⊢ p(x),
  ~p(y)`: answered proved and checked, since a search's proof held no
  instance table and the checker ran its ground pass (the second
  argument review's witness);
- such goals made the focused engine panic in affine mode
  (`focus/framed/mod.rs:474`, the argument and counterexamples panels).

The command, the sessions, the web page and the harness never build such
a goal (sessions name members below a binder by instances, past the
forest's length). `Goal::new` now answers `Error::GoalBelowQuantifier`
(new variant and code `goal_below_quantifier`, kind unsupported: no
existing error fitted; written with `member`, in the manual's schema),
so no engine meets one; a member that does not use its variable is
refused too (wider than the fault, which the second review showed with
goals main answered right, e.g. `|- forall x. (q par ~q)`, members 2 and
3). The changelog names it under "Fixed" (the planning session said
"Changed"; the section for a wrong answer is "Fixed"). The argument
panel reviewed the commit once more: claims 1, 3 and 4 hold (every
engine unreachable, `below_binder` right, the error's plumbing), claim 2
as first worded did not (the wrong "proved" and the over-refusal), and
the texts now say both.

## The net

- **The gate** (`gate`, capped on cores 4 to 7) passed on the rebased
  head before the last two code commits; after them Clippy (workspace,
  every target and feature, `--deny warnings`) and `cargo test
  --workspace` (40 suites, the behaviour lock among them) passed.
  `cargo hack check --feature-powerset --depth 2 --tests -p deduxit`:
  passed. The gate ran once more on the final head: passed (every journey within its ceiling; the cache model's misses moved on `ordinary-ljt` and `session-rules`, which touch nothing of this step, and are no failure).
- **The target sets**, on cores 2 and 3 at `yptsnluu` plus the
  constructors (the front door's search path as it is at the head; the
  later commits touch the check after the search, `Goal::new` and docs,
  none the set-up of a search of the roots, which is what the sets run):
  against `86.csv`, no verdict differs and none of the 145 rows decided
  alike on one thread differs in a counter; against `net-86.csv`, no
  verdict and none of the 64 rows' counters. Files
  `bench/targets/87h3.csv` and `net-87h3.csv`.
- **The ratchet**: every journey within its ceiling but
  `refute-classical`. Measured against `nvssyqxq` in one shell build each
  (callgrind, same cores):

  | journey | nvssyqxq | head | change |
  |---|--:|--:|--:|
  | refute-classical | 3 307 512 | 3 341 977 | +1.04 % |
  | search-qbf-20-2 | 487 833 641 | 487 895 569 | +0.013 % |
  | search-chain-128 | 962 832 038 | 962 836 953 | +0.0005 % |
  | search-chain-64-intuitionistic | 122 268 518 | 122 284 851 | +0.013 % |
  | search-inverse | 4 354 259 | 4 344 273 | −0.23 % |
  | check-saturated | 18 126 313 | 18 114 194 | −0.07 % |

  `refute-classical` pays the check of the assignment (about 34 500
  instructions); it stood 1.81 % over its ceiling at `nvssyqxq` already,
  so the two passed the 2 % tolerance together. Its ceiling is raised to
  the head's count in `kpnksmuw`, a commit of its own (departs from the
  plan, which asked the ratchet within its ceilings: the brief's "pay for
  the added checks" could not fit both). Nothing is lowered. The loop of
  the check was tightened first (`koyzrlys`), which took 7 750 off.
- **Nix checks** under the machine lock: `doc`, `doc-private`, `manual`,
  `manual-links` and `wasm`: all five passed at `oqqrwmuo`'s fix
  (`manual-links` with no error). The first `doc` run found links to
  `Engine` in `outcome.rs` that `cargo doc` resolved and the check did
  not; a `#[cfg(doc)]` import fixed them.
- **`breaks 0.8.0`**: run (exit 0); what it lists of this step is below,
  the rest is other steps' (87f1 to 87h4).

## The panel and the reviewer

- **Argument** (Opus, high, on the front door's change): claims on the
  proof, the equivalence of the front door's check with
  `Disproof::check`, the stop and work bound, `prove_with`'s order of
  errors: hold, on 72 000 propositional and 9 000 first-order runs of its
  probe. Refuted: the checks' binder test was forest-wide, so a sound
  state equation or saturated set of a propositional goal in a
  first-order forest became `Error::Refutation` (witnesses made tests;
  fixed in `zvpwwmoz`). Seen beside: the affine panic (fixed by
  `mrslsqor`).
- **Counterexamples** (Opus, high): the same binder finding with other
  witnesses (all five, the two basis cases that main refused too, are
  regression tests now). Nothing else in 222 672 + 96 374 + 89 328 + …
  runs (classical, Mix, affine, cyclic, intuitionistic, Lambek, cut
  forests, `bench/problems`, first-order, the families, edge cases),
  542 443 and 111 780 cheating claims of outside engines, and a
  reference of its own over 2 469 verdicts. Seen beside: the affine panic
  and `Error::Rejected` on open goals (both goals below a binder, now
  refused); the wrapping work count.
- **Integers** (Sonnet, high): refuted the work count: an outside
  engine's `u64::MAX` units wrapped `Counted` and `Work`, so the bound
  never fired and a debug build panicked (fixed in `ylmvyolq`, with a
  test). Held: `quantified`'s sums on 32 bits, `Disproof::of_goal` near
  `u32::MAX` on x86_64 and wasm32, about 60 extreme constructor values,
  `size_of::<Error>()` 48 on wasm32.
- **Fresh reviewer** (Opus, high), once on the rebased chain: (1) the
  goals below a quantifier (above); (2) `prove_with`'s docs said the
  counts are tried after an engine gives up (fixed in `mrslsqor`);
  (3) the page and the changelog named `Options::check(false)`, which
  does not exist (`with_check`, fixed); (4) `Refutation`'s docs did not
  say what a search's refutation passed (fixed in `vkotrzxm`).
- **Argument, second time** (Opus, high, on `mrslsqor` alone, the
  planning session's request): above.

## The acceptance test: the consumer test again

The crate of `plan/notes/audit/consumer-test.md`, written again against
this chain (a scratch crate outside the workspace, `deduxit = { path =
… }`): a backward search for MLL with units through `Decide` and
`prove_with`, a truth table answering with `ordinary::Outcome::
of_countermodel` and `unknown`, and the five attempts that did not
compile. It compiled at the second try (an unused `mut`) and agreed with
deduxit on the seven linear sequents and the five ordinary ones; every
proof came back checked and every unprovable with a refutation the front
door checked; `A & B |- A` was refused by the engine's own `admits`
naming it. The thirteen points:

1. A linear sequent without text: solved (87h1, `Formulas` and
   `Sequent::new`; attempt 4 compiles).
2. An outside engine honours the stop: solved (87g1 `Progress::new`;
   through `Decide`, the stop takes units and the front door makes the
   `Progress`).
3. Refusing in the crate's family: solved (87g1, `Refusal::work`;
   attempt 3 compiles).
4. Answering with an `Outcome`: solved here (`Decide`, `prove_with`).
5. What a value promises: solved (87g5's docs, and here every refutation
   in a verdict is checked and the docs of `Verdict`, `Refutation` and
   `Outcome` say so; attempt 5 shows `Disproof::new` unchecked).
6. The first call answering intuitionistic logic: solved (87g4,
   `ordinary::Options::new(logic)`, no `Default`).
7. Two styles of options: solved (87g4, `with_*` on both).
8. Names that differ between the suites: open, 87h5.
9. One type under several paths: open, 87h8.
10. The ordinary suite leaning on the linear one: solved (87g1, 87g4,
    87g5).
11. Two calls that check a countermodel: answered in the docs
    (`Countermodel::check` says it runs `Model::refutes`).
12. Where an engine writer starts: solved here (the crate docs' section,
    the manual's page, the guide).
13. The data model alone bringing the engines' cost: open, 87j1.

The front page shows the two outcomes unalike: `ordinary::Outcome` keeps
public fields (`outcome.verdict`), the linear one accessors
(`outcome.verdict()`). P8 named the linear outcome only; 87h5 or 87h8
may make them read alike.

## `breaks 0.8.0`

cargo-semver-checks against 0.8.0 failed 17 checks; of this step:
- `enum_variant_missing`: `Engine::Unknown` (F-2a-13).
- `struct_pub_field_missing` and `struct_pub_field_now_doc_hidden`: the
  seven fields of `linear::search::Outcome` (P8).

cargo-public-api's diff, of this step:
- Removed: `Engine::Unknown`; `NotTaken::explained(self, Engine)`; the
  seven fields of `Outcome`. The diff also lists `Engine`'s impls as
  removed and added again, under the shorter path `linear::Engine`:
  the paths' canonical form, no break.
- Changed: `Error::EngineRefused::engine` is a `Decider`;
  `NotTaken::explained` takes `&Decider` and returns
  `impl Display + '_`; `ordinary::Outcome::method` returns
  `Option<Method>` (`None` for `Search::Given`).
- Added: `Decide`, `Found`, `prove_with`, `Decider` with its methods,
  `Outcome`'s accessors, `Counter::new`, `affine`, `WORK` and
  `WORK_ONLY`, `NotTaken::fragment` and `mode`, the refutation kinds'
  `new`, `Disproof::of_goal`, `ordinary::Outcome::of_derivation`,
  `of_countermodel` and `unknown`, `Search::Given`,
  `Error::GoalBelowQuantifier`. `Error` and `Search` are
  `#[non_exhaustive]`, so the new variants break nothing.

Each break above is a bullet of the changelog's breaking list, with a
migration row. The other failures (`Options` of ordinary logic no longer
`Copy`, `with_method` no longer `const`, the linear options' fields that
moved to `ordinary::Options`, `Sequent::new`, `Verdict::NotValid`, the
moved modules, `Error`'s renamed variants, `Workspace::read_own`
deprecated, and the rest) are earlier steps' of this release.

## Departures

- (departs from the plan: a soundness fix at the front door) `Goal::new`
  refuses a member below a quantifier (above).
- (departs from the plan) `refute-classical`'s ceiling raised in a commit
  of its own (above).
- (departs from the plan) A `nix flake check` ran by accident, around
  07:40, outside the machine lock: a heredoc of mine was not quoted, and
  the shell ran the backticked word `check`, the devshell's full flake
  check. It ended on its own (it failed in `features-tests` on the
  dead-code warning `ookzylvk` fixed). The planning session was told at
  once.
- `Decide::decide` takes `&mut Statistics` beside P8's sketch, since an
  outside engine fills the counters it lists and `Found` holds none.
- `admits` and `counters` have default bodies, so the shortest engine is
  `name` and `decide`.

## What the next steps must know

- **87h5 (names)**: names this step made: `Decider`, `Found`, `BuiltIn`
  (crate-private), `Search::Given`, `Counter::WORK_ONLY`,
  `Error::GoalBelowQuantifier`. `Outcome::is_checked` reads as
  `NormalForm::is_checked`.
- **87h8**: `ordinary::Outcome` and `modal::Outcome` keep public fields
  while `linear::Outcome` has accessors; the crate docs' front page
  shows both side by side.
- `prove_with` refuses no `Options::engine`: it reads none.
- A refutation in a search's verdict is a certificate but for
  `Exhausted`, whatever engine gave it; a later engine's refutation goes
  through `certified`, and a kind with no check has to get one.
- `check::quantified` is the one test of a goal's quantifiers for the
  propositional refutations' checks; a disproof read from JSON may still
  name a goal below a binder, which its check refuses.
- `bench/targets/87h3.csv` and `net-87h3.csv` equal `86.csv` and
  `net-86.csv` in every counter.
