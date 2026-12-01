# fixup-42: an atom's name stored once (F-4a-06)

A fixup that finishes a candidate 87d1 and 87d3b left: report in
`plan/reports/fixups.md` (a section "fixup-42"). Read
`/tmp/linlog-handoff/start-87-common.md`.

## The finding

F-4a-06 (`plan/notes/audit/findings.md`): `Formulas::atom` stores every
atom name twice, in `atoms` and as the key of `names`: two allocations
per atom, 43 % of the `read-tptp` journey's blocks. 87e2 moved the arena
to `core/src/ordinary/formulas.rs`. The verdict's form is an index table
of names, which needs a raw-entry or hash-table API (hashbrown's
`HashTable`, or what the crate's `hash` module and foldhash already give).

## What to do

Choose the smallest sound way: if a new dependency is needed
(hashbrown), take it through the `new-tool` skill (the version the lock
pins, scoped to the crate and feature that need it, `cargo deny check`,
the licence on `deny.toml`'s list, the budget check of Cargo.lock's
packages); prefer what is already in the dependency tree. Measure
`read-tptp` and the ordinary journeys before and after (blocks under
DHAT, instructions under callgrind), keep it if a count moves, lower the
ceilings in a commit of their own. No verdict or output changes: the
tests, 87a's connection pin (ask me for cores 2-3), the web module's
bytes if a dependency is added. The reviewer on Opus at `high`. Opus 5.5
at `high`.

## Where you work

Your workspace from 87d3a: `jj new tsyuyokn` (87d3a, stacked on 87f2, in
CI soon). **Your cores: 4-6.** Beside you: 87d3b (the other suites'
candidates, F-4a-05 among them in the ordinary checker: leave its
files), fixup-41 (`check`) and 87r5 (the Rocq library). "fixup-42:
done, head …" at the end.
