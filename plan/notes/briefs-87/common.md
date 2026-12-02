# The shared rules of step 87's sessions (the refactor for 0.9.0)

Every session of step 87 reads this first, then its step's brief.

## What you work from

- `plan/87-refactor.md` in deduxit: read its sections "What holds for
  every step", your step's entry and "What runs beside what".
- `plan/notes/audit/findings.md` for your themes. Then each finding's
  `findings.md` entry **and its verdict** (`verdicts.md`) in
  `plan/notes/audit/units/UNIT/`: a verdict often corrects the place,
  the cost or the change.
- `plan/notes/audit/baselines.md` (the numbers you compare against) and
  `plan/notes/audit/standing.md` (decisions on record that a change
  must answer).
- CLAUDE.md, `plan/conduct.md`, the rules files of every area you touch,
  and `.claude/rules/writing.md` for any text.

## What holds

- **Part 1 keeps the public API.** Wave B's fixes may add a bounded form
  or a flag, which the step names. `breaks 0.8.0` after your step shows
  nothing else; if it does, stop and say so.
- **Part 2 changes the API as signed** (2026-11-27): the head of
  `plan/notes/audit/api-proposal.md` and `plan/87-refactor.md`'s "The
  author's answer to the proposal" say what each part became. `breaks
  0.8.0` after your step shows only what your step's parts name; the
  report lists it. Any name your step touches may be renamed where a new
  name is clearer to a user (the author's rule for 0.9.0); every rename
  and moved path is a row of the changelog's migration table. The first
  step that changes a JSON form bumps `wire::LEVEL` once for all of
  0.9.0.
- **Behaviour is kept** unless your step's entry says otherwise. A step
  that finds it must change behaviour to go on stops and asks the
  planning session.
- **The net**, in the plan's order: CLAUDE.md's table (the gate for any
  code); both target sets with equal counters against
  `bench/targets/86.csv` and `net-86.csv` for anything that touches
  `core/src/linear` or what it calls; the ratchet; `breaks 0.8.0`; for
  the Rocq library its own `nix flake check` and deduxit's
  `rocq-deduxit` checks against it. No local `nix flake check` (since
  2026-11-28 05:30: each took an hour behind the machine lock, and the
  planning session runs every flake check on GitHub's runners,
  `plan/push-ci.sh`, before anything lands). Build only the nix checks
  your area needs that the gate does not cover (for example `rocq`,
  `rocq-deduxit`, `web-wasm-tests`, `export`, `doc-private`,
  `manual`), each under the machine lock. A chain that changes a test
  file's imports also runs `cargo hack check --feature-powerset --depth
  2 --tests -p deduxit`: the gate does not build the tests in every pair
  of features, and CI's `features-tests` does (87g3 failed there once).
  A chain that adds a comparison with a bound near `usize::MAX` (a
  `MOST`, a length) also builds `nix build .#checks.x86_64-linux.wasm`
  under the machine lock: Clippy on 32 bits is not in the gate, and an
  `absurd_extreme_comparisons` there failed 87h2's CI.
  A chain that adds or changes doc comments with links builds `nix
  build .#checks.x86_64-linux.doc .#checks.x86_64-linux.doc-private`:
  rustdoc is not in the gate, and an unresolved or ambiguous link failed
  87h1's and fixup-50's CI.
- **The panel** on the steps the plan marks: `panel-argument` `model:
  "opus"`, `panel-counterexamples` `model: "opus"`, `panel-integers`
  `model: "sonnet"`, each `effort: "high"`. `fresh-reviewer` once,
  `model: "opus"`, `effort: "high"`, before your final message. (Since
  2026-11-27 23:15 Fable's roles run on Opus at `high`, first because
  Fable's half of the weekly limit was spent; part 2 keeps it so.)
- **Records**: the changelog's `[Unreleased]`; the rules file of the
  area you touched, its stale lines corrected; your report
  `plan/reports/87X-….md` (what landed, the net's results with numbers,
  the panel's and the reviewer's findings, departures marked "(departs
  from the plan)", what the next steps must know).

## Where and how you work

- jj only, never git, not even to read; commit thematically with `jj
  commit -m`, `jj st` before each commit; **push nothing**, move no
  bookmark; never the `EnterWorktree` tool; never pass `--config
  signing.behavior=…`.
- Read files with the Read tool or `grep`, `head`, `tail`, `cut`, `wc`;
  never `sed` or `awk`, no `VAR=…` in front of a command, no `$` in a
  pattern; no `gh`.
- Every build, test and run capped: `systemd-run --user --scope -p
  MemoryMax=8G -p MemorySwapMax=0 taskset -c CORES …`, with
  `CARGO_BUILD_JOBS` and `RUST_TEST_THREADS` at your core count. Every
  `nix build` and `nix flake check` under `flock -o
  /tmp/linlog-machine.lock`. Cores 0 and 1 are the desktop's, 2 and 3
  the planning session's; the target sets pin 2 and 3, so ask the
  planning session for that slot before running them.
- **While a wave runs one session at a time** (wave G; since 2026-12-01
  16:05, the author's word): that session has cores 2-15 with
  `MemoryMax=16G`, `CARGO_BUILD_JOBS` and `RUST_TEST_THREADS` at 14.
  The target sets still pin 2 and 3: run them when no build or test of
  yours runs, and tell the planning session before and after.
- **The planning session** is `deduxit-orchestrator-2` until 2026-12-04
  04:00, then `deduxit-orchestrator` again; your brief names the one to
  write to. It runs unattended: a question goes to it, never to the
  author, and it answers.
- Every sub-agent's brief carries these rules, its model and its effort.
  Kill by PID or unit name, never by pattern.

## How you end

When your step's net has passed and the report is committed, your final
message leads with the outcome, then the net's results, the reviewers'
findings and what is left open. As your very last action, send the
planning session one line (`SendMessage`): "87X: done, head <change
id>" (and the rocq-deduxit head if any), or "87X: blocked, <why>".

- **Formatting**: a file you change from the shell or in a conflict's
  resolution skips the formatter hook: run `nix fmt -- FILES` on it
  before the commit (twice on 2026-11-28 a landed stack failed CI's
  treefmt check for this alone).
- **Before "done"**: build `nix build .#checks.x86_64-linux.treefmt` on
  the head under the machine lock (a few seconds): on 2026-12-02 three
  stacks (87h3, 87h8, and 87g4 before them) failed CI on formatting
  alone, files changed by a script or a rename tool that `nix fmt` never
  saw.
