# Step 87i1: the suite as a subcommand under the verb (report)

Run on 2026-12-02 by one session on Opus 5.5 at `high`, in the workspace
`../deduxit-wt-step-87g1-e0ae26` (deduxit), `../deduxit.github.io-87i1`
(the web client) and `../rocq-deduxit-wt-87i1` (the Rocq library), from
`plan/87-refactor.md` (87i1, wave I, after wave H, no panel, changes the
command, a pair with the client) and the briefs
`plan/notes/briefs-87/common.md` and `87i1.md`, on cores 4 to 9
(`MemoryMax=8G`, six jobs and test threads) beside 87j1. The chain is on
`xszylxnv` (main with wave H and 87h8's review), rebased at the end onto
`zwluuumk` (main@origin with the base's formatting fix). P1, P5, P16 and P17 of
the signed proposal, with the author's answer to P1's choice (a default
inside each suite: classical, classical, K), and the findings F-7a-01,
F-7a-04, F-7a-05, F-6a-09, F-arch-14 and F-arch-15, each read with its
verdict.

## What landed in deduxit

Four changes of code, each followed by the behaviour lock reblessed in
a commit of its own (`ktmnlmor`, `ymowuvvl`, `ptypwrkp`, `lyoxyyns`),
then this report:

- **`lquwnqoy` Give the settings a table per suite** (P5, F-6a-09,
  F-arch-14): `Settings` is `{clock, limits, view, export, session,
  ordinary, linear, lambda}`. The linear suite's options are the new
  `settings::Linear` (`search`, `batch`, `input`, `cut`, its `Default`
  the command's: no copy bound, every thread), `styles` is `export` and
  `interactive` is `session`; `Settings::with_linear`, `with_export` and
  `with_session` replace the six old builders. Every `reads` list of the
  protocol, every error's `setting` (`linear.search.copies`,
  `linear.cut.steps`, `export.png.pixels`), the bindings, `web-tab`'s
  defaults and the command's flags' keys follow. A workspace below level
  32 has its keys renamed as it is read (`form.rs`'s `RENAMED` and
  `renamed`, after the four ordinary bounds of 87g4's move), and one
  that holds a new name is written at 32 (`holds_moved`), the level-32
  row and fixture saying so. A settings file's old keys are refused as
  any unknown key (`core/tests/serialize.rs` pins it).
- **`kwwqryrk` Name the suite under the verb** (P1, P16, F-7a-01,
  F-7a-04): `prove ordinary|linear|modal`, `interact
  ordinary|linear|calculus`, `seq print ordinary|linear|modal` and `seq
  json ordinary|linear|modal`, each suite an `Args` struct of shared
  pieces with its own help and syntax section (ordinary, linear and
  modal syntax apart); `--logic` classical, `--mode` classical,
  `--system` K by default. One `--mode` (`named::<Mode>`) replaces `-i`,
  `-a`, `--mix`, `--cyclic`, `--lambek`, `--empty-antecedents`, also on
  `check`, `eliminate`, `grade` and `seq fragment`; `prove --linear` is
  `prove ordinary --image`. `seq print ordinary` and `seq print modal`
  print the sequent as text, `seq print ordinary --image` the linear
  image in every format, `seq json ordinary|modal` the sequent's JSON.
  `interact --state FILE` needs no suite: the session flags are global
  on `interact`. A verb without its suite is clap's error with a tip
  that names the suite the flags of 0.8.0 or the text call for
  (`hint::no_suite`), and `->` in linear logic now says `or run deduxit
  prove ordinary`. Below the parser nothing changed shape:
  `ProveSuite::args` builds the old `ProveArgs` (now plain, with its
  `suite`), so every path runs as before. README, the manual, the guide,
  the tests, the nix checks' scripts (export, rocq, rocq-deduxit,
  check-certificate, the wire schema), the fuzz seeds, the install
  workflow and the harness's deduxit columns use the new shape.
- **`vmlyqmkv` Declare the common flags once, and name the negative
  translation as the workspace does** (P17, F-7a-05, F-7a-13, F-7b-03):
  one `SettingsArgs` gives `--settings` its one wording on every
  command; `seq translate --translation` (was `--by`), the workspace's
  name; `prove ordinary --translation`'s help says it is the embedding;
  the lambda-term's flags (`LambdaOutput`) belong to `prove` and `check`,
  so `eliminate` no longer offers `--lambda`, which it refused at run
  time.
- **`wskppvxu` Name no removed flag in the tips, the help and the
  records** (the fresh review's findings): the tip of a verb without its
  suite reads the old mode flags as a set (`hint::mode_of`, with a test),
  so their order no longer changes the mode it names and a combination
  0.8.0 refused gets the suite alone; `resolve`'s unknown line,
  `herbrand`'s and the input formats' help, the limits' help, the
  guide's NanoYalla line, `bench/command-first-order.py` and `cli.md`
  name the suites and `--mode`.

- **The dataset** (after CI's `dataset` check failed on the landed
  stack): `dataset/build.py` calls `prove SUITE` (`--deterministic` but
  for modal logic, whose suite has no such flag), `seq print linear
  --mode …` for the families and `seq print ordinary --file` for ILTP
  (the old `--logic` printed the linear image, which `prove --logic`
  could not read back); `mode_flags` is `["--mode", mode]`. The data
  file's 541 linear records have their `metadata.flags` rewritten to
  `--mode` (every other field byte for byte, the writer's form and
  gzip's bytes reproduced), `SHA256SUMS`, `croissant.json` and the card
  follow, and the dataset is 2.0.0 (a field's form changed). `verify
  --every 1`: 843 of 843 problems decided and graded again, no failure;
  the `dataset`, `conventions` and `treefmt` checks pass.

## What changes for a user

- `deduxit prove 'A |- A'` is now `deduxit prove linear 'A |- A'`;
  `prove --logic L` is `prove ordinary --logic L` (classical by default);
  `prove --system S` is `prove modal --system S` (K by default); `-i -a`
  is `--mode intuitionistic-affine`, and so on for every mode by the
  library's names. The old spelling ends in clap's error with a tip that
  writes the new command line (`hint::no_suite`), so a user of 0.8.0
  sees what to type.
- `interact` takes `ordinary`, `linear` or `calculus`; `interact --state
  FILE` stays as it was. `seq print ordinary` now prints the ordinary
  sequent (it printed the linear image under `--logic`, F-7a-04): the
  image is `--image`. `seq print modal`, `seq json ordinary|modal` are
  new.
- A settings file moves its keys (`{"linear": {"search": {...}}}`,
  `export`, `session`); old keys are refused with serde's message naming
  the unknown key and the expected ones. Workspace files are upgraded on
  reading.
- `seq translate --by` is `--translation`; `eliminate --lambda` is no
  flag any more (it was always refused).

## The client half

`npvpztxo` in `../deduxit.github.io-87i1` (on `main@origin`,
`wxxzvvww`; the Rocq library's README is `ptqynkup` in
`../rocq-deduxit-wt-87i1`, on its `main@origin`): the page's **stored** settings (`deduxit-settings`) are
its own keys (`budget`, `stageFont`, `invertible`, …), none of them the
library's, so no stored key moves and no reader of old stored settings
is needed. What moves is what the page **sends**: `styles` →
`export` (seven islands), `interactive` → `session` (`state.tsx`, the
unit tests), `search` and `cut` under `linear` (`state.tsx`'s `json`,
the engines' probe, the elimination's bound, `Stage.tsx`), and the
comments that name keys. Its checks that run the command call `prove
linear` (the store's batch), `prove ordinary` (the ordinary store) and
`seq print linear --mode intuitionistic`; two problems' texts name `seq
print ordinary --image`; the unused table of old mode flags in
`problems.py` went. The pin must move to deduxit's head before this
lands (the planning session's order, as for 87h7).

## The net

- **The gate** at `ptypwrkp` (capped, cores 4 to 9, 18 min 53 s): Clippy
  on the workspace and on the core crate without `parallel`, every test
  (the behaviour lock among them), both `cargo hack` runs, the ratchet.
  The ratchet's largest change is `search-qbf-20-2` +1.35 % instructions
  (481 419 142 → 487 895 596), within its tolerance; no journey above
  its ceiling, none fell enough to lower one. `wskppvxu` after it changed
  the command's hint and texts only: `cargo test -p deduxit-cli` (25
  unit, 82 integration, 7 readme, the lock reblessed) and Clippy on the
  CLI with every target pass on it.
- **`cargo hack check --feature-powerset --depth 2 --tests -p deduxit`**:
  78 feature sets, no warning, no error (`core/src/workspace/form.rs`
  gained a test module).
- **Nix checks** under the machine lock: `doc`, `doc-private` (two
  broken links found and folded into `lquwnqoy`), `manual`,
  `manual-links`, `wire-schema` (130 documents; `documents.sh`'s `--by`
  fixed in `vmlyqmkv`), `web-wasm-tests`, `export`, `conventions`,
  `typos`, `rocq`, `rocq-deduxit` (113 certificates, each closed under
  the global context), `check-certificate`: all pass at `ptypwrkp`.
  `treefmt` passes on the head after the rebase onto `zwluuumk` (the
  base's `front.rs` fault fixed there).
- **Families**: `deduxit-bench run --all-families --timeout 5` (the
  harness's deduxit columns changed), 195 runs, no `MISMATCH`.
- **The target sets** were not run: the chain changes no search code
  (in `core/src/linear` only the settings key a refusal names, a
  string).
- **The client**: `nix flake check --override-input deduxit
  git+file:…?rev=97a29f52` (`ptypwrkp`): `e2e` 396 passed, `problems`,
  `typecheck`, `lint`, `licences`, `csp`, `site` and the rest pass;
  `unit` failed once on `moved.test.ts`, the hashes of the two problems
  whose text changed, updated in `npvpztxo` as its rule asks. The rerun
  of `unit` (1 154 tests), `problems`, `typecheck` and `lint` at
  `lyoxyyns` passes.
- **The Rocq library**: `ptqynkup` changes README's console line alone;
  its flake check compiles README's Rocq blocks, which did not change,
  and was not run (no Rocq source changed).

## The fresh review

`fresh-reviewer` on Opus at `high`, once, over `xszylxnv..ptypwrkp`,
the client's `npvpztxo` and the Rocq library's `ptqynkup`. It confirmed
by runs: the verdicts and exit statuses unchanged for every old
spelling's new one; `ProveSuite::args` and `ProveArgs::settings` give
the old paths the old values; a 0.8.0 workspace reads back current; old
settings keys refused; the client sends no old key; `--isolate`'s child
gets its suite; `interact --state` with no suite works and a suite
beside it is refused. Six findings, all fixed in `wskppvxu`:
1. the suite tip's mode depended on the order of the old flags
   (`--empty-antecedents --lambek` named `lambek`, which refuses the
   sequent L* proves) and could name no mode (`intuitionistic-mix`);
2. `resolve`'s unknown line and `herbrand --help` named `prove --logic
   classical`;
3. the input's help named `--intuitionistic`, `--affine` and `--cyclic`,
   the limits' help `prove --memory-limit`;
4. the guide named the NanoYalla version as `prove --help`'s;
5. `cli.md` kept stale lines (`--settings` per command, `-i`, `interact
   --logic`, `prove --system`, the affine note's old words);
6. `bench/command-first-order.py`'s doc named the old command.

## `breaks 0.8.0`

Run at `ptypwrkp` (26 914 lines for all of 0.9.0 so far). This step's
lines are P5's alone: `Settings`'s fields `search`, `styles`, `batch`,
`interactive`, `input` and `cut` removed and the builders
`with_search`, `with_input`, `with_styles`, `with_batch`, `with_cut`,
`with_interactive` removed; added `settings::Linear` and
`Settings::{linear, export, session, with_linear, with_export,
with_session}`. Each is a row of the changelog's migration table. The
command is no library API; its changes are the changelog's first two
bullets of "What breaks".

## Departures and open points

- **`--quiet` stays where a derivation can be left out** (`prove`,
  `check`, `eliminate`, in the output group) (departs from the plan,
  which asked it on every command that runs something): the other
  commands print an answer with no verdict line of its own to keep, so
  a `--quiet` there needs a decision of what it keeps per command. A
  later step can take it with that decision.
- **`seq print ordinary` and `seq print modal` print text alone**
  (departs from the plan in part): the library has no LaTeX, Typst or
  SVG writer of an ordinary or a modal sequent; `--format` other than
  text is refused with a line that names `--image`. A writer per suite
  is new library API, which no signed part names.
- **No empty `modal` and `rules` tables in the settings** (departs from
  P5's "a table per suite (`ordinary`, `linear`, `modal`, `lambda`,
  `rules`)"): neither suite has an option a front end keeps (modal's
  only option is the system, which each call names), and an empty
  table is a key that sets nothing. They join when they have one.
  `clock` stays a shared table beside `limits`, `view`, `export` and
  `session` (the brief's list leaves it out; it is no suite's).
- **The batch takes `prove`'s suite**: the brief lists the batch among
  the plain verbs, but a batch is a call of `prove`; under `prove
  linear` a record's or a problem line's mode stands as before, under
  `prove ordinary` the logic applies to every entry as before.
- **`interact --state` takes no `--occurrence-limit`, `--term-limit` or
  `--ill-syntax`**: those are the sequent's flags, which a saved session
  has none of; a settings file's `limits` still bound the file read.
- **Old settings keys are refused, not read**, as 87g4 decided for the
  ordinary bounds: a settings document has no level to upgrade by, so a
  reader could not tell a misspelling from a key of 0.8.0; serde's
  message names the key and the expected ones, and the changelog's
  migration table maps each.
- **The base's treefmt fault**: `xszylxnv` failed the treefmt check on
  `core/src/linear/search/front.rs`; the chain was rebased onto
  `zwluuumk`, which carries the planning session's fix (`kuvnumpo`).

## What the next steps must know

- **87i2 (completions, man pages)**: generate from `Cli::command()` as
  it stands: `prove`, `interact`, `seq print` and `seq json` have suite
  subcommands; `interact`'s session flags are global (`interact_flag`),
  which a completion engine must offer under each suite too. The
  removed flags have no alias to complete.
- **87k2 (the help and the manual's commands)**: each suite's help has
  its own syntax (`ORDINARY`, `SYNTAX`, `MODAL`); what is left of
  F-7a-06's length is `OutputArgs` and `SequentInput` shared by every
  suite (`--net`, `--ill-syntax` show under `prove ordinary` and `prove
  modal`, where they do nothing or are refused).
- **A new flag of one suite goes into that suite's struct**, and its
  key's application into `ProveArgs::settings` under `self.suite`, or
  `every_id_asked_is_an_argument` fails; `defaults::<T>()` gives a
  piece's defaults to the suites that lack it.
- **A settings key that moves later** joins `RENAMED` in
  `core/src/workspace/form.rs` (with the level-32 row), as this step
  added the six tables.
