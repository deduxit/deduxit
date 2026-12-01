---
paths:
  - "mutants/**"
  - "fuzz/**"
  - ".cargo/mutants.toml"
---

# Mutation testing and fuzzing

Loaded when a file of the mutation run or the fuzz targets is read or changed. Both
are evidence no reviewer supplies: a mutant no test notices is a
behaviour no test pins, and a fuzzer feeds the readers the input a
browser or a stranger's file would.

## Mutation testing (`mutants/run.sh`, `.cargo/mutants.toml`)

- The scope is the code soundness rests on: the checker
  (`proofs/check/`, `proofs/mod.rs`), the readers (`parse/`,
  `serialize/`, `lltp.rs` with the clause reader it shares with
  `ordinary::read_tptp`, the root's `tptp.rs`, moved out of it in 87g2:
  the baseline's `lltp` list predates the move, so its survivors in
  `clauses` name `lltp.rs`; `mist.rs`, `ordinary/parse.rs`), the search's
  front door (`search/mod.rs` and the five files split from it in 87e1:
  `outcome.rs`, `options.rs`, `engine.rs`, `dispatch.rs`, `interface.rs`;
  the baseline's `search` list predates the split, so its paths name
  `mod.rs` alone), the Horn engine's refutations
  (`search/horn/{mod,equation,cover,reach}.rs`) and the ordinary layer's
  checker (`ordinary/derivation.rs`). A batch is one group of files; the
  table at the top of the script is the scope, and a change of it is a
  commit that says why.
- Two passes per batch: the mutants against the tests that exercise the
  file (a nextest filterset over test paths and binary ids such as
  `deduxit::serialize` or `deduxit-cli::cli`), then only the survivors
  against the whole workspace (`--iterate` skips what the first pass
  caught). The whole suite for every mutant would cost hours more and
  tell little more.
- `mutants/baseline/BATCH.txt` is what survived both passes, missed or
  timed out; a batch whose file exists is done. A later run (a check
  round) takes a label of its own, `mutants/run.sh --label round-1
  [BATCH…]`, into `mutants/round-1/`, and `mutants/run.sh --compare
  round-1` prints each batch's survivors before and now and the new ones:
  a file the round changed must not have more survivors than before.
  cargo-mutants' own files are under `target/mutation/LABEL/BATCH/`, not
  `target/mutants/`, where the cargo profile of that name builds.
- `exclude_re` leaves out mutants of a `tests` module's own helpers,
  which say nothing of the code under test (42 of the checker's 319).
- The baseline of 2026-10-08/09 took 5.1 hours on cores 6 to 11, three
  mutants at a time; `plan/reports/28-baselines.md` has each batch's.
- The `mutants` cargo profile (opt-level 1, no debug info, the debug
  assertions and overflow checks of `dev`) runs the whole suite in
  seconds where `dev` takes about half a minute, because
  `search::reference::tests::engines_agree_on_horn_programs` alone takes
  31 s unoptimized (it took 81 s with 300 programs); an incremental
  rebuild of the core crate stays a few seconds.
- A mutant that panics on an overflow or a debug assertion counts as
  caught: that is the build the tests run in debug, not the release
  build, where the same mutant may wrap silently.
- A flaky test turns a missed mutant into a false catch, never the
  reverse (a timeout counts as surviving). The first run found one:
  `every_style_option` failed on a broken pipe when a call exited before
  the test wrote its input, in about one whole-suite run in four under
  load, and 9 of the 9 catches of the checker's whole-suite pass were
  that alone; the CLI tests now take a closed pipe as no failure. After
  a run, read the failing tests of every caught mutant's log
  (`mutants.out/log/`, and `mutants.out.old/` for the first pass) and
  rerun a batch with a catch by one test that also fails unmutated.
- A mutant that fails one test and hangs another is filed as a
  timeout: after a failure nextest waits for the tests still running.
  Before a timed-out mutant counts as surviving, read its log's `FAIL`
  lines; a test that fails there, and passes unmutated, catches it.
- **`--re` and `exclude_re` do not filter cargo-mutants' field
  deletions** (27.1.0: `cargo mutants --list --file
  core/src/linear/search/options.rs --re 'zzzz'` (`mod.rs` before 87e1) still lists the eleven `delete
  field … in Options::with_*`), so a rerun of a few mutants by `--re`
  also runs every "delete field" mutant of the file; count only the
  mutants the regex names. A test helper's field deletions are not
  excluded either.
- A mutant that grows memory without bound ends one of two ways, by
  load: the unit's memory cap has the OOM killer kill a test (SIGKILL,
  a failure, so caught) or the timeout comes first (a timeout). So one
  run lists it and the next does not (`net.rs:466`'s `+` for `*` in
  session 30a's runs); rerun it alone before calling it new.
- A rerun with `--baseline skip` does not see a test that fails
  unmutated: run the failing tests of its logs unmutated before counting
  a catch. `mutants/step-28j/check.txt` lacks ten survivors that way:
  at its revision `readme_examples` fails unmutated on this machine
  (README's example at line 244 reaches the recursion limit before the
  time limit it shows, fixed in nrpxxsrl), and it was every catch of the
  ten.

## Fuzzing (`fuzz/`, `modules/fuzz.nix`)

- `fuzz/` is a workspace of its own on the nightly compiler of the
  `fuzz` devshell, pinned by date in `modules/fuzz.nix`; the default
  shell, every check and `rust-toolchain.toml` stay on stable. Its
  `Cargo.lock` is its own.
- One target per reader of untrusted input: the text syntax
  (`sequent_text`), the ordinary syntax (`ordinary_text`), TPTP (`tptp`),
  LLTP (`lltp`), Mist's `.spec` (`spec`), and the JSON forms of a
  sequent, a proof (read and checked, the first byte the mode), a proof
  structure (the criterion, then sequentialization and the checker), a
  session and a disproof (written back and read again; the seeds are
  unprovable outcomes, which read as disproofs). `Outcome` has no reader
  of its own: it reads as a proof or a disproof. A calculus given as
  data has two: a rule file (`rule_file`: read, written and read back
  to the same bytes) and a derivation in it (`json_derivation`: read,
  checked in the built-in calculus it names under small bounds, its
  root printed), seeded with the built-in rule files and
  `core/tests/wire/level-15.txt`.
- Lambda-terms have two: `lambda_text` (the first byte the calculus,
  the rest a term's text and a term's JSON document: whatever reads and
  checks prints with its types as a text that reads back, checks and
  prints the same, unless a bound refuses that text, and a document
  writes back to the same bytes) and
  `lambda_inhabit` (the first byte the enumeration's depth, low three
  bits, and its list's length, the rest an ordinary sequent: `inhabit`
  and `enumerate` under small bounds, no error of kind `defect`, every
  term found checks, an exact count lists all its terms up to the
  length asked for), seeded with texts of each calculus, `term check`'s
  JSON, level 23's documents, the manual's terms (each with the
  calculi whose syntax has it) and types, and the judgements `term
  inhabit` and `term enumerate` print for them. The fuzz build has no
  `sat`, so `inhabit` decides by the other default method there: one
  input took 61 ms in a release build, 1.2 s under the fuzzer.
- Three targets drive what a reader hands on, past the readers: a
  session step by step (`session_steps`: the mode, the sequent, then
  steps of three bytes that apply a rule, undo or close a goal; a refused
  step leaves the session as it was, a finished one's proof checks), a
  proof file's views (`proof_views`: the size estimate, the derivation
  under a compact or a two-sided view, its text tree), and ordinary
  logic decided through its translation (`ordinary_decide`: every logic
  and translation, the read-back and its LK or LJ check, where an error
  of kind `defect` is a find). Each runs under small limits on
  occurrences, memory and work, so an input is a few milliseconds.
- **The command's own readers have no target**: its JSON Lines record
  (`batch::record`, member by member) and a batch's lines hand the
  sequent to the library's readers, which the targets above cover, and
  a target over `deduxit_cli` would need its modules public, which they
  are not (the command's library is its binary's, not an API). Two do
  arithmetic of their own: `parse_error`, the caret's place in a line
  of any characters, which `every_parse_error_has_its_caret` drives
  with 4 000 generated texts (it once panicked on a width above 65 535),
  and `style::read`'s `KEY=VALUE` split, which tests pin by case; a
  session's command lines go through `io::line`, within `LINE_BYTES`.
- Besides "no panic", a target asserts what must hold of what it read:
  a printed sequent parses back, a correct structure sequentializes to a
  proof the checker accepts, a complete session's proof checks, a
  disproof writes back as a document that reads back as itself.
- `fuzz/seed.sh` seeds the corpora from `bench/problems` (the lists the
  commutative parser reads: `slow-tests.txt` and `cyclic.txt`; the
  Lambek list's divisions and the TPTP file beside them stopped the
  script), the command's own JSON (`json_modal` from `prove --system`'s
  outcomes and `core/tests/wire/level-20.txt`) and the LLTP, ILTP and
  qcover libraries; without seeds a JSON target rarely gets past the
  arena's consistency checks.
- `fuzz/run.sh` builds with debug assertions (so overflow checks are on)
  and runs libFuzzer in fork mode, which goes on past a crash, a timeout
  or an out-of-memory and keeps each under `fuzz/artifacts/TARGET/`; a
  target stops when no new edge came for `STALL` seconds or at `CAP`.
  `target/fuzz/summary.tsv` has a line per finished target, and the
  corpora under `fuzz/corpus/` stay for the next run.
- **A suspend of the machine makes false finds.** libFuzzer's clock and
  `run.sh`'s `SECONDS` go on while it sleeps, so the input running at
  the suspend is filed as a timeout or a slow unit at the resume, and
  the sleep counts toward `CAP`. Replay every timeout and slow unit
  (`TARGET -runs=1 FILE`, its time on the `Executed` line) before
  counting it, and subtract the sleep (`journalctl`'s `Suspending` and
  resume lines) from a run's time.
- The last run of the lambda and modal targets (2026-11-20, one core
  each among 12 to 15, `STALL` 1 200 s, `CAP` 7 200 s, the time without
  a 26-minute suspend; the modal three went on from the corpora of
  their first run, 90 minutes each, which had reached 8 217, 1 887 and
  5 909):

  | target | time | ended | coverage | corpus | finds |
  |---|---|---|---|---|---|
  | `lambda_text` | 6 811 s | cap | 7 373 | 5 392 | 1: a harness claim |
  | `lambda_inhabit` | 6 630 s | cap | 9 943 | 3 429 | 1: `max_terms` 0 listed ⊤'s term |
  | `modal_decide` | 6 811 s | cap | 5 945 | 3 807 | 0 |
  | `json_modal` | 6 811 s | cap | 8 787 | 6 258 | 0 |
  | `modal_text` | 2 251 s | stalled | 1 889 | 2 710 | 0 |

  The four that reached the cap still grew in their last 12 minutes, by
  3 edges (`modal_decide`) to 57 (`lambda_text`).
