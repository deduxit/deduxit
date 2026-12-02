# fixup-48: the client's pin past wave G and fixup-47, quoted and scripted names as typed

A client session (kind `client`): the web client `deduxit.github.io`,
the session that did fixup-45 and fixup-46, in its workspace
`../deduxit.github.io-fixup-45` moved to the client's `main@origin`.
Its report is a section "Session fixup-48" of deduxit's
`plan/reports/fixups.md`. The rules, the checks in the built-in browser
and how you end are fixup-45's and fixup-46's. **Cores 8-15** with
`MemoryMax=12G` (87h1 has 4-7, the planning session 2-3). Opus 5.5 at
`high`; `fresh-reviewer` on Opus at `high` once.

## The pin

deduxit's `main` gets wave G (87g1 to 87g5) and fixup-47 once CI
passes on `uzzxuxkk`; the planning session tells you when. Until then
build against it with `--override-input deduxit
git+file:///home/tux/Projects/own/deduxit?rev=…` (never `path:`); then
`nix flake update deduxit` in the client, a change of its own
("flake.lock: Update deduxit"). What the client must change, from the
reports (read their sections): 87g4's "What the web client must change
when it moves its pin" (`plan/reports/87g4-options.md`: `about`'s
`default` optional in `src/lib/api.ts`, the two tests, the level 32),
87g5's (nothing), 87g3's (nothing), fixup-47's "Departures and what the
next steps must know" (`plan/reports/fixups.md`). A workspace or link
of 0.8.0 still reads; say in the report what you checked.

## What the field does now (the author, 2026-12-02)

> command names à la typst math mode (but not 100% like it), i.e. `par`
> gives ⅋, and `alpha` gives α, if someone wants literally "alpha",
> they should type `"alpha"`. It would be nice to allow also sub- and
> superscripts

- **A quoted word stays a word**: between a `"` and its closing `"` no
  name, form or letter turns into a symbol, and the closing quote is no
  trigger (today `"alpha"` becomes `"α"`). deduxit reads `"alpha"` as
  the atom `alpha` in every suite's text and a witness, and refuses a
  quoted keyword (`"par"`), whose message the page shows as any parse
  error.
- **Sub- and superscripts**: `_` and a digit right after a name give the
  subscript digit (`p_1` → `p₁`), `^` and a digit the superscript
  (`A^2` → `A²`), at the trigger as a name turns, Backspace giving back
  what was typed less its last character as before. In linear logic `^`
  without a digit is still the negation (`A^`), so only `^` and a digit
  turn. In a lambda-term `x₁` is the variable `x1`, so the conversion
  there changes only how the field shows it; keep it or leave it out,
  and say why. Letters (`_i` → `ᵢ`) only where Unicode has the
  character and deduxit reads it; argue which. Every replacement still
  reads through deduxit's module to the same value as its typed form
  (`symbols.test.ts`), now against the new pin.
- **The tips** of the palette and of the field say the quotes in one
  short phrase, where a student looks for how to keep a word.
- **At a phone's width the new tab view's "About" button sits partly
  behind the bottom box** (fixup-46's report): find why and fix it, or
  say why it is not the page's.

## What must not change

As fixup-46's brief: every behaviour Playwright and Vitest pin, but what
this round changes on purpose (each such test named); links decode as
before; no CSP violation; the first-load budget (the module's size
moves with the pin: the client's `budget` check says by how much). The
planning session is **deduxit-orchestrator-2**; end with "fixup-48:
done, client head …, deduxit head …" or "fixup-48: blocked, <why>".
