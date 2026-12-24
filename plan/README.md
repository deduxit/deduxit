# Proof search: the implementation plan

The steps that take deduxit from "parse, print, serialize" to a proof-search
suite: the algorithms of `proof-search-specifications.md` (the spec) for every
propositional fragment, automatic fragment detection with manual override,
intuitionistic and affine modes, proofs kept in a checkable format, exported
as LaTeX and Typst trees and as Rocq certificates, and a CLI that a human
understands. From step 18 on the plan also covers what a tool used in
practice needs (limits that hold, sensible defaults, a batch mode), a
web front end, a Rocq library of its own, further engines and logics,
and a release.

Each step is one Claude Code session started from one prompt file in this
directory. After each step the plan is reviewed and the later prompts are
amended (see "Review protocol"). `notes/` holds research the prompts rely on.
`reports/` is written by the sessions, one report per step.

## The steps

| # | Step | Prompt | Model | Effort | Depends on |
|---|---|---|---|---|---|
| 1 | Core refactor: fragments, modes, occurrence forest | `01-core-refactor.md` | Fable 5.1 | xhigh | – |
| 2 | Proof terms, the checker, derivations, serialization | `02-proofs.md` | Fable 5.1 | xhigh | 1 |
| 3 | The focused engine for MLL, MLL+units and MALL | `03-focused-engine.md` | Fable 5.1 | xhigh | 2 |
| 4 | Library API and CLI: `prove`, detection, overrides, output | `04-api-and-cli.md` | Opus 5.5 | high | 3 |
| 5 | Proof nets as a representation: structures, correctness, both conversions | `05-proof-nets.md` | Fable 5.1 | xhigh | 4 |
| 6 | Proof-net search for MLL | `06-net-search.md` | Fable 5.1 | xhigh | 5 |
| 7 | Exponentials: MELL and LL, affine mode | `07-exponentials.md` | Fable 5.1 | xhigh | 4 |
| 8 | Intuitionistic mode: ILL fragments, additive fast path | `08-intuitionistic.md` | Fable 5.1 | xhigh | 6, 7 |
| 9 | Interactive proving: partial derivations, rule application, search from a goal | `09-interactive.md` | Fable 5.1 | xhigh | 8 |
| 10 | LaTeX and Typst export of sequents and derivations | `10-latex-typst.md` | Opus 5.5 | xhigh | 9 |
| 11 | SVG export of sequents, derivations and proof nets | `11-svg.md` | Opus 5.5 | xhigh | 9 |
| 12 | Rocq certificates | `12-certificates.md` | Fable 5.1 | high | 10 |
| 13 | Parallel search | `13-parallel.md` | Fable 5.1 | xhigh | 9 |
| 14 | Benchmarks, LLTP input, hard families, and the baseline (taken on the night of 2026-09-30, completed by a supplement on the night of 2026-10-01) | `14-benchmarks.md` | Opus 5.5 | xhigh | 13 |
| 15 | Performance pass on the focused engine, driven by 14's baseline, measured by day through the engines' counters, with a bounded profile-driven pass on constant factors at its end, and in a second session the default atom bias with exponentials | `15-performance.md` | Fable 5.1 | xhigh | 14 |
| 16 | The baseline again, after the pass (taken on the night of 2026-10-02), and the comparison of the two | `16-baseline.md` | Opus 5.5 | xhigh | 15 |
| 17 | Assessment and planning: the state of the repository, the two baselines, every candidate in `later.md`; the author's decisions; then the prompts for the steps from 18 | `17-assessment.md` | Fable 5.1 | xhigh | 16 |
| 18 | The proof check and the derivation within bounds; first the wrong verdict on a JSON sequent with a repeated atom name; the tests also run with debug assertions in the flake | `18-bounded-proofs.md` | Fable 5.1 | xhigh | 17 |
| 19 | The search keeps its time limit: the stops on one thread and on a pool, the net engine's cubes, a bound on `--jobs`, the portfolio removed | `19-time-limits.md` | Fable 5.1 | xhigh | 18 |
| 20 | The search keeps its memory, and the inputs their bounds: a memory bound in bytes with its reason, the forest's and the formula's depth bounded, aborts turned into errors | `20-memory-and-boundaries.md` | Fable 5.1 | xhigh | 19 |
| 21 | The defaults a user meets: the copy bound deepening within a default time limit, one thread first, what "unknown" and "unprovable" say | `21-defaults.md` | Opus 5.5 (planned: Fable 5.1 at high) | xhigh | 20 |
| 22 | Configurable output, no font in LaTeX and Typst, a Typst layout of linlog's own, a compact view (two sessions) | `22-configurable-output.md` | Opus 5.5 | xhigh for the first session, high for the second | 18 |
| 23 | What every session reads, short and true: the core rules split by module, the stale claims of the rules and CLAUDE.md, README's examples run by a check | `23-session-docs.md` | Opus 5.5 | high | 22 |
| 24 | A batch mode, LLTP input for the command, and the draft of the header report | `24-batch.md` | Opus 5.5 | high | 20, 21, 23 |
| 25 | Ordinary logic through its embeddings: the layer | `25-ordinary-logic.md` | Opus 5.5 | high | 21, 24 |
| 26 | The focused engine in order, and the dispatch as a measured table (two sessions, a review between) | `26-focused-engine.md` | Opus 5.5 (Fable's allowance spent) | xhigh, a panel per change of the search | 20, 23 |
| 27 | Horn programs: an engine, coverability, and the coverability suite from practice (two sessions) | `27-horn.md` (finished at the review of 26) | Opus 5.5 (Fable's allowance spent) | xhigh, with the panel | 24, 26 |
| 28 | The audit, and the code in order for the release: the API and data model ready for quantifiers, the command, the harness, the flake and the documents (several sessions: the audit, fixes by area, check rounds) | `28-audit-and-refactor.md` | Opus 5.5; Fable 5.1 for the soundness and readiness lenses, the completeness critic, a judge of the design, the reviewers of soundness and the panel's argument; the other reviewers by lens | high; xhigh for the design and the implementers; stages 0 to 4, each area's session with its check rounds, all started and reviewed by the planning session | 27 |
| 29 | linlog beside the other provers: a feature matrix and benchmarks (a night), and a CI job that reproduces them | `29-comparison.md` (finished at the review of 28) | Opus 5.5 | high | 24, 28 |
| 30 | The tests pruned and CI cached, the memory bound charged, the third baseline (a night), and the first release prepared (three sessions) | `30-baseline-release.md` (finished at the review of 29) | Opus 5.5 | high | 29 |
| 31 | A Rocq library of linlog's own, `linlog` under `rocq/` (three to four sessions) | `31-rocq-library.md` (finished at the review of 30) | Fable 5.1 for the checker's proof, Opus 5.5 for the rest | xhigh for the checker's proof, high for the rest | 28, 30 |
| 32 | Engines for MLL and IMLL: net pruning, the routing feature, essential nets as an engine and as a drawing (two sessions; done 2026-10-18) | `32-mll-engines.md` (finished at the review of 30) | Opus 5.5; the panel's argument on Fable 5.1 | high, with the panel | 26, 30 |
| 33 | The focused engine's cap on the members only a `⊤` can take (R3 of the comparison's gap study; one session; ended by its measurement on 2026-10-19, nothing built) | `33-top-cap.md` (written at the review of 32, 2026-10-18) | Opus 5.5; the panel's argument on Fable 5.1 | high, with the panel | 30 |
| 34 | The web front end: the bindings in the workspace, the client in a repository of its own (a design session and three sessions, a plan of its own; done 2026-10-19, at https://linlog-prover.github.io/) | `34-web.md` (finished at the review of 31), `34-design.md` | Opus 5.5; the design session Fable 5.1 with the author | high | 22, 28, 30 |
| 35 | Cyclic MLL and the Lambek calculus (two sessions; done 2026-10-19) | `35-lambek.md` (finished at the review of 32) | Opus 5.5; the panel's argument on Fable 5.1 | high, with the panel | 32 |
| 36 | Proof nets drawn with their formulas: every subformula occurrence written, as the literature draws nets, the compact drawing an option (one session, and one for the web client; done 2026-10-19) | `36-net-drawings.md` (written 2026-10-19 at the author's word) | Opus 5.5 | high | 35 |
| 37 | The focused inverse method (two sessions; done 2026-10-19), aimed where the comparison's gap study found it needed (R4) | `37-inverse.md` (finished at the review of 35) | Opus 5.5; the panel's argument on Fable 5.1 | high, with the panel | 26, 30, 33 |
| 38 | The web client's polish: touch targets, spacing, consistency, a modern look, ease of use, the engines shown with their references, many more examples (one session, with the `frontend-design` and `education-agent-skills` plugins; 38b to 38d the author's follow-ups, done 2026-10-23; 38e the author's decisions, 38f and 38g a logo for linlog, done 2026-10-23; 38h invertible rules applied automatically, in linlog and on the page, after 39b and before 40; 38i the nets' drawing as the literature draws it, as options, after 38h) | `38-web-polish.md` (written 2026-10-19 at the author's word) | Opus 5.5 | high | 34, 36, 37 |
| 39 | MELL proof nets with exponential boxes (two sessions, done 2026-10-23; 39c intuitionistic MELL nets at the author's word, after 38i) | `39-mell-nets.md` (finished 2026-10-19) | Opus 5.5; the panel's argument on Fable 5.1 | high, with the panel | 28, 34, 36 |
| 40 | The two-sided surface: two-sided sequents in and out, the one-sided form compiled from them with every occurrence's side recorded, every output raised, a round trip; intuitionistic first, then classical with its two-sided view (two sessions, each with a part in the web client; research of prior work first) | `40-ill-surface.md` (written 2026-10-23 at the author's word) | Opus 5.5; a fresh-context reviewer on Opus 5.5 | high | 8, 9, 38 |
| 41 | Cut, and cut elimination on terms and on nets, and both on the web page (four sessions) | `41-cut.md` (finished at the reviews of 39 and 40) | Opus 5.5; the panel's argument on Fable 5.1 | high, with the panel | 31, 39, 40 |
| 42 | First-order linear logic, its last session on the web page (several sessions, a plan of its own) | `42-first-order.md` (finished 2026-10-19, at the review of 37; its note on step 40 added 2026-10-23) | Fable 5.1 for the first session (the plan, quantifiers in the data model); Opus 5.5 for the rest; the panel's argument on Fable 5.1 | high, with the panel | 26, 28, 31, 40 |
| 43 | Practice and Learn from one store of problems (the author, 2026-10-23): the store, and Practice as a place of its own with only provable problems, easy to very hard, by category and at random (43a); then Learn's lessons in D56's sequence and D60's order: lessons 1 to 5, then 6 to 9 (with 39's nets with boxes and 40's two-sided surface), then cut and the quantifiers (four sessions, content in the web client, the education plugins; 43a may run beside 40's linlog session, 43b and 43c beside 41) | `43-learn-lessons.md` (written 2026-10-23 at the author's word, its store and Practice added the same day) | Opus 5.5; a fresh-context reviewer per session | high | 39 (43b, 43c: 40; 43d: 41, 42) |
| 44 | A guide to linlog for AI models: a compact summary of the command and the library by the practices current then (research first), every example run by a test, tried on a small model given nothing else, kept true by every later step (one session, documentation only; after 40, may run beside 41); 44b the manual: README a front page, the reference an mdBook manual on the Pages site, every example still run (the author, 2026-10-29; after 42k and 43d, before 45) | `44-llm-guide.md` (written 2026-10-23 at the author's word) | Opus 5.5; research on Sonnet 5.5; the trial agents Haiku 5.5 and Sonnet 5.5 | high (the sub-agents `medium`) | 40 |
| 45 | The fourth baseline, and the second release, 0.2.0, the bump the closed enums' new variants call for (five sessions: the Rocq library moved to its own repository `linlog-prover/rocq-linlog`, the author's of 2026-10-24; families of linlog's own that grow in size, one per engine's or prover's strength or weakness, with graphs of time against size, the author's of 2026-10-30; the baseline on a night the author gives, the other provers on the new families on a second; then the release prepared, the tag and publication the author's; the Rocq library given a release of its own; after the tags, the library's submission to the Rocq opam repository prepared, and whether to submit linlog and its Rocq library to nixpkgs assessed for the author, and if they say so packaged by nixpkgs' current practice, the pull request the author's, 2026-10-25) | `45-release-0.2.0.md` (written 2026-10-23 at the author's word; finished at the review of the last step before it) | Opus 5.5 | high | every step before it |
| 46 | Research: what to add after 0.2.0, from the literature, the other tools, what users say publicly and `later.md`, ranked, the author choosing; widened by the author on 2026-11-08 to a collection of suites for many kinds of logic (ordinary, natural deduction, resolution, tableaux, modal, cyclic proofs, typed lambda calculi, custom rules), its structure, its unified web front end and the organisation's name; then the prompts of the chosen steps (two sessions with the author between, no code) | `46-research-next.md` (written 2026-10-23 at the author's word) | Fable 5.1 for the research and its synthesis, the sub-agents on Sonnet 5.5; Opus 5.5 for the prompts | high (the sub-agents `medium`) | 45 |
| | **Release 0.3.0: ordinary logic on the page** (D27) | | | | |
| 47 | The measurement before the collection grows: the web module's size, the build's timings, the ratchet, the target sets as the new oracles (one session, by day, timed runs coordinated; may run beside 48) | `47-measurement.md` (complete) | Opus 5.5 | high | 46 |
| 48 | The move to `sequentium` (D26): 48a prepares every URL, `Cargo.toml`'s fields, `CITATION.cff`, the manual, the guide, the flake's inputs, the client, the placeholder site and the opam change, nothing pushed; then the author's acts in order (the organisation created 2026-11-08; the settings; the transfers of `rocq-linlog`, `linlog` renamed `sequentium` and the site renamed `sequentium.github.io`; environments and secrets checked; crates.io's Trusted Publishing; Zenodo; the placeholder repository `linlog-prover/linlog-prover.github.io`); 48b the remotes, the push order, every old address checked; then the author's opam pull request (two sessions with the author between) | `48-sequentium.md` (complete) | Opus 5.5; a fresh-context reviewer on Opus 5.5 | high | 46 |
| 49 | Ordinary logic step by step: a native goal state of LK and LJ, the ordinary JSON forms, `interact` with the ordinary logics, the bindings, and on the page the suite registry with the Ordinary segment switched on (three sessions, the third in the client) | `49-ordinary-interactive.md` (complete; the facts of 47 and 48 added at their review) | Opus 5.5; a fresh-context reviewer on Opus 5.5 | high | 47, 48 |
| 50 | Proofs read back as lambda-terms: ILL proofs as linear terms, LJ derivations as simply typed terms, printed, exported and on the page (two sessions, the second in the client) | `50-lambda-terms.md` (complete) | Opus 5.5; research on Sonnet 5.5; a fresh-context reviewer on Opus 5.5 | high (research `medium`) | 49 |
| 51 | Decision 8's first step (D31): the one-sided and state-equation refutations checked by `Disproof::check` and certified by lemmas of the Rocq library, `linlog check` reading a disproof, the comparison crediting checked refutations (two sessions, the first in `rocq-linlog`) | `51-certified-refutations.md` (complete) | Opus 5.5 (Fable 5.1 at `xhigh` only if Opus visibly falls short on a proof); the panel's argument on Fable 5.1 | high, with the panel | 47, 48 |
| 52 | Dispatch rows for the inverse method where it wins (`wide-m1`, classical `chain`, affine `pigeonhole`), earned by measurement (D19); the harness's reason read in the right order first (one session, by day) | `52-inverse-dispatch.md` (complete; 47's figures added at its review) | Opus 5.5; a fresh-context reviewer on Opus 5.5 | high | 47 |
| 53 | The release of 0.3.0, the first from `deduxit`: 53m a mark for the collection, drawn for `sequentium` (the design on Fable 5.1, the author choosing, then its placement; added 2026-11-08), 53a the small defects of `later.md` a first user meets, 53b the release prepared, the tag, crates.io, the GitHub release and Zenodo the author's, the chain after the move proved (two sessions) | `53-release-0.3.0.md` (complete; what 47 to 52 leave added at their reviews) | Opus 5.5; Fable 5.1 with an Opus 5.5 partner for 53m's design | high | 47, 48, 49, 50, 51, 52 |
| | **Release 0.4.0: intuitionistic logic decided, with Kripke countermodels, tableaux and truth tables** (D27) | | | | |
| 54 | A native engine on Dyckhoff's LJT for intuitionistic and minimal logic, always terminating, its proofs checked as LJ, the default where it wins (two sessions) | `54-ljt-engine.md` (finished at the review of 53) | Opus 5.5; the panel's argument on Fable 5.1 | high, with the panel | 53 |
| 54w | Every text a person reads rewritten to the author's standing rules (`.claude/rules/writing.md`): a usability review first (its API changes asked of the author), then the web client and the Rocq library beside 54, then README, the manual, the help and the doc comments after 54b, each after the 54u session whose changes it documents | `54w-text.md` | Opus 5.5 | high, with a fresh reviewer per session | 53 |
| 54s | SAT-based engines: intuitionistic and minimal logic by intuitR's algorithm (SAT modulo intuitionistic implications, with restarts), its Kripke models for step 55, "valid" a checked LJ derivation; classical logic by CDCL with LRAT proofs checked by deduxit's own checker; the defaults by measurement, intuitR and intuit run beside deduxit (three sessions; the author, 2026-11-09) | `54s-sat-engines.md` | Opus 5.5; the panel's argument on Fable 5.2 | high, with the panel | 54b |
| 54u | The usability review's accepted changes (the author, 2026-11-09): the library's additions (Q1–Q4), the command's hints, refutations by side, `interact`'s guidance and a short `-h` (Q6, Q8–Q10), the page's prover and its Learn, Practice and Export (W1–W3, W5–W15), checking a certificate in one command (Q11) (five sessions, two in the client) | `54u-usability.md` | Opus 5.5 | high, with a fresh reviewer per session | 54b, 54w-a |
| 55 | Kripke countermodels as a shared, checked output kind, extracted from 54's search, drawn, on the page, and certified by a lemma of the Rocq library; first, ordinary logic in one call and one JSON shape (Q5, Q12) (four sessions) | `55-kripke-countermodels.md` (finished at the review of 54) | Opus 5.5 (Fable 5.2 at `high` only if Opus visibly falls short on the proof); the panel's argument on Fable 5.2 | high, with the panel | 54, 54s |
| 56 | Classical tableaux as a view of the LK read-back with countermodels from open branches, and truth tables, in the command and as methods on the page (two to three sessions) | `56-tableaux-truth-tables.md` (finished at the review of 55) | Opus 5.5; a fresh-context reviewer on Fable 5.2 | high (the reviewer `medium`) | 49, 55 |
| 57 | A checked basis for the Horn engine's non-coverability in affine mode (one to two sessions) | `57-basis-certificate.md` (finished at the review of 53) | Opus 5.5; the panel's argument on Fable 5.2 | high, with the panel | 53 |
| 58 | Maintenance and decision 8's second step (D31): the MSRV and cadence policy, an advisory check, a wasm feature baseline, a budget, Clippy and tests on 32 bits for the bindings, Kani harnesses for the checker's integers, the client's accessibility audit (two sessions) | `58-maintenance.md` (finished at the review of 53) | Opus 5.5; a fresh-context reviewer on Fable 5.2 | high (the reviewer `medium`) | 53 |
| 59 | The release of 0.4.0 (one session) | `59-release-0.4.0.md` (finished at the review of 58) | Opus 5.5 | high | 54, 55, 56, 57, 58 |
| | **Release 0.5.0: custom rules and natural deduction** (D27) | | | | |
| 60 | Rules as data, a generic derivation carrying discharge links, scope trees, literal closure and labels, and its checker by matching; LK, LJ and the linear calculus as rule files (two to three sessions) | `60-rule-schemas.md` (finished at the review of 59) | Fable 5.2 for the first session (the rule language and the derivation type), Opus 5.5 for the rest; the panel's argument on Fable 5.2 | high, with the panel | 59 |
| 61 | Building derivations with custom rules in the command and on the page, every verdict "valid in the calculus given"; the manual's chapter on theories as hypotheses (two to three sessions) | `61-custom-rules-interactive.md` (finished at the review of 60) | Opus 5.5; a fresh-context reviewer on Fable 5.2 | high (the reviewer `medium`) | 60 |
| 62 | Natural deduction for ordinary logic in Gentzen's and Fitch's styles, on the generic derivation, rule sets as files, the Fitch view on the page (four to six sessions) | `62-natural-deduction.md` (finished at the review of 61) | Opus 5.5; a fresh-context reviewer on Fable 5.2 | high (the reviewer `medium`) | 61 |
| 63 | The suites' written protocol with a JSON Schema, each suite's artifacts (what it consumes and produces) and operations named in it so that the workspace graph of 63g takes every later suite without work of its own (the author, 2026-11-15), the module question against 47's figures, Learn and Practice keyed by suite with the ordinary suite's content (two to three sessions) | `63-suite-protocol.md` (finished at the review of 62c, 2026-11-16) | Opus 5.5; a fresh-context reviewer per content session | high | 47, 62 |
| 63t | Transformations of ordinary logic (the author, 2026-11-15): the negative translations of classical into intuitionistic and minimal logic (Kolmogorov's, Gödel and Gentzen's, Kuroda's, and Glivenko's theorem for propositional logic), each checked by deciding the sequent and its translation and comparing; Craig interpolants read off derivations of LK and LJ (Maehara's method), checked by proving both halves and comparing the atoms; in the command, the library, the bindings and on the page, every step shown (two to three sessions) | `63t-translations.md` (written 2026-11-15) | Opus 5.5; a fresh-context reviewer on Fable 5.2 | high (the reviewer `medium`) | 55, 56, 59 |
| 63g | The workspace graph (the author, 2026-11-15: "I want the different features to interact with each other seamlessly", and "make sure that it will not be overwhelming for users"): artifacts as immutable nodes (sequents in any logic, outcomes, countermodels, certificates, drawings), operations as edges with their parameters (decide, transform, translate, embed); a change upstream marks what follows stale and runs it again, results cached by their inputs and the limits they ran under (a time limit's "unknown" says so); undo and redo over a log of the graph's edits, apart from a proof's own step undo; the relations an edge promises checked and shown (a translation's verdicts agree, CNF is equivalent, Tseitin equisatisfiable); a library type with its JSON form, the command's workspace file, the bindings, the page, a workspace shared as a link. **Not overwhelming** (fixed): one sequent looks and works exactly as it does without the graph; the graph appears only when a user branches (transforms, translates or duplicates), as a list of cards with arrows; the node canvas is a second view the user opens; Learn's lessons start without it; the page's design is reviewed against the education skills' cognitive-load analysis, and a first-time task is tried in a browser before the step ends. **The design is a panel's** (the author, 2026-11-15): several agents propose and criticise the data model and the interaction independently, one of them on Fable 5.2, using the education-agent-skills plugin (cognitive-load-analyser, worked-example-fading-designer, explicit-instruction-sequence-builder, ai-feedback-design-principles, udl-barrier-anticipator) and the frontend-design plugin, the session merging their proposals and saying which it took and why (three to four sessions, one in the client) | `63g-workspace-graph.md` (written 2026-11-16; 63g-a, the design, runs beside 62d and before 63a) | Fable 5.2 for the first session (the graph's data model, its edit log and its interaction design), Opus 5.5 for the rest; a fresh-context reviewer on Fable 5.2 per session | high (the reviewer `medium`) | 63, 63t |
| 64 | The release of 0.5.0 (one session) | `64-release-0.5.0.md` (finished at the review of 63) | Opus 5.5 | high | 60, 61, 62, 63, 63t, 63g |
| | **Release 0.6.0: modal logics K to S5** (D27) | | | | |
| 65 | Modal logics K, T, K4, S4 and S5 decided, every "not valid" a checked Kripke countermodel against the frame conditions, drawn, on the page; the second non-embedded suite (three to four sessions) | `65-modal-logics.md` (finished at the review of 64) | Fable 5.2 for the first session (the modal arena and systems), Opus 5.5 for the rest; the panel's argument on Fable 5.2 | high, with the panel | 55, 64 |
| 66 | The labelled modal calculus step by step on the generic derivation, and its soundness proved in Rocq (five sessions) | `66-labelled-modal.md` (finished at the review of 65) | Opus 5.5; Fable 5.2 for the Rocq proof; a fresh-context reviewer on Fable 5.2 (on Opus 5.5 for the proof's sessions) | high (the reviewer `medium`) | 60, 61, 65 |
| 67 | The kernel crate, extracted only from what at least two suites copied, unpublished at 0.0.0, deduxit's paths kept (D25; three to five sessions, or one that ends at the gate) | `67-kernel-crate.md` (ended at the gate, 2026-11-16: no crate yet, the list in `later.md`) | Fable 5.2 for the first session (the inventory and the boundary), Opus 5.5 for the extraction | high | 47, 65, 66 |
| 68 | Tools for teachers: a Kripke model editor, a checker for students' tableaux, course packs with a checkable handed-in link, a print stylesheet (three sessions) | `68-teaching-tools.md` (finished at the review of 67) | Opus 5.5; a fresh-context reviewer per client session | high | 56, 63, 65, 67 |
| 69 | The release of 0.6.0 (one session) | `69-release-0.6.0.md` (finished at the review of 68) | Opus 5.5 | high | 65, 66, 67, 68 |
| | **Release 0.7.0: resolution and the simply typed lambda calculus** (D27) | | | | |
| 70 | Propositional normal forms and resolution at teaching scale: NNF, CNF and DNF by distribution (equivalent, under a size bound that refuses) and CNF by Tseitin's and Plaisted and Greenbaum's encodings (equisatisfiable), every rewrite shown and the result checked, equivalence by the SAT engine and equisatisfiability through the definitions (the author, 2026-11-15); then resolution: refutations drawn as graphs, DPLL traced, a refutation checker, an outside proof read only through an allowed licence (three to four sessions) | `70-resolution.md` (finished at the review of 69) | Opus 5.5; the panel's argument on Fable 5.2 | high, with the panel | 63, 69 |
| 71 | The simply typed lambda calculus: typing derivations checked and built, the linear terms of 50 checked, inhabitation enumerated and counted within a bound (three to four sessions) | `71-typed-lambda.md` (finished at the review of 69) | Fable 5.2 for the first session (the term model), Opus 5.5 for the rest; the panel's argument on Fable 5.2 | high, with the panel | 50, 69 |
| 72 | Problems with verified answers for evaluating models, and a one-call grading mode (one to two sessions) | `72-model-dataset.md` (finished at the review of 69) | Opus 5.5; research on Sonnet 5.5 | high (research `high`) | 69 |
| 73 | The release of 0.7.0, its report the state of every item kept for after it (one session) | `73-release-0.7.0.md` (finished at the review of 72) | Opus 5.5 | high | 70, 71, 72 |
| | **Release 0.8.0: first-order ordinary logic** (the author, 2026-11-15) | | | | |
| 74 | First-order ordinary logic, its language and calculi: terms, predicates and quantifiers on step 42's arena and unifier; TPTP `fof` with quantifiers and ILTP's first-order problems read; LK, LJ and LM with the quantifier rules, their checker, step by step in the command and the bindings (witnesses and eigenvariables as the linear session chooses them), exports and Rocq certificates of derivations (three to four sessions) | `74-first-order-ordinary.md` (written at the review of 73) | Fable 5.2 for the first session (the language and the calculi's data model), Opus 5.5 for the rest; the panel's argument on Fable 5.2 | high, with the panel | 42, 55, 60, 73 |
| 75 | Proof search at first order, a semi-decision with "unknown" at a bound: classical logic through first-order affine MALL's engines and natively by a connection or free-variable tableau prover (the leanCoP family), intuitionistic logic through first-order ILL and natively by a prefixed connection calculus (the nanoCoP family); decidable fragments recognised and decided (monadic, Bernays and Schönfinkel's class); every proof read back to LK or LJ and checked; ILTP's first-order problems and a TPTP subset measured beside iLeanCoP and nanoCoP (three to four sessions) | `75-first-order-search.md` (written at the review of 74) | Opus 5.5; the panel's argument on Fable 5.2 | high, with the panel | 74 |
| 76 | Countermodels at first order: finite models of classical logic found through the SAT engine (MACE's method) and finite Kripke models with growing domains for intuitionistic and minimal logic, each checked against the sequent, drawn, and certified by lemmas of the Rocq library; "not valid" where a finite model shows it, "unknown" where none is found within the bound (two to three sessions) | `76-first-order-countermodels.md` (written at the review of 75) | Opus 5.5 (Fable 5.2 at `high` for the Rocq lemma only if Opus visibly falls short); the panel's argument on Fable 5.2 | high, with the panel | 55, 75 |
| 77 | Transformations at first order, each checked: prenex form and its inverse (miniscoping), Skolemization and Herbrandization (equisatisfiable, the certificate covering it), clausal form, Herbrand's theorem with the ground instances found by the SAT engine as a certificate, the negative translations at first order (Kuroda's and Gödel and Gentzen's, and the formula on which Glivenko's theorem fails), Craig interpolants of LK and LJ at first order; in the command, the library and on the page, every step shown (two to three sessions) | `77-first-order-transformations.md` (written 2026-11-22, beside 76) | Opus 5.5; a fresh-context reviewer on Fable 5.2 | high (the reviewer `medium`) | 63t, 70, 74, 75 (76b for Glivenko's failure only) |
| 78 | Equality and first-order resolution: `=` as axioms in the image first, and a native rule only where measurement asks for it (more-logics-1); resolution with unification step by step, factoring and a refutation checker at teaching scale (resolution-2); TPTP `cnf` input and SZS status lines (resolution-4, interop-5) (three to four sessions) | `78-equality-resolution.md` (written 2026-11-22, beside 76 and 77) | Opus 5.5; the panel's argument on Fable 5.2 | high, with the panel | 70, 75 (77a's clausal form for resolution only) |
| 79 | The page rebuilt to the author's redesign (`design/redesign.md` in the client), first order on it: the frame, proving by hand, first order, the other views, export, packs and settings (five sessions, 79a to 79e, in the client; 79c adds a bindings call); Learn and Practice wait for a later step | `79-page-redesign.md` (written 2026-11-25 from the settled redesign) | Opus 5.5; `fresh-reviewer` per session | high | 63, 76, 77, the redesign |
| 80 | The release of 0.8.0 (one session) | `80-release-0.8.0.md` (written 2026-11-23, at the review of 78) | Opus 5.5 | high | 74, 75, 76, 77, 78 (79 after 0.8.0: the author holds the website) |
| 81 | Every candidate rule with its reason, in every suite, and a step's term written out; the page's popover and an ordinary replay take them (one session, deduxit then the client) | `81-interactive-api.md` (written 2026-11-26, at the author's review of 79) | Opus 5.5; `fresh-reviewer` | high | 79 |
| 82 | A first-order goal closed by proof search with a checked derivation, or refuted by a finite countermodel, in the goal state; the page proves first-order goals (one session) | `82-first-order-close.md` (written 2026-11-26) | Opus 5.5; `fresh-reviewer` | high | 75, 76, 79, 81 (the same files) |
| 83 | Natural deduction proofs found through cut-free sequent proofs translated and checked; natural deduction's goal menu whole on the page (one session) | `83-natural-deduction-search.md` (written 2026-11-26) | Opus 5.5; `fresh-reviewer` | high | 79, 82 (the same files) |
| 84 | Untyped lambda calculi beside the typed ones, a β stepper and principal types; the page's "Untyped" active (one session) | `84-untyped-lambda.md` (written 2026-11-26) | Opus 5.5; `fresh-reviewer` | high | 71, 79 (its client part after 83's) |
| 85 | System F, Church style: types with `∀`, terms with type abstraction and application, type checking in the unrestricted, linear and affine calculi, the typing derivation drawn and exported, type β in the stepper; no inference (one session) | `85-system-f.md` (written 2026-11-26, at the author's word) | Opus 5.5; `fresh-reviewer` | high | 84 |
| | **Release 0.9.0: the libraries audited and refactored** (the author, 2026-11-27) | | | | |
| 86 | The audit: quality criteria from their sources, baselines, an API consumer test, a workflow of finders and verifiers over nine areas and five dimensions, the findings ranked and one API proposal for the author's sign-off, the refactor planned (one session leading a workflow) | `86-audit-refactor.md` (written 2026-11-27) | Fable 5.2 leading; finders Opus 5.5, the architecture reader Fable 5.2, verifiers the other model, inventories Sonnet 5.5 | high (verifiers of Opus findings medium) | 85 for phase B (phase A beside 82 to 85) |
| 87 | The refactor, behaviour-preserving first, by area (sessions 87a, 87b, …) | `87-refactor.md` (written at phase C of 86) | Opus 5.5; `fresh-reviewer`, the panel on checkers, searches and certificates | high | 86 and the author's sign-off of the API proposal |
| 88 | The release of 0.9.0 (one session) | `88-release-0.9.0.md` (written at the review of 87) | Opus 5.5 | high | 87 |

A step has a whole number, one prompt file named after it, one report
under `reports/` with the same name, and as many sessions as it takes to
finish (step 14 took two). Steps 18 to 37 were planned by step 17 from
its assessment (`reports/17-assessment.md`) and the author's answers to
it, and the steps after 22 were put in a new order and renumbered to 38
on 2026-10-03 (D23; that day's Status entry maps the old numbers); a prompt marked "finished at the review of N" says what is fixed and
is completed by the planning session when it reviews step N, as the
performance pass's was. `later.md` keeps the sketches the prompts point
at, what is deferred or dropped with the reason, and the follow-up
lists, each entry assigned to the step that takes it. Until 2026-09-30 some
labels carried letters and primes; the Status log and the reports keep
the labels they were written with, which map as follows: 14b is step 15
and 14c step 16; 15a to 15i are the candidates of `later.md` by name
(15a MELL nets with boxes, 15b essential nets, 15b' net-engine pruning,
15c the inverse method, 15d Petri nets, 15e Lambek, 15f MALL nets, 15g
the web front end, 15h configurable output, 15i second certificate
kernels); and 15a', 15a'', 15g', 15g'', 15j and 15k are its follow-up
lists (the focused engine, intuitionistic mode, interactive proving, the
exports, parallel search, the benchmarks).

Steps 5–6 and 7 are independent of each other; 10, 11 and 13 are
independent of each other; 22 is independent of 19 to 21; 31 and 32 ran
side by side, as did 33 and 34, 35 and 34, and 36 and 37. Everything
else is in order.

The steps from 47 are the roadmap step 46 set from the author's
decisions of 2026-11-08 (D24 to D32), grouped by the release each
leads to. Within a release the table's dependencies are the order:
47 and 48 may run side by side, as may 51 and 52 after them (each in
other files), 57 and 58 beside 54 to 56, and 72 beside 70 and 71; a
step that touches the web client waits for the one before it that does.
The Rocq library's opam pull request is the author's, after step 48's
second session has checked the move. Decision 8's verification (D31)
is steps 51 (certified refutations) and 58 (Kani), with 55 and 57
adding certificates of their own kind; its third part, deductive
verification of the checker, waits in `later.md` for the checker's
refactoring, as do the research items of D30 and every candidate the
roadmap does not take (`later.md`, "Where each candidate went
(2026-11-08)"), for the step after 73 that the author starts.

On 2026-10-19 the steps from 32 on were renumbered in the order they
ran and will run (the author's request; that day's Status entry maps
the old numbers). The Status log, the decisions' text, the reports and
the notes keep the numbers they were written with; the step table, the
prompts of the steps not yet run, `later.md`'s assignments, the
handoff, the rules files and the file names carry the new ones.

### Why these models and efforts

Checked against the model docs on 2026-09-29
(platform.claude.com/docs/en/about-claude/models/overview and
…/choosing-a-model). The current lineup: Claude Fable 5.1 (`claude-fable-5-1`,
$10/$50 per MTok, "for demanding reasoning and long-horizon agentic work",
default effort `high`), Claude Opus 5.5 (`claude-opus-5-5`, $4/$20, "for
long-running agentic coding", recommended starting point for most workloads,
default effort `medium`), Claude Sonnet 5.5 (`claude-sonnet-5-5`, $2/$10) and
Haiku 4.5. Effort levels are `low`, `medium`, `high`, `xhigh`, `max`; the docs
say `xhigh` is the best setting for most coding and agentic work, and to move
from Opus 5.5 to Fable 5.1 when a task's demands on reasoning or horizon exceed
what Opus at `xhigh`/`max` delivers.

- **Fable 5.1 at `xhigh`** for every step whose correctness is subtle and
  whose mistakes propagate: the data model (1), the checker that anchors
  soundness (2), proof nets and their criterion (5), each search engine
  (3, 6, 7, 8), the interactive state with its translation back to terms
  (9) and the parallel runtime (13). `max` is the knob to turn if a
  step's review finds reasoning gaps; it was not chosen up front because it
  costs more on every turn.
- **Fable 5.1 at `high`** for the certificate step (12): a long,
  research-heavy session (Rocq, NanoYalla, nix) rather than a deep
  algorithmic one.
- **Opus 5.5** for plumbing and user-facing work (4, 10, 11, 14): clap,
  output formats, emitters, SVG layout and a benchmark harness. Step 4 ran
  at `high`; 10, 11 and 14 run at `xhigh` (see the re-evaluation below).
  Sonnet 5.5 at `xhigh` is the cheaper alternative for 10, 11 and 14 if
  cost matters more than a first-pass finish.

Re-evaluated on 2026-09-29 after step 8, against the same docs (the lineup
and prices are unchanged). What eight steps showed: every Fable 5.1
`xhigh` step delivered its engine or representation with a fresh-context
reviewer and differential tests in the tens of thousands, and the reviews
found nothing that would call for `max`; the one failure was step 7's
first attempt exceeding the output limit, which the settings and
`conduct.md` now prevent; step 4 on Opus 5.5 at `high` delivered the
plumbing as asked. The remaining Fable steps keep their settings: 9's
translation from the standard calculus back to terms and its rule
validation are checker-grade, 13's shared memo under concurrency and step 15's
prunes are soundness work, and 12 stays at `high` because its difficulty
is research and packaging, which Rocq itself verifies. The Opus steps move
from `high` to `xhigh`: the docs name `xhigh` the best setting for coding
and agentic work, the price difference on Opus is small next to a Fable
turn, and 10 and 11 have exactly the kind of detail (package syntax
checked against manuals, XML escaping, arc layout) where more effort on a
cheaper model pays. Nothing moves to Sonnet: the savings are minor against
the cost of a step that has to be redone.

Re-evaluated on 2026-10-03, at the review of step 21, against the docs of
the day (the models overview, choosing a model, the effort page, Claude
Code's model configuration), Anthropic's help pages on plan limits,
Artificial Analysis's index and practitioners' reports. The lineup: Fable
5.1 ($10/$50, default effort `high`), Opus 5.5 (released 2026-09-22,
$4/$20, default `medium`), Sonnet 5.5 (2026-09-28, $2/$10; Sonnet 5 is a
legacy model), Haiku 4.5 (knowledge to February 2025, possibly retired
from 2026-10-15). The author runs every session off a Max 20x plan, so
the quota binds and not the price: Fable may use at most half of the
weekly limit and uses it faster than the other models (no ratio is
published; by API cost, two to three times Opus per task). The
evidence: effort above `high` buys little (Fable 5.1 scores 51 at
`high` and 53 at `xhigh` on Artificial Analysis's index for about twice
the tokens; Opus 5.5 gains 1.4 points at `xhigh` on Anthropic's own
SWE-bench Pro subset for 2.5 times the cost), and at `max` Opus and
Sonnet were seen spending their whole output on one answer; Fable led
on hard correctness tasks in independent tests and was seen deleting a
delay to make a flaky test pass; Opus 5.5 finds a different mix of bugs
than Fable. So from step 22's second session on: Fable 5.1 at `high` for
the soundness-critical steps, Opus 5.5 at `high` for the rest, `xhigh`
only for the Rocq library's proof of the checker and for a session that
is visibly stuck, never `max`, and no Haiku. A change of the search is
reviewed by a panel of three agents of different models, each trying to
refute it in one way (step 26's prompt), which costs less than a whole
session at `xhigh` and catches what one reviewer misses; step 28's
audit picks its reviewers by lens. `conduct.md` forbids weakening a test
to make it pass.

Re-evaluated on 2026-10-04, at the review of step 25: Fable's half of
the weekly allowance was spent, and the author asked for the steps
before 28 on Opus at most, accepting more tokens. Read that day:
Anthropic's "Choosing a model", the effort page and "Prompting Claude
Opus 5.5" (platform.claude.com/docs/en/…), Claude Code's model
configuration (code.claude.com/docs/en/model-config), Artificial
Analysis's article on Opus 5.5, CodeRabbit's and Snorkel's evaluations
of it, Simon Willison's post of 2026-09-22, Kim et al., "Correlated
Errors in Large Language Models" (ICML 2025), and Panickssery, Bowman
and Feng, "LLM Evaluators Recognize and Favor Their Own Generations"
(NeurIPS 2024). What they say:

- The docs' path is Opus 5.5 first, raised to `xhigh` or `max`, and
  Fable 5.1 only where those still fall short on demanding reasoning or
  long horizons. `xhigh` is for agentic coding of more than half an hour
  with budgets in the millions of tokens; Opus 5.5 thinks more per turn
  there than Opus 5 did, and the docs set `max_tokens` to 128 000 for it
  (the repository's settings do).
- Opus 5.5 is level with Fable 5.1 or ahead on the published measures:
  Terminal-Bench 4.0 66.4 % against 55.8 % (Anthropic), the Artificial
  Analysis index 56 at `xhigh` and 58 at `max`, the top score measured,
  and Snorkel's coding set 68 % against 49 %. Fable keeps an edge on the
  hardest reasoning: Anthropic's pairing of Opus 5.5 at `high` with Fable
  as an advisor gained 1.7 points on SWE-bench Pro for 2.1 times the
  cost, about what more effort buys.
- `max` overthinks. Claude Code's docs say so; Opus 5.5 at `max` spent
  all 128 000 output tokens on one answer in Willison's test and
  averages about 119 000 per task on Artificial Analysis's index; a turn
  that reaches the limit is lost.
- A reviewer at higher effort finds more of the hard defects at lower
  precision: CodeRabbit's Opus 5.5 at `max` caught 10 of 13 hard cases
  against 8 at its standard setting, at 52 % precision against 67 %.
- Models of one developer err alike, more than models of different
  developers (Kim et al.), and a model judges its own output more kindly
  (Panickssery et al.). A panel of Anthropic models gets its
  independence from its methods, not from its members.

So steps 26 and 27 run on Opus 5.5 at `xhigh`, never `max`. Step 26 is
split into two sessions with a review between, so that the reference
prover is checked before it judges the engine. The panel's argument
read moves from Fable 5.1 at `high` to Opus 5.5 at `xhigh`. Every
panelist starts in a fresh context without the session's reasoning,
derives the invariant before reading the argument, and backs a
refutation with a witness the session reproduces. A second reference
prover, written fresh once per session that changes the search, runs
beside the committed one. In a workflow the third member is named by
the alias `sonnet`, which step 26's panels showed Claude Code resolving
to Sonnet 5 (`claude-sonnet-5`); on the author's word the repository's
`.claude/settings.json` maps it to Sonnet 5.5 since (the author updates
Claude Code to a version whose catalog has it).

From step 28 Fable may be used again, and the author asked that no
tokens be wasted. Fable weighs about twice Opus against the allowance,
and its edge is the hardest reasoning, so it goes where that reasoning
decides and its context is small, as Anthropic's advisor pattern places
it: the panel's argument read (Fable 5.1 at `high` again from step 28),
the audit's soundness lens, the judge of the API note's three drafts,
and the Rocq library's proof of the checker (Fable 5.1 at `xhigh`, the
one session where a stuck model costs most and the kernel checks the
result). Every other session runs on Opus 5.5 at `high`, the engine
steps 39 to 41 included, where the panel and the references carry the
assurance; `xhigh` is for a session that is visibly stuck, and `max`
for none. The step 28 session on the search moves from Fable to Opus
for the same reason.

Re-evaluated for step 28 on 2026-10-05, when the author asked for the
audit and refactor to be thorough, designed for every later step, and
paid for with more of the quota. Read that day, beside the sources
above: Claude Code's "Best practices" and "Orchestrate subagents at
scale with dynamic workflows" (code.claude.com/docs/en/best-practices,
…/workflows), "Prompting Claude Fable 5.1", Anthropic's "When to use
multi-agent systems (and when not to)" (2026-01-23) and "How we made
claude.ai 3x faster in two weeks" (2026-09-23), the Rust API Guidelines
checklist (rust-lang.github.io/api-guidelines), and Google's API
Improvement Proposals (google.aip.dev). What they say, and what step 28
takes from each:

- **Agents for reading and judging, one implementer for coupled
  work.** Multi-agent setups pay where work splits into independent
  strands (an audit, a review, a verification) and cost three to ten
  times the tokens where it does not; planning, implementing and testing
  one change share too much context to split. So the audit, the design's
  drafts and judges and the check rounds are workflows, and each area of
  fixes has one implementer with reviewers beside it.
- **A check the session can run, and a fresh context to refute.** The
  docs' first advice is a deterministic gate (a test, a script, a Stop
  hook or a `/goal` condition) and a reviewer that sees only the diff
  and the criteria. They warn that a reviewer asked for gaps reports
  some where the work is sound, so findings must break a criterion or a
  requirement, and taste is listed apart. Step 28's stage 0 builds the
  gate, a behaviour lock (characterization tests) and evidence no
  reviewer supplies: mutation testing and fuzzing.
- **Measure first, then ratchet.** The claude.ai sprint made measurement
  the scarce step, used instruction counts as the deterministic proxy
  after proving that lowering them lowered wall-clock time, wrote tests
  before every optimisation, kept wins with ceilings a daily job only
  lowered, scoped each thread to one journey, and let a human rule when
  a gain cost more code than it was worth. Step 28's efficiency area
  works the same way, on callgrind counts that stage 0 validates.
- **Standards over taste.** The Rust API Guidelines checklist is the
  canonical review list for a Rust library's surface. Google's AIPs are
  written for resource-oriented network APIs; only their rules for a
  data format apply to linlog's JSON wire forms (AIP-180 compatibility,
  AIP-126 enumerations, AIP-193 errors, AIP-140 field names, AIP-151 for
  a long call a client watches and cancels), and the audit cites them
  for those alone.
- **Models.** The workflows mix Fable 5.1, Opus 5.5 and Sonnet 5.5
  so that a finding is cross-examined by another model, Fable where the
  hardest reasoning decides (the soundness and readiness lenses, the
  completeness critic, a design judge, the soundness reviewers, the
  panel's argument); the design and the implementers run on Opus 5.5 at
  `xhigh`, the level the docs name for agentic coding of more than half
  an hour; nothing at `max`. Fable's prompting guide adds two
  instructions the prompts of autonomous sessions carry: finish the
  whole task rather than announce the next step, and keep changes to
  what the request needs.

Re-evaluated for how step 28 runs on 2026-10-08, when the author asked
to start nothing and answer nothing directly: the planning session runs
the step and reports in plain words, and the author steers through it.
Read that day: Anthropic's "Effective harnesses for long-running agents"
(2025-11-26), "Effective context engineering for AI agents"
(2025-09-29) and "Harness design for long-running apps" (2026-03-24);
the Claude prompting best practices and the Opus 5.5 and Fable 5 guides
(platform.claude.com); Claude Code's docs on cross-session messaging,
compaction, permission modes, usage limits and workflows; Chroma's
"Context Rot" (2025-07-14), Factory's evaluation of compaction
(2025-12-16), Chen's "Governance Decay" (arXiv 2606.22528, a preprint),
Cursor's posts on long-running agents (2026-01 and 02), and OpenAI's on
long-horizon Codex runs (2026-02-23). What step 28 takes from them:

- **A fresh context per unit of work, not one context compacted for
  days.** The vendor guidance and the measurements agree: quality falls
  as a context grows, compaction loses which files changed and why a
  decision was taken, and a constraint is broken after a compaction
  unless it survives the summary. So each stage and each area of fixes
  stays a session of its own, and the planning session starts them one
  after another with a note of where to start; the state lives in the
  report's checklist, the prompt file and the jj log, and CLAUDE.md's
  "Compact instructions" pin what a compaction must keep.
- **A supervisor that reviews between sessions and relays.** The
  planning session reviews each session before it starts the next, as
  it reviewed every step (the checks it runs, its own target set,
  probes and planted faults, not only reading, since a reviewer of the
  same model shares its errors), and reaches a running session through
  Claude Code's cross-session messages. A relayed message is not the
  author's consent to an action, so the prompts carry the decisions and
  the messages carry findings and the author's answers.
- **Reports grounded in evidence.** Every claim of progress names its
  commit, file or command result and says what was skipped or is
  unverified, which Anthropic's guide reports nearly eliminated
  fabricated status reports; the report to the author leads with the
  outcome and what is needed from them.
- **The usual guards of an unattended run.** A checklist and a nudge
  that names the open items when a session stops early, at most two
  before the author hears of it; the session waits out a usage limit on
  its own (Claude Code 2.1.234 and later); Claude Code at 2.1.293 or
  later, which fixed a compaction that took the last actions before it
  for done.

Re-evaluated on 2026-10-18, at the review of step 31c, at the author's
request, for the steps left (31d, 35b, 39, 32, 33, 36, 34, 37, 38) and for
how they are orchestrated. Read that day: Claude Code's pages on `/goal`,
scheduled tasks and `/loop`, sub-agents, agent teams, workflows, model
configuration, context and memory, cross-session messaging and its best
practices (code.claude.com/docs/en/…); the models overview, the effort
page and the prompting guides for Opus 5.5, Sonnet 5.5 and Fable 5.1
(platform.claude.com/docs/en/…); Anthropic's "How we built our
multi-agent research system" (2025-06-13), "Building effective agents"
(2024-12-19), "Effective context engineering for AI agents" (2025-09-29)
and "Effective harnesses for long-running agents" (2025-11-26);
Cognition's "Don't build multi-agents" (2025-06-12); Cemri et al., "Why
Do Multi-Agent LLM Systems Fail?" (arXiv 2503.13657); and the
self-preference studies cited above. What they say, and what follows:

- **The lineup now has Haiku 5.5** (from $0.10/$0.50, default effort
  `medium`, "high-volume, latency-sensitive tasks such as classification,
  extraction, and routing"). Opus 5.5 at `medium` "matches or exceeds
  Claude Opus 5 at `high`"; the docs' advice is to start Opus and Sonnet
  at `medium` and to "reserve `xhigh` and `max` for work where you've
  measured a quality gain", `xhigh` being for agentic coding of more than
  half an hour with budgets in the millions of tokens. Fable 5.1 starts
  at `high`; at `xhigh` it may draft a long deliverable twice. `max`
  "is prone to overthinking". `/goal`'s judge is the small fast model
  (Haiku 5.5 here), its cost "typically negligible".
- **One writer per coupled change, many readers.** Multi-agent systems
  cost about fifteen times a chat's tokens and pay off on parallel,
  read-mostly work; coupled edits by several agents carry conflicting
  implicit decisions (Cognition; the MAST failure modes are mostly
  specification and verification). So: one step session writes a step's
  code; sub-agents read, research and review; two step sessions run side
  by side only when they touch different parts (31 and 35 did, with the
  cores split and one lock), and the planning session stacks and checks
  their chains, which caught two semantic conflicts on 2026-10-18 that
  each chain's checks could not.
- **Which Claude Code mechanism for what** (superseded on 2026-11-14:
  step sessions are now sessions in the Claude app, without `/goal`,
  idle subscriptions or supervision crons; `plan/handoff.md` says how).
  Agent teams are experimental,
  one per session and not restored on resume, and a workflow is one run
  with no input midway: neither fits a step of hours to days. So the
  structure stays: the planning session starts each step session as a
  top-level session (`plan/start-session.sh`) with its goal in the launch
  prompt (a cross-session message is plain text, so a supervisor cannot
  set a goal by message), hears of it by `notify_when_idle` and by its
  messages, and checks it every two hours with a recurring cron (what
  `/loop 2h …` would schedule; the docs prefer events to polling, and
  CI is watched by a background task or the Monitor tool, not a loop).
  `/goal` fits the step sessions: its judge sees only the conversation,
  so every goal names the command output that proves each item, as
  ours do; it has no turn cap of its own, so each goal now ends with an
  impossibility clause that the judge can answer "impossible" to. The
  Workflow tool is for a bounded fan-out, a panel or an audit, and only
  when the author asks for one; panels otherwise run as `Agent` calls.
- **The models by role, from step 31d on.**

  | role | model and effort |
  |---|---|
  | the planning session (orchestration, reviews, prompts) | Opus 5.5 at `high` |
  | a step session that writes code or proofs | Opus 5.5 at `high` (what steps 26 to 35 ran; long horizons, where the docs put `xhigh`, are split into sessions instead) |
  | a design session whose decisions every later session builds on (38's first: quantifiers in the data model) | Fable 5.1 at `high` |
  | a mechanised proof of a checker or a calculus | Fable 5.1 at `xhigh` only where Opus has visibly fallen short (31b to 31d ran on Opus) |
  | a fresh-context reviewer | Opus 5.5 at `high`, briefed to report only what breaks correctness or a stated requirement |
  | a panel's argument reader | Fable 5.1 at `high` |
  | a panel's counterexamples and integers | Opus 5.5 and Sonnet 5.5 at `high` (step 26's panel) |
  | a research or reading sub-agent | Sonnet 5.5 at `medium` |
  | a mechanical extraction (a grep, a count, a table from files) | Haiku 5.5 at `medium`, or no agent |

  No `max`. `medium` for a step session is the measured experiment
  still owed: the docs recommend it, and no step here has tried it.
- **Two habits from the prompting guides.** A session stops when the
  checks its goal names pass, without rounds of review its brief does not
  ask for (Sonnet 5.5's guide measured a third less cost at equal
  quality), and a reviewer prompted to find gaps "will usually report
  some, even when the work is sound": the brief scopes it to
  correctness and the stated requirements, and the session answers
  each finding rather than building for it. `conduct.md` carries both.

Chosen on 2026-11-08 by step 46's second session for steps 47 to 73,
by the role table above, which it did not re-evaluate (no model
documentation was read that day; the planning session re-checks it
when it finishes each prompt): every step session on Opus 5.5 at
`high`; Fable 5.1 at `high` only for the first session of the four
steps whose data model every later session builds on (60, the rule
language and the generic derivation; 65, the modal arena; 67, the
kernel's boundary; 71, the term model), the rest of those steps on
Opus; a mechanised proof (51, 55, 66) moved to Fable 5.1 at `xhigh`
only where Opus visibly falls short; the panel of step 26's prompt for
every new search, checker or certificate check (51, 54, 55, 57, 60, 65,
70, 71), its argument on Fable 5.1 at `high`; a fresh-context reviewer
on Opus 5.5 at `high` elsewhere; research sub-agents on Sonnet 5.5 at
`medium`. No `max`, no Haiku for a session.

Re-evaluated on 2026-11-13, at the author's request, four days after
Claude Fable 5.2 was released. It covers every role of the orchestration
and the steps left (54s, 54u, 54w, 55 to 73), for a planning session other
than the one that wrote it. The table below replaces the one of
2026-10-18 and is the standing choice until the next re-evaluation. Read
that day:
- Anthropic's "What's new in Claude Fable 5.2", "Prompting Claude Fable
  5.2", "Choosing a model", the effort page and "Optimizing for cost and
  intelligence" (platform.claude.com/docs/en/…, read as Markdown, its
  tables first-hand);
- the announcement (anthropic.com/news/claude-fable-and-mythos-5-2,
  2026-11-09) and the help article "Claude Fable models on your plan";
- Claude Code's model-config, sub-agents, workflows, agent-view, goal,
  costs and advisor pages (code.claude.com/docs/en/…), and its changelog
  to 2.1.325;
- Artificial Analysis's Intelligence Index v5 for each effort, Vals.ai's
  page on Fable 5.2 (2026-11-09) and Matt Shumer's review (2026-11-09).

No independent study of Fable 5.2 on code review, Rocq or Lean existed
yet, and METR had published no time horizon for it. What the sources
say:
- **The lineup and the plan.**
  - Fable 5.2 costs $8/$40 per MTok, down from Fable 5.1's $10/$50. That
    is twice Opus 5.5 per token.
  - Claude Code 2.1.321 resolves `fable` to Fable 5.2. It defaults Fable
    5.2, Opus 5.5, Sonnet 5.5 and Haiku 5.5 to `medium`; the API
    defaults Fable to `high`.
  - On Max and Ultra plans, Fable may use at most half of the weekly
    limit. It uses the limit faster than the other models, and no ratio
    is published. Past that half, Fable needs usage credits, which the
    author does not buy.
- **Opus 5.5 stays the default for coding.**
  - The announcement: "For most coding and knowledge tasks, we recommend
    that users start with Claude Opus 5.5". The docs: move to Fable 5.2
    where Opus at a higher effort still falls short.
  - On Anthropic's SWE-bench Pro subset, Opus 5.5 solves 92.8 % at
    `medium`. At `high` it solves 95.3 % for 1.4 times the cost of
    `medium`, and at `xhigh` 96.7 % for 2.5 times the cost of `high`.
  - On 463 of the subset's 478 problems, Fable 5.2 solves 96.3 % at
    `high`, for $1.39 per solved task. There Opus 5.5 solves 95.5 % at
    `high` for $0.30, and 96.5 % at `xhigh`, level with Fable for a
    little over half the cost.
  - On Anthropic's internal agentic-coding benchmark, Fable 5.2 at
    `medium` scores 2.3 points above Opus 5.5 at `medium`, for 1.6 times
    the cost.
  - On Terminal-Bench 4.0 the two are close. At `high`, Artificial
    Analysis has Fable 5.2 at 59.6 % and Opus 5.5 at 56.6 %, three tasks
    of 99. Vals has Fable 5.2 at 65.15 %.
- **Fable 5.2 leads where reasoning decides.**
  - Artificial Analysis's index: Fable 5.2 scores 54 at `low`, 56 at
    `medium`, 62 at `high` and `xhigh`, and 65 at `max`. Opus 5.5 scores
    48 at `medium`, 52 at `high`, 57 at `xhigh` and 59 at `max`. So
    Fable 5.2 at `high` is above Opus at `max`, for less.
  - Anthropic's defect-search benchmark: Fable 5.2 alone scores 1.6 to
    5.9 points above Opus 5.5 at `high` (from Fable's `low` to its
    `high`), for 1.5 to 2.4 times the cost.
  - On the same benchmark Fable 5.2 loses only 4.3 points from `high`
    to `low`. Opus 5.5 loses 34 from `medium` to `low`.
  - The announcement reports that Fable 5.2, with 1,000 agents,
    formalised the proof of Fermat's Last Theorem in 30 hours. Opus 5.5
    in the same setup "barely made any more progress after 30" hours. It
    is the vendor's own result, not reproduced.
- **Effort.**
  - For Fable 5.2 the advice is to start at `high`, and to use `xhigh`
    only where a gain is measured. Artificial Analysis has 62 at both,
    with `xhigh` at 1.6 times the cost.
  - At `low` and `medium`, Fable 5.2 is more likely to stop before the
    work is done.
  - Claude Code calls `max` "prone to overthinking".
- **Combining models**, all of it measured by Anthropic.
  - On work larger than one context (the defect search, split into
    parts), Opus 5.5 directing Sonnet 5.5 sub-agents cost a third less
    than Opus alone, for the same score. Fable 5.2 as the orchestrator
    in Opus 5.5's place cost 19 % more, for about the same score.
  - Delegation paid only for routine work with a long tail of cost, and
    for work larger than one context. Where the work was one dependent
    chain, the orchestrator's model alone at a lower effort won.
  - An advisor bought about what more effort buys. Opus 5.5 at `high`
    with a Fable advisor scored 1.7 points more, for 2.1 times the cost.
    Claude Code offers one (`--advisor`). On a Max plan a Fable advisor
    draws on Fable's half of the weekly limit.
  - On research (DeepResearch Bench II), Fable 5.2 cost 4.3 times Sonnet
    5.5 for no measurable gain. Opus 5.5 gained 2.4 points for 1.5
    times.
  - Haiku 5.5 sub-agents on coding did no better than lowering effort.
  - Shumer reviewed Fable 5.2 by hand: it "works best on its own".
- **Behaviour.**
  - Fable 5.2 delegates readily where prompts invite it. At `xhigh` and
    `max` it starts sub-agents to review its own work.
  - Claude Code picks a sub-agent's model from the call's `model`, then
    the agent's frontmatter, then `CLAUDE_CODE_SUBAGENT_MODEL`, then the
    parent's model. Without the first three, a helper of a Fable session
    runs on Fable and bills at its rate.
  - The built-in Explore and Plan agents ignore
    `CLAUDE_CODE_SUBAGENT_MODEL`. Plan runs on the parent's model, and
    Explore too, except that under a Fable parent on a subscription it
    runs on the model `opus` resolves to.
  - A sub-agent on another model than its parent's, with no effort
    named, does not take the parent's effort.
  - Fable 5.2 follows cautions carried in notes, memory and other
    agents' messages closely, and reads "never" as absolute.

The roles, from 2026-11-13:

| role | model and effort | why |
|---|---|---|
| the planning session (orchestration, prompts, reviews) | Opus 5.5 at `high` | days of procedure and breadth. Fable 5.2 in an orchestrator's place measured 19 % dearer for the same score, and the handoff's many rules are cautions it would follow too closely |
| a step session that writes code, documents or the client | Opus 5.5 at `high` | the coding measurements above, and steps 26 to 54. `medium` loses 2.5 points; `xhigh` gains 1.4 for 2.5 times the cost |
| a design session whose decisions every later session builds on (the first session of 60, 65, 67 and 71) | Fable 5.2 at `high` | the hardest reasoning, a small output, mistakes that propagate |
| a Rocq proof of a calculus's metatheory (66's soundness proof) | Fable 5.2 at `high` | 31a's reason: the kernel checks the result, and a stuck session costs most |
| a Rocq lemma over finite objects (55's) | Opus 5.5 at `high`; Fable 5.2 at `high` only if Opus visibly stalls | as 31b to 31d and 51 ran |
| `fresh-reviewer` of a session on Opus | Fable 5.2 at `medium` (its frontmatter) | another model is the cheapest independence. On defect search Fable 5.2 beats Opus at `high` at every effort and loses little going down |
| `fresh-reviewer` of a session on Fable | Opus 5.5 at `high` (the call passes `model: "opus"`, `effort: "high"`) | the same reason, the other way. Opus drops far on defect search below `medium` |
| the panel's argument | Fable 5.2 at `high` | unchanged. It refuted two arguments in step 37 |
| the panel's counterexamples | Opus 5.5 at `high` | writing and running generators is coding |
| the panel's integers | Sonnet 5.5 at `high` | a third model, cheap |
| research that a decision rests on | Sonnet 5.5 at `high` | the research measurements above |
| reading, searching files, a dependency's API (`crate-source-explorer`) | Sonnet 5.5 at `medium` | well-specified lookups |
| a mechanical extraction | Haiku 5.5 at `medium`, or no agent | at `low` it skips checks |
| `/goal`'s judge, where the author sets a goal | Claude Code's small fast model (Haiku 5.5) | not set per session; a started session gets none |
| a session that is visibly stuck | switched once to Fable 5.2 at `high` (`set_session_model`, `set_session_effort`) | Fable 5.2 reads Opus 5.5's thinking. More effort on Opus buys less |

The standing rules that follow:
- **No `max`, no `ultracode`, no fast mode, no advisor.**
  - `ultracode` has Claude orchestrate workflows on its own, and its
    tokens draw on the limits; as `--effort ultracode` it also asks for
    `xhigh`.
  - Fast mode bills to usage credits only.
  - The advisor costs about what more effort costs, and a Fable advisor
    spends Fable's half of the limit.
  - `xhigh` only for a measured gain.
- **Every model and effort is named.**
  - Every `Agent` call, workflow stage and session start names its
    model and its effort. The author's user settings run Opus 5.5 at
    `xhigh` and Fable 5.2 at `high` wherever no effort is named.
  - The machine's managed settings (the author's flake,
    `modules/claude-code.nix`; `.claude/settings.json` until 2026-11-14)
    set `CLAUDE_CODE_SUBAGENT_MODEL` to Sonnet 5.5. A general-purpose,
    custom or workflow agent that names no model then runs Sonnet 5.5 at
    its default, `medium`, and not its parent's model.
  - The built-in Explore and Plan agents keep the parent's model (Explore
    under Fable runs Opus 5.5). A call to them for plain reading names
    `model: "sonnet"`.
  - The managed settings pin the `fable` and `opus` aliases to Fable 5.2
    and Opus 5.5 (`ANTHROPIC_DEFAULT_FABLE_MODEL`,
    `ANTHROPIC_DEFAULT_OPUS_MODEL`), as they pin `sonnet` and `haiku`. A
    new release then changes nothing until it is re-evaluated here.
- **Fable's half of the weekly limit is for the Fable roles above.**
  - When it is spent, the reviewer and the panel's argument run on Opus
    5.5 at `high`, and a Fable session waits or runs on Opus 5.5 at
    `high`, each noted in the Status log. Nothing bills to usage
    credits.
  - The second account (Max 5x) had the same roles, with one step
    session at a time, until it went with the CLI on 2026-11-13.
- **Sessions and agents on Fable get prompts written for it.**
  - A Fable session's brief invites a sub-agent only for reading that
    would fill its context, or for an independent review, and says what
    one costs.
  - A caution carried into a Fable session or agent states its scope and
    its reason. "Never" is kept for the true absolutes (git, the lock
    files, `max`).
  - Instructions to think less are left out: Fable 5.2 ignores them at
    `medium` and above.

Not adopted, with the reason:
- **Fable 5.2 for step sessions.** Opus 5.5 is cheaper per solved coding
  task and close on Terminal-Bench, and Fable's half of the limit would
  not last.
- **Fable 5.2 as the planning session**: measured no better, and 19 %
  dearer.
- **The advisor**: the reason is above.
- **Haiku for sessions or for coding sub-agents.**
- **`medium` for step sessions.** The measurement owed since 2026-10-18
  is answered by Anthropic's: 2.5 points lost, and on a session of hours
  a failure costs a redo and a review.

### How the prompts are written

Following Anthropic's prompting guidance for Fable 5.1 and Opus 5.5 (the
`claude-api` skill's migration guide, read 2026-09-29): both models do
better with the goal, the constraints and the reason than with enumerated
steps, so each prompt states what the step must achieve and points at the
spec sections and reports to read, and its numbered items are requirements,
not an order of work. The behaviours the guidance singles out for these
models (over-planning at high effort, unrequested tidying and abstraction,
test sprawl, ungrounded progress claims, whole-file rewrites, terse final
summaries) are addressed once, in `conduct.md`, which the command below
appends to every prompt: placement at the end of the first user message is
where the guidance found such instructions most effective. `conduct.md`
also asks for tests only where a behaviour needs pinning, and for sub-agents
(the repository's `crate-source-explorer`, a fresh-context reviewer for
soundness-critical code), which the guidance says Fable 5.1 uses well.

Re-evaluated on 2026-09-30 after steps 9 to 14, against the same docs
(lineup, prices and default efforts unchanged: Fable 5.1 $10/$50 default
`high`, Opus 5.5 $4/$20 default `medium`, Sonnet 5.5 $2/$10 default
`high`, Haiku 4.5; the docs still say to start with Opus 5.5 and move to
Fable 5.1 when `xhigh` or `max` falls short on demanding reasoning). What
the six steps showed: Fable 5.1 delivered 9 and 13 at `xhigh` and 12 at
`high`, and in each the defects that mattered were found by its
fresh-context reviewer's differential fuzzing, not missed by reasoning
that more effort would have supplied, so `max` stays unused; Opus 5.5 at
`xhigh` delivered 10, 11 and 14 with clean first passes on emitters,
layout and the harness, and in 14 found the engine's missing split poll
and fourteen wrong LLTP headers on its own. The one failure, the machine
running out of memory under a reviewer's scratch program, was a matter of
process, now in `conduct.md`, not of model. The choices from here:

- **Step 14, run again, is Opus 5.5 at `xhigh`** in a fresh session with
  the rewritten prompt: the harness is its own work, and what remains is
  checking the machine, a small change to the script, a night's run and
  its tables.
- **Step 15 (the performance pass) stays Fable 5.1 at `xhigh`**: four
  soundness-critical changes to the focused engine (the split search, two
  canonical choices, the atom bias), each needing an argument and a
  differential review.
- **Step 16 (the second baseline and the comparison) is Opus 5.5 at
  `xhigh`**, as step 14 is.
- **Step 17 (the assessment and the planning) is Fable 5.1 at `xhigh`**:
  reading the whole repository and two baselines, checking the outside
  world's state for every candidate and carrying the analysis through to
  prompts is the deep research and long horizon the docs name Fable for.
- **The candidates of `later.md`** get their models from step 17, which
  checks the docs on its day. The planning session's view, for it to
  weigh: new engines, criteria and prunes (net-engine pruning, MELL nets
  with boxes, essential nets, the inverse method, Lambek) are Fable 5.1
  at `xhigh`; a second certificate kernel is Fable 5.1 at `high`, as step
  12 was; configurable output, the Petri-net route, the web front end's
  bindings and interface, and the code audit with its refactoring are
  Opus 5.5 at `xhigh` (breadth over the code Opus wrote or the large
  refactoring the docs name it for), the audit's engine parts under the
  counter oracle.
- **The follow-up lists of `later.md`** are not sessions of their own:
  each entry is folded into the step that touches its code. Run alone,
  the purely mechanical ones (a flag, a label table, ids per formula) are
  Sonnet 5.5 at `high`.

Re-evaluated on 2026-10-03 by step 17, for the steps from 18, against
the docs of the day (platform.claude.com/docs/en/about-claude/models/overview,
`…/choosing-a-model` and `…/build-with-claude/effort`: the lineup, the
prices and the default efforts are those of 2026-09-29; the advice is
still to start with Opus 5.5 and to move to Fable 5.1 where `xhigh` or
`max` falls short on demanding reasoning or long horizons, and `xhigh`
is named for agentic coding tasks of more than half an hour, which every
step is). What steps 15 and 16 added to the record: Fable 5.1 at `xhigh`
carried four soundness-critical engine changes and a scheduling scheme
through, with the defects that mattered again found by its fresh-context
reviewers; Opus 5.5 at `xhigh` took the second baseline and wrote the
comparison without a slip in the procedure, and attributed the memory of
fourteen crashed runs to the wrong component, which the review found by
running the command. So: diagnosis and soundness to Fable, breadth and
procedure to Opus. The choices (in that day's numbers, which D23
changed after step 22; the re-evaluation at the review of step 21, under
"Why these models and efforts", supersedes the efforts):

- **Fable 5.1 at `xhigh`** for the checker's rewrite (18), the engine's
  stops and bounds (19, 20), the API and data model with quantifiers in
  view (23, the kind of work step 1 was), the focused engine's
  refactoring under its oracle (29), every new engine, criterion or
  logic (30, 32 to 37), and the Rocq checker with its soundness proof
  (28's first sessions).
- **Fable 5.1 at `high`** for the defaults (21: little code, but it
  restates the engine's contract) and for the later sessions of the Rocq
  library (packaging and bridges, as step 12 was).
- **Opus 5.5 at `xhigh`** for the exports it wrote (22), the breadth of
  the command, the harness and the documents (24), the batch mode (25),
  the layer for ordinary logic (26), the web front end (27) and the
  baseline with the release (31).
- `max` stays unused and Sonnet 5.5 unassigned, for the reasons above.
- A step's sub-agents run on the session's model unless the brief says
  otherwise; a search through files wants no more than Sonnet 5.5.

### The commands (nushell)

Run from the repository root, one at a time, in order. `open --raw` reads a
file as one string; the step's prompt comes first and `conduct.md` is
appended; `--name` labels the session in `claude --resume`.

```nu
claude --model claude-fable-5-1 --effort xhigh --name step-01 ((open --raw plan/01-core-refactor.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-1 --effort xhigh --name step-02 ((open --raw plan/02-proofs.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-1 --effort xhigh --name step-03 ((open --raw plan/03-focused-engine.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-04 ((open --raw plan/04-api-and-cli.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-1 --effort xhigh --name step-05 ((open --raw plan/05-proof-nets.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-1 --effort xhigh --name step-06 ((open --raw plan/06-net-search.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-1 --effort xhigh --name step-07 ((open --raw plan/07-exponentials.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-1 --effort xhigh --name step-08 ((open --raw plan/08-intuitionistic.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-1 --effort xhigh --name step-09 ((open --raw plan/09-interactive.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort xhigh --name step-10 ((open --raw plan/10-latex-typst.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort xhigh --name step-11 ((open --raw plan/11-svg.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-1 --effort high --name step-12 ((open --raw plan/12-certificates.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-1 --effort xhigh --name step-13 ((open --raw plan/13-parallel.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort xhigh --name step-14 ((open --raw plan/14-benchmarks.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-1 --effort xhigh --name step-15 ((open --raw plan/15-performance.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort xhigh --name step-16 ((open --raw plan/16-baseline.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-1 --effort xhigh --name step-17 ((open --raw plan/17-assessment.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-1 --effort xhigh --name step-18 ((open --raw plan/18-bounded-proofs.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-1 --effort xhigh --name step-19 ((open --raw plan/19-time-limits.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-1 --effort xhigh --name step-20 ((open --raw plan/20-memory-and-boundaries.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-1 --effort high --name step-21 ((open --raw plan/21-defaults.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort xhigh --name step-22 ((open --raw plan/22-configurable-output.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-23 ((open --raw plan/23-session-docs.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-24 ((open --raw plan/24-batch.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-25 ((open --raw plan/25-ordinary-logic.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort xhigh --name step-26 ((open --raw plan/26-focused-engine.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort xhigh --name step-27 ((open --raw plan/27-horn.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-28 ((open --raw plan/28-audit-and-refactor.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-29 ((open --raw plan/29-comparison.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-30 ((open --raw plan/30-baseline-release.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-1 --effort xhigh --name step-31 ((open --raw plan/31-rocq-library.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-32 ((open --raw plan/32-mll-engines.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-33 ((open --raw plan/33-top-cap.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-34 ((open --raw plan/34-web.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-35 ((open --raw plan/35-lambek.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-36 ((open --raw plan/36-net-drawings.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-37 ((open --raw plan/37-inverse.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-38 ((open --raw plan/38-web-polish.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-39 ((open --raw plan/39-mell-nets.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-40 ((open --raw plan/40-ill-surface.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-41 ((open --raw plan/41-cut.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-42 ((open --raw plan/42-first-order.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-43 ((open --raw plan/43-learn-lessons.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-44 ((open --raw plan/44-llm-guide.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-45 ((open --raw plan/45-release-0.2.0.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-1 --effort high --name step-46 ((open --raw plan/46-research-next.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-47 ((open --raw plan/47-measurement.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-48 ((open --raw plan/48-sequentium.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-49 ((open --raw plan/49-ordinary-interactive.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-50 ((open --raw plan/50-lambda-terms.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-51 ((open --raw plan/51-certified-refutations.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-52 ((open --raw plan/52-inverse-dispatch.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-53 ((open --raw plan/53-release-0.3.0.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-54 ((open --raw plan/54-ljt-engine.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-55 ((open --raw plan/55-kripke-countermodels.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-56 ((open --raw plan/56-tableaux-truth-tables.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-57 ((open --raw plan/57-basis-certificate.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-58 ((open --raw plan/58-maintenance.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-59 ((open --raw plan/59-release-0.4.0.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-2 --effort high --name step-60 ((open --raw plan/60-rule-schemas.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-61 ((open --raw plan/61-custom-rules-interactive.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-62 ((open --raw plan/62-natural-deduction.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-63 ((open --raw plan/63-suite-protocol.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-64 ((open --raw plan/64-release-0.5.0.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-2 --effort high --name step-65 ((open --raw plan/65-modal-logics.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-66 ((open --raw plan/66-labelled-modal.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-2 --effort high --name step-67 ((open --raw plan/67-kernel-crate.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-68 ((open --raw plan/68-teaching-tools.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-69 ((open --raw plan/69-release-0.6.0.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-70 ((open --raw plan/70-resolution.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-fable-5-2 --effort high --name step-71 ((open --raw plan/71-typed-lambda.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-72 ((open --raw plan/72-model-dataset.md) + "\n" + (open --raw plan/conduct.md))
claude --model claude-opus-5-5 --effort high --name step-73 ((open --raw plan/73-release-0.7.0.md) + "\n" + (open --raw plan/conduct.md))
```

A step of several sessions is started again with the same command, with
the changes its row names (step 26's and step 27's second sessions as
their first, with `--name step-26b` and `step-27b`; step 28's stages
as its first, with `--name step-28b` and on, its design and its fix
sessions at `--effort xhigh`, all started by the planning session with
`--permission-mode auto` and a note of where to start (prompt 28,
"Unattended, supervised"); step 22's second session at `--effort high`;
step 31's sessions after the checker's proof with `--model
claude-opus-5-5 --effort high`; steps 60, 65, 67 and 71 likewise
after their first session, which the command above starts on Fable;
step 66's Rocq proof sessions with `--model claude-fable-5-2 --effort
high`); a session picks up from the step's report. Since 2026-11-13 the
planning session starts each session from the Claude app instead
(`start_session`, `plan/handoff.md` "How a step runs"), with the same
model and effort; the commands above record how the earlier steps were
started from a terminal, and the CLI is uninstalled. The aliases `fable`
and `opus` are pinned by `.claude/settings.json` to Fable 5.2 and Opus
5.5. A session the author leaves to run at night adds
`--permission-mode auto`, and its prompt a section like step 23's
"Tonight: unattended" (decide instead of asking, keep the passphrase's
cache warm, commit unsigned once it is gone). The flags are
documented at code.claude.com/docs/en/cli-reference.

## Review protocol

1. A step's session commits its work thematically with jj and ends by writing
   `plan/reports/NN-<name>.md` (what was done, decisions, deviations from the
   spec or this plan, open questions, what later steps must know). It does
   not push and does not edit the other prompt files.
2. The planning session (the one that wrote this file; reopen it from the
   Claude app's sidebar, or start a fresh one from `plan/handoff.md`, which
   says what that session does and what it must know)
   reads the report and the changes (`jj log`, `jj diff -r`), runs the checks,
   judges whether the result fits the plan, and amends the later prompts and
   the decisions below. It records the outcome in "Status" and commits the plan
   changes as "Plan: review step NN".
3. Only then the next command is run.

## Design decisions

These bind every step. A step that finds one of them wrong says so in its
report and, if the fix is local, makes it; otherwise it stops and asks.

Names as of their day (2026-11-09): the decisions below name things as
they were called when each was made. linlog is deduxit (the crates
`deduxit` and `deduxit-cli`, the command `deduxit`, the linear suite the
module `deduxit::linear`), rocq-linlog is rocq-deduxit (logical root
`Deduxit`), linlog-web is deduxit-web, and the organisation
`linlog-prover` is `deduxit`.

**D1. One formula representation.** Formulas stay in the hash-consed arena
of `Sequent` (`core/src/sequents/`), in negation normal form, one-sided:
two-sided input `Γ ⊢ Δ` is lowered to `⊢ Γ^⊥, Δ`. Intuitionistic sequents
need no second data model: an ILL formula in NNF has a *polarized shape*
(output position: `⊗ ⊕ & ! 1 ⊤ 0`, atoms `Var`, and `A^⊥ ⅋ B` for `A ⊸ B`;
input position: the duals, `DualVar` atoms, `⊥ ⊤ 0`, and `A ⊗ B^⊥` for a
hypothesis `A ⊸ B`), which is read back losslessly. An ILL sequent is a
one-sided sequent with exactly one output-shaped root and only input-shaped
others. This is Lamarche's polarization and what the spec's two-sided engine
computes its counts on. Two-sided printing and export recover `⊸` from it.

**D2. Fragments and modes are runtime values.** Automatic detection needs a
value, not a type. `Fragment` records which connective classes an input uses
(multiplicatives, their units, additives, their units, exponentials) and
`Mode` records what the user asked for: classical or intuitionistic, linear
or affine, with or without Mix. The `Logic` type parameter, the marker types
`LL`/`MLL` and the `subenum` dependency go away; fragment-typed sequents have
no consumer once engines run on occurrence forests.

**D3. One index type.** Arena and occurrence indices are `u32`. The `Index`
trait and the type parameter `I` on `Sequent` are removed: their flexibility
has no user, they make every signature and every `impl` harder to read, and
the spec's engines use `u32` throughout. Newtypes (`TermId`, `OccId`, `Atom`)
keep the indices apart at the type level. Narrow indices were considered for
cache footprint and rejected: a forest small enough for `u8` or `u16` fits in
L1 at `u32` anyway, the memory that matters in search is bitsets and memo
keys, which do not depend on index width, and the spec's `u64` bitset
specialisation for `n ≤ 64` is the optimisation that pays. Two hedges: the
occurrence index stays behind its single newtype so narrowing the forest
later is a local change, and step 14's benchmarks decide with numbers
whether to revisit. (They did not point at the indices. Step 15's
profile then found no target on which the one-word set would pay: no
instance that takes a second has a forest of at most 64 occurrences, so
`OccSet` stays a boxed slice of words at every size.)

**D4. Module layout inside the `linlog` crate**, not eight crates as the
spec proposes: the workspace stays `core/` and `cli/` (a `bench/` crate may
come in step 14). Suggested modules, adjusted by the steps as they see fit:
`sequents` (arena, printing), `parse`, `serialize`, `fragment` (D2 and
detection), `occurrences` (the forest of D5), `proofs` (terms, checker,
derivations, rendering), `nets` (proof structures, the criterion, the two
conversions), `search` (`prove`, options, outcome, dispatch, and one
submodule per engine: `focus`, `net`, `additive`), `export` (`latex`,
`typst`, `svg`, `rocq`). `core/src/linear/` (empty placeholders) is
replaced.

**D5. Occurrence forest per problem.** Every engine works on the spec's
occurrence forest (section "Common infrastructure"): subformula occurrences
numbered in DFS preorder so a subtree is a contiguous range, with per
occurrence kind, parent, children, size, polarity, atom and sign, plus per
atom the lists of positive and negative literal occurrences. Sequents inside
a search are sets (bitsets) or count vectors over occurrence ids. The forest
is built deterministically from a `Sequent` (root order = `term_ids` order),
so occurrence ids are stable across runs and serializations.

**D6. Proofs are terms over occurrence ids, checked independently.** The
canonical proof is the spec's term (`Ax`, `Tensor`, `Par`, `With`, `Plus`,
`One`, `Bot`, `Top`, `Bang`, `Quest`, `Copy`, plus what weakening, Mix and
the intuitionistic rules need), stored compactly. A checker that shares no
code with any engine re-derives the sequent of every node and rejects
anything else; every engine's output passes it in tests. From a term and its
forest a `Derivation` view is produced: the tree of explicit sequents and
rule names of the standard (unfocused, non-dyadic) sequent calculus, one-sided
for classical and two-sided for intuitionistic mode, with structural rules
explicit. Rendering, LaTeX, Typst and Rocq export consume the view.

**D6a. Proof nets are a second first-class representation.** A `ProofNet`
is a proof structure over the occurrence forest (the formula trees plus
axiom links, and Mix where enabled), with a correctness checker that is
independent of any search engine (the Danos–Regnier criterion, implemented
through the Yeo-theorem test the spec describes, with the connectedness
equation unless Mix is on), sequentialization (net → derivation, by the
splitting-tensor lemma) and desequentialization (derivation → net, by
reading the axiom links off the term). The checker's verdict together with a
successful sequentialization is the net's correctness certificate: the
resulting term passes the proof checker of D6. Nets exist for MLL with or
without Mix, where they are canonical; MELL nets with boxes come later
(step 15) and MALL nets are out of scope (non-canonical, exponentially
large). Search engines use whichever representation suits them; the
conversions make every proof available in both.

**D7. One engine per algorithm, not per fragment.** The spec's MLL-Seq,
MALL-Seq, MELL-Seq and the LL engine are one focused engine with rule sets
switched on by fragment and mode (`search::focus`). The two-sided
intuitionistic engine is the same skeleton with a goal side (step 7 decides
whether it is a parameter or a sibling module). Proof-net search is
`search::net`. The additive-only fast path is `search::additive`.

**D8. Dispatch table** (auto-detection picks the row; `--engine` forces one,
`--fragment` asserts one):

| Mode | Detected fragment | Engine |
|---|---|---|
| classical | additives only, two roots | additive (step 8): a memoized recursion on subformula pairs |
| classical | MLL without units, with or without Mix, no literal more than twice | net search (step 6) |
| classical | MLL without units, some literal three or more times | focus (step 3); threshold tuned in step 14 |
| classical | MLL with units, MALL | focus (step 3) |
| classical | MELL, LL | focus with exponentials and copy bound (step 7) |
| affine | anything | focus with weakening at the leaves, bounded like linear mode (step 7); the spec's supermultiset prune is unsound, so affine mode is not a decision procedure |
| intuitionistic | additives only, two roots | additive (step 8): the same recursion, in every mode |
| intuitionistic | IMLL without `1`, no literal more than twice | embedding into net search (step 8): every sequentialization of the classical net is intuitionistic; essential nets later (step 15) |
| intuitionistic | IMLL with `1` or repeated literals, IMALL, IMELL, ILL, affine variants | two-sided focus (step 8): the focused engine given the reading, keeping the goal on the consequent's side of every `⊸L` split |

Since step 15 two things in this table are open again, for step 17 to
decide from the second baseline. The focused engine searches its splits
by their counts and is as fast as the net engine on the wide sequents
that were the net engine's case, so whether unit-free MLL keeps a route
of its own is a question of the `engines` runs (the net engine still
alone proves a sequent of thousands of distinct literal pairs at the
default recursion limit). And the focused rows have a parameter, the
atom bias (`Options::bias`): `Auto` takes the factor rule without
exponentials and the rarer-literal rule in affine mode, and with
exponentials in linear mode it runs a search under each rule and
answers with the first that decides, the forward one within a copy
bound of its own (`Options::forward_copies`, 30) where the sequent is a
Horn program. That default never decides less than the rarer-literal
search alone when no limit ends it; what it costs under a time limit,
and whether the bounds are the right ones, the second baseline says.

Since steps 26 and 27 the table lives in the code, `search::DISPATCH`,
documented on `Engine` with the measurement behind each row; the table
above is the original design. Step 27 added the Horn engine's row:
Horn programs with a clause under `!`, in every mode (reachability in
linear mode, coverability in affine mode).

**D9. Outcomes are three-valued.** `Proved(proof)`, `Unprovable` (only when
the search was exhaustive) and `Unknown` (bound or time limit hit, with the
reason). Search takes options (copy bound, time limit, memo cap, thread
count, determinism) and returns statistics (nodes, memo size, time).

**D10. Dependencies.** Adopt through the `new-tool` skill, scoped to the
crate and feature that uses them. Candidates checked on 2026-09-29 (all
licenses allowed by `deny.toml`; see `notes/export-targets.md` § Crates):
`fixedbitset` (bitsets), `foldhash` or `rustc-hash` (hashing; `ahash` needs
`getrandom` care on wasm), `smallvec`, `ena` (union-find with snapshots and
rollback), `rayon` and `dashmap` behind a `parallel` feature (off on wasm),
`postcard` if a binary serialization format is wanted next to JSON. No
`unsafe`.

**D11. Wasm stays possible.** Nothing in `core` may need threads or the OS
unconditionally: parallelism and timing live behind features or in the CLI.

**D12. Graphics are generated, not laid out by a general graph tool.** SVG
comes from deterministic layouts that the objects themselves suggest: a
derivation is a tree laid out bottom-up by subtree width (as ebproof does),
a proof net is its formula trees drawn downwards from the conclusions with
the axiom links as arcs above the literals, a sequent is a line of text.
Where linlog itself draws (SVG, the web front end), the font is Euler
math (the author's choice, 2026-09-29: the Euler Math OpenType font), so
widths cannot come from a fixed advance: the SVG layout uses a table of
per-character advances of Euler Math measured once and committed, a fixed
fallback advance for a character outside it, and `textLength` on every
text run so that a viewer without the font still fits the layout. Where a
document system sets the text (LaTeX, Typst), linlog's output never
chooses a font, not even in a standalone document: the user pastes the
output into a document and wants it to look like the rest of that
document (the author, 2026-09-29; step 11 had set `eulervm` and Euler
Math there, which the configurable-output candidate removes). No graphviz, no browser-side layout. A net is drawn with every
formula occurrence written, its conclusions at the bottom, as the
literature draws nets, the compact drawing of circled connectives an
option (the author, 2026-10-19, step 40). The same layouts feed the LaTeX and Typst exports where
a package needs coordinates (it does not for ebproof and curryst trees).

**D13. Interactive proving is a partial derivation.** The state a client
holds for step-by-step proving is a derivation of the standard calculus
over the same occurrence forest, with open goals as leaves: the same
sequent representation and rule names as the derivation view, applied by
naming a goal, a formula position and a rule (with the choices some rules
need, such as the split of a `⊗`). Search runs from any goal, not only the
roots, and its result is grafted as a derivation. A completed state
translates back into a proof term that the checker of D6 validates, so the
interactive layer is trusted no more than an engine. The state has a
stable JSON form, which is what a web client keeps between requests.

**D14. Optional features.** Next to `parse` and `serialize`, the `linlog`
crate gates the optional layers behind cargo features so that a client
takes only what it ships: `interactive` (D13), `latex`, `typst`, `svg`,
`rocq` and `parallel`. All are default features except `parallel`, which
the CLI enables. Search, the checker, the derivation view and proof nets
are unconditional: they are the crate. Once there are more than four
features, the `features` check and the documented command become
`cargo hack check --each-feature -p deduxit` plus
`cargo hack check --feature-powerset --depth 2 -p deduxit` rather than the
full powerset; the step that adds the fifth feature makes that change in
`modules/checks.nix` and CLAUDE.md.

**D15. Whatever a user might want to vary in an output is configured
through the library, for every front end.** A library feature whose output
people see (text, LaTeX, Typst, SVG, certificates, the interactive
session's messages) takes one plain-data options value with `Default`,
`Clone` and serde behind `serialize`, and never hides a choice in a
constant: the shape of an open goal, a rule-label convention, colours,
sizes, the SVG font (with its advance table), whether a verdict comment is
emitted, a lemma's name, and so on. The options are designed for the
wrappers at once: the CLI maps flags or a config file onto them, the web
front end holds them as JSON in its settings and sends them back, and a
third wrapper (an editor plugin, a notebook) gets the same surface without
new library code. Presets are named values of the options type, not
alternative code paths. A step that adds an output feature says in its
report which options it exposes and how each front end would set them; a
step that finds a hidden constant a user might want to change turns it
into an option or names it as a follow-up.

**D16. Sensible defaults, and every default an option** (the author,
2026-10-03, and "this should hold throughout the project"). A call
without flags does what a newcomer expects and what is safe: it answers
within a bounded time and memory, shows what fits, and says what it left
out and how to get it. Every such default is a named constant of an
options value (D15), has a flag in the command and a line of
documentation, and can be lifted. A step that adds a behaviour chooses
its default from measurements or from what reputable tools do, says why
in its report, and never makes an expert's setting the only one.

**D17. Quantifiers are coming, and the propositional case does not pay
for them** (the author, 2026-10-03). First-order linear logic will be
implemented (step 38). Every step that settles a type or an interface
(26, 28, 31, 34, 36) keeps the place for terms, binders, substitutions
and witnesses, and says in its report where they go. The propositional
engines must not become meaningfully slower for it: the target set's
counters stay identical and its pinned CPU time within a few percent,
by generics or by a duplicated fast path where that is what it takes.

**D18. Until the first release the API is free to change; after it, a
change is a version** (the author, 2026-10-03). Steps 22 to 28 make the
library idiomatic, efficient and ergonomic for a caller who is not this
repository, without regard for what they rename or remove. The
command's behaviour, the JSON forms and the snapshots are not "the API"
in this sense: they change only where a step says so. From 0.1.0 on
(step 30) the crates follow semantic versioning.

**D19. Every sequent gets the engine that is fastest for it,
automatically** (the author's aim from the start, restated 2026-10-03).
The smallest fragment is detected, and with it and any other feature
that separates the engines (the shape of a Horn program, equal literals
under one tree, width) the dispatch picks a tailored engine. A
specialised engine is built where there is reason to expect it to win
and is the default exactly where a measurement shows it winning; D8's
table is kept as data with the measurement beside each row (step 26),
and steps 27, 35 and 37 add rows. D7 stands beside it: one engine per
algorithm, never two implementations of one.

**D20. The Rocq library is `linlog`, under `rocq/`** (the author,
2026-10-03): a library of this repository, written from nothing, built
by the flake as nixpkgs builds a Rocq library, with the NanoYalla export
kept unchanged as the compatibility target. `later.md` has its shape.
*Note of 2026-11-02 (step 45a, the author's word of 2026-10-24):* the
library left `rocq/` for its own repository,
`linlog-prover/rocq-linlog` (`../rocq-linlog`), started from the tree
as it stood (linlog's commit `31f36a5d`), with its tests, its bridges
and their inputs `nanoyalla` and `yalla`, its flake checks and its rules
(`rocq.md`); this flake takes it as the pinned input `rocq-linlog` and
compiles the exporter's certificates against it. Everything else of
this decision holds: the library is still written for linlog, built as
nixpkgs builds a Rocq library, and the NanoYalla export is unchanged.

**D21. Research and teaching are equal aims, and the command comes
first** (the author, 2026-10-03). Where two pieces of work compete, the
one on the command line goes first, since it is the smaller, and the two
aims alternate after that: the batch mode and ordinary logic before the
web front end, the Rocq library after it, then the engines, then the
objects a course shows (MELL nets, cut elimination).

**D22. One workspace, published where its users are; the author
publishes** (the author's wish of 2026-10-03, with the facts of
`notes/distribution.md`). The library, the command, the harness and the
web front end's bindings (the crate `linlog-web`: the library compiled
to WebAssembly behind an API of JSON and SVG, with the flake check that
builds it) stay one Cargo workspace in one repository, as such projects
are kept, so that a change of the library that breaks the bindings fails
in the same commit. The web front end's client (the page, its interface
code, its assets and its deployment) is a repository of its own under
the organization from the start, with a toolchain, a release rhythm and
an address of its own, taking this repository as a pinned input (the
author, 2026-10-03, on the planning's recommendation); the Rocq library lives under `rocq/` until it has a
release rhythm of its own, and may then get a repository (it did on
2026-11-02, the note below); benchmark data
may move to release assets. The first release is 0.1.0 at step 30: the
crates `linlog` and `linlog-cli` on crates.io, a tag and a GitHub
release, a `CITATION.cff` and a DOI. Later, in this order: `rocq-linlog`
in Rocq's opam archive once the library has a release; `linlog-web` when
it works, never as a placeholder; nixpkgs when the tool has users beyond
its author. No registry's policy stands against code written with AI
assistance; the README and the archive's description say how the code
was written, and a contribution to nixpkgs carries the trailer its
policy asks for. The owner is the organization `linlog-prover` on
GitHub (the author, 2026-10-03; an organization is free, and the name
`linlog` is taken there): the author creates it and transfers the
repository to it before the first publication, since the repository's
address goes into metadata that cannot be changed. A session prepares; pushing, tagging, transferring and
publishing are the author's acts.
*Note of 2026-11-02 (step 45a):* the Rocq library is now the repository
`linlog-prover/rocq-linlog`, a third under the organization beside this
one and the web client, taken by this flake as a pinned input as the
client takes this one; its first release, 0.2.0 beside linlog's, and its
opam submission follow (45d, 45e). The workspace of crates is unchanged.
*Note of 2026-11-08 (step 46):* the owner becomes the organisation
`sequentium` and this repository `sequentium/sequentium` (D26, step 48);
the workspace stays one, now for every suite (D25).

**D23. The order to the release, and the audit once** (the author,
2026-10-03, on the planning's recommendations at the review of step
21). The thorough audit and refactor of the API, the data model, the
command, the harness and the documents runs once, right before the
release (step 28), so that it is not paid again after the steps that add
to the code: six reviewers with one lens each, cross-examined, then
fixes by area and check rounds until no confirmed must-fix or
should-fix finding is open. What would otherwise cost every session
before it comes first (step 23: the rules split by module, the stale
claims of the files every session reads, README's examples run by a
check). A comparison with the other provers comes before the release
(step 29): its published numbers are measured on the author's machine,
and a CI job reproduces them and commits nothing. The Rocq library
comes right after the release (step 31), when the proof term it mirrors
is settled, so that cut and first-order logic only extend it; the web
client follows it (step 32).

D24 to D32 are the author's decisions of 2026-11-08 on step 46's
research (`reports/46-research-next.md`, "The decisions for the author",
answered as recommended but for decision 9), with their two answers on
the repository and the name; steps 47 to 73 implement them. The web
client's design (`web/design.md`) numbers its own decisions; a prompt
that cites one of those names the file.

**D24. A collection of suites, grown one at a time** (decision 1).
linlog grows into a collection of suites for many kinds of logic, one
suite at a time, each release leaving a useful tool; `linlog` stays the
linear suite, its name, crates and command unchanged (superseded
2026-11-09: the crates and the command are deduxit, the linear suite is
the module `deduxit::linear`). The ordinary
suite (`core/src/ordinary/`) is the second, made whole first.

**D25. One repository and one workspace; the kernel crate only after
a second non-embedded suite** (decision 2, and the answer "one shared
repository for every suite"). Every suite lives in the one repository
and Cargo workspace, `deduxit/deduxit` after the move (D26). A
kernel crate of the generic parts is extracted only after a second
non-embedded suite has shown what is shared (the modal suite, step 65;
the extraction step 67 decides from what each suite recorded it
copied), and is unpublished, a path crate at 0.0.0, until a second
suite crate depends on it. The arena, the occurrence forest and the
proof term stay in `deduxit` (D17). A repository per suite stays open
for a suite a third party writes. The Rocq library stays the linear
library in its own repository.

**D26. The organisation `sequentium`, now `deduxit`** (decision 3, and
the answer on the name). The umbrella organisation is `sequentium` (Latinised from
Gentzen's *Sequenz*, "of sequents"; created by the author on
2026-11-08). The shared repository moves there and is renamed
`sequentium/sequentium`; `rocq-linlog` moves with its name; the site's
repository becomes `sequentium.github.io`. `linlog-prover` stays the
author's, a placeholder whose site redirects every published URL; no
repository named `linlog` or `rocq-linlog` is created under it again,
the placeholder site's repository `linlog-prover.github.io` being the one
repository made at a moved one's old name. The
move (step 48) comes before the Rocq library's opam pull request and
before the next release. Creating, transferring, renaming and
configuring the registries are the author's acts; sessions prepare.
The Cachix cache keeps the name `linlog-prover`; crates.io gets no
placeholder crate. On 2026-11-09 the author renamed the organisation
`deduxit` (Latin, "it has derived"), the shared repository
`deduxit/deduxit` and the site's `deduxit.github.io`, `rocq-linlog`
keeping its name until it was renamed `rocq-deduxit` the same day
(53r); session 53n moved every address and the
placeholder's redirects to them.

**D27. The order of the releases** (decision 4). 0.3.0 ordinary logic
on the page; 0.4.0 intuitionistic logic decided, with Kripke
countermodels, tableaux and truth tables; 0.5.0 custom rules and
natural deduction; 0.6.0 modal logics K to S5; 0.7.0 resolution and the
simply typed lambda calculus. Each release also carries what the linear
suite gains on the way (lambda-terms, certified refutations, dispatch
rows).

**D28. Custom rules are a second, generic derivation type** (decision
5). Beside the fast linear checker, which stays: rules as data (JSON
first), a derivation that names its rules and carries from its first
design what natural deduction, tableaux and labelled modal calculi need
(discharge links, scope trees, closure by complementary literals,
labels), a checker by matching within the linear checker's bounds,
interactive building in the command and on the page, every output
marked "valid in the calculus given"; no certificate and no search
(bounded search only if asked later).

**D29. One stage; each tab chooses suite, method and parameters**
(decision 6). The web page keeps one stage; a tab's calculus choice
becomes a suite, a method and the suite's parameters (the registry,
written with the ordinary suite, step 49), old links reading as the
linear suite; views for list, graph and text proofs are built with the
suite that needs them; one wasm module until a measured size or a suite
from another repository asks for a module per suite loaded lazily;
Learn and Practice are organised by suite (step 63).

**D30. Cyclic proofs and System F are research items** (decision 7),
after the decidable suites: the trace-condition checker and μMALL first
if any, System F as checking only. They are kept in `later.md` for the
step after 0.7.0 that the author starts.

**D31. Verification stepwise** (decision 8). First the one-sided and
state-equation refutations checked and certified in the Rocq library
(step 51); Kani harnesses for the checker's integers in a maintenance
step (58); deductive verification of the Rust checker deferred until
the checker is refactored for it, its tool then chosen by a trial in
Verus and Creusot (Prusti does not fit on the sources read: closures
unsupported, no tagged release since 2024-02).

**D32. No Discussions and no announcement for now** (decision 9). The
repository gets no GitHub Discussions and no announcement is posted
until the author says otherwise; the opam pull request is sent after the
move (D26).

## Status

- 2026-09-29: plan written; spec committed as "Add the proof search
  specification". D2 and D3 (runtime fragments, fixed `u32` indices)
  confirmed by the author after discussion.
- 2026-09-29: step 1 reviewed and accepted. Seven commits, from "Drop the
  Logic and Index type parameters" to "Document the new core model"; all
  checks pass including `nix flake check`. The report
  (`reports/01-core-refactor.md`) is the reference for the type names
  (`Sequent`, `Term`, `TermId`, `Atom`, `Kind`, `Fragment`, `Mode`,
  `Forest`, `OccId`, `OccSet`, `Sign`, `Polarity`). Decisions taken there
  and accepted: a hand-written `OccSet` over `Box<[u64]>` instead of
  fixedbitset; foldhash with a fixed seed; the forest owns a clone of its
  sequent; children derived from the preorder, not stored; `submasks` for
  up to 63 members. Open questions the report raised are assigned: proof
  ownership of the forest (step 2), serde for `Fragment`/`Mode` (step 4),
  intuitionistic fragment names (step 8), a public `Sequent` builder (when
  a step needs it). Prompts 2, 3, 4 and 8 amended accordingly, and
  `conduct.md` added to every command.
- 2026-09-29: step 2 reviewed and accepted. Five commits, "Add proof
  terms" to "Document the proof model"; all checks pass including
  `nix flake check`. `Proof` owns its `Forest`; `Node` is a 16-byte enum of
  the dyadic rules plus `Weaken` and `Mix`; the checker runs bottom-up with
  the least unrestricted zone and an absorbing-`⊤` flag, and was
  differentially tested against an independent top-down checker by a
  fresh-context reviewer (no disagreement on 1255 proofs, 75 300 mutants
  and 600 000 random terms); the derivation view inserts `?d`/`?c`/`?w`
  only where needed; JSON tags are frozen. Accepted deviations: multisets
  as sorted vectors, no ILL rule tags (every ILL rule is a classical node
  on the lowered sequent), intuitionistic checking refused until step 8
  supplies the side reading, no postcard. Open items assigned: the ILL
  one-succedent check and two-sided view (8), `CheckError` with formulas
  and the `check` command's mode (4), affine `Weaken` placement and the
  dyadic term shapes (7), axiom links from `Node::Ax` (5). Nullary Mix and
  a canonical node order stay open until something needs them.
- 2026-09-29: step 3 reviewed and accepted. Seven commits, "Add interval
  counts per occurrence" to "Document the focused engine"; all checks pass
  including `nix flake check`. The engine is the spec's MALL-Seq with
  units and Mix as switches, a memo of stable sequents (cleared when
  full), a counted recursion depth with `Reason::RecursionLimit`,
  `Reason::ContextTooWide` above 63 members, and pools that keep the hot
  path allocation-free; `prove`/`prove_until`, `Options`, `Outcome`,
  `Verdict`, `Reason`, `Statistics`, `Engine` are the front door. A
  fresh-context reviewer compared it with an independent unfocused prover
  on 1.43 million sequents with no disagreement. Two corrections to the
  spec are recorded in the report and in `.claude/rules/core.md`: a `0` in
  a stable sequent is fatal only when no member has a `⊤` below it, and
  the literal-only failure holds only without Mix; also `⊥` and `⊤` factors
  do not force a split. Performance follow-ups (branch-and-bound splits,
  atom bias, tighter counts, memo key arena, the `3^k` cost of Mix) become
  step 13b, driven by step 13's numbers. Prompts 4, 6, 7, 8, 12 and 13
  amended.
- 2026-09-29: step 4 reviewed and accepted. Ten commits, "Give fragments,
  modes and search outcomes a JSON form" to "Refuse to check
  intuitionistic proofs instead of calling them invalid"; all checks pass
  including `nix flake check`; the CLI was exercised by hand. The binary
  is `linlog` with `prove`, `check` and `seq print|json|fragment`; exit
  statuses 0/1/2/3 for provable/unprovable/error/unknown; `--format json`
  writes an outcome that `check` reads back; `ctrlc` is the one new
  dependency; the search always runs on a spawned thread sized from
  `--recursion-limit`. Extension points for engines and formats are in
  the report and now cited by prompts 5, 7, 8, 9, 10 and 11. The README
  was rewritten to describe what exists ("What exists and what is
  planned") and to link the API documentation; `conduct.md` now asks
  every step to keep it current. The repository's description and
  homepage on GitHub point at the Pages site. Follow-ups left open: the
  text renderer is slow on huge derivations (the export steps emit per
  inference instead), `check` could fall back to the file's mode.
- 2026-09-29: step 5 reviewed and accepted. Seven commits, "Add proof
  structures over the occurrence forest" to "Document proof nets"; all
  checks pass including `nix flake check`; `--format net` tried by hand.
  `ProofStructure` with O(1) `link`/`unlink`, the Danos–Regnier criterion
  through Yeo's deletion test reduced to bridges (colours implicit),
  witnesses for cycles and disconnections, sequentialization by the
  splitting-tensor lemma, `from_proof`, text and JSON forms. A
  fresh-context reviewer compared it with switching enumeration and Danos
  contractibility on 413 745 structures with no disagreement. Accepted
  decisions: no `ena` (a sixty-line union-find with an undo log), no stored
  colours, `Scratch` explicit for the hot loop, links as a stack. The spec's
  sequentialization test was wrong (deleting a `⊗` and counting components
  under a switching cannot distinguish); the correction, with step 3's,
  is now an "Errata" section at the top of the spec. Follow-ups left open:
  `sequentialize` recurses (step 6 runs it on the search thread), the
  witness isolation is quadratic on the error path, Guerrini's linear
  criterion and sequentialization if profiles ask.
- 2026-09-29: plan restructured on the author's request. Interactive
  proving (D13) is new step 9 and the later steps moved up by one (10
  LaTeX/Typst, 11 SVG, 12 certificates, 13 parallel, 14 benchmarks, 14b
  performance, 15 later); optional cargo features (D14) gate the
  interactive state and the exporters; prompts 7, 8, 10, 11, 12 and 15
  amended for both. The CLI's code became the library `linlog_cli` with a
  one-line binary so that rustdoc lists both crates in one tree.
- 2026-09-29: step 6 reviewed and accepted. Four commits, "Search axiom
  linkings with incremental pruning" to "Document the net engine"; all
  checks pass including `nix flake check`; the engine was exercised by
  hand. Minimum-remaining-values choice with forward checking, both O(1)
  rejections, the exact test at the spec's cadence (`Options::test_period`),
  symmetry breaking for equal literal conclusions (the spec's key for
  compound copies is unsound across groups and was not implemented), an
  explicit stack, `Engine::Net`, `Outcome::net`, per-engine statistics. A
  fresh-context reviewer compared it with brute-force enumeration of all
  linkings on about 54 000 cases with no disagreement. The timings decide
  a routing question the plan had left to D8: the net engine is linear on
  distinct atoms and wide contexts (13 999 occurrences in half a second
  where the focused engine gives up) and loses by orders of magnitude on
  Horn encodings with repeated literals. The planning session changed the
  dispatch ("Route MLL with repeated literals to the focused engine"):
  unit-free MLL goes to `net` only when no literal occurs more than twice;
  D8 updated, step 14 tunes the threshold and measures the follow-ups
  (leaf symmetry breaking, a per-atom balance over skeleton components, a
  portfolio), now listed as 15b' for the performance pass. Prompts 8, 13
  and 14 amended.
- 2026-09-29: step 7 reviewed and accepted, after a first attempt whose
  reply exceeded the output token limit (the limit is raised to 128 000
  in `.claude/settings.json`, and `conduct.md` warns against composing a
  module in one reply). Thirteen commits, "Add exponentials and affine
  mode to the focused engine" to "Keep the large generated sample to the
  fragments without exponentials"; all checks pass including
  `nix flake check`; the engine was exercised by hand. Dyadic sequents
  with `Θ` as a set and `Γ` as a bitset plus a sorted list of extra
  copies, a per-branch copy budget deepened from 0 to `Options::copies`
  (default 3), memo entries `Proved`/`Failed(Complete)`/
  `Failed(Exhausted(r))` merged so that validity only grows, an
  ancestor-repeat loop check whose failures are not memoized, both
  initial rules, `Reason::CopyBound`, `--copies`. A fresh-context
  reviewer ran an independent unfocused dyadic prover on 5 200 random
  sequents at every bound with no disagreement in linear mode, and
  showed the spec's affine supermultiset-ancestor prune unsound (426
  wrong refutations; `⊢ ?(a ⅋ ~a)` is provable only through a stable
  sequent containing its ancestor). The prune is gone, affine mode is the
  bounded search with weakening, D8 and the spec's errata say so; whether
  a sound and useful affine prune exists stays open (15a'). Further spec
  corrections recorded by the session: a `⊤` below a `?` or `!` disables
  the interval check, a `0` is not fatal when a `Θ` member absorbs, the
  literal-only failure is wrong with a non-empty `Θ`. Follow-ups for
  the performance pass (identical members, nested forced factors,
  per-level restarts, a hashed loop check) are in 14 and 15a'. Prompts 8,
  9, 13 and 14 amended.
- 2026-09-29: step 8 reviewed and accepted. Nine commits, "Recognise
  intuitionistic sequents by shape" to "Add ILLTP-style problems as a slow
  test"; all checks pass including `nix flake check`; intuitionistic mode
  was exercised by hand on the CLI. D1 held: `Reading` reads the one-sided
  arena two-sided by Lamarche's polarization (`Position`, the goal, `⊸`
  recovered, `Γ ⊢ A` printing, `ShapeError` otherwise), the checker adds
  the one-succedent condition as three bottom-up rules, the two-sided
  engine is the focused engine given the reading (one constraint, in the
  `⊸L` split), unit-free IMLL goes to the net engine by the embedding
  (proved sound in the report), and the additive fast path decides two
  additive-only formulas in every mode. A fresh-context reviewer compared
  everything with an independent two-sided prover on about 60 000
  sequents and caught one bug (the additive path's `⊕` choice, fixed). The
  planning session's decisions: the reading's tie-break among `⊤`/`0`-only
  roots (the written succedent is lost; the verdict never differs) is
  parked as 15a'' rather than changed, since fixing it touches the arena's
  canonical form and JSON; D8 rewritten with the three intuitionistic
  rows; the model and effort choices re-evaluated ("Why these models and
  efforts": the Opus steps 10, 11 and 14 move to `xhigh`, nothing else
  changes). Prompts 9 to 15 amended with what the reading, the two-sided
  view and the goal search now offer.
- 2026-09-29: step 9 reviewed and accepted. Seven commits, "Search from a
  goal instead of the roots" to "Document interactive proving"; all checks
  pass including `nix flake check`; `linlog interact` was exercised by hand
  in every mode (root `?w`, `?c` under a `⊗` with `!` above, affine `wk`,
  Mix, `⊤R` and `0L`, the additive path off the roots, `!c` with `!R`
  two-sided, the error paths). D13 held as written: `Interactive` is a
  top-down arena of the view's `Inference`s with `Rule::Open` leaves,
  formulas addressed by position, validation at application time complete
  for the checker (R1 and R3 two-sided, R2 implied), `undo` by truncation,
  search from any goal through the new front door `prove_goal` (the net
  engine stays with the roots), the finished tree translated back to a
  dyadic term with `Quest` at each `?` formula's entry and checked, JSON
  with a replayed history; D14's `interactive` feature is on by default and
  the CLI enables it. A fresh-context reviewer drove about 106 000 random
  rule applications and 2 500 completed derivations against its own rules
  and caught a Mix bug and several over-rejections on reading a state
  back, all fixed and pinned. The planning session fixed two CLI nits
  itself (a refused `close` printed its message twice through the error
  chain; `--state` ignored the mode flags instead of refusing them), one
  commit. Prompts 10 to 13 and 15 amended: `Rule::Open` leaves for the
  exporters (one shape, a partial derivation in each snapshot set), the
  certificates refuse open goals and export the term's derivation, the
  parallel layer serves `prove_goal`, the web front end's plan starts from
  the report's list of calls, and the interactive follow-ups (net engine
  on a sub-forest, stored positions, nullary Mix) are 15g'.
- 2026-09-29: step 10 reviewed and accepted. Eight commits, "Print
  formulas and sequents for LaTeX and Typst" to "Document the LaTeX and
  Typst exports"; all checks pass including `nix flake check` with the
  new `export` check (pdfLaTeX and Typst compile every snapshot and two
  CLI outputs, offline); the formats were exercised by hand on `prove`,
  `check`, `seq print` and `interact show`, and two Typst snapshots were
  rendered to PNG and looked right. D6 and D14 held: one symbol table per
  target over one printer with `Display`'s bracketing, an explicit-stack
  walk so the emitters never recurse over the tree, `Form` for fragment
  versus standalone, the `latex` and `typst` features, and the feature
  check switched to `--each-feature` plus `--feature-powerset --depth 2`
  as D14 asked at the fifth feature. Decisions accepted: an open goal is
  its sequent under vertical dots with no bar in both targets (neither
  package draws a dotted bar per inference), Typst connectives as Unicode
  characters since Typst 0.15 renamed `times.circle`, the TeX Live
  closure (435 MiB, from the cache) kept for the only proof that the LaTeX
  compiles. Known limit: curryst refuses trees above about eleven
  inferences, recorded as 15g''. The author chose Euler math for every
  drawing of sequents and derivations (D12 amended): step 11 lays SVG out
  from a committed advance table of Euler Math with `textLength` as the
  safety net, and switches the step 10 standalone documents to `eulervm`
  and the Euler Math font (item 1a). Prompts 11, 12, 13 (the cargo-hack
  commands) and 15 amended.
- 2026-09-29: step 11 reviewed and accepted. Seven commits, "Add an SVG
  writer with a fixed-advance layout" to "Document the SVG export"; all
  checks pass including `nix flake check`, whose `export` check now also
  renders every SVG snapshot and two CLI drawings with resvg and Euler
  Math as the only font, with any tool output fatal; the planning session
  rendered every snapshot and three CLI drawings (a twelve-inference
  tree, a net with a crossing, a partial derivation) to PNG and they look
  as intended. D12 as amended held: a committed table of Euler Math's
  advances (202 characters, the script that printed it in the report),
  integer coordinates in thousandths of an em, `textLength` on every text
  run, one pass up and one down the tree over the explicit-stack walk,
  nets as formula trees under half-ellipse links of one shape (nested
  pairs nest, interleaved pairs cross), switching cycles highlighted.
  Item 1a done: the standalone LaTeX documents load `eulervm` and the
  Typst documents set Euler Math. Decisions accepted: no `svg` crate;
  atom letters as mathematical italic code points (Euler has no italic
  face); `--standalone` refused for the one-form SVG formats;
  `--format net-svg` rather than a `net` subcommand; verdicts as XML
  comments with `-` written as U+2010 since `--` cannot appear in one;
  roxmltree as a dev-dependency for the structural tests. Prompts 12 and
  15 amended: the certificates take `Form` (two natural forms) and follow
  `modules/export.nix`'s shape for their check; the web front end's plan
  gets the report's calls and ids; the SVG follow-ups (per-formula ids
  for clicks, anchors at the atom, a nesting-safe arc cap, disconnection
  colouring) join 15g''.
- 2026-09-29: after the step 11 review, the author asked for two things,
  recorded before step 12 runs. The LaTeX and Typst output must never set
  a font, standalone documents included, since users paste it into their
  own documents and want visual consistency: D12 now says so, and the
  removal of step 11's `eulervm` and Euler Math lines is 15h (Euler stays
  for SVG and the web). Visual outputs must be configurable through the
  library, designed for the CLI, the web front end and any other wrapper
  at once: new decision D15 (one plain-data options value per output
  feature, with defaults and serde, presets as values, no hidden
  constants), a paragraph in `conduct.md` so every later step designs
  that way, 15h as the item that retrofits it to the exports (open-goal
  shape, label convention, alignment, comments, the SVG font and its
  advance table, presets, the CLI's `--style` flags), and a note in
  prompt 12 applying D15 to the certificates from the start.
- 2026-09-29: step 12 done, three commits ("Export derivations as Rocq
  scripts for NanoYalla", "Check the Rocq certificates in nix", "Document
  the Rocq certificates"); report `reports/12-certificates.md`. The
  kernel is NanoYalla 1.1.3 from Click & coLLecT, as a non-flake input
  pinned to a commit and built by the `rocq` check with nixpkgs' Rocq
  9.1.1, whose closure (1.2 GB from the binary cache) is the cost of
  keeping the check in `nix flake check`. Intuitionistic proofs are
  certified as the classical proofs they are (Yalla's `ill` needs full
  Yalla with OLlibs, which nixpkgs lacks, and has no derived-rule layer);
  a Yalla `ill` target, `show rocq` in `interact`, a `--lemma` flag and
  the Lean target join the follow-ups. D15 held: `rocq::Options` (lemma
  name, prelude) is the whole configuration.
- 2026-09-29: step 12 reviewed and accepted (the entry above is the step
  session's own). All checks pass including `nix flake check` with the
  `rocq` check; the planning session built the kernel locally from the
  pinned input and compiled ten further certificates from the CLI (a
  distribution over `⊕`, three copies of a `!`, a chain of `⊸L`s with
  `⊤`, four-way `⊗` nestings in both orders, two contracted `!`s under a
  four-way `⊗`, `⊤` and `⊥` with contexts, the four units, a `⅋` inside a
  `⊗`), all accepted with no output. D6 and D15 held: the exporter is a
  pure function of the derivation, tracks the list Rocq shows for every
  goal so that one exchange per `⊗` suffices, refuses Mix, affine
  weakening and open goals before writing anything, and `Options` (lemma
  name, prelude) is its whole configuration. Decisions accepted: NanoYalla
  over Yalla's kernels (derived rules at a position, builds with nixpkgs'
  Rocq 9.1.1 and the standard library alone, what Click & coLLecT users
  have), pinned as a non-flake input rather than vendored (LGPL stays out
  of the tree); a `Lemma` with `formula` binders, so the certificate is
  schematic in the atoms; constructors rather than the kernel's
  notations; intuitionistic proofs certified as the classical proofs they
  are, which sidesteps the reading's ambiguity; the check kept in
  `nix flake check` despite the 1.2 GB closure, since it is a cached
  download. Prompts 13 and 15 amended: 13 notes that the exports need no
  parallel work and how to run one check alone; 15i collects the second
  kernels (Yalla `ill` with the ambiguity in its statement, Lean once it
  has units, the `ex_t_r` chain for wide sequents) and 15h the
  `--lemma`/`--prelude` flags and certifying a finished `interact`
  session.
- 2026-09-30: step 13 reviewed and accepted. Six commits, "Add the
  parallel runtime behind a feature" to "Measure parallel speedups"; all
  checks pass with and without the feature, including `nix flake check`;
  the planning session read the runtime, the focused engine's parallel
  layer and the net engine's cubes in full, timed a 3-Partition
  refutation in release (one thread past a 90 s limit, eight threads
  exhaustive in 51 s), checked the parallel time limit and a parallel
  `close` in `interact`, and fixed one pre-existing nit the report named
  (two test imports of the nets module unused without default features,
  now gated on `parse`). D7, D9, D10 and D11 held: rayon behind the
  `parallel` feature, off by default and on in the CLI, one pool per
  call and no global; cube-and-conquer as nested fork-join at the first
  two choices of a branch with and-parallel `&`, every alternative on a
  worker so the choice's cancel flag reaches it; a sharded memo whose
  merge under the shard's lock is the compare-and-swap D10 asked for; one
  shared arena so `Proved` entries mean one node to every worker; the
  net engine's cubes from a counter; the caller's stop closure polled on
  the calling thread once a millisecond, so no `Send` bound and no API
  change; `--jobs` and `--deterministic`; every level of the copy bound
  searched to its end, so a parallel run may return another proof and
  never another decided verdict, which the tests and the step's
  fresh-context fuzzer (about 20 000 parallel runs, no mismatch) pin. The
  fuzzer's one real finding, an alternative run in place that no sibling
  could cancel, was fixed in the step. The numbers: 6× on 8 threads for
  wide or-trees, 7× for the net engine's cubes, little for memo-bound
  families, the portfolio nothing. Decisions accepted: nested fork-join
  over a static cube list, a shared arena over relocation, no `dashmap`,
  no thread sanitizer on stable Rust, a timing test over criterion.
  Prompts 14 and 15 amended: 14 gets the baseline-row rule, the pool's
  per-call cost, the generators to reuse from the ignored `speedups`
  tests and the portfolio's status; 15j collects the parallel follow-ups.
- 2026-09-30: step 14 reviewed on its intermediate state and accepted as
  far as it goes. Ten commits, "Read LLTP problems" to "Report the
  machine's noise and how the baseline guards against it"; all checks
  pass including `nix flake check` with the new `bench` check. Delivered
  and sound: the LLTP reader (`linlog::lltp`), seventeen families with
  verdicts by construction (`linlog::families`, the engines' tests now
  use them and the ignored timing tests are retired), the harness
  (`linlog-bench`: a child process per run, CSV with counters, CPU time
  and run-queue wait, Markdown summaries), a resumable, detached,
  memory-capped baseline script, and one engine fix outside the brief
  that was right to make (the focused engine polled its stop condition
  only at stable sequents, so a 2 s limit ran past five minutes on a
  Petri net; it polls every 4 096 splits now). Not delivered: the
  baseline. A first run died at 02:03 when a reviewer's scratch checker
  took 62 GB and the kernel's OOM killer took the terminal with it; a
  second shared the machine and was stopped; the overnight run was
  cancelled because the machine cannot be used exclusively any more. The
  report's numbers are therefore preliminary upper bounds. What they
  show, machine-independently: the focused engine enumerates splits (the
  unsolvable 3-Partition at bins of four 52.6 s, Mix over ten pairs
  217 s, QBF over twenty variables about 100 s, sixteen counter tokens
  undecided, 651 Petri nets beyond the 63-member limit, 895 at the
  recursion limit); the net engine loses by orders of magnitude on equal
  literals within one tree and wins by as much on wide sequents, and no
  multiplicity threshold separates the two (the step's reviewer produced
  the counterexample that kept `NET_MULTIPLICITY` at two); intuitionistic
  mode beats the classical search 2× to 27× on Horn-like families; 18 %
  of the ILLTP problems reached are decided in 5 s; fourteen LLTP headers
  contradict their problems. The planning session fixed four references
  to a results file that does not exist yet and one plan reference in a
  script comment (one commit). Decisions: the baseline becomes 14c, taken
  once after 14b by resuming step 14's session when a night is free, so
  the machine is needed once and not twice; 14b is written
  (`14b-performance.md`) to measure by the engines' deterministic
  counters and pinned CPU time on a shared machine, with its own
  before-and-after target set; `conduct.md` gains the rules for a shared
  machine (capped scopes for scratch programs, nothing on every core
  unasked); the models and efforts were re-evaluated ("Why these models
  and efforts": 15h to Opus 5.5 at `xhigh`, 15d to `xhigh`, the rest
  unchanged); 15 gains 15k for the benchmark follow-ups and the routing
  feature for the net engine in 15b'.
- 2026-09-30, later: the author pointed out that step 14 did not
  complete, which is right and was understated above: the step owed a
  baseline and recorded none. Three corrections. The rows of the run that
  got furthest existed only in the step session's scratch directory under
  `/tmp`; they are now committed as `bench/preliminary/` with their
  summary, so the numbers the plan argues from have their data. The
  report's header said the baseline was scheduled for a night that was
  cancelled; it now says the step is incomplete in that respect and that
  the baseline is 14c. And 14b no longer assumes a record of the engine
  before its changes: it checks its set-up against the preliminary
  counters and takes a whole sequential pass over the ILL library before
  and after on one pinned core (item 1a), which is the LLTP-wide
  comparison the missing baseline would have given.
- 2026-09-30, numbering and the second run of step 14: the author can
  give the machine to the benchmarks from 20:00 to 07:00 on two nights,
  so the baseline is taken twice after all, before and after the
  performance pass, and step 14 is run again to be completed rather than
  left open. `14-benchmarks.md` is rewritten for that second run: what is
  built, what failed and why, the slot, and what remains (check the
  harness and the machine by day, keep every baseline in a directory of
  its own with the commit it measured, start and stop the run unattended
  within the slot, give the author the two blocks only root can run, do
  not poll overnight, finish the report in the morning); what the step
  first asked for is kept below it. The labels are whole numbers from
  here: the performance pass is step 15 (`15-performance.md`, which now
  starts from the baseline and leaves the whole-library and all-core
  numbers to step 16), the second baseline with the comparison of the two
  is step 16 (`16-baseline.md`), and `15-later.md` is `later.md` with its
  sketches numbered 17 to 26 and its follow-ups as lists by area. The
  mapping from the old labels is under the step table; this log and the
  reports keep the labels they were written with. Step 15 waits for step
  14's baseline, since the baseline measures whatever is checked out at
  20:00.
- 2026-09-30, the later work is not planned yet: on the author's wish the
  sketches in `later.md` lose their numbers and their order and become
  candidates, and a new step 17 (`17-assessment.md`, Fable 5.1 at
  `xhigh`) assesses the state of the repository, the two baselines and
  every candidate (worth, feasibility, cost, interactions, order), puts
  the decisions that are the author's to the author, and then plans the
  steps from 18 as the author decided, prompts included. It is the one
  step that stops to ask. A candidate is added at the author's request: a
  general code audit with the refactoring it justifies, behaviour
  unchanged, with the engines' deterministic counters as the regression
  oracle.
- 2026-10-01: step 14's baseline reviewed and accepted; the step
  continues with a supplement in the night of 2026-10-01 and its report
  is finished the morning after. Ten commits of the second run so far,
  "Keep every baseline in a directory of its own and run it unattended
  in the night slot" to "Report the progress of the reruns"; all checks
  pass including `nix flake check`; `core/`, `cli/`, the Cargo files and
  the toolchain are identical to the measured commit. The baseline is
  taken: 21:23 to 06:45 on commit `b53cb17c6831`, every stage complete
  before the 07:00 stop, no scheduled job in the run, the sequential
  rows waiting for a CPU 0.07 % of their time; `bench/results/2026-09-30/`
  holds the rows and `starts.txt` the commit, `bench/RESULTS.md` the
  tables, `bench/preliminary/` is gone, and the documentation no longer
  says the baseline is pending. The planning session checked the
  report's counts against the rows (638 proved and 99 refuted of 4 495
  intuitionistic problems; 984, 983, 898, 845 and 47 unknown by reason;
  209 kills and 5 aborts at sixteen threads; the preliminary verdicts and
  counters reproduced exactly) and the unattended path against the
  journal (the unit waited one minute for the load to fall, the timers
  it paused, the stop timer firing on an inactive unit). The numbers
  confirm step 13's speedups (6.1× at eight threads on the unsolvable
  3-Partition, the net engine's cubes 6.3–7.0×, 11.8–13.6× at sixteen),
  show sixteen threads a net loss on LLTP and the portfolio worthless,
  and make the two-sided engine's gain library-wide (never fewer
  decisions, 1.36× in the median on the Petri nets). Two findings go to
  step 15 as defects, not tuning: the stop condition is missed inside a
  long split enumeration (a Petri net examines 1.8 billion splits at one
  stable sequent and stops after 242 s under a 5 s limit; 90 one-thread
  and 166 sixteen-thread runs ran past the harness's kill; the CLI's
  `--timeout` has the same hole), and the proof arena grows without
  bound under a failing enumeration (aborts at 16 GiB). Accepted: the
  first night's `parallel-net` filter dropped the MLL 3-Partition
  family, fixed for the supplement; the LLTP library's one malformed
  file is repaired in the flake's fetch; `--grace` and `FAMILY/NAME`
  filters in the harness; stage 4 from an explicit `bench/reruns.txt`,
  since whether a killed run can finish is known only by running it.
  Not accepted as practice: the step ran about three hours of probes by
  day on the efficiency cores to choose that list, against the rule,
  until the author stopped it; `conduct.md` now says a measurement the
  step does not name is asked for first. Nits for the final report: the
  mismatch count is 25 files in 26 rows (23 distinct headers plus two
  further translations of a known one), and the step edited one line of
  `15-performance.md`, which the protocol reserves for this session
  (harmless, a heading's name). Prompts 15 and 16 amended: 15 gets the
  two defects as requirements with the stop-miss instance in its target
  set, 16 the two-night shape of the first baseline, `reruns.txt` run as
  it stands, the evening block before 20:00 and the killed rows as the
  place to look for step 15's fixes.
- 2026-10-02: step 14 reviewed and accepted in full. Four more commits,
  "Add the night of 2026-10-01 to the baseline: the reruns and the net
  engine's cubes on MLL 3-Partition" to "Finish the step 14 report with
  the night of 2026-10-01"; all checks pass including `nix flake check`;
  the engines are still those of `b53cb17c6831` (the supplement's start
  names `5b2d49de6880`, which adds `plan/` and the harness's kill and
  filter). The supplement ran from 20:00 to 21:27 on an idle machine,
  the author's block pasted before the slot this time, after a reboot at
  19:29 had dropped the transient timers and they were armed again. The
  planning session checked the report against the rows: 95 reruns, of
  which 81 end cleanly (75 timeouts, 4 at the copy bound, 2 proofs), 7
  abort and 7 are killed at 605 s; the net engine's cubes on MLL
  3-Partition (59.7 s on one thread at five bins, 13.0× at sixteen);
  26 mismatch rows on 25 files, as the report now says. What the
  supplement settled: the kills on the library's largest files were the
  load, not the search (16 s where the kill came at 10.5 s); the five
  aborts at sixteen threads were the 12 GiB cap on a pool, not the
  arena; the arena defect is real on one thread (seven more aborts);
  and a missed stop is also a late verdict (two Petri nets proved 21.6 s
  and 552 s into a 5 s limit, which `summary` counts as solved). One
  planning concern from the durations: stages 1 to 3 and the supplement
  took 10 h 50 min of the 11-hour slot against the script's estimate of
  10 h 30 min, and step 15 will make 845 problems searchable that were
  refused at once, so step 16's night may not fit; its prompt now asks
  for the estimate by arithmetic, a word to the author before the night,
  and a second night by the resume rather than dropped rows. The
  planning session made one fix of its own in `.claude/rules/bench.md`
  (the timers are transient; what a resumed baseline's starts must
  share). Prompts amended: 15 (the corrected account of the aborts, the
  two TokenRing nets as targets, the crashed child's whole error output
  in the log), 16 (the estimate and the slot, the transient timers, late
  verdicts kept apart in the comparison), and `later.md` (the Petri-net
  and net-engine candidates' numbers, the parallel follow-ups with the
  CLI's default thread count and the portfolio's removal as questions
  for step 17, the benchmark follow-ups brought up to date).
- 2026-10-02, the slot of step 16: the author expects to be able to give
  the machine earlier than 20:00 on that night, and the end is
  negotiable. Prompt 16 therefore has the session estimate the run
  first, propose a slot that holds all of it with a margin and arm with
  `--slot`, a second night being the fallback only if no slot the author
  can give is long enough.
- 2026-10-02, constant factors in step 15: the author asked whether the
  performance pass also changes data structures. As written it did so
  only where an item needed it, and nothing in the plan scheduled the
  small-set specialisation that D3 names as the optimisation that pays
  (`OccSet` is a boxed slice at every size) or any profile. On the
  planning session's recommendation, accepted by the author, prompt 15
  gains item 7: after the algorithmic items, one profile of the targets
  still time-bound and at most three changes of representation, each
  local, leaving every sequential counter bit-identical (the proof that
  behaviour is unchanged) and gaining a tenth of pinned CPU time; no new
  type parameters (D2, D3); what is not taken becomes a ranked list for
  the code-audit candidate. The target set gets a third label so that
  step 16 can attribute the gains.
- 2026-10-02, the certificate candidate: on the author's questions the
  planning session read NanoYalla and Yalla at their sources. NanoYalla
  is a 48-line trusted definition of cut-free one-sided LL with a proved
  positional layer; Yalla is the meta-theory behind it, and its
  `microyalla/nanoill.v` is a standalone two-sided ILL kernel, which
  corrects step 12's report (no full Yalla and no OLlibs are needed for
  intuitionistic statements, only a positional layer). The author
  decided the shape of the "Second certificate kernels" candidate: the
  NanoYalla export stays as the compatibility target, and everything
  new is a Rocq library of linlog's own, written from nothing, with the
  certificate as data (the proof term, a checker as a function and its
  soundness theorem) and optional bridge modules to NanoYalla's and
  Yalla's definitions; a fork of NanoYalla that adds kernels beside the
  unmodified one is the smaller alternative. `later.md` has it.
- 2026-10-02: step 15 reviewed and accepted. Twenty-eight commits, "Send
  a crashed child's whole error output to the run's log" to "Report the
  performance pass"; all checks pass (clippy, tests with 120 in core,
  deny, `nix flake check`). The focused engine searches the splits of a
  `⊗` by their counts instead of enumerating submasks (no width limit:
  `Reason::ContextTooWide` is gone), chooses among interchangeable
  occurrences canonically (same term, same position: one lemma carries
  the split rule, the focus candidates and the memo), shares complete
  failures among interchangeable sequents, picks the atom bias from the
  sequent's shape, forces the split of a tensor of positive literals,
  runs chains of `?` rules and forced splits in loops, and keeps only
  the proofs of memoized sequents in its arena. Both defects of the
  first baseline are fixed and pinned: the stop is polled on a counter
  of its own inside the split search, and a refutation's memory no
  longer grows with the splits tried. On the target set 6 of the 7
  family runs that timed out are decided in milliseconds (`mix` at
  eleven pairs is not: `3^n` memo lookups, which no change here
  touches), the unsolvable 3-Partition at bins of five went from 292 s
  to 0.35 ms, the counter with 16 tokens is proved for the first time.
  The item on constant factors took three changes at identical
  counters, left `OccSet` and link-time optimisation alone for lack of a
  target (D3 amended), and its ranked list is in the report. One option
  was added, `Options::bias` (`--bias`), because with exponentials no
  rule wins: the factor rule proves 23 of 109 sampled LLTP problems
  against 11 and loses 3 of those at the copy bound of 3, and 48 with a
  bound of 10. Two fresh-context reviews compared the engine before and
  after on 351 560 generated cases with no contradicting verdict, the
  split search against a brute force, and found three defects that were
  fixed in the step (cut failures shared through canonical keys kept
  sequents at the copy bound for good; a level of recursion per link of
  a left-nested tensor of literals; the factor bias in affine mode).
  The planning session read the split search, the canonical keys, the
  forced rules, the arena and the parallel layer, and checked what the
  reviews had not: every LLTP row the first baseline decided, rerun at
  5 s with the new engine (1 890 rows of its three sequential passes),
  has the same verdict but one, the Petri net `IBM5964_1_1`, proved in
  1.8 s before and in 42 s now under the default bias (0.08 ms under
  `--bias factors`): a loss at the limit from the changed order of the
  search, not a wrong verdict; a 2 s limit on the net that ran 242 s
  past its limit ends after 2.00 s on one thread and on four; eight
  target rows reproduce `after.csv`'s counters; all families at 5 s
  give no verdict against a known one; `linlog interact` closes goals
  off the roots in classical, Mix (four threads) and intuitionistic
  affine mode, which the step's reviews had not covered. Accepted
  deviations: decisiveness at the copy bound moved on 17 of the
  generated cases (decided one bound later) and 299 the other way,
  which the engine's contract allows and the prompt's wording did not;
  `splits` and `memo_hits` changed their meaning; `Reason` lost a
  variant; the step rewrote the follow-up lists of `later.md` it had
  taken up. Fixed here, in two commits: two statements of the rules file
  that the step had left stale (the net engine's wins over the focused
  one, which no longer hold on the wide families, and the JSON example
  of the removed reason), and what a session does when signing times
  out, in CLAUDE.md, since the step's last commits had to wait for the
  author when the passphrase's cache expired. Decisions D8 and D3
  amended. Prompts amended: 16 gets "What step 15 left you" (the
  counters' new meaning and the target set as the set-up check, the
  sequential LLTP passes at about three and a half hours each, the
  reruns' problem sets fixed to the first baseline's, the one known
  loss, two `--bias factors` passes over the library, larger family
  sizes, focus against net for the routing); 17 gets the bias and the
  routing as questions of its assessment; `later.md` has the changed
  premises of the net-engine and Petri-net candidates and what a
  combined bias default must settle.
- 2026-10-02, the default bias before the night: the planning session
  had recommended leaving the default to step 17, with step 16 measuring
  both rules; the author asked for it to be dealt with, so that the
  second baseline measures the engine users get. It is engine work with
  a soundness side (what two searches may share, what `Unprovable` and
  the copy bound mean under a combination), so it is a second session
  of step 15, as step 14 had two, on the same model and effort and with
  the same command: `15-performance.md` now opens with that session's
  prompt (a default that with exponentials uses both rules, never
  answers less than the rarer-literal rule does today, takes the
  forward chaining's gain without the user raising the copy bound,
  starves neither rule under a limit, and shares between the two
  searches only what holds under both; the explicit biases unchanged as
  the oracle; the target set under a new label and the planning
  session's rerun of every row the first baseline decided as its
  check; a differential review against the commit it starts from) and
  keeps the first run's below it. Prompt 16's passes under an explicit
  bias become the record of the default's components, and its exact
  list is settled at the review of that session; prompt 17 assesses the
  combination instead of choosing a default.
- 2026-10-02 (evening): the second session of step 15 reviewed and
  accepted. Eleven commits, "Decide a sequent with exponentials under
  both biases" to "Report the review of the default bias and what it led
  to"; all checks pass (clippy, the tests with 122 in core, deny, `nix
  flake check`). On a sequent with exponentials in linear mode
  `Bias::Auto` now runs two searches of the unchanged engine, the
  backward one (rarer literal, within `Options::copies`) and the forward
  one (factor rule; on a Horn program without Mix within the larger of
  that and the new `Options::forward_copies`, 30), each with a memo and
  an arena of its own, and answers with the first that decides. They
  share nothing, which makes the contract an identity rather than an
  argument per prune: with no stop the default decides whatever either
  explicit search decides. On one core they alternate in slices of
  counted work on two threads of which one runs at a time (nothing is
  restarted, the run is a function of the input); without the
  `parallel` feature they take turns from their start on growing
  budgets; on a pool they run side by side on a pool each. The numbers:
  50 of the 109 sampled LLTP problems proved at 5 s where the old
  default proved 11, the counter with 16 tokens in 404 stable sequents
  (473 232), the unreachable counter refuted; the 34 target rows
  without exponentials keep their counters. The session's reviewer
  compared start and head on millions of runs (no contradiction; the
  default never less than either explicit search; stops, panics and
  pools) and found two defects that were fixed: a forward bound applied
  to sequents that are no Horn programs made "unknown" slow (44 s for
  one that took 0.02 s), and a time limit was honoured late once the
  forward search had ended. The planning session read the scheme (the
  plan of the two searches, the Horn test, the baton, the merge) and
  checked by hand: every LLTP row the first baseline decided, 1 890 at
  5 s on one core, keeps its verdict, the lost net `IBM5964_1_1` proved
  in 0.2 ms (one row of the rerun, a `NeighborGrid` net, ended at 5.2 s
  while the machine was loaded and takes 3.9 s alone: the default costs
  the rows the backward search decides slowly 1.8 times, and those are
  the ones nearest the limit); the target file against the last; the
  options and messages of the CLI; a 300 ms limit on a hard net ending
  after 0.37 s on one thread and 0.34 s on four; the interactive
  `close` under the default; the two tests of the default without
  threads. Accepted with their reasons: `--copies` no longer bounds
  the forward search on a Horn program (`--copies 0 "!A |- A"` is
  proved; `--forward-copies` is the knob); a second thread under
  `--jobs 1` where threads exist; the bound's price, a slower "unknown"
  on Horn programs whose markings grow (45 of a reviewer's 2 000 random
  ones over a second, against 471 newly decided), which the author's
  word on practical use during the session weighs on and `later.md`
  keeps open; the contract holding only without a stop. Six measuring
  runs the prompt did not name were made without asking and are named
  in the report. One fix here: CLAUDE.md's verification row named the
  old target file. A follow-up found here: the Horn test reads the
  forest's roots, not the goal handed to `prove_goal`. The author also
  said during the session that the tool is meant for practical use,
  which is what the efficiency is for; `later.md` has "Problems from
  practice" (benchmark sets from practice, unchecked so far) and prompt
  17 weighs by it. Prompt 16 is final: the default passes, a `--bias
  rarer` pass and a `--bias factors --copies 30` pass over the library
  as the record of the two components, the rows nearest the limit
  named, `lltp-copies-10` for the question of the default copy bound,
  the portfolio measured once more before step 17 decides its removal.
- 2026-10-03: step 16 reviewed and accepted, with corrections. Eight
  commits, "Extend the families past the sizes the focused engine now
  decides at once" to "Report the second baseline"; all checks pass
  (clippy, the tests, both `cargo hack` runs, deny, `nix flake check`).
  Delivered: the second baseline, `bench/results/2026-10-02/`, one night
  (23:20 to 07:24) on one commit whose engines are step 15's, under the
  first one's set-up, with the later stages on the first baseline's
  problems and the intuitionistic library under each bias alone;
  `linlog-bench summary --before DIR` and `--against FILE`
  (`bench/src/compare.rs`); `bench/COMPARISON.md`; larger default sizes
  for six families. The planning session recomputed the report's counts
  from the rows (they hold: 737 to 2 047 intuitionistic LLTP problems
  within 5 s and 2 late, the nets 210 to 1 518 and 2 late; 969 under
  `--bias rarer`, 2 391 and 2 late under the forward search at 30
  copies; 67 nets and 288 other problems the forward search decides and
  the default does not, 2 nets the backward search decides and the
  default does not; a copy bound of 10 deciding 369 of 832; sixteen
  threads 623 against 586, 37 gained, none lost; the portfolio 627),
  checked that no problem has two decided verdicts in one mode across
  every file of both baselines and that all 9 795 proofs checked, and
  ran the command on the baseline's failures by hand, which is where
  the corrections come from:
  - *The 14 nets per pass that "ran out of memory" are proved by the
    search* in 49 ms to 2 s within 232 MB (each tried through `linlog
    prove --quiet --stats`; crash traces of all 14 in the harness end in
    `proofs::check::derive`). The check of the proof is what fills
    12 GiB, and through `Derivation::build` so does the command's
    default output: 6 GiB in 2.3 s on TokenRing-40, after the search,
    uncapped, where `--timeout` no longer applies. The report's "memory
    of the search" is therefore the checker's and the derivation's, the
    rows are verdicts the harness lost, and of all findings this is the
    one that can hurt a user. The search's own memory is `qbf/48#0`
    (the memo's table, some 15 MB a second) and four Philosophers nets
    under the raised recursion limit (`Counts::split` per level).
  - *The forward search's missed stop is minutes*: 140 s under `--jobs 1
    --timeout 5s` on `GPPP_G-PPP-1000-10_10_1`; the kill at 10.5 s hid
    it. A pool keeps the limit there.
  - *Late verdicts were counted twice* in the summary's wording ("2 049
    and 2 late" for 2 047 and 2).
  - *Three more wrong LLTP headers*, 28 files now: KLE069 in `KLE-01`,
    KLE078 and KLE086 in `KLE-cbn`, refuted under 10 and 30 copies, each
    with a classical countermodel (the translation lost a negation).
  - *Every core costs milliseconds*: the 2.9 times in the median is
    1.1 ms against 4.6 ms, and 106 problems are over 100 ms faster on
    sixteen threads against 15 slower, so the numbers do not argue
    against the command's default of every core.

  Fixed here, in a commit of its own: `.claude/rules/bench.md` (what a
  `crash` row on a large net is, and how to tell; the header count),
  `bench/COMPARISON.md` (the late counts, a paragraph on the crash rows
  and the headers) and README's count. The report keeps its text and
  ends with the corrections. Accepted as they are: stage 1's layout
  with a stream per bias pass; the size choices that missed (the
  counter at 64 tokens is proved in 81 s, `partition-no` times out at
  14 already); `compare.rs` without tests of its own (a printer whose
  output the README example and `COMPARISON.md` pin); the two contract
  losses at the limit, which `later.md` keeps. `later.md` has the
  corrected follow-ups (the check and the derivation first, the stop,
  the search's memory, the default thread count in absolute times), and
  three candidates added on the same day at the author's questions: a
  batch mode for the CLI, ordinary logic through its embeddings, and
  first-order linear logic. Prompt 17 gained "What step 16 left you",
  robustness as part of its reading of the baselines (by trying the
  command, since the rows hid two defects), and the default thread
  count and quantifiers among the author's questions. Next: step 17.
- 2026-10-03: step 17, in two parts, by its own session (this entry is
  the step's; its review is the planning session's to add). Part one,
  "Assess the project and the work ahead"
  (`reports/17-assessment.md`): the plan, the reports and the rules files
  were read by the session and the whole of `core/`, `cli/`, `bench/`,
  the flake and the documents by three sub-agents with file and line;
  two more matched the LLTP library's own result files against the
  baselines and checked every candidate's premises in the world outside.
  What it found by running the command rather than reading rows: the
  check, every drawn format, `interact`'s `close` and `linlog check`
  take 6 GiB on a proof the search finds in 43 ms, and no proof is
  checked in a release build unless it is drawn; a pool misses a 5 s
  limit by minutes on a 19 KB problem (two and four threads), and the
  net engine on a pool is quadratic on the wide sequents it is the
  default for; a JSON sequent with a repeated atom name is answered
  "unprovable" (the one wrong verdict); nothing bounds the memory or,
  by default, the time. Against the one prover LLTP records (a Maude
  prover, 1 342 problems) no verdict differs, and the default's copy
  bound of 3 is the whole difference (196 theorems lost; three with the
  bound lifted, and 158 gained). The net engine keeps its route, for
  width; the portfolio goes. One rule was broken: a sub-agent's probe
  with `--jobs 100000` loaded every core for five minutes.
  Part two, "Plan the steps from 18", after the author's answers
  (section 9 of the report has them as given): research and teaching
  are equal aims with the command first; sensible defaults with every
  one an option, throughout; one thread before a pool; quantifiers
  wanted, without cost to the propositional case; the API free to change
  until a release; the Rocq library named `linlog` under `rocq/`; every
  teaching object and every engine the dispatch can use wanted; a
  release, with the header report drafted and the author reminded;
  later, repositories and registries, with the release going out under
  the organization `linlog-prover` and the web front end's client in a
  repository of its own there, its bindings staying in the workspace. They are D16 to D22. Four points
  of the supervisor, passed on by the author, are in: the JSON defect is
  step 18's first commit; the search's limits are two steps (19 the
  time, 20 the memory and the inputs); step 18 owns the test run with
  debug assertions in the flake; `conduct.md` has the rule for
  sub-agents' briefs. Planned: steps 18 to 37 with a prompt each (18 to
  23 in full, the others with what is fixed, finished at the review the
  table names); `later.md` says where each candidate went and assigns
  every follow-up; `notes/distribution.md` has the facts on publishing,
  repositories and policies; README's list of what is planned follows
  the roadmap. Checked by the session: clippy and the workspace's tests
  pass at the head; no code changed. Next: step 18.
- 2026-10-03 (evening): step 17 reviewed and accepted, both parts. Five
  commits, "Assess the project and the work ahead", "Plan the steps from
  18" and two that record the author's later decisions (the organization
  `linlog-prover`, the web client's own repository); no code changed,
  and `nix flake check` passes. The planning session reproduced what
  the roadmap rests on: the JSON sequent with a repeated atom name
  answered "unprovable" for `⊢ ~A, A`; the net engine on a pool
  (`wide-m1` at 512 pairs 47 ms on one thread and 13.7 s on two, at
  1 024 pairs 204 ms against a 30 s limit); a pool missing a 5 s limit
  on `SYJ202+1.008` in cbv (5.2 s on one thread, 53 s on two, 35 s on
  four); the engines' check under `debug_assert!` only; and the
  comparison with the Maude prover's result files (196 theorems lost at
  the bound of 3, three with the bounds lifted, no verdict differing).
  These overturn what this log said on 2026-10-03 about the default of
  every core: the rows did not argue against it, the calls do, and the
  author chose one thread first. Passed to the session through the
  author and taken up: the JSON defect as step 18's first commit, the
  search's limits as two steps, the debug-assertion run owned by step
  18, the rule for sub-agents' briefs in `conduct.md`. Accepted as
  planned: twenty steps, 18 to 37, in the order of the report's section
  9; the models and efforts; D16 to D22; the prompts 18 to 23 in full
  and the later ones as what is fixed, to be finished here at the
  reviews their rows name; `notes/distribution.md`. Amended here:
  prompt 21 gets the count that sets the default time limit (of 288
  problems that larger bounds decide, 269 within 1 s and 282 within
  2 s; 445 that nothing decides would each wait the whole budget, where
  the author wants an undecided sequent not to be slow), so the budget
  is decided from that trade and 10 s is no longer the proposal; prompt
  18 names its seam should it take two sessions; the distribution note
  has the remote as it is (SSH) and README's `nix run` address among
  what a transfer touches; `handoff.md` is brought up to date. Open with
  the author: creating the organization and transferring the
  repository, after which the remote, CLAUDE.md and README follow here.
  Next: step 18.
- 2026-10-03 (night): the author created the organization
  `linlog-prover` and transferred the repository to it (D22). Here: the
  remote set to `git@github.com:linlog-prover/linlog.git`, CLAUDE.md's
  `origin` and README's documentation link and `nix run` address
  changed, `notes/distribution.md`, prompt 31 and `handoff.md` brought
  in line. The rustdoc is served at `linlog-prover.github.io/linlog`;
  the old Pages address no longer answers.
- 2026-10-03 (night), the organization's administration: the author
  gave the `gh` login the scope for the organization and asked to be
  asked before every administrative task through it; CLAUDE.md says so
  and a permission rule asks before any `gh` command. Done on the
  author's word: the organization's Actions policy now requires every
  action pinned to a full commit (both workflows already were;
  `.claude/rules/ci.md` says so). Read and left as they are: a base
  permission of read, all actions allowed, workflow tokens read-only,
  no rule on `main`. Deferred by the author: a rule on `main` against
  force pushes and deletion, after the first release (prompt 31 reminds);
  two-factor authentication as a requirement of the organization, not
  wanted now. The first CI and Docs runs under the organization passed.
- 2026-10-03: step 18, by its own session (this entry is the step's; its
  review is the planning session's to add), in one session, so the seam
  after item 3 was not needed. "Give equal atom names of a JSON sequent
  one atom" first (a name is an atom, as `optimize` and `add` meant it:
  the file is read as the sequent with the name once, and the
  assessment's file is proved). Then "Check a proof in memory linear in
  its size" (a node's sequent kept only while a later node reads it, as
  tables of its members; the first implementation kept as the tests'
  oracle, the same result and error on 1 300 engine proofs and 5 000
  mutants; a fresh-context reviewer compared the two on 27 000 random
  terms in six modes and found no defect), "Check every proof the search
  returns" (`Options::check`, on by default, `--no-check`,
  `Error::Rejected`), the harness (the verdict before the check, the
  kill from the end of the load with `--load-limit`, the crash reason,
  a column `check_ms`), "Run the tests with debug assertions in the
  flake" (26 s more on four cores), "Lay the text tree out in two
  passes", "Estimate a derivation's size without building it"
  (`Proof::derivation_size`, exact but for the weakenings above a
  premise of `&`, where it is an upper bound and says so), "Bound the
  derivation a front end builds" (`ViewOptions::limit`, 64 MiB,
  honoured where derivations are made, with a stop condition;
  `--derivation-limit`), "Write an output file whole or not at all",
  and "Leave out a tree that does not fit the terminal" (`--tree
  auto|always|never`; the crate `terminal_size`). Measured in scopes of
  1 GiB: R1 to R4 on the net of 65 643 clauses end in 0.35 s within
  72 MB where each took 6 GiB; the 14 crash rows of the second
  baseline's intuitionistic pass are proved and `checked` `ok` in 4 to
  14 ms each; the text tree of `wide-m1` at 1 024 takes 0.55 s where it
  took 32 s, and at the default limit is not built. The target set
  (`after-check`) has the counters of `after-bias` on all 99 decided
  rows, and the check costs 0.3 % of the search time over its 131
  proofs. Left as they were, and said in the report: the exports cannot
  be stopped inside, the SVG layout's memory, the builder's recursion,
  and a malformed proof term that doubles a zone per node (step 20).
  Checked by the session: clippy, the workspace's tests, both
  `cargo hack` runs, the families' verdicts (no mismatch) and
  `nix flake check`. Next: step 19.
- 2026-10-03: review of step 18, accepted with one soundness fix made in
  the review. Read: the report, the checker's rewrite in full, the
  search's front door, the JSON boundary, the derivation view's and the
  command's diffs; no comment names the plan, the two new Rust files
  carry the header. Run by hand, in scopes of 1 GiB on pinned cores: the
  ten largest nets of the former crash rows through the command with its
  default output (proved, checked, 0.25 to 2.0 s, at most 233 MB, exit
  0), every format and the JSON round trip on `TokenRing-50`,
  `interact`'s `close`, the terminal switch on a pseudo-terminal, the
  time limit and Ctrl-C while a derivation is built, proofs that unfold
  to more than 2⁶⁴ inferences, a derivation 8 000 high with the limit
  lifted, the JSON file of the wrong verdict (proved now), and the
  target set's file against `after-bias.csv` (no verdict or counter
  differs). **Found: the new checker's zones are counters that wrapped
  in a release build**, and a crafted proof file of 131 nodes was
  answered "valid proof of ⊢ !⊥, 1" (unprovable; 2⁶⁴ copies of `1` made
  by `Mix(p, p)`, a promotion over a zone whose length read zero). No
  engine builds such a term and the first implementation ran out of
  memory instead, so neither the differential test nor the step's
  reviewer saw it. Fixed as "Refuse a zone the rest of a proof cannot
  consume": node `i` of `n` may derive at most `|goal| + 2·(n − 1 − i)`
  members (`Problem::Surplus`), in the checker and its oracle alike, the
  counters saturating; a rule that only rejects more, pinned by
  `refuses_a_zone_too_large_to_conclude`. Also "Write a saturated count
  of a derivation as more than 10¹⁹". After the fix: clippy, the
  workspace's tests, both `cargo hack` runs, `cargo deny`, the families'
  verdicts (no mismatch, 59 proofs checked) and `nix flake check` pass,
  and the whole LLTP library through the harness at one second on one
  thread (4 512 problems under `ILL` and `CLL`): 1 859 proofs, every one
  `checked` `ok`, the longest check 20.7 ms; the 14 verdicts against a
  header are all among the 28 known wrong headers; nine `GPPP` nets were
  killed five seconds past the limit, which is step 19's forced chain.
  Left open and assigned: with `--derivation-limit none` a derivation
  larger than memory ends in the kernel's kill with the verdict
  unwritten, the checker's clone per reader of a shared node, its other
  integers, and the builder's recursion (step 20, items added to its
  prompt); the exports' `String`, the output assembled as one string,
  `--tree never` on other formats, `check`'s verdict line (step 22);
  the check and the size pass outside any poll (step 19). Prompt 28 now
  names the algorithm the Rocq checker verifies and waits for steps 20
  and 23; `plan/conduct.md` gained the rule that no arithmetic of a
  checker may wrap, with a test at the limit. Next: step 19.
- 2026-10-03: step 19 (by its session: the SYJ miss on a pool was a
  stopped premise of `&` that still started both premises of every `&`
  below it; forced chains polled, their dual lookups and the copy
  ranking made linear, which took a `GPPP` net from 140 s to 0.4 s with
  the same counters; the two alternating searches' wait and the search's
  set-up polled; the command's limit a flag that a timer raises, counted
  from the command's start with the reading under it; the net engine's
  cubes split in place with forced links followed, so a pool costs what
  one thread costs on the wide sequents; threads bounded by the
  machine's parallelism and `Options::MAX_JOBS`; the portfolio removed;
  `agree` asserting the contract; its reviewer's differential run of
  the pool against one thread on 745 000 sequents found one answer of
  "stopped" without a stop, fixed there) and its review, accepted. Read:
  the report, the changes to the parallel paths, the net engine and the
  command's limit; no comment names the plan. Checked: clippy, the
  tests with and without the `parallel` feature, both `cargo hack` runs,
  `cargo deny`, `nix flake check`. Run by hand in capped scopes on
  pinned cores: every call the report names (R6 0.39 s; R7 5.15, 5.36
  and 5.51 s on one, two and four threads; R10 1.00 s; `wide-m1` at
  1 024 pairs the same 2 048 links on one, two and four threads); 288
  runs of provable problems cut on a pool at limits of 5 ms to 0.9 s,
  none answered "unprovable"; the 1 358 problems outside the nets on
  four threads at one second (no contradiction, no kill, the latest stop
  0.43 s late); the whole library on one thread at one second (1 868
  proofs, all `checked` `ok`, no kill, the latest stop 0.43 s late).
  Fixed in the review: "Say thread, not threads, of a search bounded to
  one". What remains of the goal is the freeing of a full memo, 0.15 to
  0.55 s at a stop and a fifth of a memo-bound search's time, which
  prompt 20 now takes with the memo's layout; the late cancellation at a
  `&` and the error that cancels the other premise went to prompt 29,
  the session's `close` message and the private documentation's broken
  link to prompt 24, what step 19 changed for the defaults to prompt 21.
  On the author's question about profilers, the planning session's
  recommendation is in the prompts: a heap profile at the start of step
  20, a sampling profile at the start and the end of step 29, and
  instruction counts where a change is below the day's noise (±5 % on
  unchanged code); memcheck is not asked for, the workspace having no
  `unsafe`. Next: step 20.
- 2026-10-03: step 20, by its own session (this entry is the step's; its
  report is `reports/20-memory-and-boundaries.md`): a search holds at
  most `Options::memory_limit` bytes, one gibibyte by default
  (`--memory-limit`), counted by an account that the memo, the proof
  arena, the counts and the buffers of the recursion charge; the memo's
  entries are records in chunks with an index of its own, so that
  emptying or dropping a full one is milliseconds (a stop on `qbf/40#1`
  with its memo full 14 to 21 ms late where it was 76 to 203 ms); the
  kept arena is collected when the memo is emptied (`qbf/48#0` flat at
  360 to 402 MB over 120 s); `Reason::MemoryLimit` and `IndexLimit`,
  with their lines in the command, the JSON and the harness, which has
  the bound as an axis. On the input side: a hand-written parser
  without recursion (chumsky removed), formula printers,
  sequentialization, the derivation builder and the session's
  translation on stacks of their own, a limit on the occurrences a
  sequent unfolds to (`--occurrence-limit`, fifty million), the caret,
  the set operations and `ProofStructure::link` as errors. The checker
  counts the states it holds against the same bound
  (`Proof::check_within`), its integers are argued or refuse, and a
  derivation over the memory bound is left out with its verdict
  standing. Three sub-agents in jj workspaces of their own did the
  parser, the walks and the checker. The search did not change: the
  decided rows of the target set have the counters of `after-limits`,
  and the rows over a second are faster. What it found beside its
  brief: two derived `clone_from` that allocated at every copy of a
  zone, and the quadratic pass of the assessment's R11 in the counts,
  not in the parser. Awaiting review.
- 2026-10-03: review of step 20 (its own entry is above), accepted with
  one guard added in the review. Read: the report, the memo's new layout
  (records in chunks with an index of its own; a lookup compares the
  whole key), the memory account, the checker's bound and its refusals;
  no comment names the plan, the new files carry the header. Checked:
  clippy, the tests with and without the `parallel` feature, both
  `cargo hack` runs, `cargo deny`, `nix flake check` before and after
  the guard. **Guarded**: a memo record names its zone's extra copies
  by a 32-bit offset into one list that nothing kept below 2³² entries;
  beyond it a lookup would have compared a key with another record's
  copies, and a complete failure could have answered for a sequent of
  other multiplicities. It takes 32 GiB of such copies, so only a
  search with the bound lifted on a large machine; the insertion now
  answers "full" ("Take no key whose extra copies a record's offset
  cannot name"). Run by hand in capped scopes on pinned cores: the
  megabyte proof file through `linlog check`, which the report left
  undone (refused at the default bound after 0.77 s at 1.05 GB and
  within 64 MiB after 0.05 s, valid with the bound lifted at 1.19 GB);
  R8 by the bound under 256 MiB, 16 MiB and 1 MiB on one thread and on
  four; the lifted derivation limit on `TokenRing-50` and on a proof
  that unfolds 2²² times, each ending with its verdict; stops with a
  full memo 5 to 19 ms late on the slowest core; D5's file, 100 000
  levels of nesting, an error at character 90 004; the parser's
  precedences in both spellings; the target set's two new files against
  `after-bias.csv` (no verdict or counter differs); the whole library on
  one thread at one second (1 874 proofs, all `checked` `ok`, no
  contradiction, the latest stop 0.06 s late where it was 0.43 s, and
  every parsed sequent with the baseline's occurrences, multiplicity
  and fragment); and the 1 358 problems outside the nets under a bound
  of two megabytes (427 proofs `ok`, no contradiction, 123 "unknown" by
  the bound). Assigned: the words for `MemoryLimit`, `IndexLimit` and
  `Unchecked`, the raw bytes in the check's refusal and a memo that
  cycles within its bound until the time limit, to prompt 21; the
  unbounded error report with formulas to 22; the error family, the
  occurrence limit that `Deserialize` cannot take and a stop for the
  checker's pass to 23; every integer argument under 32 bits to 27,
  where wasm32 is the first such target; the hasher's fixed seed before
  untrusted proof files deferred in `plan/later.md`. Next: step 21.
- 2026-10-03: step 21, by its own session (this entry is the step's; its
  report is `reports/21-defaults.md`): a call without flags deepens the
  copy bound with no upper end (`Options::copies(None)`; the library's
  own default keeps 3, since `prove` has no stop) within a time limit of
  2 s (`--timeout`), on one thread first and after 100 ms with a pool of
  the other cores beside it (`--pool-after`; `--jobs N` and
  `--deterministic` as before). An "unknown" names the limit, the time
  and the copy bound reached, with the flag to try; an "unprovable"
  carries a `Refutation` (an atom whose literals cannot pair up, the
  count equation, or the exhausted search), in the text and the JSON.
  The harness runs `--copies none` and `--pool-after`, every LLTP pass
  of the baseline and the target set names `--copies 3`, and the
  baseline has a pass under the default for step 31. Measured at 5 s on
  two cores: 485 of the 1 003 problems of `lltp-copies-10` and 822 of the
  1 342 that the Maude prover's files cover (Maude: 659, two only by
  it), no row of today's default lost on the second set and one on the
  first, three rows of the larger bounds missed. The first version
  restarted the search on the pool and lost three problems to it; the
  single thread now stays beside the pool, each with the whole memory
  bound. The author allowed a probe, a rerun of 681 problems and a
  recheck of eight beyond the two named runs. A fresh-context reviewer
  found the refutations sound. Awaiting review.
- 2026-10-03: review of step 21 (its own entry is above; run with Opus
  5.5 at xhigh, the author's choice), accepted with one fix of the pool
  in the review. Read: the report, the deepening and its bound, the
  refutation against the engine's `Rules`, the race in the command, the
  session and the harness, `close_with`; no comment names the plan, and
  no new source file. Checked: clippy, the tests with and without
  `parallel`, both `cargo hack` runs, `cargo deny`, `nix flake check`
  before and after the fix, the target set against `after-bias` and
  `after-memory` (the 99 decided rows identical). **Fixed**: the pool
  honoured a stop up to 15 s late on large Petri nets, because every
  task a choice had queued built its worker (a copy of the branch's
  stack of forest-wide keys) before its first poll; the default, which
  starts a pool after 100 ms, met it on every large net
  (`GlobalResAllocation_galloc_res-5_100_1`: 16.4 s under a limit of
  2 s where one thread proves it in 0.14 s). A task now polls first,
  and one skipped for an ancestor's flag counts as a stop, never as a
  failure; a fresh-context reviewer found it sound ("Skip the queued
  alternatives of a choice once a flag above them is raised"). The
  step's runs, on two cores, could not show it, and the earlier
  reviews' sweeps of the pool had left the nets out. Run by hand: the
  whole library under the default on four cores per run (2 252 proofs
  `ok`, no verdict against another but the nine known headers, 191 rows
  late and 43 killed with the step's binary; with the fix all of them
  end by 2.11 s and five more are proved), the 19 largest problems
  (2.05 GB at the most, two searches of 1 GiB each), the refutations in
  every mode, Ctrl-C, a session's `close`, the README's examples that
  depend on time. Also fixed: the harness's help for `--pool-after`.
  Assigned: words for localisation and "copy bound reached" to 22;
  `Refutation`'s duplicated name, `Statistics::copies` and `close_with`
  on a foreign proof to 23; the race written twice, its twice the
  memory bound and three threads under `--jobs 2` to 24; the worker's
  copy per task, `SYJ204` on the pool, `LCL181+1` on one thread and the
  unbounded backward share to 29; the race's rows on sixteen cores to
  31. Next: step 22.
- 2026-10-03 (late evening): the steps after 22 re-planned and
  renumbered (D23), on the author's decisions at the review of step 21
  (the web client after the release; the audit and the refactor once,
  right before it; a comparison with the other provers before it) and
  the planning's recommendations (the Rocq library right after the
  release; a lean step first that saves every later session its
  tokens). Old to new: 23 and 24 → 28 (with the audit), except the
  rules split, the stale claims of the rules and CLAUDE.md and README's
  examples run by a check, which are the new 23; 25 → 24, 26 → 25,
  29 → 26, 30 → 27, the comparison is the new 29, 31 → 30, 28 → 31,
  27 → 32, 32 → 33, 33 → 34, 34 → 35, 35 → 36, 36 → 37, 37 → 38.
  Earlier entries and reports keep the numbers they were written with.
  The models and efforts re-evaluated ("Why these models and efforts"):
  Fable 5.1 and Opus 5.5 at `high`, panels for changes of the search,
  and `conduct.md` forbids weakening a test. New: `23-session-docs.md`,
  `28-audit-and-refactor.md`, `29-comparison.md` and
  `notes/comparison.md` (the tools and the method, researched today).
- 2026-10-04: step 22, in two sessions (Opus 5.5 at xhigh, then at
  high; the sessions wrote no entry here, so this one is the review's
  summary of `reports/22-configurable-output.md`): every output has one
  options value with serde (`TextOptions`, `latex::Options`,
  `typst::Options`, `svg::Style`, `png::Options`, `pdf::Options`,
  `rocq::Options`), set from the command by `--style KEY=VALUE`,
  `--style-file`, `--lemma` and `--prelude`; one `write` signature into
  any `fmt::Write` with a stop, so that the command writes the verdict
  first and the derivation as it is made; the rule labels as one table
  per convention; no font in LaTeX and Typst; a Typst layout of
  linlog's own above curryst's nine inferences of height; a compact
  view that draws a run of one structural rule as one starred
  inference, by default where the whole derivation is over its bound;
  ids a client can click; snapshots of every rule label, compiled.
  At the author's requests beyond the prompt: PNG and PDF (resvg,
  krilla; BSD licences allowed), every PDF archival (PDF/A-4,
  PDF/A-2u with `compatible`, PDF/A-2a with PDF/UA-1 with
  `accessible`), accessible SVG, `--net` in place of the net formats,
  the format from the output's extension, and a file made only with a
  derivation or a net in it. A bare test run of the second session
  froze the machine (a compact build tried with every bound lifted);
  the build now never tries without a bound unless asked, and every
  run since is in a capped scope.
- 2026-10-04: review of step 22 (its entry is above), accepted with
  six fixes. Read: the report, the command's output path, the style
  surface, the renderers, the compact view's bounds; no comment names
  the plan, and the four new source files have their header. Checked:
  clippy, the tests with and without `parallel`, both `cargo hack`
  runs, `cargo deny`, `nix flake check` before and after the fixes.
  **Found, assigned to step 24**: nothing bounds a render. usvg parses
  the whole SVG first (80 bytes per byte), krilla's PDF takes up to
  145, so a derivation the default bound admits was killed at 4 GiB as
  a PDF and one of 13 MB took 5.9 s under a limit of 2 s; a net of
  6 000 links took 17 s as a PDF, its arcs stroked one by one; the
  net's drawing has no bound at all. **Fixed**: the text tree's gap
  (`--style gap=4294967295` wrote 23.6 GB past its time limit, and
  `usize::MAX` wrapped and never ended) is a `u16`; a cut-short SVG on
  standard output says why on standard error instead of losing the
  line with its buffer; a session's `proof FILE` takes the format its
  extension names (`proof p.pdf` wrote JSON); the `--style` help names
  PNG, PDF and `null`; `deny.toml` gives the reason for the BSD
  licences; a differential test of the compact view against the whole
  derivation merged run by run, with contraction runs added. Recorded
  in the rules: Typst refuses a formula nested 255 brackets deep, a
  PNG takes up to eight bytes a pixel. Run by hand: the whole library
  through the command without flags on four cores per run (2 239
  proved, 152 refuted, no error, none past 2.15 s, no verdict against
  step 21's sweep; 345 derivations left out by the default bound),
  cuts by the time limit in every text format, the session's files,
  style values and dates at their limits, the own Typst layout on 400
  inferences. Assigned: the renderers' bounds, the net's drawing and
  the SVG layout's unpolled first pass to 24; `SYN393+1` in `cbn`,
  which one thread never refutes and a pool of four refutes in 0.7 ms,
  to 26. Next: step 23.
- 2026-10-04: step 23, one session (Opus 5.5 at high, unattended at
  night with `--permission-mode auto`; the session wrote no entry here,
  so this one is the review's summary of `reports/23-session-docs.md`):
  the core rules file split into an index and ten module files
  (`core-*.md`), word for word, so that a session reading one core file
  loads 3 000 to 14 400 words where it loaded 32 000; CLAUDE.md cut from
  3 741 words to 2 142, its tour of the API moved to the rules files
  (`flake.md` new); seventeen stale claims of the rules and CLAUDE.md
  corrected; README's examples run by `cli/tests/readme.rs` (64 of 65
  commands, compared whole, by shape or by the verdict line, and every
  file written checked for its kind).
- 2026-10-04: review of step 23, accepted as it is. Checked: clippy,
  the tests, both `cargo hack` runs, `cargo deny`, `nix flake check`;
  the split's coverage independently (212 items, each in exactly one
  file, ten corrected); the corrections against the code; the README
  test's timing (every example compared whole decides within 20 ms).
  Fixed: `conduct.md`, prompt 31 and `later.md` named the old file for
  what moved. Prompt 24 finished (the rules by module, README's examples
  as its tests, a memory bound for the whole batch). Next: step 24.
- 2026-10-04: step 24, one session (Opus 5.5 at high; summarized here
  from `reports/24-batch.md`, the session wrote no entry): `linlog
  prove` decides many sequents in one call (files, directories,
  `--files-from`, lines, JSON Lines, the harness's problem files, LLTP
  files, a stream), in order, with a time limit per sequent and per
  batch, a memory bound for the whole batch, `--isolate`, and the cores
  across the sequents or within one; the library has it as
  `search::batch`, with a thread pool kept across searches
  (`search::Pool`). A single `prove` reads `.p` and `.json` files.
  Renders are bounded before they parse (an estimate from glyphs,
  elements and arcs), a net's drawing has a bound, and the time limit
  and Ctrl-C reach a render. `plan/notes/lltp-headers.md` drafts the
  report on the wrong headers: 28 files, 24 of them and 21 more from one
  fault of the translator.
- 2026-10-04: review of step 24, accepted with one fix. Before it, the
  author's request made while the step ran: the rustdoc shows the whole
  public API (the syntax on `Sequent`, every JSON form on its type, the
  engines on `Engine` with their empty modules made private, the
  features in the crate docs and on every gated item, `Refutation` at
  the root; the lints for unreachable and unnameable items stay clean).
  **Fixed**: a default batch in a control group of 8 GiB was killed for
  memory with nothing written, since the default read `MemTotal` alone;
  it now takes the group's `memory.max` where that is less. Checked: the
  tests, clippy, both `cargo hack` runs, `cargo deny`, `nix flake check`;
  the header report's 40 countermodels and nine proofs, independently;
  the batch's paths, errors, stream, isolation and Ctrl-C by hand; the
  library through the batch on four cores (4 512 answers, no error, no
  contradiction; 57 decided only by single calls' pool). Prompt 25
  finished. Next: step 25.
- 2026-10-04: step 25, one session (Opus 5.5 at high, a sub-agent for
  the exports): `linlog::ordinary` (an ordinary syntax that refuses the
  linear symbols, a TPTP reader, the translations affine, cbn, cbv and
  01 as one pattern table, the read-back to LK and LJ with a checker of
  its own, a certificate over `Prop`), every derivation output drawing
  LK and LJ, `prove --logic`/`--translation`/`--linear`, `seq print
  --logic`, `--input-format tptp`, the flake's `iltp` package. On ILTP's
  274 problems at 2 s: cbn 96 decided, cbv 88, 01 68 (108 together, no
  verdict against a status or another translation), classical 156; cbn
  stays the default. The images equal LLTP's files except on the 72
  misread problems, SYN915 (`T`) and SYN977 (grouping). The ILTP run
  leaves 35 non-theorems to a loop check and 131 problems to the cost of
  the search. Report: `reports/25-ordinary-logic.md`.
- 2026-10-04: review of step 25, accepted with three fixes. **Fixed**:
  ordinary atoms were found by a scan of the names, so 100 000 distinct
  atoms took 8.5 s to read (now a map: 0.17 s, a million in 3.4 s); the
  help and README did not say that `<->` binds more loosely than `->`;
  the crate docs did not name ordinary logic, nor `ordinary::Problem`
  its feature. The note on LLTP's headers, a draft for the library's
  maintainers, no longer names the step or a path of the plan. Checked:
  the tests, clippy, both `cargo hack` runs, `cargo deny`, `nix flake
  check`, the API lints and the rustdoc; the checker rule by rule; the
  ILTP library by default on four cores per logic and translation with
  every proof read back and checked (within one problem of the report,
  no contradiction among translations, logics and ILTP's statuses, no
  read-back refused); certificates of formulas 2 000 deep and of atoms
  named like Rocq's words, compiled. Left to step 28: a stop for the
  read-back and its check (4.5 s past the time limit on 11.6 million
  inferences, under `--derivation-limit none` only), the JSON forms of
  ordinary logic, the certificate's import as an option. Left to step
  26: the affine search's first look at a sequent compares every pair
  of literals (100 000 atoms: 3 s, past the time limit; it predates
  step 25). Termination on dyadic sequents: a step of its own if the
  author wants one (`later.md`). Prompt 26 finished. Next: step 26.
- 2026-10-04: Fable's share of the weekly allowance spent; on the
  author's word, steps 26 and 27 run on Opus 5.5 at `xhigh` (the
  re-evaluation of this date under "Why these models and efforts", with
  its sources). Step 26 becomes two sessions with a review between (the
  reference prover checked before it judges), its panel's argument read
  moves to Opus 5.5 at `xhigh`, panelists work without the session's
  reasoning and back refutations with witnesses, and a second reference
  is written fresh once per session that changes the search. Steps 28 to
  38, on the author's word that Fable may be used from 28 but no tokens
  wasted: every session on Opus 5.5 at `high`, Fable 5.1 at `high` only
  for the panel's argument read, the audit's soundness lens and the
  judge of the API note, and at `xhigh` for the Rocq checker's proof.
  Prompts 28 and 33 to 38 and the commands say so.
- 2026-10-04: step 26, first session (Opus 5.5 at xhigh; sub-agents for
  the profile, the measurements and the reference's review): the
  reference prover in the repository (`search::reference`, the plain
  unfocused calculus, test-only), reviewed before it judged (no wrong
  answer; its work bound fixed) and checked by eleven deliberate faults,
  all caught; every engine agrees with it. The profile of the 44 slow
  rows of the target set and every case of item 6, measured before any
  change. Items 1 to 3 without a change of the search: the cuts as
  values, each rule once for one thread and the pool, one constructor
  of an engine; `focus/mod.rs` cut into six files; the `Decide`
  interface with one place that builds a verdict, the options each
  engine reads documented, a goal's roots in any order. The target set
  identical at the split and at the end (99 decided rows, every
  verdict), at the same CPU time. Report: `reports/26-focused-engine.md`
  (first part). Next: the review of the first session, then the second.
- 2026-10-04: while step 26's first session ran, on the author's
  question whether an unprovable sequent can be certified in Rocq: step
  31 takes the cheap refutation certificates (item 8: the search's
  invariants `Unbalanced` and `Equation`, the classical reading with a
  falsifying assignment, classical "not valid" of ordinary logic over
  `Prop`), and `later.md` ("Certified refutations") keeps the escalations
  as goals (Kripke countermodels, finite phase models, failure
  certificates with a verified checker, a decision procedure by
  reflection). Committed from a second jj workspace so that the
  session's working copy was not touched, and rebased under the
  session's commits at its review.
- 2026-10-04: review of step 26's first session, accepted without a fix.
  Checked: the tests, clippy, both `cargo hack` runs, `cargo deny`,
  `nix flake check`; the target set run again by the review (every
  verdict, and every counter of the decided rows, equal to
  `after-bias.csv`); ten faults of the review's own in a scratch copy of
  the reference prover, each caught by the committed tests; the pool
  after item 1's rewrite on the 57 problems only a pool decided, the
  ILTP images and `CLL` (no contradiction, no verdict lost to the
  rewrite). The second session first repeats the pool's comparison with
  one thread at recursion limits 4 to 16, which ran before item 1.
  Next: step 26's second session.
- 2026-10-04: step 26, second session (Opus 5.5 at xhigh; six panels of
  three fresh-context reviewers run as workflows, a second reference
  written by a fresh agent outside the repository): the dispatch as a
  table with the measurement behind each row (no row moved), the atom
  bias in the focused engine; six hot spots at identical counters
  (NeoElection 9.7 to 11.9 times its throughput, the widest nets 2 to 3
  times); five changes of the search, each with its panel (a proof
  carries no cuts, the `&` on a pool cancels as one thread would, the
  Horn test on the goal, the Mix prune to `n·2ⁿ`, a loop for long chains
  of free splits), and on the author's decision an external reviewer's
  finding (Mix left out in affine mode). No panel found a wrong verdict;
  four found a cost or a lost decision, each reproduced, fixed and
  pinned by a test. The profile at the end beside the start, item 7's
  note for quantifiers, ILTP and LLTP through the batch with no
  contradiction. Report: `reports/26-focused-engine.md` (second part).
  Next: the review of the second session.
- 2026-10-04: review of step 26's second session, accepted without a fix
  to the code. Checked: the tests, clippy, both `cargo hack` runs,
  `cargo deny`, `nix flake check`; the target set again (every verdict
  and every decided counter equal to the step's last recording; only the
  Mix rows differ from the first session's end, at 0.80 times the CPU
  time); the families (no mismatch); the LLTP library by default on four
  cores (no contradiction, 2 194 proved and 142 refuted, the differences
  at the time limit); the Mix parts' recursion at depth 10 000 and the
  time limit in it. Found: the panels' integers member ran Sonnet 5, the
  workflow alias `sonnet` in Claude Code, not Sonnet 5.5; the prompts now
  say so. Prompt 27 finished (the engine as a row of `DISPATCH`, the
  judges of a refutation with `!`, the paired measurement on four
  cores, a review between its sessions); step 26's follow-ups are in
  `later.md`. Next: step 27.
- 2026-10-04: step 27's first session to run unattended in the evening,
  on the author's word: prompt 27 gains "The first session runs
  unattended" (never ask and decide on the measurement, how a turn ends
  so that Opus 5.5 does not stop at a progress report, the cores of the
  night: the measurement on 2 to 5, builds and probes on 6 to 11, the
  panels on 12 to 15, the signing loop and unsigned commits after it).
- 2026-10-04: on the author's word the panels' third member is Sonnet
  5.5: `.claude/settings.json` maps the alias `sonnet` to
  `claude-sonnet-5-5` (`ANTHROPIC_DEFAULT_SONNET_MODEL`), which reaches
  the workflows' agents and `crate-source-explorer`; prompts 26 to 28 say
  so. The Claude Code of the day does not have the id in its catalog
  (it answers, with a warning and a context window assumed at 200k), so
  the author updates Claude Code and restarts step 27, whose first start
  ran three minutes and committed nothing.
- 2026-10-05: review of step 27's first session (run unattended
  overnight; three commits signed at the review), accepted without a fix
  to the code. The Horn engine (Petri-net reachability, the proof read
  off the firing sequence) is the default for Horn programs with a
  clause under `!` in linear mode: 3 026 of the library's 3 137 nets
  decided against 1 628 by the forward focused search; the whole library
  by default now 3 701 proved and 142 refuted (2 194 and 142 before), no
  contradiction. Checked: the tests, clippy, both `cargo hack` runs,
  `cargo deny`, `nix flake check`, the target set, the families, the time
  and memory bounds, and 42 000 runs on random programs near the Horn
  shape (no contradiction). Found: the row loses refutations of
  unbounded nets that the focused engine makes (84 of 3 751 at 1 s,
  intuitionistic), which the library cannot show; the second session
  closes it (the state equation with an exactly checked Farkas
  certificate) or the row narrows. D8 notes that the table lives in the
  code. Next: step 27's second session.
- 2026-10-05: step 27's second session runs unattended too, by day:
  prompt 27's section becomes "Both sessions run unattended" (the second
  session's completion condition, the cores, `nix flake check` never
  beside a timed run, a signing loop and marker file of its own).
- 2026-10-05: review of step 27's second session (unattended by day;
  five commits signed at the review), accepted without a fix to the
  code. The Horn engine takes Horn programs with a clause under `!` in
  every mode: coverability by the backward algorithm in affine mode, the
  state equation with an exactly checked Farkas certificate, dead
  transitions and a backward search in linear mode; the qcover suite is
  fetched and read (`linlog::mist`, `--input-format spec`). Checked: the
  tests, clippy, both `cargo hack` runs, `cargo deny`, `nix flake check`,
  the target set, the families, qcover (59 proved, 102 refuted, the 12
  stated results right), the library (3 750 proved, 142 refuted, no
  contradiction), and the first review's 7 000 near-Horn sequents (no
  contradiction; the linear row now loses 1, 1, 0 of the focused engine's
  refutations where it lost 84, 80, 53, a parity case the integer state
  equation would take). Prompt 28 finished. Next: step 28's audit.
- 2026-10-05: on the author's request for a thorough audit and refactor
  designed for every later step, prompt 28 gains a stage 0
  (`plan/notes/requirements.md`, the register of later requirements; a
  behaviour lock; performance journeys validated against wall-clock and
  ratcheted; mutation testing and fuzzing; one gate), an audit of ten
  lenses with cross-examination by other models and a completeness
  critic, a design stage of its own (three drafts, two judges, a
  walkthrough per later step, a spike for quantifiers), an efficiency
  area run as Anthropic's performance sprint was, and check rounds that
  retake stage 0's evidence. The Rust API Guidelines and, for the JSON
  wire forms only, Google's AIP-180, 126, 193, 140 and 151 are the
  audit's external standards. Rationale and sources under "Why these
  models and efforts".
- 2026-10-08: step 28 runs unattended under the planning session, on
  the author's word that the machine is otherwise idle while it runs,
  that it takes as long as it needs without wasting compute, that the
  author starts nothing and answers through the planning session's
  plain-language reports, and that it pauses when the author needs the
  machine by day and resumes on their word. Prompt 28 gains
  "Unattended, supervised": the planning session starts each stage and
  each area of fixes as a fresh session in a detached zellij session
  and reviews it before the next; messages both ways; never ask, how a
  turn ends, the state in the report's checklist, pause and resume at a
  resumable point (mutation testing in batches per file, workflows
  resumed with their finished agents cached); mutation testing and
  fuzzing as the heavy runs, each mutation target against its own tests
  and only the survivors against the whole suite, each fuzz target until
  its coverage stops growing; the cores; a nightly compiler for the fuzz
  targets only; signing as far as the passphrase lasts. Each area's
  session ends with its check rounds. CLAUDE.md gains "Compact
  instructions". Rationale and sources under "Why these models and
  efforts", 2026-10-08.
- 2026-10-09: review of step 28's stage 0 (one session, Opus 5.5 at
  high, unattended under the planning session from 20:51 to 03:40,
  pausing at the usage limit from 23:16 to 01:51): a register of 254
  later requirements (with 30 issues of the supervisor's review folded
  in, three conflicts for the author), a behaviour lock of 73 command
  calls and 32 JSON forms, 20 journeys counted under callgrind and
  ratcheted, mutation testing (1 826 mutants, 321 survive, among them
  the ordinary layer's checker replaced by Ok(())), nine fuzz targets
  (one panic, the ordinary parser on `|-z⊢`), and the gate. The review
  reran the checks, reproduced the panic and renamed the scripts' units.
  The same night the supervisor's workflows wrote research notes for the
  design (`plan/notes/research/`: the later steps, specifications and
  test sets for first-order logic and exponential nets, impact maps,
  design constraints, practice, usability, scope) and ran an independent
  soundness audit, held back until the audit's review. Next: stage 1,
  the audit.
- 2026-10-09: review of step 28's stage 1, the audit (one session, Opus
  5.5 at high, 03:45 to 06:05, a workflow of 81 agents on three
  models): 226 findings stand (56 must-fix), with two wrong answers,
  `prove --isolate -qf` and `Interactive::close_with`; three new flake
  checks (conventions, typos, shear) and clippy's pedantic group with a
  backlog of 655 sites; a decision list of C1 to C3 and seven matters of
  taste. The review reran the gate and the flake check, and compared
  the audit with the held-back one: of its 21 findings the audit found
  one. The other 20 and a missing test, among them a wrong refutation
  (minimal logic by call-by-value), are now findings H1 to H21 for the
  areas, with five more decisions (HD1 to HD5), and the check rounds run
  witnesses rather than only reading. Next: stage 2, the design.
- 2026-10-10: review of step 28's area 3.1, the library's API, data
  model and wire forms (one session, Opus 5.5 at xhigh, 2026-10-09 15:00
  to 10-10 09:55, paused once): the signed-off design built, every wrong
  answer of the area fixed with its test (F23, H1 to H4, H6 to H10, H17,
  H22), three check rounds and a fresh-context reviewer, link-time
  optimisation (every journey 1 to 43 % fewer instructions), the
  disproof's readers on the author's answer. The target sets, qcover
  and the families are unchanged; 95 mutants survive against 139, and
  fuzzing found nothing new. The review reran the held-back witnesses
  on the head and found one spelling failure, which the area fixed
  before its closing `nix flake check`. Next: the command's wrong
  answers, then area 3.2, the search.
- 2026-10-10: review of step 28's area 3.2, the search, which began
  with the command's ten wrong answers (F165, H5, H11 to H13, H16, H26,
  H28, H30, H31). One session (Opus 5.5 at xhigh, 10:45 to 17:47) did
  it:
  - the progress stop at every poll and `Limits::work`, one race with
    one account, the pool's depth per worker (H18) and its `&` without
    copies, the refactorings and the Horn engine's tests;
  - H21's agreement test of the ordinary translations;
  - the step 26 panel: no wrong verdict in 95 634 runs, two accounting
    faults fixed;
  - three check rounds and a fresh-context reviewer, which found
    nothing.

  Both target sets are unchanged at the head, and every mutation batch
  is below its baseline. The review reran the command's witnesses and
  `nix flake check`. The step pauses here until the author resumes it;
  areas 3.3 and 3.4 remain.
- 2026-10-12: the author's plan for outside review. Three free runs
  of Claude Code's `/code-review ultra`, each limited to about 8 000
  changed lines:
  - the command's wrong answers and area 3.2;
  - area 3.3;
  - area 3.4.
  Area 3.1 is past what they cover. The runs, the bookmarks they need
  and where their findings go are in prompt 28's "Ultra reviews" and
  the handoff.
- 2026-10-12: a conductor for the rest of step 28 on the author's
  second account. `plan/28-conductor.md` is its prompt: where the step
  stands, how to start, supervise and review the remaining areas, and
  the author's standing instructions. The first conductor's log is in
  `plan/notes/step28-supervision-log.md`. The launcher now keeps the
  account it runs on, so the step's sessions run on the conductor's.
- 2026-10-13: review of step 28's area 3.3, efficiency (one session,
  Opus 5.5 at xhigh, 00:26 to 07:35, on the second account):
  - the pool's speed after area 3.2 measured on a quiet machine: no
    verdict differs, within 1 % at two and four threads; the Mix's few
    percent lost since area 3.2 traced to an outlined poll and won back;
  - six of the eight efficiency findings fixed, and F114 and F121: the
    journeys 13 to 39 % fewer instructions where a finding was (the
    Horn program read once, the atoms optimized once, the forced factor
    once per split, the canonical key only where needed), the target
    set's CPU time 10 % less with every counter equal;
  - `PER_LEVEL` raised for the Mix's deeper levels; F148 (a sparse memo
    key) and F153's rest left for the author;
  - two check rounds and a fresh-context reviewer.

  The review reran `nix flake check`, compared both target sets with
  their oracles, and reran H18's witness and the Mix's stack on its own
  build. Next: area 3.4, the command, harness, flake and documents.
- 2026-10-14: review of step 28's area 3.4, the command, the harness,
  the flake and the documents (one session, Opus 5.5 at high, 07:41 to
  09:24 on 2026-10-13 and 00:48 to 06:10 on 2026-10-14, paused between):
  - the command reads one `Settings` (its defaults, `--settings FILE`,
    then its flags), `check` answers unknown at a limit, every input is
    read within the memory and occurrence limits, and a batch's records
    carry a verdict and the library's error;
  - the checker, the derivation view, a session and `prove.rs` split
    into modules as moves; the harness's tables and comparisons through
    one summary, `summary --against … --counters` the target set's check;
  - the flake builds the library for wasm, documents the private items
    and compiles the default LaTeX and Typst fragments;
  - three check rounds, a fresh-context reviewer, the ultra reviews'
    one finding and the last reader, every finding fixed or decided;
    every mutation batch and fuzz target again, which found the focused
    engine's `&` rules unpolled (fixed).

  The review reran `nix flake check`, checked the splits as moves and
  the area's fixes on its own build, and found a proof of `2ⁿ` branches
  outside the memory limit. Next: a closing session for the report and
  the register, then signing, the push and the last ultra review with
  the author.
- 2026-10-17: review of step 30a, the tests pruned and CI cached (one
  session, Opus 5.5 at high, 2026-10-16 to 10-17, paused twice):
  - the Rust checks split per crate, each from its own crate's
    sources: a change to `cli/` leaves the core's test checks at the
    same drvPath, a change to `plan/` every Rust check;
  - the public Cachix cache `linlog-prover` in every workflow, the
    action pinned by commit (v17), uploads from `main` only;
  - four tests removed, one merged, three sweeps shrunk (448 to 443
    tests; the debug suite 111.6 s to 50.3 s), each with its reason in
    the report; the mutation runs of 17 batches at `main` and after
    show no new survivor, every timeout rerun alone.

  The review reran `nix flake check` on the head with the planning
  commits, checked the drvPath proofs, the survivor lists and the
  action's pin against its tag. The first run's uploads were refused
  (the secret held another value); with a new token the second run
  uploaded. The research note `notes/research/comparison-gaps.md`
  found the memo's cut entries keep refutations from closing; probe A1
  confirmed it, and the author put the fix into 30b. Next: 30b.
- 2026-10-17: review of step 30b, the memory bound charged and the
  memo's cut entries fixed (one session, Opus 5.5 at high, 08:39 to
  12:40):
  - the memo reads a cut entry only within its generation, and a new
    generation starts after a level that ended cut with no new memo
    key, or when the memo is emptied: iterative deepening closes on a
    finite space. Probe A1's four rows are refuted at levels 5 to 12
    in under a millisecond; at 10 s on one thread ILLTP-SYJ-01 (tuned
    on) goes from 57 to 103 rows decided, and the held-out KLE 243 to
    264, SYN/LCL 51 to 63, the cbv collections 196 to 232, every gain
    a refutation, no decided row changed;
  - the memory bound counts the input (the forest, about 25 bytes an
    occurrence), each search's reading, and a race's check after both
    sides end (marked "departs from the design", for the author);
    linlog's default rerun on SYJ206+1.020 and SYJ212+1.020 in the
    comparison (the author's word): none ends at the cgroup now, the
    solved counts unchanged.

  The review reran probe A1 on its build, decided SYN/LCL before and
  after on its own (50 to 62, the same twelve gains), compared both
  target sets with their oracles, read the comparison's changed
  tables, and reran `nix flake check` on 30b's commits over `main`.
  Next: 30c, the baseline and the release.
- 2026-10-17/18: review of step 30c, the third baseline and the first
  release prepared (one session, Opus 5.5 at high, 17:55 to 23:35):
  - the baseline ran 19:32 to 22:30 (2 h 58 min, estimated 8 h 45 min:
    the engines now decide what the second baseline's passes waited
    out), the nix timers stopped by the author, no scheduled job; no
    decided verdict differs from either earlier baseline. LLTP
    intuitionistic at copy bound 3 decides 3 610 (2 047, 737), classical
    3 621, the forward pass 4 026, the default pass 4 024 of 4 495 in
    2 s, keeping every problem the old default decides; 21 QBF runs end
    at the default memory bound, and microsecond problems pay 20 to 80
    µs more per call (both in `later.md`, the focused engine's
    follow-ups);
  - the release prepared and committed, nothing pushed: metadata and
    licences, changelog and citation, the release workflow (Trusted
    Publishing from 0.1.1, the first version by hand), README's face,
    `rust-version` 1.92 with the `msrv` and `package` checks, the frozen
    level-1 documents, the opam draft; every code commit gated, `nix
    flake check` passed at the last code commit and at the session's
    last, `cargo publish --dry-run --locked --workspace` and `cargo deny
    check` pass; one reviewer, no must-fix. One departure for the
    author: the changelog promises the command's subcommands, flags and
    exit statuses within 0.1, which D18 and the API note's 10.2 had
    left out.

  The review read the release workflow, the manifests and the
  changelog, checked the baseline's counts against its logs, and read
  `engines.csv` for step 35: the focused engine is ahead of the net
  engine on every row both decide, `wide-m1` and `wide-m2` included,
  which the dispatch still gives the net engine. A tag from jj is
  lightweight (`jj tag set`); the checklist's signed tag needs git,
  which is the author's to run. After the publication: add
  `cargo-semver-checks` as a CI job (R215). The prompts of steps 31
  and 35 finished; on the author's word ("continue with 31 and 35
  already"), 31a (Fable 5.1 at xhigh) and 35a (Opus 5.5 at high) start
  side by side from 30c's head, with the cores split and the daemon's
  builds and the timed runs under one lock. The release is the
  author's, in the morning.
- 2026-10-18: the release's licences audited before anything is
  published (the author's request), by a fresh reader of the tracked
  tree and by queries of the public cache: nothing third-party is in
  either crate but the Euler Math font with its `OFL.txt`; no other
  prover, problem library or flake input's source is in the cache (each
  path's narinfo answered 404). Fixed and pushed with the release:
  README's licence section (the font's exception, the libraries'
  licences), the package's `LICENSE` and `OFL.txt` under `share/doc`,
  the `Comparison` workflow download-only (it would have uploaded
  provers without a licence and a repaired LLTP), linTAP's and Sympli's
  lines attributed, qcover's licence corrected; the binary's
  third-party notices are a follow-up in `later.md`. `CITATION.cff`'s
  licence stays EUPL-1.2 (a citation carries none; the font's licence
  is stated where the font is), and its abstract says how the results
  are verified, for Zenodo's policy on generative AI (2026-04-27: AI as
  a tool, disclosed, never an author, the depositor responsible). The
  author: Zenodo yes; linlog was not written in their employment; the
  web front end's code EUPL-1.2 and its content CC BY 4.0
  (`34-web.md`).
- 2026-10-18: the release of 0.1.0, by the author with the planning
  session (Zenodo on, both crates published by hand from e6bde788 with
  a token since revoked, the signed tag `v0.1.0`, whose workflow made the
  GitHub release; Zenodo archived it as 10.5281/zenodo.23448589, every
  version 10.5281/zenodo.23448588, now in README and `CITATION.cff`).
  Trusted Publishing for both crates with "Trusted Publishing Only", the
  environment `crates-io` (the author as required reviewer, tags `v*`
  only), the repository's description, topics and website
  (docs.rs/linlog), and two rulesets: `main` against deletion and force
  pushes, `release tags` against deleting or moving a `v*` tag.
- 2026-10-18: review of steps 31a, 31b and 35a (three sessions beside
  each other from sonqsxku, cores split, the daemon's builds and the
  timed runs under one lock):
  - 31a (Fable 5.1 at xhigh): the Rocq library under `rocq/`, the
    one-sided calculus with Mix and weakening as parameters, the proof
    term, the checker and `soundness`, closed under the global context;
    its reviewer proved the calculus equivalent to NanoYalla's.
  - 31b (Opus 5.5 at high): Mix and affine as instances, the two-sided
    calculus `ill` (nanoill.v's rules, reviewed and proved equivalent
    to it) with `soundness_ill`, and the exporter's kernel
    `rocq::Kernel::Linlog` behind `--kernel`. Two points for the author:
    the two-sided theorem is over two-sided proof terms that name each
    rule's side, not "check under the one-succedent condition" (departs
    from the design: a one-sided `top` does not say whether it is ⊤ or
    0); and with no kernel named, `-i --format rocq` now writes the
    two-sided certificate (NanoYalla did certify intuitionistic proofs,
    as one-sided classical ones; `--kernel nanoyalla` keeps that).
  - 35a (Opus 5.5 at high, the panel): the net engine's three prunes,
    each with its argument and a differential test against every
    linking; the Horn encodings refuted in hundreds of nodes instead of
    millions. The routing (departs from the design: no static feature):
    the focused engines were faster on every MLL and IMLL row both
    decide, so the dispatch has no net row and the net engine takes a
    goal over only at the focused engines' recursion limit or memory
    bound with a forced linking. The balance prune never fires on any
    family (+1 % on one journey); a stronger one (Hall's condition) is
    a follow-up in the report.

  The review read 31a's and 31b's trusted files against the textbook,
  rebuilt both Rocq checks (closed under the global context, five
  theorems), searched `rocq/` for axioms, confirmed the NanoYalla
  snapshots unchanged, and compared 35a's three target sets with their
  oracles itself (no verdict changed; the Horn rows' counters fell by
  design; the routing changed nothing on the net set). The three chains
  were stacked on the released `main` (31, then 35a; the changelog and
  CLAUDE.md conflicts resolved by hand), and the gate and `nix flake
  check` passed at the head after 35a folded in two fixes the stacking
  showed (31b's README examples named the net engine; 35a's pool stop
  test ran on an instance its prunes now refute in a millisecond). The
  author adopted the gap study's R2, R3 and R4 (2026-10-18): R2 goes to
  31d, answering a search's `Unknown` by default; R3 is step 39; R4
  stays step 37, its prompt corrected. Next: 31c (the bridges) and 35b
  (essential nets), side by side again.
- 2026-10-18: review of steps 31c and 31d, the end of step 31:
  - 31c (Opus 5.5 at high): `Mix.v` reduces Mix to `?(⊥⊗⊥)`
    (`mix_to_ll`, `mix_to_classical`), and `rocq/bridges/` proves the
    library's calculi equivalent to NanoYalla's `nanoll.v` and Yalla's
    `nanoill.v`, compiled by the check `rocq-bridges` against the
    files the flake inputs `nanoyalla` and `yalla` pin, never copied
    (LGPL); the check's output is an empty marker, so nothing of Yalla
    reaches the public cache (its narinfo answered 404).
  - 31d (Opus 5.5 at high): R2, on by default. After every search that
    does not prove its goal, the classical refuter looks for an
    assignment that falsifies the goal's classical reading, bounded by
    work (`Options::classical_work`, 2²⁶, `--classical-work`); it
    turns an `Unknown` into `Unprovable` (`Refutation::Classical`) and
    gives an exhausted search a certificate. `Disproof::check`
    verifies the classical, unbalanced and count-equation refutations
    without the search's code; `Refutations.v` proves the three
    invariants and the embedding of ILL, and `rocq::write_disproof`
    and `write_not_valid` write certificates of non-derivability. Wire
    level 2 only for a classical refutation. Held-out sets at 10 s: no
    verdict changed; 90 of the 153 unprovable rows carry a checked
    refutation, against 15 before. Three points for the author: the
    refuter is a plain function, not api.md's `Refute` trait, which
    waits for a second refuter (departs from the design); there is no
    `refute_unknown`, the bound is the switch (departs from the
    design); the command lets the refutation run past `--timeout`
    within its bound (at most 136 ms on the held-out sets' 129
    undecided rows), since a search ended by the clock would otherwise
    never be refuted (departs from the design).

  The review read the refuter, the three checks and `Refutations.v`'s
  statements (Mix binary only, as `Calculus.v` says, so the empty
  sequent is no counterexample), rebuilt `rocq-linlog` (18 theorems
  closed under the global context), compared 31d's target sets with
  the oracles itself (no verdict differs; five undecided rows, four of
  `growing` and `mix/11`, now refuted; the counters as `TARGETS.md`
  records; the net set equal on all 64 rows), and probed the command on
  sequents a refuter could get wrong (`!a ⊢ a⊗a`, `⊢ ?a, ?~a`, the
  empty sequent with Mix). The chain was stacked on `main`, and the
  gate and `nix flake check` ran at the head. Left open (later.md): the
  comparison's driver still counts linlog's unprovable as unchecked;
  the one-sided and state-equation refutations have no check and no
  lemma; `linlog check` reads no disproof. Prompt 32 is finished.
- 2026-10-18: review of step 35b, the end of step 35 (Opus 5.5 at high,
  the panel): essential nets for IMLL, `ProofStructure::is_essential`
  (directed acyclicity and the dominator condition, with witnesses),
  the engine `Engine::Essential` (`--engine essential`) on the net
  engine's loop made generic over its criterion (`Linker<C:
  Correctness>`, the classical criterion's counters unchanged), and the
  drawing `svg::Style::essential`. The essential engine loses to the
  two-sided engine on every decided row but one by 1.3 to 25 times, so
  the dispatch is unchanged and it runs only when forced. The panel
  refuted nothing in the argument or by counterexamples (692 388 and
  5.8 million linkings against the enumeration) and found one abort
  (140 TB asked of the allocator without a memory bound), fixed. The
  review compared both target sets with their oracles itself (no
  verdict differs; the five known counters on the focused set; the net
  set equal on all 64 rows), read how the essential engine's proofs
  reach the checker (the front door's, as every engine's), and asked
  the session to argue each symmetry break for essential nets, which
  its report does. Stacked on 31d's chain (the changelog, `TARGETS.md`
  and the search module's list of modules resolved by hand); the gate
  and `nix flake check` ran at the combined head.

  The full comparison of 2026-10-18 (the author's run 39110897772,
  linlog 0.1.0 on GitHub's runners, 10 s, one thread): linlog decides
  4 307 of 4 811 problems (4 181 on 2026-10-15), the default race
  4 308; no wrong verdict. "Against the header" rose from 25 to 51:
  each of the 26 new rows is an LLTP file headed Theorem that linlog
  refutes, 38 of the 42 such rows now carry a classical countermodel
  and one an unbalanced atom (31d's command), and the other three are
  `KLE075+1`'s translations, which `plan/notes/lltp-headers.md` already
  explains. Sympli's wins over linlog fell from 122 to 17 (ten proofs of
  class C, seven refutations); class B's rows are all decided, so
  prompt 39 starts with a measurement that ends the step if the cap can
  decide nothing. Prompts 36 and 39 are finished, 37's paragraph on the
  gap study corrected.
- 2026-10-19: review of step 39 (one session, Opus 5.5 at high, 23:50
  to 00:15, beside 32a): the cap is not built, as the prompt's first
  item allows. A scratch probe in `prove_stable`, the one function every
  stable sequent of both focused engines passes, counted the sequents
  whose linear zone holds two or more copies of a literal whose dual
  lies at or below no member of either zone: none on the held-out
  sets' 129 undecided rows (4 516 311 436 stable sequents), on the six
  of the seven refutations still undecided, or on the families' 18
  undecided rows; 12 decided rows meet one, at two copies, in small
  searches. The copy heuristic's own test is looser (a dual inside a
  compound member escapes it), so it could not serve as the cap's
  condition. The review read the probe's diff (the zone's iterator
  repeats copies, so a copied `⊤`-only literal counts), and recomputed
  from the raw outputs that every undecided row ran the two-sided
  engine, wrote its counts, and that its stable sequents equal the
  harness's node total. The raw outputs stay in
  `/tmp/linlog-handoff/39a-probe/` and vanish with a reboot; the report
  keeps the counts. Prompt 37's paragraph on the gap study now says
  what 39 found. Next: step 36 (cyclic MLL and Lambek) beside 32a.
- 2026-10-19: review of step 32a, the web front end's plan and the
  bindings (one session, Opus 5.5 at high, 23:50 to 01:04, beside 39a):
  - `plan/web/README.md`, the step's own plan: which of the design's
    D1 to D60 each of 32a, 32b and 32c builds, version 1 and what it
    leaves out (the net editor, the two-sided classical presentation,
    ordinary logic, Learn's lessons, a progress display), the bindings'
    API call by call, and what the library lacks (`Step` and
    `Applicable` as wire forms, a call for the first steps of a goal's
    proof, ordinary logic's JSON);
  - the crate `linlog-web` (`web/`, unpublished): 19 calls of JSON in
    and JSON, SVG or bytes out that keep nothing between them, the
    library's error JSON thrown, the tab's defaults (work 2²⁶, memory
    96 MiB, a million occurrences, derivations of 4 MiB, recursion depth
    384 under a module stack of 8 MiB, since the host's own stack runs
    out first, measured in Node); the package by wasm-bindgen's CLI at
    the lock's version, `wasm-opt` and cargo-about's notices (5.2 MB, 2.0
    MB gzipped), and the checks `web-package`, `web-wasm-tests` (12
    tests under Node), `web-core-wasm32` (the checker's, the size
    estimate's, the memo's and the memory account's 22 tests on
    wasm32-wasip1 under wasmtime) and `web-bindgen`;
  - two core commits of their own, touching no search: the unit tests
    build without `parallel`, and the checker's table tests and integer
    arguments hold on 32 bits (two tests had named 64-bit byte counts);
  - item 3: no search that can be suspended is needed. On the 48 rows
    with exponentials that the better search decides within 2²⁴ units,
    the default bias's turns decide all, at a median 1.00 and at most
    4.98 times the better search's work; two rows pass five times in
    time under wasm (19.4 on a large sequent, from each turn's restart:
    a follow-up). One departure for the author: the measurement forces
    the engine (focus, two-sided), since the default dispatch now sends
    no decided row of the target set to the turns (departs from the
    design);
  - a fresh-context reviewer's six findings, each fixed.

  The review read the core commits in full, rebuilt `web-wasm-tests`,
  `web-core-wasm32` and `web-bindgen` itself (`--rebuild`, all pass),
  and probed the package in Node beyond the tests: parse errors with
  their spans, unknown modes, a negative or fractional goal, a settings
  array, a tampered session, an unknown wire level, a step on the wrong
  formula, a tiny work and memory bound, a formula nested 5 000 deep,
  the close, the hint, the drawings, all answered as the plan says. It
  found the export call named `_export` in JavaScript (`export` is
  reserved; wasm-bindgen renames it unasked) and named it `export_as`
  (a commit of its own). The chain was stacked on 39's review; the gate
  and `nix flake check` passed at the head. The follow-ups are in
  `later.md` ("Follow-ups: the web bindings"). Next: 32b, the client's
  repository, beside 36a.
- 2026-10-19: review of step 36a, the order kept and cyclic MLL (one
  session, Opus 5.5 at high, the panel, 00:20 to 02:14):
  - `Mode::CYCLIC` (`--cyclic`, the word `cyclic`), unit-free MLL with
    the written order kept: the ordered parse, whose dual of a product
    reverses it and which reads the antecedents reversed; the checker,
    which in the mode allows only `ax`, `⊗` and `⅋` and asks every `⊗`
    to join the two arcs on either side of it (`Fault::Order`), the
    oracle the same by a sort of its own; sessions that split a `⊗` at
    the arcs only; derivations, LaTeX, Typst and SVG without exchange,
    a planar net drawn without a crossing; the Rocq exporter refuses the
    mode. Documents of the mode are written at wire level 2. Mix,
    weakening, units and `-i` with the mode are refused;
  - `ProofStructure::is_planar` (a stack scan with a crossing as its
    witness) and the planar search, the net engine's loop under a third
    criterion that wraps the classical one with two rejections (a link
    crossing the links made, unbalanced literals between its ends);
    35a's balance prune kept with its argument, its three symmetry
    breaks off in the mode (the differential test caught one that
    rejects the only linking of `⊢ a ⊗ a, ~a, ~a`);
  - keeping the order cost no change of the arena's canonical form (the
    written order was canonical already); the ratchet within 0.72 % on
    every journey; the panel, two rounds, refuted no argument and found
    four defects, fixed.
  Two departures for the author, both marked: planarity is a criterion
  wrapping the classical one rather than a second type parameter of the
  loop, as api.md 10.8 had it, and the checker tests the arcs by a scan
  rather than a sort (in form only).

  The review argued the order check against cyclic MLL's tensor rule
  (with the forest's preorder as the cyclic order, the right premise's
  context before the left one going round from the `⊗` is exactly the
  rule), probed the command on thirteen sequents with known answers
  (rotation invariant; `⊢ a⊗b, ~a, ~b`, `⊢ a⅋b, ~a⊗~b` and `a⊸b, a ⊢ b`
  refused, their orderly forms proved), and compared both target sets
  with their oracles itself: no verdict differs; on the focused set
  only the five rows `TARGETS.md` records and the five the classical
  refuter decides; the net set equal on all 64 rows. The chain was
  stacked on 32a's and the keys' scripts; the gate and `nix flake
  check` passed at the head. The follow-ups (a panic past the
  structure's vertex bound with the occurrence limit lifted, older than
  the step) are in `later.md`. Next: 36b, the Lambek calculus, beside
  32b.
- 2026-10-19: review of step 32b, the client's repository and version
  1's core (one session, Opus 5.5 at high, 07:55 to 09:00, beside 36b):
  - the client at `/home/tux/Projects/own/linlog-prover.github.io`, as
    the author's sites are built: Astro 7.3, TypeScript 6, Solid 1.9.17
    (past the 14-day gate for its seroval fix; the author accepted it
    on 2026-10-19), Tailwind 4 with the mockup's tokens, Biome, Vitest
    with fast-check, Playwright in nixpkgs' Chromium, npm under Nix, the
    dendritic flake taking linlog's as a pinned input for `linlog-web`;
    CI pinned by SHA, the store kept in GitHub's private Actions cache,
    and only the built site pushed to the public Cachix cache (asked by
    the review, so that no third-party file reaches it), once the
    author adds the token;
  - version 1's core: the module in a worker with a request-id protocol
    and cancellation by a fresh worker; the sequent field with the parse
    error's place; the calculus's switches; clickable formulas over
    linlog's drawing with a camera and the active goal in view; the rule
    popover, the split chooser, refusals and verdicts in the page's
    words; undo per branch and redo by replay, the steps list; a goal's
    close and all goals'; the four-rung hint ladder; the derivation and
    the finished proof's net (essential for IMLL); every export; the
    link with the session document; autosave; several proofs; import;
    the keyboard path; light and dark; 27 Vitest and 24 Playwright
    tests; a reviewer's five findings fixed, each with a test but one,
    tested after;
  - linlog unchanged but the report.
  Seven departures for the author, each marked in the report: nixpkgs
  and the flake machinery follow linlog's inputs, not the channel
  tarball (D41); the drawing takes the theme's colours from CSS
  overrides, not from `Style` (D26), the exports keep linlog's; `[` and
  `]` move between goals, not the arrows (D17), as the mockup has it;
  the hint ladder works on the active goal and does not pick "which
  goal" (D12); on a phone the bottom band stays a band of icons and only
  the popovers become a sheet (D18); a Steps action in the bottom band
  (D13's list); Euler Math taken from linlog's `cli/fonts` at the pinned
  input.

  The review read the protocol, the link's codec and the CI change,
  rebuilt the client's checks itself (`--rebuild`: 27 Vitest and 23
  Playwright tests then, at vzqxtknr), and drove the built site in
  headless Chromium: a typed sequent reaches the stage with its
  clickable formulas and the calculus's cluster, and the page's own
  link, the link without its session, and hand-written links in Unicode
  and ASCII all reopen the proof; a link whose sequent does not parse
  opens an empty stage without a word (a follow-up for 32c, with three
  more in `later.md`, "Follow-ups: the web client"). The planning
  session created `linlog-prover/linlog-prover.github.io` on GitHub on
  the author's standing word, pushed its `main`, set its two rulesets,
  topics and Pages to the Actions source (GitHub had begun a Jekyll
  build of `main` of its own, which failed and published nothing); its
  CI passed. Next: 32c, the hosting, the licence check and the rest of
  version 1.
- 2026-10-19: review of step 32c, the end of step 32 (one session, Opus
  5.5 at high, 09:07 to 10:20, beside 36b):
  - the deployment: `main` of the client goes to GitHub Pages after its
    checks (upload-pages-artifact and deploy-pages pinned by SHA, a job
    of its own with the only rights to deploy), a `404.html`, a check
    that nothing is written under `/linlog`;
  - the CSP as a meta element (`default-src 'none'`,
    `'wasm-unsafe-eval'`, every inline script and style by hash), with a
    check that recomputes the hashes and reads the policy as a browser
    does, and every Playwright test failing on a violation;
  - the licences served and checked: the bundle's (Vite's
    `build.license`), the module's crates' (cargo-about), the code's, and
    each font's OFL beside it; CC BY 4.0 on the written content;
  - the rest of version 1: offline and installable (a service worker by
    hand, since `@vite-pwa/astro` stops at Astro 5), About with the line
    on GitHub's logs, Practice with nine examples decided by the command
    (seven with saved sessions to watch), the tour of eight real steps,
    Learn's frame with the places for its lessons, Lucide checked at
    build time, and the three follow-ups of 32b's review;
  - a reviewer's two findings fixed (the worker's install read the HTTP
    cache; the CSP check took the last of a repeated directive).
  Three departures for the author, each marked: the service worker's
  scope is `/`, since a scope is a path prefix and the page is at the
  root, so it returns before anything under `/linlog` and routes it to
  the network where the browser can (D49); an example opens as a proof
  of its own and never replaces work, so it needs no warning (D7); the
  hover explanations inside Learn are not built (D47).

  The review read the service worker and the deployment job, rebuilt
  the client's checks itself (`--rebuild`: 42 Vitest and 39 Playwright
  tests, the CSP, licence and path checks), and drove the built site in
  Chromium: no policy violation, the worker active at `/`, Learn's frame
  with Practice, an example opened as a proof. The planning session
  pushed the client's `main`, which deployed the site at
  https://linlog-prover.github.io/. Step 32 is done; Learn's lessons
  (D56, D60) wait for a content session, and the follow-ups are in
  `later.md`. Next: step 33 (MELL nets) after 36b.
- 2026-10-19: the author found the net drawings incomplete: no formula
  of the sequent, and no compound subformula, is written in a drawn net
  (the conclusion edges end blank), in the command's SVG, the essential,
  planar and Lambek drawings and the web page alike. Asked for the
  literature's idiom, the planning session recommended Girard's
  presentation (every formula occurrence a node written as its formula,
  links between them, the conclusions at the bottom) by default and the
  compact drawing as an option; the author agreed. Step 40 does it, one
  session after 36 (`36-net-drawings.md`); D12 says so.
- 2026-10-19: review of step 36b, the Lambek calculus, the end of step
  36 (one session, Opus 5.5 at high, the panel, 08:15 to 10:30):
  - `Mode::LAMBEK` (`--lambek`), L without empty antecedents, and L*
    (`--empty-antecedents`, the word `lambek-star`); the divisions `A \ B`
    and `B / A` in the ordered parse; the ordered reading; the checker
    asks every sequent of L for an input besides its output
    (`Fault::EmptyAntecedent`), the oracle the same by positions;
    two-sided derivations, exports and sessions with `\L`, `\R`, `/L`,
    `/R` and no exchange;
  - the search: `Planar<C>` generic over the criterion it wraps,
    `Planar<Essential>` the mode's only engine, and in L every complete
    linking asked to keep a free hypothesis in every implication's body
    (`keeps_antecedents`); the net engine refuses the Lambek modes, so a
    hand-over at a memory bound cannot drop the condition;
  - a differential test against an enumeration of planar essential
    linkings and a brute-force cut-free calculus (1 566 sequents, 71
    provable only in L*); the panel refuted nothing (the argument by
    Fable 5.1 proved the empty-antecedent equivalence by hand and on
    27 683 nets) and found one wrong index, fixed.
  Three departures for the author, each marked: a Lambek sequent whose
  sides are not given is read from its shapes rather than refused (the
  engine's goals off the roots are such sequents); the division rules
  are a field `Named::division` with a closed enum, since `Named::ALL`'s
  length is part of its type (in form only); the condition of L on nets
  lives in the search and the checker, not in the public criterion,
  which stays L*'s and says so, and the command draws a net only for a
  proof the checker passed in the mode.

  The review read the checker's and the oracle's new rule, stacked the
  chain on `main`, probed the command on 22 sequents with known answers
  in L and L* (order: `a, a\b ⊢ b` proved, `a\b, a ⊢ b` refused; type
  raising and composition proved, composition in the wrong order
  refused; `(a\a)\b ⊢ b` and `⊢ a\a` only in L*), and compared both
  target sets with their oracles itself: no verdict differs, the net set
  equal on all 64 rows, and on the focused set only `mix/11`, which ends
  at the time limit, so its counters say how fast the search ran. The
  gate and `nix flake check` passed at the head. Step 36 is done. Next:
  step 40, the net drawings, then 37 and 33.
- 2026-10-19: review of step 40, proof nets drawn with their formulas
  (one session, Opus 5.5 at high, 10:32 to 11:20, beside 37a): every
  subformula occurrence of the conclusions written as its formula at its
  place in the conclusion's text, the literals along the top under the
  axiom links' arcs, each `⊗` and `⅋` link joining its premises to its
  conclusion below them with the connective small at the joint, the
  sequent's formulas along the bottom in order; the essential net writes
  formulas as the reading reads them and keeps its arrows, input side,
  dominator line and witness; the planar cyclic and Lambek nets drawn
  the same way without crossings. The old drawing is `svg.net=compact`
  (`svg::Style::net`, `NetDrawing::Compact`), with the conclusions now
  written under it. Ids kept (`o<n>` on each formula, `l<m>-<n>`). The
  snapshots and the behaviour lock reblessed in commits of their own; a
  reviewer read the 14 rendered drawings and found nothing that breaks a
  requirement. The review looked at the rendered nets itself (the
  classical net, a four-deep one with every intermediate formula, the
  essential and the Lambek nets), stacked the chain on `main`, and ran
  the gate and `nix flake check` at the head. For the web client
  (step 40b): its pinned linlog input moved, a "formulas / compact"
  choice in Settings, and the page's CSS, which repaints every stroke
  and text of a drawing in ink and so removes the essential net's
  green input side, exempting the drawing's input, dominator and
  highlight colours.
- 2026-10-19: review of step 37a, the focused inverse method (one
  session, Opus 5.5 at high, the panel, 11:00 to 15:50, paused 13:08 to
  13:27 for the author):
  - `Engine::Inverse` (`--engine inverse`), forward saturation in every
    commutative mode, deciding without exponentials and proving with
    them without a copy bound; its refutations reported as exhausted,
    without a certificate; each of its eight filters argued in the
    report, put to the panel by name, and caught by the committed tests
    in a deliberate fault each (16 faults); no dispatch row yet;
  - the measurement (60 s, one thread, default against inverse): all
    ten of Sympli's class C proofs in at most 0.3 ms (the default one),
    all six refutations in at most 0.64 s (the default two), 113 of the
    384 rows no tool decided at 10 s (the default 26); on the held-out
    sets 38 won, 16 lost, 0.93 of the default's time where both decide;
    the families 66 lost and none won; no contradiction between the
    engines;
  - the panel: the argument (Fable 5.1) found an incoherent goal off
    the roots refuted, and then that the refusal turned away goals
    after a contraction, both fixed; the limits found three unpolled or
    uncharged stretches, fixed; the counterexamples none in 18 500
    cases.
  Five departures for the author, each marked: tries over the sorted
  zones as the index rather than feature vectors; no partially applied
  rules or percolation, premise choices pruned instead; no irredundancy
  conditions for weak premises; `Context` and `Classes` kept in the
  focused engine's module, sorted lists rather than bitsets; a rule
  application's transient candidate lists not charged to the memory
  account.

  The review checked every refutation of the inverse engine in the
  measurement (233) against the comparison's runs of 2026-10-15: none is
  a problem another tool proved (apll left out, whose refutations are
  known unreliable); of the 37 against an LLTP header that says
  provable, the default refutes every one, so they are the known wrong
  headers. It read how the engine's proofs reach the checker (the front
  door's, as every engine's), stacked the chain on `main` after step 40
  (the render-svg ceiling holds with both), and ran the gate and `nix
  flake check` at the head. Next: 37b, the dispatch rows and the
  saturation refuter's certificate.
- 2026-10-19: review of step 37b, the end of step 37 (one session, Opus
  5.5 at high, the panel, 16:05 to 20:15):
  - no static feature of a sequent separates the inverse method's wins
    from its losses (every feature's range overlaps), so it takes turns
    beside the default engine on two dispatch rows (intuitionistic
    goals with an exponential, two-sided; Mix without weakening,
    focused): after a head start of 2²⁴ of the engine's units, a turn
    each time that work doubles, with 1/32 of it as its budget, the
    turns together at most 1/16 of the engine's work. The review's note
    that a one-shot probe could slow medium-speed rows changed it twice
    (growing turns, then 1/32 when 1/16 lost a row proved at 54 s);
  - `Refutation::Saturated` (wire level 3): the saturated set as a
    certificate, checked in `search/saturated.rs` without the engine's
    code (the rules read off the forest again, the set closed under them
    and Mix, a hole of the goal's phase that no member fills), the
    argument resting on focusing's completeness; a wrong set refused by
    a test for each condition; the Rocq export refuses the kind;
  - measured before and after (60 s, one thread, the same cores): the
    held-out sets 727 to 766 decided, the other 263 rows 12 to 75, the
    families 111 to 111, nothing lost; Sympli's ten proofs and the six
    refutations all decided; after over before by the default's time,
    the median 1.000, 1.003, 0.988 and 0.013 under 10 ms, to 1 s, to
    10 s and above, the worst 1.42 (a row of 36 to 51 s);
  - the panel, two rounds: no break of soundness (71.3 million
    exhaustive sets on small provable goals, none accepted), four
    defects fixed (a valid set refused, uncounted work in three places,
    `Limits::work` ignored by the check).
  Four departures for the author, each marked: turns rather than a row
  of the inverse method's own, growing and restarting since it cannot
  be suspended; a row decided close to the limit can be lost to the
  turns (none was); the check's memory uncharged and
  `Disproof::check` without a stop; two of the 58 new refutations
  (`SYJ208+1.005`) not answered by the default within 60 s, by the
  forced engine in 12 s.

  The review checked every unprovable answer of the after-run (506)
  against the comparison's runs: none is a problem another tool proved.
  It read the certificate check's argument, stacked the chain on
  `main`, and ran the gate and `nix flake check` at the head. Step 37
  is done. 37a's last commit was checked by planning's `nix flake
  check` at the head that holds it (its own goal was cleared). The web
  client reads wire level 2; the polish step moves its linlog input,
  after which a saturation refutation reads at level 3.
- 2026-10-19: the steps from 32 on renumbered in the order they ran and
  will run (the author's request): 35 → 32 (MLL engines), 39 → 33 (the
  `⊤` cap), 32 → 34 (the web front end and its design session), 36 → 35
  (cyclic MLL and Lambek), 40 → 36 (the net drawings), 37 stays (the
  inverse method), the web client's polish is the new 38, 33 → 39 (MELL
  nets), 34 → 40 (cut), 38 → 41 (first-order logic). Their prompts,
  reports and research notes are renamed, every path to them follows,
  and the step numbers in the table, the prompts not yet run,
  `later.md`, the handoff and the rules files are the new ones; the
  Status log above, the decisions' text, the reports and the notes keep
  the old ones, and a session's label (35a, 40b, …) is always the one
  its report gives it. Next: step 38, the web client's polish, when work
  resumes.
- 2026-10-22: review of step 38, the web client's polish (one session,
  Opus 5.5 at high, 20:03 to 21:50, started and reviewed by the session
  `linlog-ef` acting as planning):
  - all eleven items in the client's repository (`qmxurvqt`, eight
    commits on `pnrwuykw`): one token set and spacing scale with a check
    that fails on a raw value; one grammar of controls; every control
    measured in 23 states at both widths by Playwright (44 by 44 on a
    phone, 24 by 24 on a desktop); More on the phone; the two-sided
    switch in classical mode alone; every search's engine beside its
    work with its source on hover and in Learn's reference, each source
    read in the work itself or an open text that states it; Settings →
    Engine (built, through `prove` forced at one unit of work, since a
    bindings call over `search::engine_for` cannot pass the client's
    check while its lock names only linlog's `main`); 52 practice
    sequents in 8 lessons, each decided by `linlog prove` and each of
    the 29 provable ones a session `linlog interact` checked; the
    saturation refutation shown as the other checked ones;
  - checked here: the report's claims against the commits, the practice
    evidence (52 runs, 29 sessions exit 0, 23 unprovable), the
    screenshots (76 before, 76 after, a pair read), no change of the
    CSP, the service worker or the workflows; the client's `nix flake
    check` at the stacked head below; step 38's own at `qmxurvqt` and
    at linlog's `ruzzorqu`.
  After its report the session ran a second screenshot review (14
  findings, each answered) and read the classical refuter's ground in
  the Handbook of linear logic (§1.1, Theorem 1.8.1); its goal's judge
  then kept asking for a source that states the refuter's soundness
  in so many words, the theorem's contrapositive, and after four
  rounds of one sentence each the supervisor cleared the goal. The
  client's head is `yxtvvlsm`, checked here; the lesson for the goals:
  "each checked against its source" reads to the judge as "stated in
  a source", so a goal says which claims a session may derive.
  For the author: the screenshots (`/home/tux/Projects/own/
  linlog-step38-screenshots/`, `before/` and `after/`), the eleven
  judgement calls and two departures in the report, and one
  disclosure: the research sub-agent sent the author's e-mail address
  to the Unpaywall API, which asks for one; nothing else was sent.
- 2026-10-22: every dependency of both repositories updated, at the
  author's request, unattended from 21:15:
  - linlog (pushed, `tvuzzowm`): Cargo update (15 crates); flake.lock
    (nixpkgs of 2026-10-20, rustc 1.98.1 → 1.99.1); clippy 1.99's
    `assert_is_empty` met at its 10 sites and a redundant doc link;
    wasm-bindgen 0.2.129; the artifact actions; the fuzz nightly of
    2026-10-21 and its lock; foldhash 0.2 (the target sets equal to
    `37b` and `net-37b` on every decided row, `mix/8` 0.6 % slower in
    six runs each); the ratchet's ceilings re-recorded;
  - the toolchain's counts, investigated on the author's word: 1.99.1
    cost `Tally::add` 16 % and `Split::shift` 10 % more instructions
    (search-qbf-20-2 +4.1 %, batch-families +4.0 %, pinned time +3.4 %
    and +3.0 %), won back and more by keeping an atom's sums together
    in the counts (`oytkvrlx`: −10 % and −17 % against 1.99.1 before,
    the target set's counters unchanged); the readers +4 to 6 % (time
    +7 to 8.5 %, read-spec 4 % faster) from the standard library's
    inlined string search, raised in the ceilings with the author's
    yes; whether instruction counts suit the ratchet is a follow-up in
    `later.md` ("Follow-ups: the benchmarks");
  - held back: resvg 0.48 (krilla-svg 0.8.1 still takes usvg 0.47,
    whose tree the PDF export hands it), install-nix-action 31.11.2 and
    crates-io-auth-action 1.0.6 (under fourteen days old);
  - the client (stacked on step 38): its lock at linlog's `tvuzzowm`,
    astro 7.3.7, Vite 8.3.4 (the dev server's advisories, within the
    age gate), `@playwright/test` 1.64.1 past the gate with the
    author's yes, recorded in its rules; TypeScript 6 and solid-js 1.x
    kept; its actions current; `update-deps` now covers all of it.
  Next: step 39, MELL nets with boxes.
- 2026-10-23: review of step 38b, the author's follow-ups to the polish
  (one session, Opus 5.5 at high, 22:20 to 00:26, unattended from
  23:58): native zoom (a pinch and Ctrl with the wheel on the stage,
  the browser's zoom everywhere else); the exports and the stage in
  five math fonts (Euler Math, the default and byte for byte unchanged,
  STIX Two Math, Garamond-Math, Asana Math and, at the author's word,
  New Computer Modern Math; every OpenType math font of TeX Live was
  checked against the drawings' 208 characters, and Latin Modern, the
  TeX Gyre fonts and Libertinus lack `⅋`), each width table read from
  its file and checked glyph by glyph, `svg::MathFont`, `--font`, the
  bindings' settings, the stage's font in Settings with the exports
  following it; light dismiss; 21 harder practice problems, each
  decided and the 14 provable ones with checked sessions; the tab
  chip's spacing; every font's licence met where a copy travels
  (`linlog-cli`'s licence field now `EUPL-1.2 AND OFL-1.1 AND
  LPPL-1.3c`, New Computer Modern's notice under the LPPL's clause 6);
  and goals and tabs (open a goal in a new tab; fill a goal from
  another tab's proof, through `Proof::onto` and `Interactive::fill`,
  the graft checked in the goal's mode).
  - checked here: the chain's diff, the crate as `cargo package` lists
    it (each font beside its licence), the service worker (the four
    optional fonts join its own files, cached when first asked for;
    nothing reaches `/linlog/`), `Proof::onto`'s matching and that
    every graft passes the checker; the gate and `nix flake check` at
    linlog's head, the client's `nix flake check` at its head;
  - fixed here, as commits of their own: `MathFont::ALL` a slice,
    `Error::SequentMismatch` non_exhaustive and `MathFont` in core.md's
    list (the API's rules); `Proof::onto` matching through buckets by
    the written formula instead of n² comparisons in a call without a
    stop;
  - two departures, at the author's request: other fonts than Euler
    Math in the exports (D25, D16) and on the stage (D53). Seventeen
    judgement calls are in the report. The supervisor replaced the
    session's goal with one naming the five requests added during the
    run, and cleared it when the work was done.
  Step 39 waits for a week's quota (estimated 13 to 20 % of this
  account's); the privacy page waits for the author (`later.md`).
- 2026-10-23: review of step 38c, the author's three requests on the
  calculus (the session step-38b, Opus 5.5 at high, 08:12 to 08:40):
  a goal opened in a new tab keeps the original tab's mode (the fault
  was the goal's text, which wrote each hypothesis in its one-sided
  form, so that an intuitionistic goal had no reading; a hypothesis is
  now written as its formula's dual); each tab keeps its own mode
  across a reload, a new empty tab the visit's last; a tab's calculus
  mark opens that tab's switches at both widths and by keyboard, the
  phone's More sheet no longer holds them, the desktop stage keeps its
  cluster (D58's place); and the band's Logic and Status popovers,
  which the scrolling row of tabs had clipped since version 1, are
  drawn. Checked here: the fix, the client's `nix flake check` at its
  head (`nvoxzkyx`), linlog's at this entry. "(departs from the design:
  D58, at the author's request)"; five judgement calls in the report.
  The goal's judge asked after the work for proofs of the messages
  themselves, so the supervisor cleared the goal. Also for the author:
  a gpg prompt that timed out while the session made its workspace left
  a git worktree entry without files, which the session removed by
  hand from linlog's `.git/worktrees/`, as `git worktree prune` would;
  nothing else under `.git` was touched.
- 2026-10-23: review of step 38d, a goal's formulas in their reading
  (the session step-38b, 08:45 to 09:00): the bindings' view gives each
  goal formula `reading`, the existing public `Reading::formula`'s text,
  in intuitionistic mode (absent in classical mode, no wire level), and
  the page writes it in a goal opened in a new tab, the split
  chooser's lists, the rules popover's heading and the formula buttons'
  names, the dual kept as a fallback; a hypothesis `A ⊸ B` now reads
  `A ⊸ B` there. Checked here: the commit, `nix flake check` at linlog's
  `wstpsxur` (pushed before the client moved its lock) and at the
  client's head.
- 2026-10-23: a step inserted at the author's word: the intuitionistic
  surface (`40-ill-surface.md`), two-sided ILL sequents as the public
  face, the one-sided form compiled from them with every occurrence's
  side recorded, every intuitionistic output raised through the
  reading, a round trip; the design is the planning session's, accepted
  by the author ("note this down as a separate step; go with the order
  you think best"). It runs after step 39, which does not depend on it
  and whose prompt is finished, and before cut, which extends its side
  table to cut formulas: cut is now step 41 (`41-cut.md`, with a section
  on what it builds on), first-order logic step 42 (`42-first-order.md`,
  likewise, depending on 40 too). Their prompts and research notes are
  renamed and every path follows; the Status log, the decisions, the
  reports and the notes keep the numbers they were written with. The
  author runs the steps left on the other account (Max 20x).
- 2026-10-23: the web and Learn added to the steps left, at the author's
  word, placed by the guidance on sessions (a fresh context per unit of
  work, one writer per coupled change): step 39 unchanged (its second
  session is full; its practice and lesson 8's boxes go to 43b); step
  41 gains a fourth session, cut on the web page (the interactive cut
  rule, elimination step by step on the derivation and the net); step
  42 a last session, first-order logic on the page; and a new step 43,
  Learn's lessons in D56's sequence and D60's order with their practice,
  content only, in three sessions (43a lessons 1 to 5, 43b 6 to 9 with
  the nets with boxes and the two-sided surface, 43c cut and the
  quantifiers after 41 and 42), D60's order confirmed with the author
  from each session's outline. 43a and 43b touch only the client's
  content and may run beside step 41's linlog sessions.
- 2026-10-23: the author's decisions on the judgement calls of sessions
  38 to 38c and the open points, from the planning session's list with a
  recommendation each, all taken as recommended: the privacy page names
  Fabian Lukas Grubmüller at privacy@grubmueller.dev, with no Impressum;
  the calculus's switches live on the tab's chip alone; a forced engine
  lasts for the visit; the essential net's input side leaves green; the
  popover's mode in the switches' words; "Goal 2 · 1 open"; the additive
  path's reference claims nothing unsourced; "Fill from …" names the tab
  by its sequent; and, the author's rule, every colour that means
  something stays distinct for colour-blind visitors and never stands
  alone. These are session 38e (`38-web-polish.md`, its last section),
  which may run beside step 39's first session. The faked bold of math
  text and the dark glow on the formulas were mended here (client
  `lwrmzpqv`, pushed); the compact net's edges in the descenders went to
  step 39's second session. Every other judgement call of 38 to 38c and
  the departures (the fonts, D25, D16, D53; the chip, D58; the phone's
  seven-icon band) stand as built.
- 2026-10-23: a logo for linlog, at the author's word, as sessions 38f
  (the design: candidates shown to the author, who chooses) and 38g (the
  logo in the client's favicon, icons, header and link previews, in
  linlog's README, which crates.io renders, and its rustdoc, and files
  with a checklist for what only the author can set: GitHub's avatar and
  social previews, a Zenodo community), the last section of
  `38-web-polish.md`, after 38e.
- 2026-10-23: step 44, a guide to linlog for AI models, at the author's
  word: research of the current practice first (`llms.txt`, Agent
  Skills, the vendors' guidance, whether an MCP server helps most, the
  last the author's to decide), a compact summary and a full reference
  from what defines each feature, every example run by a test, tried on
  a small model given nothing else, served in the repository, on the
  rustdoc site and at the page's root, and kept true by every later step
  under a rule it adds to conduct.md. After 40; may run beside 41.
- 2026-10-23: step 45, the second release, 0.2.0, at the author's word,
  after every planned step: a fourth baseline on a night the author
  gives, then the release prepared as 0.1.0's was, the break the closed
  enums' new variants call for found by a tool and listed with what to
  do instead, the tag and publication the author's.
- 2026-10-23: step 46, research for what to add after 0.2.0, at the
  author's word, after the release: the scope notes' areas updated and
  new ones beside them, read in sources by sub-agents, what users say
  from what is public, a ranked list with a recommendation per decision
  for the author, then the prompts of the steps the author chooses,
  numbered from 47.
- 2026-10-23: step 46's research gains an area of its own at the
  author's word: correctness verification and its feasibility (the Rust
  checker verified or shown to refine the Rocq library's, a checker
  extracted from Rocq run beside it, certificates for more verdicts,
  each weighed by what it would prove and cost).
- 2026-10-23: review of session 38e, the author's decisions of that
  day (Opus 5.5 at high, 12:40 to 13:00, started and reviewed here,
  beside step 39's first session; the planning session on the Max 20x
  account, unattended from 12:50 at the author's word):
  - all ten items in the client (twelve commits on `lwrmzpqv`, head
    `osyprzqo`): the privacy page at `/privacy/` (each statement citing
    one of ten sources, GitHub's entry on the Data Privacy Framework's
    list read on the day), linked from About, the wide bottom band, More
    on a phone and the 404 page; the switches on the tab's chip alone;
    a forced engine for the visit; every colour of meaning checked by a
    test over the tokens under Machado, Oliveira and Fernandes's
    severity-1.0 matrices (OKLab distance 8 simulated, 15 in full
    colour), the nets on Okabe–Ito hues, a tab's verdict a shape as
    well as a colour; the essential net's input side blue; the five
    smaller items. Its reviewer's four findings were each fixed.
  - checked here: the diff (the two touch-target and dismissal tests
    changed only where the stage's cluster left); the matrices against
    the published table; the privacy page's citations (revFADP Arts.
    19, 25, 32, 49, the DPO's Annex 1, the TCA's Art. 45c, GDPR Arts.
    6(1)(f), 13, 45(3), Decisions 2021/914 and 2023/1795); before and
    after screenshots read; the client's e2e, unit, typecheck, CSP and
    licence checks rebuilt with `--rebuild`, and its `nix flake check`
    at the head below.
  - fixed here, a commit of its own: the status popover's "1 open
    goals" (client `zxqpkpnt`). Also removed: links to the client's
    `node_modules` and `.cache` that its dev shell had made in linlog's
    main checkout, untracked, nothing else touched.
  - for the author: four departures, "(departs from the design)": D58
    (no cluster on the stage) and D55 (the dock's counter), both at the
    author's request; D53 (a tab's verdict a coloured shape, not a dot)
    and D26 in its values (the verdict colours re-chosen in lightness
    and a few degrees of hue to pass the colour check, the accent from
    indigo to violet, the checked proof's green bluish by night), both
    by the colour rule; and nine judgement calls in the report
    (`plan/reports/38b-zoom-fonts-dismiss.md`, "Session 38e"), among
    them the colour thresholds of 8 and 15 and the tritanopia matrix
    that its paper does not claim to handle. Screenshots:
    `/home/tux/Projects/own/linlog-step38e-screenshots/`. The privacy
    page went live before the author read it; the author's word: leave
    it up, to be read later (its legal basis, legitimate interest, and
    GitHub as the one who decides on its logs are the page's own
    reading, which it says).
  Next: session 38f, the logo's candidates; step 39b after 39a.
- 2026-10-23: review of session 38f, the logo's candidates (Fable 5.1
  at high, 13:50 to 14:10, with a follow-up): five candidates, each a
  word mark and a square form in Figtree Bold outlined (OFL 1.1, no
  Reserved Font Name, read in its file here), shown at every size and
  place in a private artifact; then the lollipop in seven colours. The
  author chose **the lollipop in violet** (the "i" of linlog drawn as
  `⊸` stood on end, the square form `⊸` lying down) under **CC BY 4.0**,
  with three guards against later colours: the logo's colour a token of
  its own with fixed values, apart from the accent; that token in the
  colour-vision test's band group, so that a later colour too close to
  it fails the client's check; a rule saying so. Before choosing, the
  author asked whether the logo infringes anything: two research
  sub-agents (Sonnet 5.5 at medium) found the parts free (Figtree's
  licence; the ring and bar drawn from geometry; a sign is no work),
  no product named linlog by web search, and no tool of the field with
  a `⊸`, a ring-dotted i or a bar-and-ring mark (`lolli` has no logo;
  Rocq's and Agda's rendered and looked at here); the four trademark
  registers could not be queried from here, and the searches the
  author may run by hand were given. Files:
  `/home/tux/Projects/own/linlog-logo/` (`lollipop-colours/violet/`).
  One departure, not taken: the par candidate's Euler Math (D25). Next:
  session 38g, the logo placed.
- 2026-10-23: review of session 39a, MELL proof nets with boxes (Opus
  5.5 at high, 12:40 to 14:50, beside sessions 38e to 38g): the type
  `MellStructure` (`core/src/nets/mell/`), unit-free MELL in classical
  mode with or without Mix, a generalised `?` vertex with any number of
  copies, each weakening hung on an axiom link (Guerrini and Masini);
  the criterion `is_correct` (Danos–Regnier at every box depth, the
  boxes inside contracted), independent of any engine, its witness
  wrapped in `NetError::InBox` inside a box; `sequentialize` into a
  dyadic term and `from_proof`; four new `NetError` variants (the enum
  is non_exhaustive). The panel (the argument on Fable 5.1 at high,
  confirmed from its transcript; counterexamples on Opus 5.5; integers
  on Sonnet 5.5) and a fresh-context reviewer: no soundness finding;
  the round trip's identity claim was wrong and is now claimed only
  where no occurrence repeats; two quadratic paths made fast.
  - checked here: the net target set against `net-after-cyclic` (64
    rows, no verdict or counter differs); a probe of my own in release
    (5 513 proofs of random MELL sequents to nets and back, and 230 666
    damaged nets, 4 372 refused, every accepted one sequentialized into
    a term the checker accepts); the gate and `nix flake check` at the
    chain stacked on `main`, and again with 38g on top.
  - for the author, three departures "(departs from the design)": a
    proof's net is canonical only up to the link each weakening hangs
    on and, where an occurrence repeats, up to which copy a rule takes
    (a loose weakening could not be checked; some nets are the reading
    of no term); `MellStructure` a type of its own beside
    `ProofStructure`; `from_parts` and `from_proof` take `&Limits`.
    Intuitionistic MELL nets are left out (`NotMell`).
  Next: session 39b, the drawing, the JSON form, the command and the
  bindings.
- 2026-10-23: review of session 38g, the logo placed (Opus 5.5 at high,
  14:15 to 15:00): in the client, the six SVGs under `src/logo/` the one
  source, every raster drawn by the flake (`nix build .#logo`, resvg),
  the favicon, the manifest's icons, the Apple touch icon, the link
  preview, the header's mark (30 pixels at the author's word, a commit of
  the planning session's), About and the 404 page; the guards as the
  author asked, the logo–accent pair exempt only while equal (a
  correction of the brief's guard, which a heads-up box in the
  session's pane caught); the licence check requires every served image
  to be the logo's under CC BY 4.0. In linlog, README's head (a
  `<picture>` by the site's URL), the rustdoc's logo and favicon, and
  `rocq/README.md`. Checked here: the client's checks rebuilt with
  `--rebuild`, its screenshots and the live site's, every logo URL
  answering; the gate and `nix flake check` at the stacked head. For the
  author: the GitHub avatar and the two social previews
  (`/home/tux/Projects/own/linlog-logo/for-github/CHECKLIST.md`), and
  whether crates.io shows README's `<picture>` (unverified until the
  next release).
- 2026-10-23: Practice and Learn separated, at the author's word:
  Practice a place of its own, outside Learn's frame (departs from the
  design: D47, at the author's request), with many problems from easy to
  very hard, sorted by category, a random one, and only derivable
  sequents offered; Learn the step-by-step introduction (the connectives
  one at a time, what cannot be proved and why, proof nets), D60's
  lessons; both drawing from one store of problems, whose verdicts and
  sessions a check of the client's flake runs linlog's command over.
  Step 43 gains a first session for the store and Practice (43a, after
  39, beside 40's linlog session if wanted), the lessons become 43b to
  43d, and the prompts of 41 and 42 and the handoff follow.
- 2026-10-23: invertible rules applied automatically, at the author's
  word (a toggle, off by default, with a tooltip, as Click & coLLecT's
  auto-reverse option, whose text was read): session 38h, the last
  section of `38-web-polish.md`, in linlog's interactive layer, the
  command and the bindings first, then the page; after 39b's push and
  before step 40, since both touch the interactive layer.
- 2026-10-23: review of session 39b, the end of step 39 (Opus 5.5 at
  high, 15:20 to 16:30): `svg::mell_net` draws a `MellStructure` with
  formulas and compact, each `!`-box a rectangle around its contents,
  nested boxes nested, the doors on the box's border, ids `o<n>`,
  `v<k>`, `b<k>` and `l<x>-<y>`; the compact drawing's edges begin at
  each font's depth (MLL and MELL); the JSON form at wire level 4, its
  reader through `from_parts` within the limits; `prove --net` and
  `check --net` give a classical MELL proof its net in text, JSON, SVG,
  PNG and PDF (`--net --format json` new, for MLL nets too); the
  bindings' `draw_net` draws it. Its reviewer fuzzed the JSON reader
  (30 000 documents, nothing) and found a compact edge through a box,
  fixed with a test.
  - checked here: the renders in the five fonts looked at; the net
    target set against `net-after-mell` (64 rows, nothing differs); the
    command run by hand (a MELL net in text and JSON, the refusal in
    intuitionistic mode); the gate and `nix flake check` at the head.
  - for the author, two departures "(departs from the design)": a
    weakening's link is not drawn (its description names the literal it
    hangs on) and a box shows no door for it; a `!` conclusion with
    doors sits one row above the bottom row in the drawing with
    formulas. The brief's "check of a net document" and `seq` showing a
    net do not exist in the command, so the session did not invent them.
  Next: the client's lock moved so that the page draws nets with boxes.
- 2026-10-23: review of session 43a, the problem store and Practice
  (Opus 5.5 at high, 15:25 to 16:37, beside 39b): 425 problems (392
  provable: Easy 76, Moderate 109, Hard 123, Very hard 84; all twelve
  fragments, all six calculi), 311 generated for a target level, 49
  from the literature (the Handbook of linear logic, Wikipedia's
  "Linear logic", single formulas cited), step 38's 73 joined; the
  client's flake check `problems` runs linlog's command over the store
  (planted wrong entries fail it); Practice a sheet of its own from the
  bottom band, only provable problems, filters, a random one, the
  visitor's own proofs marked (`linlog-practice`, on the privacy page).
  The difficulty: steps plus the bits of choice a count of atoms does
  not settle, levels at 6, 14 and 30, validated by Haiku 5.5 and Sonnet
  5.5 in four rounds declared in advance: effort (4.2, 7.8, 15.2, 20.5
  commands) and first-attempt success (19, 15, 11, 6 of 20) ordered by
  the levels; plain success at its ceiling below Very hard, which the
  session showed cannot be separated with these solvers, and which the
  supervisor accepted and stopped it at.
  - checked here: the store check rebuilt (`--rebuild`), eight problems
    decided by hand with the command, the screenshots, the sources
    (single formulas, no text copied).
  - for the author: the four levels and their names; plain success not
    separating the lower levels (students could test it); on a phone,
    Export moved into More's sheet (departs from step 38's band); the
    departure from D47, at the author's request.
- 2026-10-23: the MELL drawings against the literature, at the author's
  question: a research sub-agent (Sonnet 5.5 at medium) read the figures
  of four open sources (Laurent's slides in Faggian's LMFI 2025 course;
  Straßburger, RR 6013, Fig. 10; Guerrieri, Manara, Pellissier, Tortora
  de Falco and Vaux Auclair, TLLA 2021; Chouquet and Vaux Auclair, LMCS
  17:4). Boxes as rectangles, doors on the bottom border, conclusions at
  the bottom and weakenings drawn free match (none draws a weakening's
  jump, so 39b's first departure is the literature's practice); the
  dashed premises of `⅋` and `?` and a `!` conclusion one row up are
  linlog's own; one `?` node with many premises is one of two camps.
  The author asked for the textbook forms as options beside Formulas
  and Compact: session 38i, the last section of `38-web-polish.md`,
  after 38h and before step 40.
- 2026-10-23: the author's word on the day's departures and judgement
  calls, each as recommended unless said: the colours of 38e (the
  verdicts re-chosen, the accent violet, a verdict a shape as well as a
  colour), its smaller choices, 38g's logo files, 39a's and 39b's
  choices and 43a's kept as built; on a phone Practice keeps Export's
  place in the band (Export in More); Practice's four levels accepted
  as they are; a forced engine reset by a reload (a visit is a page
  load); and, against the recommendation to note it for later,
  intuitionistic MELL nets planned now, as session 39c (the last section
  of `39-mell-nets.md`), after 38i and before step 40. The GitHub
  avatar and the two social previews are set, and the privacy page
  read; both closed.
- 2026-10-23: review of session 38h, invertible rules applied by
  themselves (Opus 5.5 at high, 17:31 to 19:00): `Interactive::invert`,
  `invert_all` and `is_invertible`, one set in every mode, each step
  validated by `expand` (`⅋ ⊥ & ⊤`; `!` with only `?` beside it; `1`,
  `⊗` and the axiom on the whole goal; no `?` rule, no Mix, no `wk`),
  its sources read (Liang and Miller, Miller and Saurin, Chaudhuri's
  thesis, Curien) and the affine, Mix and ordered cases derived and said
  so; `interactive::Options { invertible }`, off by default;
  `linlog interact --invertible`; the bindings; on the page a switch in
  Settings with its tooltip, undo going back to the visitor's last
  choice, the hint ladder's first rung reading linlog's judgement, which
  mends a fault of the live page (it called dereliction `!L` invertible
  and missed `\R` and `/R`; caught by a heads-up box in the session's
  pane). Checked here: the sets against their sources and Click &
  coLLecT's; linlog's part stacked and pushed before the page's; the
  client's `nix flake check` at the stacked head. No departure.
  - fixed here, in the client: Practice's test of a reload failed on
    CI's runner (twice, so the site was not deployed after 43a); the
    page closes the open menu when the active proof changes, and loading
    the link at the start changed it, so Practice opened in that moment
    closed by itself; reproduced on one core (5 of 24), mended (60 of
    60), a commit of its own (`tqxskttq`).
- 2026-10-23: review of session 38i, the nets drawn as the textbooks
  draw them, as options (Opus 5.5 at high, 18:19 to 21:00, paused from
  19:05 to 20:15 at the author's word): `svg::Style::net_look`
  (`NetLook`: premises dashed or plain, conclusions raised or at the
  bottom, the `?` node one node or its rules `?d`, `?c`, `?w`), the
  presets `NetLook::LINLOG` (the default, no snapshot moved) and
  `NetLook::TEXTBOOK`, each choice citing its figure in `core-export.md`;
  `--style svg.net_look=textbook`; the bindings; Settings → Net drawing
  with a Look row and a row per option, kept with the settings, the
  stage and the exports drawing with it. Its reviewer found six wires
  merging into one bar in the compact drawing, fixed with a test.
  Checked here: the renders of the default and the textbook look, the
  screenshots, both parts pushed (linlog `urvnvuvk`, the client
  `xkyksmut`). No departure. Left to 39c: the default drawing's merged
  door wires (a heads-up box in the session's pane).
- 2026-10-24: at the author's word, the Rocq library leaves for a
  repository of its own before 0.2.0: `linlog-prover/rocq-linlog`,
  started fresh (no history carried over), as step 45's first session
  (45a; the baseline becomes 45b and the release 45c); the library, its
  tests, the bridges and their flake modules move, linlog keeps the
  exporter and its certificate checks against the library taken as a
  pinned input; the planning session creates and sets up the repository
  as the client's (the author's yes for that task). Also the author's
  word of the night: continue unattended through every step, at any
  hour; a stop comes as a graceful stop.
- 2026-10-24: review of session 39c, intuitionistic MELL nets (Opus 5.5
  at high, 20:20 to 03:30, paused 21:31 to 01:46 at the author's word):
  `MellStructure` admits intuitionistic mode, decided by 39a's criterion
  without Mix, exact because every sequent of a classical unit-free
  proof without Mix holds one output (derived, cited to Lamarche's
  Prop. 1 and Di Donna and Tortora de Falco's Prop. 75; Accattoli's "no
  IMELL criterion without boxes or jumps" met by both); the essential
  drawing with boxes (`svg.essential`), in both looks; the default
  drawing's door wires kept apart; the page's net tab live for an
  intuitionistic MELL proof. The panel (the argument on Fable 5.1, its
  model confirmed): no finding against the criterion; a door-wire
  overlap and its fix's overreach mended. Checked here: the derived
  invariant by hand (the axiom one output, `⊗` adding less one, every
  other rule keeping it; only `⊤`, `0` and Mix break it); a release
  probe of my own (2 048 engine proofs, 65 771 accepted mutants, every
  term accepted in intuitionistic mode); the renders; the linlog part
  pushed before the page's. One departure, "(departs from the design)":
  no essential criterion with boxes, the essential drawing highlighting
  the classical switching cycle that decides the structure. Follow-ups
  in `later.md` ("Follow-ups: the exports"). Next: step 40.

- 2026-10-24: review of step 40, the two-sided surface (two sessions,
  Opus 5.5 at high, 02:55 to 10:05, unattended):
  - 40a: `IllSequent`, a strict ILL parser refusing `~ ^ ⅋ ? ⊥` with a
    hint, its JSON form (wire level 5), `read_one_sided`; every
    occurrence's side recorded at lowering, pinned equal to
    `Reading::new`; every intuitionistic output raised (refutations,
    describe, the command, trees, LaTeX, Typst, SVG, nets, the
    bindings), property tests for no classical symbol and the round
    trip; the permissive input refused by default, kept behind
    `--ill-syntax one-sided`; the page reads with `read_as`, its `~(…)`
    fallback gone, all 178 intuitionistic Practice problems parsing
    strictly. The research found Yalla's `iformula` and `ill2ll` the
    same shape and changed nothing. Its reviewer's three findings
    (`-obot` slipping the scan, JSON read past `--occurrence-limit`, a
    misplaced `|-` named as `⅋`) fixed with tests.
  - 40b: `ClassicalSequent` records one byte per occurrence (the side
    written and whether as an implication) from the parser's own pass,
    nothing computed; `TwoSided` draws a classical derivation two-sided
    with `~L`/`~R` steps where a negation was written, behind
    `ViewOptions::classical` (`--classical-sides one|two`, one-sided the
    default); the page's "Two-sided" switch live (D58). Its reviewer's
    finding (a compact `?w`/`?c` run on both sides named for one)
    fixed.
  - checked here: the strict parser's refusals and hints, the
    permissive flag, the raised trees and refutation texts, and the
    classical view (`⊸L`, `~R`, `⅋R`) run by hand; the target sets
    unchanged at both sessions (0 of 145 and 0 of 64 rows differ); the
    two sessions' linlog parts pushed before their page parts, the
    report's two sections merged by hand.
  - for the author, two departures "(departs from the design)": the
    engines and the checker still compute `Reading::new` on the lowered
    forest rather than reading the recorded sides (a test and a
    `debug_assert` pin them equal); `Proof::derivation_within` stays
    one-sided whatever `ViewOptions::classical` says (a released
    method's return type cannot change), a library user calling
    `TwoSided::new`. One-sided JSON, LLTP and `.spec` input takes the
    record of its one-sided syntax. Next: step 41 (cut), with 44 and 43b
    beside it.
- 2026-10-24: the author confirmed session 43b's outline of Learn's
  lessons 1 to 5 as sent (D60's order; classical, one-sided; each
  lesson's worked and faded proofs, hinge question and misconceptions;
  the new store problems `extra` and `copy-drop`), the planning session
  having checked every worked proof and hinge answer against the rules.
- 2026-10-24: review of session 43b, Learn's lessons 1 to 5 (Opus 5.5
  at high, 10:05 to 12:30, its outline confirmed by the author at
  10:11): each lesson a worked proof from the store played on the stage
  with "predict the next rule" and the reason beside the inference (D22),
  a self-explanation prompt, the faded proof, practice from the store and
  a hinge question whose wrong answers name their misconception; lesson
  2's legal split that leads nowhere played, "Cannot close", taken back;
  the reference's 13 rule schemas from the Handbook's Table 1.4; hover
  schemas and readings with Learn on. Three new store problems
  (`extra`, `copy-drop`, `bare-beside-bang`), the store check at 428
  problems. Its reviewer's findings answered (a false "linear logic
  drops nothing" mended, ⊤ absorbing). Checked here: the worked proofs
  and hinge answers against the rules, the screenshots; the client
  pushed. No departure. 44 and 41a run on.
- 2026-10-24: review of step 44, a guide to linlog for AI models (Opus
  5.5 at high, 10:05 to 12:50, beside 41a and 43b): the Agent Skill
  `skills/linlog/` (`SKILL.md`, the summary in `llms.txt` shape, 93
  lines; `reference.md`, the full reference), served on the rustdoc site
  as `/linlog/llms.txt`, `llms-full.txt` and `reference.md`, and the
  client's `/llms.txt` pointing to it; tests that run every example,
  fail on a name that does not exist, hold every stated default to the
  command's `--help` (the planning session's addition, from a heads-up
  box in the session's pane) and the summary to its budget; trials on
  Haiku 5.5 and Sonnet 5.5 with only the guide and the command, 7 of 7
  tasks each, the failed commands mended in the guide; the rule in
  `conduct.md` and CLAUDE.md that a step keeps the guide true. Checked
  here: the diff, the rule, the MCP answer; both parts pushed.
  - for the author: an MCP server, "not now" with its reasons and a
    sketch in `later.md` ("For the author: an MCP server for linlog");
    whether to add an `AGENTS.md`, left to the author.
- 2026-10-24: the author confirmed session 43c's outline of lessons 6 to
  9 with two changes: lesson 9 (ordinary logic) a regular lesson, not
  optional (departs from D60's "last and optional", at the author's
  word); and lesson 7 shows "unknown" happening, a live example outside
  the store run with a small budget, decided at the default one.
- 2026-10-24: review of session 43c, Learn's lessons 6 to 9 (Opus 5.5
  at high, 11:15 to 12:15, beside 41a): lesson 6 two sides (the 19
  two-sided rules of ILL drawn as schemas in the reference beside their
  one-sided rules, and on hover with Learn on), 7 when there is no
  proof (a wrong step's attempt, linlog's three kinds of answer, and the
  live Unknown at a budget of 20 units proved at 160 after three "Try"
  doublings), 8 proof nets (with a box in a box), 9 ordinary logic, a
  regular lesson. Every lesson problem decided within 16 387 of the
  page's 2^26 units of work, a test holding each under a hundredth of
  it: `tripling`, decided only near the budget, replaced by
  `odd-machine`. The store at 436 problems, 397 provable. Two fixes at
  their cause: a reason beside a rule drawn with a subscript (lesson 3's
  since 43b), a scaled budget rounded to whole units. Its reviewer's two
  findings answered (atoms pair off only where nothing drops them; the
  hinge's sequent filed). Checked here: the lesson problems and the live
  example against the command (each verdict as the store says, unknown
  at 20, 40 and 80, provable at 160), the schemas, the screenshots; the
  client pushed. No departure. The default command's unknown on
  `tripling`, where the inverse method saturates at once, is in
  `later.md` ("Follow-ups: intuitionistic mode").
- 2026-10-24: review of session 41a, cut in the data model, the checker
  and interactive proving (Opus 5.5 at high, 10:00 to 12:30, beside 44,
  43b and 43c): a sequent keeps its cut formulas (`Sequent::cuts`, the
  formula then its dual numbered after the conclusion); `Node::Cut` and
  the checker's rule in the classical, affine, Mix and intuitionistic
  modes, refused in the ordered ones; `Interactive::cut` with the formula
  typed in the mode's syntax and both occurrences recorded on their
  sides; `linlog interact`'s `cut G C P…` (README, the guide), the
  bindings' `cut`; every view and export draws it; the JSON forms at
  wire level 6; the Rocq calculi's optional `cut_r` and `cut_ir`, their
  checker arms and soundness cases, certificates with cuts compiled, the
  assumptions closed. A goal of a forest with cuts is searched on a
  cut-free forest of its own, so the search never sees a cut; both target
  sets equal on every decided row. The panel found nothing in the cut
  rule (the argument on Fable 5.1, a million counterexample terms, the
  Rocq trusted base); the integers' one finding, a quadratic read of a
  JSON sequent with many cut formulas, fixed at its cause. Checked here:
  the trusted rules `cut_r` and `cut_ir`, the checker's tests, and the
  command: cuts that leave unprovable premises are reported so, a cut in
  cyclic mode refused, a classical and an intuitionistic proof with a
  cut written as JSON and Rocq and accepted by `check`; the text checks
  on the rebased tree; pushed. Departures, each in the report: `cuts` a
  key of the sequent's form; `Interactive::cut` takes a `CutFormula`; no
  goal-naming of trees, a re-rooted search instead; and, for the author,
  a 0.1.0 certificate that wrote its calculus as a record literal (Mix or
  affine one-sided proofs and their refutations) no longer compiles, the
  record having gained `cut` (every certificate that names `classical`,
  `intuitionistic` or `affine` compiles unchanged); the 0.2.0 release
  (45c) states the break and sets the version. Found here, in
  `later.md`: `check` ignores a proof file's own mode.
- 2026-10-25: the author asked for linlog in nixpkgs, done idiomatically
  and by current best practice: step 45 gains a fourth session, 45d,
  after the 0.2.0 tags, which prepares the package `linlog` and the
  Rocq library's package as commits in a local clone of nixpkgs, from
  nixpkgs' own documents and recent packages read that day, the tests
  run in its sandbox, the pull request the author's. `conduct.md` gains
  the general rule: what a step writes in another ecosystem's form
  follows that ecosystem's current documentation and practice, read,
  not remembered.
- 2026-10-25: on nixpkgs' rule against packages of "a niche of 5
  people", the author asked for a thorough re-evaluation when 45d comes:
  the session first assesses nixpkgs' criteria that day and the public
  evidence of use, and the author decides whether to submit, wait or
  stay with linlog's own flake before anything is packaged.
- 2026-10-25: the author asked for instructions to install linlog-cli
  on each operating system and the main Linux distributions: 45c gains
  them (research of how comparable tools install and which channels
  each system's users expect first; prebuilt binaries from the release
  workflow if recommended; each instruction tried in a container or by
  a workflow on GitHub's runners; channels that need an account proposed
  to the author, not created).
- 2026-10-25: the author asked for the Rocq library's publication in
  step 45, once it is separated (45a) and holds every 0.2.0 feature: 45c
  checks it complete for 0.2.0 (cut, first-order, the two-sided calculi)
  and gives it a release of its own by the Rocq community's current
  practice (its changelog, citation file, README with install by opam
  and Nix, release workflow, documentation, the opam file linted and
  installed on each Rocq version it admits); 45d, after the tags,
  prepares the submission to the Rocq opam repository before nixpkgs.
  The tag, the pull requests and the library's DOI are the author's.
- 2026-10-25: the author asked for native packages where feasible: 45c
  assesses and, where feasible, has the release workflow build a `.deb`,
  an `.rpm`, a macOS `.pkg` or archive and a Windows `.msi`, each tried
  in a container or on a runner; code signing (Apple's notarisation,
  a Windows certificate) is put to the author.
- 2026-10-28: the author's go, unattended, after the stop of 2026-10-24;
  the planning session now runs on the second account (`claude2`, Max
  5x) from `plan/handoff.md`. Next: session 41b, cut elimination on
  proof terms (Opus 5.5 at high, with the panel).
- 2026-10-28: the author, after the go: "Don't stop before 42's first
  session, just continue as planned", so step 42's first session starts
  on Fable 5.1 on this account without asking; and the planning session
  is named `linlog-orchestrator` from now on (`plan/handoff.md` says so).
- 2026-10-28: review of session 41b, cut elimination on proof terms
  (Opus 5.5 at high, 10:31 to 12:26, unattended): `proofs::cut::step`
  reduces the cut the caller names, or the strategy's, and returns the
  checked proof with a `Step` (the cut, the occurrence cut, the case,
  the rule passed above); `eliminate` runs `Strategy::Topmost` to a
  cut-free proof within `cut::Options` (`steps` 10 000, `nodes`
  100 000, each a flag and a settings key), or stops with the last
  checked proof and its reason; nine cases (axiom, the key cases of
  `⊗ ⅋`, `1 ⊥`, `& ⊕`, weakening, dereliction, contraction, a box
  entering a box, commutative) in the classical, affine, Mix and both
  intuitionistic modes, the exponentials stepped in the dyadic
  calculus; every intermediate proof over the same forest with no new
  cut formula, asserted at every step; `linlog eliminate` with its
  numbered steps, the record at wire level 6, exit 3 at the default
  bound with cuts left (a heads-up box in the session's pane, sent back
  and fixed), README, the guide and the changelog. No new variant of a
  closed enum. The panel (the argument on Fable 5.1): a shared subproof
  renamed twice in the axiom case (found by both the argument and the
  counterexamples) and an affine erasure that grew unbounded inside one
  step (5 GB from 16 KB), both fixed with tests. Checked here: every
  step's elimination is re-checked by the unchanged checker
  (`check::examine` on every proof made); the command on a contraction
  cut step by step, each intermediate proof accepted by `check`, an
  additive cut's commutation and key cases, a Mix and an affine cut,
  `--node-limit` reached (exit 3), the target sets (0 of 145 and 0 of
  64 decided rows differ). Departures, for the author, each in the
  report: `Strategy::Topmost` for the plan's lowest-first, `End::CutFree`
  for `Normal`, the record's steps gaining `formula` and `above`, no
  `Proof::cut` composition, no `--cut NODE` in the command (the page
  picks the cut through the library; the command's single step is
  `--steps=1`). Follow-ups in `later.md` ("Follow-ups: interactive
  proving"). Next: 41c.
- 2026-10-28: review of session 41c, cut elimination on proof nets,
  drawn (Opus 5.5 at high, 12:40 to 15:25, unattended): cut links in
  `ProofStructure` (`with_cuts`) and in `MellStructure`, the criteria
  accepting them classical with and without Mix and intuitionistic,
  sequentialization giving back the proof with its cuts;
  `nets::cut::step` (either end of a cut link, or the strategy's: the
  first of the list) and `eliminate` within `cut::Options` (`nodes`
  counting vertices), the cases axiom, `⊗ ⅋`, weakening (erasure),
  dereliction, contraction (duplication) and a box entering a box, every
  net made checked by the criterion; `svg::net_step` and `mell_net_step`
  drawing each step in both looks, the cut link a bar under its two
  formulas and what the step acts on highlighted; `linlog eliminate
  --net`, one file per step with `--format svg|png|pdf --output FILE`,
  bounded by `--drawings-limit` (256 MiB by default, a heads-up box in
  the session's pane: the default could write gigabytes; sent back and
  fixed). Normal forms against the term elimination: equal on 237 MLL
  nets, isomorphic on 97 with boxes. Termination with boxes rests on
  the strong normalisation of MELL nets as de Carvalho and Tortora de
  Falco recall it (Girard, Danos, Pagani and Tortora de Falco), read in
  the citing paper only. The panel (the argument on Fable 5.1): no
  finding in the argument; a valid proof cutting one occurrence twice
  called "not a proof net" (now through `MellStructure`), a quadratic
  step with boxes past its time limit and every drawing held in memory
  (7.7 GB), each fixed with a test. No new variant of a closed enum;
  the one API break since 0.1.0 is `Placed::parent: Option<VertexId>`,
  `None` at a cut link's end (an additive form would let a walk to the
  root loop silently), in the changelog for 45c. Checked here: the
  command on a contraction cut (5 steps on the net against 6 on the
  term, no commutative case) and on an MLL cut, the JSON record, the
  drawings rendered and read in both looks (the duplicated box and its
  `?c`), the drawings' bound reached, the target sets (0 of 145 and 0
  of 64 decided rows differ). Departures, for the author: the strategy
  the first cut link of the list; `eliminate` takes a callback;
  `Bound::Vertices`; `Placed::parent` an `Option`. Next: 41d.
- 2026-10-28: review of session 41d, cut on the web page (Opus 5.5 at
  high, 15:15 to 16:35, unattended; step 41 is done): in linlog the
  bindings' `cuts`, `cut_step` and `eliminate` on terms and `net_cuts`,
  `net_cut_step` and `net_eliminate` on nets, each step with its case
  and the ids to highlight, a tab's drawings within 16 MiB
  (`tab::DRAWN_BYTES`); `Inference::node` (additive, `Inference` being
  `#[non_exhaustive]`, its equality kept as 0.1.0's); a session started
  on a sequent with cut formulas starting from its conclusion, so the
  page's replay reads it back. On the page: "Cut" in the goal's dock,
  the cut formula typed in the tab's syntax and the goal's formulas
  sent to the premise that proves it; on a finished proof with cuts
  "Next step" (the strategy's, outlined), a cut picked on the drawing,
  "Before" showing the reduced cut marked, "Undo step", "To the end"
  within Settings' new "Elimination steps", the nodes and the drawings'
  bytes, on the derivation and on the net. Its reviewer's three
  findings (undo per branch losing another branch's cut, a target under
  44 pixels, `Inference`'s equality) fixed with tests. Found here by a
  heads-up box in the session's pane: 41c drew an intuitionistic net
  with cut links one-sided (`⅋`, `⊥`, `A⊥`); fixed at the cause with a
  test that failed before. Checked here: the linlog part's diff (the
  public additions, the session's start) before its push; the
  screenshots at both widths and themes (the chooser, a step on the
  tree and on the net with its cut marked); both parts pushed, linlog's
  first. Departures, for the author: the essential drawing of nets with
  cut links is on (the fix above made it so); the net calls also take a
  proof's document, so that a proof cutting one occurrence twice reaches
  the `MellStructure` fallback. Follow-ups in `later.md` ("Follow-ups:
  the web client"). Next: step 42, its first session on Fable 5.1 at
  high (the step's plan, quantifiers in the data model).
- 2026-10-28: the author accepted step 41's departures from the design
  as relayed (41b's, 41c's with `Placed::parent` an `Option`, and 41d's:
  the essential drawing of nets with cut links on, the net calls taking
  a proof's document).
- 2026-10-28: review of session 42a, the plan of step 42 and the
  first-order data model (Fable 5.1 at high, 16:41 to 23:40 with a
  usage-limit pause from 16:42 to 17:53 and signing lapsed at 20:46,
  unattended): `plan/first-order/README.md`, nine sessions (42b the
  proof term and the checker, 42c the focused engine generic over its
  zone with pinned time on a night of the author's, 42d the first-order
  focused engine with unification and the first-order reference prover,
  42e the two-sided engine, interactive proving and the views, 42f cut
  elimination at first order, 42g the Rocq development, 42h the
  families and LinearOne, 42i the web page; all on Opus 5.5 at high,
  the panel wherever a search, a criterion or the checker changes) and
  its decisions (locally nameless binders, an atom interned by its
  canonical text, witnesses and eigenvariables in `Node::Forall` and
  `Node::Exists`, the eigenvariable condition as a set flowing to the
  root, which engines gain quantifiers, cut at first order on terms and
  not on nets, the Rocq development with de Bruijn terms). Built: terms,
  predicates, `∀` and `∃` in the arena and both surfaces' parsers, the
  printers, the JSON forms at wire level 7; every engine, the checker,
  interactive proving, the nets, cut elimination and the Rocq export
  refusing a quantified goal by name; a ground first-order sequent
  decided as a propositional one. Its reviewer's seven breaks and two
  unmarked departures fixed with tests. Closed enums' new variants for
  45c: `Term::{Forall, Exists}`, `Kind::{Forall, Exists}`,
  `CheckError::Quantifiers`, `Space::Symbol`. Checked here: the command
  on quantified sequents (one-sided printing with the negation pushed
  through the binders, a shadowed binder renamed `x_1`, the refusals,
  exit 2), a JSON round trip of a quantified sequent, ground atoms
  pairing only when equal (`p(a)`, `p(b)`, `p(f(a))`), the target sets
  (0 of 145 and 0 of 64 decided rows differ); the ratchet's
  propositional journeys up to 2 % (reading and rendering, within their
  ceilings, none raised; the searches unchanged). Departures, for the
  author: one arity and one role per symbol name (`p` and `p(a)` not in
  one sequent; `api.md` keyed symbols by name, arity and kind);
  `CheckError::Quantifiers` instead of a fault; the term limits deferred
  to 42b; a clashing bound name written `x_1`. For the author too: 42c
  needs a night for pinned CPU time. Small finding here, for 42b: the
  parser's arity refusal points at the second use only. Next: 42b.
- 2026-10-28: the author, at 23:50: stop after 42b, the benchmarks
  waiting for their word; at 23:55 the target sets may run as usual;
  on 2026-10-29 at 01:00: unattended until further notice, and 42c's
  benchmarks may start directly (two cores or so left free, coordinated
  with any other session that loads the machine, resumable).
- 2026-10-29: review of session 42b, the first-order proof term and the
  checker (Opus 5.5 at high, 23:40 to 05:00 with a usage-limit pause
  from 01:08 to 03:52, unattended): `Node::Forall` and `Node::Exists`
  with the proof's instance table (`Instances`, `FrameId`, `Eigen`), the
  checker's frame pass and bottom-up pass with the eigenvariable set
  flowing to the root, its faults (`Instance`, `Eigenvariable`,
  `Reintroduced`), the oracle's first-order rules, the size, the
  derivations and their exports printing instances, the proof's JSON at
  level 7, `Limits::terms` (`--term-limit`); 16 hand-written proofs, 9
  accepted and 7 refused, every fault reached; a cut on a first-order
  formula and on an instance. The panel (the argument on Fable 5.1, its
  three members restarted after the limit killed them): no soundness
  break in about 15 million terms and mutants against a brute-force
  MALL1 decider; a panic on a JSON cut formula with a loose variable, a
  missing witness for `∀x.p(x) ⊢ ∃y.p(y)` (an eigenvariable no `∀` step
  introduces now a fresh constant), and three unbounded passes, each
  fixed with a test. Checked here: every committed proof through the
  command (the affine ones in affine mode, since `check` ignores a
  file's mode): a subproof shared under two `∀` steps with one
  eigenvariable refused as reintroduced, the same with two
  eigenvariables refused, two separate subproofs accepted (conservative
  and sound); the target sets (0 of 145 and 0 of 64 decided rows
  differ). The ratchet within its ceilings, none raised;
  `derivation-chain-64` at +1.98 % of its 2 % margin (+0.34 % from
  bounds-checked indexing in the inlined derivation text, no cheap fix
  found; a heads-up box in the session's pane). Closed enums' new
  variants for 45c: `Node::{Forall, Exists}`, `Rule::{Forall, Exists}`,
  `FoTerm::Eigen`, `Fault::{Instance, Eigenvariable, Reintroduced}`,
  `Refusal::Terms` (42a's `CheckError::Quantifiers`, never released,
  removed). Departures, for the author: the frame pass derives no frame
  (a node names its members' frames); a cut on an instance brings its
  frame's eigenvariables into the set; an eigenvariable no `∀` step
  introduces is a constant outside the signature; eigenvariables named
  `a_1` past a clash. Next: 42c, the focused engine generic over its
  zone, with its pinned-time comparison.
- 2026-10-29: review of session 42c, the focused engine generic over its
  zone (Opus 5.5 at high, 05:20 to 10:30 with a usage-limit pause from
  07:14 to 09:28, unattended): `Run<'a, Z: Zone>` with `Ground` its one
  instance, the seam in `search/focus/zone.rs` (the literal seam's
  handles and cursors, `meets`, `class`, `root`, `child`, `fork`, the
  memo, the loop check and the waiting failures behind
  `Zone::memoizes`), no first-order code, nothing public changed. D17:
  the target sets equal on every decided row (145 and 64), the search
  journeys −0.75 % to +0.34 % (−0.33 % summed), none raised; the pinned
  time (`bench/pinned-time.py`, resumable, the unit
  `linlog-step42c-pinned`): both builds at once on cores 2 and 3,
  swapped halfway, five runs per row, the focused rows summed 0.9968 of
  the base (worst `mix/8` +1.5 %), all rows 0.9972, against a rule of
  3 % summed and 5 % a row set before the run: the lift stands, D17's
  fast path not taken (`bench/targets/pinned-42c.csv`). The panel (the
  argument on Fable 5.1; the counterexamples restarted after the limit):
  no break, among them 99 232 deterministic run pairs equal in proofs
  and counters. Heads-up box: the rows api.md named for the pinned time
  had passed to the Horn engine; the focused and two-sided engines'
  rows were forced instead (a departure). Checked here: the target sets
  and the pinned-time table (medians, spreads, ratios). Departures, for
  the author: the pinned rows chosen anew; the machine not idle (another
  session's nix builds, coordinated with it, ran on other cores; both
  builds shared every minute); `zone.rs` in `search/focus/`; no trail
  in the trait yet (42d's); `mark_literals` charging through the passed
  account; two hooks the spike lacked (`Zone::word_lists`,
  `Zone::listed`). Next: 42d, the first-order focused engine.
- 2026-10-29: the author ran a graceful stop at 11:05 (42d paused at
  11:03 with its work uncommitted in `@`, its goal cleared) and the
  resume at 13:46 (signing and SSH unlocked again by the author).
- 2026-10-29: review of session 42d, the first-order focused engine
  (Opus 5.5 at high, 10:35 to 16:50, paused 11:03 to 13:46,
  unattended): `Framed` beside `Ground` (`search/focus/framed.rs`,
  `first_order.rs`): unification with the occurs check on terms read
  through frames, the eigenvariable condition kept by levels, a trail
  undone where the arena releases nodes, the axioms found by
  unification at the literal seam, a premise asked for another answer
  when the other fails; proofs closed (an unbound metavariable a fresh
  constant), every one through the checker; MLL1 and MALL1 decided, the
  copy bound's three verdicts with exponentials; the two classical rows
  take LL1, every other engine still refusing quantifiers; the bounds
  `witness_depth` (64) and `instances` (65 536) with flags, keys and
  reasons; the refutations `unbalanced_symbol` and `one_sided_symbol`;
  the first-order reference prover (`search/reference_fo.rs`, its
  reviewer finding nothing). The panel (the argument on Fable 5.1): no
  break; three findings of the integers (a stack overflow in 42b's
  `Canonical::term` on a witness 180 000 deep, the time limit overshot
  48-fold on deep terms, the zone's memory uncharged) fixed with tests.
  D17: the target sets equal on every decided row (145 and 64), the
  ratchet within its ceilings (three journeys over at the first gate,
  fixed at their cause), the pinned time of the focused rows 1.0103 of
  the base summed (the highest row `chain/256`, 1.037, one 10 ms tick)
  against a rule of 3 % summed and 5 % a row set before the run
  (`bench/targets/pinned-42d.csv`). Checked here: ten first-order
  sequents through the command (`∃y∀x ⊢ ∀x∃y` proved and its converse
  refused, `∀x(p⊗q) ⊢ ∀p ⊗ ∀q` refused, a `!∀` chain proved, `p(b)` from
  the same chain unknown at the time limit), every returned proof
  accepted by `linlog check`; the target sets and the pinned table.
  Departures, for the author: the memo and loop check off for
  first-order goals (an unprovable MELL1 sequent the counts do not
  refute runs to the clock; a heads-up box in the session's pane), a
  second answer by excluding failed answers and searching again, no
  thread pool for a first-order goal, the `instances` bound global, the
  witness depth measured per binding, one eigenvariable counter, a `!`
  factor forcing no split where an atom is open. No closed enum gained
  a variant. Next: 42e. At the author's word (16:40) the run stops here,
  and an orchestrator on the first account takes over
  (`plan/handoff.md`).
- 2026-10-29: the author asked whether to split README into GitHub's
  wiki; on the planning session's advice (the wiki is outside the
  flake, CI and review, so its examples would go untested; one set of
  pages for every release; not indexed by search engines, GitHub's
  documents pointing to Pages), the author chose a manual instead:
  session 44b (`44-llm-guide.md`, its last section), README a front page
  and the reference an mdBook manual on the Pages site beside the
  rustdoc, every example still run by `cli/tests/readme.rs`; after 42i
  and 43d, before step 45.
- 2026-10-29: the author chose mdBook for 44b's manual, on the planning
  session's comparison (Starlight, Material for MkDocs in maintenance
  mode and its successor Zensical, Docusaurus, Sphinx, rustdoc
  chapters, Zola): the Rust ecosystem's form, no new toolchain, the
  manual beside the code where its examples are tested; its theme in the
  page's violet with the logo.
- 2026-10-30: the planning session moved back to the first account
  (Max 20x) from `plan/handoff.md`, after a reboot (signing unlocked by
  the author at about 07:00, the key-warming loop started again). The author's
  decisions on 42a to 42d's departures, each re-evaluated and explained
  first: accepted are one arity and one role per symbol name (relaxing
  it later breaks no one), an eigenvariable no `∀` step introduces as a
  constant outside the signature (domains are not empty, as Girard and
  Lincoln and Shankar have them; 42g's calculus admits it), and every
  internal departure (the `_1` names, frames named by the nodes, a cut
  on an instance bringing its frame's eigenvariables, 42c's file, charge,
  hooks and shared-load measurement, the `instances` bound global, the
  witness depth per binding, one eigenvariable counter, no forced split
  at a `!` factor with an open atom, no public `Meta`); 42a's
  `CheckError::Quantifiers` and deferred term limits and 42c's missing
  trail were already undone by 42b and 42d. Not accepted, to be built
  before 0.2.0: the memo and the loop check for first-order goals and a
  premise's next answer by resuming its search (session 42i), and
  parallel first-order search (42j); the web page becomes 42k
  (`plan/first-order/README.md`). Found at the re-evaluation: the
  pinned time's clock counts 10 ms ticks, so its rows of 110 to 280 ms
  moved 3.7 to 9 % by one tick, beyond the rule of 5 % a row (42d's
  "worst row" was one tick; the sums stand, carried by `mix/9` and
  `chain/512`); from 42e on each pinned row runs about a second or more.
- 2026-10-30: the author, on 42i and 42j: benchmarks before 0.2.0 to
  show whether each mechanism improves things, and if the gain is
  marginal and the code disproportionately more complicated, advice on
  reverting to 42d's simpler form. So each mechanism (the memo with the
  loop check, the resumed answers, the pool) is committed apart and
  measured against 42d's form on the families, generated sequents and
  sequents chosen for and against it (verdicts within the time limit,
  counters, pinned time, peak memory) beside its cost in code; the
  report recommends keep or revert per mechanism, the author decides,
  a revert is one backout (`plan/first-order/README.md`, "The
  keep-or-revert measurement").
- 2026-10-30: the author asked for benchmark problems of linlog's own
  beyond the libraries, challenging in exactly the way that shows each
  engine's advantages and disadvantages, in sets that grow in size so
  that the growth of the time to solve shows, and graphs of it in the
  comparison with other tools. What existed: seventeen generated
  families, all propositional, in the baselines as one row each (fewest
  and most solved, fastest and slowest time), and step 29's cactus and
  scatter plots over the libraries, drawn but shown nowhere. The
  author chose, on the planning session's recommendation, a session
  before 0.2.0 and the other provers on the new families on a second
  night: step 45 gains 45b (families of linlog's own that grow, one per
  claim, and the graphs), the later sessions' letters moving by one
  (the baseline 45c, the release prepared 45d, the package archives
  45e).
- 2026-10-30: the author, on the benchmark figures: "this time,
  include the benchmark results including the figures (both from the
  old problems and the new ones)" in the manual's benchmark and
  comparison chapter, best when the mdBook manual is written. So 44b
  puts the third baseline's results, step 29's comparison with its
  cactus and scatter plots and graphs of time against size for the
  existing families into that chapter, every figure drawn by
  `bench/plots.py` from the CSV rows; 45d adds 45b's growing families
  and the fourth baseline's beside them.
- 2026-10-30: the author's go, unattended until further notice. Next:
  session 42e, the two-sided first-order engine, interactive proving
  with the quantifiers and the two-sided views (Opus 5.5 at high, with
  the panel); timed runs still wait for the author's word.
- 2026-10-30: the author, standing: when another session or unit uses
  the machine in a way that would disturb a benchmark (the baseline's
  night, a pinned-time run, a session's own timing as it iterates),
  the planning session coordinates with it (cores moved, heavy work
  held, or the run paused and resumed); `plan/handoff.md` and every
  brief say so.
- 2026-10-30: review of session 42e, the two-sided first-order engine,
  interactive proving with the quantifiers and the views (Opus 5.5 at
  high, 07:26 to 10:00, unattended): `TwoSided` admits `LL1` and both
  intuitionistic rows (affine included) take it, `Framed` under the
  reading and nothing else in the engine changed; `Interactive`'s `∀R`,
  `∃L` (fresh eigenvariables), `∃R`, `∀L` (a witness given as text or
  `TermNode`s, held to the goal's scope, or left open as `$1`, `$2`, …,
  bound by a later axiom's unification or by `close`), `undo` truncating
  to its step's mark, the session's JSON with `instances` at level 7,
  `interact`'s `apply G P RULE [TERM]`; the classical two-sided view's
  four rules; the exports printing instances and `$1`; a two-sided
  first-order reference (no disagreement in 6 000 decisions). Two
  heads-up boxes in the session's pane, sent back and acted on: `?1`
  for an open witness read as the formula `?(1)` (now `$1`, no reader
  takes a `$`); the panel had reviewed before a large round of fixes (a
  fresh-context reviewer then read the two fix commits and reran the
  counterexamples' generators at the same seeds: no break, one lesser
  finding fixed); a third, the target sets taken before the last fix
  changed the engine's loop (taken again at the last code commit). The
  panel (the argument on Fable 5.1): `close` faults on a ground and an
  empty goal, `undo` of `close` keeping its constants, `--instances 1`
  ignoring the stops (since 42d), a grafted session not read back, a
  forged level and a forged binding step accepted by `load`, shared-term
  blowups, exponential unification of shared terms, a quadratic read;
  each fixed with a test. Checked here: the checker's diff (the
  `FoTerm::Meta` arms only; no proof's table can hold a metavariable,
  neither from JSON nor through `Instances`' builder); nineteen
  intuitionistic first-order sequents through the command, every
  verdict right (the drinker-like and its converse, `∃∀ ⊢ ∀∃` and its
  converse, a `!∀` chain, affine against linear weakening, `&` with two
  witnesses), every proof accepted by `check -i`; an interactive
  session filling an open witness with a younger eigenvariable refused
  by the axiom and by `close`; both target sets at the last code commit
  against `42d.csv` and `net-42d.csv` (0 of 145 and 0 of 64 decided
  rows differ); the chain rebased on `main` with only plan commits
  between, the text checks; pushed. The pinned rows now each run a
  second or more (`growing` dropped: 0.14 s at every size; `mix/8`
  dropped); the pinned run itself waits for the author's yes, its
  command in the report (base `wqqxusyk`, lift `trrlqvvm`, now rebased:
  the same trees). A panel member wrote a scratch file into the main
  checkout (`cyc20000.json`, removed here); briefs now name the scratch
  directory as the only place for files. 0.2.0's list gains
  `FoTerm::Meta` (exhaustive); variants of non-exhaustive enums:
  `StepError::{NoWitness, Witness, Eigenvariable}`, `Needs::Witness`,
  `ClassicalRule::{ForallLeft, ForallRight, ExistsLeft, ExistsRight}`.
  Departures, for the author: `close` writes a first-order goal as a
  sequent of its own (`∃` over open witnesses, `∀` over later
  eigenvariables, a `⅋` spine) instead of a session zone; the library
  reads a witness's text; `undo`'s marks are not in the JSON; a given
  witness held to its goal's scope (stricter than the calculus); a cut
  refused in a first-order session (plan decision 7 had it); the goal
  lines' separator fixed (README's `goal 2:, 1:`); `close` on one
  thread. Follow-ups in `later.md` ("Follow-ups: interactive
  proving"). Next: 42f, cut elimination at first order.
- 2026-10-30: review of session 42f, cut elimination on proof terms at
  first order (Opus 5.5 at high, 10:08 to 11:35, unattended):
  `proofs::cut::step` and `eliminate` take proofs with instances in
  every mode with the cut, every 41b case reading members through the
  proof's table (`proofs/cut/framed.rs`), the key case of `∀` against
  `∃` (`Case::ForallExists`) substituting the witness for the
  eigenvariable throughout the `∀` premise, into a copy where another
  part of the proof still reads it, a remade `∀` step renamed apart with
  a fresh eigenvariable; `linlog eliminate` printing instances,
  `Proof::formula` writing them; the nets' elimination still refusing
  first-order input. A heads-up box in the session's pane found the
  plan wrong: copying a shared subproof grows the proof, so "no step
  adds a node" fails at first order; each copy is now charged against
  the nodes and memory bounds before it is built (a test reaches the
  bound by copies alone; the plan corrected). Its reviewer (Opus 5.5
  at high): no finding in about 18 000 proofs and 566 000 steps, 6 787
  propositional proofs giving byte-identical eliminations against the
  base binary. Checked here: the checker untouched; every intermediate
  proof of the nine committed first-order files' eliminations (classical
  and intuitionistic, shared subproofs, deep `∀` chains) accepted by
  `linlog check` and each ending cut-free; `--node-limit 20` stopping
  with exit 3; 42b's invalid `cut_frame.json` refused by `eliminate` and
  `check` alike (exit 1); both target sets against `42e-last.csv` and
  `net-42e-last.csv` (0 of 145 and 0 of 64 decided rows differ); the
  text checks on the rebased head; pushed. No closed enum gained a
  variant (`Case` is non-exhaustive). Departures, for the author: the
  copies' bound (the plan's sentence was wrong); renaming apart once
  after each step; `Proof::formula` writing instances; the record's
  `formula` a member of the proof the step was taken on. Next: 42g, the
  Rocq development.
- 2026-10-30: review of session 42g, the Rocq library's first-order
  development (Opus 5.5 at high, 11:50 to 15:30, unattended; its nix
  builds waited about half an hour behind another project's dev servers
  that held the machine lock, found by a heads-up box in its pane and
  released at our request): `rocq/theories` gains the trusted
  `Terms.v`, `FirstOrderFormulas.v`, `FirstOrderCalculus.v` and
  `FirstOrderIntuitionistic.v` (definitions only: de Bruijn bound
  variables, eigenvariables as constants named by naturals, `∀R` and
  `∃L` with the eigenvariable absent from the whole conclusion, `∃R` and
  `∀L` with any closed term, Mix, weakening and cut through the
  propositional rule records), the proof terms, the checkers in two
  passes and `soundness` (any rules), `soundness_classical`,
  `soundness_mix`, `soundness_affine` and `soundness_ill`, every
  assumption closed under the global context; the exporter's `--kernel
  linlog` the default for a quantified sequent in every mode, cuts too;
  certificates of the fifteen committed first-order proofs pinned and
  compiled, the command's (with a constant no `∀` introduces, affine,
  a closed session's open witnesses), and five planted faults refused
  by `check = false` lemmas. Its statement reviewer: no finding; one
  note (substitution shifts no loose index, so open sequents derive
  oddly), answered: a witness is closed and only closed formulas are
  opened, so the closed sequents derivable are the textbook's. Checked
  here: the four trusted files read whole against the textbook rules;
  the theorems' statements; three certificates of sequents no test
  uses (intuitionistic with nested `∀` and a function symbol, classical
  with `⊕`-free `⅋` and `⊗`, affine with an unused hypothesis) exported
  with `--standalone` and compiled against the library built from the
  session's tree, and one with its `∃R` witness changed refused by Rocq
  (`true` against `false`); `⊢ ∃x.∀y.(p(x)⊥ ⅋ p(y))` unprovable, as it
  needs contraction; both target sets against `42f.csv` and
  `net-42f.csv` (0 of 145 and 0 of 64 decided rows differ); the chain
  rebased on `main` with only a plan commit between, the text checks;
  pushed. No closed enum gained a variant; no Rocq statement a 0.1.0
  certificate uses changed; the library's version stays 0.1.0 for
  step 45 to raise. Departures, for the author: the Rocq checker works
  on explicit formulas, the exporter substituting the frames; a second
  introduction refused only above its own step (more permissive than
  linlog's checker, still sound); a `⊤`'s absorbed context not in the
  term, held fresh by an invariant of the proof; witnesses closed terms;
  a signature a type of symbols with arities implicit; certificates
  naming the optional rules by module. Next: 42h, the first-order
  families and LinearOne.
- 2026-10-30: found by a side agent's note and confirmed here on the
  command: 42e's `undo` marks are not in a session's JSON, so after a
  save and a load (what the web page does on every click) an undo does
  not truncate: the next fresh eigenvariable drifts (`a`, then `b`, `c`,
  `d` across three apply/save/load/undo cycles) and the table grows
  toward the term limit. Proofs stay checked. 42k's linlog part fixes it
  first (`plan/first-order/README.md`, 42k), before the page relies on
  it.
- 2026-10-30: review of session 42h, the first-order families and
  LinearOne (Opus 5.5 at high, 14:27 to 17:00, unattended): `lambek-fo`
  (five constructed shapes of Moot and Piazza's translation, sizes 16 to
  512, checked against the planar search on the originals; the 2001
  paper's text not reachable, its abstract and Moot's restatements
  cited), `chain-fo` (provable within `n` copies, and the goal `p(b)`,
  unprovable by a model of the classical reading, unknown at the copy
  bound: a heads-up box found the plan's `p(sⁿ⁺¹(0))` provable),
  `witness-fo` (MALL1 shapes and MILL1 shapes beside them); the search's
  counters `unifications` and `bindings` (`Ground` untouched behind the
  first-order guard) in `--stats`, the JSON and two new harness columns;
  LinearOne's verdicts on the 28 MILL1 problems: both decide 25 and agree
  on all, LinearOne alone `lambek-fo/512` #0 and #2 (linlog's recursion
  limit) and `witness-fo/12#3` (linlog's time limit; LinearOne 47 ms),
  linlog alone none; the driver's λ-term print that broke SWI-Prolog at
  256 formulas removed. Outside its scope and fixed at its cause, with a
  fresh reviewer's four findings fixed too: the derivation's size
  estimate miscounted first-order names and brackets. Checked here: the
  diff (the counters behind `Z::FIRST_ORDER`; the batch journey keeping
  its propositional input, so its ceiling measures what it did); the
  new families' small sizes through the harness, every verdict as
  constructed, `summary --strict` exit 0 (`witness-fo` #3 at 38.5 ms for
  8, the steep row for 42i); both target sets against `42g.csv` and
  `net-42g.csv` (0 of 145 and 0 of 64 decided rows differ); the text
  checks on the rebased head; pushed. `derivation-chain-64` at +1.99 % of
  2 % (a follow-up in `later.md`). The timed comparison with LinearOne
  waits for the author's yes (its command in the report and
  `bench/TOOLS.md`). No closed enum gained a variant. Departures, for the
  author: `chain-fo`'s goal `p(b)`; `witness-fo`'s MILL1 shapes;
  `lambek-fo` constructed rather than `lambek.txt`'s rows;
  `Instance::witness_depth` (the bound stopped `chain-fo` at 128
  without it). Next: 42i, the memo, the loop check and resumed answers
  at first order, each measured against 42d's form for the author's keep
  or revert.
- 2026-10-30: review of session 42i, the first-order search reusing its
  work (Opus 5.5 at high, 17:05 to 19:40, unattended; terminated by a
  SIGTERM of unknown cause at about 18:30 with the planning session, both
  resumed in their conversations): the memo and the loop check for
  first-order goals (failures only, never proofs; complete failures by a
  canonical variant key, the loop check by the instance's own key, a
  repeated member written once with its count) and a premise's next
  answer by replaying its logged search to the last open choice point,
  each in commits of its own, each reverted by one `jj revert` that
  applies to the top without conflict (memo: nine commits; resumption:
  three). The author's keep-or-revert tables, in the report: the memo
  changes nothing on 42h's three families, gains 2 generated verdicts and
  real first-order ones (a looping `!` clause refuted in 29 stable
  sequents where 42d's form stops at the copy bound; graph reachability
  past a cycle of 8 in 0.95 s where 42d's form times out), 8 of its 10
  gained verdicts lifted rows (propositional under a vacuous `∀`, which
  dropping such a quantifier before the search would also capture, in
  100 to 200 lines), none lost, about 560 lines: KEEP; the resumption
  gains no verdict anywhere, cuts unifications by a third where many
  answers are asked (`chain-fo/512` 1.66 to 1.21 s unpinned), about 610
  lines and an invariant at every choice point where a dropped cut is a
  wrong "unprovable": REVERT. Heads-up boxes in the session's pane: the
  replay is not a suspended search (a true one an estimated 2 000 to
  3 000 lines); the memo's gains mostly lifted rows (the tables now show
  the groups apart). The panel (the argument on Fable 5.1): a wrong
  "unprovable" under Mix opened by the memo (a probed part kept its
  bindings; 15 of 2 200 generated Mix sequents wrong on the frozen tree),
  fixed and pinned, the fixed build equal to the base on all 4 400 pairs;
  the keys uncharged and their writing uncounted, fixed and pinned; the
  counterexamples no break in about 187 000 reference runs; and the
  session's own find, the memo costing a lifted row 5.8-fold, fixed.
  Checked here: the panel's Mix case and a variant proved with the memo
  on and off, every proof checked; a looping `!` clause and an
  unreachable goal on a 2-cycle refuted with the memo where 42d's form
  times out, both unprovable by hand; reachability past a 3-cycle proved
  and checked; no disagreement where both decide; both target sets
  against `42h.csv` and `net-42h.csv` (0 of 145 and 0 of 64 decided rows
  differ); pushed with both mechanisms in, the revert the author's to
  decide. The timed runs (D17's and both mechanisms') wait for the
  author's yes, their commands in the report. No closed enum gained a
  variant. Departures, for the author: resumption by replay; the
  exclusion kept as a prune beside it and the re-search as a diverged
  replay's fallback; the loop check by the instance's own key; no
  waiting failures at first order; the resumption's switch a build.
- 2026-10-30: the author's decisions on 42i's tables: the first-order
  memo is kept; both ways to a premise's next answer are kept, the
  re-search the default and the resumption an option (42j builds the
  option first); the timed runs waiting since 42e run now; cut in a
  first-order interactive session comes in 42k's linlog part, before
  the page. The planning session runs the timed runs itself (the
  sessions are closed): the propositional engine's pinned time once,
  from 42e's base (`wqqxusyk`) to the top, which covers 42e to 42i;
  42i's two mechanisms' runs; 42h's LinearOne timing.
- 2026-10-30: the author, on their second answer: "if it doesn't make
  practical sense, please feel free to overrule". The planning session
  reverts the resumption rather than keeping it as an option off by
  default: the option would keep its 610 lines and its invariant at
  every choice point (a dropped cut is a wrong "unprovable") while the
  default runs and the tests seldom exercise it, for no verdict gained;
  its commits stay in the history, restored by reverting the revert.
- 2026-10-30: the timed runs, run by the planning session (20:41 to
  21:05, cores 2 and 3, the learning website's heavy work paused, the
  machine otherwise quiet). D17 from 42e's base (`wqqxusyk`) to the
  top, which covers 42e to 42i: the focused rows summed 0.9969 of the
  base, the highest row `chain/384` two-sided at 1.0104, against the
  rule of 3 % summed and 5 % a row (`bench/targets/pinned-42e-42i.csv`).
  42i's mechanisms (`bench/targets/pinned-42i-*.csv`, the rule a change
  past 5 % with every run on one side): the memo costs `chain-fo/512`
  #0 and #1 10 to 13 % and makes `lifted-additive/14` 30 times faster,
  the other rows within noise; the resumption makes `chain-fo/512` #0
  and #1 26 to 29 % faster, alone and with the memo, the other rows
  within noise. LinearOne's wall times: linlog faster on 24 of the 25
  problems both decide (4.0 ms against 51 ms in the median, LinearOne's
  floor SWI-Prolog's start), LinearOne ahead on `witness-fo/10#3` (46 ms
  against 2.5 s) and alone on three. 42i's pinned scripts' summaries
  crashed on an empty group and were patched in a scratch copy (the
  runs untouched). The author's decisions after them: the resumption
  kept on by default (the earlier revert withdrawn before it was made),
  the memo kept and its cost on `chain-fo` found and removed by 42j
  first.
- 2026-10-30, 21:40: the author, standing: timed runs need no yes, only
  coordination with the other sessions (`plan/handoff.md`); the baseline's
  night is still theirs to give.
- 2026-10-30, 22:07: the author: "Please consider yourself unattended
  from now. If any decisions come up, please decide them in the way that
  rational thinking makes you believe is best." The planning session
  decides what would have gone to the author (keep or revert, a
  departure, a lesson outline), records each decision with its reason in
  this log, and starts each next step after its review; the tags, the
  publications, the night baseline and every outward act stay the
  author's.
- 2026-10-31: review of session 42j, the memo's cost and parallel
  first-order search (Opus 5.5 at high, 2026-10-30 21:00 to 01:00,
  unattended). The memo's cost on `chain-fo`: its keys wrote every term
  reached through a binding in full (a witness of `k` bindings made each
  key `k` words; callgrind +684 M of 7.0 G instructions), now a ground
  term one id of a table hash-consed for the search; pinned on decided
  sizes (`chain-fo/384`, `/408`; the `/512` rows end at the recursion
  limit, a heads-up box found, so 42i's timings measured giving up): the
  fix 8 to 11 % faster on `chain-fo`, the memo's remaining cost 2.4 to
  3.1 % (noise by the rule), every one of the memo's 13 gained verdicts
  kept, no search changed; and 42i's effects confirmed where the search
  answers (memo alone +8 to 11 %, resumption alone −25 to −30 %). The
  parallel search: first-order goals on the pool, dividing a choice only
  outside a rule that may ask for another answer, the memo shared
  through a pool-wide ground-term table; verdicts at 1, 2 and 4 threads
  equal on 2 738 rows, `--jobs 1` and `--deterministic` the old search.
  Its table (cores 4 to 7, one speed): `witness-fo/10#3` 3.36 to 1.68 s
  at equal CPU, one more `witness-fo` and one more lifted verdict within
  2 s, `chain-fo` 7 % slower where nothing divides, about 330 lines.
  The panel: no wrong verdict; a dropped worker's arena left charged
  and the forks' tables uncharged (654 to 926 MB), both fixed; the
  session's own find, four threads contending on the shared table's
  lock, fixed with an atomic; each later fix with a fresh-context
  differential. D17: the focused rows summed 1.0104 of the base (highest
  `mix/9` 1.0206), both target sets equal (0 of 145, 0 of 64). Checked
  here: both target sets; six first-order sequents at 1 and 4 threads
  (a `witness-fo`-like refutation and proof, a `⅋`/`⊗` proof, the Mix
  case of 42i's panel, reachability past a cycle and its unreachable
  twin), equal verdicts, every proof checked; the last commit's diff
  confined to the first-order zone after the pinned D17. Decided by the
  planning session (the author's mandate of 2026-10-30 22:07): the
  pool is kept, since it halves wide first-order refutations at equal
  CPU and changes no verdict for modest code; its 7 % on `chain-fo` is a
  follow-up. Departures, decided accepted on the same mandate: the
  division's criterion (no rule that may ask for another answer, rather
  than shared metavariables), `&` premises sequential at first order,
  the memo shared through the pool-wide table, a cut last level searched
  again alone, ground terms named by ids of a search-wide table. Next:
  42k, first order on the web page (linlog's part first: the undo fix,
  cut at first order, the bindings).
- 2026-10-31: session 42k's linlog part reviewed and pushed (02:30;
  Opus 5.5 at high, unattended): a first-order session's undo marks in
  its JSON (undo after a reload truncates as a live one: checked here,
  the letter stays `a` and the file 418 bytes across three
  save/load/undo cycles, where it drifted `b`, `c`, `d` and grew);
  cut in a first-order session, with a cut formula naming the goal's
  eigenvariables held closed as `∀a. p(a)` and the proof's cut on its
  instance (a heads-up box found the gap; the planning session decided
  to support it, 42b's cut on an instance carrying the condition;
  checked here: `∀x.p(x), ∀x.(p(x) ⊸ q(x)) ⊢ ∀x.q(x)` with `p(a)` cut
  under `∀R`, both premises closed, the proof valid; a symbol the
  sequent lacks refused in words); the bindings' first-order calls with
  28 tests under Node; the view's `opened` and `forest` for the page's
  replay, which compares each quantifier step's term (a second heads-up
  box). Its reviewer's four findings (three panics and a forged mark)
  fixed with tests. The checker and the search untouched; both target
  sets equal to 42j's (0 of 145, 0 of 64). Departure, accepted by the
  planning session: a first-order cut formula takes no new symbol, since
  a symbol added mid-session would change the signature under it. The
  client's part follows on `olvxtklw`.
- 2026-10-31: review of session 42k's client part, first-order logic
  on the page (Opus 5.5 at high, to 03:20, unattended; step 42 is done):
  the client's lock on linlog `f0449491`; input with quantifiers and
  terms and their reference; `∃R` and `∀L` opening a witness chooser (a
  term, or "Leave open" for `$1`), `∀R` and `∃L` at once; the
  eigenvariable condition, a bad witness and a cut's unknown symbol
  refused in words; first-order derivations drawn; cut on `p(a)` under
  `∀R`; Settings' "First-order search" (witness depth, instances,
  terms); the replay comparing each quantifier step's term. Its
  reviewer's findings: redo with stale eigenvariable letters and a
  replay shifting positions (both held, fixed: steps name an
  eigenvariable by its maker step's path), the witness chooser left
  open (fixed); and the module's streaming compile aborted once in
  twenty loads by a cache write failure (the worker loads it once more).
  Checks: Vitest 534, the flake's e2e 120, its `nix flake check` exit 0.
  Checked here: the diff, the lock's pin, the screenshots (the chooser,
  the refusal on a phone, the proof of `∃y∀x ⊢ ∀x∃y`). Both parts
  pushed, linlog's first. Follow-ups in `later.md`. Next: 43d, Learn's
  lessons on cut and the quantifiers; its outline is the planning
  session's to decide on the author's mandate of 2026-10-30.
- 2026-10-31: 43d's outline, decided by the planning session on the
  author's mandate of 2026-10-30: Learn's order 1 to 8 unchanged, 9 Cut
  and its elimination, 10 The quantifiers, 11 Ordinary logic (was 9,
  still last as D60 says; departs from D60's numbering). Lesson 9 a
  lemma under `!` used twice (`!(A ⊸ B), !(B ⊸ C), !A ⊢ C ⊗ C`, 16
  inferences with the cut and 20 without; a heads-up box in the
  session's pane found that without `!` a cut rarely shortens a linear
  proof), its elimination stepped on the derivation and on the net (the
  lemma's proof copied once per use); lesson 10 `∃y. ∀x. r(x, y) ⊢
  ∀x. ∃y. r(x, y)` worked, its converse the erroneous example the
  eigenvariable condition refuses. Added: the cut lesson's practice
  asks for the cut and shows both inference counts; every hinge option's
  verdict checked in the mode the page shows.
- 2026-10-31: review of session 43d, Learn's lessons on cut and the
  quantifiers (Opus 5.5 at high, 02:55 to 04:40, unattended; step 43
  is done): lesson 9, cut and its elimination (`!(A ⊸ B), !(B ⊸ C), !A
  ⊢ C ⊗ C`, 16 inferences with the cut on `!C`, 20 cut-free; "Eliminate
  the cut" stepped on the derivation and on the net, each case's reason
  under its step; the practice asking for the cut and counting both
  proofs); lesson 10, the quantifiers (`∃y. ∀x. r(x, y) ⊢ ∀x. ∃y. r(x,
  y)` worked, the converse's refused axiom as the erroneous example with
  a prediction before it); ordinary logic renumbered 11; eight rule
  schemas from the Handbook's tables 1.4 and 1.5 on Learn's hover; the
  store at 452 problems (16 new, a category Quantifiers in Practice),
  every one decided by the command, the provable ones with a session
  `proof` accepts. Its reviewer: the faded cut proof never asked for the
  cut (fixed). The store's checks compare a session with cuts by its
  conclusion, the cut formulas left out (a planted wrong session still
  fails): judged here not a loosening, since a cut adds formulas to the
  session's sequent. Checked here: the diff's size, two screenshots (the
  refused axiom with its reason; the elimination's contraction step on
  the derivation), the client's flake check (Vitest 557, Playwright
  124) by its message. Pushed, linlog's report first. Departure, decided
  on the author's mandate: D60's numbering (two lessons inserted).
  Next: 44b, the manual.
- 2026-10-31: review of session 44b, the manual (Opus 5.5 at high, 04:05
  to 05:10, unattended): README a front page of 148 lines; the
  reference an mdBook manual under `docs/` (Using linlog, Results, The
  project), README's sections moved whole, built into the Pages site at
  `/linlog/manual/` by the flake's `doc` package (no Pages setting
  needed), its theme in the page's violet with the wordmark; README's
  test running every chapter SUMMARY.md lists (165 commands) and
  failing on an unlisted page or a name that does not exist; the
  benchmark chapter with the third baseline, step 29's comparison with
  its cactus and scatter plots, and first order against LinearOne, every
  figure drawn at build time by `bench/plots.py` from the rows in both
  themes; links checked offline by lychee (721, none broken); the
  client's About linking the manual. Its reviewer's three caption and
  link findings fixed. Judged here not a loosening: a settings key in
  README or the manual passes when the settings file holds it (a real
  key no help names, `ordinary.logic`, was refused before; a made-up
  one still fails). Checked here: the front page's length, the chapters,
  the doc package built and its families figure rendered and read.
  Departures, accepted on the author's mandate: the families figure
  coloured by each family's chosen engine with a second figure for the
  focused against the net engine (the baseline holds one engine per
  family); the logo by URL. Both parts pushed. Next: step 45, its prompt
  finished first; 45b (the growing families) runs before 45a, whose
  repository needs a `gh` call the author is present for.
- 2026-11-02: the machine rebooted over the weekend; resumed at 10:20
  (the author unlocked signing; 45b resumed in its conversation, its
  goal set again). At the author's word, resource use coordinated with
  the learning website's session: every full `nix flake check` or large
  `nix build` under the lock with `--max-jobs 2 --cores 6`, and no e2e
  group or full test run of theirs while a full check holds the lock
  (`plan/handoff.md`).
- 2026-11-02: review of session 45b, families that grow (Opus 5.5 at
  high, 2026-10-31 04:45 to 07:24 and 2026-11-02 10:22 to 11:05, paused
  by the author's stop and a reboot, unattended): twelve families with a
  growing set and a claim (`Family::growth`, `Family::claim`, additions
  to a non-exhaustive struct): `wide-m1`, `counter`, `mix`, `chain`, and
  new `contraction` (Franzén's formulas, ILTP SYJ203 and SYJ209 in ILL),
  `pigeonhole` (SYJ202, intuitionistic affine), `euler` (Euler tours on
  the square of a cycle), `duplicate` (the other provers' contraction
  caps), `reach-fo` (first-order reachability through a cycle),
  `chain-fo`, `witness-fo`, `lambek-fo`; `run --growing` (a series ends
  at a refusal or its limit, its larger sizes `skipped` rows no table
  counts), `--memo-limit` as an axis, `bench/growing.sh` the nights'
  passes, `comparison.sh --growing`, `plots.py growth` (a line per
  engine, configuration or prover, the fitted growth beside); the
  manual's chapter `results/growing-2026-10-31.md` with the first runs
  (60 s, cores 2 and 3). The nights: the engines about 27 minutes on
  two streams, the provers about 50 minutes. Its reviewer: no wrong
  verdict; five claims and least sizes corrected. Found: the inverse
  method beats the default on `wide-m1`, the classical `chain` and
  `pigeonhole`, where no dispatch row gives it a turn (`later.md`, after
  0.2.0). Checked here: both target sets against `42k.csv` and
  `net-42k.csv` (0 of 145 and 0 of 64 decided rows differ); the manual
  built from the session's tree and its engines' growth figure read
  (each family's lines, the comparison lines dashed, skipped sizes as
  crosses). Departures, accepted on the author's mandate: exponential
  families stepping by one; `euler` on the square of a cycle; the skip
  after a refusal or the limit; no family showing deepening as a
  weakness; the net engine's claim beside a faster inverse method; no
  comparison line for the resumption (no switch); `reach-fo` new;
  `duplicate` at llprover's documented threshold of five; the other
  provers on the first two sizes only. Next, all the author's: 45a's
  repository (a `gh` call), 45c's two nights, then 45d and the tags.
- 2026-11-02: review of session 45a, the Rocq library in its own
  repository (Opus 5.5 at high, 10:46 to 11:20): the planning session
  created `linlog-prover/rocq-linlog` at the author's word (public, the
  client's rulesets, topics, Actions with SHA pinning and read-only
  workflow permissions; its `CACHIX_AUTH_TOKEN` the author's to add),
  `plan/push-main.sh --rocq` its push; the session made its one initial
  commit (`ce2ea757`, pushed: the library, tests and bridges byte for
  byte, the opam file on the new repository, a dendritic flake with its
  checks, CI, `.claude/` with `rocq.md`, CLAUDE.md, the licence and a
  changelog; its flake check passed, 23 and 4 assumptions closed);
  linlog takes it as the pinned input `rocq-linlog`, its `rocq-linlog`
  check compiling the exporter's certificates against it (no test lost,
  the report's table says where each went), and a new check
  `rocq-linlog-library` re-exporting the library's own check (a
  heads-up box found that linlog's checks no longer confirmed the
  library's theorems closed). Its reviewer: `update-deps` still named
  `yalla` in linlog's flake (fixed). Checked here: the new repository's
  files, licence and signature before its push, no secret in it; in
  linlog `rocq/` gone, the lock's pin at `ce2ea757`, both Rocq checks
  built from the session's tree. Departure, accepted: the note on
  `rocq-linlog-library` in linlog's `flake.md` and `core-export.md`
  rather than in the library's `rocq.md`, which 45d adds with its
  first change there. Next: 45d's first part, the release mechanics,
  whose second part takes 45c's nights' results.
- 2026-11-02: review of session 45d's first part, the release prepared
  (Opus 5.5 at high, 11:25 to 13:50): the break since 0.1.0 found by
  cargo-semver-checks and cargo-public-api (the devshell's `breaks
  0.1.0`) and the command's help against 0.1.0's binary, in the
  changelog's undated `## [0.2.0]` with what to do instead (the closed
  enums' new variants, `Rule::ALL` and `Named::ALL`'s lengths, moved
  discriminants, three command defaults); `core.md`'s type lists checked
  by a script over the rustdoc JSON; `Error::Quantifiers` retired;
  0.2.0 in the manifests and `CITATION.cff`, `cargo publish --dry-run`
  passing; the installation chapter for Debian and Ubuntu, Fedora, Arch,
  NixOS and Nix, macOS and Windows, each instruction tried (Linux in the
  distributions' root filesystems under bubblewrap here, everything on
  GitHub's runners by `install.yml`, 27 jobs green after the push);
  the release workflow's packages (the static musl binary with mimalloc
  in `.tar.gz`, `.deb`, `.rpm` and an Arch package; macOS and Windows
  archives; notices, `SHA256SUMS` and a provenance attestation; nothing
  signed); the Rocq library's 0.2.0 prepared in its repository (pushed:
  checked with Rocq 9.0 to 9.3, opam lint, an install per Rocq version,
  its documentation, release workflow, changelog, citation file), 49
  certificates each closed. Heads-up boxes: the musl build's speed (timed:
  1.29 to 3.68 times a glibc build, mimalloc removing the collapse under
  threads but not the 1.26 to 1.45 times that musl's libc costs; decided
  here: the static binary for the Linux files, the chapter recommending
  `cargo install` or Nix for long searches, a glibc prebuilt binary a
  follow-up). Its reviewer's seven findings fixed. Checked here: the new
  workflows' permissions (read), secrets (none) and pins before the
  push; the Rocq library's commits before each push; the runs on GitHub
  through the public API (Install and Docs green, CI running). Decided on
  the author's mandate, the departures: no `.msi` (WiX v7 needs a EULA
  accepted, the author's); nfpm instead of cargo-deb and
  cargo-generate-rpm; the plan's break accounting corrected
  (`Placed::parent` and the record-literal certificates are no breaks
  since 0.1.0); no cargo-binstall metadata yet; trials under bubblewrap.
  Left for the author before the tags: the nights (45c), the library's
  `CACHIX_AUTH_TOKEN`, its Pages source, Zenodo for it; at the tags:
  linlog's `v0.2.0` and the crates-io environment's approval, the
  library's `v0.2.0`; to decide: code signing, the WiX EULA, nixpkgs
  (45e's assessment first), the channels that need an account (a
  Homebrew tap, the AUR, winget, Scoop, COPR, Chocolatey).
- 2026-11-02: the fourth baseline, at the author's word by day (14:34 to
  16:58, then 45b's growing sets 17:00 to 17:28), with the other
  projects' sessions on cores 10 to 15 (and a third session,
  `effect-optics-orchestrator`, told the arrangement). The planning
  session's options for confining the run (`--cpus`, `--others`) had no
  effect, the user manager having no cpuset controller: the sequential
  streams were pinned by `taskset` but not shielded, and the parallel
  stage ran 16 threads beside other work (found by 45d2; the script now
  confines by affinity and says what a run had). At 21:20 the author:
  no benchmark or timed run until further notice; the data before stands.
- 2026-11-02: review of session 45d's second part, the results and the
  date (Opus 5.5 at high, 17:30 to 22:40, paused 17:36 to 21:20):
  `bench/COMPARISON.md` with four baselines side by side and where the
  fourth ran differently (the bias passes and long runs on CPUs 4 and 5,
  about 1.3 to 1.6 times slower for the cores; the parallel stage not
  comparable, said beside every parallel table); no decided verdict
  differs from the earlier baselines, every proof checked; the gains by
  engine (the inverse method's turns, the classical refutation, the net
  engine's prunes) and one slowdown (refuted small QBFs, explained from
  the code, not traced, under the rule against timed runs); the manual's
  pages for the baseline and the growing sets of 2026-11-02, every
  figure drawn at build time from the rows; README and the manual saying
  the comparison with the other provers is of 0.1.0's engines and, at
  first order, LinearOne beside 0.2.0's; the date 2026-11-03 in both
  repositories (the library's pushed, linlog's lock on it). Its reviewer's
  seven findings fixed. Checked here: the commits and signatures, the
  page's "not comparable" notes, both dates and the lock's pin; pushed.
  Departures, accepted on the author's mandate: the parallel stage
  reported as not comparable rather than rerun (the rerun is the
  author's to give), the bias passes' times likewise, the growing sets
  by day, the QBF slowdown explained not traced, the 2026-10-31 growing
  chapter kept beside the new one. Next, the author's: the tags (45d2's
  report lists the steps), then 45e.
- 2026-11-02 and 03: the 0.2.0 releases. At the author's word "re-tag"
  the planning session re-dated both repositories to 2026-11-02 (the
  library `b895ecd1`, linlog `1f4f986a` with its lock on it; their
  changed checks passed here, CI green on GitHub); the author made and
  pushed both signed tags `v0.2.0` by git. `rocq-linlog`'s release made
  its GitHub release; its Pages deploy was refused by the `github-pages`
  environment, which allowed `main` alone: at the author's yes the
  planning session added a deployment rule for tags `v*` and reran the
  job, and the documentation is at
  `linlog-prover.github.io/rocq-linlog/` (Pages switched on with source
  "GitHub Actions" at the author's yes before the tag). linlog's release
  waited for the `crates-io` environment, which the author approved:
  `linlog` and `linlog-cli` 0.2.0 on crates.io through Trusted
  Publishing, the GitHub release with fifteen files (`.deb`, `.rpm` and
  Arch packages and the static archives for x86_64 and aarch64, macOS's
  and Windows's archives, both crates, `SHA256SUMS`), every job green.
  Next: the web client's linlog input on the release, then 45e.
- 2026-11-03: the author on nixpkgs: skipped for now ("any nix user can
  already get it quite easily anyway", through linlog's own flake); 45e
  prepares the Rocq library's opam submission alone. Go for the web
  client's update to 0.2.0 and for 45e.
- 2026-11-03: the web client on linlog v0.2.0 (`629bc52d`, pushed, its
  flake check passed). Paused for the night at the author's stop at 00:35,
  45e at 00:23; the machine rebooted at 09:05. Resumed at the author's
  word at 09:09, with benchmarks allowed again ("feel free to do some
  benchmarks now", coordinated with the other sessions).
- 2026-11-03: the other provers on the growing sets, by day:
  `bench/comparison.sh --growing --cores 4,5,6,7,8,9 --default-cores
  12-15 --timeout 60` at `540755d8` (the `v0.2.0` tag's tree but `plan/`),
  09:29 to 09:46, after nix-optimise's catch-up run. The website's session
  moved its process to cores 10–11 for light work only, 45e waited on 2–3,
  and cores 0–1 stayed the desktop's. Decided: 4–9 rather than the
  night's 6–11, the same class of core, because the website keeps 10–15
  by day. The rows: linlog 179 of 202, LinearOne 58 of 61, Sympli 23 of
  28. Click & coLLecT and APLL's LL refute `wide-m1` from 256 on (as in
  step 29's run), and LinearOne solves 8 `lambek-fo`/`witness-fo` rows
  where linlog ends at its recursion limit. Decided: a session of its own,
  45f (`/tmp/linlog-handoff/start-45f.md`), commits the rows, writes their
  chapter and probes the refutations' threshold before the manual claims
  it. Our translator stays under suspicion until the probe clears it. The
  quiet rerun of the fourth baseline's parallel stage needs every core,
  the desktop's included, for about 1.5 h: it waits for a night the
  author gives. 45e resumed at 09:47 with six switches (`rocq-core`
  9.0.0 to 9.3.0, every published version the file admits), not four.
- 2026-11-03: 45e done and reviewed. The package file
  `released/packages/rocq-linlog/rocq-linlog.0.2.0/opam` is the library's
  opam file at `v0.2.0` without its licence header and `version:`, plus
  the `url` of the tag's archive. Its SHA-512, recomputed here from a
  fresh download, equals the file's. `opam lint --check-upstream` passes,
  and installs from the clone into six fresh switches (`rocq-core` 9.0.0
  to 9.3.0) passed; the pull request's claims match the library's README.
  The clone, commit `40954aee` ("Add rocq-linlog.0.2.0") on `master`
  `80ee9978`, was copied out of `/tmp` to `~/Projects/own/rocq-opam`. The
  fork, the push and the pull request are the author's (the report's
  steps). The library now cites its concept DOI 10.5281/zenodo.23899109
  in README and `CITATION.cff`, pushed with `--rocq` after its flake
  check.
- 2026-11-03: 45f done and reviewed: the other provers' rows on the
  growing sets (`bench/comparison/2026-11-03-growing/`, byte-equal to the
  run's), their chapter `results/provers-2026-11-03.md` with the growth,
  cactus and scatter figures drawn at build time, and README, the growing
  sets' page, `benchmarks.md` and `status.md` pointing to it.
  - Checked here: the chapter's figures recomputed from `runs.csv`
    (`wide-m1/4096`, `counter/262144`, `chain/512` per tool, `euler/18`,
    Sympli's `duplicate/1024`, the tools' runs, the 3 068 rows' split).
    The overflow read in Click & coLLecT's `focused_proof.ml` at the
    pinned commit: `split_gamma` stops at `-1`, which `fast_exp_2 63 - 1`
    is in OCaml's 63-bit integers.
  - The finding: Click & coLLecT's and APLL's wrong refutations, in step
    29's run too, are that overflow at 63 formulas beside a `⊗`, not the
    harness. It is in `bench/TOOLS.md` and both drafts of
    `plan/notes/comparison-messages.md`, which stay the author's to send.
  - No departure marked. The assumptions in the report (the chapter's
    name, the edits at the joins 45d2 named) are kept.
  - The author, 2026-11-03: push, but not yet step 46. Next: the handoff
    for a planner on either account.
- 2026-11-08: the author started step 46 and widened it: "maybe a
  collection of suites for many different kinds of logic", a web front
  end with one stage whose tabs each choose their calculus and proof
  method, the logics they named (ordinary classical, intuitionistic and
  minimal sequents and substructural variants, natural deduction,
  resolution, tableaux, modal logics, cyclic proofs, the simply typed
  lambda calculus and System F, custom rules built interactively), and
  perhaps a new name for the organisation. The prompt's section "The
  author's direction (2026-11-08)" holds their words and what the
  research must settle. 46a started (Fable 5.1 at `high`, sub-agents on
  Sonnet 5.5 at `medium`, a reviewer on Opus 5.5 at `high`).
- 2026-11-08: 46a done and reviewed: 26 research notes under
  `plan/notes/research/next/` and the synthesis in
  `plan/reports/46-research-next.md`, with the ranked list, the structure
  options, what a rename touches with name candidates, an order of five
  releases, and nine decisions for the author.
  - Checked here against the sources, independently of the session's
    reviewer:
    - crates.io's counts (`linlog` 67, `linlog-cli` 43);
    - the four free names on crates.io and GitHub (`sequentium`,
      `gentzenlab`, `turnstilelab`, `prooflings`), and `gentzen` and
      `organon` taken;
    - GitHub's documentation: a transfer redirects web and git links but
      not Pages URLs, and a renamed organisation's old name is free for
      others to claim;
    - Prusti's last tagged release (2024-02-28, nightlies since).
    All held.
  - One departure: the order note was written by the synthesis session
    itself.
  - Next: the decisions to the author; 46b after their answers.
- 2026-11-08: the author's decisions on 46a's report.
  - Decisions 1 to 8 as recommended:
    1. grow linlog into a collection of suites, one at a time, `linlog`
       kept as the linear suite;
    2. one repository and one workspace, a kernel crate extracted only
       after a second real suite;
    3. a new umbrella organisation, the three repositories moved there
       and `linlog-prover` kept as a placeholder whose site redirects;
    4. the order 0.3.0 ordinary logic on the page, 0.4.0 intuitionistic
       logic with countermodels and tableaux, 0.5.0 custom rules and
       natural deduction, 0.6.0 modal logics, 0.7.0 resolution and the
       simply typed lambda calculus;
    5. custom rules as a generic derivation type with no search;
    6. one stage whose tabs choose suite and method;
    7. cyclic proofs and System F as research items after the decidable
       suites;
    8. verification stepwise.
  - Decision 9: no Discussions and no announcement for now; the opam pull
    request after the move to the new organisation.
  - The name: not yet chosen. The author prefers `sequentium` and asked
    for more candidates, from Latin, Greek and German and from terms
    famous logicians used, which are being gathered with each checked
    for clashes. 46a's note said `sequentium` was free on PyPI; it is
    taken there by an unrelated package (number sequences, 0.0.5), and
    `sequentium.com` is registered. GitHub, crates.io, opam, `.org` and
    `.dev` are free (checked 2026-11-08).
  - 46b starts once the name is chosen, or with it left open if the
    author prefers.
- 2026-11-08: the author's last answers for step 46.
  - **Where the suites live**: one shared repository for every suite,
    renamed after the new organisation when it moves; `linlog` stays the
    linear suite's crate and command inside it, and GitHub redirects the
    old repository links.
  - **The name**: `sequentium` (Latinised from Gentzen's *Sequenz*, "of
    sequents"), so the repository becomes `sequentium/sequentium`.
    - Other candidates were offered and checked for clashes the same day:
      the logicians' terms from Aristotle to Girard (`summulae`,
      `schliessen`, `locussolum`, `grundsequenz` and others). The lists
      are kept in the planning session's scratch.
    - `sequentium` is free on GitHub, crates.io, opam, `.org` and `.dev`
      (2026-11-08). PyPI's name belongs to an unrelated package, and
      `sequentium.com` is registered.
    - Nothing is registered: creating the organisation and transferring
      the repositories are the author's acts.
  - 46b starts (Opus 5.5 at `high`): the prompts of the steps from 47
    on and the roadmap of the releases 0.3.0 to 0.7.0, the move to
    `sequentium` among them, before the opam pull request.
- 2026-11-08: the author created the organisation `sequentium` on GitHub
  (14:05 UTC, empty), so that the name, public in this plan since the
  same day, is theirs. The repositories move later, in the step 46b
  plans for it. crates.io gets no placeholder crate (its usage policy
  forbids name squatting); `sequentium.org` and `.dev` were free that
  day, a custom domain the author's option.
- 2026-11-08: 46b, the roadmap and the prompts (Opus 5.5 at `high`).
  - Steps 47 to 73 in the table, grouped by release from 0.3.0 to 0.7.0
    (D27), each with its prompt file: 47 to 53 complete, 54 to 73 with
    what is fixed, finished at the review each row names.
  - The decisions recorded as D24 to D32, and a note under D22.
  - `later.md` reconciled: "Where each candidate went (2026-11-08)"
    places every candidate of step 46's ranked list and every open
    entry of `later.md`'s lists in a step, or keeps or drops it with
    its reason.
  - `handoff.md`'s "The steps left" and "Open with the author" brought
    up to date. The reviewer's round and the departures are in the
    report's section "Session 46b".
- 2026-11-08: 46b reviewed.
  - Checked here, by commands of my own rather than the session's
    script:
    - every one of the 27 rows has its prompt file, and each depends
      only on earlier steps;
    - the decisions are carried: no search for custom rules (60, 61),
      the move with the renamed repositories and the opam pull request
      after it (48), Kani (58), and cyclic proofs and System F kept
      (`later.md`).
  - Stacked on the note of the organisation's creation: the one conflict
    was two Status entries at the log's end, both kept.
  - Two departures for the author:
    - the kernel crate is step 67 in 0.6.0, not 0.5.0, since the modal
      suite is the first non-embedded suite D25 waits for;
    - 0.3.0 gains a session for small defects (53a).
  - Open before 48a: a custom domain or the `github.io` addresses.
- 2026-11-08: the author on 46b's roadmap.
  - The site keeps GitHub's addresses after the move: no custom domain,
    so 48a uses `sequentium.github.io`.
  - Both departures are accepted: the kernel crate in 0.6.0 (step 67),
    and the session for small defects (53a) in 0.3.0.
  - Steps 47 (the measurement) and 48a (the move prepared) start side
    by side.
- 2026-11-08: step 47 done and reviewed: 0.2.0 measured
  (`plan/reports/47-measurement.md`).
  - The figures:
    - the web module is 6 913 020 B raw, 2 603 759 at gzip -9 and
      1 854 124 at brotli -11, with the PNG and PDF renderers' crates at
      least 39.9 % of it;
    - the client's critical path is 120 KB gzipped, against its
      design's 170;
    - release builds relink everything (fat LTO, the binary's link
      66.5 s);
    - the ratchet passes with two journeys near the tolerance
      (+1.95 %, +1.76 %).
  - The target sets, labels 47 and net-47, are the new oracles.
  - Checked here:
    - the module's three sizes recomputed from `nix build .#linlog-web`
      (equal);
    - both target sets against 45d and net-45d by `linlog-bench summary
      --against … --counters` (no verdict and no counter differs).
  - 48a's flake check ran beside the timed slot; only the counters,
    which load does not move, are compared. The target sets now take
    seconds, not minutes.
  - One departure: the client's critical path was read off Astro's
    output, which prints no size table.
- 2026-11-08: the author asked for "a way to check whether one
  particular Kripke/fan model satisfies a certain
  minimal/intuitionistic/modal sequent", with counterexamples
  otherwise. Placed without a step of its own, since finite model
  checking is cheap and the roadmap already builds its pieces:
  - step 55's countermodel checker now also takes a model the user
    gives, checks that it is a model of the logic (intuitionistic or
    minimal), and says where the sequent fails;
  - step 55 weighs finite Beth models (fans) as a second semantics;
  - step 65 does the same for the modal systems, with the frame
    conditions checked;
  - step 68's model editor evaluates formulas with that checker.
- 2026-11-08: 48a done and reviewed: the move to `sequentium` prepared
  in linlog, the Rocq library, the client and the opam clone, and the
  placeholder site.
  - The new addresses:
    - `sequentium.github.io` (the page);
    - `/sequentium/` (rustdoc, `/sequentium/manual/`, `llms.txt`);
    - `/rocq-linlog/`;
    - `/logo/`.
  - Checked here:
    - the old name recounted outside `plan/` (31 in linlog, 7 in the
      library, 11 in the client, each kept for its reason: the Cachix
      name, local paths, the attestations of 0.2.0, the locks moved in
      48b);
    - `Cargo.toml`'s repository, the flake's input
      `github:sequentium/rocq-linlog`, the opam fields and `url`, and
      the client's site and input;
    - the placeholder's `404.html` mapping (`/linlog/` to
      `/sequentium/`, the rest kept).
  - linlog's chain rebased onto `main` without conflict and kept
    unpushed, with the library's and the client's, until the author's
    acts. The placeholder site is copied out of `/tmp` to
    `~/Projects/own/linlog-prover-placeholder` (commit `wmvquqvq`).
  - One departure: the placeholder serves a self-unregistering service
    worker, so that returning visitors reach the redirect.
  - Next: the author's acts 2 to 9 (48's prompt, the report's
    checklist), then 48b.
- 2026-11-08: the author's acts for the move, done.
  - By the planning session through `gh`, at the author's yes for
    each act:
    - act 2: `sequentium` matched to `linlog-prover`, its one difference
      being the SHA-pinned actions; neither organisation requires 2FA,
      which 48a's checklist had wrong;
    - act 5: the site transferred and renamed `sequentium.github.io`;
    - act 6: Pages, the environments, the Cachix secret, the rulesets
      and the topics found intact on all three repositories, Dependabot
      alerts switched on for `sequentium/sequentium`;
    - act 9: `linlog-prover/linlog-prover.github.io` created, Pages from
      Actions, the placeholder pushed and every kind of old address
      answered.
  - By the author:
    - acts 3 and 4: `rocq-linlog`, and `linlog` renamed `sequentium`,
      transferred; both redirect, the releases are kept, and the
      library's archive at its new address hashes to the opam file's
      SHA-512;
    - act 7: crates.io's Trusted Publishing for both crates, provable
      only at 0.3.0;
    - act 8: Zenodo granted, both repositories on, and both 0.2.0
      records' links (related works, the Software section's repository
      URL, the description) at the new addresses, checked through
      Zenodo's API.
  - The website sessions were told of the new addresses.
  - Step 53 asks how the release is titled in citations.
  - Next: 48b.
- 2026-11-08: the author on the marks. `sequentium` gets a logo and a
  word mark of its own before 0.3.0, and the organisation's avatar waits
  for it. linlog's lollipop stays the linear suite's mark. Placed as
  session 53m, before 53a, after step 49's suite tabs: the design on
  Fable 5.1 at `high` with the author choosing, as 38f was, then the
  placement on Opus 5.5 at `high`, as 38g was. The logos' files already
  answer at `sequentium.github.io/logo/`, and the placeholder keeps
  copies at the old address for docs.rs's rustdoc.
- 2026-11-08: the author's idea for `sequentium`'s mark, written into
  53m's prompt: the "t" drawn as the turnstile `⊢`, as linlog's "i" is
  the lollipop. 53m weighs it first, with other options beside it.
- 2026-11-08: the author asked that Fable and Opus both design the mark
  and exchange ideas. 53m's design now runs on Fable 5.1 with a partner
  on Opus 5.5 as its sub-agent, in three rounds: apart, then exchange,
  then one shortlist labelled by who proposed each candidate.
- 2026-11-08: 48b done and reviewed: the move to `sequentium` finished.
  - The pushes, in order, each after its flake check without overrides:
    the library (`ff02e644`), linlog (`5f308848`, its lock on the moved
    library) and the client (`b45452fc`, its lock on the moved linlog).
  - Every row of 48a's address table was fetched after both deploys.
    The placeholder's mapping was checked under Node. `nix run
    github:sequentium/sequentium -- --version` from a clean shell prints
    `linlog-cli 0.2.0`. Nothing failed.
  - Found beyond the brief: Nix follows GitHub's redirect, so
    `github:linlog-prover/linlog` still resolves.
  - Checked here: the new addresses (page, rustdoc, manual, guide,
    library docs, logos) answer 200, and the old guide files at the
    placeholder name their new address.
  - Act 2's settings were compared through `gh` before (2026-11-08,
    above).
  - Left for step 53: the attestations' `--repo` with `gh`, crates.io's
    Trusted Publishing and Zenodo's version record, all proven only by
    the 0.3.0 release.
  - Left for the author: opening the old site once in a browser that
    visited it, so the replacement service worker takes over; then the
    opam pull request (48b's report, step by step).
- 2026-11-08: the author: "consider yourself unattended from now", and no
  restart after the update: finish it, then step 49. The dependency
  update of linlog is pushed.
  - Committed, each after its check: `Cargo.lock` (11 crates: cc,
    flate2, rustix, smallvec and smaller), `flake.lock` (nixpkgs of
    2026-11-06, rust-overlay, crane, flake-parts; then the library input
    at its new head), `wasm-bindgen` 0.2.130 (the exact pin following
    nixpkgs' CLI, with `wasm-bindgen-test` 0.3.80), the fuzz workspace's
    nightly of 2026-11-07 and its lock.
  - Unchanged: rustc 1.99.1, since stable has no newer release.
  - Held, waiting for a new `krilla`: `resvg` 0.49 (krilla-svg needs
    usvg 0.47) and `skrifa` 0.49 (krilla's and subsetter's 0.42).
  - The Actions are all at their newest release. Decided:
    `cachix/install-nix-action` 31.11.3, at 12 days, stays in linlog by
    the author's word on Dependabot's pull request, and the library took
    it the same way; the client keeps 31.11.1 until the gate passes on
    2026-11-10.
  - Dependabot gets a 14-day cooldown in linlog and the library, its own
    option for the age gate, so its pull requests respect the gate.
  - Both Dependabot pull requests merged with their commits kept as
    Dependabot signed them (the author's word).
  - The library is pushed with its own lock update and its full check.
    Its checkout's working copy had been left on the pre-move `main`, so
    the commits were rebased onto the moved `main` and checked again
    before the push.
  - Found and fixed on the way: the Install workflow's Nix job failed,
    since nix names a profile entry of the default package after the
    repository. Profiles now install `#linlog-cli` (workflow, README,
    manual).
  - Step 49's prompt gains "What steps 47 and 48 left you".
- 2026-11-08: the dependency update is done in all three repositories.
  - The client: npm under the 14-day gate (astro 7.4.2,
    @astrojs/solid-js 7.1.1, lucide-solid 1.61.0, vitest 5.0.5,
    @astrojs/check 0.9.12, @types/node 24.19.2 on the 24 line; TypeScript
    kept on 6, Playwright 1.64.1 still equal to nixpkgs' driver). Its
    flake moved to linlog's pushed `main` with the new nixpkgs (Node.js
    24.21.0, Biome 2.6.5). Its Actions are unchanged, `install-nix-action`
    held at 31.11.1 until the gate passes.
  - Found and fixed: Biome 2.6.5 resolves a configuration's `includes`
    from the configuration's own directory, so treefmt-nix's
    `--config-path /nix/store/…` left the tree's files on Biome's
    defaults, and Tailwind's `@theme` failed to parse.
    - Decided: the client's formatter runs Biome without the flag, so it
      reads the tree's own `biome.json`, the file `biome lint` reads;
      one source of truth, and no workaround kept in a copy.
    - Upstream treefmt-nix (latest commit 2026-10-13) has the same
      behaviour. A report or a pull request there is the author's
      (`later.md`).
  - Each lock and fix is its own commit, each checked by its repository's
    full flake check.
- 2026-11-08: 49a done and reviewed: `linlog::ordinary::Interactive`, the
  native goal state of LK and LJ (classical, intuitionistic, minimal), its
  JSON at wire level 8, and `ViewOptions::structural` (admissible by
  default, or explicit).
  - The planning session's correction, from a heads-up box in its pane,
    is done: in LJ a shared →L or ¬L gives both premises every
    hypothesis, through contractions made below the rule and hidden in
    the default view. The finished derivation still passes
    `Derivation::check`, with no checker change for it.
  - Checked here:
    - both target sets against step 47's oracles (no verdict and no
      counter differs, 145 and 64 rows);
    - each step's inferences pass the checker's own `check_inference`
      before the state changes, and `finished` checks the whole
      derivation;
    - the one change to the checker narrows it: in classical logic it
      takes only LK's own ¬ rules, which the read-back always made.
  - The reviewer's five findings are fixed with tests: a reopened LJ goal
    without a succedent, the Rocq writer on the `A → ⊥` form, the view
    on a forged derivation, an open inference with premises, and
    unbounded structural runs.
  - Decided (a departure): in intuitionistic and minimal logic every goal
    keeps exactly one formula right of ⊢, with `Γ ⊢` read as `Γ ⊢ ⊥` and
    the rules needing two succedents refused. Single-succedent LJ is the
    calculus courses teach, and it lets a search's derivation close the
    goal it was asked for.
  - Two follow-ups entered in `later.md`: the Rocq writer's term for LJ's
    unary ¬L, and the warnings of `cargo test -p linlog` without
    `parallel`.
  - Next: 49b, the command and the bindings.
- 2026-11-08: 49b done and reviewed.
  - What it built: `linlog interact --logic
    classical|intuitionistic|minimal` with the linear session's commands
    where they mean the same, `--structural admissible|explicit` on
    `prove` and `interact` (key `view.structural`), and the bindings'
    nine `ordinary_*` calls, with `about` listing the suites (linear, and
    ordinary with `logic`).
  - The web module is +3.4 % raw (7 148 412 bytes) against step 47. That
    is the second suite's cost, now reachable from the bindings; nothing
    can be trimmed without dropping a call.
  - Checked here with its binary:
    - an LJ session (→R, close by search, the checked LJ tree);
    - malformed steps (an unknown rule, a goal or formula out of range,
      cut, undo past the start), each refused with its reason;
    - the explicit view;
    - the verdicts: excluded middle not valid in LJ, double negation not
      valid in minimal logic and valid in LK.
  - Its reviewer broke none of its criteria. Its two notes: hints that
    looped, fixed in the library (`Hint::steps`), and a session's PNG or
    PDF render not bounded by the time limit, now in `later.md`.
  - Decided: an ordinary `close` searches on one thread unless `--jobs`
    is given (its departure), since `ordinary::decide` has no race of
    one thread against a pool and `auto` would take every core from the
    start. Formulas are named by side and position (`L0`, `R1`), as the
    library's refusals name them. `--structural` is ignored on linear
    output.
  - Next: 49c, the page.
- 2026-11-08: 49c done and reviewed: the page proves ordinary logic. Step
  49 is complete.
  - The client: a suite registry (`Calculus` = suite, method, parameter,
    held to `about`'s suites by a test) in place of `Mode`. The popover
    offers Linear | Ordinary, with Classical | Intuitionistic | Minimal
    and a "Structural rules" switch. The stage draws LK/LJ, never the
    linear image, with shared G3 rules (no hand split). It has close,
    hints, the step list, the exports, fifteen examples checked in all
    three logics, links at v=2 and the shelf at version 2. Version-1
    links and shelves read as the linear suite, tested.
  - Its later.md fixes: the phone's goal bar on one row; the tour's
    39-px button, whose cause was buttons laid over the previous
    drawing; the replayed classical cut pinned two-sided; README's
    counts corrected (452 problems, 407 provable).
  - Two heads-up boxes in its pane were acted on:
    - Decided: ordinary tabs undo per branch, as the author's D13 says,
      not globally. 49c's retraction cuts the step's subtree out of the
      level-8 session document, and linlog's reader accepts it before
      the page shows or stores it.
    - The client now depends on that layout. That is written in the
      client's rules and caught by a property test against the real
      module. A bindings call `ordinary_retract` is named for step 63's
      suite protocol.
  - Its reviewer reproduced five breaks in a browser, all fixed, three
    with e2e tests that fail without the fix:
    - a cyclic or Lambek proof on the shelf made the whole shelf
      unreadable and lost the visit's proofs; now that proof alone is
      left out;
    - "Fill from" and the invertible switch reached ordinary sessions;
    - grafts were mislabelled after undo;
    - the structural switch left a stale id map.
  - Checked here:
    - the client's full flake check rerun at its head (exit 0: 569 unit
      and 136 e2e tests);
    - the link codec read: `v=1` is the linear suite, `v=2` names its
      suite, any other version is refused as such;
    - the shelf's change to leaving an unreadable proof out.
  - Left open: graft marks through a link, the tour's Escape race, the
    examples in the problems check (step 63), `ordinary_retract` (step
    63), a Settings row for `ordinary.translation`.
- 2026-11-08: a name question for the author, from 53m's trademark
  diligence, confirmed here in the USPTO's TSDR (serial 99746800):
  SEQUENT, standard characters, Provable Systems, Inc. (Delaware), filed
  2026-04-06, live and under examination (response to a non-final
  office action entered 2026-10-02), classes 9 and 42, "downloadable
  virtual assistant software using artificial intelligence (AI) for
  performing formal verification of software" and the same as SaaS.
  - The same field as the collection, and "sequentium" contains
    "sequent".
  - The USPTO has no hit for "sequentium" or "sequentum". EUIPO, WIPO
    and Swissreg could not be queried from here; 53m's report gives the
    hand searches.
  - Not decided here, since the name is the author's: keep it (perhaps
    after the EU and Swiss searches), rename while it is cheap (before
    0.3.0 and the opam submission), or ask a lawyer.
  - The mark's design goes on regardless, since its shortlist works for
    any name.
- 2026-11-08: 50a done and reviewed: intuitionistic proofs read back as
  lambda-terms.
  - What it built: `Derivation::term` (ILL, and affine where a formula
    without `!` is weakened) and `ordinary::Derivation::term` (LJ). The
    term is in `--lambda` on `prove` and `check`, the session command
    `lambda`, the JSON's `lambda` key and the exports' judgement under
    the conclusion, with a manual chapter, "Proofs as programs".
  - The calculus: BBdPH as Bierman's thesis completes it (TR-346, ch. 3,
    fig. 3.2), one published calculus for all of ILL. For LJ, Proofs and
    Types (§3.1.2, §10.6).
  - linlog's own notations are marked: the cut as a redex, the affine
    reading, `⟨⟩` for LJ's unit, the ASCII form.
  - Checked here with its binary: `a ⊸ b ⊸ a ⊗ b` gives `λx. λy. x ⊗
    y`, LJ's composition gives `λf. λg. λx. g (f x)`, and classical
    proofs (linear and LK) are refused with their reason.
  - Its reviewer's three findings are fixed: the printer's
    out-of-memory on shared types, the stop's phase, a documented bound.
  - Target sets against 47: no counter differs.
  - Decided (its departures): the term under the conclusion only, not
    at each node, which would repeat substituted subterms. Haskell's
    LinearTypes is not built, as it is not cheap.
  - Next: 50b, and 52 now that 50a's builds are off the machine.
- 2026-11-08: 51a done and reviewed; the Rocq library is pushed
  (`c63ff4db`, version 0.3.0 unreleased).
  - What it proves: one theorem, `weighted_refutation` (and
    `iweighted_refutation`, two-sided), certifies both refutations. The
    one-sided count is a ±1 weight on one atom. The state equation is
    the Horn engine's atom weights plus the atoms outside the initial
    marking's closure, declared dead in the bodies' sign `p`. Also:
    `affine_refutation` for coverability, and `FirstOrderWeights` for
    `OneSidedSymbol` and the first-order counts.
  - Not reached: proofs with cut, a count in affine mode, a first-order
    state equation.
  - Checked here: no `Admitted`, `Axiom` or `Parameter` in the changed
    files; 33 `Print Assumptions` in the tests, all closed by its run.
    The library's full check passed at its head.
  - Its reviewer's one finding, a negative-bodied Horn program refused
    by the test that certify accepted, is fixed at the cause: the dying
    sign is a parameter.
  - Decided (its departure): the state equation is proved as a weighted
    count over every derivation, with dead atoms, not through firing
    sequences, which would need the Horn shape on every sequent.
    - The certificate's inputs come from the Rust refutation without a
      search, as the planning session required.
    - 51b writes `weighted_refutation y d p R l` (affine:
      `affine_refutation …`, first order: `FirstOrderWeights.…`) and
      moves `export::rocq::LINLOG` to 0.3.0 with the lock.
- 2026-11-08: the author on the name, after the SEQUENT finding: "No,
  keep the name". `sequentium` stays. The opam pull request and 0.3.0's
  tag no longer wait on it.
- 2026-11-08: 53m's design done; the author's choice is next. The page:
  https://claude.ai/artifact/Bnwgfv8f6CnFk4tkT9U4Mz (private), also
  `~/Projects/own/sequentium-mark/shortlist/shortlist.html`.
  - The shortlist, all in the lollipop's violet as `--color-mark`:
    1. the turnstile, the t drawn as ⊢: the author's idea, drawn by all
       four designers and ranked first by the two fresh ones, who were
       never told it;
    2. "⊢ sequentium";
    3. "sequentium,", Opus's, which Fable disputes.
  - The fresh designers' and anchored designers' free candidates are on
    the page in sections of their own.
  - Diligence: fonts OFL without a Reserved Font Name; the field's logos
    looked at, none close; the name question was the SEQUENT
    application, settled by the author.
  - One departure, not shortlisted: two Euler Math free candidates
    outline the formula face into a logo.
  - The placement waits for the author's choice; 53a doesn't.
- 2026-11-08: the author on the marks, correcting the earlier wording:
  "I thought that will be phased out in favour of the logo". linlog's
  lollipop is retired.
  - `sequentium`'s mark replaces it everywhere: the site's header,
    favicon and social image, README, the rustdoc's logo, the client's
    `--color-logo` token and its guards.
  - `linlog` stays the linear suite's name, crate and command, without a
    mark of its own.
  - docs.rs's published 0.1.0 and 0.2.0 keep the lollipop, served at the
    old addresses by the placeholder.
  - 53m's round 2 drops the family criterion.
  - The author liked the free "∴ sequentium" and asked for mockups,
    other fonts and other colours; 53m works on them.
- 2026-11-08: 53m's second round, the three dots, done. The page:
  https://claude.ai/artifact/1SfyHfKBnNS9dLUAbrrTBE (private), also
  `~/Projects/own/sequentium-mark/round2-therefore/mockups.html`.
  - Recommended by both designers: `dot-violet-r`, the i's dot of
    "sequentium" drawn as ∴ in Figtree Bold and violet, the square the i
    with its ∴. It reads as a diaeresis at 30 px and plainly from about
    60 px.
  - Diligence: Asana's mark is three dots in a triangle before a
    lowercase sans word, in the software class. So ∴ before the word
    resembles it; the sign as the i's dot does not.
  - Nine faces were tried, licences read (Source Serif's and Plex's
    reserved font names, New Computer Modern under GUST), and six
    colours, all passing the colour-vision check.
  - The author's choice is next.
- 2026-11-08: 50b done and reviewed; step 50 is complete.
  - What it built: the bindings' `term` and `ordinary_term` (pushed
    earlier), and in the client the Export menu's "λ-term", which shows
    and copies a finished proof's typing judgement, or says why there is
    none in the page's words. The web module is +1.44 % on 49b.
  - Checked here: the client's full flake check rerun at its head (exit
    0).
  - Its reviewer's finding is fixed: a stale judgement shown while the
    term was reloading.
  - Decided (its departure): the term is an item of the Export menu, not
    an action in the band, because the band has no room with Learn on
    at 1280 px; the menu already shows why an item is off.
  - Follow-up in `later.md`: prover.spec's "link in the fragment
    restores the proof" failed twice beside other specs and passed
    alone.
- 2026-11-08, late evening: three things returned, and the author put the
  release on hold.
  - **Session 53m's round 3 is done** (report in
    `plan/reports/53-release-0.3.0.md`; its page is
    https://claude.ai/artifact/2G7yo4bvDPGPv2HBhXgDyA).
    - It drew the turnstile t at a normal turnstile's width ("sequen⊢ium",
      the long arm on the axis), beside round 2's narrower drawing.
    - It also drew letter plays in Click & coLLecT's spirit: s∈quentium,
      Σequentium, seq, sequentᵢum.
    - Both designers put the turnstile first: the full width if the sign
      should be read first, round 2's drawing if the word should. Among
      the plays they favour s∈quentium for the word mark and Σ for the
      square.
    - No candidate copies Click & coLLecT's look.
  - **Asana, at the author's question** (a diligence view, not legal
    advice). Asana holds US Reg. 8068874 (2025-12-16): three coral dots,
    coral claimed, software. Its 2015 mark of the dots with the word
    claims no colour, so a different colour or dot size helps little. The
    word and the layout separate the marks:
    - three dots alone as the square: closest, avoid;
    - three dots before the word: a modest resemblance;
    - three dots as the i's dot, or ∴s: none.
    No round-3 candidate uses dots.
  - **The structure research is done** (`plan/notes/structure.md`, its
    sources and what it could not verify inside).
    - It recommends renaming the library and command to `sequentium` at
      0.3.0. The last `linlog` and `linlog-cli` releases would say
      "renamed" and pass through to the new crates, as gitoxide's
      `git-repository` did for `gix`. Never delete them: the name is free
      again after a day.
    - The planning session advised the smaller form: rename the crates,
      the command, the bindings and the citation title, but leave the
      modules where they are until step 67 and keep `rocq-linlog`.
    - Under the rename the name moves onto the software itself, closer to
      the pending SEQUENT application.
  - **The author: "Let's figure out a name and logo later. In the meantime
    don't make another tag until I figure it out."**
    - No tag of linlog or the Rocq library until the author has chosen
      the name (the rename, its form, or no rename) and the mark.
    - 53m's placement and 53b wait for those choices, and so may the
      opam pull request (a full rename renames `rocq-linlog`).
    - Work that needs no tag goes on: 51b, 52, and 53a after them.
- 2026-11-09, 00:30: **the author chose the name "deduxit"** ("Go with
  deduxit"), pending a second, deeper trademark search that they asked
  for.
  - **What it was chosen from:** 71 names from four models working apart
    (Fable 5.1, Opus 5.5, Sonnet 5.5, Haiku 5.5), on the page
    https://claude.ai/artifact/Kzws7oLc52kXmhygcMrmAt.
  - **What the first screen found:** deduxit is free on GitHub,
    crates.io, npm, PyPI and opam (`rocq-deduxit`), and deduxit.org,
    .dev and .com are unregistered. No US mark starts with it.
  - **The second search, running:** the USPTO with wider prefixes, the
    EU, WIPO, Swiss and German registers, and the field's near names.
    Dedukti, Inria's proof checker, is spelt almost alike and is the one
    to weigh.
  - **Still to settle with the author:**
    - the scope: the organisation and site only, or the crates and
      command too (`plan/notes/structure.md`'s rename, now to deduxit);
    - the mark, which round 3 drew for "sequentium".
    No tag until then.
- 2026-11-09, 01:00: **51b reviewed and pushed; step 51 is complete.**
  - What it built:
    - `Disproof::check` checks one-sided counts and state equations by
      a transcription of the Rocq library's weighted test, so soundness
      rests on that theorem;
    - `--kernel linlog` certifies them, and the first-order counts;
    - `linlog check` reads a disproof in the mode its file states;
    - the comparison's driver credits the refutations it checked.
  - Its checks: the gate, the target sets equal to 47's, all families
    without MISMATCH, and `nix flake check` with 66 certificates closed.
    The panel (Fable, Opus, Sonnet) found one holding point, fixed.
  - The planning session's probes: the manual's example is valid; 1,460
    crafted refutations on four provable sequents were all refused
    through the command; malformed input exits 2; a mode flag that
    contradicts the file is refused; `--format rocq` writes the
    certificate.
  - Decided (departures):
    - the check runs the library's test, not the Farkas inequalities;
    - a refutation is checked in its file's mode (the proof path is
      left to 53a);
    - the first-order counts are certified too.
  - The panel's two scratch commits were abandoned (operation
    95bb30221c83).
- 2026-11-09, 01:35: **the author settled the scope: "go with the
  idiomatic recommendation"** (`plan/notes/structure.md`, and the
  research of the night, kept as `plan/notes/cli-library.md`).
  - **One command, `deduxit`.**
    - Verbs come first, and `--logic` chooses the suite; linear is the
      default through 0.x.
    - No subcommand, binary or alias per suite. Plug-ins
      (`deduxit-foo`) wait until a third party writes a suite.
  - **One crate, `deduxit`, with a module per suite.**
    - The linear suite moves under `deduxit::linear` in the rename's
      release, so users break once. `deduxit::ordinary` and
      `deduxit::lambda` stay as they are.
    - No feature per suite.
    - A facade over `deduxit-kernel` and per-suite crates comes only
      when one of these happens:
      - a second consumer needs part of the library;
      - an independent suite exists (modal, step 65);
      - a heavy dependency arrives;
      - a suite needs its own release pace;
      - the page needs a WebAssembly module per suite.
  - **The other packages:** `deduxit-cli` (binary `deduxit`) and
    `deduxit-web`.
  - **"linlog" keeps only frozen pointers.** The crates `linlog` and
    `linlog-cli` get a final 0.3.0 that says "renamed": `linlog`
    re-exports `deduxit`, and the `linlog` binary runs as `deduxit`.
    They are never deleted. The Zenodo concept DOI stays, with a new
    title.
  - **The Rocq library becomes `rocq-deduxit`** (logical path
    `Deduxit`, today's content as `Deduxit.Linear`). This happens
    before the opam pull request, since step 55 puts intuitionistic
    metatheory into it.
  - **The order, recorded in `plan/53-release-0.3.0.md`.** Step 52 and
    53n land first. Then come, in this order:
    - 53a (the small defects);
    - beside it, in the Rocq repository, 53r (the library renamed);
    - 53s (the crates, the command and the module move, the lock moved
      to the renamed library);
    - 53m's placement of the mark the author chooses (they prefer
      Opus's macron, "dēdūxit"; variations are being drawn);
    - 53b.
  - **The checks done at the author's request:**
    - both Zenodo v0.2.0 records point to `github.com/deduxit/…`;
    - every old link of 0.1.0 and 0.2.0 lands on the `deduxit`
      repositories;
    - crates.io's Trusted Publishing was changed by the author (not
      readable without their login).
- 2026-11-09, 01:55: **the mark chosen.** The author chose the macron,
  "dēdūxit", with its two long marks drawn as inference lines.
  - **The face:** Gentium ExtraBold (SIL; OFL 1.1, Reserved Font Names
    "Gentium" and "SIL", which do not reach a logo made of outlines).
  - **The square:** "dē".
  - **The colour:** the author left it to the planning session, which
    chose **lapis** (#2456c9 light, #7aa7ff dark) over rubric red:
    - lapis was the ultramarine of medieval manuscripts, so the Latin
      voice holds;
    - it is the furthest of all colours from the page's red, green and
      yellow status colours. Rubric clears the error red only by the
      page's minimum and nears "ok" and "warn" under red-green colour
      blindness, beside the proof tabs where verdicts show;
    - its closeness to the retired violet goes when the lollipop
      leaves.
  - **The one-colour version** is the ink-only drawing.
  - **The pages:** the four designers' sets at
    https://claude.ai/artifact/TiMExJA9S5GSUuQUhCpUBm, and the macron's
    variations at https://claude.ai/artifact/NrRwivNkRQWesNdYtg4k1Q.
  - **The design repository:** `~/Projects/own/sequentium-mark/deduxit/`.
    The final files are being drawn into `final/` for 53m's placement.
  - **Still the author's:** the mark's licence (the lollipop's was CC BY
    4.0).
- 2026-11-09, 02:12: **unattended from now** (the author: "Don't wait
  for my approvals unless it is absolutely necessary. If any decisions
  come up, please do some factual research and go with whatever is the
  most idiomatic and currently best practice.").
  - The planning session makes the release tags itself, signed and
    annotated through GitHub's API (step 53b's section).
  - It does not wait on the `crates-io` publish job's approval, which the
    author gives on return. Step 54 and the next ones start after the
    tags.
  - The signing and SSH keys were unlocked afresh at 02:11, so they hold
    until about 14:10; the warming loop runs.
  - Waiting for the author on return:
    - approving the publish job;
    - Trusted Publishing for `deduxit` and `deduxit-cli`;
    - deleting the secret and revoking the token;
    - the Zenodo check;
    - the opam pull request.
- 2026-11-09, 02:30:
  - **53n's client part is pushed** (vumtzlyo). Its remaining address
    checks and final message follow.
  - **The Rocq repository is renamed.** `deduxit/rocq-linlog` became
    `deduxit/rocq-deduxit` (the author's yes): the old address
    redirects, its Pages serve at `/rocq-deduxit/`, and the website
    field is updated.
  - **Sessions 53r and 53p started**, side by side:
    - 53r renames the library to the root `Deduxit`, with
      `Deduxit.Linear.*`, its README taking the new mark and the
      dictionary line;
    - 53p places the mark in the client and linlog, with the dictionary
      line and the hover card. Its client part also forwards the old
      path `/rocq-linlog/` on the shared origin.
  - **Decided: the opam repository gets only `rocq-deduxit`, from
    0.3.0.** The unsent submission of `rocq-linlog.0.2.0` is superseded
    by one of `rocq-deduxit.0.3.0`. The reason: opam has no rename
    (`plan/notes/cli-library.md` found no procedure), so a package
    under the old name would stay there stale. This is current
    practice for a package not yet published.
- 2026-11-09, 02:40: **decided for 53p (departs from the design):** the
  page's `--color-logo` is the approved lapis, and the client's
  colour-vision check no longer pairs it with the colours of meaning.
  - **Why the question came up:** 53p found that lapis fails the
    pairwise check. It is too close to:
    - the accent violet;
    - the nets' Okabe-Ito blue;
    - in the dark theme under simulated deficiencies, `ok` and `learn`.

    No colour in the light theme clears every token: the designer
    searched the whole space and found that only blues and plums pass
    against the status colours.
  - **Why exempt it:** the check exists so that colours that carry
    meaning can be told apart. The mark carries none: it shows only in
    the header band, never as a state. WCAG draws the same line: SC
    1.4.3 exempts text in a logo or brand name, and SC 1.4.11's
    Understanding note treats logotypes likewise.
  - **Rejected:**
    - a page-only variant of lapis, which gives the brand two colours;
    - moving the nets' hues, which breaks their own design.
  - **What 53p does:**
    - the accent stays the page's violet, as a UI token apart from the
      brand;
    - the logo keeps a contrast test against the field;
    - a new test keeps `--color-logo` to the header's mark.
- 2026-11-09, 03:00: **52 reviewed and pushed; step 52 is complete.**
  - **What it built:** where the focused engine meets its memory bound on
    a forced-linking, unit-free MLL sequent in classical mode without
    Mix, the inverse method takes it over before the net engine.
    - On cores 2 and 3, with builds made alike, `wide-m1` with 4 096,
      8 192 and 16 384 literals is proved in 1.48, 3.05 and 11.8 s,
      against 3.09, 9.48 and 37.4 s; 32 768 in 49.3 s, where base times
      out.
    - None of the held-out shapes was lost.
  - **Decided: the classical turn (`chain`) is dropped.** On one thread
    it lost SYJ212+1.015 of cbn at the 2 s default, which breaks D19.
    The affine turn (`pigeonhole`) is dropped too: 7#1 was 1.27 times
    slower. Both cases are kept in later.md.
  - **No new oracle:** the target sets equal 47's.
  - **The harness:** it now reads the reason from 51b's JSON outcome.
  - **Its reviewer's three findings** all held and were answered:
    - the handover's held-out shapes were measured;
    - the default view was re-timed on one pair of cores, which found
      the lost row;
    - the cost figures were corrected.
  - **The planning session's probes:**
    - `wide-m1` 4096 is proved by the inverse method in 1.9 s on one
      thread, its proof checked;
    - `--all-families --timeout 5` shows no MISMATCH in 195 rows.
- 2026-11-09, 04:30: **53r, 53a and 53p's pushes are in.** 53n and 53p
  wait for the client's deploy to check the live site.
  - **53r, the Rocq library** (pushed `nxmkmupx`):
    - it is now `rocq-deduxit` 0.3.0 under the root `Deduxit`, with
      `Deduxit.Linear.*`, `Deduxit.Linear.Tests` and
      `Deduxit.Linear.Bridges`;
    - its flake check closes 33 theorems for each Rocq from 9.0 to 9.3,
      and the 4 bridges;
    - the placeholder forwards `/rocq-linlog`;
    - the opam submission is prepared as `rocq-deduxit.0.3.0`, unsent,
      with its checksum after the tag.
    - It left a list of every linlog name and path 53s must move (its
      report), and a note for 53b: the 0.3.0 docs drop
      `Linlog.*.html`, so stubs could keep the old deep links working.
  - **53a, the small defects** (pushed `upqvxull`, 26 commits):
    - every entry is fixed with a test, found already done, or kept with
      its reason;
    - its reviewer's three findings were fixed;
    - the target sets equal 47's.
    - The planning session's checks on the tree merged with 53p's
      changes: `cargo test --workspace` passes, and probes of `check`
      (the file's mode, `--file`, the contradicting flag's exit 2, `-i
      --mix` refused) and `eliminate --at`.
    - One more break for 53b's changelog: `proofs::cut::eliminate`
      takes `at`.
  - **53p, the mark** (pushed: the client `ntlwovor`, linlog
    `txzqskkz`):
    - the mark, the dictionary line in four places of linlog, the
      client's hover and focus card, lapis as `--color-logo`;
    - `/rocq-linlog/` forwards from the client.
  - **The client's CI.** It had failed since 2026-11-08 at the check
    job's 60 minutes, while building Biome from source: the channel
    release has no cache.nixos.org build of it, and Cachix takes no
    third-party builds.
    - 53n raised the job to 180 minutes (`qrmxktrk`, pushed), with the
      reason in the client's `ci.md`. The first passing run saves
      Biome to the Actions cache.
    - The site deploys when that run passes; until then
      `deduxit.github.io` serves the build of 2026-11-08.
- 2026-11-09, 04:45: **53s started**: the crates, the command and the
  library renamed `deduxit`, by the brief `/tmp/linlog-handoff/start-53s.md`.
  Decided for it:
  - **The licence header becomes `deduxit © …`** in all three
    repositories, each as a commit of its own with its conventions
    check. A header names the project; 53r had kept the old one for
    now.
  - **The final "renamed" crates live in the workspace**
    (`compat/linlog/`, `compat/linlog-cli/`, or as the session finds
    clearest). The precedent is gitoxide's `git-repository` 0.35.0: a
    re-export, and a `linlog` binary that runs `deduxit`'s command and
    says so once on standard error.
  - **The module split is decided from the code**, with what `ordinary`
    and `lambda` already share at the root. The target sets must equal
    47's on every counter.
- 2026-11-09, 07:50: **pushes and `gh` calls while unattended.**
  - **Why:** a raw `jj git push` of the placeholder site waited about
    two hours at the repository's permission prompt (`ask` on
    `jj git push`), and the sessions waiting on it sat idle.
  - **Pushes:** `plan/push-main.sh` gains `--placeholder` for the old
    organisation's redirect site, beside `--client` and `--rocq`. Every
    push goes through the script, the route CLAUDE.md names.
  - **The release tags:** they go through `gh api`, which the settings
    ask about each time; that guard stays as it is. The planning session
    makes them in a background agent, so that their prompts wait for
    the author without stopping the night's other work.
- 2026-11-09, 08:03: **unattended again**, under the same rules as at
  02:12. The keys were unlocked afresh at 08:02, so they hold until
  about 20:00; the warming loop runs.
- 2026-11-09, 08:10: **the planning session is renamed
  `deduxit-orchestrator`** (the author, with `/rename`). The running
  sessions (53s, 53n, 53p, 53m) were told. `plan/handoff.md` names the
  new name. Briefs and goals written from now on send to it; finished
  prompts keep the old one as history.
- 2026-11-09, 08:30: **decided for the client's CI.** Biome is built
  without its own test suite (`doCheck = false`) where the client's
  flake takes it for treefmt. A comment gives the reason and when to
  drop the override; later.md keeps the follow-up.
  - **Why:** CI's check job keeps dying with exit 143 at about 48
    minutes, below the raised limit. That is the runner killing it,
    most likely for memory, while it builds Biome's test binary from
    source. The locked channel release has no cache.nixos.org build of
    Biome.
  - **What it costs:** those tests are nixpkgs' tests of a third-party
    tool; none of the project's checks change.
  - **Not available:** the job log. Every `gh` command asks the author,
    who is away.
- 2026-11-09, 10:00: **53s reviewed and pushed. The project is
  `deduxit`** in linlog (`tumwnprv`), the Rocq library (`rqtyouoz`) and
  the client (`uqpnuosq`).
  - **What it built:**
    - the packages `deduxit`, `deduxit-cli` (binary `deduxit`),
      `deduxit-web` and `deduxit-bench`;
    - the linear suite under `deduxit::linear`. At the root stay
      errors, limits, settings, export and wire, what `ordinary` and
      `lambda` share;
    - `--kernel deduxit` on `rocq-deduxit`;
    - `compat/linlog` and `compat/linlog-cli` 0.3.0, which point to the
      new crates;
    - the `deduxit ©` headers in all three repositories.
  - **Its checks:**
    - the gate and `nix flake check`;
    - the target sets equal 47's on every counter;
    - its reviewer's three findings, all dated records renamed by
      mistake, restored.
  - **The planning session's probes:**
    - `deduxit prove` works;
    - a file holding the old `"linlog"` key checks;
    - new output writes `"deduxit"`;
    - the old `linlog` binary gives its one notice, then runs the
      command.
  - **Decided** (its departures, accepted):
    - user-facing values renamed beyond the kernel (the outcome key,
      the Typst layout and net look values, the harness's tool
      names), with serde aliases for the old ones;
    - the release workflow's crate list left to 53b, so that the old
      crates are published once, not at every version;
    - `install.yml` skips `deduxit-cli` until crates.io has it.
  - **Running:** the rename audit (a fresh agent) over all four
    repositories, the public metadata and the live sites.
- 2026-11-09, 10:20: **the rename audit is done; 53b started.**
  - **The audit:** a fresh-context agent over all four repositories, the
    public metadata and the live sites (`plan/notes/rename-audit.md`).
    It found 37 findings: 22 to fix before the release, 7 at it and 8
    suggestions.
    - The code, rustdoc, help, guide, Cargo fields, CITATION,
      workflows and the client's and library's sources are clean.
    - What is left: the live site (it deploys when the client's CI
      passes), the GitHub descriptions, a curly-quoted dictionary line
      in the rustdoc, the placeholder's README and deep links, and
      prose in plan/ and the rules.
  - **53b** fixes the findings first, then prepares 0.3.0.
  - **A background agent** sets the four repositories' descriptions,
    homepages and topics through `gh`; its prompts wait for the author.
- 2026-11-09, 10:55: **53n reviewed; its report is pushed** (tutvylqr).
  - Every address moved to deduxit in the four repositories.
  - The client's CI is fixed: Biome is built without its tests (its
    test links ran the 16 GB runner out of memory), and the check job
    has 180 minutes.
  - The site deployed at 08:52 GMT, serving the new mark at `/logo/`;
    the planning session fetched it.
  - Its departures, accepted:
    - the opam submission's addresses moved too;
    - the placeholder was worked on in place;
    - the CI fixes and their later.md entry went beyond the addresses.
- 2026-11-09, 11:05: **53p reviewed; the mark is live.**
  - Its live check:
    - deduxit.github.io serves "deduxit", with the new og image;
    - `/logo/wordmark-light.svg` is the macron mark with lapis rects
      and no lollipop path;
    - README's pictures answer 200;
    - the header's dictionary card opens on hover, focus and tap.
  - Its departures, accepted:
    - the colour exemption (decided at 02:40);
    - the line in the crate docs' second paragraph;
    - SKILL.md without the line (its budget is full; reference.md
      carries it);
    - the mark as a `<button>`.
  - Overtaken since: its forward covered only `/rocq-linlog/` itself;
    53b has since added the deep links (wplzznrm).
- 2026-11-09, 11:40: **53b reviewed and pushed; 0.3.0 is ready to
  tag.**
  - **The commits to tag:**
    - `rocq-deduxit` 66905bcc (tymnvlzv), message "rocq-deduxit 0.3.0";
    - `deduxit` 8e2bbb18 (rqtnpvqz), message "deduxit 0.3.0".
  - **The audit's findings** are fixed, handed on (the GitHub
    descriptions, the profile README) or left with reasons.
  - **The release workflow** publishes `deduxit` and `deduxit-cli` by
    the first-publish token, then `linlog` and `linlog-cli` 0.3.0 once
    through Trusted Publishing.
  - **The checks:** the dry run (`cargo package --locked` of the four
    crates) passed, and so did the gate and both flake checks. Its
    reviewer's four findings are fixed.
  - **The planning session's checks:** the workflow's version check on
    the head, and the publish job's logic.
  - **The tags are not made.** Claude Code's auto-mode classifier refused
    to start the agent that would make them ("Create Public Surface"),
    and the planning session did not work around it.
    - Prepared instead in `~/Projects/own/deduxit-release-0.3.0/`: both
      tag objects signed with the author's key at 09:32:50 UTC (gpg
      verifies both), and `tag.sh`, which checks both commits are main
      and makes each tag object and its ref through `gh api`,
      rocq-deduxit first.
    - Also there: `profile.sh`, which creates `deduxit/.github` with
      the profile README.
    - **The author's step:** run `bash
      ~/Projects/own/deduxit-release-0.3.0/tag.sh`, then approve the
      publish job; optionally run `profile.sh`.
  - **Also pending:** the GitHub descriptions and topics, in a
    background agent whose `gh` prompts wait for the author. The rest
    of the author's checklist is in `plan/notes/release-0.3.0.md`.
- 2026-11-09, 12:00: **after 53.**
  - **The client's lock** moved to 0.3.0's release commit (8e2bbb18,
    with rocq-deduxit 66905bcc). Its flake check passed; pushed as
    vpkkppkk.
  - **Step 54's prompt is finished** ("What steps 47 to 53 left you",
    and the sessions 54a and 54b).
  - **54a started:** the LJT engine in `deduxit::ordinary`, its proofs
    checked as LJ, with the panel.
  - **0.4.0's steps go on while 0.3.0 waits** for the author's tag
    command and the publish approval.
- 2026-11-09, 12:15: **the GitHub descriptions, homepages and topics
  are set** (B16–B19), the gh calls approved.
  - `deduxit/deduxit` gained the topics logic, intuitionistic-logic,
    classical-logic and lambda-calculus.
  - `deduxit/deduxit.github.io` gained logic.
  - The placeholder now says "Moved: linlog is now deduxit, at
    deduxit.github.io".
- 2026-11-09, 12:30: **0.3.0 tagged** (the author asked the planning
  session to run `tag.sh`). Both tags are annotated, signed with the
  author's key, and verified valid by GitHub:
  - `rocq-deduxit` `v0.3.0` → 66905bcc (tag object 2cb9dd2b);
  - `deduxit` `v0.3.0` → 8e2bbb18 (tag object 3b2dd37d).
  - **The release workflows are running.** deduxit's publish job waits
    for the author's approval in the environment `crates-io`.
  - **Two snags, both handled:**
    - `tag.sh` first required each release commit to be main, and
      deduxit's main had moved ahead with plan commits. It now accepts
      a commit in main's history (GitHub's compare API).
    - A rerun made one more, unreferenced tag object for rocq-deduxit,
      because the public API still served the new ref as 404 from its
      cache. Creating the ref was refused ("already exists"), so the
      real tag is untouched.
- 2026-11-09, 11:10: **rocq-deduxit 0.3.0 is released** (its workflow
  succeeded).
  - **The opam submission is filled in** (`~/Projects/own/rocq-opam`,
    change mmsqlyzk, 4d70b1e7):
    - the archive's SHA-512 computed here equals the release notes'
      (1f84f7d2…);
    - the `date:2026-11-09` tag is in place;
    - `opam lint --check-upstream` passed.
  - **Still to run before the author's pull request:** the installs per
    Rocq version (`scripts/opam-install.sh 9.0.1 9.1.1 9.2.0 9.3.0`,
    about an hour). They are deferred past the author's stop at 11:30.
  - **deduxit's release workflow** still runs, its publish job waiting
    for the author.
- 2026-11-09, 12:20: **0.3.0 is published** (the author approved the
  publish job).
  - **Published:**
    - on crates.io, `deduxit`, `deduxit-cli`, `linlog` and `linlog-cli`
      0.3.0, all naming `github.com/deduxit/deduxit`;
    - the GitHub release v0.3.0, with 15 assets;
    - docs.rs for `deduxit` 0.3.0;
    - Zenodo: both new version records sit under their concept DOIs
      ("deduxit v0.3.0" under 10.5281/zenodo.23448588, "rocq-deduxit
      v0.3.0" under 10.5281/zenodo.23899109), so the author's Zenodo
      check is answered.
  - **Left to the author:**
    - Trusted Publishing for `deduxit` and `deduxit-cli`;
    - deleting the secret `CRATES_IO_FIRST_PUBLISH_TOKEN` and revoking
      the token;
    - the opam pull request, after the planning session's installs per
      Rocq version.
  - **The author renamed the checkout** to `~/Projects/own/deduxit`.
    - The two live jj workspaces' links (`.jj/repo`, `.git`) were
      repointed;
    - the future prompts and the handoff name the new path;
    - the planning session's memory was copied to the project's new
      memory directory.
  - **The resume waits** for the review of the Claude Code setup that
    the author asked for first.
- 2026-11-09, 12:30: **the author's release acts are done.**
  - Trusted Publishing is set for `deduxit` and `deduxit-cli` ("require
    trusted publishing" recommended).
  - The secret `CRATES_IO_FIRST_PUBLISH_TOKEN` is deleted and the token
    revoked.
  - **Left:** the opam pull request. The planning session runs the
    installs per Rocq version after the setup review, then hands the
    author the prepared commands.
- 2026-11-09, 12:40: **the opam submission waits** (the author: "Let's
  wait with OPAM until we have more features").
  - `rocq-deduxit.0.3.0` stays prepared and unsent in
    `~/Projects/own/rocq-opam` (mmsqlyzk, filled in and linted).
  - The installs per Rocq version are not run now.
  - When the author decides to submit, the submission is redone for the
    release current then: its checksum and date, the installs, the pull
    request.
- 2026-11-09, 12:55: **the author on the docs' wording.**
  - The dictionary line now sits directly after each title with no
    lead-in ("The name is Latin for" and the like): the manual's
    introduction, the crate docs (their first paragraph), the guide's
    reference. README and the compat READMEs had it so already.
  - The history note now reads "It began as linlog, a linear logic
    library (up to 0.2.0), and is growing to take in more calculi."
  - From 0.4.0 no logic is singled out ("linear logic first" goes) and
    the name linlog is phased out except in that note, the compat
    crates, the changelog's past and the reports. This is written into
    `plan/59-release-0.4.0.md`.
- 2026-11-09, 13:15: **the author's standing instruction for every text
  a person reads** (comments, docs, README, the page's teaching), saved
  as `.claude/rules/writing.md` (loaded in every session) with a pointer
  in CLAUDE.md:
  - concise, plain language;
  - self-contained (no reference to how the project is made, except the
    AI disclaimer, `plan/` and the status chapter);
  - written for someone using the library, the command or the page,
    the education plugin's skills as references, and an API change that
    would serve users asked of the author with a recommendation;
  - free of the patterns from Wikipedia's "Signs of AI writing" that
    make text harder to follow.

  The rework of the existing text is step 54w (`plan/54w-text.md`): a
  usability review first, the client and the Rocq library beside 54,
  the rest after 54b.
- 2026-11-09, 13:25: **the author asked for hover hints on the page's
  rule labels** (full name, the rule's form, one plain sentence). They go
  to 54w-a, the web client's text session, in the page's own
  keyword-and-sentence pattern, with no change to the library.
- 2026-11-09, 13:40: **54w-b reviewed and pushed: the Rocq library's text
  is rewritten** (rocq-deduxit qlxkqlrx; the report okpzqxmt).
  - **What changed:**
    - the README now leads with its two tasks, checking a certificate
      and proving with the library;
    - the opam description and every comment of theories/, tests/ and
      bridges/ are rewritten;
    - the library has a copy of the writing rule.
  - **Wrong claims fixed along the way:** an exponential's interval, a
    file list, "shares no name", and "rule by rule".
  - **The checks:**
    - no definition, theorem or proof changed (its two comparators, and
      the planning session's own: 34 `.v` files identical with comments
      stripped);
    - its flake check passed.
  - **Departures, accepted:**
    - README gained the AI disclaimer;
    - the scripts' and modules' comments were left for later;
    - CITATION's abstract was left as 0.3.0's record.
- 2026-11-09, 14:05: **54w-r's usability review is done**
  (`plan/notes/usability.md`, pushed).
  - Its reviewer reran its 43 command examples and its library program.
  - **Waiting for the author:** 26 questions, each with a
    recommendation, in its section 6:
    - Q1–Q11 (Q12 added after 54b): the library and the command;
    - W1–W15: the page.

    They are changes to an API, a flag or the page's behaviour, so the
    standing rule says the author decides them.
  - **Until the author answers:**
    - the text sessions fix wrong facts and rewrite text, and change no
      behaviour;
    - 54w-a (the page's text and the rule hints) starts now;
    - the accepted changes get a session of their own after the
      answers.
  - **Wrong facts the review found,** fixed by the text sessions without
    waiting:
    - the crate docs' recipe that claims to "decide what the command
      decides" (it answers unknown where the command refutes);
    - the manual's `opam install rocq-deduxit`, since the package is not
      in opam;
    - `introduction.md:66` on the other provers and the growing
      families.
- 2026-11-09, 14:50: **54w-a reviewed and pushed: the page's text and
  the rule hints** (client qyxnytmo; the report slrutwyo).
  - **The text:**
    - refusals, verdicts and hints end with what to do next;
    - lesson 1 introduces the goal, the dual and the axiom before its
      worked proof;
    - jargon is gone ("context", "rung", "grafted"), and the logic mark
      is "Logic".
  - **The hints:** every rule label (the popover, the drawing, Learn's
    steps) has one, with its full name, its drawn form and one
    sentence, for the linear rules, LK, LJ, Mix, weakening and Lambek.
    It opens on hover, focus and tap, and a unit test holds every label
    to having one.
  - **The checks:** its flake check passed (579 unit, 151 e2e); its
    reviewer's eight findings were fixed or kept as departures.
  - **Departures, accepted:**
    - the dialog's screen-reader group names stay;
    - the prediction buttons have no tap hint, since a tap predicts;
    - the lessons' order is W13, so unchanged.
- 2026-11-09, 15:00: **54a reviewed and pushed: intuitionistic and
  minimal logic are decided by LJT** (`ordinary::ljt::decide`, swyyyllw).
  - **What it is:** Dyckhoff's G4ip, terminating, within the work,
    stop and memory bounds, on a stack of its own. Each proof becomes
    an LJ derivation that the checker validates, now with Gentzen's cut
    (a departure, accepted at the pause).
  - **Its prunes** (the second premise first, the goal order, failure
    subsumption) were needed to match the embedding on ILTP. With them
    it agrees on all 394 verdicts the embedding gives at 2 s.
  - **Two panel rounds** (Fable's argument, Opus's counterexamples on
    about 14 million sequents with Kripke models and its own G3,
    Sonnet's integers) left no refutation standing. The findings were
    fixed: memory 1.8 times the bound, then 1.1; an exponential walk of
    shared formulas.
  - **The planning session's probe:** eleven textbook formulas in both
    logics agree with their known answers. One expectation was the
    planning session's mistake: `⊢ ¬¬(¬¬a → a)` is not minimally valid,
    and a two-world model shows it.
  - **The target sets** equal 47's, and the gate and flake check
    passed.
  - **Not yet the command's default:** that is 54b.
- 2026-11-09, 15:50: **54w-e2 reviewed and pushed: the comments of the
  proof search and the proof nets** (59 files; the report xmwowxtu).
  - **The text:** every doc opens with what the item does for its
    caller; each search or net term is said at its first use in a
    file; 19 new doc examples, run by the doc tests.
  - **Wrong claims fixed:** about 60, each checked against the code and
    listed in the report.
  - **The checks:** no code changed but the crate's usual doc-test
    fences (its own stripped comparison, and mine); the gate and the
    flake check passed; its reviewer's finding (`!A` gives zero, not
    "nothing below zero") was fixed.
  - **Handed on:**
    - `NetError::Placement`'s text for `Uncut` ("above every cut
      link") is wrong, and the proof-net verdict's Display text: to
      54w-d, with the command's messages;
    - the test name `the_review_s_witnesses` (search/essential.rs)
      refers to a review: to the root session, 54w-e5, as a rename;
    - `sequents/fmt.rs`'s `walk` example fails the doc tests without
      default features: to 54w-e1, whose file it is;
    - `core-focus.md` said the generator reports the most derelictions
      on one branch; it sums every branch. Fixed by the planning
      session (ooukzvsu).
- 2026-11-09, 15:55: **The author: "Please stop after the current
  steps finish."** 54b and 54w-e1 run to their finals and are reviewed
  and pushed; no new session starts until the author says go. Next on
  go: 54w-c beside 54w-d, then 54w-e3 onward.
- 2026-11-09, 16:15: **54w-e1 reviewed and pushed: the comments of the
  sequents, the parser, the forest and proofs** (43 files, the checker
  included; the report ovwvnmln).
  - **The text:** about 7 200 comment lines rewritten; new examples for
    `Mode`, `Fragment`, `Sequent::parse_within`, `IllSequent` (named as
    the way to read intuitionistic input), `CheckError`,
    `ViewOptions`, `Derivation`, `derivation_size`, `cut::eliminate`
    and the shortest interactive session.
  - **Wrong claims fixed:** about 40, in every module (the report lists
    them); its reviewer's finding on `IllSequent`'s doc was fixed.
  - **The checks:** no code changed but eight doc-test fences, one of
    them the fix of `walk`'s example without default features (its own
    stripped comparison, and mine); the doc tests pass with every
    feature and with none; the gate and the flake check passed.
  - **Handed on:**
    - the Display text of `ShapeError`, `CheckError`, `StepError`,
      canonical and replay errors: to 54w-d;
    - two test names that say "first implementation": to the root
      session, with `the_review_s_witnesses`;
    - `core-sequents.md` said no engine takes the quantifier bit; the
      focused engines do. Fixed by the planning session (xyxwqnow);
    - a possible fault in `Sequent::join_first_order` for a table with
      binders and no atoms, which only JSON may reach: recorded in
      `plan/later.md` to confirm (uyusoupk).
- 2026-11-09, 17:20: **54b reviewed and pushed: LJT is the default for
  intuitionistic and minimal logic** (18 commits, tnunknxk to
  qwrxkpqs).
  - **What changed:** `ordinary::Method` and `Options::method`; the
    command's `--method embedding|ljt` (key `ordinary.method`), with
    `--translation` or `--linear` alone choosing the embedding. The
    default runs LJT and gives way to the embedding where a bound other
    than the time limit stops it. `ordinary::Outcome`'s fields became
    `search` (a break for 0.4.0, in the changelog).
  - **The measurement** (two timed runs, ILTP's 274 problems at 2 s,
    both logics): decided per logic, the embedding 188, LJT 200, the
    default 202; no verdict differs; the default is never slower than
    the embedding by more than 20 % and 0.5 ms. LJT alone loses
    SYJ201+1.004 and .005 (derivations past 64 MiB), which is why the
    default gives way rather than being LJT alone (a departure,
    accepted: D19 asks that the default win).
  - **The panel and the reviewer:** one refutation (LJT polled the stop
    too rarely: 11.8 s past a 1 s limit on a chain of 100 000
    implications), fixed; the rest no refutation; four false texts
    fixed.
  - **The ratchet:** ordinary-pigeons rose to +3.46 % over its ceiling
    in the flake's build, all of it in glibc's allocator after a
    harness-only commit, every deduxit function equal or lower, and
    pinned time 0.985 of main's. The planning session decided to raise
    the ceiling (nkttvuln), as bench.md asks for a move of the
    allocator with the code the same.
  - **The planning session's probe**, the release build: twelve
    textbook formulas in each logic give their known answers (excluded
    middle, Peirce, double negation, ex falso, disjunctive syllogism,
    contraposition both ways, De Morgan both ways); `--method`,
    `--translation` and the refusals behave as documented; a chain of
    100 000 implications ends "unknown" at `--timeout 1s`; SYJ201+1.004
    is valid by the default and by the embedding, and LJT alone refuses
    it at the derivation limit with a message naming the flags.
  - **For the author:** Q12 in `plan/notes/usability.md` (one JSON
    shape for ordinary logic); `check` reading LJ derivations and the
    verdict line saying that LJT gave way are in `plan/later.md`.
- 2026-11-09, 17:20: **Paused after 54b and 54w-e1**, as the author
  asked. Next on go: 54w-c beside 54w-d, then 54w-e3 onward (goal
  template `/tmp/linlog-handoff/goal-54w-e1.txt`); the author's answers
  to Q1–Q12 and W1–W15 wait.
- 2026-11-09, 17:30: **The author accepted every recommendation of the
  usability review** (`plan/notes/usability.md` §6): Q1–Q12, W1–W3 and
  W5–W15.
  - **Additive, any release:** Q1 (the command's stop in one call), Q2
    (`Display` for terms, `to_string` for each export), Q3 (`Outcome`
    readable), Q4 (errors that name the formula), Q6 (hints on errors,
    `tex` for `latex`), Q8 (refutations by side, `-a` named), Q9
    (`interact` lists its rules, warns at a lost split), Q10 (a short
    `-h`), Q11's flake app.
  - **For 0.4.0, breaking:** Q5 (`ordinary::decide(&s, &options)` beside
    `decide_within`) and Q12 (one JSON shape for ordinary logic).
  - **The page:** W1, W2, W3, W5, W6, W7, W8, W9, W10, W14, W15.
  - **Kept as they are, with their text:** Q7, W11, W12, W13.
  - **Next:** plan the sessions for these on go, beside 54w-c, 54w-d
    and 54w-e3 onward, so that no two edit one file: the command's
    messages (Q6, Q8, Q9, Q10) belong with or after 54w-d, and the
    library's items (Q1–Q4) before the docs that show them.
- 2026-11-09, 17:45: **The accepted changes allocated** (the author:
  "Allocate the plans accordingly … but don't start any new steps").
  - **New step 54u** (`plan/54u-usability.md`), five sessions: 54u-a the
    library (Q1–Q4), 54u-b the command (Q6, Q8, Q9, Q10), 54u-c the
    page's prover (W1, W2, W3, W9, W10, W15), 54u-d the page's Learn,
    Practice and Export (W5–W8, W11–W14), 54u-e `nix run
    …#check-certificate` (Q11's first half).
  - **Step 55** gains a first session: ordinary logic in one call (Q5)
    and one JSON shape (Q12), with `check` reading the ordinary outcome
    and the bindings following, so that the countermodel joins the new
    shape at one wire level.
  - **Step 54w:** 54w-c waits for 54u-a, 54u-b and 54u-e; 54w-d for
    54u-b (and takes the error texts 54w-e1 and 54w-e2 handed on);
    54w-e3 to e5 for 54u-a; 54w-e6 (lltp, mist, families) may start on
    go. 54w-e5 renames the test names that refer to how the code was
    made.
  - **Step 59** lists the breaks and the additions; **`plan/later.md`**
    holds Q11's second half (the default kernel) with the opam
    submission.
  - **On go:** 54u-a, 54u-b, 54u-c and 54u-e, at most four step
    sessions at once; nothing starts before.
- 2026-11-09, 18:10: **Engines against the state of the art** (the
  author asked whether the engines follow the most efficient algorithms
  known, then: "Go with what you recommend", and "IntuitR would also be
  nice to have").
  - **The linear engines** (focusing with a memo, the focused inverse
    method, proof nets) use the methods the literature recommends and
    lead every other linear logic prover by measurement; no change.
  - **New step 54s** (`plan/54s-sat-engines.md`), before step 55's
    model session: intuitionistic and minimal logic by intuitR's
    algorithm (Claessen and Rosén 2015, Fiorentini 2021), whose Kripke
    models step 55 then takes; classical logic by CDCL with LRAT proofs
    checked by deduxit's own checker (the author lifted step 46's "not
    a SAT solver" for a checked engine); the defaults by measurement;
    intuitR and intuit run beside deduxit in the comparison. The SAT
    solvers available in Rust are researched first
    (`plan/notes/research/sat-rust.md`).
  - **Step 70** keeps teaching scale for the method it shows and reuses
    54s's LRAT checker. **Step 55** takes its models from 54s's search
    where 54s is the default, else from LJT's failed search (Pinto and
    Dyckhoff 1995).
  - **Coverability:** ICover, BFC and FastForward to run beside the
    Horn engine on qcover's suite, then QCover's pruning if they win:
    `plan/later.md`, after step 57.
  - **On go:** 54s-a, 54u-a, 54u-b and 54u-c; 54u-e when a slot frees.
- 2026-11-09, 18:55: **SAT solvers in Rust researched**
  (`plan/notes/research/sat-rust.md`, the author's request).
  - **The choice for both of 54s's engines: `batsat` 0.6.0**, used
    directly behind a small trait of deduxit's own. It is MIT and pure
    Rust, and has MiniSat's incremental calls, which intuit and intuitR
    are built on. A stop is polled at every decision, and its wasm build
    has no imports. Not `rustsat-batsat`, which reads a clock per solve
    and has no stop.
  - **Classical proofs:** a DRUP proof recorded from batsat's clause
    callbacks, checked by deduxit's own RUP checker (the usual practice:
    Lean, ACL2, cake_lpr); LRAT hints by the checker, or a small fork.
  - **Excluded by licence:** splr, pindakaas (MPL-2.0), otter_sat
    (AGPL), saguaro (GPL); C and C++ solvers do not build for the page.
  - **Fallbacks:** a fork of varisat (no stop today), or a CDCL of
    deduxit's own. CaDiCaL as a native tier is in `plan/later.md`.
- 2026-11-13, 23:10: **Models, jj and housekeeping reviewed** (the
  author, in a session that is not the planning session).
  - **Models:** re-evaluated after Claude Fable 5.2's release. The table
    of 2026-11-13 under "Why these models and efforts" replaces that of
    2026-10-18.
    - The planning session and the step sessions stay on Opus 5.5 at
      `high`.
    - Fable 5.2 at `high` runs the design sessions, 66's Rocq proof and
      the panel's argument.
    - `fresh-reviewer` runs on Fable 5.2 at `medium`, and on Opus for a
      session on Fable.
    - `.claude/settings.json` pins `fable` and `opus` and makes Sonnet
      5.5 the default for a sub-agent that names no model.
    - A review by `fresh-reviewer` on Fable 5.2 found three false claims,
      fixed before the commit (`qxqzqtqx`).
  - **The handoff** is brought up to date for a new planning session
    (`nyyootso`). Both are pushed: the first after `nix flake check`,
    the second, a plan file alone, after the text checks.
  - **jj:** each step session now starts in a jj workspace of its own.
    `plan/start-session.sh` passes `--worktree` at the start and at a
    resume, and the WorktreeCreate hook makes `../deduxit-wt-WT`.
    - Probed with Claude Code 2.1.321 and jj 0.47.1: the session starts
      there with no prompt. A resume without the flag comes back in the
      shared checkout; with it, the session returns to its workspace.
    - Claude Code now refuses a session's edits in the shared checkout.
    - The hook's `prune` finds workspaces by the root jj records (it
      forgot a nested one before), never takes a step session's, and
      forgets none whose directory is missing.
    - A `fresh-reviewer` on Fable 5.2 found the last two, fixed and
      pinned in `modules/claude-worktree-hook-test.py`.
  - **Housekeeping** (the author: "regularly clean up the repo"):
    `plan/housekeeping.py` lists what may go, and `plan/handoff.md`
    ("Housekeeping") says when to run it and what to do.
    - **First pass:** nine forgotten workspaces beside the checkout were
      removed (`../linlog-step41b-*`, `../linlog-step54a`,
      `../rocq-linlog-53b` to `-54w-b`, about 330 MB). Each file's
      content was found in its repository's git objects by its blob
      hash, apart from three kinds:
      - Rocq's build output;
      - 41b's scratch witness of the shared-premise rename, which
        `reports/41-cut.md` records;
      - an older form of `core/tests/iltp.rs`.
    - **For the author:** the 13 `../linlog-step*-screenshots`
      directories (about 140 MB), which reports 38 to 43 cite as their
      review evidence.
    - **Kept for the planning session:** the probes `ulktsrrq` and
      `zyqyunxy`.
- 2026-11-13, 23:40: **The orchestration checked for the Claude app** (the
  author starts the planning session there).
  - **Probed from a session in the app:**
    - `plan/start-session.sh` started a background session in its own jj
      workspace;
    - that session's `SendMessage` reached the app session by name;
    - `notify_when_idle` brought its idle notice back;
    - a one-shot `CronCreate` fired on time while the app session was
      idle.
  - **What differs:** the step sessions run on the CLI's sign-in, and the
    app session on the app's. `claude auth status` is now one of the
    checks at a planner's start; the CLI's sign-in lapses on 2026-11-15
    at 02:47 unless renewed.
  - **The app now archives sessions idle for 7 days** (the author's
    setting; this day's cleanup archived the earlier ones). The
    `WorktreeRemove` hook therefore keeps every `wt-step-` workspace,
    pinned by a case of the hook's test.
  - `plan/handoff.md` has the app's way to start the planner and a
    section "In the Claude app".
- 2026-11-14, 00:30: **Step sessions now run as sessions in the Claude
  app.** The author uninstalled the Claude Code CLI (`claude` and
  `claude2`) and chose app sessions only.
  - **Sources:** the docs (desktop "Work across sessions", agents,
    claude-projects, goal, cross-session-messaging, scheduled-tasks). Two
    probes, Haiku sessions at `low` started from an app session with
    `start_session`, showed:
    - a session started with `use_worktree` goes through the WorktreeCreate
      hook into a jj workspace;
    - its name follows `branch_name` (`step-probe` gave
      `wt-step-probe-b8ff7e`);
    - a `/goal` in the start prompt is plain text, since the app puts the
      background first;
    - archiving a session left its workspace in place.
  - **Not adopted:** Projects run threads in the cloud, where the
    repository's hooks and permission rules don't apply. The docs send
    "work where every task needs your machine" to local sessions.
  - **What changed:**
    - `plan/start-session.sh` is gone.
    - `plan/handoff.md` ("How a step runs" item 3, "Sessions in the Claude
      app", "Mechanisms"), `.claude/rules/claude-infra.md`, the
      `graceful-stop` skill, `plan/conduct.md` and CLAUDE.md describe app
      sessions.
    - `plan/housekeeping.py` no longer calls `claude`. It crashed without
      it.
  - **What the author should know:**
    - The planner can start a session only in a turn the author started,
      or in the chain of "session finished" turns after it.
    - A message or a cron ends that chain. The next piece then waits for
      the author's go, or for a click on a card.
    - Fable sessions are switched after start, which may ask the author.
- 2026-11-14: **A new planning session started in the Claude app**
  (`deduxit-orchestrator`, Opus 5.5 at `high`), from `plan/handoff.md`.
  - **Where things stood:** nothing running, no step session open, no
    unit; every repository's `main` pushed, with only the default
    workspaces.
  - **Housekeeping:** the review probes `ulktsrrq` (2026-10-23) and
    `zyqyunxy` (2026-10-30) abandoned, as the handoff calls them probes
    (operation 3589b1277952). `uworquvp` reaches a week on 2026-11-15.
  - **The keys** are unlocked; the warm loop `step-gpg-warm` runs.
  - **The briefs for the go** are written in `/tmp/linlog-handoff/`:
    `start-common-54.md` (the rules the sessions share, cores 4-15 split
    three each, cores 2-3 kept free), `start-54s-a.md`, `start-54u-a.md`,
    `start-54u-b.md`, `start-54u-c.md` and `start-54u-e.md`.
  - **Waiting for the author's go**, and whether they will be present.
- 2026-11-14: **The author's go, unattended** ("Go, unattended"). Decided
  by research and current idiom, each decision with its reason here;
  tags, publication, the night baseline and `gh` administration stay
  the author's. Started in the Claude app, each on Opus 5.5 at `high`
  in a jj workspace of its own, by the briefs of the entry above:
  - 54s-a, the SAT-based intuitionistic engine (`local_e3fd349f`, cores
    4-6, the panel);
  - 54u-a, the library's additions Q1-Q4 (`local_f3cc8f3d`, cores 7-9);
  - 54u-b, the command's Q6, Q8, Q9, Q10 (`local_3d2fb744`, cores 10-12);
  - 54u-c, the page's prover W1-W3, W9, W10, W15 (`local_18e9ad6c`,
    cores 13-15, in the client).

  Next, from the chain of their finish notes: 54u-e when a slot frees,
  54s-b after 54s-a's dependency, 54u-d after 54u-c.
- 2026-11-14: **Review of sessions 54s-a, 54u-a, 54u-b and 54u-c**
  (each Opus 5.5 at `high`, all four finished in one chain of notes).
  - **Stacked onto main** in the order 54u-a, 54s-a, 54u-b, 54u-c.
    - 54u-b's first change met 54u-a's in `cli/src/prove.rs`: one import
      list, resolved as the union without `Phase`, which 54u-a's
      `Settings::stop` made unused there.
    - `plan/reports/54u-usability.md` kept every section (54u-a, 54u-b,
      54u-c, one header).
    - The behaviour lock needed no second blessing: 54u-a left it
      unchanged.
  - **Checks at the stacked head** (`nutyxspz`):
    - the gate passed (capped, cores 4-9);
    - the ratchet named misses moved on `search-qbf-20-2`,
      `search-chain-128` and `check-qbf-20-2`, a question for their
      pinned time, not a failure;
    - `nix flake check` under the machine lock: "all checks passed!".
  - **My own probes** on the built command:
    - `deduxit "A |- A"` tips `deduxit prove "A |- A"`;
    - `prove 'a -> b |- a'` says to write `-o` or add `--logic classical`;
    - `prove 'a, b |- a'` says "b on the left has no b on the right to
      meet in an axiom", with the `-a` note;
    - `prove -h` is 85 lines against `--help`'s 456, and ends with
      "--help shows every option.";
    - in 54s-a's `decide`, "valid" passes `Derivation::check` and
      "not valid" passes `Model::refutes` before either is returned, so
      the search and read-back stay untrusted.
  - **A fix of my own** (`smoovulz`): `cargo test -p deduxit
    --no-default-features` did not build since 2026-11-08 (54s-a
    reported it). The lambda tests, and two focused-engine helpers only
    parsing tests call, were `cfg(test)` alone; they now need `parse`.
    No check runs that build: the gate's `cargo hack` runs `check`.
  - **Departures marked by the sessions, each accepted:**
    - 54s-a: the ILTP test reads LJT's recorded 2 s verdicts
      (`core/tests/iltp/ljt.csv`), since LJT over ILTP did not finish in
      30 minutes; the target set was run on cores 4-5 (the counters do
      not depend on the core).
    - 54u-a: `Settings::stop` takes `Fn() -> Duration` and returns an
      `Fn`, not the design's `FnMut`, because the command's race shares
      the stop between threads (an `Fn` closure is `Sync` when its clock
      is). `Engine::Unknown` follows serde's `#[serde(other)]` pattern,
      an addition since `Engine` is `#[non_exhaustive]`.
    - 54u-b: the unquoted-sequent hint covers clap's "unexpected
      argument" too, the same mistake with a comma; `--test-period` and
      `--schedule` are hidden from `-h` with `--bias`; the batch's
      large-run flags are hidden as "the benchmark inputs".
    - 54u-c: W2 and W3 are tested end to end only, since neither has
      logic outside the page's components.
  - **For the author** (proposals in the reports, none built):
    - 54u-a: an `FnMut` clock for `Settings::stop`, keeping an unknown
      engine's name, rebuilding `Outcome::net` on read.
    - 54u-b: an exact `-a` note by a bounded affine search; the count
      equation's phrase in two-sided terms; `-h` still lists 21 Output
      flags.
    - 54u-c: an ordinary inner goal's "Not valid" sentence speaking of
      the goal; keeping a root search's verdict from Go back; screen
      readers' goal numbers.
  - **For 54s-c:** a settings file naming `sat` runs the embedding until
    the command has `--method sat`. **For the client:** its e2e tests
    may assert the old one-sided refutation phrase once it takes this
    library.
  - **Next, as cards for the author** (this chain began with a session's
    message, so the app refused to start them): 54s-b (cores 10-12),
    54u-e (cores 7-9) and 54u-d (cores 13-15, brief
    `/tmp/linlog-handoff/start-54u-d.md`), each based on `nutyxspz` or
    `main@origin`.
  - **Pushed:** `main` at `nutyxspz` (613110d4), the client's `main` at
    54u-c's `vqlplqsw` (e9331ea7), both signed by the push. The fix and
    this entry follow after their own flake check.
- 2026-11-14: **The machine's setup moved, and the next four sessions
  started** (the author's word, after the setup change).
  - **The setup change** (the author's, while I was idle): the
    version-control hooks are the machine's now (`claude-jj-guard`,
    `claude-jj-sign`, `claude-jj-worktree`, the dev-shell loader,
    `keys-warm`), so this repository's copies went (`qrwqzrtk`, and
    `kwovvnut`, `nswkrksr` in the client and the Rocq library). The
    client and the Rocq library moved to `../deduxit.github.io` and
    `../rocq-deduxit` (`rnortsuu`, `wxxpuxrx`, `sqmpzpzx`). The memory
    notes live in `~/.claude/memory/deduxit`.
  - **Checked before the push:** the new folders exist, and
    `plan/push-main.sh` and `flake.nix`'s comment name them;
    `nix flake check` in each of the three repositories at its setup
    commits, under the machine lock: "all checks passed!" in each.
    deduxit's two were pushed (`rnortsuu`, 42ebfaf4).
  - **The client's and the Rocq library's setup commits sat on old
    commits** (`vnxtqrox` of 2026-11-08 and `wtkykwzw`, both ancestors of
    their `main`), so the push refused to move `main` sideways. I rebased
    them onto `main` (`kwovvnut`, `wxxpuxrx`; `nswkrksr`, `sqmpzpzx`):
    - the hook files `main` had changed since, and their checks' modules,
      deleted, as the setup meant;
    - the client's `claude-infra.md` took the setup's line;
    - rocq-deduxit's CLAUDE.md kept `main`'s later wording (deduxit for
      linlog, the rules file `writing.md`) under the setup's changes, and
      its two stale folder names (`rocq-linlog` as the local directory,
      the checkout `../linlog`, also in `.claude/rules/rocq.md`) now name
      `rocq-deduxit` and `../deduxit`;
    - each rebased head flake-checked before its push (below).
  - **Briefs** in `/tmp/linlog-handoff/` moved to the new folder names;
    54u-d's client workspace is based on the client's `main@origin`.
  - **Started**, each on Opus 5.5 at `high` in a jj workspace of its own
    on `main` with the setup commits; the three cards of the review entry
    above were withdrawn for these starts:
    - 54s-b, classical logic by CDCL with checked proofs
      (`local_8bab76ad`, cores 10-12, the panel);
    - 54u-e, checking a certificate in one command (`local_87ba9c6c`,
      cores 7-9);
    - 54u-d, the page's Learn, Practice and Export (`local_37cc7f25`,
      cores 13-15, in the client);
    - 54w-d, the command's help, messages and errors (`local_83e37782`,
      cores 4-6), whose dependencies 54b and 54u-b are on `main`;
      chosen for the fourth slot over 54w-e3 and 54w-e5 because it is
      the larger piece on 0.4.0's path and its files are clear of the
      other three.
  - **Next:** 54w-e3 and 54w-e5 (after 54u-a, ready) and 54w-e6 as
    slots free; 54w-c after 54u-e; 54s-c after 54s-b.
- 2026-11-14: **Review of sessions 54u-e, 54w-d and 54u-d; the next three
  started.** The author's standing instruction (2026-11-14): review each
  session as its note arrives, and start the next pieces as soon as a
  slot frees.
  - **Stacked** onto `main`: 54u-e (`kvqyoyul` … `zvmzsrqt`), 54w-d on
    it (`twqqvqwm` … `kyyryyok`, no conflict; both touch the guide's
    `reference.md`), 54u-d's report on top (`llmypmxy`; both 54u
    reports appended to `54u-usability.md`, both sections kept, 54u-e's
    first).
  - **Checked at `llmypmxy`:** the gate passed (its note that the cache
    model's misses moved on `search-qbf-20-2`, `search-chain-128` and
    `check-qbf-20-2` is not a failure, as at 54u-b); `nix flake check`
    "all checks passed!".
  - **My probes:**
    - 54u-e's app on a certificate the command wrote: holds, exit 0; the
      same file with `Admitted`, and with an `Axiom` added: refused,
      exit 1, each saying why.
    - 54w-d's texts on the built binary: `--net`'s verdict, the
      intuitionistic count refutation by sides, an empty input's hint,
      FC6's refusal ("the rule ⅋ does not act on formula 1, A ⊗ B;
      `rules 0 1` lists the rules that do"), `prove -h`.
    - Found, older than this chain: `interact`'s `apply x 0 par` says
      `"x" is not a goal: invalid digit found in string`, Rust's parse
      error and no hint (`cli/src/interact/mod.rs`, `ordinary.rs`). A
      text fix for the next session that works in `cli/` (54s-c).
  - **Departures accepted:**
    - 54u-e refuses a certificate whose lemma rests on an axiom or is
      `Admitted`. The brief asked for exit 0 on a compile, but those
      compile silently, and a checker that passes them checks nothing.
    - 54u-d's share items are "This proof" and "The sequent" under
      "Share a link", to fit the 96-pixel label column.
  - **54u-d in the client**: `vmoymwou` … `runpsyxs` on the client's
    `main@origin`; its flake check passed there (586 unit, 162 e2e), and
    again under my run before the push. When the client's pin of deduxit
    next moves past 54w-d, its e2e tests may assert the old net verdict,
    refutation or a step's refusal (`cannot stand there` is now `cannot
    be used here`).
  - **Held for the author** (from the reports): `rocq.nix` to build
    NanoYalla once with `check-certificate.nix`;
    `packages.check-certificate`; the intuitionistic count refutation
    naming the side with no literal (code); `StepError::Rule` carrying
    the formula (API); Learn's practice answer kept per lesson.
  - **For later text work:** 54u-d's new page texts (the export details,
    the share group, lesson 1's rewrite, the practice feedback,
    Practice's text, the four split openings) and lesson 2's second
    paragraph, which repeats lesson 1's rewrite, belong to the page's
    next text pass, not to 54w-c.
  - **Started** in the freed slots, each on Opus 5.5 at `high` in a jj
    workspace on `main`, first rebased onto `llmypmxy`:
    - 54w-c, README, the manual, the changelog and the guide
      (`local_e4b17b55`, cores 4-6): its dependencies 54b, 54u-a, 54u-b
      and 54u-e are in;
    - 54w-e3, the comments of `export` (`local_a94c2c17`, cores 7-9);
    - 54w-e5, the comments of the root, `web/`, `bench/` and `compat/`,
      and the three test names that refer to how the code was made
      (`local_ac0c5002`, cores 13-15).
  - **Next:** 54w-e6 at the next free slot; 54s-c after 54s-b; step 55's
    first session after 54s; 54w-e4 after it.
- 2026-11-14: **Review of sessions 54s-b, 54w-e3, 54w-c and 54w-e5**,
  each as its note arrived, stacked in that order onto `main`.
  - **54s-b** (`vukwwvlw` … `lypkoqpw`), classical logic by CDCL:
    `Method::Sat` decides classical logic; "not valid" with a one-world
    model checked by evaluation, "valid" with a DRUP proof recorded from
    batsat's callbacks, checked by deduxit's own RUP checker, then the
    embedding's LK derivation. The panel (argument, counterexamples,
    integers) and `fresh-reviewer` ran; their findings are fixed. My
    probe: the 15 tests of `ordinary::sat`, the ignored ones included,
    pass with drat-trim 2023-05-22 on the `PATH`
    (`drat_trim_accepts_the_proof` among them).
  - **54w-e3** (`nwylqpqx` … `omqonsks`), the comments of `export`:
    about 30 wrong claims fixed. My check: with comment lines dropped,
    the 14 files differ from the base only by doc-test fence attributes.
  - **54w-c** (`rwquttvk` … `kxyzszzm`), README, the manual (now a tour,
    how-to guides, reference and explanation), the changelog's
    Unreleased section and the guide. My fix on it (`mnmoyxwy`): the
    changelog, `status.md` and `architecture.md` said the SAT engine
    decides intuitionistic and minimal logic only; 54s-b added classical.
  - **54w-e5** (`utmwrmuu` … `puzkvqls`), the comments of the root,
    `serialize/`, `web/` and `bench/src/`, eight root error texts, three
    test names. Its front page conflicted with 54s-b's one-line change of
    `lib.rs`: 54w-e5's list kept, with "classical, intuitionistic and
    minimal logic".
  - **Overlaps resolved:** the two report files' appended sections (both
    kept each time). 54w-c's readme test holds the manual's and the
    guide's Rust examples to `lib.rs`'s doctests, which 54w-e5 rewrote:
    7 of 7 pass at the combined head.
  - **Checked at the head (`puzkvqls`):** the gate passed (the cache-miss note on `search-qbf-20-2` and `search-chain-128` as before, not a failure); `nix flake check` "all checks passed!".
  - **Departures accepted:**
    - 54s-b: "valid" still carries the embedding's derivation, since
      `ordinary::Verdict::Valid` holds a derivation and nothing else; a
      verdict resting on the checked clausal proof alone is an API
      change, asked of the author (below).
    - 54w-e5 corrected five facts of `.claude/rules/bench.md`, outside its
      brief's list of files: the facts were wrong, and rules files are
      where the next session reads them.
  - **Asked of the author (2026-11-14):** may a classical "valid" rest on
    a checked clausal proof alone? My recommendation, with 54s-b's: yes,
    as a second kind of evidence in `Verdict::Valid` (the idiom of Lean's
    `bv_decide` and the SAT Competition's certified track); the CDCL then
    reports 256 of ILTP's 274 problems with a checked certificate, not
    124. 54s-c waits for the answer.
  - **Held for the author** (from the reports): `with_lambda` on the
    LaTeX, Typst and SVG options; `--settings`'s help naming all 11
    keys; the classical MELL net message naming the units; `--engine
    inverse`'s help on its turns; `Settings::deterministic()`; the
    harness's strings in `ranking.rs`, `summary` and `compare` (a short
    commit); the intuitionistic count refutation naming the side with no
    literal; `StepError::Rule` carrying the formula.
  - **For later sessions:** 54w-e4 (`ordinary`, `lambda`): the SAT
    engine in `decide.rs`'s JSON section, level 9 in `derivation.rs`,
    `ordinary::interactive`'s refusals, and the export of an unchecked
    derivation with `lambda` that panics; 54s-c: `interact`'s goal-number
    error, and the changelog's, `status.md`'s and `architecture.md`'s
    "the command does not offer it yet" once `--method sat` is wired.
  - **Next:** 54w-e6 (its card waits for the author); 54s-c after the
    author's answer; step 55's first session after 54s; 54w-e4 after it.
- 2026-11-14: **The author's answer: "valid" may rest on a checked
  clausal proof** ("Go with your recommendation", to the question of
  the entry above). Item 2b, 54s-b2, added to `plan/54s-sat-engines.md`:
  `Verdict::Valid` carries a checked derivation or a checked clausal
  proof, every reader takes it. 54s-c is split: 54s-c1 packages intuitR
  and intuit as comparison tools beside 54s-b2 (disjoint files); 54s-c2
  measures, moves the default, wires `--method sat` and runs BenchExec
  after both, since it measures what 54s-b2 builds.
  - **Started**, each on Opus 5.5 at `high` in a jj workspace on `main`:
    54s-b2 (cores 4-6, `panel-argument` on the invariant), 54s-c1
    (cores 7-9). 54w-e6 runs on cores 10-12 (started 2026-11-14 from its
    card, in the author's turn).
  - **Next:** 54s-c2 after 54s-b2 and 54s-c1; step 55's first session
    after 54s; 54w-e4 after it.
- 2026-11-14: **54w-e6 reviewed; the held proposals decided (54x).**
  - **54w-e6** (`lwtsvtrw` … `xkmrwmkq`), the comments of `lltp`, `mist`
    and `families`: eight wrong claims fixed (among them `Family::instance`
    not checking its index, and `wide(0, _)` being unprovable). My check:
    with comment lines dropped, none of the three files differs from its
    base. Its gate and flake check passed at its head; my plan commit on
    top changes text only, and the text checks pass.
  - **Decided for the author** (the author, 2026-11-14: decide such
    questions while unattended, report afterwards). Accepted into one
    session, 54x (`/tmp/linlog-handoff/start-54x.md`), since each is
    small, serves users, and the slot on cores 10-12 had nothing else
    ready (step 55 waits for 54s, 54w-e4 for step 55):
    `Family::instance` refusing an index past `instances` (today it
    gives a wrong expected verdict); `mist::read`'s cast as a refusal;
    `with_lambda` on the three export options (every other field has its
    `with_*`); a one-call deterministic `Settings` (the command has the
    flag, the library needs two calls); `StepError::Rule` carrying the
    formula (every front end names it alone; a breaking change, said in
    the changelog, before 1.0); the intuitionistic count refutation
    naming the empty side; four command texts (`--settings`' keys,
    `--engine inverse`, classical MELL with units, `interact`'s goal
    number); the harness's strings; NanoYalla built once and
    `packages.check-certificate`. Declined: Learn's practice answer kept
    per lesson (nothing asks for it); the page's new texts go to the
    client's next text session.
  - **Started** 54x on Opus 5.5 at `high`, cores 10-12.
- 2026-11-14: **54s-c1 reviewed; 58a and 58b started; workers reused
  from now on.**
  - **54s-c1** (`ymvzmynz` … `ykylxvkt`): intuit (koengit, 2020-09-21,
    no licence stated) and intuitR (cfiorentini, 2026-10-27,
    BSD-3-Clause) built from pinned commits, run as programs through the
    harness on ILTP's files as they are; the smoke run's 60 verdicts all
    equal ILTP's status. Departure accepted: a table of their own in
    `bench/TOOLS.md`, since the linear table's rows mean nothing for
    intuitionistic logic. intuit's missing licence matters only if a
    check ever builds `.#comparison`; none does, so nothing of it reaches
    the public cache. Stacked on `nurzxpmp`; `nix flake check` passed
    there.
  - **Started** in the author's turn, as the plan lets 57 and 58 run
    beside 54 to 56: 58a, the policies, Kani and the wasm checks (cores
    7-9), and 58b, the client's accessibility audit (cores 13-15). 54x
    started at the author's word (cores 10-12), after the app's
    classifier had refused the first start.
  - **Workers reused** (the author: manage every session, interact only
    with the planning session): new sessions no longer connect to Remote
    Control, and the next piece for a freed slot goes to the finished
    worker by `clear_session` and a message (`plan/handoff.md`, "Reuse
    finished workers"). 54s-c1's worker is the first, for 54s-c2.
- 2026-11-14, about 17:30: **Unattended again** ("Please consider
  yourself unattended from now until further notice"): every decision
  that would go to the author, API and design questions included, is
  the planning session's, recorded here under "Decided for the author".
- 2026-11-14: **54s-b2 reviewed and pushed; 54s-c2 started in a reused
  worker.**
  - **54s-b2** (`spvlxqou`, `opqwwqkr`, `zvxmpnzk`): `Verdict::Valid`
    holds an `Evidence`, a checked derivation or (feature `sat`) a
    `ClausalProof` whose only constructor runs `drup::check`; the SAT
    method answers a classical "valid" by it without the embedding, and
    reports 256 of ILTP's 274 problems with a checked certificate (124
    before). The JSON form is wire level 10. `panel-argument` and the
    reviewer found nothing. Departure accepted: one refusal at
    `Evidence::derivation()` (`Error::NoDerivation`, naming the method
    `embedding`) in place of one per export, since every export takes a
    `&Derivation` by type and so cannot meet a clausal proof. The
    session's gate, flake check, Node tests and ILTP run passed at its
    head; rebased onto the plan-only `umxtwmuk`, the text checks pass.
    Pushed (`zvxmpnzk`, 3b692dfc).
  - **54s-c2** runs in 54s-c1's cleared worker (`local_739ba359`), the
    first reuse: `clear_session`, a new title, the start message by
    `SendMessage`. Cores 4-6, the timed runs on 2-3 after my "go ahead".
- 2026-11-14, about 20:30: **54s-c2, 58a, 58b and 54x reviewed and
  stacked; 54s-c3, 57 and 54w-f started in reused workers.**
  - **54s-c2** (`uzmwmupr` … `tzuzrunt`): `--method sat` (the key
    `ordinary.method`); the SAT solver the default in intuitionistic
    and minimal logic, with LJT's derivation where LJT gives one (252
    of ILTP's problems per logic at 2 s, against LJT's 200 and the
    embedding's 188; 50 ms against 313 ms on the 186 all decide; no
    verdict differs from 54a's oracle). BenchExec at 10 s: deduxit's
    default 254, intuit and intuitR 263 each, no contradiction; faster
    than intuitR on 218 of the 254 all solve. Target sets equal 47's.
    The reviewer's one fault (a stopped check printing "a proof was
    found") fixed in `smuytqrv`.
  - **58a** (`rrswyoyo` … `sqkxrrur`): Kani 0.68.0 built in the flake,
    eleven harnesses on the checker's integers (the check `kani`, about
    30 min of CPU, outside the gate); Clippy for wasm32 and the unit
    suite on 32 bits (403 of 414, nine left out with reasons); the
    module's feature baseline and budget; the MSRV, cadence and advisory
    policy written down.
  - **58b** (report `zouyurxo`; the client's `xswszwoz` … `wptvvnrm`):
    axe on every page and state, both schemes, both widths (48 tests);
    38 of 40 failing at first, every finding fixed but the rule labels'
    target size on a phone, listed. The client's flake check passed at
    `wptvvnrm`; **pushed** (client `main` = `wptvvnrm`).
  - **54x** (`pnzntuur` … `ympppsxt`): the nine accepted proposals, each
    a commit; the reviewer's two held points folded in. It rebased onto
    the stack without a code conflict; the 58 report conflicted
    (both sections kept).
  - **Decided for the author:**
    - **The classical default** (54s-c2's question): the SAT solver
      decides first and the embedding's evidence (the LK derivation,
      the Rocq certificate, the explanation of a "not valid") is kept
      wherever the embedding gives it within a measured bound;
      otherwise the clausal proof or the checked countermodel. The
      default then decides about 254 classical problems in place of
      124 and loses nothing the user gets today. Built by 54s-c3.
    - **58b's proposals**, all accepted: rule labels named by their
      step; on a phone the labels share the gap with their neighbours
      as the formulas' buttons do (no change of how a drawing fits);
      the atom-balance reason names the atom ahead; the dock follows
      the goal in the same event; the broken-link test's race fixed at
      its cause (all in 54w-f); deduxit's `<desc>` in the drawing's
      notation (`A⊥`) and the net's description in sentences, for a
      later small deduxit session.
  - **Started:** 54s-c3 in 54s-c2's worker with its context kept
    (`local_739ba359`, cores 4-6): the classical default, the line
    printed when the translation passes the limit, the test build
    without default features failing in `nets/cut/tests.rs`, and why
    SYJ202 stops at size 4. Step 57 in 58a's worker (`local_b8490613`,
    cores 7-9; the clear was refused for live work, so its old context
    stays). 54w-f in 58b's cleared worker (`local_fe155f72`, cores
    13-15): 54u-d's new page texts, lesson 2's paragraph and 58b's
    client proposals.
  - **Held:** step 55's first session waits for 54s-c3 (both change
    the ordinary default); 54w-e4 (the ordinary and lambda comments)
    after it.
  - **Follow-ups collected for a small deduxit session:** the linear
    session's positions answer with Rust's parse error (54x); `compare`'s
    "Of the 1 problems" (54x); the two `<desc>` items above.
- 2026-11-14, about 21:40: **Paused for a restart, resumed; the stack
  pushed; 54w-f reviewed and pushed; the dependency update started.**
  - **Pause** (the author's "stop", about 21:00, before a restart that
    turned out a reboot): the three workers paused by message and
    `stop_session`, my flake check cut; all resumed by message after the
    reboot, Remote Control switched on again for the planning session,
    the keys unlocked by the author and `keys-warm` started again.
  - **Pushed** (`vvsnwtoo`, dbf644c4): 54s-c2, 58a, 58b's report, 54x,
    the Status entry and the narrowed ask rules, after the gate at
    `ympppsxt` and `nix flake check` at `vvsnwtoo` ("all checks passed",
    `kani` included).
  - **The author's standing yes (2026-11-14):** every fast-forward push
    of `main` and any push of another branch; every `gh` read and safe,
    reversible, non-administrative `gh` write. `plan/push-main.sh` now
    refuses a revision that does not descend from `main@origin`; the
    project's ask rules cover only what the yes leaves out (CLAUDE.md,
    `claude-infra.md`). The auto-mode classifier's environment in the
    author's user settings was rewritten to match (run by the author).
  - **54w-f** (client `ssyvkuoo` … `wztuunnm`, report `mwlpnpvl`): the
    atom-balance reason names the literal ahead; rule labels named by
    their step; label buttons share the gaps (departure accepted: under
    44 px only where a neighbour's button is reached); the dock keeps up
    with a drag; the link test's race fixed at its cause (the page's own
    link rewrite); the text pass. The client's flake check passed (592
    unit, 213 e2e). **Pushed** (client `wztuunnm`, deduxit `mwlpnpvl`).
  - **Decided** (the author: "decide as you think is best"):
    - **A link pasted into an open tab** (only the fragment changes):
      accepted. The page reads the fragment on `hashchange` and opens
      what it names, ignores the changes it makes itself, and keeps the
      proof it replaces restorable through the restore bar, as a load
      does.
    - **A zoom floor for a finished drawing on a phone:** declined.
      Fitting the whole proof is the overview a phone needs, and a floor
      would make every finished proof a pan. Instead Learn's Reference
      gains the hints of the rules it lacks (LK's, LJ's, the Lambek
      calculus's, Mix and weakening), so every rule label has an
      equivalent control, SC 2.5.8's exception; the axe spec's
      exception then narrows to that reason alone.
    - Both go to one client session, 54w-g, when a slot frees and the
      dependency update has left the client.
  - **Started:** the dependency update (`update-deps`, both
    repositories) in 54w-f's cleared worker (`local_fe155f72`, cores
    10-15), the author's request; its chain lands after 54s-c3 and 57,
    and the combined head is gated again.
- 2026-11-15, about 08:30: **54s-c3, 57 and the dependency update
  reviewed and pushed; 55a, 54w-g and 54x2 running; a stop by 00:30 and
  the resume; unattended again from about 08:20.**
  - **54s-c3** (`zzrpukpu` … `rvuqtyyl`): classical logic decides by the
    SAT solver by default and keeps the embedding's evidence where the
    embedding decides within 2^20 units of work: 254 of ILTP's problems
    at 2 s (124 before), the same as the SAT method, with all 124 earlier
    answers' evidence kept (123 derivations, one refutation). The test
    build with `parse` alone fixed (broken since 2026-10-28). SYJ202
    fails only the 64 MiB derivation bound (the drawn text), not the
    search: in `later.md`. Departures accepted: JSON carries the clausal
    proof on 8 problems whose LK derivation is past the bound; asking the
    embedding costs a median 16 ms, at most 0.7 s; `read-json`'s ceiling
    raised in a commit of its own (code layout). Gate, flake check,
    families, target sets equal 47's. **Pushed.** 54s is complete.
  - **57** (`ytxszuuw` … `myrvqpyz`): the Horn engine's affine
    non-coverability carries the basis it saturated
    (`Refutation::Basis`), checked by `search/basis.rs` without the
    search, wire level 11. The panel found nothing against soundness
    (42 400 engine runs, 540 285 transplants to coverable goals, none
    accepted); `panel-integers`' one finding and the reviewer's two
    fixed. The Rocq lemma kept for later. **Pushed.**
  - **The dependency update** (`opswzwzt` … `rruyoopr`; client
    `unyoyuzv` … `ozpxotqm`): Rust 1.99.1 → 1.100.0, Cargo.lock,
    flake.lock (nixpkgs, rocq-deduxit, rust-overlay), the fuzz lock and
    nightly, one clippy fix; the client's npm (Astro 7.4.4, Solid) and
    action. Gate and flake checks pass in both. **Pushed** (both).
  - **Decided for the author:**
    - **Rust 1.100's ratchet**: derivation-chain-64 rose 0.44 % in the
      journey's own closure (codegen), 2.39 % over its ceiling, while
      its wall time fell (482.7 µs against 505.7 µs); its ceiling raised
      in a commit of its own, four that fell lowered.
    - **Astro 7.4.7** (two moderate advisories against ≤ 7.4.6) waits
      for its age gate on 2026-11-19: the client is a static site on
      GitHub Pages, and the gate guards against a compromised release;
      `update-deps` takes it then.
    - **rocq-deduxit's own lock** is not in `update-deps`' scope; left
      for that repository's next update.
    - **The client's deduxit input** moves in 54w-g's chain, as its
      last commit, now that deduxit's update is pushed.
    - **Next small session (54x2)**: the linear session's position
      message, `compare`'s plural, the SVG `<desc>` in the drawing's
      notation, a net's `<desc>` in sentences.
  - **The stop by 00:30** (the author's, moved from 00:15): the pause
    went out at 00:18, the machine free at 00:19; 57 finished first.
    Resumed at 08:08; the signing key was unlocked by the author.
  - **Running:** 55a (`local_739ba359`, cores 4-6; wire level 12 now,
    rebasing over the dependency update), 54w-g (`local_b8490613`, cores
    7-9, the client) and 54x2 (`local_fe155f72`, cores 10-12).
  - **Next:** 55b (the countermodel) after 55a; 54w-e4 (the ordinary and
    lambda comments) after 55a.
- 2026-11-15, about 11:00: **55a, 54w-g, 54x2 and 55c's library half
  reviewed and pushed; 55b running; 54w-e4a started.**
  - **55a** (`rpotllmp` … `kquywyxw`): `ordinary::decide(&sequent,
    &options)` beside `decide_within`; every ordinary run writes one
    outcome at wire level 12, its `search` tagged by `method`
    (`embedding` with the image's outcome, `ljt`, `sat`); `check` reads
    every file `prove --logic` writes. Departures accepted:
    `Evidence::Image` (the image proved, its LK derivation past a bound:
    the command's old "valid" kept); an ordinary outcome below level 12
    refused (no release wrote one). Gate and flake check on Rust 1.100.
    **Pushed.**
  - **54w-g** (client `rllwppox` … `okozzuwt`, report `ntxxpkty`): a link
    pasted into an open tab opens in place, the replaced proofs on the
    restore bar; Learn's Reference shows every rule label's hint (LK,
    LJ, Lambek, Mix, weakening and the 38 classical two-sided rules); the
    axe exception holds only where the Reference shows the rule; the
    client's deduxit input moved to `rruyoopr`. Client flake check
    passed (601 unit, 215 e2e). **Pushed.** Noted: one ordinary-tab e2e
    test failed once in the sandbox, passed on retry and 6 of 6.
  - **54x2** (`xnlspnvz` … `llpsqton`): the linear session's position
    message; `compare`'s plural; the SVG `<desc>` writes `A⊥` as the
    title does; a net's `<desc>` in sentences. The reviewer's two findings
    fixed. Left: a non-net's reason still writes `~A` (the library's
    error formatter; only a library caller drawing an unchecked
    structure meets it). **Pushed.**
  - **55c, the library half** (rocq-deduxit `womvrznp`, `xmsnqtwk`): LJ
    and LM as calculi (`Deduxit.Intuitionistic`), Kripke soundness for
    every rule set (cut included), the countermodel corollary, the
    classical one-world case, the checker `kripke_refutation` with its
    theorem; no admit or axiom, rejection tests. **Pushed** to
    rocq-deduxit. Its exporter half waits for 55b.
  - **Decided for the author:**
    - **54w-e4 split**: `lambda` now (54w-e4a, `local_fe155f72`, cores
      10-12); `ordinary` after 55b (54w-e4b).
    - **The export of an unchecked derivation with lambda-terms**, which
      panics today (`ordinary::Derivation::term` on a derivation its
      `check` refuses, read from JSON): it becomes an error, not a
      documented panic, since a library must not panic on its input;
      54w-e4b does it.
  - **Running:** 55b (`local_739ba359`, cores 4-6: the panel's six fixes,
    then its checks), 55c (`local_b8490613`, waiting for 55b), 54w-e4a.
- 2026-11-15, about 13:30: **55b and 54w-e4a reviewed and pushed;
  55c's exporter half, 54w-e4b and ci-fix started.**
  - **55b** (`qrzksyox` … `poqmmkmp`): `deduxit::kripke::Model`, shared
    between suites, and `ordinary::Countermodel`; a "not valid" carries
    its checked countermodel (the SAT method's, the default's in
    intuitionistic and minimal logic; one world in classical logic);
    `check --logic L --sequent S [--world N] model.json` checks a model
    the user gives, the bindings' `ordinary_model` too; the check bounded
    by `MODEL_CELLS` and the memory, asking the stop; a model document is
    wire level 13, an outcome with a model stays at 12. The panel found
    no wrong answer (260 000 random cases against the counterexamples
    member's reference); its gaps and the reviewer's three fixed.
    Departures accepted: LJT gives no model (its search keeps no record);
    Beth models weighed, not built; a model's arrows acyclic (a partial
    order: every preorder model collapses to one forcing the same).
    **Pushed.**
  - **54w-e4a** (`rnqonlkk`, `znkuolzp`): the `lambda` module's text;
    rustdoc and typos checked again on the rebased head. **Pushed.**
  - **CI's failures** (the author asked whether to run CI's check locally
    before each push; it already runs, and passed at those heads): two
    deduxit runs ended with the runner's shutdown signal during `kani`
    (11 harnesses, up to 8 GB and 10 minutes each, two at a time, on a
    16 GB runner); one client run timed out in the axe spec's Learn walk.
  - **Decided for the author:**
    - **A hand-written model refuses keys it does not know**, naming the
      key; machine-written outcomes keep ignoring them (the wire rule is
      for documents read across versions).
    - **The classical default's text shows the solver's model** where
      the embedding's refutation is not an assignment.
    - **Kani leaves the push CI** for a weekly job and pushes that touch
      the checker, one harness at a time; the client's slow walk is split
      (ci-fix).
  - **Started:** 55c's exporter half (`local_b8490613`, cores 7-9);
    54w-e4b, the `ordinary` and `kripke` text with the model's unknown
    keys, the lambda export's error and the classical text
    (`local_739ba359`, cores 4-6); ci-fix (`local_fe155f72`, cores 13-15).
- 2026-11-15, about 14:30: **The author's new features placed.** The
  author asked for transformations (classical into minimal logic, CNF,
  DNF, prenex form) and "definitely" for first-order ordinary logic,
  with those transformations "and more". Placed:
  - **63t** (in 0.5.0): the negative translations (Kolmogorov, Gödel and
    Gentzen, Kuroda, Glivenko) and Craig interpolants, each checked.
  - **70 widened**: NNF, CNF and DNF by distribution (equivalent, under a
    refusing size bound) and Tseitin's and Plaisted and Greenbaum's CNF
    (equisatisfiable), every rewrite shown and checked.
  - **A new release, 0.8.0, first-order ordinary logic**: 74 the language
    and the calculi (Fable for the data model); 75 search (embedding into
    first-order MALL and ILL, native connection provers of the leanCoP
    and nanoCoP families, decidable fragments); 76 finite countermodels
    (MACE's method, Kripke models with growing domains, Rocq lemmas); 77
    transformations (prenex and miniscoping, Skolem and Herbrand forms,
    clausal form, Herbrand's theorem by the SAT engine, the negative
    translations at first order, interpolants); 78 equality and
    first-order resolution, TPTP `cnf` and SZS lines; 79 the page; 80 the
    release. `later.md`'s interop-5, more-logics-1 and -6, tableaux-3 and
    resolution-2 and -4 assigned to them; the manual's planned list says
    so. The added candidates beyond the author's list (interpolants,
    Herbrand's theorem, miniscoping, the decidable fragments) are the
    planning session's, by the literature the research notes cite.
- 2026-11-15, about 13:10: **The workspace graph placed (63g)** at the author's request: features that interact, each macro action undoable, a graph inside as node-based video tools have; "make sure that it will not be overwhelming for users" is fixed in the step (one sequent as today, the graph only on branching, a list before a canvas, a cognitive-load review and a first-time task tried). Step 63's protocol names every suite's artifacts and operations so that later suites join the graph without work; release 0.5.0 waits for 63g.
- 2026-11-15, about 13:15: **63g's design by a panel** (the author): several
  agents, one on Fable 5.2, with the education-agent-skills and
  frontend-design plugins; written into the step's row.
- 2026-11-15, about 13:40: **54w-e4b, 55c and ci-fix reviewed and
  pushed; 55d and 56a started.**
  - **54w-e4b** (`xsnqzxks` … `xzutokzr`): a model document refuses an
    unknown key; `ordinary::Derivation::term` checks a derivation read
    from JSON instead of panicking; the classical default's text shows
    the solver's model; the `ordinary` and `kripke` docs reworked (about
    twenty wrong claims fixed); the goal state's refusals say what to do.
  - **55c, the exporter** (`plzsqxku` … `ksxsmnsq`): `prove --format rocq`
    and `check --format rocq` write an intuitionistic or minimal
    countermodel's certificate by `kripke_refutation`; the input
    `rocq-deduxit` moved to `xmsnqtwk`. Departures accepted: a classical
    countermodel keeps its certificate over `Prop` (the library has no
    LK); `lj` is G1i, the larger calculus. Open: `DEDUXIT` and the
    library's opam version rise together at 0.4.0.
  - **ci-fix** (`wluzzkvq`, `wvkxovwl`; client `zkwnnqqs`): Kani's
    harnesses are the package `kani-harnesses`, built one at a time by
    `kani.yml` (weekly, by dispatch, and on changes to the checker);
    `nix flake check` and the push CI skip them; the client's Learn walk
    split in two. Three runner deaths, not two, were Kani's.
  - Stacked with one conflict (`core/src/ordinary/rocq.rs`, 55c's helper
    `falsified` taking 54w-e4b's wording); the gate and `nix flake check`
    passed at the stacked head. **Pushed** (`pwwwlmqk`, client
    `zkwnnqqs`).
  - **Started:** 55d (`local_b8490613`, cores 7-9: the countermodel drawn,
    in the bindings, on the page) and 56a (`local_739ba359`, cores 4-6:
    tableaux and truth tables).
  - **Times corrected:** the entries above dated "about 13:30" and
    "about 14:30" were written at about 12:00 and 12:40.
- 2026-11-15, about 15:00: **55d and 56a reviewed and pushed; step 55
  complete; 59 started.**
  - **55d** (`xkorzqqo` … `zulzqwyu`; client `movmzsku`, `ozrpzzvu`):
    the Kripke countermodel drawn as SVG (worlds with what they force,
    arrows up, the model's world highlighted, a `<desc>` in sentences),
    from `prove` and `check` in SVG, PNG and PDF; LaTeX and Typst refuse
    with the reason (no standard package draws such a graph); the
    bindings' `ordinary_model_drawing` and `ordinary_model_certificate`;
    the page's model under "Not valid" and its certificate in Export. The
    client's chain waits for its deduxit input to move (55d's session).
  - **56a** (`vwukrxys` … `oyrxnpoz`): `--method table` (`Limits::
    table_atoms`, 10 by default, `Refusal::Atoms`) and `--method tableau`
    (signed, Smullyan's order, built in the LK goal state so every step
    is checked; an open branch a checked countermodel), wire level 14,
    the bindings' `ordinary_table` and `ordinary_tableau`. Departure
    accepted: the tableau is built by its method, not read off the
    outcome (a "not valid" has no derivation, a SAT "valid" only a
    clausal proof). Open: `check` has no `--table-atoms`; a message
    "not a ordinary outcome".
  - Stacked with one conflict (`web/tests/ordinary.rs`, both tests
    kept); the gate and `nix flake check` passed at the stacked head.
    **Pushed** (`oyrxnpoz`).
  - **Started:** step 59, the release prepared up to the author's acts
    (`local_fe155f72`, cores 10-12). **Next:** 56b (the page's views)
    once the client holds 55d's page.
- 2026-11-15, about 17:00: **0.4.0 released.**
  - **Reviewed and pushed before it:** 56b (client `ylwvmwwz` …
    `tsxslurw`: Table and Tableau views of a classical proof, a verdict
    sentence first; departure accepted: views of the stage, not methods
    of the tab), 54x3 (`qkzpvqqz` … `mrrpnlyk`: `check --table-atoms`,
    "not an ordinary outcome", the hypothesis count by `try_from`, two
    docs) and 59's preparation (`yqxkskqr` … `rvtpxosm`: versions,
    `breaks 0.3.0` covered line by line, `rocq::Unsupported::Basis` moved
    last, the collection's wording, the notes and the checklist). The gate
    and `nix flake check` passed at the stacked head; CI passed at the
    release commit; Install passed on a re-run (one macOS job's artifact
    download hit `ENOTFOUND`, GitHub's network).
  - **The author's answers:** "go for it" to the tags and the two
    repository descriptions (set: "a collection of logic suites …");
    no baseline night before the release ("maybe tonight"); the opam
    submission when "everything is done, 0.8.0 or later".
  - **Tags**, signed with the author's key here and made through
    `gh api` (`~/Projects/own/deduxit-release-0.4.0/`), verified by
    GitHub: `rocq-deduxit` `v0.4.0` → ef979655 (tag object 1fe6e349);
    `deduxit` `v0.4.0` → 6ea3aa29 (tag object 794a49e7).
  - **Published:** the author approved the `crates-io` job; crates.io has
    `deduxit` and `deduxit-cli` 0.4.0; docs.rs built; both GitHub
    releases (deduxit's with 15 assets); Zenodo
    10.5281/zenodo.24250137 (deduxit) and 10.5281/zenodo.24248988
    (rocq-deduxit). Kani's workflow green on `main` before the tag.
  - **0.5.0 begun:** step 60's prompt finished at this review
    (`okxnltll`: what 54 to 59 left it); 60a, the rule language and the
    generic derivation, on Fable 5.2 at `high` (`local_fe155f72`, cores
    10-12). The client's input moves to the release commit
    (`local_b8490613`).
- 2026-11-15, about 17:40: **60a reviewed and pushed (rules as data, designed on Fable); 60b and 63t started; the baseline prepared.** 60a: `deduxit::rules` (the rule file at wire level 15 with its JSON Schema, the generic derivation with scopes and discharge, the checker by matching, LK, LJ and LM as rule files; the cross-check agreed on about 30 000 broken derivations; the reviewer's four findings fixed). 60b continues in the same session on Opus with the panel. The baseline night waits for the author ("I'll tell you when"); baseline-prep adds an ILTP stage for 0.4.0's ordinary engines and the night's checklist. **63t moved ahead** (decided, unattended): its prompt is written, and it needs only the ordinary suite (its row's dependencies now 55, 56, 59, not 62), so it runs beside 60.
- 2026-11-15, about 19:00: **baseline-prep and 60b reviewed and pushed;
  61a started.**
  - **baseline-prep** (`kkpyuwyq` … `xnwytxss`): stage 1 of
    `bench/baseline.sh` runs ILTP under every ordinary method (passes
    `iltp`, `iltp-classical`), the harness has `table` and `tableau`, the
    script refuses to start without the libraries; the night's checklist
    is `plan/notes/baseline-night.md`. The reviewer's resume fault (548
    rows run again) fixed. The night waits for the author.
  - **60b** (`txuqprzw` … `osqoyttl`): the printer, `rules::LL` and
    `rules::TABLEAU` with their cross-checks, `check --calculus`, the
    manual's chapter, level 15's evidence, two fuzz targets (and
    `ordinary_decide`'s fixed). The panel: no unsound accept in 14.6
    million position checks and 1.2 million derivations; its other
    findings and the reviewer's fixed. Departure accepted: the linear
    converter stays in the test until a caller asks for it.
  - Stacked without conflict; the gate and `nix flake check` passed.
    **Pushed** (`osqoyttl`); step 61's prompt finished (`zyzsrspm`).
  - **Started:** 61a (`local_fe155f72`, cores 10-12). **Running:** 63t-a
    (`local_b8490613`, cores 7-9). baseline-prep's worker waits for
    63t-b.
- 2026-11-15, about 20:10: **63t-a reviewed and pushed; 63t-b started; reviews made prompt.**
  - **63t-a** (`yqvvklvx` … `xtxnspwq`, and `zxwmkkxu` merging the changelog's two "highest
    level" sentences): `ordinary::negative` (Kolmogorov, Gödel and Gentzen into minimal logic;
    Kuroda, Glivenko into intuitionistic), each claim checked by deciding both sides
    (`ClaimFails`, a defect, on disagreement); `ordinary::interpolant` by Maehara's method on a
    cut-free LK or LJ derivation, its three conditions checked; `seq translate`, `interpolate`
    (`--first L0,R1`), wire level 16, the bindings' calls, the chapter `transformations.md`.
    Departure accepted: `interpolate` decides by the default method first, then the embedding
    for a cut-free derivation. **Pushed.**
  - **Reviews made prompt** (the author: "make sure that [you] start reviewing sessions really
    as soon as they finish"; 63t-a had waited about 35 minutes, the app holding its note while
    61a worked): workers now message the planning session as their last act, and a cron checks
    every 15 minutes (`plan/handoff.md`, "Sessions in the Claude app").
  - **Started:** 63t-b (`local_739ba359`, cores 4-6), the page. **Running:** 61a.
- 2026-11-15, about 20:45: **61a reviewed and pushed; 61b started; 62's
  prompt finished at this review.**
  - **61a** (`mlylvqxk` … `vxrortpx`): `rules::Interactive` and
    `interact --calculus` (backward steps checked by the calculus's own
    checker each, `assume`, `undo`, a session embedding its rule file,
    wire level 17), a text syntax for terms, the manual's chapter "Write
    rules as hypotheses". Departure accepted: `rules G` gives the member
    numbers in place of a positions list. The worker's end-of-step line
    arrived as the new rule asks. **Pushed.**
  - **Started:** 61b (`local_fe155f72`): the bindings, the drawing, the
    page. **Next:** 62a in the free worker (62's prompt finished, its
    sessions planned). **Running:** 63t-b.
  - **The step log** is now kept (`plan/notes/step-log.tsv`) and read
    by the `status-update` skill.
- 2026-11-15, about 21:10: **63t-b reviewed and pushed; step 63t complete; 54x4 started.**
  - **63t-b** (client `yyrrpxqm` … `uxuxvlps`, report `wznpyuwz`): "Translate into intuitionistic
    logic" and "Find an interpolant" in a classical proof's Logic popover, each a sheet with its
    verdict sentence first; a translated sequent opens as its own proof. Departure accepted: sheets
    from the popover, not view tabs (a fifth tab does not fit a phone). **Pushed.**
  - **Started:** 54x4 (`local_739ba359`, cores 4-6): the flaky `ordinary.spec.ts` test at its
    cause (three sightings today), the tableau's stop inside a step, the focused engine's late
    first poll (the target set unchanged). **Running:** 61b, 62a.
- 2026-11-15, about 23:35: **61b, 62a and 54x4 reviewed and pushed; steps 61 complete; new steps on hold.**
  - **The author** (about 21:40): "Please stop after the currently running steps are done and you
    reviewed them / applied small fixes. Don't start any new steps unless I tell you to." Nothing
    new is started (not 62b, 62c, 63, nor the baseline night) until the author says so.
  - **62a** (`unpppxmx` … `onkyxuom`): natural deduction's rule files NJ, NK, NM and the DNE, LEM
    and "¬ defined" variants with their sources, cross-checked both ways against the ordinary
    suite (fixed, generated and ILTP's small problems); `check --calculus NJ|NK|NM`; the
    manual's chapter. **Pushed.**
  - **61b** (`zqztkpmt` … `sxwwwyql`; client `sutqntom`, `uqqwsrmr`, `uuquskyu`): a derivation in
    a calculus given as data drawn as LK's is (SVG, LaTeX, Typst), the bindings' `rules_*`
    calls, "Your own calculus" on the page starting from LJ or the tableau; the web module's
    ceiling raised to 3.2 MB at gzip in a commit of its own. Departures accepted: one button in
    the calculus popover; undo takes the last step back. **Pushed** (both). Step 61 complete.
  - **54x4** (`ywtsxtrt`, `qropoqnt`, `uxzrrnzu`; client `kvwnuzlv`, rebased onto 61b's client
    chain and checked again): the flaky `ordinary.spec.ts` test was a race in the test (the
    drawing read before the step was drawn; `cut.spec.ts` had the same), fixed, 160 runs under
    load passing; the tableau's late stop was the quadratic freeing of the axiom's weakenings,
    now applied after the search; the focused engine's late poll was the translation and set-up,
    now bounded by the evidence's work. Departures accepted: each fixed at the cause measured,
    not where the brief guessed. The focused target set equals 47's. **Pushed.**
  - **Next, when the author says so:** 62b (the builder), 62c (drawings and exports), 62d (the
    page), then 63, 63g and the release of 0.5.0; the baseline night is prepared.
- 2026-11-16, about 00:15: **The hold lifted ("go"); unattended again; 62b, 62c and 54x5 started.**
  - **Asked before the author left:** the baseline night may run once the sessions reach a pause
    point ("Yes, once idle"); release 0.5.0 may be tagged once CI is green at the release commit
    ("Yes, tag it"; the crates.io approval stays the author's).
  - **Started:** 62b (`local_b8490613`, cores 7-9: forward steps and Fitch's citations), 62c
    (`local_fe155f72`, cores 10-12: Gentzen trees with discharge marks and the Fitch list in SVG,
    LaTeX and Typst), 54x5 (`local_739ba359`, cores 4-6: the tableau passed 3 GB under a 512 MiB
    limit, 62a's find). The fallback review check runs again (recreated after the restart).
  - **Next:** the baseline night when these three end, then 62d (the page) and step 63.
- 2026-11-16, about 00:55: **54x5 reviewed and pushed.**
  - **54x5** (`ykkxnxwr`, report `qprwwwkl`): the tableau charges each axiom's weakenings to the
    memory bound when its search meets the axiom (`axiom_bytes`, about twice what the state holds),
    so it refuses before the closing phase builds them. Uncharged, 2 048 branches of 1 200
    formulas reached 6 GB under 256 MiB; now they refuse in 0.2 s. 62a's witness had already
    stayed under the bound since 54x4. ILTP's 274 classical problems under the tableau at 2 s keep
    every verdict, and the pass takes 15.7 s instead of 134.6 s. Not covered: the derivation
    returned, which the derivation limit bounds, as for every method (left as documented).
    Gate, fresh-reviewer (two text findings, fixed) and `nix flake check` passed.
  - **Its slot stays free:** the baseline night runs once 62b and 62c end (the author's "once
    idle"), then 62d and 63 start.
- 2026-11-16, about 01:45: **62b reviewed and pushed.**
  - **62b** (`mxxquknp` to `uxnytmqt`): a session in a calculus given as data builds forwards as
    well, Fitch's and Jape's way. `derive G RULE L…` applies a rule to lines in force and adds its
    conclusion as a numbered line. `assume G [L]` closes a goal by a line. A discharging rule still
    opens its subproof backwards, as in Jape. Lines are shared nodes (a DAG, which the checker
    takes), numbered from 1, stable, stored nowhere. A session with a derived line is wire level
    18. `rules.md`'s example is now `my-NJ`. Goal listings say `lines:` in place of
    `hypotheses:`; the behaviour lock gained `interact-calculus-forward` in its own commit.
    Tests include 40 random walks of 30 steps, read back through the checker; fresh-reviewer
    (Fable) ran 1 200 random sessions and about twenty forged documents, all refused or
    checked, and found one stale rustdoc (fixed). Gate and `nix flake check` passed, the
    latter after the rebase onto 54x5.
  - **For 62c:** the tree drawing unfolds a shared line under each parent, so its numbering
    differs from `derivation_goals` once a session holds lines; told to 62c before it ends.
- 2026-11-16, about 02:20: **62c reviewed and pushed; the baseline night next.**
  - **62c** (`otztspzs` to `xzmyspxx`): a derivation in a calculus given as data is drawn as a
    Gentzen tree (hypotheses bare, discharged ones `[A]¹`, the discharging rule marked `→I¹`) or
    as a Fitch proof (`rules::Fitch`: numbered lines, a subproof per discharged scope, lines
    reordered per scope by Kahn's algorithm, citations by number or range, refusals
    `not_fitch` with the reason, cost bounded by the derivation and work limits), in text,
    SVG, LaTeX (the package `fitch` 1.0) and Typst (fitchcraft 1.0.1). `check --calculus
    --format latex|typst|svg` and `--layout fitch`; `FitchOptions` in `export::Styles::fitch`
    (D15), the view's `view.layout`. After 62b: equal hypotheses of one scope are one Fitch
    line, and `Drawing::nodes()` maps drawn inferences to nodes. fresh-reviewer (Fable): 4 500
    accepted and 12 000 forged derivations, no wrong order or citation; five findings, four
    fixed (an outer premise marked as a discharge, quadratic cost, a refused style key, a
    wrong description), one left (TeX's own dimension limit). Two departures marked: a one-line
    subproof cited `n–n`, and `--layout fitch` replacing the text node list. Gate, export check
    and `nix flake check` passed.
  - **Next:** the machine is idle; the baseline night starts now (the author's "once idle").
    62d (the page) and 63 wait for it.
- 2026-11-16, about 02:25: **The baseline night running; 63g's prompt written, 63's finished.**
  - **Times corrected**: 62b was reviewed at about 01:24 and 62c at about 01:55 (the two entries
    above say 01:45 and 02:20); the step log has the right ones.
  - **The baseline** started at 01:59 at `xvswmkyy` and was restarted with `--fresh` at
    02:04:52, since 62c's last gate (01:59:20 to 02:04:05, cores 10-12) overlapped its first
    minutes. 62c's two late commits (a test of a line cited twice, its report's note) are on
    `main` (`qsllsruo`); they change no code the baseline measures. `nix-optimise` fires at
    about 03:52 (not stoppable without root); RESULTS.md records it.
  - **63g's prompt** (`plan/63g-workspace-graph.md`): 63g-a, the design by a panel (Fable 5.2,
    `plan/notes/63g-design.md`), then the library and command, then the page. It was due at the
    review of 63t and is written now.
  - **63's prompt finished**: 63a (the protocol and the bindings) after 62d and 63g-a; 63b
    (Learn and Practice by suite).
  - **After the baseline**: 62d (the page, `start-62d.md`) and 63g-a start together.
- 2026-11-16, about 08:50: **The baseline night done; 62d and 63g-a started four hours late.**
  - **The baseline** (`bench/results/2026-11-16/`, committed) ran from 02:04:52 to 04:27, 2 h 22 min,
    `nix-optimise` at 03:52 its one scheduled job. No verdict disagrees between configurations, no
    ILTP mismatch; the LLTP mismatches are the known headers. One `error` cell: the embedding on
    `SYN007+1.014` (the unfolded sequent past the 50 million occurrence limit, as 54s's report
    says), in all three logics. Its tables compare with the defaults' runs in the morning's
    review below.
  - **Four hours lost**: at 03:14 the planning session switched 63g-a's worker to Fable 5.2, a
    model dearer than its own, which the app asks the author about even in auto mode; the turn
    waited on that prompt until the author's click at about 08:30. 62d could have started at
    04:27, 63g-a at 03:14. Both started at 08:47 (62d in `local_fe155f72`, cores 10-12; 63g-a in
    `local_b8490613`, cores 7-9, on Fable 5.2). Recorded so that it does not recur: no model
    switch to a dearer model while the author is away.
- 2026-11-16, about 10:50: **63g-a reviewed and pushed: the workspace graph designed.**
  - **63g-a** (`wxuzwskv`, `xpsroztm`, report `mxkynvux`): `plan/notes/63g-design.md`, merged from
    two independent proposals (Fable 5.2 and Opus 5.5, each then criticising the other), an
    education critic with the five skills, a frontend-design critic against the client's code,
    an inventory of the three suites and a survey of sources (build systems à la carte, Salsa,
    marimo, Isabelle/PIDE, tldraw). Values immutable and named by content; a node holds a value
    or a recipe; records of runs are the cache, matched exactly on operation, parameters,
    settings read and input values; state computed, never stored; the log holds macro edits
    only; a check apart from the run; wire level 19. On the page a workspace exists from the
    first link, holds linked tabs only, as a list left of the stage under inference lines; the
    graph view draws linked tabs, not every artifact. The Opus reviewer found nine faults, all
    fixed. Four departures marked, nine decisions in the author's place (section 18 of the
    note), reviewed here and kept: the key one, `serde_json` behind a default feature
    `workspace` of the core crate, goes to 63g-b's dependency check.
  - **Next:** 63a (the protocol) once 62d lands, taking the kinds and operations of the note's
    section 3.
- 2026-11-16, about 11:20: **62d reviewed and pushed; step 62 complete.**
  - **62d** (`zkkvwwww` to `ylsoosss`; the client `krxskuqu`, `srtorpmu`): the ordinary tab proves
    its sequent by natural deduction (NK, NJ or NM by the tab's logic) when the visitor presses
    "Natural deduction" in the calculus popover, built backwards and forwards, drawn as a Gentzen
    tree or a Fitch proof from one session, exported in LaTeX, Typst and SVG; a visitor who never
    presses it sees nothing new. Bindings `rules_derive`, `rules_cite`, the view's `lines` with
    the session's and the drawing's numbers, `inferences` through `Drawing::nodes()`. Two faults
    the page showed were fixed in the library (a subproof opened by its first derived line;
    two numberings on one screen: the page shows the Fitch numbers only). fresh-reviewer (Fable)
    walked 14 193 operations of the bindings and the page in a browser; four findings, all fixed.
    One departure marked: the session is kept for the visit only, not in the shelf or the link.
    Gate, both flake checks (deduxit and the client against the chain) passed.
  - **Next:** 63a has the bindings now; 63b (Learn and Practice by suite) starts in 62d's slot.
- 2026-11-16, about 13:40: **63b reviewed and pushed (both repositories); 63c next.**
  - **63b** (deduxit `tmnpvxqp`, `wmxqolwm`; the client `ouymmlyq` to `vmtksloy`): the course
    format is data with a schema per suite (`src/content/<suite>/`, JSON Schemas beside it); the
    linear course moved under `src/content/linear/` unchanged (912 files held to their hashes);
    the ordinary suite has a store of 62 problems (each law valid in the weakest logic that proves
    it, not valid in the strongest where it fails), decided by the module and by the command in
    the new `ordinary-problems` flake check; Practice and Learn follow the tab's suite; the
    ordinary course's lesson 3 (LK) plays on the stage. fresh-reviewer (Fable) re-decided every
    verdict in three logics and walked the page; four findings fixed, among them lesson 3's
    wrong account of LK against LJ (the difference is how many formulas stand right of ⊢).
    Departure marked: five of six ordinary lessons are "to come", for 63c. Auto-reverse is not
    needed by the course as written (a later small step if wanted).
- 2026-11-16, 11:25: **Times corrected.** The three entries above guessed their times: 63g-a was
  reviewed at 10:34, 62d at 10:41 (step 62 complete then), 63a started at 10:35, 63b at 10:42
  and was reviewed at 11:24. The step log has the commits' times.
- 2026-11-16, 11:52: **63a reviewed and pushed: the suites' protocol.**
  - **63a** (`wmtqzulr` to `suyppvno`): `deduxit::protocol` (feature `protocol`, on by default,
    off in the command; brings `serde_json` as an optional dependency of the core crate, 63g's
    decision 1): each suite's kinds and operations as data with parameters, `reads`, promises
    and the check's cost; the trait `Suite` (not sealed) and the registry; `run`, `check`,
    `read`, `summary`, `catalogue` over JSON. Linear 11 operations, ordinary 13, rules 6, 18
    kinds. The manual's chapter "What each suite offers" and `wire.schema.json` (87 forms,
    the flake check `wire-schema` against 81 documents the command writes). The bindings'
    `describe()`, `layout` on every view, `ordinary_read` and `ordinary_certificate`; every
    existing call kept. One module stays: 3 158 833 bytes at gzip, 141 kB under the ceiling.
    Six departures from 63g's design marked (values cross as documents with `version`; a
    statement is the sequent's document with `logic` beside it, so no wire level; one
    `duplicate` per suite; four rendering kinds; rules' draw takes a session; the Kripke
    model is no kind). fresh-reviewer (Fable) ran every operation, swept 620 settings
    changes against `reads`; eight findings fixed. Auto-reverse for the new suites goes to
    `later.md` (an ordinary `invert_all`; a rule file marking invertible rules). Gate and
    `nix flake check` passed.
  - **Next:** 63g-b (the workspace's library and command) in 63a's slot.
- 2026-11-16, 11:58: **63c reviewed and pushed (both repositories); step 63 complete.**
  - **63c** (the client `srzvrvnq`, `wqlqqwyo`; deduxit's report `otwvrzvv`): the ordinary
    course's six lessons (the truth table, signed tableaux, LK, natural deduction backwards and
    forwards, the three logics with a countermodel), one player over `undo` for the sequent
    calculus, natural deduction and tableaux and a table's rows read in the lesson; every worked
    proof a session the client's flake check resumes and checks. fresh-reviewer (Fable) checked
    every claim against the rule files and played every lesson; six findings fixed, among them
    lesson 6's wrong clause for negation in a Kripke model. Departure marked: three education
    skills not loaded. Client flake check passed (661 unit, 283 e2e, 62 problems, 5 sessions).
- 2026-11-16, 13:05: **65a reviewed; its design on `main`, its code held until 0.5.0; 65b started.**
  - **65a** (`ntmsxtsv` the design, pushed; `llurntnq` the code and `zxvlwlvt` the report, held
    off `main` until 63g-b's level 19 has landed and 0.5.0 is tagged): `plan/notes/modal-design.md`
    (the arena, the fifteen systems of the modal cube as closed sets of five frame conditions,
    one search for all: backward search in Negri's labelled G3K with the system's frame rules,
    loop checks for K4, KD4 and S4 by Garg, Genovese and Negri's condition; the proof a
    `rules::Derivation` in the system's labelled rule file checked by step 60's checker, which a
    tried S4 rule file and a derivation of axiom 4 already pass; the countermodel a
    `kripke::Model` checked by a modal model check, the one new trusted piece). Code:
    `deduxit::modal` (arena, sequent, parser, JSON at the placeholder level 20, `System`).
    Reviewer (Opus) found no counterexample to the arguments; six findings answered. Departures
    marked: the level taken before 19 landed; the suite not yet in the protocol (65c registers
    it with its first operation); no schema entry yet.
  - **Decided for the author:** all fifteen systems offered where they pass the same tests
    (65a's question 1, its recommendation: KD45 is the logic of belief). Its question 2, the
    command's `--system S4`, waits for 65c's proposal and goes to the author then.
  - **65b** started (`local_fe155f72`, now Opus 5.5, on top of the held chain): the search, the
    proof and the countermodel, with the panel.
- 2026-11-16, about 13:20: **The author: "Yes, all fifteen"** modal systems in 0.6.0 (65a's question
  1, decided before on its recommendation; now the author's).
- 2026-11-16, 13:45: **63g-b reviewed and pushed: the workspace in the library and the command;
  63g-c started.**
  - **63g-b** (`nkwxvukn` to `rsowyykl`): `deduxit::workspace` (behind the feature `protocol`):
    values interned, nodes given, derived, a session or a copy, records as an exact cache keyed
    by operation, parameters, the settings read and input values, states computed, the edit log
    with undo and redo pinning what was shown, `Limits::workspace` with refusals
    (`workspace_limit`, `not_applicable`, `not_given`), wire level 19; `deduxit workspace
    new|add|apply|set|run|remove|undo|redo|log|show|check|operations`; the manual's chapter, the
    guide, the changelog, four calls in the behaviour lock. The reference test (twelve seeds of
    forty random moves: every current node equals its recipe run afresh; undo and redo exact).
    fresh-reviewer (Fable) broke every criterion with eight witnesses (a stopped run kept as
    current, a foreign record made current, undo not restoring a moved node, a 313-byte file
    allocating 16 GB, an unvalidated log, …); all fixed with a test each. Departures marked: no
    feature `workspace` of its own; signature changes from the design's sketch; reading runs
    instant records again (stricter). Gate and `nix flake check` passed.
  - **63g-c** (the bindings and the page) started in the same worker.
- 2026-11-16, 14:55: **63g-c reviewed; step 63g complete once the client's lock moves.**
  - **63g-c** (deduxit `ywswyost` to `oqyowxuv`; the client `qtlzrsyv` to `xwvkwlsl`): "Prove it
    in ⟨logic⟩" and "Duplicate this proof" make linked tabs; a Workspace button and a panel
    (docked left at 960 px, else a sheet) list them under inference lines with their checks;
    a changed sequent puts what was made from it out of date until "Start again"; undo and redo
    by name; a graph view of the linked tabs; links at version 3 carry the whole linked group.
    Before the first link the page is as it was. Bindings `workspace_*` with the document as a
    string (its keys' order is its identity); `Workspace::read_own`; `Edit::ready`. A fresh
    Sonnet agent did the first-time task in a browser and reached every part (it looked in
    Export first; an Undo seemed to do nothing for seconds). fresh-reviewer (Fable) broke two
    criteria with six findings (an undo that left the workspace dead, lost steps, an unseen
    logic change, a copy's edit rewriting its original, a link dropping siblings, unlinking
    logged as closing), all fixed with a test each. Eleven departures marked (no lazy chunk,
    no row menu, no "Update by themselves" setting, the shelf keeps no workspace, …).
  - **The module's ceiling raised** from 3.3 MB to 3.9 MB at gzip in its own commit
    (`oppkoukm`, 3 670 553 bytes, +16 %): accepted for 0.5.0; what came in and a module per
    suite go to `later.md`.
- 2026-11-16, about 15:20: **Step 63g complete**: the client's chain (`qtlzrsyv` to `xwvkwlsl`) and
  its lock update (`koqworoq`) are on the client's `main` after its flake check passed. Every step
  of 0.5.0 is in; 64 (the release, `local_b8490613`) prepares it.
- 2026-11-16, 15:35: **65b reviewed and held for the tag; 65c started.**
  - **65b** (`mzxntwlm` to `lzrknpwx`, on top of 65a's held chain, rebased onto `usvtvqyn`):
    `modal::decide` in all fifteen systems: a labelled tableau whose "valid" is a derivation in
    the system's labelled calculus (`modal::calculus`) checked by step 60's checker, whose "not
    valid" is a Kripke model meeting the frame conditions, checked (dropped past `MODEL_CELLS`,
    the verdict then resting on the search's arguments, as in the ordinary suite); a user's
    model checked (`frame_fault`, `truth`); the outcome's JSON at level 20 with
    `Outcome::check`; three fuzz targets built. The panel: counterexamples (630 150 decisions,
    750 000 model checks, 120 691 derivation mutants after the fixes) found no unsound answer
    but runaway cost in K4, KD4 and S4, answered by blocking by any earlier world (departs from
    the design); argument found every rule and the five "(ours)" arguments sound, and an
    unchecked tie between a read-back derivation and its sequent (fixed); integers found four
    bounds that did not hold (all fixed). fresh-reviewer (Fable) seven findings, all held.
    Gate and `nix flake check` passed.
  - **Decided for the author:** KD4 offered with its known cost on some sequents (65b's
    recommendation; a cache of world signatures in `later.md`).
  - **65c** (the command, the protocol's registration, the exports, the schema) started on top
    of the held chain; it builds `--system S4` as proposed, the author asked.
- 2026-11-16, about 15:45: **The author: "Yes, --system"**: the command selects the modal suite
  with `--system NAME` (any of the fifteen), as `--logic` selects the ordinary one (65a's
  question 2); told to 65c.
- 2026-11-16, 15:50: **64 reviewed and pushed: 0.5.0 prepared.**
  - **64** (`xzvlmnot` to `lroloqww`): version 0.5.0; `breaks 0.4.0` one line (a fieldless
    enum's discriminants, fixed by moving `rocq::Unsupported::Calculus` last); the behaviour
    lock blessed by the version alone; `stability.rs` compares the writer's version as this
    build writes it (departs: the level files stay as 0.4.0 wrote them); both JSON Schemas
    attached to each release by the workflow (departs: release assets); status, README,
    `CITATION.cff`, the installation chapter's feature table, the changelog's 0.5.0 section
    dated 2026-11-16; fourteen marked types added to `core.md`'s list. The Rocq library did not
    move since v0.4.0: no Rocq release, `DEDUXIT` stays 0.4.0. fresh-reviewer (Fable) three
    findings, fixed. Gate, `nix flake check`, the workflow's dry run passed.
  - **Next:** CI green at the release commit, then the signed tag `v0.5.0` (the author's yes of
    2026-11-16); the crates.io publish waits for the author's approval.
- 2026-11-16, about 16:20: **0.5.0 tagged.** CI green at the release commit `87831e47` (`lroloqww`);
  the signed tag object `15156829` (verified "true valid") and `refs/tags/v0.5.0`, made on the
  author's yes of 2026-11-16. No Rocq release (the library did not move since v0.4.0). The release
  workflow runs (`43900585722`); its `cargo publish` waits for the author's approval in the
  `crates-io` environment. Next: the modal chain (65a, 65b) lands on `main`, rebased by 65c.
- 2026-11-16, about 16:55: **The modal chain on `main`: 65a, 65b and 65c reviewed and pushed.**
  - Times: 0.5.0 was tagged at about 16:45 (the entry above says 16:20).
  - **65c** (`znvuvtzk` to `ukrptxsp`): `--system SYSTEM` on `prove` and `check` (the author's
    yes): the verdict, the derivation as `check --calculus`'s node list or drawn in LaTeX, Typst
    and SVG, the countermodel in words ("sees") or drawn (`svg::modal_countermodel`: loops as
    curls, arcs for arrows within a row), a user's model checked (frame conditions first, then
    the sequent, with the failing world and its witnesses); `check --calculus G3S4`; `workspace
    --system`; the protocol's modal suite (four kinds, eight operations); `□` and `◇` in every
    export with the fonts' advances; `level-20.txt` and the schema's modal forms; the manual's
    chapter "Decide modal logic", the guide, the changelog under "Unreleased", 22 lock calls.
    fresh-reviewer (Fable) five findings, among them a batch under `--system` decided as linear
    logic (now refused), all fixed. Three departures marked (the command's evaluation JSON is
    `Checked`; a model outside its system is exit 2; `modal.export` writes LaTeX and Typst only).
    Gate and `nix flake check` passed (before the rebase onto the plan commits, which change
    `plan/` only).
  - **Next:** 65d (the modal suite on the page), then step 66.
- 2026-11-16, about 17:15: **0.5.0 published.** The author approved the `crates-io` environment;
  `cargo publish` succeeded; crates.io lists `deduxit` 0.5.0 and `deduxit-cli` 0.5.0. The
  release's archives (macOS, Windows) were still building; docs.rs and Zenodo to be checked.
- 2026-11-16, 17:25: **54x6 reviewed and pushed.**
  - **54x6** (deduxit `yrvrponq` to `vmsvsttt`; the client `tokunpkt`): the module measured by
    twiggy: the workspace's calls linked the protocol's dispatch and every kind's reader and
    writer (+1.15 MB raw in deduxit, +0.5 MB of serde in `core`); trimmed copies of functions
    that differed only in the stop closure's type (eight bodies now take `&mut dyn FnMut`, no
    public signature changed), 129 216 bytes at gzip; the ceiling lowered to 3 750 000 (the
    package 3 622 968 with the modal suite). Not trimmed, with reasons: the focused engine's
    front door (needs the target set), and the protocol's reach (an API change for the author:
    letting the bindings name the operations a workspace may run). A module per suite would gain
    little; a module of its own for the PNG and PDF renderers (27 % of the module, loaded at the
    first such export) is the larger gain, in `later.md`. The wire docs made true (the net
    elimination's record, a first-order session's `instances`, `countermodel.model`, `written`);
    the workspace panel's Undo shows "Undoing NAME…". fresh-reviewer (Fable) three findings,
    fixed. Gate and both flake checks passed.
- 2026-11-16, about 17:45: **The author: "In rocq-deduxit"**: the labelled modal calculus's
  soundness for Kripke semantics is proved in a module `Deduxit.Modal` of `rocq-deduxit` (step
  66's open placement); told to 66a for its certificate design.
- 2026-11-16, 17:40: **0.5.0 complete**: the release run passed (17 assets on the GitHub release,
  both JSON Schemas among them), docs.rs built 0.5.0, Zenodo archived it as
  10.5281/zenodo.24285537.
- 2026-11-16, 17:55: **65d reviewed; step 65 complete once the client's lock moves.**
  - **65d** (deduxit `rprmqqkr`, `lwqyprpr`; the client `xtvupuwq`, `zotrsnkk`): the bindings'
    `modal_*` calls, each the protocol's operation; the page's "Modal logic" button in the
    calculus popover (nothing new before it is pressed), the system chosen (fifteen, K first),
    the verdict, the labelled derivation or the countermodel drawn, a model the visitor changes
    and checks (frame condition and its worlds named, the failing world and its witnesses); the
    tab in the link and the shelf; a modal tab in the workspace. Module +14 878 bytes at gzip
    (3 637 866, under 3 750 000). fresh-reviewer (Fable) five findings, fixed (a linked tab
    switched to another suite stayed linked, an Undo opening a third tab, …). Departures
    marked: a modal copy follows its original; no modal derivation in the Export menu; "Not
    decided" not walked. Gate and both flake checks passed.
- 2026-11-16, about 18:05: **Step 65 complete**: 65d's client chain and its lock update (`qtwlokpn`)
  are on the client's `main` after its flake check passed.
- 2026-11-16, 19:00: **66b reviewed and pushed (rocq-deduxit first, then deduxit's lock).**
  - **66b** (rocq-deduxit `lmxkyrxm`, `mnvpnktw`, `ztysvovp`; deduxit's report `ltkpoqlt` and the
    lock `nrvymkms`): `Deduxit.Modal`, seven files: formulas, Kripke semantics with the five frame
    conditions and the fifteen systems, labelled items, the inductive `g3` matching
    `modal::calculus` rule for rule, `g3_sound` for every set of conditions, the checker `mcheck`
    with `modal_soundness`, finite countermodels with `modal_refutation`; every theorem closed
    under the global context (45 `Print Assumptions`): forcing is stable by hypothesis rather
    than an axiom (Doczkal and Smolka's definition), `excluded_middle_stable` recovering the
    textbook statement (departs from 66a's recommendation of `classic`). fresh-reviewer (Opus)
    found nothing. The library's flake check passed on Rocq 9.0 to 9.3; deduxit's `rocq-deduxit`
    and `rocq-deduxit-library` checks passed against the moved lock.
  - **For the author:** deduxit's checker accepts `Ser` with one new label on both ends
    (`w1 R w1`): sound (66b proves it with a second model), but a student's step "seriality gives
    a world that sees itself" is accepted; a "these differ" condition of the rule language would
    refuse it. In `later.md`.
  - **fix-band** started (`local_fe155f72`, the author's report of a broken bottom band on the
    live page).
- 2026-11-16, 19:05: **66a reviewed and pushed (the client's part with its lock after its check).**
  - **66a** (`zqmrqlxq` to `qylwlwsz`; the client `pzvwxttr`): `[]` and `<>` read as `□` and `◇`
    in a calculus's text; `rules::Interactive::extend` and the command's `derive` in a sequent
    calculus: a one-premise rule that only adds hypotheses before ⊢ (`L∧`, `L□`, `L◇`, the frame
    rules) taken forwards on the goal's members (departs: members, not 62b's lines, which a
    sequent calculus lacks); every other rule refused forwards with its reason; random walks over
    the fifteen calculi, every state replayed and checked; the manual's "Prove step by step"; the
    certificate's design (`plan/notes/labelled-certificate.md`, which 66b matched, choosing a
    stability hypothesis over `classic`); the page's "Prove it step by step" under a valid modal
    derivation, starting the custom builder on the derivation's root. fresh-reviewer (Fable) two
    rounds, nine findings, all answered (a panic on an unknown goal, `R¬` read forwards, …).
    Gate and `nix flake check` passed; the client's flake check passed against the chain.
- 2026-11-16, 19:15: **fix-band reviewed and pushed; the live page's bottom band fixed.**
  - **fix-band** (the client `vzmpmrxp`, `qlzlvuwm`, `unnzuxur`; deduxit's report `prtwwssw`): the
    band's labels and the drawing's rule labels shared the class `lb`, and `xxvkxvzm` (2026-11-09)
    gave `.lb` a global `position: absolute`, which piled the band's labels over their icons at
    desktop widths with Learn off; a week old, none of today's commits. The band's labels have a
    class of their own (`act-name`); a test at eight widths, Learn off and on, checks that no two
    actions overlap and each action's icon, label and key stand apart inside its button (it fails
    on `xxvkxvzm`'s build). The client's flake check passed.
- 2026-11-16, 20:40: **67a reviewed and pushed; step 67 ends at its gate.**
  - **67a** (`vvnzzszt`, `uxuwtkpr`, `smzlxvxz`; no code): the suites copied about 1 050 lines
    (the ordinary arena, parser and JSON form into `modal`; the goal tree's helpers; two meters);
    about 4 600 lines are shared once already; `Error`, `Settings`, the wire level, `Drawable`,
    `Notation` and the protocol's registry are sums over the suites and stay in `deduxit`. Not
    yet a crate: a kernel of 3 % of the lines cannot be unpublished while `deduxit` re-exports
    it (Cargo refuses a published crate's unpublished dependency), could not hold the types the
    prompt listed first, and a split is a release with breaking changes. The list is in
    `later.md`; step 74 decides the shared arena core, the parser over tables and the goal tree's
    functions. Four decisions in the author's place (marked departures), reviewed and kept.
    fresh-reviewer (Opus) seven findings, none changing the answer, all fixed.
  - **68's prompt finished**: 68a (the tableau checker), 68b (the model editor), 68c (packs, the
    check view, the embed and print).
- 2026-11-16, 20:55: **66c reviewed and pushed; step 66 complete.**
  - **66c** (`utvppnwm` to `mltqooqo`): Rocq certificates of modal logic for `Deduxit.Modal`: a
    valid sequent as `modal_soundness` (or `labelled_soundness` for a labelled root) with its
    term read off the derivation's positions, a countermodel as `modal_refutation`, the system
    as its closed record; from `prove --system --format rocq`, `check --format rocq` of an
    outcome, `check --calculus G3… --format rocq` and a session's `proof --rocq`; the flake's
    `rocq-deduxit` check compiles them (101 certificates, closed) and `check-certificate`
    refuses forged ones. fresh-reviewer (Fable) compiled 285 certificates in all fifteen
    systems; three findings fixed (a shared `let` hid exponential work in Rocq's checker, so
    the derivation is written unfolded, departing from the design; a valid statement dropped
    repeated formulas; an assumption refused as an open goal). Gate and `nix flake check`
    passed.
  - **For 0.6.0's release:** `rocq-deduxit` is released first (its `Deduxit.Modal` is in
    `[Unreleased]` at 0.4.0), and `export::rocq::DEDUXIT` moves with the lock.
- 2026-11-16, 21:40: **68b reviewed and pushed (the client).**
  - **68b** (the client `yzysoplp`, `vquzrxyw`, `somyrllz`; deduxit's report `vwqokkwn`): a Kripke
    model editor drawn on the page, opened from a modal or ordinary countermodel ("Change the
    model and check it") or "Check a model": worlds as boxes, a drag from world to world adds or
    removes an arrow (a loop back onto the world), every edit also a keyboard control (WCAG
    2.5.7); checked by deduxit (`modal_evaluate`, `ordinary_model`), the failing world, its
    witnesses and a frame condition's missing arrow drawn on the model in colour and pattern. No
    binding changed. fresh-reviewer (Fable) checked nine frame classes and the keyboard path;
    five findings fixed. Four departures marked (the failing world on the editor's own drawing;
    "Check a model" in the calculus popover; worlds' places not kept; no undo of its own). The
    client's flake check passed (691 unit, 323 e2e).
- 2026-11-16, 22:10: **68a reviewed and pushed.**
  - **68a** (`prrsputk` to `zlwskqws`): a student's signed tableau written by hand (the text
    `prove --method tableau` prints, a drawn tree or an indented list, Smullyan's and the Open
    Logic Project's rule names) read by `ordinary::WrittenTableau` and reviewed step by step:
    the first fault named in words (which line, which rule, what it adds), unfinished branches
    said, a finished tableau's verdict resting on step 60's checker of the rule file `tableau`
    (closed) or a checked countermodel (open); `check --tableau [--sequent]`, the bindings'
    `ordinary_tableau_review`, the schema's `tableau_review`. The rule file gained `T↔′`,
    `F↔′`, `F→₁`, `F→₂` (the textbooks' rules). fresh-reviewer (Fable) ran about 720 mutants
    against `prove`, no disagreement; six of seven findings fixed (two panics on odd input among
    them), the seventh (an empty sequent's tableau) left with its reason. Departures marked: no
    modal tableau (a second matcher for the labelled calculus, later); signed tableaux only.
    Gate and `nix flake check` passed.
- 2026-11-16, 22:30: **68c reviewed; its client chain waits for its lock and check.**
  - **68c** (the client `qrkyzmsr`, `nnvupxxs`, `ozppvoup`, `vqzymsrw`; deduxit's report
    `monroqnz`): course packs (a teacher's Export, "Course pack": a title, the problems, whether
    the search may close goals and give hints, the pack's code, the link, the embed code, a
    printed handout); a student's pack bar with its limits held on every route; a hand-in as a link
    or a file, nothing sent; a check view that reads every answer again with deduxit and trusts
    nothing (29 forged answers refused by the reviewer); the embed (`&e=1`); print; and "Check a
    tableau", the editor over 68a's review. fresh-reviewer (Fable) seven findings, all fixed
    (two high: a barred problem showing deduxit's table, and "Prove it step by step" lifting a
    pack's limits). Departures marked: packs hold linear, ordinary and modal problems (rules
    sessions not yet read by the check view); a tableau to write is not yet a pack's problem;
    the limits are on the pack's tabs.
  - **For the author:** with "Apply invertible rules by themselves" on, a pack that bars the
    search can be finished with no step of the student's: is that allowed under "by hand"?
- 2026-11-16, about 22:40: **The author: "Yes, tag 0.6.0"**: the planning session makes 0.6.0's
  signed tags (rocq-deduxit first, then deduxit) once CI is green at each release commit; the
  crates.io approval stays the author's.
- 2026-11-16, about 22:45: **The author: "Go with your recommendation"**: a course pack that bars
  the search bars the automatic invertible rules too (68c's question 8); 68d makes the change.
- 2026-11-16, about 22:50: **68c's client chain on the client's `main`** (with its lock update
  `tllwnulk` to deduxit's main holding 68a's call) after its flake check passed.
- 2026-11-16, 22:35: **68d reviewed and pushed (the client `rluokntt`, report `mrzuwslw`).** Where a
  pack bars the search, "Apply invertible rules by themselves" has no effect on its tabs, and the
  Settings sheet says why; a test in `packs.spec.ts`; the client's flake check passed (341 e2e).
  Step 68 waits for nothing else on the page; 54x7 runs, then 69.
- 2026-11-16, 22:40: **rocq-deduxit 0.6.0 prepared and pushed** (69's `qworrpqw`, `1ab69571`: the
  changelog's 0.6.0 section, CITATION and opam at 0.6.0, README saying the library is released
  under deduxit's number when it changes, no 0.5.0). Its tag `v0.6.0` follows when its CI is green.
- 2026-11-20, 04:15: **Resumed after the weekly limit.** On 2026-11-16 at about 22:50 every session,
  this one included, met the account's weekly limit (reset 2026-11-20 04:00). Nothing was lost:
  54x7 had its gate, fuzz run and reviewer under way; 69 had rocq-deduxit's release commit pushed
  (`1ab69571`, CI green, not yet tagged) and its deduxit chain's Rocq checks passing. Both resumed
  at 04:15. The release is re-dated to its tag day: 69 moves rocq-deduxit's and deduxit's 0.6.0
  dates to 2026-11-20 before the tags.
- 2026-11-20, about 04:45: **rocq-deduxit 0.6.0 tagged**: CI green at the re-dated release commit
  `03f0af20` (`nmklslnu`); the signed tag object `41dac0af` (verified "true valid") and
  `refs/tags/v0.6.0`, on the author's yes. deduxit's tag follows 69's chain and its CI.
- 2026-11-20, 09:10: **54x7 reviewed and pushed.**
  - **54x7** (`xvpnroyr` to `lwlyzqlw`): a name a rule asks to be new now also differs from every
    other variable of the rule, so `Ser` with `w1 R w1` for a new `w1` is refused (no new side
    condition, no syntax or wire change; the Rocq library's wider `ser` stays sound for what deduxit
    accepts); the ordinary suite applies its invertible rules by itself (`invert`, `invert_all`,
    `is_invertible`; `interact --invertible`, `invertible on|off`; the bindings'
    `interactive.invertible` and `ordinary_invert_all`; the page's switch is a later client step);
    the modal fuzz targets ran 90 minutes each (`json_modal`, `modal_text`, `modal_decide`, seeded
    with the level-20 documents): nothing found, coverage still growing at the cap (departs).
    fresh-reviewer (Fable, resumed after the limit) three findings, fixed. Gate (twice) and
    `nix flake check` passed.
  - **Later:** the page's switch for ordinary auto-reverse; `theories/Modal/Calculus.v`'s header
    comment in rocq-deduxit still says deduxit's `Ser` allows `y` itself.
- 2026-11-20, 09:50: **69 reviewed: 0.6.0 prepared and pushed (`tllxurrs` to `xuptrvts`).** Version
  0.6.0, dated 2026-11-20; `breaks 0.5.0` none (619 lines added); the lock at rocq-deduxit 0.6.0
  (`03f0af20`, tagged) with `DEDUXIT` 0.6.0; status, README, CITATION and the crates'
  descriptions naming modal logic; the changelog's 0.6.0 section with 54x7 folded in; the
  behaviour lock and `level-20.txt` blessed by the version alone (departs: level 20's file now
  says 0.6.0, the first release to write it); the workflow's dry run and `cargo package` passed.
  fresh-reviewer (Fable) three findings, fixed. Gate and `nix flake check` passed. The tag
  follows CI at `b3d33553`.
  - **70's prompt finished**; **70a** (the normal forms) started in 69's slot.
- 2026-11-20, 09:55: **54x8 reviewed and pushed** (the client `twpqkvlu`, `wmkvwwoy`, `okwokwwv`;
  rocq-deduxit `twvrwvrk`, pushed earlier; deduxit `lstszmrm`, report `yrrtpwuu`): "Apply invertible
  rules by themselves" acts on ordinary tabs as on linear ones (68d's pack bar held), undo goes
  past the automatic steps; a race of the tableau editor fixed (departs: not in the brief, found by
  the sandbox); Calculus.v's comment says deduxit's `Ser` asks `x ≠ y` from 0.6.0. The client's
  flake check passed (704 unit, 342 e2e).
- 2026-11-20, about 10:55: **deduxit 0.6.0 tagged**: CI, Install and Docs green at the release commit
  `b3d33553` (`xuptrvts`); the signed tag object `136b2ea2` (verified "true valid") and
  `refs/tags/v0.6.0`, on the author's yes. The release workflow runs; its `cargo publish` waits for
  the author's approval.
- 2026-11-20, about 11:10: **0.6.0 published.** The author approved the `crates-io` environment;
  `cargo publish` succeeded; crates.io lists `deduxit` and `deduxit-cli` 0.6.0. The archives, the
  GitHub release, docs.rs and Zenodo to be checked when the run ends. Step 69 complete.
- 2026-11-20: **0.6.0 complete**: the release run passed (17 assets on the GitHub release), docs.rs
  built 0.6.0, Zenodo archived it as 10.5281/zenodo.24393820.
- 2026-11-20, 11:25: **72 reviewed and pushed; step 72 complete.**
  - **72** (`rnulnstu` to `xvxrqpur`): `deduxit grade SEQUENT` reads an answer (a proof or
    refutation document, a derivation, a Kripke model, a signed tableau, or an `interact` session
    script that must finish by its own steps) and exits 0 correct, 1 incorrect, 3 unknown, 2 for a
    fault; `--format json` writes the schema's new `graded`. The dataset `dataset/` (843 problems
    in every suite with a licensed source: the families, the problem files, the client's stores, 16
    modal schemas in 15 systems; each with deduxit's verdict under a work bound and an answer
    `grade` accepted; LLTP and ILTP out), Inspect's field names, a Hugging Face card following
    the datasheet questions, Croissant 1.1, a canary GUID, checksums, reproducible builds; the
    flake check `dataset` decides and grades every tenth again. fresh-reviewer (Fable) found an
    unsound grade (a classical derivation accepted for an intuitionistic problem), fixed, and
    three more, fixed. Three departures marked (`grade` a subcommand of its own; the data
    compressed; no rules-suite problems). Gate and `nix flake check` passed.
  - **For the author:** ILTP stays out unless its maintainers give a word; the dataset is CC BY
    4.0; a hub upload is the author's act. `grade` is a new command (an addition).
- 2026-11-20, 11:55: **70a reviewed and pushed; 70b started.**
  - **70a** (`pruxoxoo` to `oqtkunso`): `ordinary::normal`: NNF, CNF and DNF by one law per step
    (leftmost outermost, phases: implications, negations, constants, distribution), Tseitin's and
    Plaisted and Greenbaum's clauses of the sequent's negation; every step shown as data; each
    promise checked by the SAT engine with its clausal proof checked (equivalence per formula;
    for an encoding, fresh definitions, then "extends" and "restricts"); the bound
    `limits.form_occurrences` (10 000) with `Refusal::Form`; `seq normalize --to …`; wire level
    21; five protocol operations with promises `equivalent` and `equisatisfiable`. The panel's
    argument member (Fable) found four gaps at the edges, the fresh reviewer (Fable) four more
    (a cubic freshness check among them), all fixed with tests. Module +17 KB (3 690 645 under
    3 750 000). Gate and `nix flake check` passed.
  - **70b** (resolution, DPLL, the refutation checker, with the panel) started in the same worker.
- 2026-11-20, 12:00: **ci-speed reviewed and pushed (the author's request of 10:30).**
  - **ci-speed** (`uktnswln`, `zrkvumso`, `uspksmlk`, report `ymoomvxv`): CI's 46 checks run as
    twelve parallel groups from a matrix the flake defines (`modules/ci.nix`, in
    nix-community/nix-github-actions' shape) in a reusable `checks.yml`, with `nix flake check
    --no-build` beside them; on the same change 9 min 32 s against 55 min 30 s for the old single
    job. Pages deploys from CI after every group passed (`docs.yml` gone: the site was built
    twice); the release calls the same checks (a cache lookup after `main`'s run) with its
    packages beside them; Install after a release tests the release's own files instead of
    building them again; `ci/NAME` branches run CI and upload to Cachix (departs: only `main`
    uploaded), so `plan/push-ci.sh` checks a stack on GitHub's runners. Locally the gate is
    skipped at a head that gets the full check (its five parts are all in the flake check).
    fresh-reviewer (Fable) found nothing uncaught; four findings, fixed. The client's CI is left
    as it is (its e2e is 6.4 of 7.2 min; sharding it is the change if it grows).
  - **For the author:** let this machine read the Cachix cache (a NixOS setting), the last
    duplicate the repository cannot remove; Cachix uploads from `ci/` branches; Pages now deploys
    only a checked `main`. The probe branches `ci-speed-probe`, `ci-speed-before` and
    `ci/ci-speed` are the author's to delete.
  - **Follow-up:** Install's "from the release" job fails on GitHub's API rate limit (an
    unauthenticated `curl`): pass `GH_TOKEN`.
- 2026-11-20, about 12:20: **The first parallel CI run on `main` passed in 10 minutes** (run
  44722429110: every group, `nix flake check --no-build`, the advisories and the Pages deployment).
  ci-speed's follow-up `musnrzko` pushed: Install's "from the release" job asks for the latest
  release with the job's token (`gh release view`), where an anonymous `curl` met the rate limit.
- 2026-11-20, 13:10: **70b reviewed and pushed; 70c started.**
  - **70b** (`mplyqsmv` to `nzrtuzxv`): `ordinary::resolution`: clause sets from a sequent's
    negation (through 70a's checked forms) or DIMACS; a refutation as a graph of resolvents, by hand
    (`Refutation::resolve`) or found by saturation within bounds; DPLL traced (unit, pure, decide,
    conflict, backtrack) with its refutation read off; every refutation checked step by step, a
    model checked against every clause; an outside solver's DRAT (text, binary) or LRAT proof
    checked by 54s's DRUP checker (RAT refused); `resolve`, `check` of a refutation, `check
    --dimacs FILE PROOF`; wire level 22; `ordinary.resolve` in the protocol. The panel:
    counterexamples and argument both refuted the checker's soundness (a resolvent dropped both
    signs of the pivot from both parents, so `{a ∨ ¬a}` was "refuted"; fixed and pinned), integers
    found wraps past 2³¹ atoms and unbounded DIMACS headers (fixed); fresh-reviewer (Fable) three
    findings, fixed. Module +31 KB (3 721 760, 28 KB under the ceiling). `nix flake check` passed.
  - **70c** (the page: normal forms and resolution, the graph view) started in the same worker.
- 2026-11-20, 14:10: **70c reviewed; its client chain waits for its lock and check.**
  - **70c** (deduxit `omwlqkqk` to `mzqulrwr`; the client `ynqvywmw`, `ponxukxv`, `nxxlqsyv`): the
    Logic popover of a started classical proof offers "Rewrite into a normal form" (the check's
    verdict first, then a stepper, one law at a time) and "Refute by resolution" (search, DPLL in
    words, or by hand: choose two clauses, "Resolve on p", deduxit adds and checks the resolvent);
    the refutation listed and drawn as a graph in step, keyboard-operable; nothing new for a visitor
    who does not ask. Bindings `ordinary_normalize`, `ordinary_resolve`, `ordinary_clauses`,
    `ordinary_resolve_step`, `ordinary_refutation_check`; `Refutation::check_steps`. Module
    3 741 399 bytes (8.6 KB under the ceiling: the next binding raises it). fresh-reviewer (Fable)
    four findings, fixed ("You derived □" for a set already holding □; the PG law overclaimed;
    overflow; focus). Departures marked (CNF only on the page; sheets in the popover; the graph
    scrolls). Both flake checks passed.
- 2026-11-20, about 14:40: **Step 70 complete**: 70c's client chain and its lock update (`onkumrvo`)
  are on the client's `main` after its flake check passed.
- 2026-11-20, about 15:05: **Unattended from now** (the author). Decisions that would go to the
  author are taken by research and idiom and reported here. Held for the author: the tags of 0.7.0
  (the yes of 2026-11-16 covered 0.6.0), the crates.io approval, and any session that needs a switch
  to Fable (it prompts and would block): such a session runs on Opus with "(departs from the plan:
  Opus in place of Fable, unattended)" or waits.
- 2026-11-20, 15:40: **71a reviewed and pushed; 71c started.**
  - **71a** (`pnsnmqkm` to `ruywkzzp`): the design (`plan/notes/typed-lambda-design.md`) and
    `lambda::Term::parse` and `check` for the simply typed, linear and affine calculi (Church-style:
    every binder typed; the typing derivation is the checked term, a type per node; STLC's rules
    are no rule file, since step 60's checker cannot say that λ binds); variable names as strings
    (the one API and wire change, under the changelog's "Changed"); the JSON form at wire level 23;
    step 50's read-back terms now checked by the crate's checker. The Opus reviewer fuzzed it with
    2.35 million inputs: no panic, the rules sound; six findings, five fixed (a capture missed in a
    pattern's shadowing among them), one left open with its reason. Gate and `nix flake check`
    passed.
  - **71c** started on Opus in the same worker: the typing derivation drawn in every export (71b
    left it), then the page once 71b lands.
- 2026-11-20, 16:30: **71b reviewed and pushed.**
  - **71b** (`wwwzyquq` to `ozmzmzlq`): `lambda::inhabit` decides a simple type through the
    ordinary engines and reads the derivation back as a checked term (or the engine's checked
    countermodel for none); `lambda::enumerate` lists and counts a type's long normal forms (exactly
    n, infinitely many, at least n), every term checked, the fragment without `∨` and `⊥`
    (Scherer and Rémy: βη identifies there what long normal forms tell apart; refused with
    `not_enumerable`); the command `term check|inhabit|enumerate`; the protocol's suite `lambda`;
    wire level 24; two fuzz targets (built, not run). The panel found two gaps in 71a's checker and
    reader (already fixed by 71a's review) and the enumeration past its memory bound (1.1 GB under
    100 MB), a cut list holding the deepest terms, and a 25-minute loop at the largest depth: all
    fixed. The web module's ceiling raised to 3 900 000 (3 831 827 with the suite) in its own
    commit. Gate and `nix flake check` passed.
- 2026-11-20, 18:10: **71c reviewed; its deduxit chain pushed, its client chain after its lock.**
  - **71c** (deduxit `wwwpmwzl` to `twpnvsto`; the client `yoqtkorx`, `mpmrtwpu`): `lambda::Drawing`
    draws a checked term's typing derivation in every export (natural deduction's rule names,
    `Γ ⊢ M : A`, the linear calculi's split contexts; Rocq refuses it); `lambda.draw` and
    `lambda.export` in the protocol; the bindings `lambda_…`; the page's "Lambda-terms" button in
    the calculus popover (a term checked and drawn, or a type with a term found, listed and counted;
    the link keeps the text and calculus; nothing new before the button). Module 3 846 685 under
    3 900 000. fresh-reviewer (Fable) findings answered. Both flake checks passed.
- 2026-11-20, about 18:40: **Step 71 complete**: 71c's client chain and its lock update (`xtyxnrsy`)
  are on the client's `main` after its flake check passed.
- 2026-11-20, 18:25: **73 reviewed: 0.7.0 prepared and pushed (`qrkqxmol` to `znqrprxu`); the tags
  held for the author.** Version 0.7.0, dated 2026-11-20; `breaks 0.6.0`: 71a's variable names (a
  0.y break, named in the changelog's "What breaks" with what to do); five new error codes; 21 new
  marked types; levels 22 and 23 kept under `core/tests/wire/`; status, README, CITATION and the
  crates' descriptions; 71c folded in. No rocq-deduxit release (only a comment moved since v0.6.0).
  Its report ends with the state of every item `later.md` keeps for after 0.7.0. The tags wait for
  the author's yes (unattended), then CI at `1fb4ee2b` green, then the crates.io approval.
- 2026-11-20, about 18:40: **Step 74's prompt written; 74a and 54x9 started.** 74a (the first-order
  language and calculi's design) runs on Opus in place of the plan's Fable while the planning
  session is unattended (a switch to Fable would block it on the author's prompt); marked as a
  departure. 54x9 runs the lambda and modal fuzz targets long. (73's report says the prompts of 74
  to 79 were written: only 74's is; 75 to 79 are written at the reviews their rows name.)
- 2026-11-20, about 19:00: **The author: "Tag 0.7.0"**: the planning session tags `v0.7.0` (deduxit
  alone; rocq-deduxit 0.6.0 stays) once CI is green at the release commit `1fb4ee2b`.
- 2026-11-20, 18:45: **74a reviewed; 74b started.**
  - **74a** (`zzqkrqxr`, `svtkmtqv`; Opus in place of Fable, unattended): the design
    `plan/notes/first-order-design.md`: one arena (`ordinary::Node::{Forall, Exists}`, atoms with
    their predicate and arguments in step 42's first-order table, the node still 12 bytes), bound
    variables as de Bruijn indices, instances as memoised nodes, step 42's terms shared at the
    crate's root, G3c/G3i/G3m's quantifier rules with a local eigenvariable condition, witnesses
    as the linear session's (typed or an open `$1` filled by unification), JSON at level 25, the
    deciding methods refusing first order at their door until 75 and 77, Rocq certificates as
    shallow terms over `Prop` without a library module (departs from the prompt's default, with
    the reason). No code landed (departs: the `Node` change touches 67 `match`es and must land
    whole); the ratchet baseline recorded. fresh-reviewer (Fable) eight findings, all answered.
  - **74b** (the terms to the root, `Node`'s quantifiers with every arm and the refusals, the
    parser and JSON) started in a cleared worker.
- 2026-11-20, about 19:10: **deduxit 0.7.0 tagged**: CI, Install and Pages green at the release
  commit `1fb4ee2b` (`znqrprxu`); the signed tag object `a15e22d5` (verified "true valid") and
  `refs/tags/v0.7.0`, on the author's word "Tag 0.7.0". The release workflow runs (its first run
  through `checks.yml`); its `cargo publish` waits for the author's approval.
- 2026-11-20, about 19:15: **deduxit 0.7.0 published** on the author's approval: the release run
  green (checks, six platforms' archives, `cargo publish`, the GitHub release with 17 assets);
  `deduxit` and `deduxit-cli` 0.7.0 on crates.io, docs.rs builds 0.7.0, Zenodo record 24404649.
  The author deleted the three CI probe branches (`ci-speed-probe`, `ci-speed-before`,
  `ci/ci-speed`); their local bookmarks forgotten and probe commits abandoned.
- 2026-11-20, about 19:20: **the Cachix cache renamed to `deduxit`**, on the author's request:
  Cachix cannot rename, so the author made the public cache `deduxit` (key
  `deduxit.cachix.org-1:lmDetRhVfKUBvhBRlkLv1Qp7ABrtHxZe8hOoIQ36Oek=`) and its write token as
  `CACHIX_AUTH_TOKEN` in all three repositories (rocq-deduxit and the client upload `main`'s
  builds from now on); every workflow of the three reads and writes `deduxit` alone. Reading
  `linlog-prover` beside it failed two `ci/` runs (`extraPullNames`, then `extra_nix_config`):
  `cachix-action` hands Nix the new token for every `*.cachix.org` host and the old cache
  refuses it with 401. So the first run of each `main` builds cold, once. The author deleted
  the cache `linlog-prover` the same evening, so `main`'s workflows (still naming it) fail until
  the switch is pushed.
- 2026-11-20, about 20:20: **the cache switch landed, and the client's red CI fixed.** deduxit,
  rocq-deduxit and the client on `main` with the cache `deduxit` (deduxit's run fetched all in
  2 min). The client had been red since 71c's push (the lock at 0.7.0): `packs.spec.ts:237`, the
  invertible switch in a pack that bars the search. A background agent (Opus, high) found the
  cause: `setInvertible` was `guard`ed, so a click while the pack was still opening was dropped
  with the box drawn checked; the larger module made the opening slow enough on CI to hit it
  every time. Fixed by `queued` (`vyxlolom`), reproduced with the module's load delayed by 3 s,
  pushed; CI green and Pages deployed, so 71c's page is live.
- 2026-11-20, about 21:40: **54x9 reviewed and pushed; 54x10 started.** 54x9 (Opus, high) ran the
  five lambda and modal fuzz targets on cores 12-15, up to two hours each (a suspend from 20:23 to
  20:49 left out): two finds, both fixed with a test or a replayed input (`poyxupyy`: ⊤'s `⟨⟩`
  listed whatever `max_terms` said; `plmznllv`: the round trip of `lambda_text` lets a bound's
  refusal end it, since the printed text with every type may pass the occurrence bound), two false
  finds at the resume replayed clean and `evidence.md` told to replay first. Four targets reached
  the cap still growing (marked as a departure; the corpora stay in the workspace). The full check
  passed after the reviewer's three fixes; `main` at `mqqrkknl`. In its slot, after a clear: 54x10,
  KD4's cost (global caching of world signatures in the modal search; Opus, high, the panel and
  the reviewer). `later.md`'s seriality item is done (`xvpnroyr`: a name a rule asks to be new is
  new to its other variables) and its auto-reverse item is narrowed to rule files (the ordinary
  suite has `invert_all`).
- 2026-11-20, about 22:05: **The side sessions are fixups now** (the author: "If they're not part
  of the ordinary steps, they shouldn't use the main numbering"). From now on a session of loose
  ends beside the step chain is `fixup-NN`, counting on from 54x9, with its reports in
  `plan/reports/fixups.md` (`plan/handoff.md`, "How a step runs"). The running 54x10 is
  `fixup-10`; 54x to 54x9 keep their names in the history and `54x-proposals.md`.
- 2026-11-20, about 22:20: **74b reviewed; its check on `ci/step-74b`, then `main`.** 74b (Opus,
  high; the panel's argument and the reviewer on Fable) landed the brief's three items: step 42's
  term tables at the crate's root (the linear paths kept by re-export, the target set equal to
  `47.csv`), `Node::Forall`/`Exists` with `instantiate` and `instance` and
  `Error::FirstOrder { method }` at every deciding door (one test asks them all), and the
  first-order readers (native, TPTP `fof`, JSON at wire level 25, `level-25.txt` pinned). The panel
  found six faults (three doors missing, loose variables in a derivation read, a non-atomic table
  entry, nullary predicates read as first-order, a non-canonical reader, a captured witness), each
  fixed with a test of its witness; the reviewer's five are answered. ILTP's 274 propositional
  problems at 2 s: no verdict differs from the 2026-11-16 baseline. **Accepted departures:** the
  unifier moves in 74c with the goal tree's helpers (its first caller); `read-tptp` +1.05 %
  (0.89 % over its ceiling, inside the 2 % tolerance; the parser's first +4.5 % cut by measured
  steps): accepted, since only that journey moved and the propositional verdicts are unchanged,
  but the next change on `read-tptp` or `read-lltp` has about 1 % left, and 74c's brief says so.
  The module's ceiling raised to 3 950 000 bytes (3 903 905 now). 74c (ILTP's first-order package,
  the quantifier rules and the checker, the sessions) waits for the author's "go" after the 22:45
  stop.
- 2026-11-21, about 01:50: **Resumed after the 22:45 stop; 74c started.** The machine was freed by
  22:45 (74b finished before, fixup-10 stopped with its uncommitted cache code and a checklist).
  At the author's resume: signing tested (it had lapsed with the warm loop at about 22:25 and was
  unlocked again), `keys-warm` restarted, the fallback review cron recreated, fixup-10 resumed
  from its checklist (cores 7-9), and 74c started in 74b's worker after a clear (Opus, high, cores
  10-12; the quantifier rules and their checker, the sessions with the lifted unifier, the command,
  ILTP's first-order package if reached; the panel and the reviewer). Also fixed:
  `plan/push-ci.sh` reads the run's conclusion (a dropped connection had made `gh run watch` exit
  0 with 74b's check still running, so 74b reached `main` before its check, which then passed).
- 2026-11-21, about 03:30: **fixup-10 reviewed and pushed; fixup-11 started.** fixup-10 (Opus,
  high; the full panel and the reviewer) made the modal search of K4, KD4 and S4 keep a cache of
  world keys across branches (exact keys; sat entries once their part is finished inside it, kept
  as model fragments and grafted; unsat entries learnt, a proof resting on one searched again so
  every "valid" keeps a derivation of calculus rules), after reading Goré and Nguyen, Goré and
  Widmann, Horrocks and Patel-Schneider, and Nguyen and Szałas. The panel's KD4 witness: 20.5
  million units (3.8 s) to 58 100 (4.5 ms). 64 500 decisions on three generated sets: no verdict
  differs, the twelve other systems' units unchanged, every K4/KD4/S4 total down. The panel found
  no unsound answer and three bound faults (an uncharged graft, an unpolled n³ copy, an uncounted
  merge), all fixed; the reviewer's three answered (the twelve systems' memory estimate restored).
  **Accepted departures:** the walk in depth (single small rows up to 29 times slower, totals
  down), the rerun, exact keys only; what is left went to `later.md`. Full check passed at
  `wlktzrpv`; on `main`. In its slot after a clear: fixup-11, the PNG and PDF renderers in a module
  of their own loaded on the first such export (27 % of the module out of every visitor's first
  load; deduxit's `web/` and the client; Opus, high, the reviewer). Decided unattended: the bindings'
  package gains a second module, which only the client uses.
- 2026-11-21, about 05:30: **fixup-11 and 74c reviewed; 74d started; 74e planned.**
  - **fixup-11** (Opus, high; the reviewer on Fable): the PNG and PDF renderers moved into a
    WebAssembly module of their own (`web-render/`, with `web-tab/` for the tab's settings and the
    error form both need: a cdylib cannot be a second target of one package, and a dependency on
    the bindings links their exports), loaded by the client's worker on the first such export and
    cached by the service worker only when asked. The bindings' module 3 913 893 → 2 438 116 bytes
    at gzip (ceiling 2 500 000; the renderers' 1 639 598 under 1 700 000); the worker's first
    answer at 10 Mbit/s 3.18 s → 1.99 s (median of five). The reviewer's finding (the renderers'
    module refused settings keys of features it lacked) fixed with a test. Pushed: deduxit
    `yunvyupu`, the client `stkwzklo` with its lock moved in the same push (its quick checks
    against the real lock passed here first). **Decided unattended:** the package `deduxit-web`
    ships two modules.
  - **74c** (Opus, high; the full panel and the reviewer): the checker's `∀L`, `∀R`, `∃L`, `∃R`
    for G3c, G3i and G3m (eigenvariable condition, instance by lookup), step-by-step proving at
    first order with typed witnesses and fresh eigenvariables, `interact`/`check` at first order,
    and the unifier at the crate's root (`crate::unify`, target set equal to `47.csv`). The panel
    found no accepted invalid derivation in about 230 000 sessions and mutants; its seven findings
    (a panic, an unbounded check, an unchecked session reader, rule-name doors, the admissible
    view, a binder-only arena, cubic costs) and the reviewer's four answered with tests. D17:
    `ordinary-pigeons` +0.10 %, nothing else moved. Its check on `ci/step-74c`, then `main`.
    **Departures:** the open witness (a `$1` filled by a later axiom) is not built, so the session
    cannot prove `∀x. p(x) ⊢ ∃x. p(x)` in a signature without constants; the goal tree's free
    functions stay unshared; ILTP's first-order package moves to 74d. Since the prompt fixes
    witnesses "as the linear session chooses them", **the open witness gets a session of its own,
    74e** (Opus, high, the panel), after fixup-12 frees its slot.
  - **74d** started in 74c's worker (it keeps its conversation): the exports, the protocol's
    reads, the manual and the guide, ILTP's first-order package.
- 2026-11-21, about 06:15: **fixup-12 reviewed; 74e started.** fixup-12 (Opus, high; the
  reviewer on Fable) tested three `later.md` entries found by reading: a table of binders alone
  made `join_first_order` and `add_cut` read the sequent's atoms with the other side's names (a
  fault, fixed with a test that failed before); LJ's one-premise `¬L` gave a certificate Rocq
  refused (a fault: the writer now applies the negation to the premise, Rocq accepts it with no
  axiom, both certificates pinned as snapshots the `rocq` check compiles); the warnings without
  `parallel` were gone, so a check holds it now (`clippy-core-default`, and its line in the gate).
  Rebased onto 74c, its check on `ci/fixup-12`, then `main`. In its slot after a clear: **74e**,
  the open witness (Opus, high, the full panel and the reviewer; cores 7-9).
- 2026-11-21, about 07:00: **74d reviewed; fixup-13 started.** 74d (Opus, high; the reviewer on
  Fable): a first-order LJ derivation pinned in LaTeX, Typst and SVG (no exporter change needed);
  the protocol runs first-order values as the design said (no new kind or operation) and the
  bindings' ordinary step takes `"witness"`; the manual's "First-order sequents", `status.md`, the
  wire schema (level 25, validated by the `wire-schema` check) and the guide; ILTP's first-order
  package (`iltp-first-order`) read by the harness (includes inlined, problems without a
  conjecture and `lemma`/`theorem` roles read). The pass over 2 670 problems at 2 s: 3 356 rows
  wait for equality, 1 580 for step 75, 103 ground problems proved and 34 unprovable, no verdict
  against a status; the reviewer's finding (an intuitionistic `Open` read as the classical
  `Theorem`, 120 problems) fixed. D17: `read-lltp` +0.37 % (0.47 % over its ceiling, inside the
  tolerance). Its check on `ci/step-74d`, then `main`. **Decided unattended** (74d's question for
  the author): 130 problems refused for their names (`par`, a name both predicate and function)
  are read by **renaming on reading** (`par_`, `name_f`), since TPTP's names are wider than the
  native syntax's. In its slot, the same worker: **fixup-13**, that renaming, the text tree's size
  computed under `--tree never` (74c's follow-up) and `include` in the command's TPTP reader.
- 2026-11-21, about 08:00: **fixup-13 reviewed; step 75's prompt written; 75a started.**
  fixup-13 (Opus, high; the reviewer on Fable): TPTP names that the native syntax keeps (`par`,
  `true`, `exists` …) or uses in two roles are renamed on reading (`_`, `_f`, kept fresh, compared
  in NFC), so the 130 problems refused for their names read (ILTP's first-order pass: no error of
  a name left, no verdict against a status; four files keep a variable outside its quantifier,
  their own fault); `check --tree never` leaves the derivation out (a 5 000-deep derivation: past
  300 s to 6.9 s); the command's TPTP reader inlines `include` (`$TPTP`, then the directories up,
  bounded, cycles refused). The reviewer's five findings answered with tests. **Accepted
  departure:** the LLTP reader renames nothing (`top` and `bot` are units LLTP's files write).
  D17: `read-tptp` +0.08 %, now 0.99 % over its ceiling: about 1 % left, said in 75's prompt.
  Its check on `ci/fixup-13`, then `main`. **Step 75's prompt** (`plan/75-first-order-search.md`)
  written now rather than at 74's review, so 75a (the design, the embedding's quantifier rows and
  the read-back of first-order linear proofs) starts in fixup-13's worker while 74e runs; 75a
  keeps out of the session's code and rebases onto 74e when it lands.
- 2026-11-21, about 09:00: **74e reviewed; step 74 complete; fixup-14 started.** 74e (Opus,
  high; the full panel and the reviewer): the open witness: `∀L`/`∃R` without a term put `$k`, an
  axiom that unifies binds it (the shared unifier, eigenvariable level and scope checked), a bind
  substitutes through every shown inference after checking each, `undo` reshows from the
  inferences as made, the document holds them and the bindings and its reader replays and checks
  them; a witness no axiom bound becomes a fresh eigenvariable once the proof is finished (the
  linear session's rule), so `∀x. p(x) ⊢ ∃x. p(x)` proves without a constant in LK, LJ and LM. The
  goal tree's walks shared (`crate::goal_tree`; the target set equal to `47.csv`); `interact` and
  the bindings take a step with no witness. The panel found no finished derivation the checker
  refuses in about 22 000 sessions and 135 000 mutants; its eight findings (reader panics, an
  equivalence without implications, the reader refusing two session-written documents, bounds, a
  finished derivation keeping open witnesses) and the reviewer's four answered with tests.
  **Accepted departures:** the witness's level from the goal's scope (equivalent once scope is
  asked); the document holds the inferences as made. D17: `read-tptp` 1.12 % over its ceiling at
  the last gate, one fat-LTO inlining decision measured by function (inside the tolerance; a
  question for pinned time, not a regression). Its check on `ci/step-74e`, then `main`.
  **Step 74 complete** (74a to 74e): first-order ordinary logic's language, calculi, checker,
  sessions with typed and open witnesses, exports, docs and ILTP's first-order problems; search
  is 75's (75a running). In 74e's worker: **fixup-14**, a binding shown only where its witness is
  (the panel's quadratic finding) and a typed witness held to the bound on terms.
- 2026-11-21, about 10:20: **fixup-14 reviewed; 75b started.** fixup-14 (Opus, high; the reviewer
  on Fable): a binding shows itself only through the inferences that hold its witness (`holders`,
  kept through bind, undo and the reader; a differential test of 90 random sessions against the
  walk over every inference): at N = 400, W = 400 the axioms 127.8 s → 1.85 s, undo 134 s → 0.06 s,
  reading back a third slower; a typed witness and every instance held to the bound on terms before
  anything is built (`StepError::Terms`). **Accepted departure:** the web module's ceiling raised
  to 2 560 000 (2 502 108 after the first-order session; a line of `modules/`). Its check on
  `ci/fixup-14`, then `main`. In its slot after a clear: **75b**, the classical connection prover
  (nanoCoP's non-clausal calculus, checked read-back to G3c; the full panel), started on 75a's
  chain (`rzyvstzu`) while 75a is in its review. Next, the ratchet's `read-tptp` and `read-lltp`
  ceilings raised to their counts in a commit of their own, for the costs accepted at 74b, 74d,
  fixup-13 and one LTO inlining decision.
- 2026-11-21, about 11:30: **75a reviewed and pushed; 75c started beside 75b.** 75a (Opus, high;
  the full panel and the reviewer on Fable) wrote the design
  (`plan/notes/first-order-search-design.md`: the embedding's quantifier rows, nanoCoP's
  non-clausal calculus for classical logic and nanoCoP-i's prefixes for intuitionistic logic, both
  written from the papers since their code is GPL, read back to G3 by Kreitz and Schmitt's
  conversion; the fragments, the bounds, the dispatch, the comparison) and made `decide` and
  `prove --logic` answer first-order sequents through the embedding: "valid" with a checked
  derivation, "unknown" (`Reason::Incomplete`) where the image is unprovable, never "not valid".
  ILTP's first-order pass: `refused first_order` 1 732 → 0, classical proofs 69 → 357,
  intuitionistic 35 → 226, the rest unknown, no verdict against a status. The panel's two breaks
  (a panic on an arena holding eigenvariables; a cubic frame instantiation, 8 GiB → 84 MiB) and the
  reviewer's six findings fixed. **Accepted departures:** a three-line door in the session's
  `Interactive::decide` (74e's file; without it `close` reached an `unreachable!`), and the
  command's quiet path answering "valid" on the image's evidence at first order as it does for
  propositional sequents (the library's `decide` stays strict). The full check passed at its head;
  on `main` (`mxyrmqtz`). In its worker: **75c**, the intuitionistic connection prover, beside 75b.
  The ratchet's `ordinary-pigeons` ceiling raised to its count in a commit of its own (74c's and
  75a's accepted costs, on a base 1.55 % over).
- 2026-11-21, about 13:45: **75b reviewed; 75d started.** 75b (Opus, high; the full panel and the
  reviewer on Fable): a non-clausal connection prover (nanoCoP's calculus, written from the
  papers) for classical first-order logic, with regularity, lemmata, deepening on the path's
  length and restricted backtracking as an option, read back to LK and checked (the least nested
  pending witness first; a stand-in witness for units under γ-formulas); `--method connection`,
  `--path-length`, `--restricted-backtracking` in the command and the harness, the protocol's
  method; "not valid" only for a matrix with no slot searched to exhaustion. ILTP's classical
  first-order problems at 2 s: the prover 599, the embedding 373, the library's default (the prover
  to its bound of 8, then the embedding) 593; no verdict against a status. The panel found no
  wrong verdict in 35 499 generated sequents; its defects (a unit under a γ-formula, the
  read-back's witness order, five bounds: an 8 GB nest, a work bound overrun by millions of steps,
  quadratic witness keys, `--path-length 0`, unchecked casts) and the reviewer's six fixed. The
  behaviour lock reblessed twice in commits of their own. Rebased onto `main`, its check on
  `ci/step-75b`, then `main`. **For 75d:** the command's default (no bound) loses six theorems the
  embedding proves to the 2 s limit, so a portfolio or time share; the web page's `connection`
  call is step 79's. 75c sits on copies of 75b's earlier commits (`jj duplicate`); told to move
  its own onto `main` and abandon the copies once 75b lands. In 75b's worker: **75d**, the
  decidable fragments, the defaults, the comparison and the docs.
- 2026-11-22, about 00:30: **75c reviewed; fixup-15 started.** 75c (Opus, high; the full panel
  and the reviewer on Fable; paused 14:20–21:30 for the author's stop and a reboot): nanoCoP-i's
  prefixed non-clausal connection calculus for intuitionistic logic, written from the papers (the
  domain condition with the γ-position's own character; R8/R9 as Otten and Kreitz 1996 print them),
  under the one `Method::Connection`; "valid" only with a checked LJ derivation. ILTP's first-order
  problems, intuitionistic, at 2 s: the prover 155 (34 the embedding misses), the embedding 226,
  together 260; no verdict against a status. The panel found no soundness failure (T-string
  unification against oracles on 3 969 and 3 200 systems); its bound breaks (a 4.8 GB prefix
  table, an uncharged read-back, quadratic free variables, a shared term walked as a tree, a lost
  proof) and the reviewer's five fixed. **Accepted departures:** prefixes unified once per proof
  (nanoCoP-i's scheme; T-string unification is not unitary); the read-back a G3i search the proof
  guides (Kreitz and Schmitt's conversion is multi-succedent); a unified proof that does not read
  back makes the search go on (the checker is the guarantee; a test holds that count to zero on 300
  sequents); **minimal logic stays on the embedding** (the rewrite's map back is ambiguous with both
  `¬A` and `A → ⊥`; the differential test not run). Its check on `ci/step-75c`, then `main`. In
  its worker: **fixup-15**, the shared term code's tree walks (R2's input exponential in both
  logics). Step 76's prompt drafted (`plan/76-first-order-countermodels.md`), finished at 75d's
  review.
- 2026-11-22, about 00:45: **75d reviewed; it rebases onto 75c when that lands.** 75d (Opus,
  high; the full panel and the reviewer on Fable): grounding (`--method grounding`, feature `sat`)
  decides the Bernays–Schönfinkel class and the monadic class (bounded miniscoping with Behmann's
  distribution) by the SAT solver: "valid" classically with the checked clausal proof (an LK
  derivation from the connection prover where it finds one), "not valid" in every logic with a
  `FiniteCountermodel` checked by an evaluator over the original sequent (`check` re-evaluates
  it). Defaults: grounding for its classes, then the connection prover (classical) or the
  embedding; the command gives the first 90 % of its time limit. ILTP at 2 s: classical default 674
  proved and 77 refuted (158 more than 75b's); intuitionistic 224/109, minimal 189/111; no verdict
  against either status. Beside Otten's provers on the 940 problems without equality: classical
  deduxit 766 decided, nanoCoP 713, leanCoP 666; intuitionistic nanoCoP-i 568, iLeanCoP 559,
  deduxit 486 (before 75c's prover joins the default). The panel's wrong "valid" (a split `∀`
  sharing a Skolem constant; ILTP's SYN316+1 one) fixed with one constant per `∀` node, and its
  unbounded set-ups bounded. **Accepted departures:** the comparison on ILTP alone, our drivers,
  iLeanCoP on SWI-Prolog, the countermodel type introduced here, a structure too large to check
  dropped with the verdict kept, grounding first, bounded miniscoping. **Decided unattended** (its
  two author questions): `modules/_provers/ileancop_main.pl` takes a GPL-3.0 header (benchmark glue
  following leanCoP's `leancop_main/3`, never in the crates; `bench/TOOLS.md` says why), and TPTP
  files that are not UTF-8 are read; both, with the intuitionistic default measured with 75c's
  prover, go to fixup-16.
- 2026-11-22, about 01:30: **75d rebased onto 75c; step 75 complete once it lands; 76a started.**
  75d rebased onto 75c (gate passed; the web module 2 631 105 bytes under 75c's 2 650 000).
  **Accepted departure, by measurement:** 75c's prover stays out of the intuitionistic default: at
  2 s the embedding without a copy bound proves 374 of ILTP's first-order problems, the prover 155,
  and every order or share with the prover proved fewer (75d's report). So the intuitionistic
  default's measurement leaves fixup-16, which keeps the GPL header and the TPTP files not in
  UTF-8. 75d's check on `ci/step-75d`, then `main`. **Step 76's prompt** finished with "What step 75
  left you" (the `FiniteCountermodel` type and its check, what the fragments leave, the defaults,
  grounding's Skolem rule, the comparison's "not valid" counts) and committed; **76a** (the design:
  MACE or Paradox, the type with functions, Kripke models with growing domains, the Rocq lemmas;
  then the classical model search) started in 75d's worker, which keeps its conversation.
- 2026-11-22, about 02:30: **fixup-15 reviewed; fixup-16 started.** fixup-15 (Opus, high; the
  reviewer on Fable): every walk of a shared term in the connection provers visits each part once
  (a visited set past 64 visits), both read-backs build each instance once, and an instance is held
  to `limits.terms` before it is built (`TermBudget`). R2's input: at n = 30 killed at 8 GiB before,
  now refused by the terms bound in 0.56 s classically and 0.00 s intuitionistically; ILTP's
  first-order verdicts the same in both logics. The reviewer's fault (a pair keyed by where its
  arguments start, so `(a, a)` stood for `(f(x), f(x))` and unification skipped arguments) fixed
  with a test. Its check on `ci/fixup-15`, then `main`. In its worker: **fixup-16**, the iLeanCoP
  glue's GPL header and TPTP files not in UTF-8. 76a waited on an author's permission prompt from
  01:59 (a Bash command in its own session; not answered here).
- 2026-11-22, about 03:15: **fixup-16 reviewed; fixup-17 started.** fixup-16 (Opus, high; the
  reviewer on Fable): `modules/_provers/ileancop_main.pl` is `GPL-3.0-or-later` (leanCoP's archive
  says "GNU General Public License" without a version), benchmark glue in no crate; the
  `conventions` check now reads `.pl` and `.ml` headers and names this one file's licence line.
  TPTP files whose `%` comments hold bytes that are not UTF-8 are read (such a byte stands as
  U+FFFD; one outside a comment is refused with its line), in the command and the harness: all 107
  such ILTP problems read. The reviewer's two false texts fixed. Its check on `ci/fixup-16`, then
  `main`. **Decided unattended** (its API recommendation): a public `ordinary::read_tptp_bytes`,
  shared by the command, the harness and library users; that is **fixup-17**, in the same worker.
- 2026-11-22, about 04:00: **fixup-17 reviewed and pushed; fixup-18 started.** fixup-17 (Opus,
  high; the reviewer on Fable): a public `ordinary::tptp_text(&[u8]) -> Result<Cow<str>, Error>`
  (feature `parse`) decodes a TPTP file's bytes as fixup-16's copies did, shared by the command
  and the harness; **accepted departure:** the shape (decoding, not a bytes-to-`Problem` reader),
  since both callers inline `include` files between decoding and parsing; `breaks 0.7.0` shows the
  one addition. Full check passed on `main`'s head; pushed (`xzopswvn`). The ratchet's
  `ordinary-pigeons` ceiling raised to 32 394 319 in a commit of its own (step 75's dispatch,
  +1.88 % at every gate since). In the same worker: **fixup-18**, LJT's leftovers ("limit of 0 B",
  the verdict line naming LJT's hand-over, `Derivation::term` refusing, the stale `check` entry).
  76a still held by the author's permission prompt from 01:59.
- 2026-11-22, about 05:00: **fixup-18 reviewed and pushed; fixup-19 started.** fixup-18 (Opus,
  high; the reviewer on Fable): "limit of 0 B" traced to the Horn engine's share of the bound in the
  command's race (every engine's unknown now names the bound given, in one place); the verdict line
  says when and why the default gave way to the embedding (not for `Incomplete`); the lambda
  read-back refuses every derivation it cannot read (eleven broken derivations tested); the stale
  `check` entry closed (`check` reads LK and LJ derivations). The reviewer's five fixed. Full check
  passed on `main`'s head; pushed (`pmoppnoz`). **Decided unattended** (`later.md`'s pigeonhole
  entry, "each the author's to choose"): the first way, the built and checked derivation bounded by
  inferences and memory and `--derivation-limit` for the drawing alone, so `-q` and JSON give the
  checked verdict for SYJ202; the second (shared subderivations, a checker change) stays for a user
  who asks. That and `comparison.sh`'s ILTP pass are **fixup-19**, in the same worker. 76a still
  held by the author's prompt from 01:59.
- 2026-11-22, about 07:00: **fixup-19 reviewed and pushed; fixup-20 started.** fixup-19 (Opus,
  high; the reviewer on Fable): every read-back of LK and LJ charges its inferences to the memory
  bound, and `--derivation-limit` bounds only the drawing (left out with its verdict and exit status
  kept; JSON at any size); the intuitionistic default prefers LJT's derivation only where its
  drawing fits; the protocol's draw, export and certificate refuse a drawing past the bound.
  SYJ202 in intuitionistic logic at the default bounds: sizes 4 to 6 valid with a checked derivation
  in `-q` and JSON (unknown before). ILTP's 274 propositional problems in three logics: six gained,
  two edge rows flipping either way at the limit, the decided rows' time 18.8 s → 8.8 s.
  `comparison.sh` runs ILTP as its third pass (intuit and intuitR refused first-order problems).
  The reviewer's regression (LJT's unbounded derivation displacing the smaller SAT one on 19
  drawings) fixed. Full check passed on `main`'s head; pushed (`tutwkxpq`). In the same worker:
  **fixup-20**, a bound for the default's LJT preference search (SYJ202+1.005 spent the 2 s limit
  where the solver needs 28 ms). 76a still held by the author's prompt from 01:59.
- 2026-11-22, about 07:50: **fixup-20 reviewed and pushed; fixup-21 started.** fixup-20 (Opus,
  high; the reviewer on Fable): where the SAT solver has decided, the intuitionistic default gives
  LJT at most 2¹⁴ sequents to find the derivation it prefers (every kept LJT derivation on ILTP took
  at most 3 440), else keeps the search's own. SYJ202+1.005: 2.12 s → 0.05 s; 548 intuitionistic and
  minimal runs byte-identical, the summed time halved; ILTP's propositional rows 763 decided (761
  before), nothing lost. The reviewer's two (a test generator nesting the wrong way, a false rule
  line) fixed. Full check passed on `main`'s head; pushed (`tvzorzto`). In the same worker:
  **fixup-21**, JSON's outcome for an unknown ended in the read-back or check (it wrote nothing),
  and a test-only variant's `cfg`. 76a still held by the author's prompt from 01:59.
- 2026-11-22, about 08:15: **Decided unattended** (fixup-21's API question): a bound that ends LJT's
  or the SAT solver's read-back or check after the search decided (the stop, the memory bound, the
  derivation's) is `Ok(Unknown(reason))` with the search's statistics, as a stop during the search
  already is, in place of `Err(Refused(…))`; a defect stays an error. So every bounded end has an
  outcome for JSON and the protocol; the `# Errors` sections of `ljt::decide`, `sat::decide` and
  `ordinary::decide` change, with a changelog line. The alternative (a command-only outcome with
  made-up statistics) refused.
- 2026-11-22, about 09:25: **fixup-21 reviewed and pushed; fixup-22 started.** fixup-21 (Opus,
  high; the reviewer on Fable): a bound or the stop that ends the read-back or a check after the
  search decided is an unknown with its reason and the search's statistics
  (`ordinary::decide::ended`, for LJT, the SAT solver in all three logics, both connection provers,
  the table's and tableau's model checks), so `--format json` writes an outcome (SYJ202+1.007 and
  .008), the batch an unknown record, and a named method's bound there exits 3. **Accepted
  departure** from my decision: the embedding's read-back keeps its refusal (beside a proved image an
  unknown is a document the reader refuses; the reviewer lost a workspace edit to it), and a table
  or tableau a bound ends while it is built stays an error. `Derive::Ljt` under its uses' `cfg`, and
  the `features` check builds each feature's tests (283 s → 345 s), which found two more test-only
  items. Full check passed on `main`'s head; pushed (`tzysnlzm`). In the same worker:
  **fixup-22**, the tests in every pair of features (its `later.md` entry). 76a still held by the
  author's prompt from 01:59.
- 2026-11-22, about 10:00: **Step 77 runs beside step 76** (the author's go). Only 77's Glivenko
  failure at first order needs 76b's Kripke models with growing domains; prenex form and
  miniscoping, Skolemization and Herbrandization, clausal form, Herbrand's theorem, the negative
  translations and the interpolants rest on steps 74 and 75 and touch other modules than 76's. The
  step table's row 77 now depends on 74 and 75 (76b for Glivenko's failure only); its prompt
  (`plan/77-first-order-transformations.md`) is written now. **77a** (the design, then the normal
  forms and Skolemization) starts in the fixup worker when fixup-22 lands, keeping its
  conversation; 76 keeps the other slot.
- 2026-11-22, about 10:10: **No change to the website until 0.8.0** (the author: "don't make any
  changes to the website until 0.8.0. I don't like the UI, it's not easy to use anymore, so I will
  change it after 0.8.0 some time"). So nothing is pushed to the client repository
  (`deduxit.github.io`) until then: no lock bump, no page work, and **step 79 (first order on the
  page) moves after 0.8.0**, to be planned with the author's redesign; step 80 (the 0.8.0 release)
  now depends on 74 to 78. The library's web bindings (`web/`, `web-render/`, `web-tab/`) may still
  change with the library, since the page takes them only through a lock bump; the manual and the
  rustdoc on Pages are deduxit's and still deploy from `main`.
- 2026-11-22, about 10:40: **fixup-22 reviewed and pushed; 77a started.** fixup-22 (Opus, high;
  the reviewer on Fable): `cargo hack check --feature-powerset --depth 2 --tests -p deduxit` passes
  (each test and test-only item under its uses' `cfg`; the integration files keep inner `cfg`s, since
  each holds tests of several needs), the same 923 tests before and after; a check of its own,
  `features-tests`, on its own CI runner (CI's wall time about a minute more at most). The reviewer's
  finding (the check built no integration test) fixed. Full check passed on `main`; pushed
  (`zktlyxzq`). In the same worker, keeping its conversation: **77a**, the first-order
  transformations' design and the normal forms (prenex, miniscoping, Skolemization, clausal form).
- 2026-11-22, about 11:15: **Step 78 starts beside 76 and 77** (the author: "Can you also run 78 or
  anything else in parallel as well?"). Equality as axioms, TPTP's `cnf` and SZS status lines need
  nothing of 77; first-order resolution needs 77a's clausal form and goes to 78b. Row 78 now depends
  on 70 and 75 (77a's clausal form for resolution only); its prompt (`plan/78-equality-resolution.md`)
  is written. **78a** starts in a new session (Opus, high, the panel and the reviewer; cores 4-6, the
  panels sharing 13-15), the planning session's third worker.
- 2026-11-22, about 12:15: **76a reviewed and pushed; 76b started.** 76a (Opus, high; the full panel
  and the reviewer on Fable; blocked 01:59–09:34 on the author's prompt) wrote the design
  (`plan/notes/first-order-countermodels-design.md`: quantifiers expanded over the domain, no Skolem
  function; function symbols as value atoms with totality and functionality after Paradox; symmetry
  breaking on the constants; each size afresh; the check the one trust) and the classical model
  search (`--method models`, `--model-size`, finite structures with function tables at wire level
  26). ILTP's first-order problems at 2 s: 210 refuted (176 of 178 CounterSatisfiable), every one of
  grounding's 77 and nanoCoP's 84 among them, slowest 0.4 s; no verdict against a status. The panel
  found no wrong "not valid" (36 000 pairs, 8 350 sequents against brute force); its bound faults
  (an 8 GiB table text, unbounded term evaluation, a quadratic term walk, a quadratic signature)
  fixed. **Accepted departures, measured:** the model search after the embedding in the library's
  default (before it, SYJ018+1 was lost); the command races it beside the connection prover with a
  5 % grace after the prover gives way (the reviewer's "valid waited 90 %" fixed); a table's text
  capped at 64 entries. The web module's ceiling raised to 2 700 000. Full check passed; pushed
  (`kpwlyunq`). In its worker: **76b**, Kripke models with growing domains and Glivenko's failure.
- 2026-11-22, about 12:30: **Glivenko's failure at first order has no finite countermodel** (76b's
  finding: a finite Kripke frame's maximal worlds force every classical tautology, so `¬¬A` holds
  everywhere; the double-negation shift fails only on an infinite chain with growing domains). So
  step 77's Glivenko item becomes a lemma of rocq-deduxit, proved by 76c on its first-order Kripke
  semantics, that the infinite model refutes the formula; 76b pins that its bounded search answers
  unknown there. The prompts of 76 and 77 say so.
- 2026-11-22, about 12:45: **77a reviewed and pushed; 77b started.** 77a (Opus, high; the reviewer
  on Fable at medium) wrote the design (`plan/notes/first-order-transformations-design.md`: one
  engine, `normal.rs`'s forms under binders by de Bruijn indices; van Dalen's prenex lemmas with
  their LJ status; a derivation per equivalence step; grounding's Skolem rule; `sk1`, … names) and
  the code: prenex, miniscope, Skolem, Herbrand and clausal forms with each law's step checked
  (`bruijn.rs`, seventeen rules), `seq normalize --to …`, five protocol operations
  (`EQUIVALID` beside the others), the manual's "At first order". The reviewer's finding (a result
  set by hand was not held to the steps) fixed by replaying them; about 450 generated sequents
  through six forms: no failed claim. **Accepted departures:** a law's claim with free variables as
  fresh constants (valid exactly when the closure is), LJ's attempt bounded by `LAW_WORK` with LK
  after it. Full check passed on `main`; pushed (`wssxzotu`). In its worker: **77b**, Herbrand's
  theorem with a deskolemized LK certificate, the negative translations at first order, Craig
  interpolants at first order, the docs.
- 2026-11-22, about 14:50: **76b reviewed and pushed; 76c started.** 76b (Opus, high; the full panel
  and the reviewer on Fable): Kripke models with growing domains (`KripkeStructure`, wire level 27,
  the forcing check the one trust) found by a bounded SAT search (`--model-worlds`) for
  intuitionistic and minimal logic, raced beside the embedding in the command on one of its threads.
  ILTP's first-order problems at 2 s, intuitionistic: 324 refuted (93 of 94 Non-Theorems), every one
  of nanoCoP-i's 86 and iLeanCoP's 74 among them; the library's default 226 proved and 304 refuted
  (75d: 109). The panel found no wrong "not valid" (620 000 pairs; exact agreement with a brute-force
  enumerator of every model within the bounds); a panic (`--model-size 0`), the protocol passing a
  forged Kripke model, uncounted passes and the text's size fixed. **Accepted departures:** the race
  costs a long theorem 1–3 % (from 12–17 % before the reviewer's finding); the batch does not race
  yet (a later fixup); the classical sizes first at each level; Glivenko's failure pinned as unknown
  (no finite model exists). Full check passed; pushed (`xukuqmwp`). In its worker: **76c**, the Rocq
  side in rocq-deduxit (first-order Kripke semantics, LJ/LM soundness, the infinite model refuting
  Glivenko's failure formulas) and the deduxit side (certificates of model refutations, drawings,
  docs); no `Admitted`, a lemma that does not close reported (a Fable switch would need the author).
- 2026-11-22, about 15:30: **76c switched to Fable 5.2** on the author's word ("Switch it to
  Fable"), from its next turn on (the row allows Fable for the Rocq lemmas). Its reviewer and the
  panel's argument member then run on Opus at high, never the writer's model.
- 2026-11-22, about 16:00: **77b reviewed and pushed; 78b started.** 77b (Opus, high; the reviewer
  on Fable at medium): the negative translations at first order (Kuroda's `¬¬` after each `∀`,
  Gödel–Gentzen's `∃` as `¬∀¬`, Kolmogorov's; Glivenko's refuses first order); Herbrand's theorem
  (`deduxit herbrand`, `ordinary.instances`, wire level 28): ground instances level by level, the
  SAT solver's checked refutation cut to the instances it needs, and a **deskolemized derivation of
  LK of the sequent as written**, checked (2 000 generated sequents: all 402 classically valid ones
  derived and checked); Craig interpolants at first order in LK, LJ and LM (terms of one half's names
  bound by their own quantifiers, the eigenvariable conditions kept; a latent fault fixed, the root's
  halves read by position). The reviewer's four Herbrand findings fixed with tests. **Accepted
  departures:** where a bound refuses the derivation, the valid verdict carries the instances'
  checked clausal proof (Skolem's theorem and the clausal form's structural check); Herbrand answers
  unknown where `prove` gives a countermodel; the witnesses are every kept instance's terms. The web
  module's ceiling raised to 2 800 000. Full check passed; pushed (`tpnruzyx`). Step 77 is complete
  but for 77c (Glivenko's failure, after 76c's Rocq lemma). In its worker: **78b**, first-order
  resolution, from 78a's design section B while 78a finishes.
- 2026-11-22, about 17:45: **76c reviewed; step 76 complete once it lands; 77c started.** 76c (Opus
  high, then Fable 5.2 from the panel's findings on at the author's word; reviewer and argument
  member on Opus): in rocq-deduxit (`vmoknupz`, pushed), a first-order Kripke semantics with growing
  domains and finite structures (`FirstOrderFormulas`, `FirstOrderCalculus`, `FirstOrderKripke`,
  `FirstOrderClassical`, `FirstOrderCheck`): persistence, LJ/LM and LK soundness, boolean checks
  reflected (`fo_classical_refutation`, `fo_kripke_refutation`, fast variants proved equal), and the
  chain model with `chain_excluded_middle` and `chain_double_negation_shift`; no `Admitted`, no
  axiom, every new theorem closed. In deduxit: the Rocq writer of model refutations, their drawings
  in SVG, LaTeX and Typst, the command's and the protocol's draw, export and certificate; 158 ILTP
  certificates compile (60 classical, 98 intuitionistic). The panel found no false certificate (788
  generated, 125 ILTP, each against its own writer); its findings (Rocq not stopping early, a table
  listed twice, unused symbols' tables, cut-free statements, domains too large for Rocq, the layout's
  sizes, 76b's unbounded passes) fixed. deduxit's lock moved to the library (`nwmlkvvt`, it was at
  0.6.0's commit); the chain's check on `ci/step-76c`, then `main`. **rocq-deduxit needs its tag
  before 0.8.0's** (the author's). In its worker, back on Opus: **77c**, Glivenko's failure shown with
  the chain lemmas; step 77 completes with it.
- 2026-11-22, about 19:05: **78b reviewed and pushed; fixup-23 started.** 78b (Opus, high; the full
  panel and the reviewer on Fable at medium): first-order resolution (`ordinary::resolution::first_order`,
  `deduxit resolve` on a first-order sequent, `ordinary.resolve`, wire level 29): clauses from 77a's
  clausal form, binary resolution with the shared unifier and factoring through one inference
  function, a given-clause search with subsumption and a set of support, a checker that recomputes
  every unifier, and the read-back to a deskolemized LK derivation (77b's). The panel found no unsound
  answer (5 269 command-line sequents, 997 library runs, 53 706 random inferences against its own
  resolution); its findings (a given `□`, a term exponential as a tree, an open witness, the
  protocol's substring test, Herbrand's stop) fixed with tests; it also fixed 77b's Herbrand read-back,
  whose overreach the reviewer caught and which is repaired. **Accepted departures:** a saturated set
  answers unknown (no model built); the set of support found by text; where the read-back does not
  reach, the verdict rests on the checked refutation and the clausal rewrite. The web module's ceiling
  raised to 2 875 000. Full check passed; pushed (`lrowvknq`). 78b created
  `plan/reports/78-equality-resolution.md`, which 78a creates too: its rebase merges them, 78a's
  section first. In its worker while 78c waits on 78a: **fixup-23**, the connection prover bounded
  in the library's default (76a's open item) and the batch's race at first order (76b's).
- 2026-11-22, about 19:30: **77c reviewed; step 77 complete once it lands; fixup-24 started.** 77c
  (Opus, high; the reviewer on Fable): `Error::GlivenkoFirstOrder` (code `glivenko_first_order`)
  where deduxit meets Glivenko's translation of a first-order sequent (`translate`, `compare`, `seq
  translate --by glivenko`, `ordinary.translate`): it names the two formulas, says why no finite
  Kripke model refutes them, describes the infinite chain and cites 76c's `chain_excluded_middle` and
  `chain_double_negation_shift`, pointing to Kuroda's translation; the manual's transformations
  chapter shows it. The reviewer's finding (the shift written `∀x. ¬¬p(x) → ¬¬∀x. p(x)` reads in
  deduxit's syntax as another, refutable formula) fixed everywhere in deduxit as
  `(∀x. ¬¬p(x)) → ¬¬(∀x. p(x))`. Rebased onto 78b; its check on `ci/step-77c`, then `main`.
  **Step 77 complete** with it. In its worker: **fixup-24**, the shift's spelling in rocq-deduxit's
  comments (before the library's tag) and Herbrand's read-back within the memory bound with a witness
  set per quantifier (78b's panel's open items).
- 2026-11-22, about 19:55: **78a reviewed and pushed; 78c started.** 78a (Opus, high; the full
  panel and the reviewer on Fable): `=` and `!=` read natively and in TPTP, decided by their axioms
  (reflexivity, symmetry, transitivity, a congruence per symbol) appended as hypotheses in one place
  (`ordinary::equality::with_axioms`), every method, every logic; "not valid" only with a checked
  structure that reads `=` as identity (grounding's and the model search's divided by `=`), else
  unknown; TPTP `cnf` and `prove --szs`; 78b's resolution adds the axioms at its door. ILTP's 1 730
  equality problems, all refused before: classical default 321 valid, 18 not valid; intuitionistic
  103 and 18; the model search alone refutes 105; no verdict against a status. The panel and the
  reviewer found no wrong verdict; their findings (an unchecked "not valid" at a bound, the
  methods' own doors, uncharged axioms, a quadratic scan) fixed. **Accepted departures:** no
  `Outcome` field for the axioms; the SZS line last; `seq print --logic` shows the axioms; the linear
  reader's `=`. read-tptp +1.2 %, within the ceiling. Full check passed; pushed (`wzvqwqso`). In its
  worker: **78c**, the comparison with leanCoP, nanoCoP and iLeanCoP on the equality problems deciding
  any native rule (paramodulation in resolution the candidate), 78a's follow-ups, D19 for `=` after
  fixup-23, the docs; step 78 complete with it.
- 2026-11-22, about 21:35: **fixup-23 reviewed.** (Opus, high; the reviewer on Fable.) The library's
  default connection prover at first order is bounded by work (2²⁶ steps, 1.57 times the most any
  ILTP theorem takes with the equality axioms), so the embedding and the model search are reached
  where the library runs without a clock; on one thread `prove` and every batch entry ask the model
  search first (5 % of the time) for a first-order intuitionistic or minimal sequent, the race kept
  with more threads. ILTP's 2 670 first-order problems at 2 s: no verdict lost, 1 006 proved against
  1 003. The reviewer's findings (Ctrl-C during the grace, the notice, a test that passed without the
  change) fixed. **Left open:** the brief's irreflexive transitive serial relation still takes 102 s to
  give way, since a step there costs ten times more; a bound counting the unifier's work is a change of
  the prover's measure. Full check passed on `luxmwxss`. The push (`rtsztskz`) waits for the keys,
  which locked; 78c rebases onto it meanwhile.
- 2026-11-22, about 22:50: **fixup-24 reviewed.** (Opus, high; the reviewer on Fable.) rocq-deduxit's
  comments write the double-negation shift with its brackets (`vxkypqzt`, pushed; the lock moved).
  Herbrand's instance search and read-back keep to the memory bound (78b's 1 500-variable witness
  261 MB to 91 MB under 128 MiB, a clausal proof where the derivation does not fit) and name the
  caller's bound; each quantifier tries the witnesses its instances give first (six nested `∀` over
  six constants through `resolve` 60 s to 0.01 s; ILTP's first-order problems through `herbrand`: no
  verdict or derivation lost, 20 derivations gained, the shared ones 2.5 times fewer inferences). The
  reviewer's three findings (the share named, the solver's copy uncharged, a charge that refused a
  derivation that fits) fixed. Full check passed before the rebase onto fixup-23; the combined head
  goes through `push-ci`. **For later:** 77a's clausal normal form overruns its bounds on many
  hypotheses (1 500 reached 54 GB uncapped): a fixup.
- 2026-11-22, about 22:55: **fixup-25 started** in fixup-23's worker: 77a's clausal normal form
  within its time, work and memory bounds (fixup-24's finding).
- 2026-11-23, about 00:10: **78c reviewed; step 78 complete once it lands.** 78c (Opus, high; the full
  panel and the reviewer on Fable). The comparison on every fourth of ILTP's 1 730 equality problems
  (433): leanCoP 134, nanoCoP 115, deduxit's connection prover 88 classically; iLeanCoP 90, nanoCoP-i
  87, deduxit 32 intuitionistically; no verdict against a status. All of Otten's provers use the axioms
  too, so the gap is the search: **no native rule in the connection prover** (`later.md`).
  **Paramodulation in first-order resolution** (the default, `--equality axioms` the other), checked
  by recomputing each rewrite, with reflexivity alone (Brand); `a = b ⊢ a = c` saturates at once. The
  command adds the axioms where it decides (`resolve` and the transformations read the sequent as
  written); `grade` accepts the axioms; linear text reads and writes `=`; grounding and the model
  search stop at their bounds (100 s to 1.8 s on a 4 000-argument congruence). D19: the
  intuitionistic connection prover shared before the embedding gained 36 and lost 28, so not taken
  (a race in the command recorded in `later.md`). The panel and the reviewer found no unsound answer;
  their findings (an eigenvariable skipped as a place, the walk unbounded and without the stop, a
  step that counted places, the schema) fixed. `read-text`'s ceiling raised to 12 591 991 in a commit
  of its own. **Accepted departures:** reflexivity alone beside paramodulation; the comparison on a
  quarter of the problems. **For later:** `--method connection` on a 3 000-argument congruence runs
  41 s and 2.6 GB at a 2 s limit (the matrix build asks no stop). Full check passed on fixup-23's head;
  rebased onto fixup-24 without a conflict, the combined head through `push-ci`. **Step 78 complete.**
  Next: step 80, the release of 0.8.0.
- 2026-11-23, about 00:25: **78c on `main`; a red `main` for 25 minutes; step 80 started.** 78c's
  combined head failed CI in one call of the behaviour lock (`resolve-equality-axioms`, written by 78c
  before fixup-24 shortened Herbrand's read-back: 209 inferences, now 116, the verdict alike). I pushed
  the plan commit above it before reading `push-ci`'s verdict, which put the failing head on `main`;
  the lock reblessed in a commit of its own (`uwrmtmpk`), the CLI's tests passed here, every other job
  had passed on the same tree, pushed. Lesson kept: read `push-ci`'s last line before any push above
  its head. In fixup-24's worker: **step 80**, the release of 0.8.0 prepared (both repositories, up to
  the tags, which are the author's).
- 2026-11-23, about 00:25: **fixup-26 started; no new session after step 80** (the author: "Please
  don't start any new session after session 80 finishes"). fixup-26 (in 78c's worker): the connection
  provers' setup within its bounds (78c's reviewer's note). Step 80, fixup-25 and fixup-26 finish and
  are reviewed and pushed; after 80 nothing new starts until the author says go.
- 2026-11-23, about 01:05: **80 reviewed; 0.8.0 ready for the author's tags.** 80 (Opus, high; the
  reviewer on Fable): the versions 0.8.0 (the lock's outcome version blessed in its own commit),
  `breaks 0.7.0` covered, `status.md`, README, the guide, the changelog dated 2026-11-23 with what
  breaks and wire levels 25 to 29, the release workflow's dry run (the tag check, the crate
  selection: `deduxit` and `deduxit-cli` through Trusted Publishing), the release notes and the
  checklist (`plan/notes/release-0.8.0.md`), the state of `later.md`'s items; rocq-deduxit's release
  commit (`zxknsvsx`, its CHANGELOG, CITATION and opam file 0.8.0). The reviewer's five findings, all
  in the release's text, fixed. rocq-deduxit's release commit pushed (`e3eecb30`); deduxit's lock
  moved to it below `zpxsuouq` (which names rocq-deduxit 0.8.0 in the certificates); the chain
  through `push-ci`, then `main`. **Waiting for the author:** rocq-deduxit's tag `v0.8.0` at
  `e3eecb30`, then deduxit's tag `v0.8.0`, then the crates.io approval; the opam submission can go
  now, theirs. fixup-25 and fixup-26 fold their entries into 0.8.0's section if they land before
  deduxit's tag. Per the author, nothing new starts.
- 2026-11-23, about 02:05: **fixup-25 reviewed and pushed.** (Opus, high; the reviewer on Fable.) The
  clausal normal form keeps to its bounds: each law's claim is checked in an arena of its own (it
  copied the whole growing arena per step, cubic in memory: the 54 GB), the printer keeps no setup per
  formula (cubic in time: `herbrand` on 1 500 hypotheses 119 s to 3.2 s), the read-back charges the
  instances it adds, and the CLI's step listing stops at the time and memory limits. 300 hypotheses
  711 MB to 179 MB; 1 500 ends unknown at the limit in 125 MB where it hit a 4 GB cap. ILTP through
  `herbrand`: no answer or derivation lost. Its changelog entry is in 0.8.0's section. Full check
  passed on the release chain; pushed (`rpxqkmlz`). **For later:** the clausal form's claims decided
  through Herbrand's instances (300 hypotheses: 54 s by the connection prover, 0.4 s by `herbrand`).
- 2026-11-23, about 05:05: **fixup-26 reviewed.** (Opus, high; the reviewer on Fable.) The connection
  prover's setup and read-back keep to the stop and the memory bound: the classical read-back
  expanded a whole branch of quantifier steps before asking the stop and charged only its
  inferences (congruence of 3 000 arguments at `--timeout 2s`: 20 s and 2.5 GB, now 2.1 s and
  164 MB); the matrix's walks ask the stop by their work and lose a quadratic pass; grounding's test
  counts its work truly (predicate of 4 000 at 0.1 s: 1.3 s to 0.2 s). ILTP through `--engines
  connection`, both logics: no verdict lost, equal counters on every row decided alike. The
  reviewer's four findings (an axiom's weakenings uncharged, three quadratic spots in the matrix, a
  test that did not pin its polls, a misstated figure) fixed. Its changelog in 0.8.0's section. Full
  check passed on `wxwmmvuy`; the push (`uorkokwz`) waits for the keys. **0.8.0's content is complete
  with it; the tags wait for the author.**
- 2026-11-23, about 09:20: **0.8.0 tagged** (the author's yes to each). The warm loop had ended at
  gpg-agent's 24 h cap at 21:30 and I did not restart it after the author's unlock at 22:45, so the
  keys lapsed overnight and fixup-26's push waited until the morning (restarted at once after the
  unlock now; recorded). fixup-26 pushed (`rvttzrzy`), CI green on `b3c7fcd3`. **rocq-deduxit
  `v0.8.0`**: a signed tag object at `e3eecb30`, verified; its release workflow passed (the tag, the
  full check, the docs on Pages, the GitHub release). **deduxit `v0.8.0`**: a signed tag object at
  `b3c7fcd3`, verified; the release workflow runs, its publish waiting for the author's approval in
  `crates-io`. The payloads and tag objects are kept in `~/Projects/own/deduxit-release-0.8.0/`.
- 2026-11-23, about 09:50: **0.8.0 released.** deduxit's release workflow passed every job (the tag,
  the checks, the archives and packages, `cargo publish` after the author's approval, the GitHub
  release with 17 assets); `deduxit` and `deduxit-cli` 0.8.0 are on crates.io; `install.yml` runs on
  the release's files. Per the author, nothing new starts until they say go; next by the plan: the
  planning step that re-surveys `later.md` and research, step 79 with the author's redesign, the opam
  submission when the author chooses.
- 2026-11-24: **The web redesign, from scratch** (the author: "I'd like to start kind of from
  scratch"). Claude Design now lives in Claude as the Design artifact type (standalone
  claude.ai/design closes on 14 December 2026), so the design is done in a Claude Code session of
  its own in the client repository, which the author leads: users and problems first, directions
  as Design artifacts, the core interaction prototyped in the real client, the decisions in
  `design/redesign.md` there; the old design (D1 to D60) is background only. The brief is
  `plan/web/redesign-brief.md`. The app could not start a session in `deduxit.github.io` (no session
  opened there yet), so the author opens it. Step 79's prompt comes from its result.
- 2026-11-24, about 11:30: **deduxit-orchestrator-2 stands in as the planning session** (Opus,
  high; the author's word, from `plan/notes/handoff-2026-11-24.md`); no step or fixup starts until
  the author's go. **Zenodo**: both `v0.8.0` releases joined their concepts (deduxit 24459532
  under 23448588, rocq-deduxit 24458946 under 23899109), and both concept DOIs resolve to them.
  **The install check**: the re-run of the scheduled run of 2026-11-23 (run 45237004118, attempt
  2) passed every job, the macOS x86_64 archives included; the first failure was the runner.
  **Housekeeping**: 23 empty workspaces of finished steps removed (deduxit's `wt-jovial-jones` and
  `wt-step-54s-b2`, rocq-deduxit's five `step*`, the client's sixteen `step*`, `ci-fix` and
  `fixband`; only build caches in them); the workers' four kept, and the client's
  `wt-redesign-9876bc` (empty, from the first attempt at the redesign session) kept until the
  author says that session is gone; the probe `uworquvp` abandoned. **The web redesign** started at
  the author's request: session `web-redesign` (`local_580488fc`, Fable 5.2 at high, started on
  Opus and switched before its brief), in the client's workspace `wt-redesign-291b11` on
  `main@origin`, brief `plan/web/redesign-brief.md`; the author leads it.
- 2026-11-25: **The redesign is settled** (session `web-redesign`, `local_580488fc`, Fable 5.2):
  `design/redesign.md`, the guide of 807 lines with 28 boards on one canvas, and its working notes,
  on the client's change `ottzpzmk` in `wt-redesign-291b11`, unpushed (87 commits, unsigned until
  the key is unlocked). Three wishes of the author's from it went to `later.md`: a call that lists
  every candidate rule with why it is refused (legal steps only), untyped lambda calculi as a
  second axis, and System F as a maybe beside them. **Step 79's prompt** written at the author's
  request, `plan/79-page-redesign.md`: five sessions on the redesign's chain, the site unchanged
  until the author approves the built page; it drops the guide's line that a split says whether
  its premises can close (the author's narrowing). No session started: the author's go is still
  awaited.
- 2026-11-25, about 23:20: **Session 79a started** (`step-79a`, `local_9dfa5c8f`, Opus 5.5 at high,
  cores 4 to 9, brief `/tmp/linlog-handoff/start-79a.md`), at the author's go, on the client's
  redesign chain (`ottzpzmk`). **The author's standing go**: "You have my go to start the remaining
  steps (including fixups) as soon as they're ready". So 79b to 79e start one after another as each
  review frees the slot, and a fixup a review finds starts when its brief is ready. Still waiting
  for the author's own word: the planning re-survey of `later.md`, opam, the baseline night, the
  tags, and the client's `main`, which moves only when the author approves the built page.
- 2026-11-25, about 23:40: **fixup-27 started** (`local_2063af4c`, Opus 5.5 at high, cores 10 to 15,
  brief `/tmp/linlog-handoff/start-fixup-27.md`): every dependency of deduxit, rocq-deduxit and the
  client by `update-deps`, at the author's request ("a comprehensive dependency update"). The
  planning session pushes rocq-deduxit and deduxit as each is ready, deduxit after `push-ci`. **The
  client's dependency updates go to its `main` when verified** (the author: "Push them when ready"),
  the one exception to the freeze; step 79's chain is rebased onto them when it lands.
- 2026-11-25, about 23:55: **The client follows the author's stack spec**
  (`~/Projects/own/website-stack/stack-spec.md`, the author's request). It already does on every
  point (Astro 7, Solid 1.9, Tailwind 4 through Vite, TypeScript 6, Biome 2, Vitest 5 with
  fast-check, Playwright from nixpkgs, `importNpmLock`, the `.npmrc` settings, the `style` and CSP
  hash checks, crane for the module) but hosting: **it stays on GitHub Pages** (the author), recorded
  as the client's §5.1 in its new `docs/stack-spec.md` (client change `uxtxusrn`, unpushed, to go
  with fixup-27's client push): the CSP stays a `<meta>` element, CI deploys. The client's
  references moved from `website/docs/stack-spec.md` to `website-stack`. `lucide-solid` leaves in
  step 79 (§1.6; the guide draws its own icons), added to its prompt and sent to 79a; fixup-27 runs
  the spec's Solid 2.0 check at the client's update.
- 2026-11-26, about 00:05: **fixup-27's rocq-deduxit part pushed**: `main@origin` is `uytplsqq`
  (20b1a20f): shfmt's two-space indent and `-s` written out (treefmt-nix's new defaults are tabs),
  `flake.lock: Update` (nixpkgs to 2026-11-22, treefmt-nix), `install-nix-action` v31.11.5 (released
  2026-11-11, past the age gate). Its `nix flake check` passed at the lock, actionlint and treefmt at
  the head; CI runs on the push.
- 2026-11-26, about 00:50: **The author hands over unattended** ("continue as planned; consider
  yourself unattended"). **fixup-27's deduxit part pushed**: `main@origin` is `urzxlzqy` (a5118a71)
  after the full check on GitHub passed (run 45721959978): `Cargo update` (28 crates within their
  majors), shfmt's settings written out, `flake.lock: Update` (crane, nixpkgs to 2026-11-22,
  rust-overlay, treefmt-nix, rocq-deduxit at `uytplsqq`; rustc stays 1.100.0), the fuzz nightly
  2026-11-25 and its lock, `install-nix-action` v31.11.5. No major release taken: `resvg` 0.50 waits
  for `krilla-svg`, `skrifa` 0.50 for `krilla`, `minicov` is `wasm-bindgen-test`'s exact pin.
  79a nudged to commit in units (72 files uncommitted after 80 minutes).
- 2026-11-26, about 01:20: **fixup-27's client part pushed**: the client's `main@origin` is
  `tnvosplw` (deefed62): the stack record (`uxtxusrn`), the npm updates (Astro 7.4.11, Solid 1.9.19,
  `@astrojs/solid-js` 7.1.5, Tailwind 4.3.5, Vitest 5.1.0, `lucide-solid` 1.72.0), `install-nix-action`
  v31.11.5, shfmt's settings; its full check passed. **Decided (unattended): the client's flake lock
  is held for step 79**, since deduxit's `about` now lists the five first-order normal forms and the
  client's test that the page offers every listed form fails until the page does; 79c moves the
  input and adds them (step 79's prompt says so). Solid 2.0's two conditions both fail (2.0.0 is
  under 14 days old; `@astrojs/solid-js` 7.1.6 still peers `^1.9.13`). The redesign chain is rebased
  onto the client's new `main` at 79a's review.
- 2026-11-26, about 01:40: **fixup-27 reviewed, complete** (report `vxkmswps` in
  `plan/reports/fixups.md`): all three repositories updated and pushed (rocq-deduxit `uytplsqq`,
  deduxit `urzxlzqy`, the client `tnvosplw`); every claim of its report matches the diffs and the
  runs. Held: resvg 0.50 (krilla-svg), skrifa 0.50 (krilla), minicov (wasm-bindgen-test's pin),
  install-nix-action v32 (under fourteen days), and the client's flake lock with its Biome override
  (step 79). **Decided (unattended)**: its two findings go with 79c's lock move, in step 79's prompt:
  the Biome cache test of the client's `flake.md` becomes the store path's lookup, and the client's
  `flake.nix` comment stops claiming the followed inputs are past fourteen days (they follow
  deduxit's lock; the gate is npm's and the actions'), rather than holding deduxit's flake inputs
  back by age, which neither the skill nor the stack spec asks.
- 2026-11-26, about 01:45: **Session 79a reviewed, complete** (`local_9dfa5c8f`; report `ytkpvopq`,
  `rolnlosz`): the page's frame on the redesign chain in the client (`nrynynyl` the fonts, `lqzlonkr`
  the frame in one commit whose units depend on one another, `ruoyqrpt` the rules, `lqyuxrrm` the
  reviewer's findings, `qykrxzmt`, `wxknvkvo`). Checked here: the report against the commits, the
  screenshots at 1280 by 800 and 390 by 844 against the guide. **The redesign chain rebased** onto
  the client's `main` (`tnvosplw`): `package.json` merged (79a's fonts, fixup-27's versions), the
  lock made again by npm (`npm install`/`uninstall --package-lock-only` of the fonts on main's lock),
  and the client's full `nix flake check` passed at the rebased head (all checks, e2e among them).
  **Held for the author**: 79a's five departures (the colour `good`, lapis and the nets' blue, the
  touch toggles' 44, the rule labels' zoom floor, the fragment no longer shown). **Decided
  (unattended)**: a chip gets a close button with Undo and the key `W` (79d), since the guide gives
  no way to close one sequent; `lucide-solid` leaves in 79e. Step 79's prompt has "What 79a left".
- 2026-11-26, about 03:25: **Session 79b reviewed, complete** (`local_9dfa5c8f`, 01:47 to 03:25;
  report `yvoslsrz`): the rule popover with greyed rules and their reasons, splits and cut, the
  goal's menu at ⊢, undo and Steps, the hint, Close all with a budget, the no-proof marking, the
  toggles, the guide's sentences and the tour, on the redesign chain (`yppuwptt` to `wvwoxywp`; the
  proving units share their files hunk by hunk, so `mwypvqrk` holds them, its body listing each).
  Measured on the 514 stored problems: the press to the popover a median of 14.9 ms (slowest 20.4),
  the marking 3.9 ms after a step (slowest 8.7). A first-time Sonnet agent proved two sequents by
  hand in about 38 actions; three of its findings fixed. `fresh-reviewer` found six faults and a
  gap, six fixed (the ordinary replay's rule among them). Checked here: the report against the
  commits, and the client's full `nix flake check` at `wvwoxywp` (every check already built for that
  tree, all passed). **Held for the author**: its six departures (a view beside as a chip, natural
  deduction's `?` with Prove apart alone, "Use its proof" only for the proof made apart, Steps by
  goal number, the engine choice for the visit, a replay keeping every step that holds) and the
  first-time task's points 4 and 5.
- 2026-11-26, about 04:00: **79c's deduxit part pushed**: `nxtmowyn`, the bindings' call
  `ordinary_structure` (`FiniteCountermodel::check`, each formula alone by `Structure::refutes`) and
  `ordinary_close`/`ordinary_hint` answering a first-order goal by `Method::Models` (beyond the
  brief, accepted: the goal state refuses first-order close and hint, so the page had no structure to
  start from). Reviewed here, full check on GitHub's runners (run 45745798518), `main@origin`
  `7e974ff9`.
- 2026-11-26, about 04:30: **Session 79c reviewed, complete** (`local_9dfa5c8f`, 03:35 to 04:30;
  report `opryloqq`): the witness box in the rule popover (∃R, ∀L, in the ordinary suite too), the
  linear replay lettering its witnesses, the countermodel view `⊭` (a finite structure edited and
  checked formula by formula, Undo and Redo; the propositional and modal models in it), the client's
  `deduxit` input moved to `nxtmowyn` (`lxsllkyr`) with the five first-order normal forms, the Biome
  override dropped, the flake rules' cache test and `flake.nix`'s comment corrected; on the redesign
  chain `ppqqvnlp` to `uprvlrlk`. `fresh-reviewer` found three faults (a structure unchecked after an
  eigenvariable, a false sentence for a Kripke model with growing domains, the view outliving its
  sequent), all fixed and tested. Checked here: the report against the commits, the lock's `deduxit`
  rev, and the client's full `nix flake check` at `uprvlrlk` (all 16 checks built for that tree,
  passed). **Held for the author**: its departures (the first-order close and hint; a Kripke model
  with growing domains named, not drawn; an ordinary replay leaving witnesses open, which a library
  call writing an inference's term would make exact; the modal panel's drawing until 79d).
- 2026-11-26, about 05:55: **Session 79d reviewed, complete** (`local_9dfa5c8f`, 04:40 to 05:55;
  report `vusrlknq`): "+ view" by group with faint entries' reasons; one chip per sequent, a calculus
  beside, a copy and modal "Prove step by step" as cells of its rail; every view of D13 and D14
  (truth table, tableau by search and by hand, resolution three ways, normal forms by step, the
  interpolant, a model of one's own, the countermodel one per proof, the translations with "Prove it
  in", cut elimination and the λ-term joined to their proof), views out of date with Update or Start
  again; the graph of views as the rail's first cell; a chip's close, `W` and Delete, with Undo;
  modal systems by their conditions; lambda-terms with Untyped inactive; the old sheets, the typed
  tableau and the selects gone. No library or bindings change. On the redesign chain `syltuoly` to
  `oxulwxrx`. `fresh-reviewer` found six points, five fixed. Checked here: the report against the
  commits and the client's full `nix flake check` at `oxulwxrx` (all 16 checks built for that tree,
  passed). **Held for the author**: its three departures (a fifth group "From this proof"; the
  chip's close a hidden target, since a tab list holds tabs alone; a view out of date in `soft`).
  **Decided (unattended)**: the More menu gets "Close this sequent", a real button, so a screen
  reader on a touch screen can close one (79e). 79e also takes 79d's three small faults and the
  three tests that passed only on a retry (the prompt's "What 79b to 79d left").
- 2026-11-26, about 07:25: **Session 79e reviewed, complete; step 79 built** (`local_9dfa5c8f`,
  06:05 to 07:25; report `knwvxmyt`): the Export panel (entries with their signs, each setting a
  deduxit style option, the text shown, Copy and Save, for the view shown), course packs (the form
  in Export, one chip and a page for the student; hand-in links and files open as packs, the check
  view gone), the Settings page as D10 with the search per logic, Rocq's logo as the one third-party
  file (the client's licence rule and check changed), every icon the page's own sign and
  `lucide-solid` gone, More's "Close this sequent", 79d's three faults, and the three retry-only
  tests fixed at their cause (the page `aria-busy` until its start settles). No library or bindings
  change. On the redesign chain `onmrpvus` to `svusqksw`. `fresh-reviewer` found three faults and a
  question, all answered; a Sonnet agent walked the page at fifteen sizes. Checked here: the report
  against the commits and the client's full `nix flake check` at `svusqksw` (all 16 checks built for
  that tree, passed; the session's runs had none flaky). The report ends with "Before approving the
  page", every departure of 79a to 79e in one list. **Left open, to fixup-28** (decided unattended,
  under the author's standing go: the page should be whole before the author looks): the frame's
  faults the walk found (the zoom group under the bottom box or a note at medium widths, the new tab
  view's four logics at 600 to 840, the sheets' close focusable where not drawn, More covered at
  200 % zoom) and Export for natural deduction, modal and lambda views (`rules_export`,
  `modal_export`, `lambda_export`). The client's `main` waits for the author's approval of the page.
- 2026-11-26, about 08:05: **fixup-28 reviewed, complete; the page waits for the author's
  approval** (`local_9dfa5c8f`, 07:35 to 08:05; report `vrslnlsu`, which also updates "Before
  approving the page"): the bottom box and its notes give way to the zoom group, the new tab view's
  logics two by two on a stage under 51rem, a sheet's close out of the tab order where not drawn, a
  compact window under 480 high scrolling up and down, panels ending above the box and a phone's sheet
  hiding the zoom; Export writes natural deduction, a modal decision and a lambda-term through their
  own calls. On the redesign chain `lqynnsvr` to `ynvuuuyn`; a scripted walk at 79e's fifteen sizes,
  light and dark, found nothing. `fresh-reviewer`: three findings fixed, two questions answered.
  Checked here: the report against the commits and the client's full `nix flake check` at
  `ynvuuuyn` (all 16 checks built for that tree, passed). **Held for the author**: its one departure
  (the logics two by two below 51rem) with every departure of 79a to 79e, in "Before approving the
  page" of `plan/reports/79-page-redesign.md`. Nothing further is started on the page until the
  author has looked.
- 2026-11-26, about 08:30: **The author approves the page; step 79 done.** The client's `main`
  pushed to `ynvuuuyn` (a fast-forward from `tnvosplw`'s successor `deefed62`), its CI and Pages
  deploy started (run 45779545265). The author's answers to the departures are in step 79's prompt,
  "The author's review": the chip's close stands; natural deduction gets a search through translated
  sequent proofs (step 83); a first-order goal is closed the idiomatic way, proof search then a
  countermodel (step 82); Steps by the idiomatic naming, "Use its proof" up to the order of formulas,
  and the automatic search naming its engine (fixup-29); "+ view"'s fifth group asked again; every
  other departure stands. The three library wishes, "do all of them": steps 81 (every candidate rule
  with its reason, a step's term written out) and 84 (untyped lambda calculi). Steps 81 to 84
  written and added to the table. **Housekeeping**: six workspaces of ended sessions removed (deduxit
  `wt-step-54s-c1`, `58a`, `58b`, `78a`, `fixup-27`; the client's `wt-redesign-291b11`), each holding
  only build caches (about 550 GB). The client's freeze ends: its work goes to its `main` after
  review, as deduxit's does.
- 2026-11-26, about 08:40: **fixup-29 and step 81 started** (`local_c4869735` on cores 10-15,
  `local_9dfa5c8f` on cores 4-9). The client's CI and Pages deploy of the approved page passed (run
  45779545265); the page is live.
- 2026-11-26, about 09:00: **System F taken as step 85** (the author: "system F should also be done.
  Maybe type inference is not necessary, but type checking should be doable"): `85-system-f.md`,
  checking only, after 84. **The author starts 82 to 85 from the first account**: no new step from
  here. `plan/notes/handoff-2026-11-26.md` hands the planning session back (what runs, what is
  written, what waits).
- 2026-11-26, about 09:15: **No suite is the main one** (the author: "linear logic is not the
  'main' anymore. so don't highlight it particularly"): a bullet of `.claude/rules/writing.md`;
  README, the manual's "Getting started" and the guide still lead with linear logic, queued as
  fixup-30 in the handoff note.
- 2026-11-26, about 09:45: **fixup-29 reviewed, complete; pushed** (`local_c4869735`, 08:40 to
  09:45; report `mvrymyqk`): Steps names a step by its rule and principal formula ("⊗ on B ⊗ A",
  thirteen sources read: textbooks label by rule, tools pick by formula, none by goal number); "Use
  its proof" offered for every proof made apart of the goal's formulas in any order (found by text,
  eigenvariables by path, no unification; the ordered calculi in the goal's order only); a search's
  close and Hint name the engine. `fresh-reviewer`: five findings fixed, four questions answered.
  Checked here: the report against the commits and the client's full `nix flake check` at
  `xxslynwr` (all 16 checks built for that tree, passed). The client's `main` is `xxslynwr`. Left
  open: an ordinary first-order proof in another order with other eigenvariable letters stays "Not
  used"; an ordinary Kripke countermodel names the image's engine, not the SAT solver (a bindings
  record).
- 2026-11-26, about 11:45: **Step 81 reviewed, complete; pushed** (`local_9dfa5c8f`, 08:40 to
  11:45; report `mmrusqwr`): `Interactive::candidates` in the linear, ordinary and rules sessions
  (every rule acting on a formula, `Applies`, `NeedsInput` or `Refused` with `apply`'s error; legal
  steps only), the witness, binding and step refusals with fields (`WitnessFault`, `BindingFault`,
  `StepFault`; a break, in the changelog), `ordinary::Interactive::opened_term`; the bindings' calls
  and the page's popover on them, an ordinary replay giving its witnesses. The first full check on
  GitHub (run 45788019966) failed three ways (a test missing `serialize` in its features, the web
  module 48 KB over its ceiling, the wasm32 stack exhausted in the connection prover's read-back by
  larger error frames); fixed by boxing the faults, building every test in every feature set and
  writing refusals through the text serializer, the ceiling raised by 18.6 KB to 2 900 000 bytes in a
  commit of its own; run 45797093296 passed and deduxit's `main` went to `xunrokxs`. Measured, press
  to popover on the 514 stored problems: linear median 13.9 to 12.9 ms (slowest 30.4 to 18.7),
  ordinary 15.3 to 13.2 ms (28.4 to 16.1), one call per press instead of one per rule.
  `fresh-reviewer`: three points, all answered. Checked here: the report against the commits and the
  client's full `nix flake check` at `osruxkzq` (all 16 checks built for that tree, passed). The
  client's `main` is `osruxkzq`. Left open: natural deduction's panel takes `rules_candidates` (now in
  step 83's prompt); the calculus checker's own faults are still sentences.
- 2026-11-27, about 00:23: **Back from the second account; steps 82 and 84 and fixup-30 started**
  (the author's standing go of 2026-11-25; `plan/notes/handoff-2026-11-26.md` read). Step 82 (the
  ordinary goal state: a first-order goal proved by search or refuted; cores 4-6) and step 84
  (untyped lambda calculi, the β stepper, principal types; cores 7-9) run side by side, each in a
  new session and workspace, each making its own client workspace; 84's client part waits for 82's
  and 83's page work (the table). fixup-30 (the front texts with no main suite; cores 10-12) beside
  them. Step 83 starts when 82 has landed, step 85 when 84 has.
- 2026-11-27, about 00:59: **Step 86, the audit and refactor for 0.9.0** (the author: after the
  planned steps, a comprehensive audit and refactor of the Rust and Rocq libraries: idiomatic, clean
  architecture, performance, an API others can build engines on, natural CLI, plain text; the API
  may change significantly, 0.9.0 soon; a reasonably sized workflow allowed). Researched: Anthropic's
  model and effort guidance (Opus 5.5 the default for complex agentic coding, Fable 5.2 for the most
  demanding long-horizon work, effort at its default unless work is skipped; reviewers at high), the
  verify-before-report pattern of multi-agent review, the Rust API Guidelines, the Rust Performance
  Book, clig.dev and the Rust CLI book, Rocq's opam packaging and the rocq-community templates.
  `plan/86-audit-refactor.md`: phase A (criteria, method, baselines, an API consumer test; no code,
  beside 82 to 85), phase B after 85 (finders on Opus per area, one architecture reader on Fable,
  verifiers on the other model, inventories on Sonnet; findings and one API proposal for the
  author's sign-off), phase C (the refactor as steps 87a…), phase D (the steps), then 0.9.0 (88).
  Led by the author's Fable 5.2 session "Rust and Rocq library audit"; table rows 86 to 88 added.
- 2026-11-27, about 01:00: **fixup-30 reviewed.** (Opus, high; the reviewer on Fable.) README, the
  manual's introduction (its tour now one suite at a time, ordinary logic first), the guide (its
  description and summary even, ordinary logic first-order, within its budget), the crate docs'
  front page (the `ordinary` module's docs no longer say first-order is not decided), the crates'
  descriptions, `CITATION.cff`, `deduxit --help`'s summary and CLAUDE.md's opening name the suites in
  the page's order; one changelog entry; the lock's help line reblessed in its own commit. The
  reviewer's finding (the guide said a SAT solver decides ordinary logic) fixed. **For the author:**
  `prove` without `--logic` or `--system` still reads linear logic; the session recommends keeping
  that default (scripts and the page rely on it), with a required logic flag as the alternative.
  **Left for step 86's text dimension:** the guide's reference sections 2 to 12, the manual's how-to
  order and `syntax.md` still give linear logic the most room, a restructuring rather than wording.
  Rebased onto `main` without a conflict; its head through `push-ci` (no full check ran in the session).
- 2026-11-27, about 01:02: **No default logic in 0.9.0** (the author, on fixup-30's question:
  "Require a logic flag"). Every command that reads a sequent will require the logic to be named;
  recorded in `plan/86-audit-refactor.md` as decided, designed in the audit's API proposal and built
  by the refactor's CLI session (after steps 82 to 85, whose texts touch the same pages).
- 2026-11-27, about 01:06: **Unattended** (the author: "Consider yourself unattended from now";
  decide by best judgement, research when in doubt, report afterwards; no permission prompts). The
  keys were unlocked afresh at 01:04 (good to about 01:00 on 2026-11-28) and the loop restarted;
  wake-ups at 04:07 and 04:41 resume the sessions after the usage limit's reset at 04:00. Decisions
  taken while unattended are logged here with "(decided unattended)".
- 2026-11-27, about 01:09: **The fifth baseline armed** (the author: benchmarks allowed until further
  notice, interruptible and resumable at best). (decided unattended) `bench/baseline.sh --arm --fresh`
  into `bench/results/2026-11-27/`: it starts once the machine is idle (the usage limit will stop the
  sessions), at 03:00 whatever the load, about four hours, stopped at 07:00 and resumable the next
  night. The sessions are not paused for it: if they still work at 03:00, its four streams run on
  cores 0-3 and everything else on 4-15, so its times compare with the fourth baseline
  (2026-11-02), not the third. `nix-optimise` at 03:56 (root) is not stopped and will show in its
  header. The libraries were fetched again (`bench/lltp`, `bench/iltp`). While it runs, the default
  checkout stays untouched; plan commits go in the new workspace `../deduxit-wt-planner`.
- 2026-11-27, about 04:08: **The fifth baseline taken; the sessions resumed after the weekly limit.**
  The limit stopped steps 82 and 84 and the audit session at about 01:15; the baseline started at
  01:19 on a nearly idle machine (load 1.00) and finished at 03:42 (its last part 2 h 23 min, no
  scheduled job ran, 144 rows waited for a CPU over 1 %). Every verdict agrees ("Verdicts that
  disagree: none"); the ILTP tables' only errors are the embedding's known refusal of SYN007+1.014
  at its size bound (as in `bench/defaults/`). Committed as "Benchmark baseline of 2026-11-27"
  (`yulvtvpk`) with `bench/RESULTS.md`; it is the audit's pre-refactor timing reference. At 04:07
  the limit had reset: steps 82 and 84 and the audit session were told to carry on. fixup-30's CI
  passed and it is on `main` (`oomwolur`). The audit session runs in a mode that asks before acting,
  so it may wait on the author's approvals while unattended.
- 2026-11-27, about 04:22: **Step 82's deduxit part reviewed; the audit's phase A reviewed and pushed.**
  82 (`vswlmrws`, `qtxpnvlx`): `close` and `hint` on a first-order goal search for a proof (each
  inference checked as it enters), else a finite countermodel, else unknown; a goal with an open
  witness is never refuted; the bindings take the library's answer. Its full check runs on
  `ci/step-82`; its page part next. The web module is at 2 894 918 of 2 900 000 bytes, so step 84
  will need the ceiling raised. Phase A of 86 (`kwusxuuk` to `xyzuvtux`, notes only): criteria from
  their sources, a consumer test of two toy engines on the public API with each obstacle witnessed,
  the baselines at 0.8.0's main, the method (twenty units of at most about 14 000 lines, an
  architecture reader, finders and verifiers on other models, six stages of at most ten agents,
  about 8 to 10 M tokens on Opus and 2 to 3 M on Fable). (decided unattended) The full grid, as the
  author asked for the entire libraries, gated after stage 2 by its measured use against the weekly
  limit; phase B after step 85.
- 2026-11-27, about 04:59: **Step 82 reviewed and pushed; step 83 started.** 82 (Opus, high; the
  reviewer on Fable): the ordinary goal state closes a first-order goal by proof search, each
  inference checked as it enters (`transfer`), else refutes it by a checked finite countermodel, else
  unknown; a goal with an open witness is never refuted; a graft is held to the session's bound on
  terms (the reviewer's finding, `omvzqutm`); the bindings and the page take it (a hint says its
  witness). Measured on the client's first-order problems read as ordinary ones: median 0.06 ms,
  slowest 1.5 s (intuitionistic `∀x∃y r ⊢ ∃y∀x r`: the embedding to its copy bound before the model
  search). Client full check passed (Vitest 737, Playwright 366). Pushed: deduxit `xlnuroym`, client
  `zlsovzxz`. **Left open:** a derivation's own symbols may clash with another branch's (given to 83
  as its first commit); an open witness inside a quantifier's term is not filled by search; the goal
  state does not race its methods as the command does. Step 83 in the same worker, cores 4-6.
- 2026-11-27, about 05:54: **Step 84's deduxit part pushed; step 85 started.** 84 (`puwpslqt` to
  `qqpmrwwk`): untyped calculi (unrestricted, linear, affine), `Term::reduce` (a β stepper, normal
  order by default, each redex named, ending at the normal form or not finished at a bound) and
  `Term::principal_type` (by unification, checked), the commands `term reduce` and `term infer`, the
  protocol's `lambda.reduce` and `lambda.infer` (wire level 30), the bindings; the module's ceiling
  raised to 2 950 000 bytes in a commit of its own. Rebased onto step 82 here (the changelog's
  conflict, both kept); its first CI run failed in `conventions` alone, the manual's `--steps 1`
  matching the plan-step pattern (written `--steps=1`); the rerun passed and `main` is `qqpmrwwk`.
  Its page part waits for 83's. (decided unattended) Step 85 starts now on 84's library part rather
  than after 84's page part, in fixup-30's worker (the app starts no new session from an automated
  turn), cores 10-12; its page part after 83's and 84's.
- 2026-11-27, about 07:16: **Step 83 reviewed and pushed; 84's page part started.** 83 (Opus, high; the
  reviewer on Fable): a grafted derivation's own symbols renamed apart from the session's (82's open
  item, `lpxzzsoy`); `Derivation::natural` translates a cut-free LK, LJ or LM derivation into a normal
  proof of every shipped natural deduction rule file, checked against the file (a test holds each
  file to normality); the rules suite's session closes and hints a goal through it; the bindings; the
  page's natural deduction `?` gets Close goal, Hint with Take it, Go back and the no-proof marking,
  and its steps list greys a rule that does not apply with its reason (`rules_candidates`). The
  reviewer's findings (classical hints that looped, a three-formula LK translation, a Go back race)
  fixed. With 82 and 84 the module is 2 954 598 bytes at gzip, ceiling 3 020 000. Client full check
  passed (Vitest 737, Playwright 370). Pushed: deduxit `okmktows`, client `zmvvktrn`. **Left open:** a
  hint on a deep goal costs the root's search; a translation of a derivation with cuts may keep a
  detour; the module's growth (29.3 KB) is the audit's. Step 84's page part has its go; step 85
  rebases onto 83.
- 2026-11-27, about 07:45: **Step 84 reviewed; steps 84 and 85 on `main`, with a red `main` fixed
  forward.** 84 (Opus, high; the reviewer on Fable): the page's Untyped toggle, the β stepper (Next
  step, Undo, To the end, the next redex marked) and the most general simple type; the reviewer's
  finding (the principal type's unification linked function types early and could loop) fixed in
  `przrnxvt` and tested against a textbook unifier on 3 000 random terms. Client full check passed
  (Vitest 741, Playwright 373); client `main` is `klmtowxs`. **Left open:** only β-detours are reduced
  (not pairs, `case` or the linear calculus's lets); the page replays each step from the term as read.
  85's deduxit part (System F, `kvtrwrrz` to `ylqntuov`, the module 2 987 284 bytes under 3 020 000)
  failed CI in `docs` alone: `(ΛX. M) [A]` in `term reduce`'s help read as a broken intra-doc link.
  I pushed 84's report commits stacked on it in the same command before reading that verdict, which
  put the failing chain on `main` again (the lesson of 2026-11-23 not kept: a push above a `push-ci`
  head now waits for its verdict in a command of its own). Fixed forward: the redex written as code,
  the docs with `-D warnings`, the lock and README's tests passing here, every other job having passed
  on the same tree; pushed directly.
- 2026-11-27, about 07:57: **Step 85 reviewed and pushed; steps 81 to 85 complete.** 85 (Opus, high;
  the reviewer on Fable): System F, Church style (types with `∀`, type abstraction and application,
  checking in the unrestricted, linear and affine calculi, the typing derivation drawn and exported,
  type β in the stepper, no inference); the reviewer's soundness finding (a JSON document binding
  one type variable by two nested `ΛX` got `∀X. X → ∀X. X` accepted) fixed (`Fault::TypeTwice`); the
  page's typing toggle has three values (Simply typed, System F, Untyped). Client full check passed;
  pushed: client `rsmzxsry`, deduxit `kzxxpzvo`. **Left open:** no export snapshot of a System F
  drawing; the parser is quadratic in nested `ΛX` within its bound; the client's `flake.nix`
  description still names linear logic first (a client text fix for later). The audit's phase B runs
  (go given at 07:30); every other session is idle. Nothing else planned until the audit's findings.
- 2026-11-27, about 08:25: **The audit's stage 2 reviewed; stages 3 to 5 at full size.** Stage 2 (units
  1a, 1b, 6a, 7a, 9; five Opus finders, five Fable verifiers, 16 min): 91 findings, 79 confirmed,
  8 candidates to measure, 4 rejected. Tokens: Opus 2.18 M written, 98.9 M cache read, 0.34 M out;
  Fable 0.74 M, 24.2 M, 0.12 M; the cache reads come on top of the estimate. The account's weekly
  use was 14 % (Fable 15 %) with 6 d 19 h left. (decided unattended) The full grid of 21 units
  (steps 82 to 85 added 7 000 lines), the finders reading several files per request, a stop for my
  word if a stage runs half again over stage 2's rate per unit. The deferred baselines at
  `vqwqlqkl`: both target sets equal their oracles (`bench/targets/86.csv`, `net-86.csv`), the
  refactor's reference; the audit's six commits (notes, inventories, the target sets) pushed
  (`zpvqrsok`). A snag: the harness refuses a subagent's Write, so the findings were recovered from
  the agents' transcripts (`plan/audit/recover.py`).
- 2026-11-27, about 09:02: **The audit's stage 4: a soundness defect; fixup-31 started.** Stage 4 (units
  4b, 4c, 4d, 4e, 5a; 13 min, below stage 2's rate per unit): 80 findings, 65 confirmed, 15 candidates,
  none rejected; 280 in 16 units so far, 239 confirmed. **F-4d-01, a defect of a released checker:**
  `ordinary::KripkeCountermodel::check` reads `=` as an ordinary predicate, so `deduxit check`
  accepts a forged one-world Kripke model as a refutation of `⊢ a = a`, which `prove` proves; the
  search never builds such a model, so only a document written elsewhere meets it; in 0.8.0.
  (decided unattended) A fixup now, before the refactor, with the panel: fixup-31 in step 83's worker
  (cores 4-6), reading `=` as identity at every world as the finite structure does, or refusing it,
  with the Rocq side checked; beside it F-4c-01 (resolution's read-back unbounded: 22 s under a 1 s
  limit). The fix ships with 0.9.0; whether 0.8.0 users need a 0.8.1 is the author's call. Stage 5
  (six units) runs; the audit's stage 4 notes pushed (`supnspsz`).
- 2026-11-27, about 10:16: **Step 86 complete: the audit; step 87's part 1 started.** The audit read the
  whole of both libraries in 22 units (five stages, 10 to 12 agents each, every finding verified by
  another model): 379 findings, 371 standing, 8 rejected, in 45 themes (`plan/notes/audit/
  findings.md`); the 0.9.0 surface as one proposal in 25 parts for the author's sign-off
  (`api-proposal.md`, reviewed by a fresh Opus reader, 23 corrections), four of them real choices
  (P1 the command's suite selector, P5 settings keys per suite, P18 completions and a man page, P24
  the features); the refactor planned as step 87 in 49 steps (`plan/87-refactor.md`): part 1 (28
  steps) keeps the API, part 2 (21 steps) changes it and waits for the sign-off. Tokens of the run:
  Opus 8.6 M written, 355 M cache read, 1.2 M output; Fable 3.4 M, 89 M, 0.6 M (about a third with the
  leader); weekly use 18 % (Fable 21 %) at 08:55. The audit's documents pushed (`wpztpqyo`).
  (decided unattended) Part 1 starts now; the proposal is **not** signed for the author, since part 1
  runs for hours first. 87r1 to 87r4 (the Rocq library) in step 85's worker, cores 10-12; 87a
  (journeys and pins) in step 84's worker once fixup-31 is on `main`, cores 4-9. The table's row 87
  ("after 86 and the author's sign-off") holds for part 2 only.
- 2026-11-27, about 11:13: **fixup-31 reviewed and pushed; 87a started.** (Opus, high; the full panel,
  the reviewer on Fable.) F-4d-01: the Kripke check reads `=` as identity at every world and refuses a
  world that lists it, so the audit's forged refutation of `⊢ a = a` is refused at the library, the
  command and the protocol, and a correct model with `=` is still accepted. The Rocq side: every
  certificate of a countermodel of a sequent with `=` true somewhere did not compile in 0.8.0 (the
  exporter listed no `=` facts); it now writes the diagonal, and four such certificates compile
  "with no axiom"; nothing false was ever certified, and rocq-deduxit needs no change. F-4c-01:
  resolution's read-back held to the terms bound, the memory bound (charged before it writes) and
  the stop. The panel's older finding: the model search with `=` and a size bound looped to
  `u32::MAX` levels and panicked; it now ends at the size bound. The panel: no counterexample in 3.5
  million random models and 452 760 forged documents. Full check passed; pushed (`kmxoxyxv`, the
  refactor's base). **For the author:** 0.8.0's Kripke check accepted such a forged document, and its
  certificates with `=` did not compile; whether that warrants a 0.8.1 before 0.9.0 is theirs to
  say. 87a has its go (cores 4-9).
- 2026-11-27, about 12:26: **Step 87's Rocq part 1 (87r1 to 87r4) reviewed and pushed.** (Opus, high, in
  step 85's worker; the panel on 87r2, the reviewer on Fable for each.) rocq-deduxit `xrzlqylk` (87r1:
  `tests/Interface/` pins every name the exporter's ten preludes use; README's Rocq blocks compiled;
  Rocq's default warnings errors in the check; opam installs in CI on 9.0.1 to 9.3.0; the standard
  library bounded; the release archive with its SHA-512), then `lswpxwzm` (87r2: what the checkers
  share written once, the old and new checkers proved equal, no statement changed; 87r3: the
  abbreviations written out, every proof under `-mangle-names`, now a check, one new lemma name;
  87r4: the suites' order in the texts). deduxit's lock moved twice through CI (`rtyuqsvy`, then this
  head). **A decision (decided unattended):** F-9-18, a `let` per shared subterm in the exporter's
  certificates, measured 3.8 times faster to compile at `!A ⊢ A^256` (570 KB to 27 KB) but changes
  every certificate's text, which 87c3 forbids; it becomes its own step after 87c3 in wave D (87d4),
  a change of output with its snapshots, not of the API. F-9-10 measured: no change needed.
- 2026-11-27, about 12:59: **87a reviewed; wave B started.** 87a (Opus, high; the reviewer on Fable):
  the baselines again at the refactor's base (both target sets equal to their oracles), 42 ratchet
  journeys with a heap-block ceiling each (every engine and checker no instrument ran before: the
  SAT method, LJT, both connection provers, resolution, first-order linear search, the modal
  tableau, both model searches, lambda-terms, one session per suite, cut elimination, a
  saturated refutation's check, the inverse method, a rule file's checker, a workspace run), the
  connection provers' statistics pinned on ILTP (`bench/connection-targets.sh`). (departs from the
  plan) F-2c-12's generators were already outside the measured part; the blocks are counted inside
  it instead. The reviewer's three findings fixed (a journey that checked no verdict among them). Full
  check passed; rebased onto the Rocq lock move, its head (`qzkqqqtp`) in CI before `main`. Wave B
  on it: 87b1 (the linear suite, with the panel; 87a's worker, cores 4-6, panel 13-15) beside 87b2
  (the other suites; fixup-31's worker, cores 10-12); 87b3 after 87b1.
- 2026-11-27, about 14:57: **87b2 reviewed and pushed.** (Opus, high; the panel on the three commits
  that touch a checker's entry, the reviewer on Fable.) Eleven fixes of the other suites, each with
  what a 0.8.0 user sees change: a broken LK or LJ derivation refused as invalid, not a defect
  (`InvalidDerivation`); a first-order refutation checked within the caller's bounds
  (`check_within`); the protocol's resolution replay stoppable; invertible runs of an ordinary
  session stoppable (Ctrl-C in `interact --logic`); a written tableau reviewed only against the
  tableau's rule file; a rule file's sequent text bounded as a whole; the workspace keeping every
  bound's setting; `Workspace::read_trusted` (`read_own` deprecated); Herbrand's witness terms walked
  as graphs; a PDF date checked. Additions only in `breaks 0.8.0` (with one deprecation). The
  reviewer's finding (a sticky Ctrl-C flag stopped the next invertible run) fixed. (departs from
  the plan) F-4e-02's panics on a bad id stay for part 2's P13. Both target sets equal, ratchet within
  tolerance (resolution +0.53 %, the new bounds). Full check passed; pushed (`mouwsnlw`). 87b1 is in
  its last review; 87b3 follows it.
- 2026-11-27, about 16:03: **P1 decided: the suite is a subcommand under the verb** (the author, asking
  whether a subcommand was more idiomatic than P1's flags, then "lgtm" to the answer). `deduxit prove
  ordinary --logic …`, `prove linear --mode …`, `prove modal --system …`, `interact linear …`, `seq
  print ordinary …`; verbs of one suite (`resolve`, `herbrand`, `interpolate`, `term`, `eliminate`)
  stay plain verbs without a selector; `check`, `grade`, `workspace` and the batch read the logic from
  their documents. Why: the suite changes which other options apply, which clig.dev and clap's shape
  give to a subcommand (one argument struct and one `--help` per suite), and the verbs stay first as
  decided on 2026-11-09, whose "`--logic` chooses the suite" is lifted. Inside a suite a default (classical,
  classical, K) is the recommendation, requiring the logic the alternative: the author's sign-off of
  the proposal settles it. The audit session rewrites P1 and the steps 87i1 and 87i2; the rest of the
  proposal still waits for the author's sign-off.
- 2026-11-27, about 16:11: **The API proposal signed** (the author: "The rest looks good to me,
  please implement"). Every part as recommended, P1 as the suite under the verb with a default inside
  each suite (classical, classical, K), and three additions: P10's "write your own engine" also in
  the guide for AI models; P13 and the whole release may rename anything that makes the library
  clearer (the declined `Term` to `Node` rename open again); P18 completions for as many shells and
  engines as possible, carapace and Nushell among them, with the man pages. Recorded at the head of
  `plan/notes/audit/api-proposal.md` and in `plan/87-refactor.md` ("The author's answer"). Part 2 may
  run once part 1 is done.
- 2026-11-27, about 16:15: **The proposal's section 13 answered** (the author). The `Term` to `Node`
  rename of the linear suite is carried out (87h5); exit statuses, trusted Rocq statements and what a
  checker accepts may change where they serve users ("possible but not necessary; realistically
  nobody is using the library yet"), never against soundness; the feature with the data model and
  the checkers without the engines is added now (87j1); a crate per suite, a generic goal state, one
  verdict type, a trait over the checkers, the nets merged and a public `Drawn` are not implemented.
- 2026-11-27, about 16:16: **Implementation at full width; unattended again** (the author: "Start with
  the implementations now", then "consider yourself unattended again until further notice"). Three
  steps of wave C start beside 87b1 on files it does not touch: 87c1 (one arena for ordinary and
  modal logic; a new session, cores 7-9), 87c2 (one connection search and one LK builder, with 87a's
  pin and the panel; 87b2's worker, cores 10-12), 87c3 (the exports and the Rocq writers' tables, the
  panel; 87r's worker, cores 13-15). (decided unattended) Wave C starts before wave B ends (87b3
  waits for 87b1) where the files differ; the plan's "waves in order" holds per file. Part 2 (the
  signed API) follows part 1's duplication and structure steps, whose moves it would otherwise
  conflict with.
- 2026-11-27, about 18:06: **87c1 reviewed and pushed.** (Opus, high; the reviewer on Fable.) One
  crate-private formula arena and text reader (`crate::arena`, a `Shape` per node) shared by ordinary
  and modal logic, the two `Formulas` public as before; modal logic's JSON sequent is the ordinary
  form with `□` and `◇`. Every test of both suites passed, the ratchet within tolerance, the wire forms
  as before. (departs from the plan, foreseen by F-6a-11's verdict) A JSON sequent with the other
  suite's tags is refused with a message that names them (kind and code unchanged), pinned and in the
  changelog. The reviewer's three unresolved doc links fixed. Full check passed; pushed
  (`uruprwvn`). Its worker waits for 87b1 to land before 87c8 or 87c5, which touch 87b1's files.
- 2026-11-27, about 19:07: **87b1 reviewed; 87b3 and 87c8 started.** 87b1 (Opus, high; the panel, the
  reviewer on Fable): the linear suite's bounds and misleading calls (a refutation's check within
  limits and a stop, the split test bounded and judging its own rule, the invertible run stoppable and
  bounded on terms, a proof's net chosen in one place for the protocol, a document's sequent built
  within limits, an atom found by its composed or decomposed name, the public encodings' empty items,
  an unknown engine written back by its name). The panel's and the reviewer's findings fixed (a
  saturated set's axioms' partners built before a poll, 2 GB at 16 000 literals; a work bound claimed
  but not kept). (departs from the plan) `Engine::Unknown` stays in the options until P8. Both target
  sets equal. Its full check passed before the rebase onto 87c1; the combined head in CI before
  `main`. 87b3 (`cli/`, `web/`) in its worker, 87c8 (the library's session code, lambda-terms, rule
  files, the workspace, the wire forms; the exports' tree layout left to after 87c3) in 87c1's.
- 2026-11-27, about 19:37: **87c3 reviewed; 87d4 started.** 87c3 (Opus, high; the panel, the reviewer
  on Fable): LaTeX and Typst written once over two tables of spellings, every format's dispatch once,
  the net drawings' emitters once, the Rocq writers' helpers shared and the library's constructors
  named from one table (matched to 87r1's `tests/Interface/`); every snapshot byte for byte. The
  panel's two findings fixed (a size refusal up to 5 bytes short, Rocq names outside the table);
  render-typst +1.16 % after the escape was inlined again (it was +6.4 %). (departs from the plan)
  F-6b-04's layout and size estimate move with 87e6's `Layout`. Found, not fixed: the classical
  countermodel's writer ignores `derivation_bytes` (to 87d4). Rebased onto 87b1 with no conflict; in CI
  before `main`. 87d4 (the certificates' `let`s, 3.8 times faster to compile at `!A ⊢ A^256`, and that
  writer bounded; the panel) in its worker on 87c3's head, cores 13-15.
- 2026-11-27, about 20:17: **87c2 reviewed; 87c4 started.** 87c2 (Opus, high; the panel, the reviewer
  on Fable): one connection search shared by the classical and the intuitionistic prover (the
  intuitionistic file down from 1 078 lines to its calculus, 293), one `Budget` and union, the
  builders of LK and LJ sharing their mechanics with each engine's own memory charge kept (decided
  unattended: one charge rule would move refusals; it goes to wave D, measured), the connection
  read-back's and Herbrand's branches shared. 87a's pin unchanged on all 1 312 rows. The panel's
  refutation fixed (a choice point 4 bytes larger made the classical search refuse earlier at a
  memory bound). (departs from the plan) each builder keeps its loop and rule order. Rebased onto
  87b1 and 87c3 with no conflict; in CI before `main`. 87c4 (the nets; the panel) in its worker on
  87c2's head, cores 10-12; 87c7 waits for 87c8 (both touch refusals across the suites).
- 2026-11-27, about 22:33: **87c8 reviewed; 87c7 started.** 87c8 (Opus, high; the reviewer on
  Fable): the library's repeated code shared, with no change of behaviour: the wire levels named in
  their order, one rebuild of the workspace's record index, the rule files' lookups, defaults and
  checks, lambda-terms' naming and the parsers' subscripts, the linear proofs' formula text and the
  sessions' repeated steps, one derivation bound and one reader of a witness typed as text. Both
  target sets equal to 86. The reviewer found no change of behaviour; its two findings answered (the
  witness tests gained texts with several faults). (departs from the plan) F-5a-14 waits for after
  87c3's exports; F-5a-08's two lambda readers stay two (the untyped one makes free names its
  context as they appear; a merge would put an optional type through the typed rules; the subscripts
  and the turnstile test are shared). Rebased onto `main` with no conflict; in CI before `main`. 87c7 (the linear
  engines' repeats, one meter, the memory account at the root; the panel) in its worker on 87c8's
  head, cores 7-9.
- 2026-11-27, about 23:10: **87b3 reviewed; 87c9 started.** 87b3 (Opus, high; the reviewer on
  Fable): the command's and the bindings' wrong answers fixed, each with a test that fails without
  it. The workspace exits as each kind's command does; `eliminate --net` keeps its status when piped;
  `-o -` writes to standard output; `--cyclic` and `--lambek` are honoured or refused everywhere;
  `eliminate` offers only its own flags; the term commands take `--timeout` and the memory and work
  limits; the page's view of a session builds one derivation within the tab's memory, and its
  refutation check runs within the tab's limits. (departs from the plan) The view takes the interim
  fix (one derivation, bounded by the tab's memory, since `derivation_within` charges no memory);
  the library's lists without a derivation are part 2's. `refutation_checked`'s `null` now also
  means a bound ended the check (decided unattended: the client reads it as a status light). The
  reviewer's four findings fixed. The behaviour lock reblessed in a commit of its own. Rebased onto
  `main` with no conflict; in CI before `main`. 87c9 (the command; F-7b-05 measured on the ILTP
  first-order rows) in its worker on 87b3's head, cores 4-6.
- 2026-11-27, about 23:15: **Fable's roles move to Opus.** The account's weekly use is 53 % (Fable
  53 %), six days before the reset. The reviewer and the panel's argument run on Opus 5.5 at `high`
  for every agent not yet started (decided unattended: the half of the limit kept for Fable is
  passed at this pace well before the reset). 87c9 splits in two (decided unattended, at its
  worker's proposal): 87c9 takes F-7b-21, F-7b-17, F-7b-16, F-7a-14 and F-7b-05's baseline;
  87c9b, in the same worker after it lands, takes the rest.
- 2026-11-27, about 23:25: **Two step sessions at most, at the author's word.** The author first
  answered "Keep four" (full pace until the weekly limit), then asked for two until they say four is
  okay: they need the CPU. 87c7 (head `zvsuvwvs`; code and both target sets done, equal to 86) and
  87c9 (`mklmyskz` committed; F-7a-14 unverified in its working copy; the before run at 2 019 of
  5 340 rows, resumable from its CSV) paused by the graceful-stop skill, each with its checklist in
  its report. 87d4 and 87c4 finish their checks; each resumes one paused step as it lands.
- 2026-11-28, about 00:00: **87d4 reviewed; 87c7 resumed in its place.** 87d4 (Opus, high; the
  panel, the reviewer on Fable): kernel certificates (`--kernel deduxit`) bind their largest shared
  formulas with `let`, as many as an estimate of Rocq's cost favours, at most 1 024 (`!A ⊢ A^256`
  4.72 s to 1.23 s in Rocq, balanced trees 13-16 % faster; the statement unchanged, nine snapshots
  equal to the base once expanded). A classical countermodel's certificate keeps to
  `derivation_bytes` and is refused past `isize::MAX` under any limit. The panel's argument member
  found that binding every shared formula overflowed Rocq's stack (8 188 nested `let`s): the cap
  and the cost estimate answer it. (departs from the plan) The classical certificate's statement
  takes no `let`s (a statement is written out); `write_not_valid` keeps to the default 64 MiB, since
  a bounded form is an API addition (part 2, with P-items of the signed proposal). Found outside
  the step: a first-order embedding's "unknown" writes a classical certificate Rocq refuses (on
  `main` too); a fixup once a slot is free. Rebased onto `main` with no conflict; in CI before
  `main`. 87c7 resumed from its checklist on cores 7-9.
- 2026-11-28, about 00:29: **Four step sessions again, at the author's word; 87c9 resumed, 87c5
  started.** 87c9 resumed from its checklist on cores 4-6; 87c5 (walks, copies, and the repeats of
  ordinary and modal logic; the panel on F-4d-02's one evaluator) in 87d4's worker on `main`, cores
  13-15.
- 2026-11-28, about 01:22: **87c7 reviewed; 87c6 started.** 87c7 (Opus, high; the panel, the
  argument member and the reviewer on Opus once Fable's share passed half): one crate-private
  `Refusal::stopped` at the 74 sites that built it by hand, the memory account at the crate's root
  (`crate::memory`), one estimate of a hash table's bytes, and the linear engines' repeats shared
  (the Horn engine's growth and clause walk, the focused engine's counters, pools and branch stack,
  the inverse method's writer, the sorted-list multiset operations). Both target sets equal to 86;
  the ratchet within 0.9 % per journey, five journeys with fewer heap blocks. No panel member found
  a difference (36 900 generated inputs compared with the base). (departs from the plan) The one
  meter waits for part 2's public `limits::Meter` (P7): the lambda suite's three meters report
  progress in units a caller sees. F-2b-05's two loops, F-2b-07's first-order zone charge and two
  pools of F-2b-14 stay, each for a measured reason in the report. The author asked at 01:20 to
  stop at 80 % of the weekly limit (a guard checks every 15 minutes) and at 01:30 for unattended
  work again. Rebased onto `main` with no conflict; in CI before `main`. 87c6 (the linear data
  model, proofs and refutations; the panel and Kani's harnesses) in its worker on 87c7's head,
  cores 7-9.
- 2026-11-28, about 02:26: **87c9 reviewed; 87c9b started.** 87c9 (Opus, high; the reviewer on Opus):
  the command's output repeats written once (a count with its noun, `eliminate`'s check report and
  net dispatch, a drawing's render, `check`'s JSON record by a constructor and setters), every
  output byte for byte as before. F-7b-05's baseline: the command at 87b3's head on ILTP's 2 670
  first-order problems in classical and intuitionistic logic (`bench/defaults/`, with its script).
  (departs from the plan) The step divides along its themes; 87c9b takes the decision with the
  answer `grade` reads, F-7b-05's after run, the flags declared once with their refusal mapping,
  one session driver and one rules derivation writer. Found: the TPTP reader refuses four ILTP
  problems (`GEJ056+1`, `GEJ056+2`, `GEJ057+1`, `GEJ057+2`), a fixup. Rebased onto `main` with no
  conflict; in CI before `main`. 87c9b in its worker on 87c9's head, cores 4-6.
- 2026-11-28, about 02:54: **87c9b holds F-7b-05; three fixups queued.** The worker's after run
  found that the library's default (`ordinary::decide_within`) runs the model search only after the
  embedding ends unknown unstopped, so under the command's time limit the 474 rows the model search
  refuted in the baseline (207 classical, 267 intuitionistic) turn unknown; no decided verdict
  flips. Decided unattended: the command keeps its own order, and the change is parked. 87c9b's
  worker kept its context (the app would not clear it), committing finding by finding. Queued for
  free slots, each a fixup with its reviewer: **fixup-33** a first-order embedding's "unknown"
  writes a classical Rocq certificate Rocq refuses (87d4's panel); **fixup-34** `decide_within`
  gives the model search a turn under a clock (the panel), then the command takes the library's
  default, measured against 87c9's baseline (after 87c5); **fixup-35** the TPTP reader refuses
  four ILTP problems (`GEJ056+1`, `GEJ056+2`, `GEJ057+1`, `GEJ057+2`).
- 2026-11-28, about 03:46: **87c4 reviewed; fixup-35 started.** 87c4 (Opus, high; the panel and the
  reviewer on Fable): one graph kernel of the correctness criterion for the structures with and
  without boxes (the bridges, the deletion rounds, the switching cycle), one proof assembly and Mix
  partition for both sequentializations, and the nets' small repeats; nothing public changes. The
  net target set equal to net-86 on all 64 rows and counters; `search-wide-m2-256` 0.75 % below
  its base after three measured choices (the rounds' search out of line, `discover` taking the
  graph, MLL's stage inlined into the shared loop), each commented at its site. No panel member
  found a difference (136 464 structures and 38 745 sequents compared with the base, a brute-force
  switching enumeration agreeing on 182 097). Rebased onto `main` with no conflict; in CI before
  `main`. fixup-35 (the TPTP reader) in its worker on 87c4's head, cores 10-12; fixup-33 waits for
  87c5 (both near `ordinary`'s Rocq writers), fixup-34 for 87c5 too.
- 2026-11-28, about 04:23: **87c9b reviewed; 87e1 started.** 87c9b (Opus, high; the reviewer on
  Opus): one decision of a sequent for `prove` and the batch (`cli/src/decide.rs`), one driver of
  the linear and the ordinary session's shared commands, one maker of a rules derivation (`check`
  now renders PNG and PDF), the time, memory and work limits declared once (`LimitArgs`, which
  87i1 flattens into each suite's subcommand), and one table from a refusal's setting to its flag.
  The behaviour lock reblessed in its own commit (the limits stand together in their heading). The
  reviewer's six findings fixed (a Ctrl-C the linear session cleared, `prove --system`'s layout,
  hidden and reworded limit flags among them). (departs from the plan) A session's `close` keeps
  its own call (its goal is no sequent read); `grade` reads no answer value, since it grades by
  check writers, a candidate for 87i; F-7b-05 held for fixup-34. 87e1 (moves only) in its worker on
  87c9b's head, cores 4-6 (decided unattended: wave E waits for wave C, but 87c5 and 87c6 touch
  neither `linear/search/mod.rs` nor its rules file). Rebased onto `main` with no conflict; in CI
  before `main`.
- 2026-11-28, about 05:24: **No local full check in step sessions** (decided unattended). Four
  sessions' `nix flake check` queued on the machine lock, each about an hour with two jobs, while
  `plan/push-ci.sh` runs every flake check on GitHub's runners before a chain lands. The sessions
  now pass the gate and the nix checks their area needs (`rocq`, `web-wasm-tests`, `doc-private`
  and the like); the planning session's CI run is the full check. CLAUDE.md's table already lets
  `plan/push-ci.sh` be the full check; a failure there goes back to the session.
- 2026-11-28, about 05:25: **87c6 reviewed; 87e4 started.** 87c6 (Opus, high; the panel and the
  reviewer on Opus, Kani): the checker's sum over the unrestricted zone in three functions six new
  Kani harnesses verify (17 harnesses pass), the refutation checks' shared failure, count walk,
  phrases and Horn reader, one choice of a cut, one walk of first-order terms in cut elimination,
  and the fragment and rule names read from one table each. Both target sets equal to 86, the
  refutations' `checked` column too; the ratchet within 0.7 % per journey. No panel member found a
  difference (96 740 inputs compared with the base). (departs from the plan) F-1c-11: the saturated
  set's check keeps its own sorted-list functions, since 87c7 gave the inverse method the shared
  ones and a fault there would make engine and check agree; F-1a-11's shared layout cost
  `derivation-chain-64` 1.9 % and was dropped; F-1b-06 waits for part 2 (a public type);
  F-1a-10 and half of F-1c-08 stay for reading's sake. Rebased onto `main` with no conflict; in CI
  before `main`. 87e4 (moves only) in its worker on 87c6's head, cores 7-9 (decided unattended:
  ahead of wave C's end, as 87e1, since 87c5 touches none of its files).
- 2026-11-28, about 05:26: **fixup-35 reviewed; 87e6 started.** fixup-35 (Opus, high; the reviewer
  on Opus): the four ILTP problems are not valid TPTP (their conjectures use `A` and `B` past the
  quantifier's scope, which TPTP forbids outside CNF), so the reader keeps refusing them, now with
  the whole word marked and a hint saying why; the other 2 666 problems read byte for byte as
  before. The worker recommends leaving the four out of ILTP counts with that reason (no reading
  gives the intended statement); agreed (decided unattended). Stacked on 87c6 for one CI run. 87e6
  (the MELL drawing's 1 390-line function, the nets' long functions, idiom; moves only) in its
  worker, cores 10-12; `serialize/ordinary.rs` (F-6a-19) waits for 87c5.
- 2026-11-28, about 05:28: **87e1 reviewed; 87d1 started.** 87e1 (Opus, high; the reviewer on
  Opus): `linear/search/mod.rs` from 5 621 lines to 3 086, the outcome, the options, the engine
  catalogue with its documented table, the dispatch and the engines' interface each in a file of its
  own, every public path re-exported; both target sets' counters equal to 86, every moved line byte
  for byte (the reviewer). Its finding for the planning session answered here: the mutation run's
  `search` batch takes the five new files, and `evidence.md` says so (`smkuzpyz`). Stacked on 87c6
  and fixup-35 for one CI run. 87d1 (the measured hot spots; the panel and Kani for the linear
  checker's per-leaf state) in its worker, cores 4-6 (decided unattended: ahead of wave C's end,
  leaving the ordinary and lambda hot spots until 87c5 lands).
- 2026-11-28, about 06:02: **87c5 reviewed, wave C complete; fixup-34 started.** 87c5 (Opus, high;
  the panel and the reviewer on Opus): ordinary and modal logic's walks and copies written once (one
  walk to the terms formulas reach for nine readers, `transfer::copy` for the hand copies, one de
  Bruijn substitution walk), one world's reading of terms and atoms for the finite and the Kripke
  check (F-4d-02), one writer core of both model searches, the modal search's masked bits, the
  polarities, an option read by name, LJT's answer and the classical solve once each. 87a's
  connection pin equal on 1 312 problems; no panel member found a difference (about 47 000 inputs
  compared with the base, 10 237 structures and models against an outside checker) once the argument
  member's finding was fixed (a law claim's copy renumbered `seq normalize`'s claims). (departs from
  the plan) A law's claim keeps its own copy; the finite check is not a one-world Kripke model (its
  work counts at the bound would move); F-4a-07 stays (part 1 keeps the rules' table private). Its
  chain was written before 87c7 landed; three conflicts resolved with 87c7's forms, the gate again.
  Found outside the step: `check --term-limit none` of a term shared as a deep DAG doubles in time
  and memory per level after the work refusal (**fixup-36**, queued). In CI before `main`. fixup-34
  (the model search's turn under a clock; the panel) in its worker, cores 13-15.
- 2026-11-28, about 06:07: **87e4 reviewed; 87e3 started.** 87e4 (Opus, high; the reviewer on
  Opus): the focused engine's first-order zone in four files (variables and unification, keys, the
  `Zone` impl, the closing), the counts' set-up one function per pass, and the counts and the atom
  bias moved beside the engines that read them (`search/counts.rs`, `search/bias.rs`), with the
  prunes the counts read apart from the engine's switches. Both target sets' counters equal to 86;
  the focused engine's journeys within 0.3 % of the base; a new test pins how often the counts'
  set-up polls. Stacked on 87c5 for one CI run. 87e3 (`normal.rs`, `resolution/first_order.rs`,
  `herbrand.rs` along their seams; moves only) in its worker, cores 7-9, now that 87c5 left
  ordinary logic. fixup-33 waits for the next free slot.
- 2026-11-28, about 07:12: **87e3 reviewed; fixup-33 started.** 87e3 (Opus, high; the reviewer on
  Opus): `normal.rs` into its vocabulary, rewriting, first-order part, encodings and form test;
  first-order resolution into its inference, check, search, read-back and text; Herbrand's instances
  into their search, matching and derivation builder; every public path kept, the ordinary journeys
  within 0.06 % of the base, the moved doc links repaired after the reviewer found the docs failing.
  In CI before `main`. fixup-33 (an unknown's classical Rocq certificate; the panel) in its worker,
  cores 7-9.
- 2026-11-28, about 07:25: **87d1 reviewed; 87d2 started.** 87d1 (Opus, high; the panel and the
  reviewer on Opus, Kani): four measured hot spots. The linear checker reuses a dropped sequent's
  box and table for a leaf (`check-qbf-20-2` −9.6 % instructions, −55 % heap blocks; a wide check
  from 8 216 blocks to 31), the SVG layout lays a line's text out in one buffer (`render-svg`
  −20 %, −91 % blocks), the TPTP and LLTP readers read a line's names by bytes (−5 %, −33 to
  −59 % blocks), and a `.spec` file's counts merge in place. The ceilings lowered in a commit of
  their own. The panel's integers and argument members each found the same hole in the first form
  (a table emptied by removals read as capacity 0, so a leaf held up to 4 096 slots: 144 MiB through
  a bound of about 7 MiB); fixed by draining the table before reading its capacity, with a test;
  no counterexample to the fixed form over 1.2 million records; Kani 17 of 17; both target sets
  equal. (departs from the plan) The ordinary and lambda hot spots (F-4a-06, F-4a-05, F-5a-01) go
  to 87d3. Stacked on 87e3 for one CI run. 87d2 in its worker, cores 4-6; its shims in the nets and
  the MELL drawing wait for 87e6.
- 2026-11-28, about 07:42: **87e6 reviewed; 87e5 started.** 87e6 (Opus, high; the reviewer on
  Opus, two sub-agents on Opus for the drawing and the deferred items): `svg::mell::draw` from about
  1 390 lines to 40 (a `Layout` with a method per pass), the nets' seven long functions at their
  seams, `serialize/ordinary.rs` in three, and theme E3's idiom (the nets' tests after their code,
  `midpoint`, the parser's wildcard arms named, the focused engine's lints with reasons, its
  threaded schedule a module, its sentinel named); `manual_midpoint`, `allow_attributes` and
  `allow_attributes_without_reason` turned on, no `#[allow(` left in the workspace. Every SVG and
  JSON byte for byte; both target sets and 87a's connection pin equal; the reviewer's differential
  of 1 584 drawings and checks identical. (departs from the plan) The drawing's passes landed in one
  commit, and three focused-engine items in another; the four commits after 87c5 and 87e4 landed
  were checked by their runs, not by the reviewer. Rebased onto `main` with no conflict; in CI
  before `main`. 87e5 (moves only) in its worker, cores 10-12; wave E then has only 87e2 left.
- 2026-11-28, about 08:41: **87d2 reviewed; 87d3a started.** 87d2 (Opus, high; the reviewer on
  Opus): long bodies generic over the stop take a trait object behind a one-line shim (the exports,
  cut elimination, the rule files' check and the workspace's runs, the modal tableau, the
  interpolants, the normal form's check), the checker's pass compiled for the pairs it runs, one
  stop for all 87 calls of the bindings, the crate's hasher in the 15 files that used SipHash with
  `core/clippy.toml` disallowing std's tables, and the lambda forms read field by field. The crate
  −2.8 % LLVM lines (`svg::kripke::draw` from 378 copies to 120), the web module −2.7 % at gzip.
  Both target sets equal. F-5a-07 refuses a field of another kind with the wrong type, that field
  twice, and the array form no writer makes (decided unattended, in the changelog); names no kind
  has are still ignored. Rebased onto `main` with no conflict; in CI before `main`. 87d3a (decided
  unattended: 87d3 divides by suite) takes the linear candidates and 87d2's leftovers in the nets
  and the MELL drawing; 87d3b (the other suites' candidates, F-4a-06, F-4a-05, F-5a-01) after
  fixup-34 leaves ordinary logic. F-1c-13 and F-2a-08 (search changes) wait for a decision.
- 2026-11-28, about 09:11: **87d2's CI failed; 87e5 reviewed; fixup-36 started.** 87d2's run
  failed every crate's Clippy check in the sandbox: two unfulfilled `#[expect(disallowed_types)]`
  in `core/src/hash.rs`, so the sandbox's Clippy does not read `core/clippy.toml` (likely the
  source filter); the gate passed locally. Nothing pushed; the fix goes on 87d2's head, from its
  worker, before 87d3a. 87e5 (Opus, high; the reviewer on Opus): ordinary logic's countermodels in
  a directory (without the Rocq writers, which wait for fixup-33), the linear refutations and their
  checks in a module of their own (every block byte for byte, the engines reaching no check's
  internals), the proofs' canonicalisation beside its caller so `occurrences` imports no `proofs`;
  both target sets and the `checked` column equal; stacked on 87d2 (one conflict resolved, 87d2's
  hasher line). fixup-36 in its worker, cores 10-12.
- 2026-11-28, about 09:42: **fixup-33 reviewed; fixup-37 started.** fixup-33 (Opus, high; the panel
  and the reviewer on Opus): an unknown first-order sequent gets no Rocq certificate (it wrote the
  image's classical assignment over `Prop` with first-order atoms, which Rocq refused), with a test;
  101 refused certificates of the base no longer written, no other difference over 9 940 inputs,
  6 996 of 6 998 certificates accepted by Rocq. Its follow-ups: two propositional not-valid
  certificates over `Prop` (607 bytes and less) ran Rocq's `tauto` past 8 GB (**fixup-37**: prove
  them by evaluation); `rocq::write_not_valid` still takes a ground first-order image (part 2, an
  API change); `check` confirms a hand-edited `not_valid` outcome of a first-order sequent by the
  image's refutation, no wrong answer found (**fixup-38**, queued: refuse it or say unknown).
  Rebased onto `main` alone (87d2's stack waits for its fix); in CI before `main`. fixup-37 in its
  worker, cores 7-9, taking 87e5's held move of the ordinary Rocq writers first, now that
  fixup-33 has left `ordinary/rocq.rs`.
- 2026-11-28, about 09:51: **fixup-34 reviewed.** fixup-34 (Opus, high; the panel and the reviewer
  on Opus): the library's first-order default (`ordinary::decide_within`) runs a first attempt of
  grounding, the connection prover and the embedding within counted budgets, then the model search
  within 2^25, then the long attempts; no clock, no thread, the order a function of the input. The
  command takes it whole (its time shares, race and `model_first` gone), as F-7b-05 asked. ILTP's
  first-order problems at 2 s against 87c9's baseline: no decided verdict flips, the 474 model
  search refutations all come back, 57 more refutations and 2 more theorems, 76 theorems lost (32
  of the prover, 42 of the intuitionistic embedding, 2 of grounding: they need more than their first
  budget, then wait for the model search, whose units count the solver's decisions); decided rows
  classical 1 290 to 1 271, intuitionistic 859 to 861. Accepted (decided unattended): one
  deterministic order for the library and the command, the same answer on any machine, at a cost of
  0.8 % of decided rows at 2 s. Follow-up: a fairer unit for the model search needs batsat's
  propagation budget (no setter today), which would let the lost theorems through sooner. The
  panel's one break (the embedding's check held to the budget) fixed. The manual's Kripke example
  names `--timeout 10s` (a debug build's first attempt takes 6.6 s, a release build's 0.3 s).
  Stacked on fixup-33 for one CI run. 87e2 (the last of wave E, moves only) in its worker, cores
  13-15.
- 2026-11-28, about 09:56: **fixup-36 reviewed; 87d3b started.** fixup-36 (Opus, high; the reviewer
  on Opus): the slowness was not after the work refusal but in the JSON reader, which writes every
  atom's key as its full text; the keys' bytes are now held to `limits.memory_bytes` whatever the
  term bound (the reviewer showed a 21 KB file of long names taking 3.9 GB within the defaults by
  a count of terms alone), refused before any key is written; the command's JSON readers now take
  `--term-limit` and `--memory-limit`, which they ignored. (departs from the plan) Both widen
  option A, decided unattended at 09:50; keying atoms by structure is recorded as a later
  candidate. On the 87d2/87e5 stack, landing with it. 87d3b (the other suites' candidates) in its
  worker, cores 10-12.
- 2026-11-28, about 10:40: **87d2, 87e5, fixup-36 and their logs on `main`.** 87d2's sandbox
  failure fixed here: `core/clippy.toml` was missing from the `core` part of `modules/workspace.nix`
  (`vylsrwmw`), and five files its hasher change edited from the shell were formatted (`mwomosrq`).
  The stack rebased onto fixup-33 and fixup-34 with two conflicts resolved here (fixup-34's test
  rename carried into 87e5's moved `ordinary/models/mod.rs`; the fixups report kept every section).
  CI run 46130530681 passed.
- 2026-11-28, about 10:47: **fixup-37 reviewed; fixup-38 started.** fixup-37 (Opus, high; the panel
  and the reviewer on Opus): 87e5's held move of the ordinary Rocq writers into `ordinary/rocq/`,
  and the not-valid certificates over `Prop` proved by evaluation in place of `tauto`, statements
  word for word: the three slow certificates fixup-33's panel found check in 0.13 to 0.17 s (they
  ran 17 to 52 minutes or out of 8 GB); 121 certificates of that corpus each in at most 0.17 s.
  Rocq's time stays superlinear on very long formulas (an implication 3 000 deep, over 120 s): a
  follow-up names each suffix by a local definition for linear-time certificates (queued, after
  part 1). Rebased onto `main`, the changelog's and the report's conflicts resolved by keeping both
  sides; in CI before `main`. fixup-38 (`check` of a first-order `not_valid` resting on the image's
  refutation; the panel) in its worker, cores 7-9.
- 2026-11-28, about 11:18: **fixup-38 reviewed; fixup-39 started.** The author repeated "unattended"
  and allowed benchmarks while only this session uses the machine (the baseline night still waits
  for their word). fixup-38 (Opus, high; the panel and the reviewer on Opus): `check` answers a
  first-order `not_valid` resting on the image's refutation as unknown, exit 3, as `prove` does; a
  structure beside an image is not checked for it; the panel's two holes (stripped tables, an untied
  structure) and the reviewer's nullary-predicate case fixed; 1 360 unedited first-order outcomes and
  1 560 propositional ones alike in both builds. Its follow-up is a soundness defect of `grade`, on
  `main` before too: the embedding outcome of `a |- b` with a size-refused countermodel of `a ⊢ a`
  grades "correct" for `a |- a`, the image's refutation checked untied to the problem
  (**fixup-39**, started at once in the same worker, cores 7-9; the panel). fixup-38 rebased onto
  `main`; in CI before `main`.
- 2026-11-28, about 11:20: **The 80 % stop refined, the baseline given.** The author: at 80 % of
  the weekly limit start no new sessions and let the running ones finish (no pause), and the full
  baseline may start whenever suitable, best once the sessions have stopped after the 80 % mark.
  The usage guard now does that; the times of today's last six entries corrected to the clock.
- 2026-11-28, about 11:34: **The usage mark raised to 85 %.** The author: "the same rules apply" (no
  new sessions past it, the running ones finish, then the full baseline); unattended again.
- 2026-11-28, about 11:55: **87e2 reviewed, wave E complete; 87f1 started.** 87e2 (Opus, high; the
  reviewer on Opus): the ordinary session into a directory along the linear session's seams, and
  `ordinary/mod.rs` into the decision's vocabulary and the formula arena (`ordinary/formulas.rs`),
  eleven moves, every public path kept; 87a's connection pin equal on 1 312 problems, the ordinary
  journeys and `session-ordinary` counting as at the base. Its conflicts with 87e5's, fixup-36's and
  fixup-37's moves resolved in place by its worker. In CI before `main`. 87f1 (wave F: the messages
  of theme F2; the behaviour lock reblessed, the page's changed hints listed) in its worker, cores
  13-15.
- 2026-11-28, about 12:20: **fixup-39 reviewed; fixup-40 started.** fixup-39 (Opus, high; the panel
  and the reviewer on Opus): `grade` judges a "not valid" answer by its countermodel of the problem
  (the witness grades unknown, honest answers unchanged), and the protocol's `decides` is held to
  its input for ordinary logic (ids across arenas, the derivation's logic), linear and modal logic;
  the panel's two holes and the reviewer's linear and modal gap closed (the last fix after the one
  review). `workspace-run`'s ceiling raised 5.0 % in a commit of its own (its one `decides` check now
  reads the input and copies its arena). Follow-ups: `grade` compares an ordinary answer's sides by
  text, so a renamed binder grades an honest answer incorrect (safe direction; a public comparison
  of sequents across arenas, part 2); `check` of an outcome whose refused countermodel and image
  disagree (**fixup-40**, started in the same worker, cores 7-9; the panel). In CI before `main`.
- 2026-11-28, about 13:18: **fixup-40 reviewed; fixup-41 started.** fixup-40 (Opus, high; the panel
  and the reviewer on Opus): `check` confirms a propositional `not_valid` by its image only when the
  translation decides the logic, the refutation is of the whole image in the translation's mode, no
  structure stands beside it and any countermodel translates to the image; otherwise unknown. Honest
  outcomes unchanged (the reviewer: 4 758 and 2 600 checks against the base). Its follow-ups, both
  on `main` before: an image of `false |- a` decided not valid in minimal logic and relabelled
  intuitionistic is confirmed, a false claim; and the valid side checks the derivation and the
  image's proof untied (**fixup-41**, started in the same worker, cores 7-9; the panel; unknown
  where nothing ties, the ordinary sequent in the outcome as the part 2 change). In CI before
  `main`.
- 2026-11-28, about 13:29: **87f1 reviewed; 87f2 started.** 87f1 (Opus, high; the reviewer on Opus):
  the twelve F2 messages name what is wrong and what to do, in the user's calculus and command;
  `linear::StepError`'s split and eigenvariable errors carry a public `SplitCause` and `EigenCause`
  (`#[non_exhaustive]`; decided unattended; departs from the plan, which adds no public items in part
  1; changelog Added). The behaviour lock reblessed in its own commit; the reviewer's seven findings
  fixed. For the web client's step: the report lists every message the page shows that changed, and
  one JSON kind changes (a split position past the goal is `no_formula`, where it was `split`). Left
  for part 2: a `.spec` counter named by a keyword gets no line (a field on a public variant).
  Rebased onto `main` with no conflict; in CI before `main`. 87f2 (wave F's last: docs behind the
  code) in its worker, cores 13-15.
- 2026-11-28, about 14:07: **87f2 reviewed, wave F and part 1's waves complete; 87r5 started.** 87f2
  (Opus, high; the reviewer on Opus): the thirteen F3 docs corrected from the code, two lists held
  to it by tests (`Reason`'s JSON kinds, the Rocq module's writers and preludes); the help text of
  `--logic`, `--output`, `tptp` and the ordinary syntax corrected, so the behaviour lock reblessed in
  its own commit (departs from the plan: no output was to change); the reviewer's six findings fixed.
  Rebased onto `main` with no conflict; in CI before `main`. Still in part 1: 87d3a and 87d3b (the
  candidates) and fixup-41. Part 2's wave G rewrites imports across the crate, so it starts when
  those have landed (decided unattended). Meanwhile 87r5 (the Rocq library's names, its own
  repository, beside part 2) in this worker, cores 13-15.
- 2026-11-28, about 14:10: **87d3a reviewed; fixup-42 started.** 87d3a (Opus, high; the panel on the
  saturated check, the reviewer on Opus): the linear suite's candidates, each measured, nine kept and
  the rest recorded as tried in their rules files: the saturated check reuses its zones
  (`check-saturated` −19 %, blocks −74 %; the integers member's fault, kept buffers up to 1.29 GB,
  answered by a bound of 2^16 members), a first-order session extends its shown table (a new journey,
  −94 %), an inference's premises held in place (`ordinary-pigeons` −4.3 %), the inverse method's
  stacks and holes, the Horn arcs, the focus sort; the nets' and their drawings' stop shims (87d2's
  leftovers). One output change, in the changelog: a session's invertible steps under a tight memory
  bound take a few more steps (an inference is 80 bytes, was 88). F-1c-13 and F-2a-08 untouched.
  Two rounds of conflicts (87e5's moved refutations, fixup-39's ceiling, 87f1's messages) resolved
  by its worker. Stacked on 87f2; one CI run for both. fixup-42 (F-4a-06, an atom's name stored
  once) in its worker, cores 4-6.
- 2026-11-28, about 14:12: **fixup-41 reviewed; 87d3c started.** fixup-41 (Opus, high; the panel and
  the reviewer on Opus): today's wire form does tie an image to its logic (a minimal image writes
  `⊥` as the reserved atom `false`, an intuitionistic one as `0`), so `check` refuses the relabelled
  `false |- a` with no honest outcome lost (0 differences over 3 368, 4 428 and 1 525 honest checks
  against the base); also closed from the panel: derivations of a stronger logic relabelled weaker
  (LJT as minimal, LK as intuitionistic), truth tables outside classical logic, and a derivation
  beside another sequent's image (compared by structure). No follow-up open. Stacked on 87d3a; in
  CI before `main`. 87d3c (the two search-change candidates 87d3 held, given here: F-2a-08, the
  race's set-up once; F-1c-13, the classical refuter's pruning, no decided verdict may flip; the
  panel) in its worker, cores 7-9.
- 2026-11-28, about 14:27: **87r5 reviewed; rocq-deduxit pushed, the lock moved; fixup-43 started.**
  87r5 (Opus, high; the panel's argument member and the reviewer on Opus): one name and shape per
  notion across the library (every `eqb` with a reflect lemma `_spec`, every membership test with an
  `_iff`, numbers' membership `Base.Lists.mem` everywhere, LK's cut `kcut_r`), 14 renamings in its
  changelog; no certificate names any of them, so the exporter and its snapshots are unchanged; the
  library's flake check and deduxit's `rocq-deduxit` and `rocq-deduxit-library` against it pass
  (112 certificates closed). (departs from the plan) LJ's cut stays `cut_r`: certificates write the
  rules record's field `cut`. rocq-deduxit's `main` at `tszwkxwl`; deduxit's lock moved to it.
  fixup-43 (fixup-37's follow-up: not-valid certificates over `Prop` in time linear in their size,
  each suffix named by a local definition; the panel) in its worker, cores 13-15.
- 2026-11-28, about 14:47: **87d3a, fixup-41, 87r5's report and the lock on `main`.** The stack's
  first CI runs failed only on three files left unformatted by conflict resolutions (formatted here,
  `rrqwmpox`; the shared brief now asks for `nix fmt` on such files); the next run's one failure was
  a certificate's generation reaching the command's default 2 s limit on GitHub's runner in the
  `rocq-deduxit` check, a timing flake (the same code passed that job before; the job's rerun
  passed, run 46149846597). Follow-up: give that check's generation a generous `--timeout`.
- 2026-11-28, about 14:57: **fixup-42 reviewed; fixup-44 started.** fixup-42 (Opus, high; the reviewer
  on Opus): each ordinary atom's name held once, found by its hash, no new dependency (`read-tptp`
  −2.7 % instructions, −33 % heap blocks; the ceilings lowered in their own commit); 87a's connection
  pin equal on 1 312 problems. `ArenaSize::ATOM`'s doc ("held twice") passed to 87d3b. Rebased
  onto `main`, the report's conflict resolved here; in CI before `main`. fixup-44 (the flake checks'
  `prove` runs within a generous limit, after today's flake) in its worker, cores 4-6.
- 2026-11-28, about 15:05: **fixup-44 reviewed; its worker left idle.** fixup-44 (Opus, high; the
  reviewer on Opus): every run of the command in the checks that make files (`rocq-deduxit`, `rocq`,
  `export`, `check-certificate`, `wire-schema`) has `--timeout 60s`, no expected exit status
  changed, the five checks built. Stacked on fixup-42. Decided unattended: its worker takes nothing
  new for now. What remains of part 1 is running (87d3b, 87d3c, fixup-43), and part 2's wave G
  rewrites imports across the crate, so it starts once those land, which falls near the 85 % mark.
- 2026-11-28, about 16:22: **87d3c reviewed; its worker left idle.** 87d3c (Opus, high; the panel and
  the reviewer on Opus): F-2a-08, the race makes its set-up once for both searches (a new journey,
  `race-set-up`, 31.5 M to 19.5 M instructions; the memory accounts kept per side after the
  reviewer's witness); F-1c-13, the classical refuter propagates what falsity needs over open terms
  and finds the same least assignment (a new journey on random 3-SAT, `refute-classical`, 219.6 M to
  3.3 M; shapes that ended unknown now decided in milliseconds). Both target sets equal to 86, the
  bench families' 195 rows identical; caveat in the changelog: near the work bound a refutation can
  need more units. Rebased onto `main`; in CI before `main`. Decided unattended: no new piece in
  this slot either; at 83 % with 87d3b and fixup-43 finishing, the slots stay free so the baseline
  can start once they land.
- 2026-11-28, about 17:58: **85 % reached: no new sessions.** The weekly limit is at 85 %: no new step
  session or fixup starts; 87d3b (resolving its rebase's conflicts) and fixup-43 (in its panel)
  finish and land, then the full baseline runs once the machine is free. The signing key locked at
  17:38 (the warm loop's cache ran out), so nothing can be pushed until the author unlocks it.
- 2026-11-28, about 18:05: **87d3b reviewed; the key unlocked.** The author unlocked the key; the warm
  loop restarted. 87d3b (Opus, high; the panel and the reviewer on Opus): the other suites'
  candidates, 17 kept (the ordinary, modal, resolution, DRUP, rules and workspace candidates and the
  hot spots 87d1 left), F-4c-07 tried and dropped, F-4a-06 done by fixup-42. One output change, decided
  at 10:40: a System F reduct keeps only the types it names (a family nested 80 deep from 677.6 M
  to 169.9 M instructions, 6 485 types to 1; the JSON's type ids change, the client reads none). The
  panel's findings answered. Its rebase's conflicts (the changelog, the ceilings) resolved by its
  worker, the gate passed against the merged ceilings. Part 1's candidates complete. In CI before
  `main`; no next piece (85 %).
- 2026-11-28, about 18:53: **fixup-43 reviewed.** fixup-43 (Opus, high; the panel and the reviewer on
  Opus): a not-valid certificate over `Prop` names its formulas as definitions in a module before
  the lemma, so Rocq checks it in time linear in its size: 2.0 to 2.7 s at 3 000 formulas for every
  shape, against 0.4 to 125.6 s in the base (the flattest shapes, where `tauto` was quick, are slower
  by the module's fixed cost; the deep and wide ones up to 60 times faster). The statements word for
  word. `check-certificate` now accepts a lemma's module of definitions, a change of its trust
  boundary reviewed twice: the panel's argument member found a second `Import` letting a definition
  shadow `True`, the reviewer that `Module Import`/`Export` hid it from the `.glob` file; both are
  refused, with eleven refused witnesses in the check and the reason in `flake.md`. Stacked on
  87d3b; one CI run for both. Every session idle once it lands: the baseline next.
- 2026-11-28, about 20:12: **fixup-43 on `main`; the sixth baseline started.** fixup-43's first CI run
  failed on the spelling check (a local name `pn` in the certificate writer, renamed here,
  `tmyvknmy`); the next passed (run 46175559306, read through the unauthenticated API: the `gh`
  token is invalid, the author is told). Every step session idle, its work landed. The full
  baseline started detached at `main` (`tmyvknmy`), the default cores, into
  `bench/results/2026-11-28/` (`bench/baseline.sh --detach --fresh`, the author's go of 11:20); the
  devshell rooted and the release build warmed first. The system timers (`nix-gc` at 00:01,
  `nix-optimise` about 03:50) were not stopped (they need root); the run should end near 23:15,
  before both. The usage guard's cron deleted.
- 2026-12-01, about 14:19: **The sixth baseline committed.** It finished on 2026-11-28 at 22:35 (2 h
  23 min, `bench/results/2026-11-28/`, commit `tmyvknmy`; no scheduled job ran; 209 sequential rows
  waited on a CPU, the desktop's CPUs 0 and 1 being in use). No verdict disagrees between modes; the
  LLTP mismatches are the known header contradictions; the ILTP tables have no mismatch, and their
  one error, `SYN007+1.014` refused by the occurrence limit under the embedding, is as in the fifth
  baseline. ILTP's 274 problems decided against the defaults' runs: intuitionistic 255 by the SAT
  solver and the default (252 before), LJT 225 (200), the embedding 188 (188); minimal 255 (253),
  LJT 225 (200), the embedding 193 (192); classical 254 by the SAT solver and the default (254), the
  embedding 157 (157), the tableau 185, the table 107. The session ended on 2026-11-28 before its
  23:23 check, so the results waited until this commit. The `gh` token is valid again.
- 2026-12-01, about 15:00: **deduxit-orchestrator-2 takes over; part 2 of step 87 starts.** The
  second account's planning session stands in until the first account's weekly limit resets
  (2026-12-04 04:00), by `plan/notes/handoff-2026-12-01.md`. The author's answers: the 85 % usage
  stop does not apply to the second account; it runs **unattended** (decisions marked "(decided
  unattended)", as from 2026-11-28); every session starts as soon as it is ready. The second
  account stood at 49 % of its weekly limit (Fable 49 %), resetting 2026-12-02 06:00. Part 2's
  shared rules added to `plan/notes/briefs-87/common.md` (the signed parts, renames into the
  migration table, one wire level, the planning session's name); Fable's roles stay on Opus at
  `high` as in part 1. 87g1 (`Reason`, refusals and the meter in `limits`) starts on Opus 5.5 at
  `high`, cores 4-9.
- 2026-12-01, about 16:50: **87g1 reviewed.** 87g1 (Opus, high; the reviewer on Opus): `Reason`
  defined in `limits` (`deduxit::Reason`, gone from `linear` and `linear::search`); the refusals'
  constructors `Refusal::stopped`, `work`, `memory`, `Progress::new` and `limits::Meter` public, for
  engines; the 93 hand-built refusals call them; the private meters of the ordinary countermodel
  check, the modal model check, the rule files' checker, the lambda checker and reduction and the
  front door's check of a set or a basis count through `Meter`, each stop told what it was told
  before. **Decided unattended**: the ordinary countermodel check takes the meter's cadence (asks
  once 4 096 evaluations have passed since its last ask, not at each multiple of 4 096; verdicts,
  refusals, unit and bound unchanged; one changelog line), so that `Progress::work` means the same
  in every suite. Departures agreed: the search's `poll` keeps `Counted` (the threads' shared count),
  the lambda enumerator keeps its own tick (its memory test sits between the work bound and the
  ask); the lambda suite's units (F-5a-05) wait for a decision. Checked here: both target sets equal
  their oracles (`summary --against 86.csv` and `net-86.csv --counters`: no verdict, no counter
  differs; qbf/20#1 and #3 at 8 and 5 ms against the oracles' 80 ms, an outlier of 86's and 47's
  runs, every other recorded run 6 to 9 ms, the work equal); no struct expression of a `Work`,
  `Memory` or `Stopped` refusal left outside `limits.rs` (the grep finds test patterns only). The
  ratchet passed in the gate (lambda-check +0.69 % against its ceiling, within tolerance).
  `breaks 0.8.0`: `Reason`'s two old paths removed and the same items added under `limits`, the
  constructors and `Meter` added. From 16:05 (the author's word) wave G's one session has cores 2-15
  with 16 GB. Stacked on the plan commits; CI before `main`; 87g2 to the same worker.
- 2026-12-01, about 17:45: **87g1 on `main`; fixup-45 started.** 87g1's first CI run failed in
  three jobs on a Cachix download (an HTTP/2 stream error, no build began); the failed jobs re-run
  and passed (run 46683975621), and `plan/push-main.sh pzsyyszv` moved `main`. At the author's
  request (2026-12-01, 17:05) **fixup-45** (Opus, high; the reviewer on Opus; the client alone,
  cores 12-15, 87g2 moved to 2-11) makes four changes to the page: ordinary logic as the default
  suite, monospace for typed ASCII and Euler Math only for symbols (amending D25), typed syntax
  turned into symbols with Backspace as undo (Greek and the Hebrew letters mathematics uses), and a
  palette of each suite's connectives with a short explanation; its brief quotes the author.
- 2026-12-01, about 19:57: **87g2 reviewed.** 87g2 (Opus, high; the reviewer on Opus): root modules
  `deduxit::notation` (`Walk`, `Visit` public; `Stop`, `Stops`, `Notation`, `Atoms` crate-private),
  `deduxit::terms` (`FoTerm`, `FoTermId`, `Symbol`, `Args`, `Eigen`, `SymbolFault`, public at that
  one path) and `deduxit::tptp` (`Status` public, the clause reader crate-private); the linear suite
  re-exports none of them and names ordinary logic only in two doc lines of `search/options.rs`
  (87g4's). Departures accepted: `FoTerm`/`FoTermId` keep their names (a third `Term` beside
  `lambda::Term` and, until 87h5, `linear::Term`; 87h5 may rename), and `lltp::HYPHEN`/`DOT` keep
  their path (no signed row moves them). The reviewer's two findings fixed (the mutation scope takes
  `tptp.rs`; a `core.md` bullet corrected). Three ratchet ceilings lowered in a commit of their own
  (ordinary-kripke, session-linear, check-qbf-20-2). Checked here: both target sets' summaries
  against `86.csv` and `net-86.csv` recomputed (no verdict, no counter differs, 145 and 64); the
  grep of `core/src/linear` for `ordinary`. Stacked on fixup-45's brief; CI before `main`; 87g3 to
  the same worker.
- 2026-12-01, about 20:58: **fixup-45 reviewed.** fixup-45 (Opus, high; the reviewer on Opus; the
  client alone, `rsmzxsry..mnstoymu`): a first visit opens on ordinary logic (a link keeps its
  suite, a link naming none stays linear); a formula as typed is two faces in one plain `<input>`
  (Atkinson Hyperlegible Mono limited to ASCII by `unicode-range`, every other character falling
  through to the math font; a new npm font package through the lock's tool, its OFL served); ASCII
  forms turn into symbols as typed by Lean's rule, Backspace right after restores them and Ctrl+Z
  undoes them (`execCommand("insertText")`, kept for the browser's undo); Greek letters and ℵ ℶ ℷ ℸ
  by `\name`; a palette per formula input (WAI-ARIA disclosure and toolbar). Left out, as deduxit
  does not read them: ¬ in linear logic, the Lambek calculus's slashes typed, `true`/`false` in
  lambda-terms. Checked here on a local server in the app's browser, desktop and phone: the default,
  key-by-key replacement and Backspace's undo, the faces, the palettes of ordinary and linear logic.
  Two fixes sent back and made (palette symbols in the math font; the text before the page loads
  names the four suites). D25 amended in `plan/web/design.md`. Client tests 944, e2e 392 and its
  `nix flake check` passed in the session.
- 2026-12-01, about 21:51: **87g3 reviewed.** 87g3 (Opus, high; the reviewer on Opus): root modules
  `deduxit::view` (`InfId`, `ViewOptions`, `Layout`, `Structural`, `TextOptions`, `Labels`,
  `OpenGoal`) and `deduxit::session` (`GoalId`, `Inverted`, `Options`); `Drawn` crate-private in
  `export`; the linear suite re-exports none of them. `Labels::Table` keyed by a rule's name as
  text, so a user's labels reach LK and LJ, lambda-terms and rule files (one test per suite); every
  key 0.8.0 read reaches the same linear rule, the last of two spellings winning as before (the
  reviewer's finding). A table now reads any key (0.8.0 refused one no linear rule had): a rule
  file's names are known only once it is read, and one table serves several suites. No JSON form
  changed (`wire::LEVEL` stays 31). **Decided unattended**: the classical two-sided view takes a
  label table too (87g3 had kept it upright as 0.8.0 did): it draws the same rule names, and P3's
  aim is that a user's labels reach every drawing of the rule; one commit with its test. Accepted:
  `rules::GoalId` stays separate until P14. Checked here: both target sets' summaries recomputed (no
  verdict, no counter differs); no `pub use` of a moved type under `core/src/linear`. Stacked on
  87g4's brief; CI before `main`; 87g4 to the same worker.
- 2026-12-01, about 22:40: **87g3 on `main`, after a fix.** Its first CI run failed in
  `features-tests`: `core/tests/serialize.rs` imported `deduxit::session` outside
  `#[cfg(feature = "interactive")]`, which only the tests' build in every pair of features sees (the
  gate does not build it). Fixed here (`xoyomvtt`, the two imports gated), checked with `cargo check
  --no-default-features --features parse,serialize --tests`, CI passed (run 46744809169), pushed.
  `common.md` now asks a chain that changes a test file's imports to run `cargo hack check
  --feature-powerset --depth 2 --tests -p deduxit`.
- 2026-12-01, about 23:10: **87g4 reviewed.** 87g4 (Opus, high; the reviewer on Opus): every call
  of ordinary logic takes one `ordinary::Options` (the four bounds `path_length`,
  `restricted_backtracking`, `model_size`, `model_worlds` and `embedding`, the linear search's
  options), none from `linear::search::Options`, which names ordinary logic nowhere now; `Logic`,
  `Mode`, `System` and both options values have no `Default` (`Options::new(logic)`,
  `modal::Options::new(system)`); the batch's mode is `Option<Mode>`, a problem with none answered
  `Error::InvalidOption` (`Settings` must keep a `Default`); `Settings::ordinary` is a
  `settings::Ordinary` without a logic, the four keys under `ordinary.*`, old keys refused as unknown
  ones (no alias: the settings deny unknown fields, and 0.9.0 renames keys anyway). The command's
  output unchanged but two help files (the keys' names); its one default the library dropped is
  `settings::BATCH_MODE`; the tab names its bounds in `tab::defaults()` (8, 6, 4, as before); `about`
  names no default logic, mode or system. **The wire level is 32** (`wire::ORDINARY_SETTINGS`): a
  workspace's recipes and records hold settings, so the moved keys change a stored document, upgraded
  on reading; 87g5 adds to the same level. Its own copy of `xoyomvtt`'s fix fell away empty when
  stacked. Checked here: both target sets' summaries recomputed (no verdict, no counter differs); no
  `ordinary::` under `core/src/linear`; no `Default` on `Logic`, `Mode` or `System`. The report lists
  what the web client must change when it moves its pin (`about`'s `default` optional, two tests);
  F-8-10's change of the page's answers is left to a step of its own.
- 2026-12-01, 23:34: **87g4 on main.** CI's treefmt check failed on the bindings' call of
  `decide_within` in `web/src/ordinary.rs`, left unformatted when the chain was stacked; `nix fmt`
  fixed it (`kxvkttvp`), CI passed (run 46759195514), pushed. 87g5 runs on the 87g1 worker, stacked
  on `kxvkttvp`. Decided unattended for 87g5: F-6b-10 (LaTeX and Typst tables of the propositional
  Kripke and the modal countermodels) is left out, a step of its own after wave G; the outcome's JSON
  keys keep their externally tagged form; level 32 writes the first-order resolution read-back's
  error as an object, and its upgrade reads 0.8.0's `not_read_back` string.
- 2026-12-02, 01:15: **The author's second round on the page's input.** The bar must lay over the
  page, not push it; symbols only, the ways to type each in a tooltip; `0`, `1`, `?`, `!` out;
  command names à la Typst (`par`, `alpha`), `"alpha"` for a literal word, sub- and superscripts;
  Backspace right after a substitution gives back the typed text less its last character; the
  monospace face may be walked back (the author's to say). Decided unattended: the command names
  are the page's input method, as Lean's and Agda's are their editors', and deduxit's syntax does
  not learn them (`alpha` reads today as an atom, and the text syntax only grows by new tokens).
  The library gets two new tokens, a quoted name and names with sub- and superscript characters
  (fixup-47, after wave G, `plan/notes/briefs-87/fixup-47.md`), which the client takes with its
  pin move (fixup-48). fixup-46 (`plan/notes/briefs-87/fixup-46.md`) does the rest now on the
  fixup-45 session, cores 12-15.
- 2026-12-02, 01:17: **The author: "Math font throughout".** The formula fields set all their text in
  the math font, reversing fixup-45's mono face for typed text (D25 amended again); sent to fixup-46
  as part of its round.
- 2026-12-02, 01:58: **fixup-46 reviewed.** fixup-46 (Opus, high; the reviewer on Opus, four findings
  fixed): symbols by name as Typst writes them (`par`, `alpha`, `aleph`, `and`, `or`, `not`,
  `multimap`) or LaTeX's after a backslash, each only as a whole word and only in a suite that reads
  it; Backspace right after a replacement gives back the typed text less its last character; the
  palette laid over the page by CSS anchor positioning (a per-frame script where the browser has
  none), symbols only, the spellings in each tip, without `0`, `1`, `?`, `!`; the formula fields in
  the math font throughout, the mono face and its package gone. It also moved the cut dialog's
  symbols button beside its field: fixup-45's row of its own made the dialog cover the goal, and
  `cut.spec.ts` failed at the client's `main` 3 runs of 4. The client's flake check passed at
  `zruozsoy` (one axe walk flaky on its first try, 16 of 16 after). Until fixup-48, `"alpha"` turns
  to `"α"` and an atom named `pi` cannot be typed: the quoted name waits for fixup-47. Left: at a
  phone's width the new tab view's "About" button sits partly behind the bottom box (fixup-48 looks
  at it).
- 2026-12-02, 02:07: **87g5 reviewed, wave G done.** 87g5 (Opus, high; the panel on Opus, Opus and
  Sonnet; the reviewer on Opus): the Kripke model's checks are methods of `kripke::Model` in one
  place (`forcing`, `refutes`, `frame_fault`, `truth`, `MODEL_CELLS`), printed only through a
  suite's `Countermodel`; every "not valid" carries its countermodel,
  `Verdict::NotValid(Option<Counterexample>)` in ordinary and modal logic, the outcomes' and engines'
  model fields gone; a normal form's and an interpolant's results private; a first-order
  refutation's read-back a `Result`, written at level 32 (`wire::RELEASE_0_9`, renamed from
  `ORDINARY_SETTINGS`) in the error's form. The outcomes' JSON keys are unchanged, as decided; a
  hand-edited outcome with two countermodel keys is now refused (no release wrote one; the changelog
  says so). Accepted: a paramodulation step's read-back stays `Error::ReadBack` (a follow-up for wave
  H). F-6b-10 waits for a step of its own. The panel found one message changed, restored and pinned;
  18 000 side-by-side calls agreed. Checked here: under `core/src/linear` only doc comments changed,
  so no target set; stacked on `vwxntuzo` without conflict. The manual's slow intuitionistic LaTeX
  example (14 s in a debug build on the slow cores) goes to fixup-47.
  Correction to the 23:34 entry: first-order resolution's document is written only, so no
  `wire::upgrade` step reads 0.8.0's `not_read_back` string; none is needed.
- 2026-12-02 03:07: **fixup-47 reviewed.** fixup-47 (Opus, high; the reviewer on Opus, one finding fixed): every
  text reader takes a quoted name, `"name"` (the same identifier, NFC and keyword check; `"par"`
  refused with a hint; printed without quotes; TPTP and LLTP refuse `"` as before), and names with
  sub- and superscript digits (`p₁`, `A²`), through one rule in `name.rs` and a byte table that
  made `read-text` 2.4 % cheaper. In lambda-terms a subscript digit stays the variable's digit
  (`x₁` is `x1`), and System F refuses a type name holding one. The slow manual example now asks
  for `--method models` (9 ms). Checked here: both target sets' summaries recomputed (no verdict,
  no counter differs, 145 and 64 rows); `seq print '"alpha", p₁ |- p₁ * A²'` and `"par"`'s
  refusal tried. The refusal's hint speaks of symbols, which only the page converts; left for 87h4
  or 87h5's wording pass. Next: fixup-48, the client's pin move with quoted names and
  sub- and superscripts as typed.
- 2026-12-02 03:32: **fixup-48 reviewed.** fixup-48 (Opus, high; the reviewer on Opus, three findings fixed): the
  client's pin moved from 0.8.0 to `wpsnzvxs` (wave G and fixup-47; the module 2.2 % smaller at
  gzip), `about`'s `default` optional; between quotes nothing turns, so `"alpha"` stays the
  atom `alpha`; `p_1`, `q_12`, `A^2` and `p_i` (index letters `i j k m n` only) turn to
  sub- and superscripts at the trigger, never in lambda-terms (`x₁` is `x1` there); the tips name
  the quotes; the new tab view ends above the bottom box at a phone's width (the "About" button had
  sat 12 px behind it). Workspaces, sessions and links of 0.8.0 open alike in the new module; the
  client's flake check passed at `unlovqov`. Left: deduxit's SVG stretches a scripted atom (`p ₁`),
  its width table lacking the sub- and superscript digits: fixup-49, beside wave H.
- 2026-12-02 04:36: **87h1 reviewed.** 87h1 (Opus, high; the reviewer on Opus, three findings fixed): a linear
  sequent is built without text, `linear::Formulas` (`atom`, `add`, `dual`, `function`,
  `variable`, `predicate`, `equality`, `forall(name, body)`, `exists(name, body)`) and
  `Sequent::new(formulas, left, right)`, equal to the parsed sequent whatever the build order
  (8 000 random sequents); an atom's key bounded by the default `terms` and `memory_bytes`
  (shared terms asked for 2⁴¹ bytes); the families and the embedding build through it, every other
  reader through one crate-private constructor; `Proof::build` with limits and a stop,
  `Goal::occurrences` and `Forest::dual_literals` public. Byte for byte: 451 family instances,
  qcover's 177 problems, 4 368 linear images of ILTP. Accepted departures: `mist.rs` keeps its own
  arena (through `Formulas` `read-spec` rose 20 % and 115 problems would reorder); the families'
  `parse` gate lifts in 87h4 (added to its brief). Checked here: both target sets recomputed (no
  verdict, no counter differs); the struct literals of `Sequent` left outside `sequents/` are
  all in test modules.
- 2026-12-02 05:01: **fixup-49 reviewed.** fixup-49 (Opus, high; the reviewer on Opus, two text findings fixed):
  the five math fonts' advance tables hold the sub- and superscripts a name may have (37 rows, the
  file's `hmtx` where the font has the glyph, Chromium's serif fallback measured where not), so a
  drawing of `p₁ ⊢ p₁` is within 1 thousandth of an em of its natural length (603 before). `ᵢ`
  and `ⱼ` added beyond U+2070 to U+209F, since the page writes them (departs from the brief,
  accepted). Its report found that Euler Math has no script glyph (the default PNG of `p₁` shows
  `p□`) and LaTeX writes the character raw; decided unattended: fixup-50 writes a name's scripts
  as each export's own (LaTeX `p_{1}`, Typst, a lowered or raised glyph in SVG, PNG and PDF,
  Rocq), on the same worker.
- 2026-12-02 05:23: **87h2 reviewed.** 87h2 (Opus, high; the reviewer on Opus, four findings fixed): ordinary
  first-order formulas, terms and derivations built from code (`ordinary::Formulas` with the shape
  agreed with 87h1, `eigenvariable` besides; `Inference::new`, `Derivation::new` with the
  reader's shape checks), `Rule::ALL`, `STEPS` and `spellings` public and the command's copies
  gone; a rule file's derivation with typed ids, the order of positions on
  `Calculus::positions`; lambda-terms from `Parts` and `Term::from_parts`, `Node::operands` as
  the one public walk, a type printed through `ShownType`. One bound on a built atom's key and a
  quantifier's term (`Interner::key_within`, `term_within`) shared with the linear builder.
  `lambda-check` +1.74 % (the walk as an iterator, within its ceiling). Checked here: both target
  sets recomputed (no verdict, no counter differs); stacked on `wwyryqyl` without conflict. 87h4
  starts on the same session at once (its card withdrawn), with `Term::from_parts`' errors added
  to its brief.
- 2026-12-02 06:39: **fixup-50 reviewed.** fixup-50 (Opus, high; the reviewer on Opus, one text finding fixed):
  every export writes a name's sub- and superscripts as its own scripts, from one split
  (`export/scripts.rs`): LaTeX `p_{12}`, `A^{2}{}` (an empty base before the dual's `^\bot`),
  Typst `p_(12)`, SVG a smaller math-italic run lowered or raised, so the default PNG and PDF in
  Euler Math draw `p₁₂`, `A²`, `xᵢⱼ` without a `.notdef` box (seen here in its PNG); Rocq
  keeps the subscripts it reads and escapes the superscript digits. Names without a script are
  byte for byte as before; `render-latex` 8.6 % cheaper (its ceiling lowered in a commit of its
  own). A script that starts a name, and `ₔ`, stay as typed (the page writes neither). Stacked on
  `vtusvxpt` without conflict; 87h3 goes to the same worker, its card withdrawn.
- 2026-12-02 06:53: **87h4 reviewed.** 87h4 (Opus, high; the reviewer on Opus, six findings, five fixed, one kept
  with its reason): `Error`'s variants named after their codes (six renames, no code changed); one
  refused step, `Error::Step(RefusedStep)` with one code `step` in every session
  (`step_refused` gone); the Kripke, structure, rule-file and calculus checkers name their world,
  symbol, node or rule as data in `details`; `Error::MalformedTerm` for built lambda parts; the
  bindings build their refusals with the library's constructors (`unknown_name`, `json`,
  `invalid_option`); the families need no `parse`. A workspace with a refused record is written
  at level 32. Accepted: the place as fields beside the text, not an enum of every fault (the brief's
  wording); `check --format json` and the batch keep their level, since only keys were added.
  Checked here: stacked on fixup-50 without conflict, Clippy on the combined tree (the Rocq
  export's error renamed under fixup-50's changes). The client needs nothing; it may later read
  `details.world` in the model editor.
- 2026-12-02 07:46: **fixup-51 reviewed.** fixup-51 (Opus, high; the reviewer on Opus, three findings fixed):
  LaTeX and Typst write a propositional Kripke countermodel and a modal one as tables (`world`,
  `above` or `sees`, `forces`, the model's world bold), checked first, bounded by
  `derivation_bytes`, asking the stop per world; `prove --format latex|typst` writes them where
  it said "no drawing" (the lock's `format-latex-countermodel` reblessed in the same commit, a modal
  one added); the protocol's `ordinary.export` takes a propositional model too. F-6b-10 closed.
  Left: `check` of a modal outcome in a drawn format and a modal table through the protocol, if a
  user asks. Stacked on `nvssyqxq` without conflict. 87r5 ran on 2026-11-28; the freed session waits
  for 87h3, after which 87h5 renames.
- 2026-12-02 08:15: **A soundness bug on main, found by 87h3's reviewer.** `prove_goal` (and `race`,
  `prove_with`) on a goal whose members lie below a binder read one variable as two atoms (`p(#0)`,
  `~p(#1)`), so `|- forall x. (p(x) par forall y. ~p(x))` with members 2 and 4, a provable `⊢
  p(x), ~p(x)`, was answered unprovable (exhausted by default, a saturated set the check accepted
  with the inverse method forced). Only the public goal calls reach it; the command, the sessions
  and the page never search such a goal, and the checker already refused a proof of one. Decided
  unattended: 87h3 fixes it, the front door refusing such a goal before any engine runs (also ending
  an affine panic the panel found), with `panel-argument` again on that commit; 87h3 had proposed a
  fixup of its own.
- 2026-12-02 08:58: **87h3 reviewed.** 87h3 (Opus, high; the panel on Opus, Opus and Sonnet, the argument member
  twice; the reviewer on Opus): an engine outside the crate implements `linear::search::Decide`
  (`name`, `decide`; `counters` and `admits` by default) and answers `Found` through
  `prove_with`; `Outcome`'s fields private behind accessors, the engine a `Decider`,
  `Engine::Unknown` gone; **every refutation the front door returns is checked** (a verdict's
  "unprovable" is a certificate but for `Exhausted`); constructors for each refutation kind;
  `ordinary::Outcome::of_derivation`, `of_countermodel`, `unknown` (`{"method": "given"}` at
  level 32); the manual's page "Write your own engine" and the guide's section, both run by the
  readme test; the consumer test passed, ten of its thirteen points solved (names 87h5, paths 87h8,
  the data-model feature 87j1). The soundness fix: `Goal::new` refuses a member below a quantifier
  (`Error::GoalBelowQuantifier`, under "Fixed"), which also showed a wrong "proved" of `⊢ p(x),
  ~p(y)` and an affine panic. The panel also found a work count that wrapped at an outside engine's
  `u64::MAX` (now saturating) and a forest-wide binder test that refused sound refutations.
  `refute-classical`'s ceiling raised 1 % for the check of the assignment (accepted). Checked here:
  both target sets run again at the head on cores 2-3 (no verdict, no counter differs).
- 2026-12-02 10:13: **87h5 reviewed.** 87h5 (Opus, high; the reviewer on Opus, seven findings answered): the
  linear suite's `Term` and `TermId` are `Node` and `NodeId` (with `node`, `nodes`,
  `operands`), a linear proof's node `ProofNode`; one verb per notion across the suites
  (`atom` makes, `find_atom` looks up; `is_finished` and `finished`; a rule-file session's
  `goals` an iterator and `goal` a `Result`; `X` and `X_within` for `compare`,
  `herbrand`, `interpolate`, `normalize`); the linear `Side` is `Position`; every value a
  user names reads by the library's one name in kebab case (`system-f`, `normal-order`, written
  at level 32, the old spelling a serde alias), and the command's 19 mirror enums are gone (flags read
  `NAMES`); the quoted keyword's hint in the command's words. Keys, tags, verdicts and codes stay
  snake case (decided unattended). Accepted: `--help` lists some flags' values in the library's
  order. 25 rows of the migration table. Checked here: both target sets' summaries recomputed (no
  verdict, no counter differs); stacked on `yqzpwwyu` without conflict; the text checks pass.
- 2026-12-02 13:01: **87h6 reviewed.** 87h6 (Opus, high; the reviewer on Opus, four findings fixed): the protocol's
  registry a value written once in the page's order (`Registry::all()`, `Registry::new` for a
  page's suites, open to an outside suite with public constructors), the workspace holding its
  registry, `lambda.render` with text and judgement; `wire::read` reads one document and refuses
  what follows; `linear::Document` and `DocumentForm` tell a linear document by its keys;
  `linear::nets::Net::of` public; `rules::built_in` the one table of the calculi by name;
  statistics' labels of ordinary and modal methods in the library; serde forms for the workspace's
  states and the id newtypes (bytes unchanged). Accepted: the command's trailing-text message is the
  library's now (no example pinned it); `Suite` asks `RefUnwindSafe`. The client's one change
  (`clausal.test.ts` reads `suites[1]`) goes to 87h7's client half. Checked here: both target
  sets recomputed (no verdict, no counter differs); stacked on `sxqurlyq` without conflict.
- 2026-12-02 14:13: **87h7 reviewed (deduxit's half).** 87h7 (Opus, high; the reviewer on Opus, two findings
  fixed): step-by-step proving is a protocol over JSON, `protocol::Session` (`start`, `view`,
  `candidates`, `apply`, `undo`, `close`, `hint`), offered by `Suite::session` and
  `Registry::session`, implemented by the linear, ordinary and rule-file sessions; the linear
  session's hint, invertible steps and cuts moved from the bindings into the library; the bindings
  export one set of session calls with the suite first (fourteen per-suite exports and `describe`
  gone), the views' key `finished`; `TwoSided::of` draws a classical derivation two-sided with or
  without its writing; a rule-file session's `proof` and `show` take the other sessions' formats.
  No stored form changed. Accepted: a malformed step in a session call is the library's `json`
  error; `proof FILE.txt` in a rule-file session writes the node list. The web module +8 KB (2 982 350
  bytes at gzip, under 3 020 000). Checked here: both target sets run at its head on cores 2-3 (the
  session's message did not reach it; no verdict, no counter differs). The client half (`nqulmvwp`)
  waits for this to land, then the pin moves. Seen there: at a phone's width the natural deduction
  tab's logic toggle overlaps its intro text (a client fixup later).
- 2026-12-02 14:31: **87h7 complete: the client on its session calls.** The client's pin moved to `vlykzwzx`
  (`tlpuwyxv`, "flake.lock: Update deduxit") and `nqulmvwp` calls deduxit's one set of session calls
  with the suite first, reads `finished` in every view, sends the lambda calculi's kebab-case names
  at the boundary (its own links keep `system_f`), finds the ordinary suite by its key. The client's
  flake check passed without the override (1 154 unit, 395 end-to-end); pushed to the client's
  `main` (`nqulmvwp`). Left for a client fixup: the natural deduction tab's logic toggle overlaps
  its intro text at a phone's width.
- 2026-12-02 14:47: **fixup-52 reviewed.** fixup-52 (Opus, high; the reviewer on Opus, two findings taken): every
  view in the drawing's place (`.method`: natural deduction, modal, lambda-terms, the truth table,
  the tableau, a calculus of one's own) starts below both rows of toggles where a phone wraps them,
  reading the toggles' measured height as the new tab view does; at 375 wide the second row had lain
  46 px over natural deduction's intro, the modal verdict and the lambda view's first line. A
  Playwright test at 320, 375 and 412 wide failed before and passes after; the client's flake check
  passed. Pushed to the client's `main` (`wxxzvvww`).
- 2026-12-02 16:08: **87h8 reviewed; wave H done.** 87h8 (Opus, high; the reviewer on Opus, five text findings
  fixed): every public item at one path (559 items, none at two; 81 had two or three): a suite's
  items at its root (`linear::Proof`, the front door at `linear::`, the nets at
  `linear::nets::`), the shared limits and settings at the crate's root, their modules public only
  for what the root does not hold; ordinary logic's part of `rules` moved to `ordinary`
  (`ordinary::natural`); `Eq` on the proofs, forests, structures and arenas, `Walk` `Send +
  Sync`, `race` reading its threads from the options, `ordinary::Derivation::sequent` a
  `Sequent`. Accepted: `ordinary::Outcome` and `modal::Outcome` behind accessors like the linear
  one (with `with_countermodel`); of the 82 items nothing outside the core named, 72 stay public
  (50 for a signature, 22 for a use the rustdoc documents), 7 went. The search journeys within
  0.07 % of the base. Checked here: both target sets' summaries recomputed (no verdict, no counter
  differs); stacked on the wave I and J briefs without conflict. For 87k1: the guide names an
  `outcome.model` no type has.
- 2026-12-02 18:05 to 22:32: **87i1, 87j1, 87i2 and 87k2 reviewed and on main; wave I done.** 87i1
  (the suite under the verb, a settings table per suite, `--mode`; the dataset's stored flags in
  0.9.0's form, dataset 2.0.0, after CI found `build.py` on the old command), with the Rocq
  library's README line (`ptqynkup`) and the client's half and pin (`yvqmpvkl`). 87j1 (one
  `export`, `serde`, the engines behind a default `search`: 35 % of the library, 38 % of a
  release build; resolution's and the interpolant's checks stay behind it, accepted). 87i2
  (completions for seven shells, 48 man pages, the check `terminal`, the greeting, `--form-limit`;
  the package budget 186). 87k2 (one heading order, an example and a link per help, the flags
  moved to the suites that honour them, `grade` applying `--ill-syntax`, accepted). Every target
  set unchanged. 87j2 (the web module 5.5 % smaller; a module per suite would cost 17 % more)
  reviewed and accepted, being restacked after my rebase raced with its session.
- 2026-12-02 23:09: **The author: "Before making the new release, carry out a comprehensive dependency
  update. Fit it in the schedule where you think it sits best."** Placed as **87y**, after 87j2
  and 87k1 land and before 87z, whose baselines then measure what 0.9.0 ships: the skill
  `update-deps` in full (Cargo.lock, flake.lock and the toolchain, majors and pins, the fuzz
  nightly, the actions of all three repositories, the client, the Rocq library's lock first),
  brief `plan/notes/briefs-87/87y.md`, on the first worker that frees, cores 10-15.
- 2026-12-03 10:12: **Step 87 complete; 0.9.0's contents on main.** 87y (every dependency: Rust
  1.100.1, 14 crate patches, nixpkgs, the fuzz nightly, the client's npm; held resvg, skrifa,
  minicov, install-nix-action v32, astro 7.4.13; both target sets equal to 86), with the Rocq
  library's lock and the client's pin and updates on their mains. 87z (every audit baseline again;
  the changelog's "What breaks" in an upgrade's order, checked against `breaks 0.8.0` both ways;
  the consumer test builds, 9 of its 13 obstacles gone; two compile timings taken beside another
  project's flake check need a quiet rerun, not blocking). The author's stop at 10:45 (moved from
  10:00); the author: "Then let's do that afterwards": step 88 starts after 10:45 on the 87z worker.
- 2026-12-03, about 13:00: **0.9.0 tagged.** Step 88 reviewed (its reviewer's sixth finding, the
  tip for 0.8.0's `seq print --logic` naming a command that exited 2, fixed here in `xlqpllwn`
  with a unit test). rocq-deduxit's release commit `dd1300fb` (CI green), on the author's yes the
  signed tag object `0cfb3ffd` (verified valid) and `refs/tags/v0.9.0`; its release published
  with `rocq-deduxit-0.9.0.tar.gz`. deduxit's lock moved to it (`wotokkut`), the chain on main at
  `d42b41bc` (`ptsspvwx`, CI green there), on the author's yes the signed tag object `44352b33`
  (verified valid) and `refs/tags/v0.9.0`; its release workflow waits for the author's approval
  in `crates-io`.
- 2026-12-03: **0.9.0 released.** On the author's approval in `crates-io`, the release run
  47110271381 published `deduxit` and `deduxit-cli` 0.9.0 to crates.io and the GitHub release
  "deduxit 0.9.0" with 17 files. Left for the author: the opam submission of rocq-deduxit and an
  upload of the dataset 2.0.0, when they choose; for the planning session: the Zenodo check of
  both repositories, the two compile timings 87z marked for a quiet rerun, and the re-survey of
  `plan/later.md`.
- 2026-12-03 17:42: **The two compile timings again** (`plan/audit/stage0.sh timings` at
  `yxlkmtmm`, cores 13-15, three jobs; the machine without another build, though its load
  average ended at 1.9, 4.0, 4.8): the command's release build 334 s wall, 512 s CPU (87z's loaded
  run 339 / 514, the audit's baseline 302 / 471), the core crate alone with its defaults 49 / 76
  (87z 47 / 73, baseline 40 / 63). So the growth 87z measured is the code's, not the load's: +11 %
  and +22 % wall against the baseline, from the core crate's 10 % more lines and, in the release
  build, the command's binary (138 s) with 87i2's completion and man-page crates. Not a defect;
  a candidate for the re-survey if compile time matters. The tests built took 158 s (87z 119,
  baseline 120) and ran in 174 s (87z 181, baseline 202).
- 2026-12-03, about 19:45: **Disk cleanup** (the author's request through their disk-space session,
  the disk at 94 %, 62 GB free): `cargo clean` of every idle checkout's `target/` and two
  `fuzz/target` (about 410 GB); on the author's yes, 36 finished workspaces forgotten and deleted (17
  in deduxit, among them `audit`, whose one commit off main, the journal's "proposal is signed"
  entry of 2026-11-27, stays in jj's history; 11 in the client; 8 in the Rocq library) and 13
  finished sessions' scratch folders in `/tmp/claude-1000`. Kept: the two workers' workspaces
  (`wt-step-87g1-e0ae26`, `wt-step-fixup-45-1f3d3d`) and the live sessions' scratch. `/home` 511 GB
  free (46 %). The Nix store shrinks at the author's next `nix-collect-garbage`. The author made
  cleaning up after a merged or stale worktree a standing instruction (`plan/handoff.md`,
  "Housekeeping").
- 2026-12-03 22:35: **fixup-55 landed** (the author's "Yes, update now": what the age gate had held,
  under their exception until 2027-01-15): deduxit's flake.lock, fuzz nightly and actions, the Rocq
  library's lock and actions, the client's npm packages and actions, each pushed with CI green in
  all three repositories and the page deployed. Its workspace's `target/` cleaned at once by the
  new rule: `/home` 635 GB free (33 %). `plan/notes/handoff-2026-12-03.md` brought up to date for
  deduxit-orchestrator. No session runs.

- 2026-12-05, about 01:36: **The seventh baseline started** at the author's word (01:01: "You can
  start the benchmarks in 30 minutes. Make sure they are fair (e.g. by using cpu time instead of
  wall time, etc) and resumable"). Detached at `main` (`vkuqqovk`), the default cores, into
  `bench/results/2026-12-05/`; resumable by `bench/baseline.sh --detach` without `--fresh`. Every
  row records `cpu_ms` and `wait_ms` beside the wall time; the report gives CPU-time medians beside
  RESULTS.md's wall times and flags rows that waited for a CPU over 1 % of their time. The time
  limit and RESULTS.md's tables stay in wall time: moving them to CPU time is a change of the
  harness, offered to the author.
- 2026-12-05, 05:22: **The seventh baseline landed** ("Benchmark baseline of 2026-12-05",
  `zlrsmnvv`). Two parts: 01:36 to 03:57, then 04:18 to 04:46. At 01:36 my own `jj new main@origin`,
  run just after the start, snapshotted the run's first rows (four LLTP stage CSVs and
  `starts.txt`) into a stray change and checked out a commit without them, which deleted them
  while the harness kept writing to the deleted files. `starts.txt` was restored from that change,
  the orphaned logs moved aside, and the resume at 04:18 reran `lltp-classical`,
  `lltp-intuitionistic`, `lltp-forward` and `lltp-rarer` in full (the memory
  `jj-snapshots-generated-files` now says: no jj command that moves `@` while a run writes into
  the checkout). Verdicts: the ILTP decided counts equal the sixth baseline's (intuitionistic
  255/225/188, minimal 255/225/193, classical 254/157, table 107, tableau 185); the summary's
  mismatch rows identical (the LLTP header contradictions); the only errors SYN007+1.014's
  occurrence-limit refusal. Fairness: sequential solved runs that waited for a CPU over 1 % of
  their time 4 338 of 26 370 (sixth 3 689), `†` problems 742 (sixth 209); the package throttled
  for 649 s and 464 s in the two parts (sixth 56 s). On problems of at least 100 ms the CPU-time
  medians move with the wall-time ones within a few points, so waiting did not distort them: the
  first part's ILTP, family and engine configurations are 7 to 20 % slower in both, the four
  rerun LLTP passes within 2 % (`lltp-forward` 7 % faster), the parallel stages 3 to 9 % faster.
  CPU time does not correct for the throttled clock; whether the slowdown is the code (step 87,
  0.9.0) or the machine needs a pinned comparison of both builds (`bench/pinned-time.py`) or the
  ratchet's instruction counts.
- 2026-12-05, 12:28: **The seventh baseline's slowdown is the machine, not the code.** At the
  author's "Do it now", a pinned comparison of the sixth baseline's build (`5e054d5cfdd0`) against
  `main` (`bench/pinned-time.py`'s method: CPU time, both builds at once on cores 2 and 3, swapped
  halfway, five rounds, each run a process of its own) on the configurations that had slowed:
  seven ILTP configurations, the classical families, the focused and net engines' rows, and
  `lltp-intuitionistic` as a control. 10:58 to 12:28, cores 2 and 3 held for it by
  playground-orchestrator. Every row's median ratio (main / sixth) lies between 0.981 and 1.014;
  the ILTP rows summed 0.997; the classical families, cut to one round after it took 47 minutes
  per build, 1.008. Round-to-round spreads were 4 to 10 %, larger than any difference between the
  builds. So the code did not slow down, and the 7 to 20 % of the baseline is the machine's, most
  likely its throttled clock (649 s and 464 s against 56 s); no defect, nothing for the re-survey. The figures stay in
  the planning session's scratchpad; the baseline's numbers stand as measured.
- 2026-12-05, 16:23: **Benchmark runs on one thread are limited and measured in CPU time** (the
  author: "Move the time limit and tables to CPU time"; `xwsrkvwx`, CI green). The harness's
  limit, `summary`'s and `compare`'s times, late verdicts and the growth series' ends use CPU time
  on one thread and keep wall-clock time on more threads and for other provers (`runexec` limits
  those by wall time); `run::measured_ms` is the rule, falling back to `time_ms` for files without
  `cpu_ms`. `cpu_ms` now comes from `clock_gettime(CLOCK_PROCESS_CPUTIME_ID)` through rustix (a
  direct dependency of the harness, already in the lock), to the nanosecond, where
  `/proc/self/stat` gave 10 ms ticks. The parent's kill gives a one-thread child twice its limit
  plus the grace in wall time. Checked live: a 2 s limit on a core shared with a busy loop
  stopped at 2.008 s CPU after 2.675 s wall; on two threads at 2.02 s wall (3.96 s CPU). The
  families at `--timeout 5` without a mismatch, the gate, `cargo deny`, the manual and its links.
  The figures (`plots.py`) and `ranking` stay on wall time; the target sets' oracles were taken
  under the wall limit, so a row near its limit may now decide on one side only.
- 2026-12-05, 16:46: **CPU and wall-clock time everywhere in the benchmarks** (the author: "switch everything
  to cpu time + wall time", "including the harness for future runs"; `xpkumwon`). Every row's new
  last column `limit_clock` says which clock its limit counted (`cpu` on one thread, `wall` on
  more); other provers on one thread are now limited in CPU time too (`runexec --timelimit`,
  twice the limit as `--walltimelimit`; checked: a busy loop stopped at 2.3 s CPU after 3.2 s
  wall). `summary`, `compare` and `ranking` print CPU time with wall-clock columns, a cell of a
  run on more threads adds `(wall …)` (`473 µs (wall 2.6 ms)` on two threads: the pool's start);
  late verdicts, the growth series and the figures use the limit's clock. Files without the
  column, every one up to the seventh baseline, read as wall time, since their `cpu_ms` counts in
  10 ms ticks. The families at `--timeout 5` pass `summary --strict`, the gate passed, the
  manual builds with its figures.
- 2026-12-05, 17:36: **The comparison with the other provers made fair** (the author: "Please make them fair
  (feel free to do some more research first). I will ask you to run them, most likely
  overnight"; `lpxkyuqu`). Research (BenchExec's STTT paper and docs, CASC, the SAT
  competition, the ILLTP paper): CPU-time limits pinned per run, an answer after the limit
  unsolved, every system on a problem before the next. The data: at 10 s Sympli had 55 answers
  in 5–10 s and 14 late, the Maude prover 26 and 38, deduxit 9 and 0. Now: 60 s of CPU time on
  one thread (`runexec --timelimit`), every tool of a problem on the stream's one core, and
  `run --tools --stop-series` (a series stops at its first failure for every tool alike; on the
  10 s data it saves 10 280 of 13 375 runs at the limit and loses 35 solved, 24 of them
  deduxit's). Checked: `comparison.sh --quick` (851 runs, every tool), a Petri-net series with
  deduxit, Sympli and Maude in order of size, skipped after the first failure, resumed to the same
  rows, the ranking's new `skipped` column; the gate, the manual. The night's command, cores
  (11 streams on 2–12, the default on 13–14), memory and an estimate of 9 to 11 hours, resumable
  over two nights, are in `plan/notes/comparison-night.md`; it waits for the author's word.
- 2026-12-07, 10:36: **`later.md` holds only what is not built** (the author: "trim down
  @plan/later.md so that it only contains things that haven't been added yet"). Five agents
  judged every entry against the code, the reports and `docs/src/status.md`; what a step built,
  or what was dropped for good, is gone (2 897 lines to 940; the history is in jj and
  `plan/reports/`). Kept: the ranked list's kept candidates with their reasons, the measured
  weaknesses of the engines, the author's items (opam, Zenodo, nixpkgs, MCP, SHA-256 of
  2026-12-05), the kernel crate's remaining copies, the research goals. The table of open entries
  went, since every section left is open. `core-ordinary.md` no longer cites a removed
  requirement.
- 2026-12-07, 11:22: **Every dependency updated** (the author: "do a comprehensive dependency update (including
  serde_json)"; RUSTSEC-2026-0649 and -0650 against serde_json 1.0.154 had failed the online
  advisory check). deduxit: `Cargo update` (`qxmtztzk`: serde_json 1.0.157, cc, ctrlc, memchr,
  rustc-hash and three more; the gate passed), `flake.lock: Update` (`pqyyozpm`: nixpkgs,
  rust-overlay, rocq-deduxit; rustc stays 1.100.1), the fuzz workspace's lock (`zqkuzmvq`) and
  its nightly 2026-12-06 (`nrqsptvl`); every flake check and the advisories green on CI, main
  pushed. Held: minicov 0.3.9 (wasm-bindgen-test's exact pin), resvg 0.50 and skrifa 0.50 (krilla
  still on usvg 0.47); nanoyalla, Kani, wasm-bindgen and every action already current.
  rocq-deduxit: its `flake.lock` (nixpkgs; its check passed, main pushed, `mprnomwu`). The client:
  npm (`rvvlmkmn`: solid-js and @solidjs/web 2.0.5, two fonts 5.3.1, 13 transitive patches by
  name), its `flake.lock` (`xqyopvtw`, deduxit's new main); its check passed, main pushed. Held
  there as its rules say: TypeScript 6, @types/node 24, Playwright 1.64.1 (nixpkgs' driver),
  vscode-languageserver 3.18 (it split the copies on 2026-12-03).
- 2026-12-24, 14:50: **Every dependency updated, majors included** (the author: "a comprehensive dependency
  update for all deduxit repos"; from now on every update is this whole one, and the library is
  pushed before its consumers: `update-deps` says so). rocq-deduxit: `flake.lock` and two actions,
  main pushed (`wlptonqx`). deduxit, main pushed (`utorroty`): `Cargo update` (`sxvkklwz`),
  mimalloc 3.7.3 (`vyxnwnwr`: the static binary as fast as before), `flake.lock` (`ylmmtvrx`:
  nixpkgs of 2026-12-17; rustc stays 1.100.1, since 1.101 is not out), the fuzz nightly
  2026-12-24 (`ttrwouox`) and lock (`kzpmrqnk`), two actions (`monwxwur`), the new shfmt's format
  (`pyuxzkvy`), NanoYalla corrected for Rocq 9.3 (`npmktzkq`), Kani 0.69.0 (`utorroty`, 17
  harnesses). Every flake check green on CI. The Windows jobs of `install.yml`, red since 0.9.0,
  name the suite again (`yxwupuym`). Held: resvg 0.51 and skrifa 0.50 (krilla), minicov 0.3.9
  (wasm-bindgen-test's pin), zune-jpeg 0.5.19 (it takes the renderers' module over its budget; the
  author decides). The placeholder's action is pushed (`stpprstq`). The client: npm with
  fast-check 5 and Node 26 (`wlkssrtm`), the actions (`tnuwskkk`), `flake.lock` (`xqlyxmxr`) and
  five exemptions for the new Biome (`szmxkozz`); its full check passed, pushed on the
  author's yes and deployed at 15:12. Held there: TypeScript 7 (`@astrojs/check`), Playwright 1.66 (nixpkgs' driver), vite
  8.4.6 (astro's rolldown).
