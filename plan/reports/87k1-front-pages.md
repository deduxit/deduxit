# 87k1: the front pages in the page's order, and the examples

Step 87k1 of `plan/87-refactor.md` (wave K, after waves I and J): theme
F1 (F-arch-27, F-6a-05, F-6b-09, F-5a-10, F-7a-10, F-7b-13) and P22.
Opus 5.5 at high, cores 4-9. Chain on `oupppqvq` (87k2 rebased, with
the brief):

| change | what |
|---|---|
| `xvszrvsw` | Name every suite in the page's order on the library's front pages |
| `tnzovnml` | Say in interact's help what every session offers and what each suite adds (and drop the sequent's "syntax below") |
| `rtpqkonr` | Rebless the behaviour lock for interact's and the sequent's help |

rocq-deduxit: no change (below); its head stays `main@origin`,
`ptqynkupmqnn`.

## What landed

- **The crate docs** (`core/src/lib.rs`, F-arch-27, F-6a-05):
  - They open with one example per suite in the page's order: ordinary
    logic (intuitionistic, as before), linear logic (as before), modal
    logic (`[]p ⊢ p` valid in T, its K countermodel checked again) and a
    lambda-term checked and reduced. No suite is called the default.
  - "What you can do" lists each suite's offers under its name, then
    what they share (the three sessions, limits and stops, settings,
    exports, protocol, workspace, an engine of your own).
  - Worked sections, one per suite and the shared ones: "Ordinary
    logic: a derivation and its check" (Peirce's law in LK, refused in
    LJ), "Linear logic: a proof, its fragment and its JSON", "Linear
    logic: intuitionistic input", "Modal logic: an outcome read back and
    checked" (JSON round trip and `Outcome::check`), then "Limits and
    stops" (each suite's `Options`, every suite's `_within`), "The
    command's answers" (`Settings::ordinary_options`,
    `settings.linear.search`, the stop; linear logic's copy bound as the
    one place the library's defaults differ), "Errors" (the checkers'
    faults of every suite with their places, then linear logic's own
    types), "Syntax and JSON" (each suite's `Sequent`, `lambda::Term`,
    `rules::Calculus`), "Write your own engine" (now links the manual's
    chapter and the guide's section first).
  - Every example the guide and `library.md` show stays a crate doctest
    (`rust_examples_are_doctests`): none was moved out of `lib.rs`.
- **Each suite's module docs**: `linear` had five lines and now has a
  front page like the others' (what `prove` answers, the proof's uses,
  the engines, an example in two modes and a refutation, the occurrence
  forest). `lambda` (F-5a-10) opens as a suite of its own (terms read,
  checked, reduced, typed; a type's terms found; proofs read back last),
  with a new section "Find a term of a type" (`inhabit` of `a ∧ b → b ∧
  a`). `ordinary`, `modal` and `rules` already had theirs.
- **The exports** (F-6b-09): `export`'s front page names a derivation of
  every suite and its example writes one of each as LaTeX (LJ, a linear
  proof, a derivation of T's labelled calculus, a typing derivation).
  `latex` and `typst` open their examples with an LJ derivation (its
  exact output pinned) before the linear proof, and say how the other
  two kinds go; `svg` and `rocq` open with an LJ derivation too, and
  their tables' first rows name every kind each takes (Rocq certifies LK
  and LJ and linear proofs by `to_string`, a modal derivation by
  `write_labelled`, a typing derivation not at all).
- **P22's examples**: new runnable examples on `ordinary::Formulas`,
  `modal::Formulas`, `ordinary::Outcome`, `ordinary::Derivation` (with
  its lambda-term), `linear::Options`, `modal::Options`,
  `modal::Outcome`, `lambda::Term` (affine against linear),
  `rules::Interactive` (`a → a` in NJ), `kripke::Model` (built by hand,
  checked in K, refused as a frame of T), `Workspace`, `Limits`,
  `Settings` (what the command decides), and `latex::write`,
  `typst::write`, `svg::write`, `rocq::write` (an LJ derivation, a stop
  that counts its asks), `rules::Calculus` (LJ read) and
  `rules::Derivation` (built in NJ and checked again). The other starting types had one already
  (each suite's `Sequent`, `ordinary::Options`, the two `Interactive`s,
  `linear::Formulas`, `Outcome`, `Proof`, `Disproof`, `Derivation`,
  `Decide`). Modal logic has no
  session of its own (`rules::Interactive` in its calculus). PNG and PDF
  have `from_svg`, no `write`.
- **The help** (F-7a-10, F-7b-13): `interact --help` lists what every
  session offers and then each suite's own (`invertible` and `lambda` in
  ordinary and linear logic, `cut` in linear logic, `derive`, `assume`
  and `close` in a rule file), where it described the linear session.
  87i1 gave each suite its syntax section and 87k2 reworked the
  chapters' openings, so nothing else of F-7a-10 is left: `prove --help`
  speaks of validity, not of fragments. The sequent's help said "in the
  syntax below" on commands with no syntax section (`grade`); it says
  "in quotes" now. `grade`'s "in linear logic by default" stays: it is
  what the command does.
- **The guide**: `outcome.model` (no type has it) is now the SAT
  outcome's `verdict.counterexample()`. Its front matter already named
  the suites in the page's order.
- **The Rocq library's opam description** already names modal logic,
  in the page's order (and so do its README, `CITATION.cff` and the
  flake module's description): the audit's finding was fixed there
  since. The workspace `../rocq-deduxit-wt-87k1` holds no change.
- **Records**: `.claude/rules/core.md` (the front pages' order, P22 as a
  rule for new starting types, the guide's tie to `lib.rs`); the
  changelog's Changed.

## Decisions, and why

- **Examples stay in `lib.rs`**: the guide's and `library.md`'s Rust
  blocks are held to crate-level doctests, so the linear examples stay
  and the other suites' were added beside them, not traded.
- **The LJ outputs in `latex` and `typst` are pinned** (`assert_eq!`), as
  the linear ones were: a reader sees what the call writes.
- **Links to `search`-gated items** (`linear::prove`, `prove_within`,
  `lambda::inhabit`, `enumerate`) warn in the docs built without
  `search`, as `modal::decide`'s link already did; the docs with every
  feature build under `-D warnings`, which the `doc` check runs.

## Departures

- None of the plan's; the opam step had nothing left to do.

## The net

On the final chain, cores 4-9, 8 GiB:
- `gate` passed (Clippy, the workspace's tests with the doc tests, the
  lock, README's, the manual's and the guide's examples, both `cargo
  hack` runs, the ratchet within its ceilings; it notes cache-miss moves
  on search-chain-128, ordinary-ljt, search-chain-fo-32 and
  session-rules, never a failure: no code changed).
- `cargo test -p deduxit --doc`: 164 pass (143 before the step). Without
  `search`, `--no-default-features --features parse,serde,export,rocq`:
  65 pass, the rest ignored by their fences.
- `cargo doc -p deduxit --no-deps --all-features` under `-D warnings`:
  clean. Without default features it warns on links to `search`-gated
  items, as before (above).
- nix, under the lock: `treefmt`, `conventions`, `typos`, `doc`,
  `doc-private` and `manual-links` built. `doc-private` caught one link
  my edit made ambiguous (`inhabit`, a function and a private module),
  written `fn@inhabit` since.
- The lock: `help-interact`, `help-grade` and `help-prove-modal` change
  as described; nothing else moved.
- No target sets: no search changed.

## Review

`fresh-reviewer` on Opus at high, once, reading as a new user of the
library. It found the suites in the page's order everywhere, no suite
called the default, the shared notions said for every suite and the
engine links resolving, and ten points, all fixed:

1. `export`'s opening said every suite's derivation goes to the same
   calls, but Rocq refuses a modal and a typing derivation through
   `to_string`. Now said: LaTeX, Typst and SVG draw all four, Rocq
   certifies LK, LJ and linear proofs, a modal one by `write_labelled`.
2. `svg` and `rocq` still led with a linear proof. Both open with an LJ
   derivation now and name every kind in their tables' first rows.
3. `rules::Calculus` and `rules::Derivation` had a JSON block, no
   runnable example. Added.
4. `lambda`'s opening said one calculus is untyped; each has an untyped
   form and a System F form. Fixed.
5. The sequent's help promised a syntax section below where `grade` has
   none. Fixed; `grade`'s "in linear logic by default" kept (true).
6. `linear::Options` showed "Examples" twice. Merged.
7. The modal example's comment on T's frames was garbled. Rewritten.
8. `{disproof}`'s sentence had drifted away from the linear example it
   explains. Moved under it.
9. "A `ParseError` is text that is no sequent" missed terms and rule
   files' text. Now: text the suite's reader cannot read.
10. The `write` examples counted the stop's asks without showing it.
    They assert it now.

## What the next steps must know

- A new suite adds its example at the crate's head, its list in "What
  you can do", a worked section, its module's front page and its
  derivation in `export`'s example (`core.md`).
- A new type a program starts from gets a runnable example in its
  commit; an example that searches is fenced on `search` too.
