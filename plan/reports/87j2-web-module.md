# Step 87j2: the web module, the registry from the page's list (report)

Run on 2026-12-02 by one session on Opus 5.5 at `high`, in the workspace
`../deduxit-wt-step-fixup-45-1f3d3d`, from `plan/87-refactor.md` (87j2,
wave J, after 87j1, no panel) and the briefs
`plan/notes/briefs-87/common.md` and `87j2.md`, on cores 10 to 15
(`MemoryMax=8G`, six jobs and test threads). The chain was made on
`rurptmun` (main with 87j1's features), rebased onto `ntvxlxyw` (main
with 87i2), where everything below the measurements was run again, and
then onto `kysvroox` (main with 87k2 and 87k1's brief), where the gate
and treefmt ran again; each rebase met one changelog conflict in
"### Changed", resolved by keeping both sides' lines.
P25's steps 3 and 4 of the signed proposal.

## What landed

- **`xuzqlqnn` Give each operation its own functions, and make a suite
  with some of its operations** (P25 step 3, the library's half):
  - Each built-in `Operation` carries its `runner`, its `checker` and
    the `kinds` of its suite it takes or makes, and each built-in
    `Kind` its `reader`, all crate-private and skipped by serde
    (`Operation::new` and `Kind::new` leave them empty, so an outside
    suite runs through its own trait methods as before). The five
    suites' `run`, `check` and `summary`, each one `match` over every
    name, became one function per operation, checker and kind (the
    bodies moved as they were), and a suite's trait methods go through
    `protocol::Offered`, which finds the operation or kind offered and
    calls its function. So no function names every operation, and the
    linker keeps only what a program's registry reaches.
  - `protocol::{ordinary, linear, modal, lambda, rules}` are public
    modules: each holds its suite's type (`Ordinary`, `Linear`, `Modal`,
    `Lambda`, `Rules`) with `const fn only(&[…])`, and a constant per
    operation (`ordinary::DECIDE`, `modal::EVALUATE`, …; 59 in all,
    some behind `export`, `rocq` or `sat` as their operations are).
    `only` panics (at compile time in a `static`) on an operation of
    another suite; the suite's kinds are those its operations name, made
    at the first ask and kept (`OnceLock`), the full suite's `KINDS` in
    their order. `Kind` derives `Clone` for that.
  - `Workspace::in_registry` and `Workspace::pack` name every field:
    `..Self::default()` built `Registry::all()` and so linked every
    operation into the module even with a registry of its own (the first
    "after" build was 2 999 198 bytes, larger than before, for this).
  - Tests: `a_suite_offers_only_the_operations_it_is_given` (a registry
    of the ordinary suite with `translate` and `decide` refuses `start`
    with the two names known, lists the sequent and outcome kinds, runs
    and checks a translation) and `a_suite_refuses_another_suite_s_operation`.
  - Records: `core-protocol.md` (the functions per operation, `only`
    and its kinds, why `in_registry` names every field, adding an
    operation), the manual's protocol chapter and the guide's
    reference (a paragraph each), the changelog's Added and Changed.
- **`wqqrptlw` Build the web module's registry from the page's list**
  (P25 step 3, the bindings' half): `web/src/shared.rs`'s `registry()`,
  the five suites in the page's order made with `only` and what the page
  runs (below); every protocol call (`shared::ran`), the sessions,
  `about`, `workspace_statement` and the workspace's readers
  (`read_trusted_in`, `read_in` for `workspace_open`, `in_registry` for
  an empty one) go through it. A test,
  `a_modal_decision_is_run_and_an_operation_the_page_lacks_refused`
  (the page's `joinedModal` run and summarized, and an
  `ordinary.resolve` recipe refused as `unknown_name`) and
  `an_embedding_and_its_proof_are_made_and_checked` (the page's
  "embedding" action and its check). `web.md` says the registry is the
  page's list and what adds to it.
- **`qrnmrwom` Lower the web module's budget to 2 860 000 bytes**
  (from 3 020 000; 1.3 % above the new size, about the margin the old
  ceiling had).
- **This report.**

## The page's list

Read in the client's `main@origin` (`yvqmpvkl`): every operation name in
its sources (the workspace's actions in `src/lib/workspace.ts`,
`src/islands/Workspace.tsx` and `src/islands/Views.tsx`) and the
bindings' protocol runs (`web/src/modal.rs`, `lambda.rs`):

| suite | operations the page runs |
|---|---|
| ordinary | `start`, `translate`, `embed` (workspace nodes), `decide` (asked by `translate`'s check) |
| linear | `start` (a proof of an embedding's image), `prove` (asked by `embed`'s check); the tab's own proving is the session, which is no operation |
| modal | `decide` (the tab and its workspace node), `countermodel`, `evaluate`, `calculus`, `draw`, `export` |
| lambda | `check`, `reduce`, `infer`, `render`, `inhabit`, `enumerate`, `draw`, `export` |
| rules | none: the session alone |

Every one of them is run by a test of the bindings (the workspace's
translation, embedding and their checks, the modal and lambda tests), so
one missing from the registry fails a test (`unknown_name`), as the
brief asked. Not on the list: every other ordinary operation (the tab's
decisions run through the library's own calls, not the protocol), the
other linear operations and every rules operation, `modal.derivation`,
and each suite's `duplicate`. The first list left out `ordinary.embed`
and `linear.start` (a grep of a stale checkout of the client); the
review found it, and they and `linear.prove` are in, with a test.

## The measurements

Measured as 87d2 did: `cargo build --release` of `deduxit-web` for
wasm32, `wasm-bindgen --target web`, `wasm-opt -O3` (stripped, as the
package ships it) for the size, and the same with `-g` and
`--keep-debug` for the names, attributed by a script over the name
section (twiggy is not in the devshell); cores 10 to 15.

| build | raw | gzip -9 |
|---|--:|--:|
| before (`rurptmun`) | 8 582 157 | 2 988 896 |
| upper bound: the operations and kinds the page does not use cut out by hand (probe) | 7 982 548 | 2 789 890 |
| the probe with every kind's reader kept | 8 144 022 | 2 835 764 |
| after, without the embedding's three operations (review's finding) | 8 071 991 | 2 812 832 |
| after (`wqqrptlw`) | 8 123 055 | **2 824 600** |
| after, the package (the `budget` check on `ntvxlxyw`) | | 2 824 372 |

−164 296 bytes at gzip (−5.5 %), −459 102 raw; the embedding's
operations cost 11 768 of what the first list saved. Where the bytes
went (on the build without them; code
bytes after `wasm-opt`, by module): `protocol::ordinary` −178 655 (its
run of 25 operations, 201 KB, is now the three the page runs),
`protocol::linear` −56 583, `ordinary::herbrand` −53 840 and
`ordinary::resolution` −47 959 (Herbrand's theorem and first-order
resolution, which only `ordinary.instances` and `ordinary.resolve`
reached), serde's buffered `Content` −40 835, `wire::read` −28 616,
`ordinary::rocq` −27 584 (the certificates' operations; the bindings'
own calls keep the rest), `ordinary::interpolant` −27 496,
`workspace::form` −24 812, `protocol::rules` −17 769; the data segments
−16 576. The 23 KB the probe saved beyond the step are the checkers of
the lambda and modal operations, which the page's operations carry but
only a workspace node would call, and LLVM inlining two copies of
`export::write_drawable` differently (62 KB raw between the builds, no
code of the step): not worth a second list of "operations without
their checks".

**Step 4, a module per suite: it does not pay** (stopped there, as the
brief says). Built from the narrowed bindings with the exports of one
suite alone and a registry of that suite:

| module | gzip -9 | of today's |
|---|--:|--:|
| the linear suite's calls and sessions | 1 387 028 | 49 % |
| the ordinary suite's calls, sessions and the workspace | 1 907 935 | 68 % |
| both, side by side | 3 294 963 | 117 % |
| one module (after step 3, without the embedding's operations) | 2 812 832 | 100 % |

The suites share the readers, serde, the exports, the sessions and the
linear search (ordinary logic decides through its embedding), so a
visitor who opens two suites would download 17 % more than today, and
the workspace links tabs of several suites, which a module per suite
would have to load together. A visitor of one suite alone would save a
third to a half; that is the trade the author would weigh if the page
ever splits its suites into pages of their own.

## The net

- **The gate**, at the chain's code before the commits and again on
  the rebased chain: passed: Clippy
  on the workspace and on the core crate without `parallel`, every test
  (the behaviour lock among them), both `cargo hack` runs, the ratchet
  within its ceilings (`workspace-run` −0.34 %, `session-rules` −0.08 %,
  `lambda-check` +1.74 % within the tolerance; misses moved on
  `ordinary-ljt`, `search-chain-fo-32` and `session-rules`, which the
  ratchet reports and does not fail).
- `cargo hack check --feature-powerset --depth 2 --tests -p deduxit`:
  clean (the protocol's tests changed).
- The readme test (the manual's and the guide's new paragraphs) and the
  protocol's doctests (a second example on `Registry::new`): pass.
- Nix checks at the rebased chain, under the machine lock: `budget`
  (182 packages, the module 2 824 372 bytes under its new 2 860 000,
  the renderers' 1 657 038), `web-wasm-tests` (the bindings' tests under
  Node), `doc`, `doc-private`, `manual` and `treefmt`: all pass. The
  bindings' Clippy and native tests after the review's fix: clean, 76
  tests pass.
- `breaks 0.8.0`: nothing of this step but additions (the five
  modules, their types with `only`, the 59 operation constants, `Kind`'s
  `Clone`); its failures and changed items are earlier part-2 steps'
  (the `Limits` paths, `Suite`'s `RefUnwindSafe`, `read_own`
  deprecated, and those before), none naming `Kind`, `Operation`,
  `Registry` or the workspace's constructors.
- The client: no change of its own (the module's exports and JSON are
  unchanged). Its whole `nix flake check` at `main@origin` (`yvqmpvkl`)
  with `--override-input deduxit 'git+file:///…/deduxit-wt-step-fixup-45-1f3d3d?rev=…'`
  at the rebased chain's head, under the machine lock: "all checks passed" (Vitest,
  lint, the site's build, Playwright). Its head stays `yvqmpvkl`; its
  pin moves when the planning session updates it after the push.

## The reviewer's findings

`fresh-reviewer` on Opus at `high`, once, over `xuzqlqnn` and
`wqqrptlw` against the brief and five criteria (every arm moved with the
same body, reads, errors and limits; no path from the bindings to the
full registry; `only`'s refusal and kinds; the page's list complete;
`in_registry` and `pack` as before):
- **Held, fixed**: the registry lacked `ordinary.embed` and
  `linear.start`, which the page's embedding view and "Prove it in"
  connect, and `linear.prove`, which the embedding's check asks; the
  reviewer reproduced the `unknown_name` the page would have thrown.
  The three are in the registry, `an_embedding_and_its_proof_are_made_and_checked`
  runs the page's action and its check, and `web.md`, the changelog and
  this report say so; the size is measured again (2 824 600).
- **Held, fixed**: `about`'s doc said each suite came with the
  operations the page runs, which it does not write; the line is as it
  was.
- Checked and sound by the reviewer: every run arm, checker and reader
  of the five suites against the old `match` arms (the guarded ones
  included), the cfg gates, the catalogue's order, no path to
  `Registry::all()` from the bindings, `only`'s refusal and the kinds the
  page's reads need, `in_registry` and `pack` field by field.

## Departures and what the next steps must know

- A suite of this crate asked directly (`Suite::run` or `check`, past a
  registry) for an operation it does not offer now answers
  `unknown_name`; before, an unknown name fell into the `match`'s last
  arm, the suite's copy. Through a registry nothing changed: a registry
  looked the name up first. A line of the changelog.
- No client change: the module's exports and its JSON are unchanged
  (`about` lists the same suites with the same fields). A workspace
  link holding an operation outside the page's list is refused now; the
  page writes none, and no older page did (its recipes were always
  `ordinary.start`, `ordinary.translate` and `modal.decide`).
- A new call of the bindings that runs a protocol operation, or a new
  kind of workspace node on the page, adds the operation to
  `web/src/shared.rs`'s registry and a test that runs it (`web.md`).
- Seen in passing, not this step's: the bindings export
  `modal_model_drawing` and `ordinary_certificate`, which the client's
  worker does not call.
