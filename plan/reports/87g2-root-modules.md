# Step 87g2: `notation`, `terms`, `tptp` (report)

Run on 2026-12-01 by one session on Opus 5.5 at `high`, in the workspace
`../deduxit-wt-step-87g1-e0ae26`, from `plan/87-refactor.md` (87g2, wave
G, no panel) and the briefs `plan/notes/briefs-87/common.md` and
`87g2.md`, on cores 2 to 15 and, from the terms commit's second gate on,
2 to 11 (the planning session's word). The base is `pzsyyszv` (87g1 with
its review). P3's rows for `notation`, `terms` and `tptp`; findings
F-1a-02, F-1a-03, F-arch-06 and F-arch-07.

## What landed

- **`ytzykxsy` Move the formula walk and the printers' table to a root
  module notation** (F-1a-03, F-arch-06): `core/src/notation/mod.rs` is
  the former `linear/sequents/notation.rs` (`Notation`, `Atoms`, `TEXT`,
  `Scope`, every printer method), `core/src/notation/walk.rs` holds
  `Stop`, `Stops`, `Visit` and `Walk` taken out of
  `linear/sequents/fmt.rs`, which keeps `Formula`, `Sequent::walk`,
  `Sequent::formula` and `Display`. `deduxit::notation::{Walk, Visit}`
  are public; `Stop`, `Stops`, `Notation`, `Atoms` and `TEXT` stay
  crate-private. The module's doc is written for a user of the walk; the
  note on the crate's own printers is a comment. The module denies
  Clippy's `wildcard_enum_match_arm` at its top, as `sequents` did for
  the printer before (added after the reviewer ran; Clippy clean). Every importer in the
  crate, the command, the harness and the depth test names
  `crate::notation` or `deduxit::notation`.
- **`oxnntskx` Move the first-order terms to a public root module
  terms** (F-1a-02, F-arch-07): `core/src/first_order.rs` is
  `core/src/terms.rs`, public, its module doc written for a user (where
  a linear sequent and an ordinary derivation hand out these ids).
  `FoTerm`, `FoTermId`, `Symbol`, `Args`, `Eigen` and `SymbolFault` have
  the one path `deduxit::terms::…`; `linear::sequents::fo` is
  crate-private and holds only the linear aliases `FirstOrder` and
  `Interner`; `linear::Eigen` and `linear::sequents::{…}`'s re-exports
  are gone. One doc example (`Instances`) imports `Eigen` from there.
- **`qzplpqot` Move the TPTP clause reader and Status to a root module
  tptp** (F-arch-07): `core/src/tptp.rs` (behind `parse`) holds `Status`
  (public, its doc now names both readers' files) and the crate-private
  `Clauses` and `clauses` with their helpers, unchanged;
  `linear::lltp` keeps `read`, `Problem` and its tests, and imports
  them. `lltp::HYPHEN` and `lltp::DOT` stay public where they were, now
  equal to crate-private constants of `tptp` (no signed part moves
  them); the three range fields of `Clauses` that `lltp::read` reads are
  `pub(crate)`.
- **`sosnuykk` Record the root modules notation, terms and tptp**: the
  changelog's breaking entry and nine rows of the migration table;
  `core.md` (the layout, the module list, the walk's paths in "Nothing
  recurses", the closed and the marked lists, a bullet: the linear suite
  names no other suite), `core-sequents.md` (its paths and the tables'
  bullet), `core-export.md`, `core-modal.md`, `core-inputs.md` (its
  paths), `core-ordinary.md`, `claude-infra.md`.
- **`ttwwwqmo` Keep the TPTP clause reader in the mutation scope** (the
  reviewer's first finding): `mutants/run.sh`'s `lltp` batch takes
  `core/src/tptp.rs` beside `lltp.rs`, and `evidence.md` says that the
  baseline's `lltp` list predates the move.
- **`lvtmuooq` Lower three ratchet ceilings after the move to root
  modules**: see the ratchet below.

`grep -rnE "crate::ordinary|ordinary::" core/src/linear` finds only
`linear/search/options.rs` (two doc lines, 87g4's), so the linear suite
names ordinary logic nowhere else.

## Departures

- **The names `FoTerm` and `FoTermId` are kept** (departs from the
  brief's example of a rename): under `terms` the prefix looks
  redundant, but the crate has `lambda::Term` and, until 87h5,
  `linear::Term`, and a program that names both suites' terms would meet
  a third `Term`. `FoTerm` says "first-order term" wherever it is
  imported. The other names (`Symbol`, `Args`, `Eigen`, `SymbolFault`)
  are clear as they are. A rename stays open to 87h5's naming step.
- **`lltp::HYPHEN` and `lltp::DOT` keep their public path**: they are
  what `lltp::read` and `ordinary::read_tptp` put into names, and no
  signed row moves them.

## The net

- **The gate** at each commit that touches code, capped (cores 2 to 15,
  then 2 to 11): `ytzykxsy` passed; `oxnntskx` failed once (a doc
  example, `Instances`, still imported `Eigen` from `linear`; my import
  rewrite had skipped `///` lines), passed after the fix; `qzplpqot`
  passed; the head (all six commits, with the `notation` deny folded
  into `ytzykxsy` and the report's files) passed: Clippy on the
  workspace and the core crate, warnings denied; `cargo test
  --workspace`, 39 suites; both `cargo hack` runs; the ratchet.
- **Docs**: `cargo doc -p deduxit --all-features --no-deps`, public and
  with private items, `-D warnings`: clean (after one redundant link in
  `lltp.rs`'s module doc, fixed in `qzplpqot`). The reachability check
  (`-W unreachable_pub -W unnameable_types`) warns once, at a constant
  this chain does not touch (Follow-ups).
- **The target sets**, on cores 2 and 3 (announced to the planning
  session before and after), at `sosnuykk`: `bench/targets/87g2.csv`
  against `86.csv`, no verdict differs and none of the 145 problems
  decided alike differs in a counter, nothing gained or lost;
  `net-87g2.csv` against `net-86.csv`, likewise for its 64.
- **The ratchet**, instructions at the base (`pzsyyszv`, run in a
  temporary workspace) and at the head, every journey that moved by
  0.05 % or more; the printers' journeys (`read-text`, `read-json`,
  `render-latex`, `render-typst`, `render-svg`) moved by less (F-1a-03's
  net asked for them; `render-typst` stands at +0.84 % over its ceiling
  at the base and the head alike):

  | journey | base | head | change |
  |---|--:|--:|--:|
  | ordinary-kripke | 378 663 | 376 293 | −0.63 % |
  | session-linear | 2 217 479 | 2 209 532 | −0.36 % |
  | check-qbf-20-2 | 125 580 702 | 125 151 086 | −0.34 % |
  | search-chain-fo-32 | 24 847 448 | 24 894 450 | +0.19 % |
  | ordinary-connection-intuitionistic | 6 596 346 | 6 607 660 | +0.17 % |
  | cut-elimination | 11 674 197 | 11 657 257 | −0.15 % |
  | workspace-run | 3 046 609 | 3 049 870 | +0.11 % |
  | refute-classical | 3 307 787 | 3 304 861 | −0.09 % |
  | lambda-inhabit | 462 621 | 463 004 | +0.08 % |
  | ordinary-resolution-first-order | 5 784 842 | 5 780 199 | −0.08 % |
  | lambda-reduce | 30 853 512 | 30 829 424 | −0.08 % |
  | ordinary-resolution | 9 426 675 | 9 432 222 | +0.06 % |
  | rules-check | 15 570 928 | 15 579 871 | +0.06 % |

  Code moved between modules, so the codegen units changed; no source
  line of a journey's path did. The three that fell by more than 0.3 %
  have their instruction ceilings lowered to the head's counts in
  `lvtmuooq` (not `ratchet --lower`, which would also lower what earlier
  steps left below their ceilings). Every journey is within its
  tolerance.
- **`breaks 0.8.0`**: cargo-semver-checks fails six lints, five of them
  earlier steps' and in the changelog (`Reason`'s paths, the `reason`
  fields, System F's variants, a deprecation); this step's lines are
  under `enum_missing` (`linear::sequents::{Visit, FoTerm, SymbolFault}`
  with their `fmt::`/`fo::` forms, `linear::lltp::Status`),
  `struct_missing` (`Args`, `Symbol`, `FoTermId`, `Eigen`, `Walk` at
  their `linear` paths, `linear::Eigen`) and `module_missing`
  (`linear::sequents::fo`). cargo-public-api's diff between the base's
  and the head's rustdoc JSON (all features), which holds this step
  alone: 1 171 lines removed, each with its counterpart among the 581
  added under `notation`, `terms` or `tptp` once the paths are mapped
  (the old paths had two or three lines per item, the new one); the
  modules `notation`, `terms` and `tptp` added and `linear::sequents::fo`
  removed; 58 changed signatures, each equal to its old form once the
  moved paths are mapped (`Instances`' methods, `Sequent`'s first-order
  accessors, `lltp::Problem::status` and the like). Nothing else: P3's
  three rows name all of it.
- **The manual and the guide for AI models** name none of the moved
  paths (grep), so neither changed; `cargo test -p deduxit-cli --test
  readme` ran in each gate.

## The reviewer

`fresh-reviewer` (Opus 5.5 at `high`, read-only) on `ytzykxsy` to
`sosnuykk` found two things, both answered:
- The mutation scope's `lltp` batch named `linear/lltp.rs` alone, so the
  clause reader moved to `tptp.rs` would have dropped out of mutation
  testing silently, its baseline survivors reading as killed: fixed in
  `ttwwwqmo`.
- The new bullet in `core.md` said the linear suite names no other suite
  (it names `lambda` in `Derivation::term`) and that the printers' table
  writes modal formulas (modal logic uses only the walk): the bullet now
  says the linear suite names neither ordinary nor modal logic, and why.

It confirmed one path per moved type, nothing made public by accident,
a migration row for every removed path, the moves verbatim (the walk,
the clause reader), no stale path in the manual, the guide, README, the
bindings, the fuzz targets, the harness or the command, no code under
`core/src/linear` naming `ordinary`, and the new module docs true and
plain.

## Follow-ups

- `RUSTFLAGS="-W unreachable_pub -W unnameable_types" cargo check -p
  deduxit --all-features` warns at `ordinary/decide.rs:410`
  (`CONNECTION_WORK`, unreachable `pub`): it predates this chain (the
  file is untouched); P20's sweep of unused public items is where it
  goes.
- The suites' own walks for ordinary and modal formulas
  (`Formulas::walk`, F-1a-03's addition) are not part of P3's row and
  were not made.
