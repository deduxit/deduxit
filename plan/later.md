# Later work: what is not built yet

This file lists the candidates, sketches and follow-ups that no release
has built. What a step built is gone from it: that history is in jj and
in `plan/reports/`, and the manual's "What exists and what is planned"
(`docs/src/status.md`) says what exists. A kept entry says why it
waits: a measurement, a user, the author's word, or research. The sketches
below the tables are the detail of their entries.

Names as of their day (2026-11-09): an entry names the program as it
was called when it was written. linlog is deduxit (the crates `deduxit`
and `deduxit-cli`, the command `deduxit`, the linear suite the module
`deduxit::linear`), rocq-linlog is rocq-deduxit, linlog-web is
deduxit-web; the open entries below say so where it matters.

## Where each candidate went (2026-11-08)

Step 46 (`reports/46-research-next.md`) ranked the candidates of its
research notes (`notes/research/next/`, each candidate named by its note
and number). Below, every candidate of that ranked list that is not
built. "Kept" means no step takes it; the reason is given. A kept entry
may be taken by a step whose code touches it anyway, and is then
removed here. The sections after these two tables are the follow-ups
and sketches still open.

### The ranked list of step 46

| candidate | where | why |
|---|---|---|
| applications-4 | kept for more targets (lambda-terms are built) | a process calculus or other targets when asked |
| verification-2 | (iii) kept, with semantics-decision-10 | (iii) needs focusing completeness in Rocq, a project of its own |
| users-1 | kept | decision 9 (D32): no Discussions for now |
| users-2 | kept | a reading of the public counters, the planning session's when the author asks |
| users-3 | kept | decision 9 (D32): no announcement for now |
| semantics-decision-1 | kept: its Rocq lemma | the basis's refutation is checked in Rust; `--kernel deduxit` still refuses it |
| web-teaching-4 | kept: the screen-reader review; the structural twin only if the review needs it | no reviewer who uses a screen reader was found |
| education-7 | kept | the same item as web-teaching-4 |
| education-3 | kept: the rule-file half | a rule file needs an optional `invertible` key per rule and a wire level |
| engines-7 | kept: the environment | the environment is the MCP server's work seen by another consumer |
| web-front-end-4 | kept, decided against step 47's figures | a module per suite only when one of D29's triggers holds |
| structure-5 | kept (step 67 ended at the gate, 2026-11-16) | not yet a crate; the list and what reopens it under "The kernel crate: ended at the gate" |
| structure-2 | kept | for a suite a third party writes (D25) |
| engines-13 | kept | measured only; a performance step the author chooses (LinearOne's eight problems) |
| engines-14 | kept | as engines-13 |
| proof-theory-9 | kept | explaining unprovability: the author's choice |
| interop-5 | kept: parts (b) and (c) | TFF/THF input; a linear-logic specification for the TPTP World (the author's outward act); the SZS status line exists for ordinary logic |
| tableaux-3 | kept: the free-variable tableau | the connection provers are built; no free-variable tableau, as a method or a view |
| resolution-4 | kept: its second half | a TSTP derivation written and a GDV-style structural check of one |
| more-logics-1 | kept: Rocq certificates | a valid first-order derivation certified through Rocq (the native equality rule was measured and not taken) |
| more-logics-6 | kept: Rocq certificates; a connection prover for minimal logic | as more-logics-1; minimal logic stays on the embedding |
| lambda-calculi-5 | kept: the stepper's detours | step 84's β stepper does not reduce a pair taken apart, `case` of an injection, linear `let` of a pair or `derelict` of a `promote`, so it does not reach cut elimination's normal forms for every connective |
| logics-1 | kept | exponentials by signature: after 0.7.0, the author's choice |
| logics-2 | kept | as logics-1 |
| logics-6 | kept | as logics-1 (its exponential half); LR proper has no tool or audience seen |
| applications-2 | kept | the rule-system front end, after step 60's rules |
| applications-9 | kept | with applications-2 |
| natural-deduction-3 | kept | normalisation and linear natural deduction |
| lambda-calculi-7 | kept | a Rocq checker for typing derivations |
| modal-logics-4 | kept | nested sequents |
| modal-logics-7 | kept | multimodal and epistemic |
| modal-logics-8 | kept | first-order modal logic: undecidable |
| llm-agents-1 | kept | the MCP server, when a client without a shell asks |
| interop-3 | kept | Lambdapi: no linear encoding there yet |
| maintenance-7 | kept, open with the author | install channels need the author's accounts |
| maintenance-5 | kept | cosign: a release step takes it if the author asks |
| maintenance-8 | kept | a glibc binary: no user asked |
| maintenance-6 | kept, open with the author | code signing needs accounts and fees |
| custom-rules-3 | kept | D28: no search under custom rules until asked |
| custom-rules-4 | kept | research; mostly "unknown" |
| custom-rules-5 | kept | research |
| semantics-decision-2 | kept | measured only |
| semantics-decision-3 | kept | measured only |
| proof-theory-1 | kept | research |
| proof-theory-12 | kept | research |
| proof-theory-13 | kept | research |
| verification-1 | kept | removes nothing from the trusted base |
| verification-3 | kept | only if a user without Rocq needs a verified verdict |
| verification-4 | kept | D31: after the checker is refactored, the tool by a trial in Verus and Creusot |
| verification-5 | kept | D31: as verification-4; the translators' Rocq back ends least mature |
| cyclic-proofs-1 | kept | D30: a research item after the decidable suites |
| cyclic-proofs-2 | kept | D30 |
| cyclic-proofs-3 | kept | D30 (μMALL first if any) |
| cyclic-proofs-4 | kept | D30 |
| cyclic-proofs-5 | kept | D30 |
| logics-4 | kept | research projects (BV, pomset nets) |
| logics-5 | kept | research beyond μMALL |
| logics-3 | kept | ordered cut, then Lambek with modalities |
| logics-7 | kept | small; no step asks |
| logics-8 | kept | after logics-1 |
| logics-9 | kept | per item, each read at abstract level only |
| web-teaching-1 | kept | a learner's local record: after Learn by suite |
| web-teaching-6 | kept | its views, with web-teaching-1 |
| web-teaching-3 | kept | the page's D11: provability on request only |
| education-1 | kept | as web-teaching-3 |
| web-teaching-8 | kept | a classroom setting: no step asks |
| web-teaching-10 | kept | localisation: English only until asked |
| education-2 | kept | net exercises: linear-specific, after the suites |
| education-5 | kept | generated exercises need a confirmed measure of difficulty |
| education-9 | kept | resource puzzles need a Petri-net drawing |
| education-11 | kept | with web-teaching-1 |
| ordinary-sequents-4 | kept | a DAG read-back: seven classical proofs only, no user asked |
| ordinary-sequents-6 | kept | needs logics-1; R is undecidable |
| tableaux-4 | kept | the labelled calculus covers the ground |
| more-logics-3 | kept | a QBF reader: no step asks |
| more-logics-4 | kept | ALC: about one session over the modal suite |
| more-logics-5 | kept | Hoare logic: a rule file over step 60's language when asked |
| more-logics-10 | kept | a mode of the tables and tableaux |
| more-logics-11 | kept | modes of the modal suite |
| modal-logics-6 | kept | S4 into linear logic: a cross-check |
| natural-deduction-5 | kept | Fitch modal natural deduction |
| applications-1 | kept | research |
| applications-3 | kept | step 71's enumeration may serve it |
| applications-5 | kept | a logic-programming mode: the author's choice |
| applications-6 | kept | an SBML subset to choose |
| applications-7 | kept | documentation, no audience asked |
| applications-8 | kept | as applications-7 |
| applications-10 | kept | as applications-7 |
| engines-4 | kept | encodings as exports (DIMACS, SMT-LIB, ASP, QBF); only the DIMACS reader exists |
| engines-2 | kept | research |
| engines-3 | kept | research |
| engines-5 | kept | research |
| engines-6 | kept | research |
| engines-8 | kept | the page's D11 |
| engines-9 | kept | no client asks |
| engines-10 | kept | needs interop-5 |
| engines-11 | kept | needs interop-5 |
| engines-15 | kept | saturation does not terminate at first order |
| engines-16 | kept | no first-order linear library exists |
| engines-17 | kept | D28: no search under custom rules |
| interop-2 | kept | cslib has no release |
| interop-4 | kept | research |
| interop-6 | kept | tactics: portability unread |
| interop-12 | kept | with interop-6 |
| interop-7 | kept | a Python package: not recommended yet |
| interop-8 | kept | a component: no client asks |
| interop-9 | kept | a language server: no step asks |
| interop-10 | kept | notebooks: no step asks |
| interop-11 | kept | needs interop-5 and the modal suite |
| proof-theory-3 | kept | needs a first-order net data model |
| proof-theory-4 | kept | small; the step that next changes the session may take it |
| proof-theory-5 | kept | research |
| proof-theory-6 | kept | research |
| proof-theory-7 | kept | linear-specific; no step asks |
| proof-theory-8 | kept | game rules per logic to source |
| proof-theory-10 | kept | after the suites it would draw |
| proof-theory-14 | kept | in the library's repository; the sequentialization theorem is the hard part |
| semantics-decision-4 | kept | speed only, earned on the target set |
| semantics-decision-5 | kept | a PNML front door: no step asks |
| semantics-decision-6 | kept | partly built in the affine inverse method |
| semantics-decision-7 | kept | research |
| semantics-decision-8 | kept | research |
| semantics-decision-9 | kept | the gain is uncounted |
| semantics-decision-10 | kept | a project of its own (focusing completeness in Rocq) |
| semantics-decision-12 | kept | as semantics-decision-10 |
| types-higher-3 | kept | session types |
| types-higher-4 | kept | |
| types-higher-5 | kept | |
| types-higher-6 | kept | |
| types-higher-7 | kept | |
| llm-agents-3 | kept | a Python package: not recommended yet |
| llm-agents-4 | kept | waits for a trial with a small model |
| llm-agents-5 | kept | not recommended yet |

## Where each candidate went (2026-10-03)

| candidate | what is left |
|---|---|
| Net-engine pruning and routing | no verdict to gain (the focused engine is within a factor of three on the net engine's case); kept by D19, each row to be earned by a measurement |
| The focused inverse method | two cases left (many hypotheses, Mix); stays an option if it wins no row |
| A Rocq library of linlog's own | a Lean target (`leanprover/cslib` has classical linear logic with units), deferred until it has a release |
| Problems from practice | deferred: Model Checking Contest nets beyond the 76 LLTP used, and planning domains, for which no collection in linear logic exists |

Deferred beyond the table, with the reason: a search that can be
suspended (an explicit stack in the focused engine; decided by what
is measured under wasm); a Lean certificate target; a
per-worker proof arena, the duplicated exploration of `&` premises, a
thread sanitizer (no measurement asks); sharing more among
interchangeable sequents, the order of a split search's members, the
intersection for `&` (no target asks); the net engine on a sub-forest
(no client asks).

## Net-engine pruning and routing for repeated literals

The pruning and the routing were built (step 32). What is left is from
the audit's measurement (F153) of the net engine as quadratic on
`wide-m2` (instructions x3.96 per doubling, 4.38 G at 1 024 pairs): the
exact test every `period`-th link searches the whole structure, `choose`
recounts every unlinked literal's partners per decision, and
sequentializing searches a sub-net per stage. Each is to be earned by
the harness, none is planned:
- a test period that grows while tests pass, which changes
  `Statistics::tests` and so the behaviour lock's `--stats` lines (a
  commit of its own);
- partner counts kept per literal, which keep `tests` but must follow
  `joined` and the common-ancestor rule;
- the bridges a stage found kept for its sub-nets, with the split's
  sides assigned by searching from both premises in turn and stopping at
  the smaller, which keeps the splitting `⊗` the smallest id and so the
  printed derivation.

## The focused inverse method

The engine and its dispatch are built (steps 37 and 52). Still open
after the second baseline: Mix (`mix` at ten pairs 146 s, at eleven over
1 200 s, the same `3^n` memo lookups on every thread count) and the
Petri nets beyond the forward search (1 594 of 3 137 at the 5 s limit
under the default, measured before the Horn engine).

## Second certificate kernels: what the NanoYalla export still lacks

The Rocq library and its second kernel are built (step 31, the
repository `rocq-deduxit`). Two small things of the NanoYalla export
(`--format rocq`) are kept until a user asks:
- an unfinished proof with its open goals as hypotheses of the lemma,
  which is how Click & coLLecT's own exporter writes one (`Goal H1 -> H2
  -> conclusion`);
- `ex_perm_r` makes Rocq compute `permL_of_perm`, whose cost grows with
  the sequent's width (a chain of `ex_t_r` swaps if a wide sequent turns
  out slow), and identifier escaping writes non-ASCII as code points
  where Rocq would accept many Unicode letters.

## Certified refutations: the research goals

Kripke countermodels, the state equation's Farkas certificate and the
cheap invariants are built (steps 31, 51, 55, 57). What is left is
research, each a goal of its own; every such statement is about a
calculus as an inductive, never a negation over `Prop`:

- **Finite phase models** for MALL and the affine fragments: phase
  semantics is complete for linear logic, and these fragments have the
  finite model property (Lafont 1997; Okada and Terui 1999 for the
  intuitionistic ones), so a finite model refutes every unprovable
  sequent there. Its soundness is a short proof; finding a model is a
  search of its own, and a model can be large.
- **Failure certificates with a verified checker**, the pattern by
  which SAT solvers certify "unsatisfiable" (DRAT and LRAT, checked by
  verified checkers such as cake_lpr): the focused engine records its
  exhaustive failure as a DAG of its synchronous choices, the memo's
  sharing kept, so that its size is the search's work and not the
  number of derivations; a checker proved sound once accepts it. That
  proof needs the completeness of the focused calculus for the
  fragment, the largest proof in this list. MALL and affine mode first.
- **Proof by reflection**: the decision procedure written in Rocq,
  proved sound and complete, and run by the kernel. No certificate at
  all, the largest development, and the kernel runs the whole search:
  for small MALL instances, and G4ip for intuitionistic logic.
- **With exponentials** a refutation is certified only where it rests
  on a bound proved sufficient for the sequent (the loop check or the
  bound for dyadic sequents). Full linear logic is undecidable (Lincoln,
  Mitchell, Scedrov and Shankar 1992) and MELL's decidability is open,
  so no method certifies every refutation there.

## A batch mode for the CLI: a second pass inside the command

The batch mode is built (step 24). Open: a flag that runs what the pass
across the cores left unknown again within, as the manual's batch
chapter now shows by hand. Across, the batch decided 57 fewer LLTP
problems than single calls on four cores; within, all 57 were decided in
64 s. Worth building when a user asks for it in one call; it keeps every
answer a function of its input and its pass.

## Follow-ups: the web bindings

From step 32a (2026-10-19), `plan/reports/34-web.md`, "Left open":

- **A turn's set-up kept across restarts** (unassigned): under wasm the
  default bias's two searches take turns, and each turn restarts its
  search; on `PermAdmissibility_unf-8x8-4stageSEN-50_10_1` that costs
  19.4 times the better search's time for 2.95 times its work. A turn
  could keep the classes and counts its search set up. It matters only
  without threads.
- **The first steps of a goal's proof as a library call, and `Step` and
  `Applicable` as wire forms** (step 34's later sessions, if the page
  wants them in the library; additive at wire level 1): the bindings
  define their own JSON for both and read the hint off the goal's proof.

## Follow-ups: the net engine after the cyclic mode

From step 36a (2026-10-19), `plan/reports/35-lambek.md`, "What is left
open":

- **A conditional symmetry break for the planar search** (unassigned):
  35a's three breaks are off in the cyclic mode, since exchanging equal
  literals can break planarity; a break that keeps the cyclic order
  waits for a row that needs it.
- **The inherited quadratic `choose`** (35b's open item) holds for the
  planar search too; it never dominated a measured row.

## Kept as built: the web client's choices, for the author to revisit

*Recorded 2026-10-23 at the author's word ("persist those points, so that
I can revisit them"), after the author accepted them as built. Each says
what the page does, where, why it was kept, and which session chose it
(its report has the reasoning). To change one, name it to the planning
session; a change is a session of the client. The page was rebuilt to the
redesign in step 79 (Learn, Practice, the bottom band and the tab's chip
are gone); the entries below were checked against the client's code of
2026-12-07 and still hold.*

- **A proof opened from a link draws its grafts without the engine's
  label**: links carry the session, not the engines (`src/lib/link.ts`;
  the engines are kept per tab, `Proof.engines`, `src/islands/state.tsx`).
  Session 38.
- **A tab whose sequent did not parse stays open** beside the next
  proof, so the typo can be mended. Session 38.
- **A goal wider than a phone is panned, not shrunk**, at the size that
  keeps its formulas 44-pixel targets; the goal navigator brings it into
  view. Session 38 (finding 4) and 38b.
- **After a step the stage zooms back up to that size, unless the
  visitor zoomed by hand** (`src/islands/Stage.tsx`, `byHand` and
  `floor()`). Session 38b.
- **Light dismiss** (`src/islands/App.tsx`, the press handler): a press
  outside a menu, a pane, More's sheet, the rule popover, the split
  chooser or the cut's box closes it; the tour is not closed by it; a
  press on the stage that closes something does nothing else. Session
  38b.
- **The fonts**: the export's font is chosen in the export menu, the
  stage's in Settings ("Font of the formulas"), and the export follows
  the stage's font until the export menu picks another, which is then
  kept (`exportFont`, `src/islands/state.tsx`); the four optional fonts
  are fetched only when chosen, and the service worker caches each on
  its first use (`src/offline/sw.js`, `LATER`); the tab's sequent
  follows the stage's font (`.m` reads `--font-math`); every font is laid
  out with Euler Math's vertical metrics, net edges starting at each
  font's own depth (linlog's `core/src/export/svg/font.rs`). Session
  38b; the fonts other than Euler Math depart from D25, D16 and D53 at
  the author's request.
- **Engine names** are lower case inside a sentence ("closed by the
  focused search"), in sentence case standing alone ("Focused search").
  Session 38.
- **Safari's trackpad pinch** (its gesture events, `src/islands/Stage.tsx`)
  is handled and covered by no test (`tests/zoom.spec.ts` runs Chromium);
  one check by hand on a Mac or an iPhone would settle it. Session 38b.

## Follow-ups: the web client

- **The parser reads `a⊥`** (unassigned, the library): the drawings and
  the derivations print a negated atom as `a⊥`, the parser refuses it
  (`unexpected "⊥"`), so a student who types what the page shows gets
  an error.
- **The inverse method's turns rarely come in a tab** (the bindings or
  the dispatch, unassigned): the tab's recursion limit (384) ends the
  two-sided engine on an intuitionistic goal with `!` long before the
  head start of 2²⁴ units (`!(a -o a * a * a), a |- a * (a + 0)`:
  unknown at the recursion limit after 404 262 units, where the command
  refutes it by saturation at 16.8 million; of the ten goals with a
  copying clause that the session tried at the tab's settings, six ended
  so and four were refuted by a turn), and on the page those stay unknown. A turn
  before a recursion limit stops the engine, or a head start measured
  against the tab's limits, would bring them to the page.
- **A bindings call for the engines that take a sequent** (the
  bindings, unassigned): the page asks `prove` forced to each engine
  with a budget of one unit, which refuses before searching where the
  engine does not take the sequent; a call that asks once per engine
  whether it takes the sequent, without starting a search, would
  replace that. Written and tested in step 38 and set aside, since the
  client's lock names only linlog's `main`.
- **The judgement calls of step 38's sweep** (the author): in
  `plan/reports/38-web-polish.md`, "Judgement calls".

## Follow-ups: the focused engine

*Left by step 30's baseline (2026-10-17, `plan/reports/30-baseline-release.md`,
session 30c; unassigned, for the next performance work).* A fixed cost
per call: on the problems that take microseconds the median time is
1.5 to 2.1 times the second baseline's with the same counters
(KLE-IMP-CONJ 28 → 48 µs, SYJ-cbn 67 → 146 µs), 20 to 80 µs of set-up
more per call, not traced; the memory account that now charges the
input and the race's set-up are where to look first. And 21 QBF runs
that the second baseline refuted end at the default memory bound of
1 GiB, which the second baseline did not have; above it they are
decided as before.

*Left by step 26 (2026-10-04, `plan/reports/26-focused-engine.md`).*
Left, each measured there:

- **What the sparse memo key left** (step 28j, 2026-10-14): on a forest
  of a word or two a member list is larger than the bitsets were (the
  memo's entries larger, `mix/10` none the slower), and the unit of work
  still counts the forest's width per stable sequent, which moves the
  default bias's slices if it goes.
- **`Θ`'s members by class** (`one_of_each_copy`) are kept for one `Θ`
  only and sorted again when the next stable sequent's differs: 12.9 %
  of `SYJ207+1.018` (2026-10-13), whose branches alternate between
  `Θ`s. A small cache of several, or the sort kept with each `Θ` where
  it grows. *Since the sparse key (2026-10-14)* the cache is keyed by
  `Θ`'s id, so a cache of several costs a compare of a word each, and
  the sort is the largest cost left on that row: `one_of_each_copy` and
  its sort 34 % of the instructions (callgrind, 100 million units of
  work without a copy bound), beside the copies' `meets` walk.
- **A choice's error still cancels its siblings on a pool**, the mirror
  of the `&` case step 26 fixed: a pool may answer the recursion limit
  where one thread refutes (`|- !?~c, (?(a * c) par ?!~c)` with Mix at a
  limit of 9 on four threads). The late cancellation at a `&` stays
  unreproduced.
- **The Mix parts' cost** (3 to 10 % more stable sequents on generated
  Mix sequents), and `mix(11)`'s splits, still `3ⁿ` under `⊕ 0`, which no
  count cuts.

Left open by step 15 (`plan/reports/15-performance.md`, which has the
numbers behind each).

- **The default bias with exponentials**, built by the second session of
  step 15 (`Bias::Auto` runs the backward and the forward search and
  answers with the first that decides; `.claude/rules/core-focus.md` has the
  scheme). What it leaves open:
  - *The unit of work is rough.* The two searches share one core by
    work the engine counts (a split step, a stable sequent weighted by
    its size), and the time a unit takes varies by two orders of
    magnitude between problems, so one search can get several times the
    other's time. The costs not counted are known (the lookups of duals
    in a forced chain, the sort of the copies); a unit calibrated on
    more nets, or the removal of those costs (`meets` compares every
    literal of every copy with every member of `Γ`, which is most of a
    stable sequent's cost on a net of thousands of transitions), would
    bring the measured cost nearer the scheme's 1.5 and 3 times.
  - *The forward search's own bound applies only to a Horn program*
    (clauses, a marking, a goal). A sequent with one formula of another
    shape gets the forward search within `--copies` only, and the
    price of the bound where it applies is a slower "unknown" on
    programs whose markings grow (45 of a review's 2 000 random ones
    over a second). A
    count per copy (a clause's copy as a step, any other as a copy)
    would lift that, at the price of a budget with two parts in the
    memo's `Exhausted` entries.
  - *On a pool the threads are split evenly* between the two searches;
    not measured (it needs the machine).
  - *The two searches alternate on two threads, and only where threads
    exist.* The engine recurses on its thread's stack, so a search
    cannot be suspended and resumed in place; to alternate without
    starting again, the backward search gets a thread of its own and a
    baton lets one of the two run at a time. What that costs and where
    it leaks (the author asked, 2026-10-02): a thread and its stack per
    call even under `--jobs 1` and `--deterministic` (37 µs against
    7 µs on a small sequent, which a caller that closes many small
    goals pays every time); a library user who builds with the
    `parallel` feature gets a thread started inside `prove` without
    asking for one; and a build without the feature, wasm above all,
    runs the other scheme, turns that start again on growing budgets,
    which costs up to five times the better search where the threaded
    one costs one and a half to three, and gives other counters for
    the same input, so a stop that counts work (the web front end's)
    behaves differently from the command. The fix is a search that can
    be suspended: the engine's recursion turned into an explicit stack
    (the net engine has one; for the focused engine it is a rewrite of
    its control flow, with the counters as the oracle), after which the
    two alternate on one thread everywhere, the baton and the restarts
    go, and the same input gives the same counters in every build.
    Short of that: an option to choose the scheme, so that a caller can
    refuse the thread.
- **Sharing more among interchangeable sequents.** Only complete
  failures are shared. Failures cut by the copy budget, shared the same
  way, halved the stable sequents of `chain` and saved a fifth on the
  counter, and kept sequents that the search used to refute at the copy
  bound for good (a relative answered by the sequent's own entry of the
  level before); a deepening that can tell "cut" from "cut because a
  relative was cut" would get the saving back. Keying `Θ` up to
  interchangeable members would merge more as well; it is sound by the
  lemma in `.claude/rules/core-focus.md` and costs a pass over `Θ`.
- **The order in which a split search tries the members** changes which
  proof is found first, and on some generated sequents with many `⊤` the
  new order visits more stable sequents than the enumeration it
  replaced did (the report has the cases); an order informed by which
  side needs a member is untried.
- Whether a sound and useful affine prune exists (Kopylov's decidability
  argument does not give one directly; the spec's was unsound) is a
  research question to keep open; until then affine mode stays bounded
  (the Horn engine answers it for Horn programs).
- The interval of `&` could be the intersection instead of the hull.
- *The Horn forward bound under affine with Mix* (from step 26): the
  forward search's own copy bound stays off whenever `mode.mix` is set
  (`schedule::plan`), for a reason (a chain's stable sequents tried in
  every partition) that no longer holds where affine mode leaves Mix
  out of the search. Following it would move answers between decided
  and unknown, so it needs its own measurement.
- *A free split under weakening is monotone* (from step 26): in affine
  mode a split `(L, R)` of `Γ` for `A ⊗ B` works only if `⊢ Θ ; Γ, A`
  and `⊢ Θ ; Γ, B` are provable (weaken the rest in), so a complete
  failure of either refutes every split at once, where the search now
  enumerates all `2ⁿ` (no count prunes under weakening; the test sequent
  of `stops_inside_a_split_search` has `2⁴²`). Cuts and the order of the
  search need the same care as the Mix prune's.

Left by the search's memory work (step 20,
`plan/reports/20-memory-and-boundaries.md`):

- *The pool's arena is not collected* (its workers hold ids nobody
  can rename), so a pool reaches the bound sooner than one thread on
  a search that proves much.
- *A memo starved by a small bound makes a search slow, not
  "unknown"*: whether "unknown" should come earlier is open.
- *The reason of the default bias's two searches is the backward
  one's*, so a forward search that ended at its memory bound is not
  what the user reads.
- *The crate's hasher has a fixed seed*, which the checker's tables now
  face untrusted input with (deferred: a seed per process would cost the
  reproducible runs, a second hasher for the checker would not).

**A count of one sign for the atoms under exponentials** is built (step
28i). A tightening the panel's argument lens noted: a literal below a
`!` that lies below no `?` is used once in linear mode (a `!A` in the
linear zone is decomposed by promotion alone), so the test of both signs
could look at the literals below a `?` only; the counts treat `!` as
`?`, as they did before. Sound either way; to measure first.

## Follow-ups: the Horn engine

Left by step 27 (`plan/reports/27-horn.md`):

- **The nets it leaves undecided** within 5 s (66 of the library's 3 137
  after step 27's second session, 60 at the time limit and 6 at the
  memory bound): goals far from the initial marking in large state
  spaces (the BART, CloudDeployment, DES and AutoFlight models), where
  the distance in tokens leads the greedy search onto plateaus.
  Candidates, each to be measured: partial-order reduction (stubborn
  sets) and structural reductions of the net.
- **What no refutation reaches yet**: a net whose
  markings grow without end both ways while its state equation has a
  rational solution and its goal is unreachable for a reason of
  integers or order (`!(a -o a * a * a), !(a * a -o b), !(d -o d * d),
  !(d * d -o d), a, d |- b * d`: the `a` stay odd). Candidates: the
  state equation over the integers, trap constraints (Esparza and
  Melzer), and the equation refined by the backward search's markings.
  The step's review met one on its random programs near the Horn shape,
  which the focused engine refutes and the row now leaves unknown (1 of
  3 751, linear mode): `!((c * d) -o (d * 1)), !(a -o 1), (a -o (b *
  d)), !((d * d) -o 1), !a |- b`, where `d` stays odd.
- **The state equation misses certificates whose weights span more than
  2²⁰** in the ratio of the largest (a chain of forty doublings, exact
  weights `2ⁱ`): the floating-point simplex's vertex reads as zero below
  10⁻⁹ of the largest weight. An exact rational simplex on small nets,
  or reading the weights off the basis exactly, would find them.
- **The simplex's basis is dense**: a net of tens of thousands of places
  (qcover's largest has 66 950) never gets the equation, its basis
  passing the memory bound. A sparse factorization (an LU of the basis,
  updated per pivot) would reach them.
- **Memory at tight bounds**: the trie of the backward coverability
  search takes 30 to 75 % more memory than a scan would, its hash table
  is charged at about 14 % under what hashbrown allocates, and at a bound
  of a few kilobytes the checker gives up checking a proof the engine
  found (an error, exit 2), as before step 27.
- **The shares are set by a sample**: the simplex's fifth of the time in
  linear mode and half in affine mode, the backward search's quarter and
  its start after 2¹⁴ markings were chosen on a sample of 50 library
  nets and the qcover runs; a baseline should look at them again.
- **Coverability that the backward search leaves**: the counter is
  exponential backward (128 tokens: 6 s in affine mode, 2.5 ms forward in
  linear mode); a forward search for a covering marking beside the
  backward one would prove such goals. qcover's own algorithm prunes
  every backward element whose rational state equation from the initial
  marking has no solution (an LP per element), which is what its paper
  measures on the problems this engine leaves at 5 s.
- **The frontier keeps duplicates**: successors are written out only
  when taken, so a marking reached by many paths is on the frontier many
  times (sixteen bytes each); on nets of high branching that is what
  meets the memory bound (`DNAwalker_dnawalk-18_20_1` after 1.3 s).
- **The counts before the search are quadratic** where atoms outside
  every `!` sit in nested tensors (a long clause used once, a goal of
  thousands of distinct atoms: 20 000 meet the 1 GiB bound, which the
  search alone decided in 20 ms). Only atoms with rows can refute, so a
  test that builds rows only for atoms the goal could leave unbalanced,
  or skips the counts when every atom is in a clause under `!`, would
  keep the cheap case cheap.
- **A shortest firing sequence** (breadth-first) would give the smallest
  proof, for teaching; the order is the engine's scheduling today, not an
  option.

## Follow-ups: ordinary logic

Left by step 25 (`plan/reports/25-ordinary-logic.md`), step 54
(`plan/reports/54-ljt-engine.md`) and step 54s
(`plan/reports/54s-sat-engines.md`):

- **A derivation that shares subproofs unfolds exponentially when read
  back** (the embedding's read-back of a classical proof, LJT's
  derivations of LJ for ILTP's SYJ201, SYJ206 and SYJ202, the pigeonhole
  formulas: 2 017 284 inferences at size 6 of SYJ202). Such derivations are
  built and checked within the memory bound, and `--derivation-limit`
  bounds only their drawing, so the checked "valid" stands. What is
  left is a derivation with shared subderivations and a checker that
  checks each once (a read-back on the proof term, a DAG), which changes
  the checker, so the panel's.
- **`interact --logic`'s `close` and `hint` decide through the
  embedding**: LJT's derivations hold cuts, which no step of the goal
  state takes and the hint could not name. A goal the embedding leaves
  unknown and LJT decides stays open. Either the goal state gains a cut
  step, or LJT's derivation is made cut-free for a hint (cut
  elimination on LJ, with its blow-up). The page's `ordinary_close` is
  the same call.

## Follow-ups: interactive proving

*Assigned (2026-10-03); the rest was checked in session 53a (2026-11-09), by steps 28, 22, 34, 81 and the reviews of 41 and 42, and is done.* What stays open:

The net engine works on a proof structure over the whole forest, so an MLL goal off the roots goes to the focused engine and `Engine::Net` forced on it is `Error::NetGoal`; a structure over a sub-forest (the goal's subtrees as conclusions) would let the net engine close such goals, worth it only if the front end's profiles show `close` on wide MLL goals (deferred, step 9).

Found at the review of 42j (2026-10-31): `chain-fo/512` ends at the recursion limit (about five frames a copy, so a provable chain of more than about 400 cannot be proved within the default 2 048): the family's largest size wants to be at most 400, or the limit raised for it. The pool costs `chain-fo` about 7 % of wall time where nothing divides (the race's second phase on one branch): a pool that declines a goal whose first level offers no choice outside a rule that may ask for another answer would win it back. The pool's memory account counts the shared ground-term table once per engine, so a bound of a few hundred KiB can end a pool's search where one thread decides.

- **A session's PNG or PDF render is not bounded by the time limit**
  (49b's reviewer): the rendering code the linear and ordinary sessions
  share runs to the end once started. Older than step 49.

## Follow-ups: the exports

- **Greek letters as mathematical italic in the SVG** (step 11's open
  questions, kept at 53a): `svg::italic` maps Latin letters only, and
  the five fonts' advance tables would need those code points.
- **A smaller row height for trees without a raised `⊥`**
  (`Style::line_height` sets it; no client asked).

## Follow-ups: parallel search

*Deferred (steps 13 to 26 took the rest).* A per-worker proof arena with a relocation pass at the merge (`Proof::new` renumbers already, so `(worker, index)` ids are a bounded change) if a profile ever shows the shared arena's lock, which the report's table does not. The duplicated exploration of and-parallel `&` premises and of copies as alternatives on memo-bound families, which is where the parallel focused engine gains little. Where the list of cubes stays short (one surviving branch per choice) the root engine does the whole net search with a seed per cube while the workers wait; the pool's speculative work on towers of `&` is bounded by cancellation alone, and nested scopes still stack on a waiting thread. A thread-sanitizer run needs nightly and a rebuilt standard library; the code has no `unsafe` and every shared value is behind a lock or an atomic, so it stays a wish.

## Follow-ups: the benchmarks

Twenty-eight LLTP files have headers that contradict them (23 headers: KLE065, SYJ212+1.001, SYN001, KLE013, SYN041, SYN915, and, found with a copy bound of 10 and confirmed by classical countermodels, KLE017, KLE069, KLE078, KLE088, SYJ103, SYJ105+1.003 and +1.004, in the translations the report lists; and three files more that the second baseline's passes with 10 and 30 copies refute: KLE069 in `KLE-01`, and KLE078 and KLE086 in `KLE-cbn`, each a translation that lost a negation of the ILTP original under `bench/lltp/ILTP+KLE`) and SYJ206+1.018 in its 01 translation has a tab for a closing parenthesis (repaired in the flake's fetch): worth reporting upstream with linlog's checked proofs and the countermodels attached. The draft is `plan/notes/lltp-headers.md`; the author sends it.

**Problems from practice** (the author's question during the second
session of step 15, 2026-10-02: the point of making the tool efficient
is that it can be used). The benchmark's real-world sets are the LLTP
library's 3 137 reachability problems over 76 Petri nets of the Model
Checking Contest, which are theorems by construction, and qcover's 176
coverability problems. Deferred: Model Checking Contest nets beyond the
76 LLTP uses, and planning domains (blocks world, logistics) as `!`
Horn clauses, the nets' shape with goals that fail, for which no
collection in linear logic exists. Each would enter as a problem file
under `bench/problems/` or as a source in `bench/src/problems.rs`. The
nets among them are also what the forward search's own bound and the
unit of work of the default bias should be tuned on, beyond the 109
sampled LLTP problems they were set on.

*Found by the growing families (step 45b, 2026-10-31; unassigned).*
`pigeonhole` #1, false classically, is refuted by its classical reading
only after the backward search has ended (5 s at 8 holes, at the memory
bound). The resumption of a clause's answers at first order has no
switch, so no measurement shows its gain beside the memo's. Measured in
`bench/growing/2026-10-31/`, before any change is weighed.

*Found by the other provers on the growing sets (step 45f, 2026-11-03;
unassigned; the rows in `bench/comparison/2026-11-03-growing/`).*

- **LinearOne solves 8 problems linlog does not.** `lambek-fo` #0 and #2
  at 512 and 1 024, #3 at 1 024 and #4 at 1 024 and 2 048: linlog's
  two-sided search ends at its recursion limit (2 048), within 0.3 s on
  #0, #3 and #4 and after 5.9 s and 44 s on #2, where LinearOne proves
  or refutes them (#0, #2 and #3 at 1 024 in about 28 s, #4 at 2 048 in
  0.46 s). And `witness-fo` #3 at 12: linlog reaches the 60 s limit
  (10 in 3.4 s, about 2.1ⁿ), LinearOne refutes it in 82 ms, flat at
  about 80 ms from 2. The recursion limit wants raising for these
  first-order shapes, or a search whose depth does not grow with the
  formulas (as for `chain-fo`, above under interactive proving);
  `witness-fo` #3 wants the refutation LinearOne finds at once.
- **linlog's memory on `wide-m1` at 8 192.** With the comparison's
  `--memory-limit 4294967296B`, the cgroup's own bound, both linlog
  columns are killed by the cgroup at 4 GiB (one thread after 3.3 s, the
  default after 2.0 s) instead of the focused engine meeting its memory
  bound and the default handing the sequent to the net engine, which
  the engines' run (1 GiB) does at 4 096 and so decides 8 192 in 9.2 s.
  So the memory account undercounts the focused engine's use on this
  shape by enough that the process passes 4 GiB before the account
  reaches it (derived from the two runs' rows, not traced). The
  default's peak at 4 096 was 2.0 GiB, its largest 3.0 GiB on
  `pigeonhole` #1 at 8.
- **`chain-fo` without the family's copy bound**: the command, given
  no copy bound, proves #0 to 64 and reaches the time limit at 128,
  its deepening past a bound of 140 000 within the minute, and never
  refutes #1 (16 at the limit); under the family's bound the engines
  prove #0 to 384 and end #1 at that bound. A deepening that grows the
  bound by more than one copy a level only where the search used them
  all would bring the two closer.
- **A turn bounded in time, the case of `chain`, the classical
  readings and `pigeonhole`** (found by step 52, 2026-11-08). A turn's
  share is counted in the inverse method's units, whose time is not the
  engine's: on the classical readings of the LLTP library's SYJ problems
  its set-up runs about 13 000 units a millisecond against the focused
  engine's 146 000, and in affine IMALL several times slower than the
  two-sided engine's. Step 52 built two turns and dropped both for it.
  On classical goals with an exponential the turns decided `chain` from
  256 clauses on (512 in 0.25 s against 2.35 s, 1 024 to 8 192 where the
  focused engine meets its recursion limit) and 100 classical readings
  of the library's intuitionistic problems that the command leaves at
  its 2 s limit, but took up to 2.8 times the engine's time where they
  did not decide (`ILLTP-SYJ-01/SYJ206+1.015` at copy bound 3), made 22
  of 62 decided rows slower at the default on one thread (`SYJ212+1.013`
  of cbn 1.78) and lost `SYJ212+1.015` of cbn, refuted in 1.88 s, to the
  2 s limit. In affine mode they decided `pigeonhole` #0 at 5 and 6
  holes and made #1 at 7, refuted in a second, 1.27 times slower. A unit
  of the inverse method weighed by its time (its set-up above all), or a
  share per row, would bound the turns' time as their work is bound; the
  rows above are the measurement to repeat (the report's commands).

## Follow-ups: certified refutations

- **The basis of a backward search has a check and no Rocq lemma**
  (step 57, 2026-11-14; unassigned, ranked after step 55's work as
  semantics-decision-1 has it). `Refutation::Basis` is checked by
  `search/basis.rs` without the search, and `--format rocq` refuses it
  (`Unsupported::Basis`). The lemma needs, in the library, the converse
  of `core-horn.md`'s induction (a derivation of a Horn goal gives a
  lossy firing sequence of its net), a reading of the goal as a net
  there, and a decision procedure for "the basis is closed backward and
  misses the initial marking" that `vm_compute` runs: comparisons of
  count vectors, quadratic in the basis.

## For the author, later: a Zenodo community

*Skipped for now at the author's word (2026-10-23); raise it again at
a release or when deduxit has more kinds of records.* A
community page on Zenodo (`zenodo.org/communities/deduxit`, its logo
drawn from the mark's square by the client's `modules/logo.nix`)
gathering the release archives and later the Rocq
library's releases, papers, slides or data; created by the author on
Zenodo, the existing records submitted to it by hand. Filing future
releases into it automatically needs a `.zenodo.json`, which Zenodo then
reads instead of `CITATION.cff`, so that change is made deliberately,
its metadata checked against `CITATION.cff`.

## Follow-ups: a first user's obstacles (step 28's last reader)

- **An unknown that more resources will not decide.** On `!(A + B) |-
  !A + !B` the verdict line sends the reader from `--timeout` to
  `--recursion-limit` as if a larger limit would decide it. Linear
  logic with exponentials is undecidable, so no line can say when it
  will not; what could be said is how far the deepening went without a
  proof and that a copy bound (`--copies N`) ends the search with a
  definite answer within that bound. The wording needs measurements on
  the LLTP library of which unknowns a larger limit ever decided.

## For the author: an MCP server for deduxit (asked by step 44, not built)

The question was whether a Model Context Protocol server is what lets a
model use deduxit's features most easily. Step 44's research (2026-10-24,
`plan/reports/44-llm-guide.md` has the sources) says **no, not now**:

- deduxit is a local command without state between calls, with text and
  JSON output and exit statuses that say the verdict. An agent with a
  shell runs it directly, and the Agent Skill `skills/deduxit/` costs it
  about a hundred tokens until it is needed (agentskills.io's
  progressive disclosure), where an MCP client that loads every tool's
  schema up front pays for them on every turn (Anthropic's post on code
  execution with MCP; practitioners' measurements of CLI against MCP,
  vendor-written). Claude Code's tool search now defers MCP tools, which
  narrows the gap but does not reverse it.
- What a server would add: typed input and output schemas, a read-only
  hint, cancellation and progress notifications, and use from clients
  without a shell (a chat app). That is where to revisit the question:
  when someone asks to use deduxit from such a client.

If it is built then, a sketch: a subcommand `deduxit mcp` serving MCP
over stdio (newline-delimited JSON-RPC on standard input and output),
with a handful of tools named after the commands, each a thin call of
what the command already does and described by the guide's sentences:
`prove` (a sequent and the mode flags as an object, the settings'
`clock`, `limits` and `search` as optional fields; the outcome's JSON as
`structuredContent`, the verdict line as text), `check` (a proof
document and the mode), `seq` (print, json or fragment), and the
session's steps as calls without state that take and return the
session's JSON, as the web bindings do. Every call keeps the command's
defaults (2 s, 1 GiB, the copy bound deepened under the limit), so a
call without arguments answers within its time limit;
`notifications/cancelled` raises the same stop flag a Ctrl-C does, and
a long search sends `notifications/progress` from the work count. No
tool writes a file at first (a drawing comes back as SVG text), so every
tool is read-only. It needs a JSON-RPC layer (a
crate such as `rmcp`, judged by the dependency rules then) and a test
that runs a session over a pipe, as `cli/tests/cli.rs` runs `interact`.

## For the author, later: nixpkgs

Skipped for 0.2.0 (the author, 2026-11-03): any Nix user gets deduxit
through its own flake (`nix run github:deduxit/deduxit`), and
nixpkgs turns away packages of "a niche of 5 people". To raise again
when there is public evidence of use beyond the author (crates.io
downloads, stars, citations of the DOI, users asking); 45's prompt
(45e's second part) says how it would be packaged.

## For the author: treefmt-nix and Biome 2.6 (found 2026-11-08)

treefmt-nix's Biome module (`programs/biome.nix`, at its latest commit
of 2026-10-13) passes its generated settings as `--config-path
/nix/store/…-biome.json`. Biome 2.6 resolves a configuration's
`files.includes` from the configuration's own directory, so files
outside the store get Biome's defaults. Our client hit it as Tailwind's
`@theme` failing to parse. The client now runs Biome without the flag
(`modules/treefmt.nix` there). An issue or pull request upstream, if
the author wants to send one: the module could write the settings into
the tree's root or leave `--config-path` out when the tree has a
`biome.json`.


## Follow-ups: the opam submission

- **Submit `rocq-deduxit` to opam once it has more features** (the
  author, 2026-11-09). 0.3.0's file is prepared in
  `~/Projects/own/rocq-opam` (change mmsqlyzk: checksum filled in,
  linted, never sent).
  - At the release chosen: redo the file for that version, run
    `scripts/opam-install.sh` for each admitted Rocq, then the author's
    pull request (`plan/handoff.md`, "The opam pull request").
- **Then `--kernel deduxit` becomes the default in every mode** (the
  author's answer to Q11, 2026-11-09, `plan/notes/usability.md` §6),
  so that one library checks every certificate; NanoYalla stays a flag
  for Click & coLLecT's users. It changes every classical certificate
  in the manual and the behaviour lock. The first half, `nix run
  …#check-certificate`, is 54u-e.

## Coverability against the dedicated tools (2026-11-09)

The Horn engine decides affine `!`-Horn goals as Petri-net coverability
by the backward algorithm of Abdulla, Čerāns, Jonsson and Tsay (1996),
with the state equation as a separate refuter (`core-horn.md`). It
solves 162 of qcover's 176 problems in 10 s, but the dedicated
coverability tools were never run beside it. Newer tools prune inside
the backward search: QCover by continuous reachability (Blondin et al.,
arXiv 1510.05724), ICover by that and preprocessing, about twice as fast
(Geffroy, Leroux and Sutre, arXiv 1607.05956); BFC is strongest on
coverable instances; FastForward's directed search (arXiv 2010.07912)
beat ICover, LoLA and MIST in its authors' comparison.
- **First, measure:** ICover, BFC and FastForward join the comparison's
  tools (`modules/_provers/`, `bench/TOOLS.md`) on qcover's 176
  problems and LLTP's Petri nets, as programs, licences permitting.
- **Then, if they win:** try QCover's pruning inside `cover.rs`'s
  backward search, and a directed forward search for coverable
  instances, each kept only where the target sets show it wins.
- After step 57, whose rule is that the search does not change.

## A native SAT tier: CaDiCaL behind a feature (2026-11-09)

Step 54s uses `batsat` (pure Rust, MiniSat's class) so that the engines
build for the web page. On SAT Competition instances it is much slower
than CaDiCaL (3 of 6 against 5 in 100 s); on intuit-shaped incremental
runs about 1.5 times CaDiCaL 1.9.5 (`plan/notes/research/sat-rust.md`).
If 54s's measurement shows classical or intuitionistic problems that
users bring stopping at the solver, CaDiCaL (MIT, LRAT natively, a
terminator and limits) can join behind a feature never on for wasm,
through `cadical-sys` (no libclang) behind 54s's solver trait. Its costs:
a C++ build in the flake, one maintainer, and two code paths to test.

## Auto-reverse for calculi given as data (63a, 2026-11-16)

Step 38h's switch (`interactive.invertible`) applies the invertible rules in the linear suite and,
since then, in the ordinary one (`ordinary::Interactive::invert_all`, `ordinary/invert.rs`). Left:
a rule file would say which rules are invertible (an optional key per rule, a wire level); whether
a rule so marked is invertible is the file author's claim.
Source: the 63a and 63b sections of `plan/reports/63-suite-protocol.md`.

## The web module's size: one copy left (63g-c, 2026-11-16; 54x6)

The registry of the operations a workspace may run (87j2) and the
renderers' module of their own (fixup-11) are built. Left:
**`linear::search::prove_goal`** is still compiled per stop type (four
copies, 23 KB raw); its change would be the focused engine's front door,
which runs the target set.

## The kernel crate: ended at the gate (67a, 2026-11-16)

Step 67 ended at its gate: not yet a crate (`notes/kernel-boundary.md`, the inventory, the
boundary a split would follow and its sessions; `reports/67-kernel-crate.md`). The suites are
modules of one crate and nothing else would depend on a kernel; a published crate cannot depend
on an unpublished one, so the kernel would be a third crate on crates.io; `Error`, `Settings`,
the wire level, `Drawable` and the protocol's registry are sums over the suites and stay above
them; and what two suites hold twice is about 1 050 lines of 156 447.

**What reopens it**: a decision to put a suite in a crate of its own that `deduxit` depends on
(for the build time, 20.0 s for the library's dev unit and 3.5 s incremental on 2026-11-16, or
for ownership), or a suite from another repository that must not link the linear suite. A module
per suite for the page is not one: it asks for a cargo feature per suite.

**The list**, what two suites still copy (the arena, the parsers, the sequent's JSON form, the
memory account and the `Limit` built from a `Reason` were made one copy by steps 87c1 and 87g2),
each to be made one copy inside the crate by the step named, none by a session of its own:

| item | where | taken by |
|---|---|---|
| The goal tree's helpers (`subtree`, `postorder`, the graft's renumbering, the reader's history walk), about 60 lines the same text and at most 230 the same algorithm | `linear/proofs/interactive/{expand,terms,replay}.rs`, the ordinary session | the step that gives the ordinary session its term table: free functions over an inference's premises, no generic goal state |
| The checkers' meter and the model checks' memory pre-check | `rules/check.rs`, `modal/model.rs`, `ordinary/model.rs` | the next checker that would write the struct a third time: one in `limits` (87c7 left it to the public `limits::Meter`) |
| The command's and the bindings' per-suite copies (`goals`, `opened`, `Changed`, `session_of`, `written`) | `cli/src/interact/`, `web/src/{calls,ordinary,rules}.rs` | the front ends' own matter, when a fourth session kind is added |

## The modal walk in depth: rows it slows (fixup-10, 2026-11-21)

fixup-10's cache of world keys in K4, KD4 and S4 needs the worlds made in depth, which slows
single small rows up to 29 times while every total falls (its report's measurements), and a valid
KD4 sequent whose rerun's derivation is five times the old one's is refused at work 2·10⁶ where
the old code decided. Two answers, for when a user meets one: a walk that meets a closing sibling
first without breaking the finished parts, or a replay of an unsat entry's proof under a renaming
(it needs other `Trans` steps when the key's boxes sit at other worlds). Source: the fixup-10
section of `plan/reports/fixups.md`.

## A native equality rule in the connection prover (78c, 2026-11-22)

Not built. On a sample of 433 of ILTP's 1 730 problems with equality at
2 s (`bench/comparison/2026-11-22-iltp-equality/`), leanCoP 2.1 proves 134
and nanoCoP 2.0 115 classically, deduxit's connection prover 88; iLeanCoP
1.2 proves 90 and nanoCoP-i 2.0 87 intuitionistically, deduxit's default 32.
All of them decide equality by adding its axioms, and nanoCoP's calculus is
deduxit's, so the gap is the search (restricted backtracking schedules and
strategy portfolios, as 75b found without equality), not the axioms. A
native rule would need a published equality-handling connection calculus to
follow, which no session has read; revisit only once deduxit's prover
closes the gap with the axioms, then measure again. Source: step 78's
report, session 78c.

## The intuitionistic connection prover beside the embedding, with `=` (78c, 2026-11-22)

Not in the library's default. With the equality axioms the intuitionistic
connection prover proves ILTP theorems the embedding does not (36 at 2 s,
the SWV and AGT problems). A share of 2²² steps before the embedding
(`bench/defaults/equality-share-*.csv`) gained those 36 and lost 28 the
embedding proves in milliseconds: the library has no clock, and neither
the prover's steps nor its polled units track its time (63 000 steps or
75 000 units filled 2 s on SYN083+1, where SWV095+1's proof took 2.3
million units in 0.19 s). The way is a race in the command, which has a
clock and threads: the prover on a thread beside the embedding and the
model search (`races_the_embedding`, `prove.rs`), for an intuitionistic
first-order sequent with `=`, the first proof stopping the others, then
the same 1 730 problems before and after (no verdict lost, the time per
row). Source: step 78's report, session 78c.

## For the author, later: SHA-256 object ids (2026-12-05)

The repositories stay on SHA-1. The author asked whether to move once
GitHub offered SHA-256 repositories (public preview since 2026-12-03).
Only a new repository can be SHA-256, and Git can't push or fetch
between the two formats. So a move replays the history into new
repositories, with new commit ids. deduxit, rocq-deduxit and the web
client would move together, since their flake.lock pins fetch each
other. The release tags, the Zenodo DOIs and the commit in each
crates.io package keep naming the old ids.

Look again when all of these hold:
- Nix's flakes read a SHA-256 repository. Today its libgit2 is built
  with SHA-256 off (NixOS/nix#9980, open).
- Cargo supports SHA-256 repositories, `cargo package`'s record of the
  commit included (rust-lang/cargo#14942, open).
- jj pushes to and fetches from a SHA-256 GitHub repository. Since
  0.47.1 it can create one and commit there (jj-vcs/jj#10695); push and
  fetch are unconfirmed.
- GitHub's feature leaves preview, and Pages, the check of signatures,
  Dependabot and Zenodo's GitHub integration are confirmed to work.

What the move would buy is small: Git and GitHub already detect the
known SHA-1 collision attacks.
