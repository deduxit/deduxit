# fixup-49: the drawings' advances of sub- and superscript characters

A library session (kind `small`) in deduxit, beside wave H: it touches
only `core/src/export/svg/font.rs` and what draws text (`core/src/export/`),
which 87h1, 87h2 and 87h4 do not. Read `plan/notes/briefs-87/common.md`
and `.claude/rules/core-export.md`. Opus 5.5 at `high`;
`fresh-reviewer` on Opus at `high` once. Report: a section "Session
fixup-49" of `plan/reports/fixups.md`.

## Why

Since fixup-47 a name may hold sub- and superscript characters (`p₁`,
`A²`, `xᵢ`), and the page turns `p_1` into `p₁` as it is typed
(fixup-48). The SVG drawing sets each line's `textLength` from the
committed advance tables of the five math fonts
(`core/src/export/svg/font.rs`, `CHARACTERS` and `ADVANCES`), which do
not hold these characters: each takes `FALLBACK` (650), so the line is
too long and the viewer spreads the letters (`p ₁`, `A ²`) at every
width (fixup-48's report).

## What to do

- Add to the tables every character `name::continues_identifier` takes
  beyond `XID_Continue`'s ASCII and Greek (the superscript and subscript
  digits and letters, U+2070 to U+209F and `¹²³`), with each font's
  `hmtx` advance read from its file as the others were; the test that
  reads each file checks the new rows. Where a font has no glyph for one,
  say what the viewer falls back to and choose the advance that keeps
  the line's length right in the browsers the page targets (measure, in
  the built-in browser, a drawing of `p₁ ⊢ p₁` and `A² ⊗ xᵢ` in each
  font).
- The vertical metrics: check that a raised superscript and a lowered
  subscript fit `HEIGHT` and `DEPTH`, as `⊥` and the comma do.
- The PNG and PDF renderers draw the same SVG: one image of each in the
  report's checks.

## The net

CLAUDE.md's table (the gate), the export snapshots (a drawing without
these characters is byte for byte as before), `nix build
.#checks.x86_64-linux.export` under the machine lock, the ratchet's
render journeys within their ceilings. No API change, no JSON form.
