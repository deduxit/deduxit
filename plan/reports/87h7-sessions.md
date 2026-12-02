# Step 87h7: the session over JSON (report)

Run on 2026-12-02 by one session on Opus 5.5 at `high`, in the workspace
`../deduxit-wt-step-87g1-e0ae26` (deduxit) and `../deduxit.github.io-87h7`
(the web client), from `plan/87-refactor.md` (87h7, wave H, after 87h5
and 87h6, no panel, changes the bindings' calls, a pair with the client)
and the briefs `plan/notes/briefs-87/common.md` and `87h7.md`, alone on
cores 4 to 15 (`MemoryMax=16G`, twelve jobs and test threads). The chain
is on `mkutkozm` (main with 87h5, the brief, 87h6 and its review). The
second half of P14 of the signed proposal, and the findings F-arch-12,
F-4f-01, F-8-08, F-8-14 and F-7b-06, each read with its verdict.

## What landed in deduxit

Six changes of code, then the records:

- **`ppwkzwkl` Draw a classical derivation two-sided whether or not its
  writing was kept** (F-8-08): `TwoSided::of(&derivation,
  Option<&[Written]>, &limits)` reads the one-sided sequent two-sided
  where no record is given (the verdict's correction: the view owns that
  record, its field a `Cow`), and `ViewOptions::draws_as_written(mode)`
  is the one test of "drawn as written". The command's `show.rs` and the
  bindings' two copies of the fallback went.
- **`otpuykwt` Give the linear session its hint, its invertible steps
  and its cuts** (F-4f-01): `linear::Interactive::hint(goal, options,
  view, limits, stop)` answering `proofs::interactive::Hint` (`outcome`,
  `steps` of `Hinted` — the step and its witness's text — and
  `invertible`), `invertible_steps()` and `cuts()`, moved from the
  bindings (`core/src/linear/proofs/interactive/hint.rs`). The two lists
  read the session's own inferences, the same fields its
  `derivation_within` copies, so they are the lists the bindings read off
  that derivation; the view builds no derivation now.
- **`orvknnyn` Make step-by-step proving a protocol over JSON: Session**
  (F-arch-12, P14): `protocol::Session` (`suite`, `start`, `view`,
  `candidates`, `apply`, `undo`, `close`, `hint`, each over JSON text and
  `&Settings`, the long ones with a stop), offered by `Suite::session`
  (default `None`) and `Registry::session(name)`; `LinearSession`,
  `OrdinarySession`, `RulesSession` implement it, each with its suite's
  further calls as methods (`cut`, `invert_all`, `fill`, `close_all`;
  `invert_all`; `derive`, `cite`, `assume`) and the linear one with the
  readers the bindings' `read_as` and `prove` share (`sequent`,
  `intuitionistic`, `step`). The views, step forms, places and the
  candidate form are the bindings' as they stood, moved, but the views'
  key `finished` (the linear and the ordinary view said `complete`).
  `SessionError` carries the error and its JSON written with the
  session's formulas, so the page's messages are unchanged.
- **`uyoykumm` Give the bindings one set of session calls with the suite
  as an argument** (F-arch-12, F-8-14): `start(suite, statement,
  parameter, settings)`, `view`, `candidates(suite, session, goal, place,
  settings)`, `apply`, `undo`, `close`, `hint` (`web/src/session.rs`);
  the fourteen `ordinary_…` and `rules_…` session exports, `describe` and
  its table (`protocol.rs`) went; `about` says `session` per suite; the
  extras are one-line wrappers. The manual's protocol chapter and the
  guide's section 17 describe the calls.
- **`zxlqrpyk` Share the bindings' readers, writers and protocol
  helpers in one module** (F-8-14): `web/src/shared.rs` (`document`,
  `written`, `ran`, `svg`, `text`) in place of the copies in five
  modules.
- **`ptnxotmp` Let a rule-file session's show and proof take the other
  sessions' formats** (F-7b-06): `proof [--FORMAT] [FILE]` and `show
  [--FORMAT] [FILE]` read their words through the other sessions'
  `proof_target`, `show_target` and `so_far`; JSON stays for `.json`,
  for a FILE whose extension names no format and for `--json` (the
  verdict's condition), the line "…; written to FILE" stays.
- **`vnwwsxol` Record the session over JSON** in the changelog (the
  breaking list, Added, Changed), `core-protocol.md`,
  `core-derivations.md`, `core.md` (the marked types), `web.md`,
  `cli.md` and `plan/web/README.md`'s table of calls.

## What changes for a user

Behaviour kept, but where the brief or a verdict named it:
- **The web module's session calls** take the suite first, the
  per-suite copies and `describe` are gone, and a view says `finished`
  (the brief's).
- **A session call's JSON that does not read** (a step, a place, a rule
  file's statement, the cut's positions) is the library's `json` error,
  `details` its form and message, where the bindings wrote the line and
  column (departs from the plan's "every output kept": a library error is
  the library's form, as 87h6 did for trailing text; the client branches
  on `code` alone, and only a page that sends malformed JSON meets it).
- **The linear view's `invertible` and `cuts`** are listed past the
  tab's memory bound too, where they were empty (F-4f-01's value: the
  view builds no derivation now). The test that pinned the old bound
  (`the_view_keeps_to_the_tab_s_memory`) pins the new behaviour
  (`the_view_lists_steps_without_building_a_derivation`), its commit
  saying so.
- **`interact --calculus`**: `proof FILE.tex` (or `.typ`, `.svg`,
  `.png`, `.pdf`) writes that format, `show` and `proof` take `--json`,
  `--latex`, `--typst`, `--svg`, `--png`, `--pdf` (F-7b-06); `proof`,
  `proof FILE.json`, `proof FILE` with no format's extension and `proof
  --rocq [FILE]` are as before, and the behaviour lock is unchanged.
- The ordinary session's SAT model of a "not valid" goal is behind the
  feature `sat` in the library (the bindings had it always: the module
  builds with every feature but `parallel`).

No stored form changed: the session documents and the step forms are
as they were, and a view is a call's answer, so no wire level moved.

## The client half

In the jj workspace `../deduxit.github.io-87h7` (from `main@origin`,
`unlovqov`), one change, `nqulmvwp` "Call deduxit's one set of session
calls, and take its 0.9.0 names", built against this chain's head with
`--override-input deduxit 'git+file:///…deduxit-wt-step-87g1-e0ae26?rev=…'`:
- `src/lib/api.ts`: `start`, `view`, `candidates`, `apply`, `undo`,
  `close`, `hint` with `linear`, `ordinary` or `rules` first, a rule
  file's statement as its goal or `{"goal", "assumptions"}`, the
  candidates' places as JSON; `about`'s suites gain `session`.
- `src/worker/deduxit.worker.ts`: the fourteen removed exports out of
  its table; the ordinary principals' `view` with `ordinary`.
- `src/lib/deduxit.ts` (`Prover`) and `src/lib/steps.ts`: the replay
  passes `linear`.
- `complete` is `finished` in the view types and every read of a view
  (islands and tests).
- The names other steps of 0.9.0 changed, which this pin move takes
  too: a lambda calculus crosses into deduxit in its kebab-case name
  (`deduxitCalculus`, `system-f`, in `api.ts`'s `lambda.read` and the
  workspace's statement), the page's own names unchanged so that its
  links and stored tabs read as before (`m=system_f`, pinned by
  `tests/lambda.spec.ts`); `clausal.test.ts` finds the ordinary suite by
  its key (87h6's "Also"); a refused resolvent's code is `step` (87h4).
- The client's `.claude/rules/web.md` names the calls as they are now,
  with a bullet on the session calls.

Tests that name an old call and changed with it: every Vitest test that
calls the module directly (`deduxit.start(…)` etc.: `examples`,
`linear/lessons`, `linear/problems`, `ordinary/lessons`,
`ordinary/problems`, `hand`, `natural`, `ordinary`, `steps`,
`transforms`, `workspace`, `custom`, `modal`) and `clausal.test.ts`,
`lambda.test.ts`, `suites.test.ts`, `symbols.test.ts` for the names
above. No Playwright test changed.

Verified: Vitest 38 files, 1 154 tests passed; `lint` (Biome, `astro
check`) clean; Playwright 395 passed (2.1 min, against `astro build`).
In the built-in browser, at a desktop's width and at a phone's (375 ×
812): an ordinary session (LK: a rule from the formula's menu, the
hint's first rung, close all, undo), a linear one (hint, close all,
undo, the net cell after it), and natural deduction (NK, the `rules`
suite: start with a hypothesis, ∧I, close a goal by the search, the
hint and "Take it", undo, and the tab read back from its link at the
phone's width), each proof marked finished. One thing seen and not
this step's: at the phone's width the natural deduction tab's logic
toggle overlaps the first lines of its intro text.

## The net

- **The gate** (capped on cores 4 to 15, `MemoryMax=16G`): passed at
  `vnwwsxol` before the review's fixes (which touched two rules files
  only): Clippy (the workspace, then the core crate without
  `parallel`), the tests (the behaviour lock among them), both `cargo
  hack` runs and the ratchet, every journey within its ceiling. The
  session journeys: `session-linear` 2 227 768 (+0.86 % over its
  ceiling's count, within tolerance, as at 87h6), `session-ordinary`
  −0.39 %, `session-linear-first-order` −0.07 %, `session-rules`
  −0.07 %; the journeys run the typed sessions, which this step did not
  change. The misses moved on `ordinary-ljt`, `search-chain-fo-32` and
  `session-rules` (reported, no failure).
- `cargo test -p deduxit-cli --test readme` again after the manual's and
  the guide's sections changed: passed.
- **Nix**, under the machine lock: `doc`, `doc-private`,
  `web-wasm-tests` (the bindings' tests under Node) and `budget` passed;
  `manual` and `manual-links` passed (2 257 links, no error). The
  bindings' module is 2 982 350 bytes at `gzip -9` (87h6: 2 973 946,
  +8 404, +0.28 %), under its 3 020 000; the renderers' 1 655 646.
- **The fresh reviewer** ran the bindings' tests, the command's `cli`
  and `readme` tests, the library's protocol, interactive and
  classical-view tests, rustdoc with private items, and `cargo check`
  without default features in five feature sets: all clean.
- **Both target sets** on cores 2 and 3 (the planning session's slot,
  given after the chain was done): `bench/targets/87h7.csv` and
  `net-87h7.csv` against `86.csv` and `net-86.csv`: no verdict differs,
  and none of the 145 and 64 rows decided alike differs in any counter.
- **The client**: Vitest 1 154 passed, lint clean, Playwright 395
  passed, and the browser checks above.

## The fresh review

`fresh-reviewer` on Opus at `high`, once, on both halves (deduxit
`mkutkozm..vnwwsxol`, the client's `nqulmvwp`). It found nothing that
breaks correctness, behaviour or the API, and checked in particular: the
linear `invertible_steps` and `cuts` against the bindings' reading of the
derivation (same ids, order and filters), the hint moved unchanged
(first-order path, witnesses, `null` steps), the invert loops, which
call errors are described, `TwoSided::of` against the three fallbacks,
the command's `proof` and `show` (by running them), the client's
argument order, its `finished` reads and the calculus names at the
boundary, and no dead item in five feature sets. Two findings, both in
rules files, both fixed in `vnwwsxol`:
1. `web.md`'s modal and lambda bullets still named the deleted `SUITES`
   (`protocol.rs`): they now say `about`'s `session` is false.
2. `cli.md` said the rule-file session's `proof` draws a Fitch proof
   from `fitch_derivation`; only `show` does, `proof` draws
   `finished()`'s derivation as `check --calculus --layout fitch` does.
   The bullet says so, and that `proof FILE.txt` now writes the node
   list (it wrote JSON), `.txt` naming the text format as in the other
   sessions (departs from the brief's "every output kept" in that one
   case, which F-7b-06's verdict did not name; JSON stays for `.json`,
   `--json` and an extension that names no format).

## `breaks 0.8.0`

Run at the chain's head before the review (exit 0; 14 302 lines, the
whole of 0.9.0 so far). This step's items show as additions only:
`protocol::{Session, SessionError, LinearSession, OrdinarySession,
RulesSession}` and their methods, `Suite::session` (a default body),
`Registry::session`, `linear::proofs::interactive::{Hint, Hinted}`,
`linear::Interactive::{hint, invertible_steps, cuts}`, `TwoSided::of`,
`ViewOptions::draws_as_written`. None of cargo-semver-checks' 20
failures is this step's (they are 87g4's, 87g5's, 87h3's, 87h4's and
87h5's, which their reports list).

## Departures and open points

- A malformed step, place or statement in a session call is the
  library's `json` error (above), and `proof FILE.txt` in a rule-file
  session writes the node list (above), each marked "(departs from the
  plan)".
- **The trait's shape** (the brief names the seven calls): each takes
  the caller's `Settings` (the bindings read theirs over the tab's), the
  goal as a `session::GoalId` (a rule file's goal is the same number),
  and those that search or invert a stop as `&mut dyn FnMut(Progress) ->
  bool`; `suite()` names the suite. The further calls of each session
  (`cut`, `fill`, `close_all`, `invert_all`, `derive`, `cite`, `assume`)
  are methods of its public type rather than trait methods: the brief
  names seven, and they answer the same `{"session", "view", …}` so the
  view stays the library's. `Session` is no sealed trait: a suite of
  another crate may offer one through `Suite::session`.
- **The rule-file statement**: a text that starts with `{` is read as
  `{"goal", "assumptions"}`; a rule file whose goal syntax starts with
  `{` must use that form.
- The linear `rules` of each suite, `split_passes`, the drawings and
  exports stay the bindings' own calls (the brief named the seven).
- F-8-14's "one generic `invert_opened`": the loop is one function per
  session in the library (`inverted_after` in the linear one, inline in
  the ordinary one), since the two sessions' steps and errors differ, as
  the verdict said.
- The client keeps its lambda calculus names in snake case and converts
  at the boundary, so that no link changes; a later step may rename them
  with a reader of old links.
- Seen in the browser, not this step's: at a phone's width the natural
  deduction tab's logic toggle overlaps its intro text.

## What the next steps must know

- **The planning session's order** for the client: deduxit's chain
  lands first; then the client's pin moves (`nix flake update deduxit`,
  a change of its own, which must come before `nqulmvwp`, since that
  change calls the new exports) in `../deduxit.github.io-87h7`, and
  `nqulmvwp` rebases onto it.
- **87h8 (one path per type)**: the protocol's session types are at
  `protocol::{Session, SessionError, LinearSession, OrdinarySession,
  RulesSession}` only; the linear `Hint` and `Hinted` at
  `linear::proofs::interactive` only, as `Closed` and `Candidate` are.
- **87i1 (the suite under the verb)**: `interact` keeps the typed
  sessions; a rule-file session's `show` and `proof` read their words
  through `interact/mod.rs`'s `show_target`/`proof_target`, so a new
  format reaches all three sessions there.
- **87j2 (the web module from the page's list)**: the session calls go
  through `Registry::all().session(suite)`; a registry the bindings
  build from the page's list serves them by `Registry::session` too.
