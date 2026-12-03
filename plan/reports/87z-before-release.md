# 87z: before the release

## Outcome

Step 87 measured against the audit's baselines, at main with 87y
(`tvkwmuwt`), on 2026-12-03, Rust 1.100.1. No check failed and no code
changed. The ratchet is within its ceilings, the closest lambda-check
at +1.74 %. The changelog's "What breaks" now goes in the order an
upgrade meets it (the command, the library and its table, the features,
the JSON forms and the web module, the dataset), and the gaps that
`breaks 0.8.0` and the review showed are closed. The consumer test's crate builds
against the head at its first compile; of the four attempts that
failed at 0.8.0 three now compile (the fourth, an `Outcome` made by
hand, is the front door's to make), and nine of its thirteen
obstacles are gone.

| change | what |
|---|---|
| `lyxmrnwo` Changelog: what breaks in the order an upgrade meets it | `CHANGELOG.md` |
| this report | |

## Every baseline, before and after

"Before" is `plan/notes/audit/baselines.md` at `vqwqlqkl` (main after
step 85, version 0.8.0 with steps 82 to 85), or 87a's at `kmxoxyxv`
where 87a took it again (named so). "After" is this head. Every
measurement ran by `plan/audit/stage0.sh PART` (or the command
baselines.md names) on cores 13-15 in a scope capped at 8 GiB, three
jobs, as the baselines were; the breaks and the consumer crate on cores
4-12.

| baseline | before | after | change |
|---|--:|--:|--:|
| **Compile and test times** (cores 13-15, three jobs, wall s / CPU s) | | | |
| the workspace, dev profile | 87 / 203 | 88 / 204 | +1 % |
| again after the core crate's root changed | 11 / – | 12 / 17 | |
| the tests built | 120 / 323 | 119 / 319 | −1 % |
| the tests run | 202 / 385 | 181 / 360 | −10 % |
| the command, release profile | 302 / 471 | 339 / 514 | +12 % (rerun, below) |
| the core crate alone, dev profile, default features | 40 / 63 | 47 / 73 | +18 % (rerun, below) |
| the core crate alone, dev profile, no default features | 16 / 24 | 14 / 22 | −13 % |
| **The ratchet** (instructions; 45 journeys, 42 at 87a) | | | |
| journeys within the 2 % tolerance | 42 of 42 (87a) | 45 of 45 | |
| the closest to its ceiling | `render-latex` +2.10 % in the sandbox (87a raised it) | `lambda-check` +1.74 % | |
| journeys whose count fell since 87a | | 35 of 42 | |
| journeys whose count rose since 87a | | 7 of 42, the largest +1.84 % | |
| **The web module and the lock** | | | |
| packages in `Cargo.lock` | 175 | 184 | +9 |
| `deduxit_web_bg.wasm` at `gzip -9`, bytes | 2 987 284 | 2 824 657 (the `budget` check on the head) | −5.4 % |
| the renderers' module at `gzip -9`, bytes | 1 647 274 (phase A) | 1 657 931 (the same check) | +0.6 % |
| **The public API** (`surface.py` over rustdoc's JSON, every feature) | | | |
| distinct items at module level | 531 | 624 | +93 |
| of them reachable under several paths | 93 | 0 | −93 |
| items nothing outside `core/src` names (`pub(crate)` candidates) | 82 | 102 | +20 |
| structs without an example | 210 of 242 | 213 of 262 | |
| enums without an example | 131 of 133 | 137 of 139 | |
| functions without an example | 84 of 104 | 80 of 110 | |
| traits without an example | 4 of 4 | 4 of 6 | |
| inherent methods without an example | 963 of 985 | 1 176 of 1 210 | |
| **The public API's listing** (`cargo public-api -sss`, one count for both; 0.8.0 as released) | | | |
| lines of the listing | 6 267 | 5 345 | −14.7 % |
| after removing repeated lines | 4 966 | 5 039 | +1.5 % |
| lines with `#[non_exhaustive]` | 545 | 474 | |
| public field or variant | 2 332 | 1 883 | |
| `pub fn` / `pub const fn` | 1 690 / 459 | 1 518 / 381 | |
| `impl` lines | 880 | 744 | |
| `pub struct` / `pub enum` | 307 / 169 | 262 / 139 | |
| `pub const` / `pub type` | 321 / 50 | 319 / 43 | |
| `pub mod` / `pub trait` | 54 / 4 | 49 / 6 | |
| **Clippy, the lints the workspace allows** | | | |
| sites | 3 184 | 3 323 | +139 |
| lints that fire | 53 | 50 | −3 |
| sites of the ten lints set aside on purpose | 1 158 | 1 268 | +110 |
| sites of the others | 2 026 | 2 055 | +29 |
| of those, `cast_possible_truncation` | 965 | 935 | −30 |
| functions over Clippy's limit of 100 lines | 216 | 214 | −2 |
| the longest function | 392 (`linear/proofs/first_order.rs:137`) | 390 (the same) | |
| **Duplicate code** (CPD 7.28, 100 tokens or more) | | | |
| duplicates | 173 | 124 | −28 % |
| between different files | 125 | 86 | −31 % |
| the largest | 751 tokens (the two connection provers) | 297 tokens (`cli/src/interact/mod.rs`, `ordinary.rs`) | |
| **The command's help** | | | |
| commands and subcommands | 34 | 48 | +14 (the suites under the verbs) |
| flags | 80 | 73 | −7 |
| flags that differ between commands in short form, value or heading | 16 | 11 | −5 |
| **Lines** (`wc`, by module) | | | |
| `core/src` | 214 915 | 236 792 | +10.2 % |
| of which test files | 17 009 | 19 904 | |
| `core/src/linear` | 90 122 | 94 057 | +4.4 % |
| `core/src/ordinary` | 56 540 | 60 736 | +7.4 % |
| `core/src/lambda` | 13 705 | 14 358 | +4.8 % |
| `core/src/modal` | 6 427 | 6 080 | −5.4 % |
| `core/src/rules` | 9 824 | 8 412 | −14.4 % |
| `cli` (sources and tests) | 28 142 | 31 566 | +12.2 % |
| `web` | 10 362 | 8 130 | −21.5 % |
| the largest Rust file | 5 900 (`ordinary/interactive.rs`) | 5 208 (`cli/tests/cli.rs`, a test file); the largest source file 3 965 (`cli/src/argument_parsing.rs`), in `core/src` 3 390 (`ordinary/derivation.rs`) | |
| Rust files over 5 000 lines | 2 | 1 (`cli/tests/cli.rs`, a test file) | |

How to read four of the rows:
- **The times** were taken from 09:55 to 10:08 beside another
  project's `nix flake check` (not this one's, unpinned, so on any
  core; it ran at the start and had ended by 10:08). Two rows moved by
  more than the noise of a run on a shared machine, the release build
  (+12 % wall, +9 % CPU) and the core crate alone with its defaults
  (+18 % wall): they need a rerun on a quiet machine (`plan/audit/
  stage0.sh timings`, cores 13-15) before they are read as the code's.
  The core crate's sources grew by 10 % in step 87 (the lines below),
  so some growth is expected; how much is the rerun's to say. The tests
  run 10 % faster, consistent with the journeys' counts falling. An
  earlier run, cut at 09:48 by the pause, had the dev build at 84 s on
  a quiet machine.
- **The listing.** baselines.md's listing counts (6 529 lines, 1 091
  `pub fn`, 504 `impl` lines at `vqwqlqkl`) were counted by a method
  the audit did not record, and no count of the listing reproduces
  them (its `pub mod` 54 and `pub trait` 4 match, its `pub fn` and
  `impl` lines are a third and a half lower than any line count of
  the same file). So both columns here are one script's count of
  `cargo public-api -sss diff` against an empty crate, 0.8.0 from its
  crates.io package and the head from `stage0.sh api`, which is what
  the release compares. The listing lists an item once per path: it
  fell by 922 lines while the distinct items rose by 93, since the 93
  items under several paths have one now.
- **The `pub(crate)` candidates** (102) are counted by identifier, as
  in the audit; the rise is the builders, accessors and constructors of part 2, which
  the manual and the guide do not name one by one.
- **Clippy's sites rose by 139**, 110 of them set aside on purpose:
  `must_use_candidate` alone went from 556 to 668, the accessors of the
  outcomes and the builders. Of the others, `unused_qualifications`
  rose from 219 to 281 (paths written in full after the moves to one
  path per item), and `cast_possible_truncation` fell by 30.

## The ratchet

`cargo run --release --locked -p deduxit-bench -- ratchet --jobs 3`, on
cores 13-15: 45 journeys, every one within `ratchet::TOLERANCE` (2 %).
Against 87a's counts (`inventories/ratchet.out`, 42 journeys), 35 fell
and these 7 rose:

| journey | at 87a | now | change | what moved it |
|---|--:|--:|--:|---|
| workspace-run | 2 987 670 | 3 042 701 | +1.84 % | fixup-39's check of `decides` against its input (`rvlzsuom`, +5.0 %), less fixup-42's single names (−1.47 %) and others |
| lambda-check | 7 588 815 | 7 720 864 | +1.74 % | 87g1's `Meter::tick` (+0.69 %), then 87h2's `Node::operands` iterator in place of the closure |
| lambda-reduce | 30 802 732 | 31 154 048 | +1.14 % | 87h2's `Node::operands`, as above |
| search-qbf-20-2 | 486 192 907 | 487 895 596 | +0.35 % | under 0.4 % over step 87; at +1.35 % of its ceiling, which no step lowered |
| search-chain-64-intuitionistic | 122 104 040 | 122 284 878 | +0.15 % | |
| search-chain-128 | 961 523 352 | 962 836 980 | +0.14 % | |
| read-json | 12 279 683 | 12 286 512 | +0.06 % | |

The largest falls: `session-rules` −66.8 %, `rules-check` −34.3 %,
`render-svg` −19.7 %, `check-saturated` −18.8 %, `check-wide-m1-2048`
−13.7 %, `ordinary-ljt` −11.3 %, `check-qbf-20-2` −9.7 %,
`ordinary-pigeons` −9.1 %, `render-latex` −9.0 %, `read-tptp` −8.6 %.
No count past its ceiling, so no ceiling moves here.

The ratchet's own note names `ordinary-ljt` and `session-rules`, whose
misses moved by more than 5 % and 10 000 against `bench/misses.csv`
(`session-rules`' L1 misses −65 %, after its count fell by two thirds),
a question for pinned time and no failure; `refute-classical` and
`race-set-up` have no misses recorded yet. The heap blocks are at their
ceilings or below on every journey but two, within the tolerance:
`workspace-run` 3 276 against 3 274 (+0.06 %) and `refute-classical`
261 against 260 (+0.38 %).

## `breaks 0.8.0`

Run in full on the head (`breaks 0.8.0`, cores 4-12):
- **cargo-semver-checks**: 229 checks, 207 pass, 22 fail (21 major, 1
  minor: `Workspace::read_own` deprecated), as 87y found.
- **cargo-public-api's diff**: 15 846 lines removed, 297 changed, 10 311
  added, with the blanket impls' lines it prints for every moved path.

Both checked against the changelog's "What breaks" and its table of
moved and renamed items, both ways, by scripts over the outputs (the
removed items matched to the head's whole listing, the changed
signatures compared with their paths taken out, each row's old path
looked up in 0.8.0's listing and its new path in the head's):
- **Every break the tools find has its bullet or row but two**, now
  added:
  - `ordinary::Options::with_logic`, `with_translation` and
    `with_method` are no longer `const fn` (cargo-semver-checks'
    `inherent_method_const_removed`): a sentence in the bullet of
    `ordinary::Options`.
  - the fields of `ordinary::Outcome` and `modal::Outcome` had the
    bullet "read through accessors" but no row, where the linear
    outcome's had one: two rows.
- **Every row names a real change but four**, found by the script
  (the first) and the review (the others):
  - the row of the linear suite's modules named
    `linear::sequents::node::X` and listed `Formulas`, `Node` and
    `NodeId` among 0.8.0's items: 0.8.0 had no `sequents::node` (its
    module was `sequents::term`, which its own row covers), no linear
    `Formulas`, and its `Node` was the proof's node. The row now lists
    `Sequent` and `Formula`, which moved.
  - `linear::Formulas::{terms, term}`: no linear `Formulas` in 0.8.0;
    the row is gone (`Sequent::{terms, term}` has its own).
  - `limits::Reason`: 0.8.0's `Reason` was `linear::Reason` and
    `linear::search::Reason`, which `Reason`'s row names; the row of
    `limits` now lists the other four.
  - `linear::Node::subterms()`: 0.8.0's `linear::Node` was the proof's
    node; the row names `linear::Term::subterms()`.
- **Two rows gave code that does not compile**:
  `outcome.verdict.counterexample()` for the ordinary and the modal
  outcome, whose `verdict` is private; now `outcome.verdict().…`.
- What the tools report that is not a break of its own:
  - The proof's `Node` became `ProofNode` and the formula's `Term`
    became `Node`, so cargo-semver-checks reads the new `Node`'s
    variants against the old one's (`enum_tuple_variant_changed_kind`
    on `Node::One`, `enum_variant_added` on `Node::Atom`, the missing
    `Node::Ax`, `Node::NAMES`, `Node::principal`): the two renames' rows.
  - `struct_pub_field_now_doc_hidden` on the outcomes', `NormalForm`'s
    and `Interpolant`'s fields: they are `pub(crate)` now, which the tool
    reads as hidden; their bullets say so.
  - `Sequent::new` "no longer const": the old `Sequent::new()` and the
    new builder are different functions (their row).

## The consumer test

The crate of `plan/notes/audit/consumer-test.md`, ported to 0.9.0's
names and built outside the workspace against the head
(`deduxit = { path = "…/core" }`, default features, Rust 1.100.1): the
naive MLL search, the classical truth table, and the five attempts of
0.8.0's `attempts.rs`, now in the binary. It compiled at its first build.
On the seven linear sequents and the five ordinary ones it agrees with
deduxit's own answer; `three_partition_mll(&[1, 1, 1], 1, 3)` is proved
and passes the checker (20 occurrences), and `mix(2)` is outside MLL
(the families are not compared with `prove`, as at 0.8.0).
The MLL search also runs as an engine through the front door
(`Decide` and `prove_with`): its proofs come back checked and named
`naive-mll`, and its "unprovable" answers as the front door's
verdicts. The port changed names (`ProofNode`, `ProofNodeId`, the root's
`Limits`, `outcome.verdict()`, `Options::new(Logic::Classical)`,
`Verdict::NotValid(_)`) and one test: the axiom asks
`Forest::dual_literals(a, b)` where 0.8.0's compared `atom` and `sign`,
which still exist. The engine (`Naive`, `prove_with`) and the attempts
in the binary are new code.

The thirteen places where 0.8.0's API got in the way:

| | 0.8.0 | at the head | criterion |
|---|---|---|---|
| 1 | a linear sequent only from text or JSON | **removed**: `Formulas::atom`, `dual`, `add(Node::Par(a, b))` and `Sequent::new(formulas, left, right)` build `⊢ A ⅋ A⊥` (attempt 4 compiles and runs) | X1 |
| 2 | no `Progress` outside the crate | **removed**: `Progress::new(Phase::Search, work, done)` (attempt 1) | X2 |
| 3 | no `Refusal` outside the crate | **removed**: `Refusal::work(limit)` gives `work_limit` (attempt 3) | X2 |
| 4 | no `Outcome`, no way into the front door | **removed**: `Decide` and `prove_with` run the engine and make the outcome; an `Outcome` still has no constructor, by design (attempt 2 is the front door) | X4 |
| 5 | an unchecked `Disproof` reads as a verdict | **stands, documented**: attempt 5 still compiles; the docs of every verdict and refutation say what a value has passed (Changed) | X3 |
| 6 | `ordinary::Options::default()` meant intuitionistic logic | **removed**: no default logic; `Options::new(logic)` | D1 |
| 7 | two styles of options values | **partly**: every options value has `new` or `default` and `with_` methods, but `ordinary::Options` keeps its public fields beside them | C-BUILDER |
| 8 | the suites name the same things differently | **mostly removed**: a formula's node is `Node` and `NodeId` in every suite, the proof's `ProofNode`; `ordinary::Node::Atom` still holds a bare `u32`, a Kripke world is still a `u32` | C-WORD-ORDER, X1 |
| 9 | one type under several paths | **removed**: 93 items to 0 | C-HIDDEN, X9 |
| 10 | ordinary logic's types lean on the linear suite's | **removed**: `Reason` at the root, one `ordinary::Options` with the embedding inside it, the Kripke checks in `kripke` | D4 |
| 11 | two calls check a countermodel | **stands**: `Model::refutes` and `Countermodel::check`, and now `Counterexample::check`; `Countermodel::check`'s docs say it is `Model::refutes` | — |
| 12 | nothing says where an engine writer starts | **removed**: `Decide`'s docs with a runnable engine, the manual's page and the guide's section | X8 |
| 13 | the data model alone brings the engines' cost | **removed**: `default-features = false` builds the data model, the checkers and `prove_with` without the engines (`cargo tree` 15 lines with `parse`, 28 with the defaults; 87j1 measured the build) | X7 |

## The changelog, read as an upgrade from 0.8.0

"What breaks" listed the library's protocol first and the command
second, the cargo features after the library, and the dataset inside
the command's first bullet. It now has a heading per part in the order
an upgrade meets it: the command (6 bullets), the library (34) with the
table of moved and renamed items, the cargo features (3), the JSON
forms and the web module (5), the dataset (1). Inside the library the
broad changes come first (one path per item, no default logic, one
`ordinary::Options`), then the suites' own. Every bullet says what to
change; two said it wrong or not at all, now fixed:
- the settings bullet of the command did not name ordinary logic's
  keys that moved (`search.path_length` and three more to
  `ordinary.…`, `ordinary.logic` gone), which only the library's bullet
  said;
- the library's bullet named `batch.mode`, whose key is now
  `linear.batch.mode`;
- the bullet of `ordinary::Options` told the reader to drop the search
  argument of `negative::compare`, `normal::normalize` and
  `interpolant::interpolate`, which at 0.9.0 are 0.8.0's `_default`
  forms; it names `compare_within`, `normalize_within` and
  `interpolate_within`, the forms that take the options (the review);
- the reorder had left two references pointing the wrong way
  ("`RefusedStep::Calculus`, below", and the wire level's "those
  bounds", now "the bounds that moved to `ordinary.…`"), and the
  library's `Settings::ordinary` bullet repeated the command's list of
  moved keys, which it now points to (the review).

The exit statuses a script reads changed only by fixes (a `check` that
answered valid on evidence of another sequent answers unknown), each
under "Fixed". The MSRV stays 1.92.

## The review

`fresh-reviewer` (Opus, high) on the changelog's commit and this
report, beside the timed run (it read files and built nothing): nine
findings, all confirmed and fixed. Five were in the changelog (two rows
with code that does not compile, three rows with a 0.8.0 path 0.8.0
never had, one bullet naming the wrong functions, two references the
reorder broke, a list said twice), four in this report (the diff's line
counts, the `pub(crate)` candidates, the largest file, and three claims
about the consumer test that said more than its code does).

## Checks

- `breaks 0.8.0`, the ratchet and the inventories above.
- The consumer crate, built and run.
- `nix fmt` on the changelog; `nix build .#checks.x86_64-linux.treefmt`
  on the head (10:08): passed, 536 files, 0 changed.
- `nix build .#checks.x86_64-linux.budget` on the head: passed, 184
  packages (ceiling 186), the module 2 824 657 bytes (ceiling
  2 860 000), the renderers 1 657 931 (ceiling 1 700 000).
- No code changed, so no gate.

## Paused at 09:48, resumed at 09:54 (the author needed the machine)

The planning session's "Pause". Every unit of this session is stopped
(the timing run's scope `run-p2372664-i10747809` by name at 09:48); the
load was 2.0.

| part | state | resumes with |
|---|---|---|
| `breaks 0.8.0`, the changelog checked both ways | done, committed (`lyxmrnwo`) | |
| the ratchet | done (`target/audit/ratchet.out`) | |
| the public API, lines, Clippy, duplicates, help | done (`target/audit/`) | |
| the consumer crate | done (the session's scratchpad, `consumer/`) | |
| the compile and test times | cut in its fifth of seven builds (the release build, started 09:47:44); taken again from 09:55 to 10:08 after the resume, beside another project's check (above) | a quiet rerun for the two rows marked, when the machine is free |
| the web module's bytes | done after the resume: the `budget` check on the head, a lookup of 87y's build (the same derivation) | |
| treefmt on the head | done after the resume: passed | |
| fresh-reviewer (Opus, high) on the changelog and this report | done after the resume: nine findings, fixed (`suynwkxp` and this report) | |
| the last line to the planning session | sent | |

## What the next steps must know

- The release's notes can take this report's table: every number in it
  was taken at `tvkwmuwt`'s tree.
- lambda-check sits at +1.74 % of its ceiling and workspace-run at
  −0.34 %: a change of the lambda checker's walk or of the meter meets
  the tolerance first.
- `bench/misses.csv` is behind the head on `ordinary-ljt`,
  `session-rules` and the two journeys without misses
  (`ratchet --record-misses` when someone wants the notice quiet).
- baselines.md's listing counts cannot be taken again; the next
  comparison should use this report's (one script over both listings).
