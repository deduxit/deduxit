# Step 87f2: docs that fell behind the code (report)

Run on 2026-11-28 by one session on Opus 5.5 at `high`, in the workspace
`../deduxit-wt-fixup-30-3e23c4`, from `plan/87-refactor.md` (87f2, wave
F, theme F3 of `plan/notes/audit/findings.md`) and the planning
session's briefs `start-87-common.md` and `start-87f2.md`, on cores 13
to 15. The base is `nqyovqvu` (87f1, rebased onto main). The thirteen
findings of F3: F-1b-14, F-2a-14, F-4a-04, F-4e-15, F-4f-05, F-5a-11,
F-6a-10, F-6b-08, F-6b-17, F-2c-04, F-7a-08, F-7a-09, F-7a-15. Each was
corrected from the code as it stands, not from the finding's line
numbers. No panel; the reviewer on Opus at `high`.

## What landed

One area per commit:

- `txznuutt` `Reason`'s JSON reference (F-2a-14) shows all thirteen
  kinds, with the missing comma, and `reasons_read_back` holds it to
  the wire form: every sample reason's JSON, written by serde, must
  stand in the doc (white space and backticks aside), and the samples
  are as many as `Reason::NAMES`.
- `vyptqskq` the `style` module's doc and `Drawn`'s (F-1b-14) name the
  five derivations the outputs draw, and the public module doc no
  longer names the crate-private trait.
- `ztztlrsw` ordinary logic (F-4a-04, F-4e-15): `Sequent` and `Logic`
  are propositional or first-order, `Method::decides` names grounding,
  the model search and the connection prover's intuitionistic logic,
  `mod table` carries the truth table's line, and `widths` says that a
  quantifier step adds its instance, so a run computes the widths again.
- `utnxknko` the linear session's `# JSON` (F-4f-05) documents an
  inference's `cut` and a first-order session's `instances`, with their
  keys and the least level each is written at.
- `vuxuvrvk` lambda-terms (F-5a-11): `Term::parse`'s table has System
  F's type abstraction and application, its types paragraph `∀X. A`, and
  no "other two" (nine calculi now); `Term::reduce` names both redexes;
  the uses' comment in `check.rs` speaks of the calculi by their counts.
- `pptvwroo` `latex::begin` names its parameter `package` (F-6b-17), and
  `lltp::read`'s `# Errors` takes `lemma` and `theorem` (F-2c-04).
- `pnmpysnz` the Rocq module (F-6b-08): the table of calls has the three
  modal writers, `Options::prelude` the first-order model's and the two
  modal preludes, and `the_docs_list_every_writer_and_prelude` holds the
  table to every top-level `pub fn` of the module and the prelude's list
  to every `*_PRELUDE` constant (`core-export.md` says so).
- `wmyunkrw` the command's help and docs (F-7a-08, F-7a-09, F-7a-15):
  `--logic`, its values, `--input-format tptp` and the ordinary syntax
  that the commands reading ordinary logic show say propositional or
  first-order, the syntax with quantifiers, terms and equality;
  `--output` says only a JSON file is always made; the crate doc and
  `TransformArgs` name no list of commands, and its settings point at
  it; the half comment in `check.rs` is gone. Changelog (Changed).
- `qnvpzqpp` the manual's settings page names no list of commands:
  every command that takes `--settings` lists it in its help.
- `usmkuoxp` reblesses the behaviour lock for the help (six files: five
  help pages and the bare command's error, which prints the syntax).
- `umwlzskz` the limits module's table (F-6a-10) has the long calls of
  modal logic, lambda-terms, rule files, the protocol and the workspace,
  and ordinary logic's engines (LJT, the SAT solver, the connection
  prover, grounding, the model search, resolution, Herbrand, the normal
  forms, the truth table and the tableau), the modal and lambda readers,
  the modal certificates, `kripke::Model::frame_fault` and `truth`,
  `normal::rewrite` and `Workspace::compute`, each with its bounds and
  how often it asks its stop, read from the code by a sub-agent (Sonnet,
  read only) and checked against the public paths.

## Departures

- **The help changes what the command prints** (departs from the brief's
  "no output changes"): F-7a-08 and F-7a-09 are help texts, which are
  output; the lock is reblessed in a commit of its own and the
  changelog says so.
- **Two lists are tested, the others corrected by hand**: `Reason`'s
  JSON and the Rocq module's table and preludes now fail a test when the
  code gains an item. The limits table, `Method::decides`' sentence and
  the help's syntax are prose over code that has no table to iterate;
  a test there would compare text with text.

## The net

- **The gate** at `umwlzskz`: passed (clippy twice, the tests, both
  `cargo hack` runs, the ratchet within every ceiling). The reviewer's
  fixes since touch doc comments and the changelog alone.
- **`doc` and `doc-private`** (warnings denied): pass at the head; the
  first build refused a redundant intra-doc link in the CLI's settings,
  fixed in `wmyunkrw`.
- **`manual` and `manual-links`**: pass.
- **`cargo test -p deduxit-cli --test readme`**: passes (the manual's
  and the guide's examples and names).
- **The behaviour lock**: six files, the help, reblessed in `usmkuoxp`.
- **`breaks 0.8.0`**: identical to 87f1's run; nothing public changed.
- **The two list tests** (`reasons_read_back`'s doc check,
  `the_docs_list_every_writer_and_prelude`) pass, and each fails when
  the code gains an item its doc lacks.

## The reviewer

fresh-reviewer (Opus 5.5, high) read every claim of the new text
against the code and found six things, each fixed in the commit it
corrects:

- The session's `# JSON` said "the last four" keys are left out when
  empty, which with the order written named `eigens` (always written)
  and not `metas`: the four are named now (`utnxknko`).
- The limits row of `lambda::inhabit` said `derivation_bytes` bounds the
  term; the read-back bounds nothing and the term's check takes `work`
  and `memory_bytes` (`umwlzskz`).
- The limits table lacked calls of the same kind as those added: the
  modal and lambda readers, the modal Rocq writers, `frame_fault` and
  `truth`, `normal::rewrite`, `Workspace::compute` (`umwlzskz`).
- Rocq's table did not say the three modal writers need `serialize`
  (`pnmpysnz`).
- `TransformArgs`' doc listed the seven commands that flatten it, a list
  that repeats the code untested: it names none now, as the finding
  proposed (`wmyunkrw`).
- The changelog said the ordinary syntax shows under every command's
  help; it shows under those that read ordinary logic (`wmyunkrw`).

It confirmed the rest: every other row of the limits table against its
code and every path in it public, the lambda syntax against the parser,
`Method::decides` against its match, the help's syntax against the
ordinary parser, `--output` against `Show::holds`, and that both list
tests fail when an item is added without its doc.
