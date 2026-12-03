# fixup-54: the website's dev warnings under Solid 2.0, and two old faults

A client session (kind `client`): the web client `deduxit.github.io`
alone, in its workspace `../deduxit.github.io-fixup-53` moved to the
client's `main@origin` (`jj new main@origin`, `ynowotoz`, the page on
Solid 2.0). Its report is a section "Session fixup-54" of deduxit's
`plan/reports/fixups.md`. The client's `CLAUDE.md` and rules hold
(`web.md`, `island.md`, `flake.md`, `writing.md`). Opus 5.5 at `high`;
`fresh-reviewer` on Opus at `high` once. **Cores 4-15**, `MemoryMax=8G`;
every `nix build` or `nix flake check` under the machine lock.

## What

fixup-53 left three things (its report, "Left for later"):

1. **The dev server's diagnostics.** Under `astro dev` Solid 2.0 prints
   `STRICT_READ_UNTRACKED` (about 20 kinds) and
   `UNTRACKED_READ_AFTER_AWAIT` warnings: reads that 1.x made once on
   purpose, in component bodies (a prop as a component's initial value,
   the Kripke editor's layout), in helpers an effect's apply calls, and
   after an `await` in `apartFor`. Collect them all (`tests/fixtures.ts`
   can log the console; commit that logging behind a flag so a later
   session can run it again), then meet each as Solid's agent guide
   says (the package's `skills/reactivity-diagnostics/SKILL.md`, one
   section per diagnostic, and the 2.0 primer): move the read where it
   is used, or mark it `untrack` where the value is meant to be fixed,
   or read before the `await`. The aim is a dev run of the whole
   Playwright suite with none of these warnings, and no change of
   behaviour (every test as before).
2. **A rule-file proof's rail cell says "not started" whatever its
   steps**: `stateWords` reads `proof.view`, which such a proof does not
   have. Show its state as the other suites' cells do; a test that fails
   before.
3. **A restore that leaves no chip chosen**: a plain visit whose newest
   stored proof has the same session as an older one restores the older
   and leaves the active proof pointing at the dropped one. Choose the
   proof kept; a test that fails before.

Record in `island.md` what a later change must know (how to run the
diagnostics, the rule for reads in component bodies). The client's
whole `nix flake check` passes. Push nothing. The planning session is
**deduxit-orchestrator-2**; end with "fixup-54: done, client head …".
