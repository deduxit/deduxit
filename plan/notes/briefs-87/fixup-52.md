# fixup-52: the natural deduction tab's toggle over its intro at a phone's width

A client session (kind `client`): the web client `deduxit.github.io`
alone, in its workspace `../deduxit.github.io-87h7` moved to the
client's `main@origin` (`jj new main@origin`). Its report is a section
"Session fixup-52" of deduxit's `plan/reports/fixups.md`. The client's
`CLAUDE.md` and rules hold (`web.md`, `island.md`, `writing.md`). Opus
5.5 at `high`; `fresh-reviewer` on Opus at `high` once. **Cores
12-15**, `MemoryMax=8G`, 4 Playwright workers; every `nix build` or
`nix flake check` under the machine lock.

## What

87h7 saw, in the built-in browser at 375 × 812: the natural deduction
tab's logic toggle overlaps the first lines of its intro text. Find why
(the page's own CSS, as fixup-48 found for the About button) and fix it
so that nothing overlaps at any width the page supports, light and
dark; check the other tabs' intros at the same widths for the same
fault. A Playwright test at the phone's width that fails before the fix.
The client's flake check passes; nothing else changes. Push nothing.
The planning session is **deduxit-orchestrator-2**; end with
"fixup-52: done, client head …, deduxit head …".
