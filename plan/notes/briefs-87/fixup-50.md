# fixup-50: a name's sub- and superscripts as each export's own scripts

A library session (kind `small`) in deduxit, beside wave H: it touches
`core/src/export/` alone. Read `plan/notes/briefs-87/common.md` and
`.claude/rules/core-export.md`. Opus 5.5 at `high`; `fresh-reviewer` on
Opus at `high` once. Report: a section "Session fixup-50" of
`plan/reports/fixups.md`.

## Why

Names may hold sub- and superscript characters since fixup-47 (`p₁`,
`A²`, `xᵢ`), and the page writes them as they are typed (fixup-48).
fixup-49 gave the SVG their advances, but its report found that no
export sets them well everywhere: Euler Math, the default, has none of
those glyphs, so the default PNG of `p₁` shows `p□`, and no math font
has `ᵢ` or `ₕ` to `ₜ`; LaTeX writes the character raw inside
`\mathit{…}` (`export/latex.rs`, `atom` and `escape`), which pdfLaTeX
cannot set. Decided unattended (2026-12-02): every export writes a
name's scripts as that target's own scripts, from the same split of a
name into its base and its scripts.

## What to do

- One crate-private split of a name, in `export/`: the base, then each
  maximal run of subscript or superscript characters as ASCII digits
  and letters (`p₁₂` → `p` with subscript `12`; `x₁²` → subscript `1`,
  superscript `2`). The text output (`Display`, `seq print`) keeps the
  Unicode as written.
- **LaTeX**: `p_{12}`, `A^{2}` (the base as `atom` writes it today);
  the `export` check compiles a sequent with scripted names.
- **Typst**: `p_(12)`, `A^(2)`, or the form Typst's math reads; the
  `export` check compiles it.
- **SVG, and so PNG and PDF**: the script set at `SCRIPT` size, raised
  by `RAISE` or lowered by `LOWER`, as the rule names' scripts are
  (`svg::SUPERSCRIPT`'s marks, a `<text>` of its own), so every renderer
  sets glyphs every math font has; the advances of fixup-49 then serve a
  caller's own table. The drawing's bytes change for scripted names
  only: every export snapshot without one is byte for byte as before.
- **Rocq**: a name with scripts becomes an identifier Rocq reads (it
  takes `p₁`? check the reference manual of the pinned Rocq; otherwise
  an ASCII name that cannot clash), and the certificate check passes on
  one.
- Check the PNG and PDF in the default font in the report, with an
  image of each.

## The net

CLAUDE.md's table (the gate), the export snapshots, `nix build
.#checks.x86_64-linux.export .#checks.x86_64-linux.rocq` under the
machine lock, the ratchet's render journeys within their ceilings. No
API change, no JSON form. The manual's output-formats chapter says how a
name's scripts are written, if it lists how names are written.
