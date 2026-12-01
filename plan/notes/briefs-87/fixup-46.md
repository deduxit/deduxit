# fixup-46: the page's input method and its palette, second round

A client session (kind `client`): the web client `deduxit.github.io`
alone, the same session that did fixup-45, in its workspace
`../deduxit.github.io-fixup-45` moved to the client's `main@origin`
(`jj new main@origin` there). Its report is a section "Session
fixup-46" of deduxit's `plan/reports/fixups.md`. The rules, the cores
(12-15), the checks in the built-in browser and how you end are
fixup-45's (`plan/notes/briefs-87/fixup-45.md`, "Where you work").
Opus 5.5 at `high`; `fresh-reviewer` on Opus at `high` once, before
your final message.

## What the author asked (2026-12-02, their words)

> - showing the expandable bar moves everything else up. this shouldn't
>   happen (in the very likely case that there is no collision anyway)
> - As for the input parsing (and automatic substitution; maybe this
>   actually needs to be a change in the library, but not sure), I want
>   to allow the following:
>   - unicode -> stays the same
>   - ASCII symbols mimicking the look of one of the unicode characters
>     -> gets translated into the corresponding Unicode
>   - command names à la typst math mode (but not 100% like it), i.e.
>     `par` gives ⅋, and `alpha` gives α, if someone wants literally
>     "alpha", they should type `"alpha"`. It would be nice to allow
>     also sub- and superscripts
>   - backspace immediately after something gets substituted no longer
>     undoes the substitution but removes the last letter of what was
>     being subsituted (and thus making it like the symbols had never
>     been substituted)
>   - I might want to walk back on my earlier
>     monospace-instead-of-math-font decision
> - the expandable bar is pretty self-explanatory, there's no need for
>   prose. Also, the symbols can stand on their own and don't need to
>   also carry the codes that people can type them with (if necessary,
>   one could add the different alternative ways to type them as a hover
>   tooltip). remove 0, 1, ?, !, they can be typed pretty easily anyway

## What the planning session decided (unattended)

The substitution is an input method of the page, as Lean's and Agda's
are of their editors: what the field holds is text deduxit reads, and
deduxit's syntax does not learn the command names (its rule: the text
syntax grows by new tokens only, never by a new meaning of text that
reads today, and `alpha` reads today as an atom). Two parts do need the
library, and wait for it: a quoted name (`"alpha"`, an atom named
`alpha` that the page leaves alone) and names with sub- and superscript
characters (`p₁`, which the parser refuses today). A library session
adds both after the current wave (fixup-47), then the client takes them
with the pin move (fixup-48). **Do neither here**, and do not send the
page's text through a rewrite before deduxit reads it.

Yours now:
- **The bar does not move the page.** Opening the palette lays it over
  what is below (or above, where there is no room), never pushing
  content; it stays attached to its field when the page scrolls or the
  field moves, and closes on Escape and on a press outside, focus going
  back to the field. Research the current practice (the Popover API and
  CSS anchor positioning with `position-try` fallbacks, their support
  in the browsers the client's rules name, and a fallback where one is
  missing) and choose the lightest that works on a phone too.
- **The bar is symbols only.** No sentence, no ASCII codes on the
  buttons; each button's accessible name says what it is, and a tooltip
  (on hover and on keyboard focus) lists every way to type it. Drop
  `0`, `1`, `?` and `!` from every palette (they stay typable). The
  hint text fixup-45 added beside the field goes too, unless a test of
  a learner's first visit shows nothing else tells them the field
  converts (then one short line, said in the report).
- **Command names without a backslash**, as Typst's math mode writes
  them: a Greek letter by its name (`alpha` α, `Alpha` Α), the Hebrew
  letters by theirs (`aleph`, `beth`, `gimel`, `daleth`), and each
  connective by a word where it has one (deduxit's own keywords first:
  `par`, `top`, `bot`, `true`, `false`, `forall`, `exists`; then Typst's
  single-word symbol names where they are what a reader expects, `and`,
  `or`, `not`; argue each one you add or leave out). A name turns into
  its symbol only as a whole word, at the character after it, so that
  `alphabet`, `topic` or `p_1` are typed as they are. Keep `\alpha`
  working as a second way, for people used to LaTeX. Every replacement
  still reads through deduxit's module to the same sequent as its
  ASCII form, per suite (`symbols.test.ts`); a word whose symbol a
  suite does not read stays a word there.
- **Backspace right after a substitution** gives back what was typed,
  less its last character, as if no substitution had happened: `-o`
  then Backspace leaves `-`; `alpha` and a space, then Backspace,
  leaves `alpha` (the space was the trigger, and the word is not turned
  again until a new trigger). Any other key, a move of the caret or a
  click ends that state. The undo of the editor (Ctrl+Z) undoes a
  substitution as one step, and IME composition is never touched.
- **The type**: keep the current faces for now; the author may revert
  to the math face for the whole field, so keep the switch between the
  two in one place (one class or custom property) and say in the report
  where it is.

## What must not change

As fixup-45's brief: every behaviour Playwright and Vitest pin, but what
this round changes on purpose (each such test named in the report); the
links decode as before; no CSP violation; the first-load budget. Check
in the built-in browser at a phone's width and a desktop's, light and
dark: the bar opened over a field near the bottom of the viewport, and
typing `alpha`, `"`, `-o` and Backspace in each suite. The planning
session is **deduxit-orchestrator-2**.
