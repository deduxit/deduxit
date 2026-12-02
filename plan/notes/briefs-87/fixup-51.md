# fixup-51: LaTeX and Typst tables of propositional Kripke and modal countermodels

A library session (kind `small`) in deduxit, beside 87h3: it touches
`core/src/export/` (LaTeX, Typst and the shared `models.rs`), the
command's `--format latex|typst` on a "not valid", the manual and the
guide, which 87h3 does not (its P9 adds only a doc sentence to the
exports). Read `plan/notes/briefs-87/common.md` and
`.claude/rules/core-export.md` (its lines on the first-order tables and
on why the models had no LaTeX form), finding F-6b-10 in
`plan/notes/audit/findings.md` and its verdict in
`plan/notes/audit/units/6b/verdicts.md`. Opus 5.5 at `high`;
`fresh-reviewer` on Opus at `high` once. Report: a section "Session
fixup-51" of `plan/reports/fixups.md`.

## What it is for

A user who asks for LaTeX or Typst of a "not valid" gets the
countermodel as a table, in every suite that has one: today a
first-order ordinary countermodel (`structure`, `kripke_structure`) is
written, a propositional Kripke countermodel of intuitionistic logic and
a modal countermodel are not. Write both as tables in the style of the
first-order ones (`export/models.rs`): one row per world, the atoms
forced there, and the worlds it sees (a modal relation may have loops
and arrows both ways, so a column of the worlds each world sees, not
"above"; for intuitionistic logic the order's covers, or the worlds
above, whichever the first-order Kripke table writes), the failing
world marked as the SVG marks it. One call each beside `structure` and
`kripke_structure` in LaTeX and Typst, the command's `prove --format
latex|typst` on a "not valid" of those logics, and the bindings where
they offer the first-order tables.

## The net

CLAUDE.md's table (the gate), snapshots of each new table in both
targets, `nix build .#checks.x86_64-linux.export` (the LaTeX and Typst
compile) under the machine lock, the manual's output-formats chapter
and the guide with an example that runs (`cli/tests/readme.rs`), the
changelog's `[Unreleased]` "Added", the rules file's lines on why these
had no form corrected. Additive: `breaks 0.8.0` shows nothing new from
this step. No JSON form changes.

## Where you work

Your own workspace. **Cores 8-11**, `MemoryMax=8G`, `CARGO_BUILD_JOBS`
and `RUST_TEST_THREADS` at 4 (87h3 runs on 4-7 and 12-15, the planning
session on 2-3). The planning session is **deduxit-orchestrator-2**.
