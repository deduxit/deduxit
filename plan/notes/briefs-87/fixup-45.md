# fixup-45: the page's input, its default suite and its type

A client session (kind `client`): the web client `deduxit.github.io`
alone. Its report is a section "Session fixup-45" of deduxit's
`plan/reports/fixups.md`. Read the client's `CLAUDE.md` and every rule
under its `.claude/rules/` (`island.md`, `web.md`, `writing.md` above
all), deduxit's `plan/web/design.md` (D25 on type) and the client's
`design/redesign.md` before you change anything. Opus 5.5 at `high`;
`fresh-reviewer` on Opus at `high` once, before your final message.

## What the author asked (2026-12-01, their words)

> - when opening the website, the selected default should be "Ordinary
>   logic", not "linear logic"
> - In the UI, only use the (Euler) Math font if the content is already
>   well-formed math. Otherwise use either a mono font. E.g. "forall"
>   should be monospace, but once it's turned into a forall-quantifier
>   symbol it should be Euler math.
> - It would be nice if the custom syntax (forall, -o, /\, etc) could be
>   automatically turned into the correct unicode math symbol once
>   they're typed (with immediate backspace being undo. It would be nice
>   if this also worked for greek and hebrew letters (upper and lower,
>   if existing)
> - it would be nice if there were a concise explanation on what needs
>   to be typed to get these symbols. Maybe even a small expandable bar
>   that lets users immediately insert the correct symbol without typing
>   the custom syntax; this should work for all connectives, but doesn't
>   need to work for greek and herbrew.
>
> Please look up related reputable information and styles online and
> follow current best practices to produce a nice looking (typography,
> spacing, alignment) and functional experience on the website

## What it is for, and what is yours to decide

A student opening the page starts in ordinary logic, the first suite in
the page's order. Typing a formula shows the student what deduxit will
read: ASCII syntax in a monospace face until it becomes a symbol, then
the symbol in the math face. A palette shows each suite's connectives
and what to type for each, and inserts one with a click.

Research before you design, from current sources, read rather than
remembered: the WAI-ARIA Authoring Practices (a toolbar, a disclosure),
MDN on `beforeinput`/`input` events, `InputEvent.inputType` and
composition (IME) events, and how established math input does
abbreviations and their undo (Lean 4's Unicode input in VS Code, Agda's
input method, MathQuill or MathLive, Typst's symbol shorthands, Word's
math AutoCorrect). Use the `frontend-design` skill for the look and the
education skills `.claude/rules/writing.md` names (cognitive load,
feedback) for the explanation's text. Decide, and give each decision its
reason in the report:
- **Where the default applies**: a first visit, and whenever nothing
  (a link, stored state) names a suite; a link or a restored session
  keeps its own.
- **The input's type**: monospace for what is still text, Euler Math for
  symbols, in the formula inputs of every suite. A plain `<input>` cannot
  mix faces: choose the lightest technique that keeps native editing,
  selection, IME, mobile keyboards, copy and paste and screen readers
  working (a highlighting layer under a transparent field, a
  `contenteditable`, or a library); a new npm package only through the
  client's rules (the lock's tool, `min-release-age`) and only if it
  earns its place. The rest of the page's math (drawings, rendered
  formulas) stays Euler Math; text that only looks like math, in labels
  and messages, follows the same rule. This amends D25 ("Euler Math …
  nowhere else"); say so in the report and the client's rules.
- **The replacements**: each suite's ASCII forms of its connectives and
  quantifiers turn into the symbols the library prints, as soon as a
  form is complete and unambiguous (`-o` versus a later `->`, `/\`,
  `forall`, and every other the suite reads); Backspace right after a
  replacement restores the typed text, and the next keystroke commits it.
  Greek letters (both cases where Unicode has them) and the Hebrew
  letters mathematics uses (ℵ, ℶ, ℷ, ℸ, which have no case) by their
  names. Choose how a name is triggered so that an atom or variable named
  `beta` or `pi` can still be typed (a prefix such as `\alpha`, as Lean
  and Agda do, is the common answer; argue yours). Take the forms from
  deduxit's module where it describes them (`about`/`describe`, the
  syntax the parser reads), else from one table in `src/lib/` with a
  Vitest test that every replacement reads through the module to the
  same sequent as its ASCII form.
- **The palette**: a small bar, collapsed by default, beside each formula
  input: every connective and quantifier of the active suite (the
  modal operators, lambda's binder and arrow), each button showing the
  symbol and its ASCII form, inserting at the caret, reachable by
  keyboard. One or two plain sentences on what to type, where a student
  looks first. Greek and Hebrew need no buttons.

If a symbol, a Greek or a Hebrew letter turns out not to be read by
deduxit's parser, do not change deduxit (its `core/` belongs to another
step today): leave that replacement out, and name it in the report and
in your final message.

## What must not change

Every existing behaviour the Playwright tests and Vitest pin, but what
the default suite and the new input change on purpose (a test that
expected linear logic first changes with the default, said in the
report). The page's links decode as before. No CSP violation (the
fixtures fail on one). The page's first-load budget as the client's
checks hold it.

## Where you work

Your session starts in a deduxit workspace; you do not change deduxit
apart from your report. Make the client's workspace first: `jj -R
../deduxit.github.io workspace add --name fixup-45
../deduxit.github.io-fixup-45 -r rsmzxsry`, and work there. Never enter
the client's dev shell from deduxit's directory. **Your cores: 12-15**,
every build, test and Playwright run in `systemd-run --user --scope -p
MemoryMax=8G -p MemorySwapMax=0 taskset -c 12-15 …`, every `nix build`
or `nix flake check` under `flock -o /tmp/linlog-machine.lock`. Check
the result in the built-in browser at a phone's width and a desktop's,
light and dark, and say what you saw. jj only, commit thematically,
`jj st` before each commit, push nothing; Read, `grep`, `head`, `tail`,
`cut`, `wc` for reading (no `sed`, no `awk`, no `VAR=…` prefix, no `gh`);
never `EnterWorktree`. The planning session is **deduxit-orchestrator-2**:
a question goes to it, never to the author.
