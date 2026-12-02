# fixup-47: quoted names, and names with sub- and superscripts

A library session (kind `small`) in deduxit, after wave G and before
wave H, so that no step of part 2 shares its files. Read
`plan/notes/briefs-87/common.md` (it holds for this session as for a
step of 87), `.claude/rules/core-sequents.md` ("Parsing", the
decision "Atom names are identifiers of the text syntax") and the rules
of every reader you touch. Opus 5.5 at `high`; `fresh-reviewer` on
Opus at `high` once. Report: a section "Session fixup-47" of
`plan/reports/fixups.md`.

## Why

The web page turns command names into symbols as they are typed
(`alpha` α, `par` ⅋, fixup-46), an input method of the page alone: the
text syntax does not learn the names. The author asked (2026-12-02)
that `"alpha"` give a literal `alpha`, and for sub- and superscripts.
The page needs two things of the readers for that, both new tokens
(text refused today), so no text that reads today changes meaning:

1. **A quoted name**: `"name"` reads as the name, where `name` is what
   the reader takes unquoted (the same identifier rules, NFC, the same
   check of keywords: `"par"` is refused as `par` is, since a printed
   `par` must read back as itself). Printing writes the name unquoted.
   Error positions count the quotes as written.
2. **Sub- and superscript characters in a name**, after its first
   character: the digits and letters of Unicode's superscripts and
   subscripts (U+2070 to U+209F, and ¹ ² ³), so `p₁`, `xᵢ`, `A²`. They
   are not `XID_Continue` today. NFC keeps them distinct from `p1`,
   which is right (they are different names); say so in the syntax
   chapter. Check whether `ⁿ` and the other modifier letters already
   read (some are `XID_Start`).

## Where

Every text reader of a name: the linear parser
(`core/src/linear/parse/mod.rs`, its identifier scan and the `^`
postfix negation, which a superscript must not disturb: `A^` is still
`A`'s dual, `A²` a name), the shared reader `core/src/arena/parse.rs`
(ordinary, modal), `core/src/lambda/parse.rs`, the witness reader
(`core/src/witness.rs`), the rule files' terms if they read names from
text, and the one check `core/src/name.rs` (`check`, `starts_identifier`
and its continuation, which the JSON readers call). TPTP and LLTP keep
their own grammars (TPTP quotes already mean something else there).
One function in `name.rs` says which characters continue a name, used
by every reader, so that the readers cannot drift.

## The net

CLAUDE.md's table for any code; `read-text` and the other reading
journeys within their ceilings (the ratchet): the linear parser's
identifier scan is on its hot path, so the extra test is a branch on
non-ASCII characters only. A test per reader of both tokens and of the
refusals (`"par"`, `""`, an unclosed quote, `₁p`), the depth and
error-position tests unchanged. The manual's syntax chapter and the
guide for AI models (`skills/deduxit/`) say both, with an example that
runs (`cli/tests/readme.rs`). The changelog's `[Unreleased]`. The JSON
forms do not change (a name is a string there), so no wire level.
`breaks 0.8.0` shows nothing new.

## After

The client takes both with the pin move (fixup-48): typing `"`…`"`
keeps a word literal, `_1` and `^2` after a name give `₁` and `²`
where the suite reads them.

## Also

The manual's example `prove --logic intuitionistic --format latex
--timeout 10s '~(forall x. p(x)) |- exists x. ~p(x)'`
(`docs/src/ordinary-logic.md`, about line 853) takes about 14 s in a
debug build on the slower cores, so the readme test fails there (87g5's
report). Give it room (a longer limit, or an example that shows the same
in less time), and say which in the report.
