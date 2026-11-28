# Step 87d3a: the candidates of the linear suite, and 87d2's leftovers (report)

Run on 2026-11-28 by one session on Opus 5.5 at `high`, in the
workspace `../deduxit-wt-step-84-dc9a99`, from the planning session's
briefs `start-87-common.md` and `start-87d3a.md`: the linear half of
`plan/87-refactor.md`'s 87d3 (theme D5's candidates under
`core/src/linear/`) and 87d2's leftovers, the nets' stop shims (F-3-10)
and the MELL drawing's. Based on 87d2's head (`vvopkkms`, rebased onto
`main` with 87e6), on cores 4 to 6.

## Checklist

- [x] F-3-10 and the MELL drawing's shims (`wyttnoqk`), measured by
  llvm-lines and the web module's bytes.
- [x] F-1a-06, kept (`xowrollz`).
- [x] F-1b-15, kept (`opyumvwz`).
- [x] F-2b-16, kept (`lwswysrk`).
- [x] F-2b-10, tried and recorded (`txoouqsw`, `core-focus.md`).
- [x] F-2c-08, first half kept (`kzoymtxp`), second half tried and
  recorded (`kzxuunym`, `core-horn.md`).
- [x] F-2b-09, kept (`pzsxvuuk`).
- [x] F-2c-09, kept (`tvrosxls`).
- [x] F-2c-10, two parts kept, one tried and recorded (`yxwvzkmk`).
- [x] F-4f-10, kept, with a journey of its own (`svmnqstn`, `xpkpqnyv`).
- [x] F-1c-10, kept (`twlwkvll`), under the panel.
- F-1c-13 and F-2a-08 are search changes: left, as the brief says.
- [x] The ceilings lowered (`rkttnsyk`), the target sets (`rvnlvvyw`),
  the gate, `breaks 0.8.0`, the web module, the reviewer.

## Measured

Every count is the ratchet's (instructions and heap blocks under
callgrind, `deduxit-bench ratchet`), each candidate against the build
before it, the base being `vvopkkms`.

| candidate | what changed | journey: instructions | heap blocks | outcome |
|---|---|--:|--:|---|
| F-3-10 and the MELL drawing | the nets' entries (`from_proof`, `is_correct`, `is_essential`, `sequentialize`, both structures; cut elimination's `step` and `eliminate`) and `svg::net`/`mell_net` take the stop as `&mut dyn` behind one-line shims | below | | kept |
| F-1a-06 | a forest's children pushed from `Term::operands`, not collected | `search-spec-chain` −1.68 %, `search-additive-14` −0.55 % (`search-wide-m2-256` +0.05 %) | `search-additive-14` 65 602 → 32 836, `search-spec-chain` −4 000, `batch-families` −994, `search-wide-m2-256` −767 | kept |
| F-1b-15 | an inference's premises held in place (`Premises`, at most two), not a `Vec` | `ordinary-pigeons` −4.40 %, `session-ordinary` −3.61 %, `render-latex` −0.55 %, `derivation-chain-64` −0.26 % | `ordinary-pigeons` −4 135, `session-ordinary` −4 095, `render-latex` −164, `derivation-chain-64` −130 | kept |
| F-2b-16 | the focus candidates sorted unstably (the keys are distinct) | `search-partition-no-5` −0.09 % | none | kept |
| F-2b-10 | six `#[inline(always)]` of the counts tried as `#[inline]` | none moved by more than 36 instructions | none | recorded in `core-focus.md` |
| F-2c-08, first half | a Horn clause's arcs looked up by `entry`, not cloned | `search-spec-chain` −2.89 % | `search-spec-chain` −4 000 | kept |
| F-2c-08, second half | the simplex's distinct effects looked up by hash chains, not a set of copies | layout only (±0.5 %) | none: no journey builds a tableau | recorded in `core-horn.md` |
| F-2b-09 | the answer-matching walks' buffers kept in the zone (`Walks`), charged with the retained buffers | `search-chain-fo-32` −0.07 % | `search-chain-fo-32` −1 050 of 18 871 | kept |
| F-2c-09 | the inverse trie's two walk stacks kept between queries | `search-inverse` −1.22 % | `search-inverse` −559 | kept |
| F-2c-10 | `fill` borrows the hole list; `coherent` tests a zone without an unrestricted part in place | `search-inverse` −1.52 % | `search-inverse` −290 | kept; `fits`' sum without a vector (−16 blocks, +1 573 instructions) and `coherent`'s merge of both zones (−289 blocks, +5 944 instructions) recorded in `core-inverse.md` |
| F-4f-10 | a first-order session's `show` extends what it made last while the table only grew under the same bindings | `session-linear-first-order` (new, 400 steps) 34 173 240 → 2 189 803 (−93.6 %) | 90 926 → 4 518 | kept |
| F-1c-10 | the saturated check's `derive` reuses its zones (`Zones`, `Free` within 2¹⁶ members) | `check-saturated` 22 403 715 → 18 117 227 (−19.1 %) | 38 722 → 10 156 (−74 %) | kept, under the panel |

**F-3-10 by llvm-lines** (`cargo llvm-lines --package deduxit --lib
--release`, the base in a workspace of its own): 3 227 517 lines in 67 289
copies before, 3 225 406 in 67 273 after (−2 111); the functions of
`linear::nets::` 98 508 lines in 2 102 copies before, 96 437 in 2 085
after. The protocol and the bindings already passed `&mut dyn` stops
(87d2's F-8-03), so few callers' closures were left to copy.

**The web module** (`nix build .#deduxit-web`, after `wasm-opt`, at
`gzip -9`, under the machine lock): 2 889 821 bytes at the base
(`vvopkkms` rebased onto `main`), 2 880 987 after the nets' shims
(−8 834, −0.31 %; raw 8 353 361 → 8 334 068).

**F-4f-10 by time** (a scratch test, release, `n` `∀` steps in one
session): 1.1, 3.6, 13.2 and 51.7 ms at 250, 500, 1 000 and 2 000 steps
before; 0.14, 0.25, 0.47 and 0.97 ms after. The journey
`session-linear-first-order` (200 `∀`, then 200 `∃` with open
witnesses) was added for it in a commit of its own before the change
(departs from the plan: the plan's journeys were 87a's, and none ran a
first-order session's steps, which the verdict asked for).

**At the head**, against the base, every journey: `check-saturated`
−19.1 % (blocks −74 %), `search-spec-chain` −4.5 % (blocks −20 %),
`ordinary-pigeons` −4.3 %, `session-ordinary` −3.6 %, `search-inverse`
−2.7 %, `search-additive-14` −0.5 % (blocks halved), and fewer blocks
on every search journey; nothing rose by more than 0.1 % (`rules-check`
+0.10 %, `cut-elimination` +0.07 %, `search-wide-m2-256` +0.05 %:
layout). The web module at the head: 2 888 299 bytes at `gzip -9`
(8 349 089 raw), 1 522 under the base; the candidates' types (`Premises`,
`Walks`, `Showing`, `Free`) take back 7 312 of the shims' 8 834.

## The panel (F-1c-10)

`panel-argument` (Opus, high), `panel-counterexamples` (Opus, high) and
`panel-integers` (Sonnet, high) on `twlwkvll`:

- **The argument** stated the invariant first (each step's value equal
  to the old code's field by field, the stack empty at a call's start)
  and checked every site: holds. It found that a derived `clone_from`
  clones afresh, so a hole still allocated: the hole now copies field
  by field, which took `check-saturated` from 19.05 to 17.72 million.
- **The integers** found a real fault: a kept buffer keeps its largest
  capacity, and which buffer a step takes moves round, so the free list
  grew to the square of a rule's steps, uncharged (a focus on 100 `⅋`
  over zones of 20 000 members kept 1.29 GB where the base peaked at
  95 MB). Answered by `Free::MOST` (2¹⁶ members kept in all, beyond which
  a zone is dropped as before); its rerun kept 160 KB and peaked at
  102 MB, the units' sum and hash equal to the parent's on every input.
  The bound costs 0.4 million instructions (18.12 million at the head).
- **The counterexamples**: 666 783 checks of generated sets and their
  mutants in every mode, at every work unit a poll (traces byte for
  byte equal to the base's for each amendment, and for a variant with
  `MOST` at 8 that drops nearly every zone), 55 376 sets read back
  through the public API at ten work bounds and three stops, and 164
  saturated sets of the LLTP library with mutants: equal everywhere. No
  set accepted for a sequent the committed reference or a reference of
  its own (Python, no shared code) proves.

## The reviewer

`fresh-reviewer` on Opus at `high`, over `vylsrwmw..vtsnlmss`:

1. **The invertible steps' memory bound stops elsewhere.** Every
   inference a run adds is charged `size_of::<Inference>()`, 80 bytes
   now where it was 88, so under a tight `memory_bytes` a run takes a
   few more steps before its refusal, and the refusal's `needed_bytes`
   moves; the web page bounds its runs by the same account. Kept, and
   said in the changelog (departs from the plan: "no output changes"):
   charging a size the type no longer has would make the bound lie
   about memory.
2. Noted, not a finding: the inverse trie's kept stacks are outside
   `Trie::bytes`, as the Horn trie's is; now said in `core-inverse.md`.

Everything else it checked holds: the shims ask the stop where they
did, the premises reach `Premises::from_iter` only within two (the
reader refuses more first), the sort, the Horn reader, the walks, the
inverse method's `fill` and `coherent`, the extended `show` (only
`back_to` truncates the table and `rebase` replaces it, both clearing
`showing`; an undone binding shortens the trail), and both target sets
read alike from their files.

## The net

- **Target sets** (cores 2 and 3, the planning session's leave): focused,
  145 rows decided alike, 0 differ in any counter, no verdict differs;
  net, 64 rows, 0 differ (`rvnlvvyw`).
- **The panel** on F-1c-10, above: one fault found and answered, no
  refutation of the amended change.
- **The gate** at the head: passed (clippy, the tests, both `cargo hack`
  runs, the ratchet within every ceiling; `render-typst` +0.84 %, the
  most above). `cargo hack check --feature-powerset --depth 2 --tests`:
  clean, after the test helper `shown_whole` took the tests' cfg.
- **The bindings' tests under Node** (`web-wasm-tests`) and the `budget`
  check at the head: pass.
- **`breaks 0.8.0`** at the head and at the base (`vylsrwmw`, in a
  workspace of its own): the same failures and lines, so this step adds
  nothing to the break. (The list is longer than at 87d2: `main`'s steps
  since then removed `Bias` and changed `close`.)
- **The ceilings**: the falls of one percent or more written
  (`rkttnsyk`), the smaller ones left, since a shell and a sandbox build
  count up to a percent apart; `session-linear-first-order` added; the
  misses recorded again.

## What the next steps must know

- F-1c-13 and F-2a-08 are untouched: search changes, which wait for the
  planning session's word.
- `Inference` is 80 bytes; the invertible steps' memory bound counts it,
  so a run under a tight bound stops a few steps later than at 0.8.0
  (the changelog says so).
- The saturated check keeps its zones (`Zones`, `Free::MOST`); a new
  step kind of `derive` takes its zones from `Free::fresh` and gives its
  operands back with `Free::keep`, or the values stay right and only the
  allocations come back.
- A first-order session's `showing` must be cleared by any new path
  that rewrites the table or the bindings in place (`back_to` and
  `rebase` do).
- `session-linear-first-order` is a new journey with its ceiling; the
  ordinary suite's half of the candidates (87d3b, if it comes) has its
  own journeys from 87a.
- Running `nix fmt` by hand while the formatter hook snapshots the same
  working copy made a change divergent once (repaired: the copy with the
  edits kept, the empty one abandoned).
