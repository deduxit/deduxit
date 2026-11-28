# Step 87d3b: the candidates, the other suites' half (report)

Run on 2026-11-28 by one session on Opus 5.5 at `high`, in the workspace
`../deduxit-wt-step-82-141614`, from `plan/87-refactor.md` (87d3, wave D:
the candidates of theme D5 outside `core/src/linear/`, and the D2 hot
spots 87d1 left) and the planning session's briefs `start-87-common.md`
and `start-87d3b.md`, on cores 10 to 12. The base was `romrqmno`
(fixup-36 on 87e5 on 87d2), rebased by the planning session onto
`vylsrwmw` (87d2's sandbox Clippy fix) while the second candidate was
measured, and after the review onto `main` with 87d3a, fixup-42, 87d3c
and fixup-44: `CHANGELOG.md` kept every entry, and `bench/ceilings.csv`
takes per row the lower of the two lowered ceilings, fixup-39's raise of
`workspace-run` and the new journeys' rows (`race-set-up`,
`refute-classical`, `session-linear-first-order`) kept. Each candidate was measured, changed and tested by a sub-agent
(Opus, high; four in turn, one candidate at a time, on a shared brief of
this session's), and checked and committed here, one candidate per
commit. Behaviour is kept but where said.

## What landed

Each row: the journey of the ratchet where one runs the code, else a run
of the command under callgrind and DHAT, base binary against the new
one; outputs, statistics and counters equal in every row.

| change | finding | what | measured, before → after |
|---|---|---|---|
| `rwmqukvr` | F-4c-14 | the propositional refutation check borrows its parent clauses | `ordinary-resolution` blocks 11 941 → 11 809, instructions −0.17 % |
| `ktxxmonq` | F-4b-13 | LJT's ordering of `→→L` alternatives reuses its sets and vectors (`Scratch`) | `ordinary-ljt` 26 130 987 → 24 526 992 instructions, 43 461 → 33 112 blocks; Korn and Kreitz at 30 and 60, Franzén at 20: the JSON identical |
| `nsymmzyn` | F-4b-12 | `interpolate` borrows the derivation from the outcome it keeps | `interpolate` of a 60-conjunct sequent: 205.8 M → 201.8 M instructions, 271 280 → 260 059 blocks; the peak unchanged (it falls in the search) |
| `rxmxxysp` | F-4b-09 | the tableau's text writer carries each node's parent on its walk, moves the prefix to the first child, formats the justification when written | `prove --method tableau` of 12 disjunctions (4 096 branches): 155.3 M → 145.4 M instructions, the writer 62.3 M → 52.4 M; a comb of 300 splits: the writer 29.5 M → 25.6 M |
| `noysxpwn` | F-4d-06 | the model searches' and grounding's tables probed through a reused one-vector key; the rows borrowed; the walk memos keep their tuple keys, built once (a one-vector key there cost `ordinary-kripke` 2.07 %: most have no values) | `ordinary-models` 629 047 → 616 484 instructions, 1 416 → 1 299 blocks; `ordinary-kripke` 389 239 → 387 308, 863 → 840; finite models to size 7 −1.3 %, blocks −6.3 % |
| `zuryqtpm` | F-4d-05, in part | the finite and Kripke searches read their structures by atom index, not by parsing `m_N`/`k_N`; names written into a kept string | `ordinary-models` → 609 732, `ordinary-kripke` → 380 396; the size-7 run +0.014 % instructions, blocks down |
| `nvlksxom` | F-4d-11 | a valid modal outcome's certificate checks its derivation and builds the calculus once (`check_but_the_derivation`, then `labelled`); the public `check` unchanged | `prove --system S4 --format rocq` of a 248 KB certificate: 367.3 M → 260.2 M instructions, 1 033 565 → 726 606 blocks; the certificate identical |
| `trnltvkk` | F-4d-12 | the modal saturation tests premises without building member vectors (`Premise`, inline); `sees` read by index where formulas are added; the edge loops keep their clones (an edge premise grows `sees`) | `modal-tableau` 9 560 097 → 8 955 790 instructions, 27 359 → 21 507 blocks; Halpern and Moses at 6 in K and S4: statistics identical |
| `lmmtozwu` | F-4e-16 | a rule-file session's reader finds an owner's scopes through a table, not by scanning every scope | reading a session of 10 000 discharging steps of `NJ`: 2 760.3 M → 262.1 M instructions; seven forged documents refused alike |
| `klysmktl` | F-4e-09, the smallest part | `plan`, `fresh` and `give` read the session's calculus in place | `session-rules` 55 860 397 → 18 622 263 instructions, 141 296 → 49 292 blocks; `rules 0` of a ten-member LK goal 188.5 M → 81.0 M |
| `tyrrrqkw` | F-5b-14 | a workspace run computes the states once per accepted node, and keys compare in place | a run of 1 000 derived nodes: 1 260.6 M → 273.6 M instructions; `workspace-run` +0.22 %, within the tolerance |
| `pyvxnvnx` | F-5b-15 | a workspace's value texts held once, interned by their hash; the byte count kept, not summed per insert | an edit of four values of 58 KB: peak 13.51 → 12.33 MB; the run after it 7.53 → 6.35 MB; the bound reads the same number |
| `msovotos` | F-4a-05 | the ordinary checker and read-back without vectors per inference (sides as slices around the principal, premises compared through `Parts` in scratch, the split case as below) | `ordinary-pigeons` 31 745 876 → 30 774 754 instructions, 58 629 → 30 727 blocks |
| `ksuzkvvx` | F-4b-14 | the DRUP checker keeps a clause's literals once; a deletion is matched by the hash of the sorted literals and then the literals | `ordinary-sat-classical` 21 346 844 → 21 008 411 instructions, 5 856 → 4 999 blocks; the check's charge on `pigeons(7)` 566 278 → 529 146 bytes |
| `kvwuunmm` | F-4c-06 | the connection searches borrow their clauses, walk the path's copies lazily, and compare prefixes in kept buffers (`has_key`), every character still counted | `ordinary-connection-classical` 9 187 453 → 9 148 642 instructions, 12 812 → 9 376 blocks; `-intuitionistic` 7 232 160 → 6 601 397, 16 315 → 8 085 |
| `rklqvwqp` | F-5b-13 | the rule-file checker with kept vectors, no partition of members, messages made only on a fault | `rules-check` 23 612 554 → 15 602 054 instructions, 57 940 → 3 191 blocks |
| `xozkrxos` | F-5a-01 | a System F reduct keeps only the types and type variables it names (`compact`, one-to-one, in arena order); **changes output** by the planning session's decision: the JSON's type ids and `type_variables`, and a renamed `ΛX` may take a lower index; changelog (Changed) | the family nested 80 deep: 677.6 M → 169.9 M instructions, 6 485 types → 1; `lambda-reduce` (simple calculus) +0.10 % |

**Not kept**: F-4c-07 (`mqvsooto` records it in `core-ordinary.md`):
testing the predicates in `made` before the parents' copies saved 0.5 %
on `resolve` of 450 predicates and cost the journey 0.13 %, and it moved
a renaming refusal's order and the check's arena charge; the larger
saving, not queuing such a step, is a search change (the stop's cadence,
the answer at an exact step bound), for the planning session to decide.

**Left (departs from the plan)**: F-4a-06 (`Formulas::atom` keeps every
name twice), by the planning session's decision: `ordinary/mod.rs` is
87e2's, and the index table needs hashbrown through the new-tool path; a
fixup after 87e2. F-4d-05's rest: grounding still reads the solver's
true atoms by name (`sat::decide`'s result would change), and the
encoders' atoms are still named (`Formulas` is 87e2's).

## The net

- The connection pin (`bench/connection-targets.sh`, cores 10 to 12,
  after `kvwuunmm`): equal to `connection-87a.csv` on all 1 312 rows,
  verdicts and every counter (`connection-87d3b-c06.csv`).
- The panel (argument and counterexamples on Opus, integers on Sonnet,
  all at `high`, one core each) on `msovotos`, `ksuzkvvx`, `rklqvwqp`,
  `rwmqukvr`, grounding's part of `noysxpwn`, `nvlksxom` and
  `xozkrxos` (and `pyvxnvnx`'s byte count for the integers member):
  - **Sound**: the ordinary checker (the split case equal to remove and
    compare by multiset arithmetic; 2 000 000 random inferences old
    against new identical, 998 047 accepted, 120 536 past `SHORT`; an own
    multiset reference agreed on 240 906 binary cases; 9 095 derivations
    with mutants through `Derivation::check` and the rule files);
    the DRUP checker (a shadow of the old exact-key `pop` chose the same
    id in every test, natively and on wasm32; proofs of pigeonhole 2 to 8,
    600 random CNFs, 20 120 proof mutants and 200 000 hand-made streams
    identical); the rule-file checker (walk order, vectors on a fault;
    123 529 rule-file and 151 399 natural deduction documents accepted
    alike); grounding (12 000 sequents, identical outcomes); the modal
    check's order (163 375 broken outcomes judged alike); the workspace's
    `held` (asserted equal to the old sum in every workspace test).
  - **The DRUP charge** is 4 bytes a literal less, as the commit says, so
    a check refused at a memory bound may now pass (up to 1.85 times as
    many wide clauses); the integers member measured the new charge
    against a counting allocator: closer to what is held than before.
  - **Findings on `xozkrxos`, all answered** (departs from the plan: the
    decision named the JSON ids and a renamed `ΛX`'s index only):
    1. A dropped `∀` no longer lends its bound name to an equal type a
       later step makes, so the step's term prints `∀W. a → a` where it
       printed `∀Y. a → a` (the argument member's witness `y:a |-
       (\f:forall Y. a -> a. (/\X. \v:forall W. X -> X. y) [a] (/\U.
       \u:a. u)) (/\Z. \w:a. w)`): α-equivalent, now in the changelog and
       `core-lambda.md`.
    2. `compact` ticked the work count with the whole arena and context
       per step, so a work bound refused up to 5.5 times sooner with 400
       context variables (integers and counterexamples members; witness
       `term reduce --calculus system-f --work-limit 66 'y:a, z:b |-
       (/\X. /\Y. \x:X. \z:Y. x) [a] [b] (y) z'`, finished before,
       refused after): `compact` now counts no work, as the copy of the
       whole arena it replaced did not; the witness finishes at 66 and is
       refused at 65, as before.
    3. The memory bound refuses later (the reduct holds fewer types), and
       the work count is a little lower (renaming reads fewer names: 7 899
       units where 7 923 at 20 nested steps): stated in the changelog.
- `gate` passed at the head (clippy, the tests, both `cargo hack`
  runs, the ratchet against the lowered ceilings).
- After the rebase onto `main`, `gate` passed again against the merged
  ceilings: below them by up to 3.11 % (`ordinary-pigeons`, with
  fixup-42's names), `race-set-up` −2.82 %, `session-ordinary` −2.14 %;
  `refute-classical` +1.73 % (a linear journey no commit here touches)
  within the tolerance. The ceilings were not lowered further.
- The ceilings (`plltktwy`, a commit of its own): 24 rows lowered by
  `ratchet --lower`, among them `ordinary-pigeons` 31 854 612 → 30 774 754
  instructions and 58 629 → 30 727 blocks, `ordinary-ljt` 26 052 945 →
  23 149 177 and 43 461 → 12 117, `session-rules` 55 851 926 →
  18 588 188 and 141 296 → 49 003, `rules-check` 23 547 404 → 15 602 054
  and 57 940 → 3 191, `modal-tableau` 9 640 611 → 8 955 790,
  `ordinary-sat-intuitionistic` blocks 124 076 → 54 545 (its read-back
  through the ordinary checker), `session-ordinary` blocks 75 963 →
  48 005. Six rows (`search-wide-m2-256`, `read-json`, `read-spec`,
  `check-qbf-20-2`, `check-wide-m1-2048`, `derivation-chain-64`) fell by
  87d2's code below, which had not lowered them; `cut-elimination` and
  `session-linear` by a few hundred instructions (the ordinary checker's
  share). No row rose past its ceiling; `workspace-run` +0.22 % and
  `lambda-reduce` +0.10 % within the tolerance.
- `wire-schema` and `web-wasm-tests` (F-5a-01's net, under the machine
  lock): both pass. The manual has no System F JSON example and its
  reduce examples print as before (the readme test in the gate). The web
  client reads no reduct's types.
- `breaks 0.8.0`: the same as at 87e5 (cargo-semver-checks lists only
  what earlier steps changed; the API diff has the same lines). Nothing
  of this step is public.

## The reviewer

fresh-reviewer (Opus, high), after the panel: one finding, on
`xozkrxos`, the work count still a little lower after the tick was
removed (7 899 where 7 923), which the changelog did not say; it does
now. Everything else sound: LJT's order of alternatives, the
interpolant, the tableau's text byte for byte (each node has one parent
before it, so the carried rule is the scanned one), the model searches'
keys and structures, the modal loops (only formula members are added
where `sees` is read by index), the session reader's chain, the
calculus read in place, the workspace's states and byte count (the
collision path exact), the connection searches' character count; the
rules notes true to the code; no file of `ordinary/interactive.rs`,
`ordinary/mod.rs`, `ordinary/rocq*` or `linear/` touched.

## What the next steps must know

- The ordinary checker's split case is "each premise holds its added
  formulas, and the premises together are the context and both added
  parts" (`msovotos`), equivalent as multisets to removing and comparing.
- The DRUP index is a hash to clause ids; a deletion still removes the
  latest clause with equal literals.
- The web client (`../deduxit.github.io`) reads no reduct's types (no
  `type_variables`, no call of the lambda reduction), so F-5a-01 asks
  nothing of it.
- `cargo fmt --check` lists import-order differences in files of other
  steps (`linear/occurrences/instances.rs`, `linear/proofs/size.rs`,
  `linear/search/reference.rs`, `ordinary/normal/encode.rs`,
  `ordinary/normal/mod.rs`), none of this step's; treefmt's view may
  differ.
- Candidates seen and not taken (each a later candidate): `Checker::instance`
  in the rule checker allocates per call; `scopes` per hypothesis; the
  modal `premise()` clones its premise list; `Outcome::check` clones the
  modal derivation for its terms; the workspace's public `state` is still
  linear per call and the command calls `nodes()` per node run;
  grounding's `app_index` keys by `(u32, Vec<Term>)`.
- With fixup-42 below, `ArenaSize::ATOM`'s doc says what the charge
  does (`ltnlmptw`): it counts each atom's name twice where the arena
  holds it once, a safe overcount. The charge is left as it was (a
  change moves where a read-back's memory refusal falls; unmeasured).
