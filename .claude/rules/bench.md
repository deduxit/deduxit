---
paths:
  - "bench/**"
---

# deduxit-bench: the benchmark harness

Loaded when a file under `bench/` is read or changed. The package is `deduxit-bench`,
the binary `deduxit-bench` (`doc = false`: a command, not an API). It
depends on core with `export`, `interactive`, `parallel`, `parse`,
`protocol`, `sat` and `serde` (`export` for the journeys that
render), and on clap, anyhow and
serde_json, which the CLI and the core's tests already have.

## Layout

- `src/main.rs`: the clap tree (`run`, `summary`, `ranking`, `families`,
  `instances`, `journeys`, `journey`, `ratchet`, and the hidden `one`); doc comments
  are the `--help` text, as in the CLI. `instances` prints the families'
  instances (by default each at its smallest default size) as JSON Lines
  of the name, family, size, mode's name, verdict by construction and the
  sequent's JSON, which `dataset/build.py` reads. `--engines` and `--engine` take
  the library's names (`EngineChoice::parser`, from `Engine::NAMES`, and
  `auto`).
- `src/problems.rs`: the five sources (families, LLTP, `.spec`,
  problem files, TPTP). The parent lists `Reference`s
  (family and size, an LLTP path, a `.spec` path, a problem file and
  line) and never parses a problem file's formulas; the child `load`s
  the one its `id` names. An LLTP problem is intuitionistic when a
  component of its path is `ILL` (the library's layout), classical
  otherwise; its expected verdict is its header's `Status`, and a run in
  another mode than the problem's own (`--modes classical` on an ILL
  problem) has none, since the verdict may differ there. A `.spec`
  problem (`--spec`, a file or a directory, as `--lltp`) is a
  coverability question, run intuitionistic affine; its expected verdict
  is the first line's `#expected result`, which 12 of qcover's 176 files
  state (`unsafe` provable). A problem file's line is `name; mode;
  expected; copies; sequent`; the name's part before `/` is the family.
- **TPTP problems of ordinary logic** (`--tptp PATH`, source `tptp`,
  `problems::tptp`): each runs in every logic of `--logics` (default
  intuitionistic) in place of `--modes`, the `mode` column holding the
  logic's name, and a problem of a generated ILTP family
  (`SYJ201+1.005.p`) is in that family (`SYJ201`) at its size, so that
  `summary`'s tables are per family; the rest keep their directory.
  ILTP's statuses are intuitionistic (`Status (intuit.)`), so the
  expected verdict is a theorem's in intuitionistic and classical logic
  and a non-theorem's in intuitionistic and minimal logic; a file whose
  header states only a classical status would be misread, so `--tptp`
  takes ILTP's problems. ILTP's first-order part
  (`bench/iltp-first-order/Problems`, the package `iltp-first-order`)
  reads the same way: `load_ordinary` inlines each `include('NAME').`
  from the nearest directory above the problem that has the file (TPTP
  names it from the library's root; 1 279 problems include `Axioms/…`)
  and reads a file as the command does (`text_of`, through the library's
  `ordinary::tptp_text`: a byte that is no UTF-8 stands as
  U+FFFD in a comment and is refused elsewhere, naming its line; 107 of
  the 940 first-order problems without equality hold Latin-1 in their
  comments, which the lossy reading before took anywhere). A method's first-order refusal (LJT, the SAT solver) is a
  `refused` row with the reason `first_order` (`summary` drops it, as a
  configuration that does not apply); every other error is the reader's
  and a finding. A problem with `=` gets the equality axioms as its
  last hypotheses after loading (`ordinary::equality::with_axioms` in
  `tail`), whichever method runs, as the command decides it; files from
  before equality was read have `refused`/`equality` rows for those
  problems. The
  embedding takes a first-order problem, and an unprovable image of one is
  an `unknown` row with the reason `incomplete` (`Searched::incomplete`),
  as `ordinary::decide` answers: mapped to `unprovable` it read a
  classical theorem the affine image cannot prove as a mismatch. The engine axis takes the methods too
  (`EngineChoice::{Auto, Linear, Ordinary}`): `embedding` (and a linear
  engine's name, which forces the image's engine) searches the image of
  the default translation as a linear row is searched, checking the
  read-back LJ derivation outside the time as its `checked`; `ljt` times
  `ljt::decide`, its own check inside, `nodes` and `work` its sequents,
  a derivation past the memory or work bound `unknown` with the reason
  `memory_limit` or `work_limit` (`derivation_limit` in files from
  before the derivation was bounded by memory alone), `fragment` `LJT`; `sat` times
  `sat::decide` in all three logics the same way (its derivation, clausal
  proof or model checked inside), `fragment` `SAT`, `nodes` its conflicts,
  `work` its calls and conflicts (the units of its work bound), the memo
  columns empty; `connection` times `connection::decide` (classical
  logic only, the others `refused`) with no bound on the active path,
  its derivation checked inside, `fragment` `connection`, `nodes` its
  extension steps, `work` its steps; `grounding` times
  `grounding::decide` in every logic (its clausal proof and structure
  checked inside), `fragment` `grounding`, `nodes` its ground atoms,
  `work` the solver's calls and conflicts, a sequent outside its classes
  `unknown`/`incomplete`; `table` and `tableau` (classical logic only, the
  others `refused`) time `ordinary::decide_within` with the method
  named, within `Limits::default()` (the command's bound of ten atoms on
  a table) and the run's memory bound, the tableau's derivation and
  either's countermodel checked inside, `nodes` the table's rows or the
  tableau's nodes, `work` the rows or the lines, a table past the bound
  `unknown` with the reason `too_many_atoms` (the tableau's `Tableau`
  needs the feature `interactive`, which the harness enables); `auto` times the
  library's whole default call (`ordinary::decide`, read-back and checks
  inside), so its rows compare with the other two by verdict, and by
  time only where that is said. A method on a linear problem, and LJT on
  classical logic, is `refused`. `src/ordinary.rs` is that child.
- `src/run.rs`: the parent (`run`) and the child (`one`). One child
  process per run: the child loads the problem, builds the forest (for
  `occurrences` and `multiplicity`), prints the line `loaded`, times
  `prove_within` alone with a deadline in its stop closure (a flag that a
  thread of its own raises at the limit, as the CLI's is: a clock read
  every 64 polls was seconds late on the large nets, where a poll comes
  many milliseconds after the last)
  and with the library's own check off (`Options::check(false)`), prints
  the 35-field tail of the CSV row (`TAIL`, whose fields are named by
  `HEADER` and set through `column(name)`, never by position) with the
  search's verdict, and for a
  proof checks it outside the timed part and prints the tail once more
  with `checked` and `check_ms`. The parent takes the last tail. It kills
  a child that has not said `loaded` within `--load-limit` seconds
  (`DEFAULT_LOAD_LIMIT`, 120) or that outlives its time limit by `--grace`
  seconds (by default a tenth of the limit and five) *counted from that
  line*, so a file of a hundred megabytes gets its whole limit for the
  search. A child that dies leaves its last tail with `checked` saying how
  (`failed: killed`, `failed: crash (status): <line>`): it died in the
  check, and the verdict it printed stands. One that dies before any tail
  gets the parent's row (`reason` `killed`, `killed while loading`, or
  `crash (status): <line>`, the line being the last of its error output
  that is not a `note:`, so a panic's message and not the hint about
  backtraces; the whole error output goes to the parent's standard error,
  which is the run's log).
- `src/summary.rs`: Markdown from CSV. A problem counts once per
  configuration (CSV file, family, and `configuration`: mode, requested
  engine, jobs, test period, in a file from before the portfolio was
  removed its `portfolio` column, and every option the row names that is
  not the default: bias, forward copies, memory limit, pool after; one
  function, which `compare` uses too): the first run's verdict, the
  median of the runs' times. A verdict after the time limit is decided
  (`Runs::decided`) but late (`Runs::late`) and not solved
  (`Runs::solved`), and has a column of its own; where an undecided run
  ended is one `Ending` (time, bound, depth, memory, index, wide, killed,
  crash, error) for both files; a table sums the engines' counters
  (`COUNTERS`) of the problems decided in time per configuration.
  `--strict` fails after the tables on a verdict against the known one,
  an `error` row, a crash or a kill, or no rows (`Runs::failed`), which
  is the `bench` flake check's test.
  `refused` rows (a forced engine that does not apply) are dropped.
  "Verdicts that disagree" lists every problem two configurations decide
  differently in one mode (or logic), late verdicts included, and
  `--strict` fails on one: the cross-check of two engines or methods on
  the same problems, which is a bug in one of them. The
  CSV file's name is part of the configuration's label, since each file
  of the baseline is one `run` with options of its own (a copy bound, a
  recursion limit, a longer time limit) that the columns alone do not
  tell apart.
- `src/compare.rs`: `summary --before DIR` (every file against the file
  of the same name in an earlier baseline, grouped by file, family and
  whole configuration) and `summary --against FILE` (every other file
  against one of the same baseline, keyed without the file's name and by
  the configuration's `base` alone, mode, engine, jobs and test period,
  since the files compared differ in an option): the verdicts that
  differ, how many problems decided alike on one thread differ in their
  counters (with `--counters` each of them: `summary --against
  bench/targets/ORACLE.csv bench/targets/LABEL.csv --counters` is the
  target set's check in one command), what the first decides and the
  second does not (and under `--against` the reverse too, so that a
  problem the reference decides and a change lost is named, not only
  counted) (with the outcomes of the files that have no
  counterpart beside it), a row per group (file, family, configuration)
  and the generated problems side by side. A verdict after the time
  limit counts as decided and late. `--before` given again (oldest
  first) prints every baseline side by side first ("Every baseline":
  per group of the last, the problems decided of those run, and every
  generated or listed problem, a column per baseline named by its
  directory), then the comparison with the last directory alone;
  `bench/tests/compare.rs` pins the side-by-side part.
  `bench/COMPARISON.md` is its output for the three baselines, with the
  passes under one bias against the default, under a summary written by
  hand. `--against` keys by mode, engine and threads, so the default
  pass (sixteen threads) has no counterpart in a one-thread file; its
  comparison with the copy-bound-3 pass is the summary's, by hand.
  `bench/tests/compare.rs` pins both modes' printed tables on a pair of
  three-row files (a verdict, a counter and a decision that differ), by
  running the binary: a change of what `summary` prints changes it.
- `problems/cyclic.txt`: sequents of cyclic MLL (chains, wide products,
  their exchanged and reversed forms, products of one or two atoms,
  random derivations of the cyclic calculus and their exchanged
  mutants), made by a script kept in the step's report; a file
  problem's sequent is parsed with its mode's order
  (`Sequent::parse_ordered`), so `--modes classical` runs the commutative
  engines on the same one-sided sequent.
- `problems/lambek.txt`: sequents of the Lambek calculus (chains of `\`
  and of `/`, products and their reversals, noun phrases with
  adjectives, products of `a \ a` beside a hypothesis in `lambek` and
  `lambek-star`, random derivations of `L` over two atoms and their
  exchanged mutants), made by a script kept in step 35's report, read in
  the cyclic order like `cyclic.txt`; `--modes classical` runs the
  commutative engines on the same one-sided sequent, and `--modes
  intuitionistic` cannot (the commutative reading has no `/`).
- `problems/slow-tests.txt`: problems of the engine reports' timing tables
  that no family generates (the Partition instances of the net engine's
  first table, the chain with a token over, the parallel cancellation
  case). `baseline.sh`: the command that takes a baseline into
  `results/DAY/` (`*.csv`, `starts.txt`, `RESULTS.md`) and copies its
  tables to `bench/RESULTS.md`. `targets.sh`: the target set of the
  focused engine's performance pass, into `targets/LABEL.csv` (below).
- `footprint.py`: the workspace's footprint as text tables, its header
  the commands. `wasm TWIGGY.csv` gives the web module's bytes by group,
  crate and deduxit module from twiggy's CSV of a module built again with
  its names (the package strips them; `wasm-opt -O3 -g` of the same
  build is within 0.3 % of the package's size once stripped); an item
  counts for the crate its name names first, so `core`'s generics
  instantiated for deduxit count as `core`'s. `timings REPORT.html…`
  gives each crate's summed unit time and share from `cargo build
  --timings` reports. Neither tool is in the devshell: `nix shell
  --inputs-from . nixpkgs#twiggy nixpkgs#brotli` takes them from the
  flake's nixpkgs. The figures of 0.2.0 are in step 47's report.

## Invariants

- **The CSV columns are the interface** (`run::HEADER`): `summary` reads
  them by name, and the committed `results/*/*.csv` are what a later change
  is compared with, so add columns at the end of the tail and never
  rename one (`bias` came after the first baseline: a file
  without it ran everything with `auto`, which is how `--resume` and
  `summary` read it; `forward_copies`, the last, came with the default
  bias that runs two searches on a sequent with exponentials: a file
  without it ran `auto` as the rarer-literal search alone, so `--resume`
  takes none of its rows as done). One column was taken out, between
  `jobs` and `test_period`: `portfolio`, with the option it recorded;
  the summaries read it where a file has it (`true` is part of the
  configuration's label), and `--resume` refuses a file whose header is
  not `HEADER`, since the rows it would append do not fit. Fields never contain commas (`clean` turns them into `;`),
  so the files are split on commas without quoting.
- **`verdict` and `reason`**: `proved`, `unprovable`, `unknown` (reasons
  `timeout`, `copy_bound`, `recursion_limit`, `memory_limit`,
  `index_limit`, `work_limit`, `unchecked`, each `Reason::name` but
  `stopped`, which is the harness's time limit and written `timeout`,
  `killed`, `killed while loading`, `crash …`; older files have `other`
  for a reason added since; `context_too_wide` is gone with its reason and only read in
  older files), `refused` (`EngineRefused`, `IntuitionisticMix`: the configuration does
  not apply)
  and `error` (every other `Error`, a parse failure, a missing reading;
  these are findings, not configurations). `checked` is `ok` or the
  checker's message for a proof of the roots, or `failed: …` with how the
  child died in the check; for an unprovable row it is `Disproof::check`'s
  answer (`run::refutation_checked`), `ok` for every refutation it
  verifies (all but `exhausted`, the one-sided counts and state
  equations included since step 51), `failed: …` for one that does not
  hold, empty for an exhausted search, so the ranking's "(checked)"
  covers refutations too; `check_ms` is the wall-clock time of the check
  alone.
- **`time_ms` is wall-clock time of the search alone** (`Instant` around
  `prove_within`): forest construction and pool start-up included, parsing,
  the proof check and process start excluded. `cpu_ms` is the process's
  CPU time over the same span (`clock_gettime(CLOCK_PROCESS_CPUTIME_ID)`
  through rustix, all threads, to the nanosecond; files up to the seventh
  baseline, 2026-12-05, read `/proc/self/stat` in 10 ms ticks), and `wait_ms` the
  time the calling thread was ready but waited for a CPU
  (`/proc/thread-self/schedstat`, nanoseconds): on a sequential run a
  `wait_ms` well above zero says another process slowed it down, which is
  how a run on a shared machine shows itself; on a parallel run the
  calling thread mostly sleeps and its wait says little. `nodes` on a
  parallel run is the sum over the threads.
- **CPU time and wall-clock time, everywhere** (the author,
  2026-12-05): every row records both, and its last column `limit_clock`
  (`run::limit_clock`) says which one its time limit counted: `cpu` on
  one thread, `wall` on more (their point is the wall time saved), for
  deduxit's engines and other provers alike (`runexec --timelimit` with
  twice the limit as `--walltimelimit` on one thread; a tool's own
  `--timeout`-like argument stays its own clock, since some plan their
  strategies by it). The child's `Clock` re-reads the CPU time at least
  every 20 ms; the parent's kill gives a one-thread child twice its limit
  plus the grace in wall time, so waiting for a CPU does not kill it.
  `late`, the growth series' ends and `plots.py`'s figures use the
  limit's clock (`run::measured_ms`, `summary::measured`,
  `plots.limited_ms`); `summary`, `compare` and `ranking` print CPU time
  (`summary::cpu_time`) with wall-clock columns, and a cell of a run on
  more threads adds `(wall …)`. A file without `limit_clock` (every one
  up to the seventh baseline, 2026-12-05) was limited in wall time and
  has `cpu_ms` in 10 ms ticks, so it reads as wall time throughout. The
  target sets' oracles ran under the wall-clock limit, so a row near its
  limit may decide on one side only, which `summary --against` lists.
- **`run --tools --stop-series`** (the fair comparison's, 2026-12-05):
  `Reference::series`/`problems::series_of` names a problem's series and
  size (a family's shape and index, `NAME+V.SSS.p` in ILTP and LLTP, an
  LLTP Petri net `MODEL_SIZE_FORMULA.p` under `petri-nets/MCC`);
  `run::by_series` puts each series together in order of size (the
  library lists `_10_` before `_5_`), the shard keeps a series whole, and
  `Ended::record_tool` ends a tool's series at a run past the limits but,
  for a library's series, not at a refusal. A resumed file rebuilds the
  ended series from its rows (`Ended::read_tools`), so the key must stay
  a function of the row's columns. `ranking` keeps the `skipped` rows as
  their own ending (`read_rows(files, true)`); `summary` drops them.
  `bench/comparison.sh` passes the flag on every pass, defaults to 60 s,
  and writes `starts.txt` with the throttling; TOOLS.md's "How the
  comparison is fair" is the rationale with its sources.
- **Timings mean something only from `baseline.sh`** on an otherwise idle
  machine: the sequential streams are pinned to performance cores with
  `taskset`, the parallel runs run alone. Four streams at once cost a
  stream 3–11 % against the same run alone (shared L3, heat), the same
  for every sequential row, which is why stage 3 takes its own one-thread
  rows. The kill at the limit plus the grace counts from
  the end of the child's load (before: from its start, parse included,
  so that a `killed` row of the first two baselines on a file of
  megabytes may be its parse): a `killed` row is a search that did not
  stop, `killed while loading` a load past `--load-limit`. The `bench` flake check runs the
  harness for its verdicts only, never for times, on every source (the
  families, the problem file, an LLTP and a `.spec` file), and fails
  through `summary --strict` on a mismatch, an error, a crash, a kill or
  no rows (an `error` row once passed it).
- **A mismatch is a verdict against the known one.** For a generated
  family it is a bug in an engine or in the family's construction; for an
  LLTP problem it may be the header (the intuitionistic headers of
  KLE013 and KLE065 of `KLE-cbn` and of SYN001 contradict their problems;
  see the step 14 report, and the count of such files below). Keep the families' claims derived
  from the combinatorial problem, never from an engine.
- **The LLTP library is not in the repository** (GPL-3.0): `nix build
  .#lltp -o bench/lltp` fetches it, `bench/lltp` is ignored.
- **`baseline.sh`** is meant to run as `bench/baseline.sh --arm
  --fresh` in the slot the machine is the benchmark's (`slot`, 20:00 to
  07:00, `--slot=HH:MM-HH:MM` for another). `--arm` sets two transient
  user timers: `deduxit-baseline.timer` starts the unit at the slot's
  start, or at once inside it, and `deduxit-baseline-stop.timer` stops
  it at the slot's end whatever its state (`ExecStopPost` then gives the
  cores back and starts again the user timers the unit stopped for the
  run, such as `obsidian-snapshot`, listed in
  `$XDG_RUNTIME_DIR/deduxit-baseline-timers`; the inhibitor dies with the
  unit). The timers do not survive a reboot or the end of the user's
  session manager: arm after the last reboot, and look at `systemctl
  --user list-timers` before leaving the machine. System timers and
  services need root: the author stops them. The unit waits for an
  idle machine (on mains, a load average of at most 1) until the slot's
  end minus `estimate` (4 h), then starts regardless and says so in
  `starts.txt`: a night not used is worse than rows marked as disturbed.
  `--detach` starts the unit at once and never stops it; since
  2026-10-17 the author has a baseline started detached as soon as it is
  ready, at any hour, and says when the machine is not free. With
  `--detach` the script checks neither the load nor the timers (the unit
  runs it with `--force`): look at `systemctl list-timers` first and have
  the author stop `nix-gc` and `nix-optimise` if they fall inside, and
  root the devshell (`nix develop --profile target/devshell-profile`)
  so that a collection cannot remove the unit's `PATH`. The third
  baseline took 2 h 58 min (stage 1 49 min, 2 40 min, 3 1 h 28 min, 4 a
  minute), where the estimate from the second's file times said 8 h 45
  min: an estimate from an earlier baseline's times is an upper bound
  once the engines decide what that baseline waited out. The unit,
  `deduxit-baseline`, runs the script with `--force` (40 GiB and no swap,
  `OOMPolicy=continue` so the kernel kills a runaway child alone, no core
  dumps, its own target directory `target/baseline`), because a session
  that dies takes its terminal's processes with it (a reviewer's scratch
  program once ran the machine out of memory and systemd failed the
  whole terminal scope, the baseline with it). Run by hand, the script
  refuses to start on battery, when the load average is above 1 or when
  a scheduled job other than the trivial ones is due within the estimate
  (`nix-gc` at midnight, `nix-optimise` before four, `obsidian-snapshot`
  at 23:00, backups), unless given `--force`; `--arm` names the jobs due
  in the slot instead. `--reference=DIR` names the baseline whose
  intuitionistic LLTP pass chooses the later stages' problems (the first,
  `results/2026-09-30`, by default; `ended` reads its columns by the
  header's names, since that file has the `portfolio` column today's
  lack) and `--reruns=FILE` stage 4's list (`bench/reruns.txt`); both
  are forwarded to the unit and written into `RESULTS.md`. The journal gets every stream's last progress
  line (with the harness's estimate of the time left), the load and the
  other processes using a CPU every ten minutes. Each process is capped
  at 12 GiB of address space (`prlimit`; 16 and 32 GiB in stage 4): the
  cap was sized for the checker's first implementation, which kept a
  bitset of the forest's width per proof node (7.6 GB at depth 16 of the
  `additive` family, about 130 GB at depth 18; the additive search itself
  stays under 0.1 GB since its memo has a cap), so that three such
  processes stayed within the unit's limit; the check now holds what its
  live states hold, under its own bound of 1 GiB. Loading is cheap by comparison: the library's largest
  file (103 MB, 30 million occurrences) loads in 16 s with 2 GB. The
  classical LLTP pass runs `--reverse` so that it does not load those
  files at the same time as the passes in order. Stage 1 has the
  intuitionistic library under each bias alone (`lltp-rarer`, `--bias
  rarer`; `lltp-forward`, `--bias factors --copies 30`) in a stream each,
  the families after the default intuitionistic pass and the engines
  after the classical one. ILTP's 274 problems end the two streams
  that finish first, with the settings of the runs that chose the
  defaults (`--copies none --timeout 2 --repeat 3 --repeat-under 1`):
  `iltp` (intuitionistic and minimal logic; embedding, LJT, SAT, the
  default) after `lltp-rarer`, `iltp-classical` (the embedding, SAT,
  the default, the table and the tableau) after `intuitionistic`, each
  about a quarter of an hour. The script refuses to start, arm or
  detach without `bench/lltp` and `bench/iltp`, whose runs would
  otherwise be error rows all night. The later stages take their LLTP problems
  (`ended`) from the first baseline's intuitionistic pass (`reference`,
  `results/2026-09-30/`), not from the night's own, so that every row has
  its counterpart; a later baseline keeps that reference.
- **`wait_ms` says nothing on a default run with exponentials.** The
  default runs its second search on a thread of its own, and while that
  search runs alone the calling thread wakes every millisecond to poll
  the caller's stop; pinned to one core, each wake-up queues behind the
  running search, and `wait_ms` counts it. The default LLTP passes of the
  second baseline show 11.5 % of their time as waits (5 191 problems
  `†`), the passes under one bias 0.07 % and 0.14 %. Read a night's
  disturbance off the rows with one search. The third baseline marks
  only 75 problems in all; why the default's waits went was not traced.
- **A `crash` row on a large net is the check of a proof the search
  found.** In the second baseline 76 runs crashed with `memory allocation
  … failed`. 58 of them are 14 Petri nets of tens of thousands of
  transitions with a firing sequence of one step (BART, TokenRing-40 and
  -50, Philosophers-10000, GPPP-1000-1000 and others; 14 per default
  pass and in the forward pass, 3 under `--bias rarer`, 13 in
  `lltp-recursion`), which the first baseline ended at the recursion or
  width limit within milliseconds. The search now proves each in 50 ms
  to 2 s within 250 MB (`deduxit prove --quiet --stats` on the sequent),
  and the child's check of the proof (in the checker's first
  implementation, `proofs::oracle` now, which kept what every node
  derives, on a sequent of 65 000 `!` clauses a list of that length per
  node) filled the 12 GiB in a few seconds: the
  row says `unknown` where the search's answer was `proved`. The others
  are the search's own memory: four Philosophers-10000 nets under the
  recursion limit of 16 384 (the counts of a split, per level of a deep
  recursion), `qbf/48#0`, whose memo grows for 290 s, and the largest
  SYJ files on a pool, as before; the focused engine forced onto
  `additive/16` crashed in both baselines (which of the two it is was
  not looked into). To tell which a crash is, run
  the row alone with core dumps on and read the trace (`coredumpctl
  info`), or the sequent through the command with `--quiet`.
- **Stage 4 reruns what more room lets finish**, from `bench/reruns.txt`
  (lines `FILE FAMILY/NAME`: the CSV file of the run that was killed or
  crashed, and the problem), into `FILE-generous.csv`, with `--grace`
  600 and 16 GiB on one thread and `--grace` 60 and 32 GiB on every
  core. The list is chosen from measurements, not from the rows: its
  header says how, and a later baseline reruns the same list so that the
  two compare. The grace lets a search that misses its stop run on, so
  a rerun's `time_ms` can exceed its limit many times over, and
  `summary` counts a verdict found that late as solved (two Petri nets
  proved after 21.6 s and 552 s under 5 s in the first baseline):
  compare these files by verdict, reason and time. `--only` matches
  `FAMILY/NAME`, which names one translation of an LLTP problem exactly
  (the three translations share file names).
- **The library is repaired in one byte**: the flake's `lltp` package
  turns the only tab in the library, in `ILL/ILLTP-SYJ-01/SYJ206+1.018.p`,
  into the closing parenthesis it replaced, so that every file of the
  library loads. Every header reads: 111 ILLTP-SYJ problems say
  `Unsolved` and have no expected verdict, and 28 files contradict their
  problems: the 25 of the first baseline (23 headers, and two more
  translations of one of them; see the step 14 report), and three that
  the second baseline's larger copy bounds refute (`lltp-copies-10`,
  `lltp-forward`): KLE069 in `KLE-01` and KLE078 and KLE086 in `KLE-cbn`,
  whose translated formulas have a classical countermodel (the
  translation lost a negation of the ILTP original).
- **Every baseline keeps a directory of its own**, `results/DAY/`, DAY
  the day it started, so that two baselines (before and after a
  performance pass) sit side by side. A run without `--fresh` resumes
  the latest directory that has no `RESULTS.md` (a baseline not
  finished): every `run` appends with `--resume` and skips the
  configurations its CSV file has, so the script run again on another
  night finishes a baseline the slot's end stopped. `--fresh` deletes
  the day's directory only. Every start appends a line to `starts.txt`:
  the time, the commit the binary is built from (`@-`, and the files `@`
  changes outside the results, read with `--ignore-working-copy` since a
  snapshot from the unit would sign a commit), the load and whether the
  start was forced. The finished run writes `RESULTS.md` into the
  directory, its header listing those lines, and copies it to
  `bench/RESULTS.md`, which is always the latest baseline's. Two
  baselines compare only under the same script, slot and settings, and a
  resumed one only if every start measured the same engines: the first
  baseline's second start names a later commit, which differs from the
  first in `plan/` and in the harness's kill and filter alone (`core/`,
  `cli/`, the Cargo files and the toolchain are identical).
- **The machine** (an Intel Core Ultra X9 388H laptop, host `wired`, its
  configuration in the author's system flake): 16 physical cores and no
  SMT, of three kinds: CPUs 0–3 performance cores (5.1 GHz, own L2),
  4–11 efficiency cores (4.0 GHz, two clusters of four sharing an L2),
  12–15 low-power efficiency cores (3.7 GHz, shared L2 and no share of
  the L3). The sequential streams are pinned to 0–3; "every core" in the
  parallel stage includes the slow low-power ones; on the families that
  scale, speedups still grew from eight threads to sixteen in the first
  baseline (the unsolvable 3-Partition 6.0× to 7.8×, the net engine's
  Partition table 6.3–7.0× to 11.8–13.6×). It throttles thermally under
  long loads (the package counter is recorded per run and in the
  journal; 11 283 s of throttling over the first baseline's 9 h 21 min,
  most of it in the all-core stage), turbo stays on (off, the night would not fit),
  TLP's power profile is `performance` on mains. A detached run would
  keep the user's other slices (`app.slice`, `session.slice`,
  `background.slice`) on `--others` (CPUs 4–15) for its whole duration
  and give them back in the unit's `ExecStopPost` (`baseline.sh
  --unshield`), since a stopped unit's processes can be killed before a
  trap of theirs runs; but a slice's or unit's `AllowedCPUs` needs the
  cpuset controller, which is not delegated to the user's systemd here
  (`user@1000.service/cgroup.controllers` is `cpu io memory pids`, and
  `systemd-run --user --scope -p AllowedCPUs=4-5 nproc` prints 16), so
  no baseline's slices were ever kept off: the script now shields only
  where the controller exists and RESULTS.md says which. `--cpus`
  confines a run by its affinity (`taskset -cp` on the script, which
  every child inherits), the one mechanism that works here; the fourth
  baseline's `--cpus=2-9` was a unit's `AllowedCPUs` and did nothing, its
  parallel stage ran 16 threads over the whole machine beside other
  work, and its RESULTS.md says so. It holds a
  `sleep:idle:handle-lid-switch` inhibitor (logind suspends on a closed
  lid even on mains here, the idle manager on battery) and refuses to
  start on battery. The system's own services and kernel threads it
  cannot move; `sudo systemctl set-property --runtime system.slice
  AllowedCPUs=4-15` (and `init.scope`) does, until `AllowedCPUs=` or a
  reboot. The summary marks with `†` a sequential problem whose run
  waited for a CPU for over 1 % of its time.
- **Scratch programs next to a running baseline** (a reviewer's checker, an
  exploratory run) go in a scope of their own, `systemd-run --user
  --scope -p MemoryMax=8G -p MemorySwapMax=0 taskset -c 4-15 …`, off the
  performance cores the sequential streams are pinned to, and nothing
  heavy runs during the parallel stage.

## The target set

- **`bench/targets.sh LABEL`** runs what the focused engine's performance
  pass is judged on into `bench/targets/LABEL.csv` (outside
  `bench/results`, which a baseline's `--fresh` deletes): the families
  the first baseline showed it losing on at the sizes named in the script
  (3-Partition, Partition, QBF, Mix, the Petri-net counters in both
  modes, `growing`, `chain`, the wide sequents), the problem file, and a
  fixed sample of 113 intuitionistic LLTP problems listed by name: 24
  each of those the first baseline's pass ended at the time limit, the
  copy bound, the recursion limit and the width limit (every 35th to
  41st by name of those with at most 200 000 occurrences), 13 Petri nets
  whose search missed its stop there (25 s of grace), and 4 under a
  recursion limit of 16 384 (two proved long after their limit, one
  whose arena outgrew the memory, one killed; 55 s of grace). 165 runs
  with 300 s for a family or file problem and 5 s for an LLTP one, runs
  under 10 s three times.
- **It runs by day**: two streams, each pinned to a performance core
  (`cores`, 2 and 3), as the user unit `deduxit-targets` with 8 GiB and no
  swap for all of it and 6 GiB of address space per process, on a copy of
  the binary (`target/targets/LABEL/`), so that builds meanwhile do not
  touch it. About 35 minutes at the engines of the first baseline, about
  20 after the pass (Mix at ten and eleven pairs was most of it), and 14 s
  at 0.2.0 (`45d`, `47`), since the Horn engine and the inverse method
  decide the rows that took minutes. The
  streams write `LABEL.1.csv` and `LABEL.2.csv`, which a second start
  resumes, and the script joins them at the end.
- **What compares**: the counters first. On one thread `nodes`, `splits`,
  `memo_hits` and `memo_entries` of a decided run are a function of the
  input and the engine, on any machine under any load; `before.csv`
  reproduces the first baseline's on every row both decide. `cpu_ms`
  second, where `wait_ms` is small; `time_ms` is reported and not argued
  from. A run that ends at a limit has counters that depend on when the
  limit fell. `splits` changed its meaning with the pass: steps of the
  split searches (a member assigned and the counts tested) and forced
  splits, where it was submasks enumerated.
- **The labels** of the pass are committed, the first four: `before` (the engines
  of the first baseline), `after-search` (after the changes to what the
  engine searches), `after` (after the changes to what a unit of
  search costs, which leave the counters of every decided row as they
  were) and `after-bias` (the default bias running both searches on a
  sequent with exponentials: the rows without exponentials have the
  counters of `after`, those with them the sum over the turns of both
  searches); `bench/TARGETS.md` has the table. **The oracle now is
  `47.csv`**, the measurement of 0.2.0 (`bench/TARGETS.md`, "Since
  then", says how it descends from these and from `after-efficiency`,
  the oracle before it): a later change that must not alter the search
  runs the script under a label of its own and compares with it, by
  `deduxit-bench summary --against bench/targets/47.csv
  bench/targets/LABEL.csv --counters` (the script names no `--bias`, so
  its runs take the default); trial labels `scratch-*` are ignored by
  jj. `baseline-2026-10-02`
  is the set-up check of the second baseline: the engine it measured
  reproduces every decided row of `after-bias.csv`. `after-check` is the
  first label with the column `check_ms` (the rewritten checker, and the
  search checking every proof unless the harness switches that off):
  the same counters again, and the check at 0.3 % of the search time
  over the proved runs. `after-limits` is the first without the
  `portfolio` column (the polls inside forced chains and the set-up,
  the cursors of a chain's lookups, the copies ranked in one pass): the
  same counters again. `after-memory` is the first with the column
  `memory_limit` (the search under a bound of one gibibyte, the memo as
  records in chunks, the kept arena collected): the 99 decided rows
  have the counters of `after-limits`, and the rows over a second are 8
  to 18 % faster (`mix` at 10: 151 s before, 125 s). `after-defaults`
  is the first with `copies_reached` and `pool_after`, and its LLTP runs
  name `--copies 3` (the command's default deepening, the refutation
  computed after a search that refutes): the 99 decided rows have the
  counters of `after-memory`, the 66 undecided ones their reasons, and
  the decided rows' CPU time is 2.1 % above, by day. `after-horn` is the first with
  the Horn engine as the default for Horn programs with `!`: 109 runs
  moved to it (the counters, the unreachable counter, the sampled nets,
  of which 85 are decided where `after-panels` decided 53, in 28 s of
  CPU against 197), and the 154 that kept their engine have every
  counter of their 116 decided rows equal to `after-panels`; the labels
  after it are in `bench/TARGETS.md`, the last, `47`, the oracle.
- **`bench/net-targets.sh LABEL`** is the net engine's set, which the
  focused engine's nearly leaves out (it forces no engine, and the
  dispatch sends one of its problems, `partition-table/1-1`, to the net
  engine): the problems of the second
  baseline's `engines` and `period-N` passes that the net engine decided
  within their minute, under the same test periods, forced onto the net
  engine on one thread, one stream on core 2, about five minutes when it
  was made and 9 s at 0.2.0, into
  `bench/targets/net-LABEL.csv` (`net-LABEL.part.csv` while it runs,
  ignored by jj). What compares is `verdict`, `links` and `tests` of the
  decided rows, a function of the input on one thread; a change that
  must not alter the net search runs it and compares with the oracle,
  `net-47.csv` (0.2.0, equal in these columns to `net-after-prunes.csv`,
  the symmetry breaks and the balance prune; before them `net-after-efficiency.csv`, equal to
  `net-after-retype.csv`, taken at the retype of `ProofStructure` over
  vertices). The Partition
  encodings of the problem file are copied out by exact name, since
  `--only` matches substrings and `1-1` is part of `1-1-1-1-1-7`, which
  the net engine does not decide.
- **`bench/connection-targets.sh LABEL`** pins ordinary logic's two
  connection provers (`bench/TARGETS.md`, "The connection provers'
  pin"): the 1 312 ILTP problems of `bench/problems/connection.txt`
  (`LOGIC PATH`, each decided within a second at a limit of five), one
  stream per core of `CORES` (by default 2 and 3), into
  `bench/targets/connection-LABEL.csv`. The oracle is
  `connection-87a.csv`; `summary --against … --counters` compares
  `nodes` and `work`. A propositional problem of `bench/iltp` that
  `bench/iltp-first-order` also holds is listed once: a file given by
  path has no family, so two of one name would be one key.
- **`--counters` compares `work`, `unifications` and `bindings` only
  where both rows have them** (`compare::WHERE_BOTH`): files from before
  those columns have them empty. On every decided row of `86.csv`,
  `87a-base.csv` and `net-*` they agree, so the target sets lose
  nothing.

## The comparison of tools

- **`run --tools NAMES`** (`src/tools.rs`) runs every problem listed with
  each tool of `DRIVERS` instead of an engine in a child: `deduxit` (the
  command, `--deterministic`), `deduxit-default` (the command as a user
  runs it), and the other provers (`maude-ill`, `maude-cll`,
  `click-and-collect`, `llprover-cll`, `llprover-ill`, `lintap`,
  `linearone`, `sympli`, `lolli`, `apll-ll`, `apll-ill`, and for
  ordinary logic `intuit` and `intuitr`). A `Driver` is the tool's name, its
  program on the path, `covers(fragment, mode)`, its input (deduxit reads
  an LLTP or `.spec` file itself and the rest as the sequent's JSON;
  every other tool a file its translator writes), its arguments, its
  verdict reader, its `jobs` column and whether it checks its proofs. A
  new prover is an entry there, a translator in `src/translate.rs` and a
  derivation in `modules/_provers/` (`flake.md`).
- **TPTP problems run with the tools too** (`--tptp` beside `--tools`):
  each in every logic of `--logics`, the `mode` column holding the
  logic, with the drivers whose `ordinary` part (`tools::Ordinary`: the
  logics it decides, its arguments, its reader) decides that logic; the
  others' rows are `refused`/`fragment`. Every such tool reads the ILTP
  file as it is (`one_ordinary`): deduxit's two columns (`prove
  --input-format tptp --logic L`, read by `deduxit_answer`: the exit
  status and the JSON's `engine` and `reason.kind`, no refutation to
  check, a proof `ok` since the command checks every derivation), and
  intuit and intuitR in intuitionistic logic (`intuit_read`: `+++
  RESULT: Valid` or `CounterSatisfiable`, anything else an error named by
  the last line; neither has a time limit of its own, so runexec ends
  them, at its wall-time limit (the limit plus `GRACE`, rounded up) and
  about a second more: 3 s at `--timeout 1`). The expected verdict is
  `ordinary::expected`'s, as the child's. intuit and intuitR have no
  linear part: `covers` is `nothing`, and their linear fields are never
  called. The ranking files the rows as the group "ILTP (ordinary
  logic)". `bench/comparison.sh` runs ILTP as its third pass (below).
- **Every run is measured by BenchExec's `runexec`** (`--no-container`,
  a wall-time limit of the time limit and a second, the memory limit as
  the cgroup's): `time_ms` is its wall time of the whole process (start,
  parse and, for deduxit, the proof's check included), `cpu_ms` its CPU
  time with children, `peak_bytes` the cgroup's peak, `translate_ms` the
  harness's translation, outside the measured run. Its cgroup comes from
  the user's systemd; the cpuset controller is not delegated here, so
  the streams are pinned with `taskset` and `runexec --cores` is not used.
  A run past its limit is `unknown`/`timeout`; one the cgroup ended for
  memory `unknown`/`out_of_memory`, deduxit's included (its account leaves
  out the proof of a `&` search closed by `⊤`, which can be exponential,
  and until 2026-10-17 left out the input, which gave the night's three
  such rows; deduxit gets the cgroup's bound as its own, which now counts it).
- **Each tool in its own documented configuration**: APLL's backward
  search under its default bound 3 (`-` is `unknown`/`bound`), the Maude prover's
  ILL search under the copy bound 5 of its own LLTP script (a `false`
  with `!` is `unknown`/`copy_bound`), llprover's default threshold 5 (a
  failure with `!` or `?` is `unknown`/`threshold`), lolli's depth 100 (it
  never refutes: `unknown`/`depth`), linTAP's exponential limit raised
  without end, Click & coLLecT's limit of CPU time set to the run's
  (patched from its fixed 3 s). A problem outside a tool's fragment or
  mode is a row with verdict `refused`, reason `fragment`, not run; a
  translation that cannot be written (linTAP and any `!`, lolli
  and a sequent longer than an argument) is `refused` with the reason.
  SWI-Prolog caps its stacks at 1 GiB unless told otherwise, so the
  three Prolog provers' commands take the run's memory limit as their
  `--stack-limit`, and a stack overflow reads as `out_of_memory`, not an
  error. A translator never panics on what a reader can return (the
  empty sequent is `0.` for linTAP, `[] --> []` for llprover): it runs
  in the parent, and a panic there ends the whole run and every resume.
- **Otten's connection provers** (`cop` in `tools.rs`: `leancop`,
  `nanocop` classical, `nanocopi`, `ileancop` intuitionistic) read a
  TPTP problem of ordinary logic as it is and nothing of linear logic
  (`covers: nothing`, an `Ordinary` part). Their command is `NAME FILE
  SECONDS BYTES`, the driver `modules/_provers/cop.pl`, whose last line
  `verdict(theorem|non-theorem|timeout)` is the answer (`cop_read`); a
  stack overflow is `memory_limit`. The driver runs each release
  script's strategies with its shares in one process: the scripts' own
  `ps` loop answered nothing before a second. Their wrapper sets `TPTP`
  to the library's root, two directories above the problem's real path,
  so a problem's includes resolve wherever the file is linked from.
  They decide equality (axioms added), as deduxit does since it reads
  `=`; the comparison of 2026-11-21 ran before that and left those
  problems out, so a comparison with equality is a run of its own.
  107 of ILTP's
  940 first-order problems without equality hold Latin-1 in comments,
  which deduxit reads as they are (the run of 2026-11-21 gave every tool
  those files converted, since the command refused them then).
- **The columns** `tool`, `tool_version` (from the flake's record,
  `DEDUXIT_COMPARISON_TOOLS`), `translate_ms`, `peak_bytes` and `raw` (the
  tool's last line of output) came at the end of `HEADER`; `run` without
  `--tools` leaves them empty. `--resume` of a tools file keys on source,
  family, problem, mode and tool. `run --tools` writes `NAME.env.json`
  beside its CSV: the command line, the limits, every tool's version and
  source, `DEDUXIT_COMMIT`, the processor, the CPUs it may use, the
  memory and the kernel.
- **First-order sequents go to deduxit and LinearOne alone**: every
  other driver's `covers` asks `propositional(fragment)`, since their
  translators write an atom by its index, which would drop a first-order
  atom's arguments (a ground first-order sequent has no quantifier bit
  and runs everywhere, its atoms distinct by index). LinearOne's
  translator writes `at(p<symbol>, [terms])`, `f<symbol>(…)`,
  `forall(X<n>, A)` and `exists(X<n>, A)` with one Prolog variable per
  binder of the whole problem (the driver reads it as one term, whose
  variables of one name are one). Our driver (`modules/_provers/
  linearone.pl`) prints the verdict and the time alone: printing the
  proof's λ-term failed in SWI-Prolog at 256 formulas
  (`portray_nesting`), an error row for a proof LinearOne had found.
  The verdicts against deduxit's on the first-order families are in
  `comparison/first-order/` (not a timed run: core 2 of a machine in
  use); `run --tools` ignores `--repeat`, so a timed comparison is one
  run per problem, as `comparison.sh` makes.
- **`--shard K/N`** takes every N-th problem from the K-th, after
  `--only`; `shards_partition_the_problems_in_order` pins that the shards
  partition the list. `bench/comparison.sh` splits a job's shard `k/n`
  into `count` streams as shards `i·n + k` of `count·n`, which together
  are the job's shard whatever the count, so the sequential streams and
  the default's take the same problems.
- **`deduxit-bench ranking FILES`** (`src/ranking.rs`) is the comparison's
  Markdown: problems solved within the limit per tool, how the rest
  ended, per group (LLTP intuitionistic, its Petri nets, classical,
  qcover, families), deduxit against each tool on the problems both
  cover with what the other alone solves, translation and peak memory,
  every answer that came after the limit and before the kill (a second
  later, so it shows only what a slightly longer limit would add),
  and every contradiction (a proof against a refutation, or a verdict
  against the known one), each verdict marked checked or not.
  **What counts as wrong** (`judge`): a refutation of a problem some
  tool proved with a checked proof, or a verdict on a generated problem
  against its verdict by construction; a wrong verdict is never solved.
  A verdict that only contradicts an LLTP header counts as solved and in
  its own column, `against the header`: about thirty of the library's
  headers are wrong, and the first night's run had Sympli refute 15
  Theorem-marked files that have classical countermodels. `bench/plots.py`
  judges the same way, so the figures count what the tables count.
  `tools_ranked_and_contradictions_listed` pins it on a planted
  disagreement. `bench/plots.py` draws the cactus and scatter figures
  from the CSV by column names (`plots.py comparison`).
- **Click & coLLecT's and APLL's wrong refutations are one overflow,
  not the translation** (probed by hand on 2026-11-03): both count a
  focused `⊗`'s context splits (in APLL's ILL search also a left `⊸`'s)
  down from `fast_exp_2 (List.length gamma) - 1`, which OCaml's 63-bit
  `int` makes −1 from 63 formulas beside the connective, so the rule gets no premise and the search reports a
  refutation. Any problem whose context reaches 64 formulas after the
  invertible rules can draw one (`wide-m*` from 63 pairs, `partition-yes`
  from 24, Petri nets with 63 tokens); the judge already counts each as
  wrong. A hand-written `⊢ p ⊗ ⋯ ⊗ p, p⊥, …` of 63 factors reproduces
  it; the manual's `results/provers-2026-11-03.md` has the probe.
- **deduxit's comparison driver reads its outcome as JSON**
  (`deduxit_arguments` passes `--format json --quiet`, `deduxit_read`):
  the engine and an unknown verdict's reason come from the outcome's
  keys (`stopped` written `timeout`), and an unprovable outcome is read
  back as its disproof and checked (`tools::refutation_checked`, the
  harness's `run::refutation_checked`), so the `checked` column credits
  deduxit's checked refutations as it does its proofs. The JSON of a
  proof holds its nodes, which the timed run now serialises (small
  beside the proof check it already includes); a comparison before
  step 51 printed the verdict line only.
- **deduxit in the comparison gets no copy bound** (`deduxit_arguments`
  passes the sequent, `--timeout`, `--memory-limit` and the output
  format alone), like
  every other tool, so a family whose engines' rows rest on its stated
  copy bound (`chain-fo`) decides less here; its `--memory-limit` is the
  cgroup's 4 GiB, which the cgroup can reach before deduxit's account
  does (`wide-m1` at 8 192).
- **`bench/plots.py` draws every figure of the manual too**, from the
  rows alone, in the light or the dark scheme (`--theme`, the manual's
  surfaces and the categorical slots in their fixed order, a marker per
  series): `comparison` (the cactus and scatter plots of `run --tools`
  rows), `families` (a baseline's `families.csv` and `engines.csv`:
  time against size, small multiples, a line per engine, an engine's
  colour the same in every figure, `ENGINES`) and `growth` (`run
  --tools` rows on families: time against size per shape, a line per
  tool). A size's time is the median of its problems', a problem solved
  when most of its runs solved it; a size not decided is a hollow marker
  on the limit's line; a refused row is no point. `docs/figures.sh` is
  the one list of the manual's figures, each results chapter's in a
  directory named like the chapter; the manual's build draws them, so a
  new run's figures are a line there and a chapter under
  `docs/src/results/` named by its date, the earlier chapters left as
  they are. The comparison's own `figures/` (`comparison.sh`) stay light
  only.
- **The growing sets** (`run --growing`, `src/growth.rs`): every family
  with a `growth` list at those sizes. A configuration's series (family,
  index, mode, engine requested, jobs; for a tool family, index, mode,
  tool) ends at a run refused, unknown at `timeout`, `killed`,
  `memory_limit`, `out_of_memory` or a crash, or decided at or past the
  limit; its larger sizes are written as rows of verdict `skipped`,
  reason `past the limit at size N`, with the configuration's columns
  filled, which `summary::read_all` drops (so no table counts one, as a
  timeout or at all) and `plots.py` draws as a cross above the limit. A
  run at a bound of the search's own (copies, recursion, witness depth)
  ends nothing: an unprovable shape searched to a bound ends there at
  every size, fast. `--resume` rebuilds the ends from the file
  (`Ended::read`); under `--growing`, `--shard` takes whole shapes
  (`Shard::of_groups`), since a series split across shards would not see
  its end. The order of the sizes matters: `--reverse` defeats the skip.
- **`--memo-limit N`** is a configuration axis (column `memo_limit`,
  the last; 0 is no memo; empty in an older file, read as the default),
  in the resume key and the summary's label (`memo off`), so that a claim
  about the memo has its comparison line. The resumption of a clause's
  answers at first order has no switch, so no figure shows its gain.
- **`bench/growing.sh`** is the nights' run of the growing sets:
  `engines-K.csv` (the default and every engine forced, a stream per
  core, split by shape), `memo-off.csv` (`chain`, `reach-fo`),
  `deepening.csv` (`chain`, `--copies none`), `pool.csv` (`witness-fo`,
  `--jobs all` on `--pool-cores`, run alone after the streams). Each
  comparison pass is the mechanism a claim names switched off;
  `plots.py growth` draws it dashed in its engine's colour. The other
  provers: `bench/comparison.sh --growing` (whole shapes per stream;
  `--quick` the first two sizes of each set, read from `deduxit-bench
  families`). `plots.py growth` writes `growth.txt` beside `growth.svg` (a Markdown table the chapter includes with mdBook's `{{#include}}`; not `.md`, which the manual's test would take for an unlisted chapter after a local `manual`):
  per line the sizes solved over 1 ms (`FLOOR`) and the better fit by
  least squares in the logarithm of the time, `n^d` or `b^n`, or "fewer
  than 3 sizes" where too few are over the floor.
- **Rerunning a few published rows** (done once, on the author's word,
  for the default's six runs of `SYJ206+1.020` and `SYJ212+1.020`,
  2026-10-17): `run --tools TOOL --lltp FILE…` with the comparison's
  limits and cores and `PATH` and `DEDUXIT_COMPARISON_TOOLS` from
  `.#comparison`, as `comparison.sh` sets them; a file given alone has
  an empty `family`, so it is set (`ILL/ILLTP-SYJ-01`) before the rows
  replace theirs in `runs.csv` by family, problem and tool; then
  `ranking` again, and the run's `env.json` beside the others
  (`default-rerun.env.json`). `plots.py`'s SVGs drawn before 2026-10-31
  differ in every file at every drawing (matplotlib's ids; `svg.hashsalt`
  fixes them since), and a run not solved is drawn at the
  limit whatever ended it, so the figures are drawn again only when a
  solved verdict or its time changed.
- **`bench/comparison.sh`** is the one script of the published numbers
  and of the CI job (`.github/workflows/comparison.yml`): it builds
  `.#comparison`, `.#lltp`, `.#qcover`, `.#iltp` and
  `.#iltp-first-order`, runs the streams (`--cores`, one sequential
  stream per core; `--default-cores`, CPU lists by `/`), joins
  `runs.csv`, writes `ranking.md` and `figures/`. Each stream runs three
  passes, the small sets (CLL, qcover, the families), the intuitionistic
  library, whose Petri nets sort last, so that a night cut short leaves
  Petri nets for the next, and ILTP's propositional and first-order
  problems in classical and intuitionistic logic (`iltp`, none under
  `--growing`) with the tools of ordinary logic (`ordinary`: deduxit,
  intuit, intuitR and the four connection provers; the default's stream
  with `deduxit-default`), `$TPTP` set to the first-order package by
  TPTP's convention (every tool finds the includes above a problem
  without it);
  intuit and intuitR are refused a first-order problem for their
  fragment (`Ordinary::first_order`), where they answered a parse error
  (the dry run's finding). The runs of 2026-11-14 and 75d's were made
  by hand before it. On the author's
  machine it runs in the night slot as a user unit, the sequential
  streams on 6–11 and the default on 12–15.

## The journeys and the ratchet

- **`src/journeys/`** holds the journeys: small runs of the hot paths,
  each preparing its input and then doing the work it measures inside
  `measured`, which callgrind's `--toggle-collect=*journeys::measured*`
  counts alone. `deduxit-bench journeys` lists them, `journey NAME` runs
  one, `journey NAME --repeat N` prints the measured part's wall-clock
  time of each run. `mod.rs` has the list and the first twenty
  (searches of the target set's rows and of each engine, the five
  readers, the checker, a derivation, the three text renderers, a batch,
  ordinary logic through the embedding); `ordinary_logic.rs` ordinary
  logic's own engines (the SAT method in classical and intuitionistic
  logic, LJT, both connection provers, propositional and first-order
  resolution, the finite and the Kripke model search) and its session;
  `linear_logic.rs` a first-order search, the inverse method, the check
  of a saturated refutation, cut elimination, the linear session and a
  first-order session's `∀` and `∃` steps (`session-linear-first-order`,
  added in 87d3a to measure the session's shown table);
  `other_suites.rs` the modal tableau, lambda-terms (check, reduce,
  inhabit), a session in natural deduction, a rule file's checker and a
  workspace run (the harness depends on `protocol` for it). The modal
  suite and lambda-terms have no session of their own. `race-set-up`
  (in `mod.rs`) is the race's set-up alone: `chain/24576` in
  intuitionistic mode on four threads, the pool never added and the stop
  true at the first poll, which a forest past `SET_UP_POLL` asks before
  any engine runs; it fails unless the verdict is `Unknown(Stopped)`.
  `refute-classical` (in `mod.rs`) is the classical refuter: 176
  triples `?(l ⊗ l ⊗ l)` over 44 atoms from a fixed generator (seed 5),
  the search at copy bound 1, refuted by an assignment (a random 3-SAT
  instance the refuter without propagation decided within its bound,
  at 219.6 million instructions).
- **A session journey is one driver**: on each open goal, the candidates
  at every formula, the first that applies and is invertible taken
  (`is_invertible`), else the goal closed by the search; it ends because
  invertible steps make lighter goals. The rule files have no
  `is_invertible`: `session-rules` takes `→I` and `∧I` by name. Closing
  searches pass `deterministic()` (one thread, the rarer literal's
  search alone).
- **Each journey's size was chosen for its count**: a few million to
  sixty million instructions, so that the ratchet's time stays about
  what it was. `workspace-run` decides in intuitionistic logic, since
  the classical default's evidence search through the embedding was 98 %
  of its count in classical logic, and propositional resolution names a
  bound of 20 000 clauses, past its default, for four pigeons.
- **`batch-families` batches the propositional families' smallest
  instances**: the first-order families (`is_first_order`) are left out,
  so that adding them kept the journey's input, and its ceiling, what
  they were; `search-chain-fo-32` is the first-order search.
- **Every journey is deterministic**: one thread, and the rarer
  literal's search alone where the sequent has exponentials, since the
  default bias runs two searches in turns whose waiting thread wakes on
  a clock. Until 87d2 two counts moved between runs of one build, by tens
  of instructions (`ordinary-resolution-first-order` by up to 174,
  `modal-tableau` by 41), since std's `HashMap` and `HashSet` were seeded
  per process; every table of the library now takes the crate's hasher,
  with its fixed seed (`core/clippy.toml`'s `disallowed-types` keeps it
  so). A journey fails when its search stops deciding, so that a
  count never silently measures something else. The net engine's two
  journeys (`search-wide-m2-256`, `check-wide-m1-2048`, whose proof it
  finds) force it, since the dispatch gives it only what the focused
  engines stop on; with the default they would measure the focused
  engine. Its inputs are
  generated or in the tree (the LLTP library stays out: it is GPL and
  1.1 GB).
- **`src/ratchet.rs`** counts each journey under callgrind (`valgrind`
  on the path or `VALGRIND`) and compares it with `bench/ceilings.csv`
  (`journey,instructions,blocks`).
  `ratchet --check` fails where either count is above its ceiling by
  more than `TOLERANCE` (2 %) or has none; `ratchet --lower` writes
  every count that went down and never raises one: a raise is an edit of
  the file in a commit that says why. `--keep DIR` keeps callgrind's
  files for `callgrind_annotate`. The devshell's `ratchet` runs it on
  four journeys at a time; the flake's `ratchet` check runs `--check`.
- **The blocks are how often the allocator was entered** inside the
  measured part (`ALLOCATORS`: `malloc`, `calloc`, `realloc` and the
  aligned ones): callgrind runs with `--dump-instr=yes`, and a function's
  block is counted at its lowest address, its first instruction. They
  are the blocks DHAT counts, of the measured part alone: DHAT's
  profile of `read-text` and `workspace-run` filtered to the stacks
  through `journeys::measured` gives 4 188 and 4 214, the ratchet's
  counts. DHAT's own tables (`plan/audit/stage0.sh dhat`) are of the
  whole process, so a journey's input weighs in them (51 % of
  `search-additive-14`'s blocks, the family's generator; F-2c-12),
  never in a ceiling. Two ways that failed: a global allocator that
  counts (the workspace forbids `unsafe`, and it would have added
  instructions to every count), and the `calls=` lines into the
  allocator, which depend on how a build reaches it (an inlined
  `__rust_alloc`, tail jumps): they counted twice the blocks on
  `read-text` and differed by 487 between two builds of
  `workspace-run` whose allocator ran alike. Entries are the same in
  every build.
- **Beside each count, the misses of a fixed cache model**
  (`--cache-sim=yes` with `CACHES`, a performance core of the author's
  machine: L1 instructions 64 KiB, L1 data 48 KiB, the last level 18 MiB
  as 18 ways; named, so that CI counts the same misses as the laptop),
  the first level's and the last's, against `bench/misses.csv`, which
  `ratchet --record-misses` writes (from the shell's build). They never
  fail a run: a journey whose misses moved by more than `MISS_NOTICE`
  (5 %) and `MISS_FLOOR` (10 000) is named after the table, a question
  for its time pinned to one core before and after. Why not a gate: the
  two builds' layouts move a journey's misses by up to 9 % where they are
  few, and the allocator's paths move with any binary (three raises of
  `render-svg`'s ceiling in a week, read-json's count 1 % up when only
  the harness changed). Why at all (the author's question of
  2026-10-22): instructions are blind to the caches, and the search's
  memo tables and bitsets are where those matter. The simulation doubles callgrind's
  time (the whole set about two minutes on two cores). Re-record after a
  change that moves them on purpose, in its commit.
- **What a move means**: a count or a miss moved by a toolchain, the
  allocator or a binary's layout, with the code the same per function
  (`callgrind_annotate` on both files), is a question for the journey's
  time pinned to one core, never a regression by itself; the baselines'
  wall time on an idle machine is what decides speed.
- **The shell's build and the flake's count apart**: the same sources
  built in the sandbox count about 1 % more on `render-latex` and
  `render-svg` (1.0 % and 1.0 % at `kmxoxyxv`, where the sandbox's were
  past the tolerance before their ceilings were raised) and under 0.1 %
  elsewhere, and the environment of a run changes nothing. The
  committed ceilings are the larger of the two builds' counts; a
  before-and-after comparison takes both counts from one build.
- **Counts are trusted where they track time**:
  `bench/counts-against-time.py` times every journey for builds at
  opt-level 1, 2 and 3 on one pinned core (its header has the commands),
  and `bench/counts-against-time/DAY*` keeps a run's rows and counts. On
  every run so far, loaded or quiet, a drop of a fifth or more in count
  was a drop in time on every journey; a few percent ordered count and
  time differently on four (`search-additive-14`, the derivation and the
  two renderers, whose rounds spread), and the checker's two journeys
  ran faster at another build with about the same count: a change
  claimed to save a few percent is shown by pinned time beside the
  count.

- **Pinned time of two builds** (`bench/pinned-time.py`): `run BASE LIFT
  RUNS.csv` takes every row of its list five times with both binaries
  at once, BASE on core 2 and LIFT on core 3 for the first half of the
  runs and swapped for the second, each run a process of its own (a
  journey's measured part, or a `run` row's `cpu_ms`), appending each
  run to RUNS.csv so that a second start resumes; `summary` writes the
  medians, spreads and ratios by row and summed by group, with `#` lines
  naming the builds and the load. It runs as a user unit under the
  machine's lock (`systemd-run --user --unit=NAME --collect --same-dir
  -p MemoryMax=8G -p MemorySwapMax=0 --setenv=PATH="$PATH" flock
  /tmp/linlog-machine.lock python3 bench/pinned-time.py run …`), on
  copies of the two binaries. Its rows are the focused engine's: the
  target set's rows over a second are the Horn engine's since Mix went
  to the inverse method, so the list forces the focused engines onto
  larger sizes of the families (`chain` one- and two-sided, `qbf`,
  `mix`), beside the search journeys and those two rows. **Every focused
  row runs about a second or more**: a `cpu_ms` counts 10 ms ticks, so a
  row of 110 ms moved 9 % by one tick (42c's and 42d's rows were so), and
  a journey of milliseconds is repeated (`journey NAME --repeat N`, the
  row's number) and its measured parts summed. `growing` has no row: its
  size is a copy bound and its search takes about 0.14 s at every size
  from 2 048 to 16 384. Rows are compared with runs of the same list
  only. The first run, the zone lift's, is
  `bench/targets/pinned-42c.csv`.

## Extension points

- **A family**: an entry of `deduxit::families::FAMILIES` (name, summary,
  default sizes, instances per size, generator) with its verdict proved
  by construction; `verdicts_as_constructed` then covers its smallest
  size. Pick the default sizes so that the largest one times out at the
  baseline's limit and the others do not. Three families have no such
  size since the performance pass: `3-partition-no` is refuted in 971
  stable sequents at every bin size, the wide sequents meet the recursion
  limit at 2 048 literals first, and the counter is proved at 64 tokens
  in 81 s (128 was not tried, as each doubling multiplies the time by
  about forty).
- **A problem source**: a function in `problems.rs` that lists
  `Reference`s and an arm of `load`.
- **A configuration axis** (a new `Options` knob): a `RunArgs` flag, its
  argument in `child`, a `OneArgs` field applied in `tail`, a column at
  the end of the tail (also filled in by `died` and by the error rows),
  the key of `finished`, and the label in `summary`'s `config`; `--bias`,
  `--forward-copies` and `--memory-limit` are the models. The last is
  the search's memory bound in bytes (`memory_limit`, the last column):
  absent it is the library's default, 0 is no bound, and a file from
  before the column ran without one, which is how `finished` and the
  summary read an empty field. The reasons `memory_limit` and
  `index_limit` are the two the bound added. After it come
  `copies_reached` (`Statistics::copies`: how far the deepening got, of
  the deciding search or else the backward one since the forward
  search's level is apart; until then the larger of the two) and
  `pool_after` (`--pool-after SECONDS`: the child searches on one thread
  that long and then with a pool of `--jobs` − 1 threads (at least two)
  beside it, the first to decide answering, both within one memory bound,
  adding the counters of both, as the command does by default; empty for
  threads from the start, which is what a file from before the column
  ran). Last come two counters, empty on a row without an outcome:
  `forward_copies_reached` (`Statistics::forward_copies`, the forward
  search's level beside `copies_reached`; `forward_copies` before it is
  the option) and `work` (`Statistics::work`, in the engine's units).
  After the tools' columns come `unifications` and `bindings`
  (`Statistics::unifications`, `bindings`: the first-order search's
  unifications of two literals tried and bindings made, `0` on a
  propositional row, empty on a tool's row). They are not in `COUNTERS`
  (what `summary` sums and `--against --counters` compares): every file
  from before them has the field empty where a new one has `0`, which
  would read as a counter that differs on every row against the
  oracles; a comparison of first-order counters reads the columns from
  two files that both have them. A family's `witness_depth`
  (`Instance::witness_depth`) reaches the child's options as its
  `copies` does, with no column, since the problem fixes it.
  `--copies
  none` (`run::Bound`) is a search without a bound, written `none` in
  the `copies` column; without the flag the copy bound is still the
  problem's, else 3, so the harness's own defaults did not move when the
  command's did. Every LLTP pass of `baseline.sh` and `targets.sh` names
  `--copies 3` all the same, so that a later change of the harness's
  default leaves them the passes of the earlier baselines; the families
  keep their own bounds. `baseline.sh`'s stage 3 ends with
  `lltp-default`: the intuitionistic library under the command's
  default (`--copies none --jobs all --pool-after 0.1 --timeout 2`),
  16 minutes in the third baseline, where 389 problems waited the whole
  limit (the latest stop 2 138 ms).
- **`defaults/ljt-iltp.csv`** is the run that made LJT the default of
  intuitionistic and minimal logic: ILTP's 274 problems at 2 s with
  `--engines embedding,ljt --copies none --repeat 3 --repeat-under 1`,
  both logics, two shards pinned to cores 2 and 3, one build;
  `defaults/ljt-default.csv` the same with `auto` (the default's
  dispatch) beside them. The tables and the comparison script are in
  step 54's report. `defaults/sat-iltp.csv` is the run that made the
  SAT solver the default of intuitionistic and minimal logic: the same
  problems, limit and cores with `--engines embedding,ljt,sat`, all
  three logics (8 minutes); `defaults/sat-default.csv` the same with
  `auto` beside them, the new default's dispatch, in one build;
  `defaults/sat-classical.csv` classical logic alone with `--engines
  embedding,sat,auto` (3 minutes), the run that made the SAT solver the
  classical default with the embedding's evidence kept. The tables are
  in step 54s's report.
- **`defaults/equality-iltp-LOGIC-METHOD.csv`** are ILTP's 1 730
  first-order problems with equality (each problem file named by `--tptp`,
  the list read off the files and their includes), decided with the
  equality axioms at 2 s with `--copies none`, classical and
  intuitionistic logic, `auto`, `connection`, `grounding` and
  `embedding`, three shards pinned to cores 4 to 6 on a machine in use
  (verdicts, not times), split by logic and method so that each file is
  under jj's 1 MiB snapshot limit. The tables, and the verdicts against
  both statuses of every file, are in step 78's report.
  `equality-iltp-rebased-LOGIC-{auto,models}.csv` are the default and the
  model search again on the code after the model search landed, the
  machine under load from another session's flake check.
  `equality-share-before.csv` (classical and intuitionistic `auto`, with
  the library's bounded connection prover) and `equality-share-after.csv`
  (intuitionistic `auto` with a trial share: the intuitionistic
  connection prover within 2²² steps before the embedding, on sequents
  with `=`) are the same problems at 2 s on cores 4 to 6, the run that
  kept the share out of the library: it gained 36 theorems and lost 28,
  since neither the prover's steps nor its polled units track its time
  (step 78's report).
- **`defaults/connection-setup-iltp-LOGIC-{before,after}.csv`** are
  ILTP's 2 670 first-order problems through `--engines connection` at
  2 s, classical and intuitionistic, before and after the connection
  prover's set-up and read-back were held to their bounds (fixup-26),
  three shards pinned to cores 4 to 6, the two builds one after the
  other: no verdict lost, the time of the rows decided alike within 1 %
  in the median (`plan/reports/fixups.md`).
- **`defaults/command-first-order-before.csv`** is the command's own
  decision of ILTP's 2 670 first-order problems in classical and
  intuitionistic logic, before the library's default replaces it
  (F-7b-05): `bench/command-first-order.py BIN
  bench/iltp-first-order/Problems OUT.csv 4,5,6`, a release build of the
  base, each run `prove --input-format tptp --logic L --jobs 1 --timeout
  2s --quiet --file P` pinned to one core, no build beside it; columns
  problem, logic, exit status, first line, seconds. The after run is the
  same command with the new binary into another file, compared row by
  row: a row that ends at the time limit on one side is no verdict
  change, a decided verdict that flips is (step 87c9's report).
  `defaults/command-first-order-after.csv` is that after file for the
  library's default in the command (fixup-34: no flip, the model
  search's 474 refutations kept, 76 theorems lost to the first attempts'
  budgets; `plan/reports/fixups.md` has the table).
- **`defaults/`** holds the rows that chose the command's defaults (the
  report of that work has the tables): the default that restarted the
  search on the pool (`restart-copies-10.csv`, the 1 003 problems of the
  second baseline's `lltp-copies-10`; `restart-recorded.csv`, the
  problems the Maude prover's result files cover), the rerun of the 681
  problems not decided within 100 ms with the single thread kept beside
  the pool at half the memory each (`race-half-memory.csv`), and eight
  of them again with the whole bound each (`race-recheck.csv`).
  `horn-nets.csv` is the measurement that made the Horn engine the
  default for Horn programs with a clause under `!`: the library's 3 137
  Petri nets (`ILL/petri-nets`) at 5 s, each with `--engines
  horn,two-sided --bias factors --copies 30` (the Horn engine, which
  reads neither flag, and the forward focused search as
  `lltp-forward.csv` ran it), the two runs of a net back to back on one
  core, four streams on cores 2 to 5 split by every fourth net
  (`--only`). `horn-families.csv` is the default against `--engines
  horn` on the Horn families (Partition, the counters) at 10 s, which
  kept the row to programs with `!`. Three more: `horn-qcover.csv`,
  qcover's 176 problems (`--spec`,
  intuitionistic affine) at 5 s with `--engines horn` (the final engine)
  beside the two-sided engine's rows of the same day (`--engines
  two-sided --bias factors --copies 30`, and `--engines auto --copies
  none`, the default before the affine row), four streams on cores 2 to
  5 by every fourth problem; `horn-nets-coverability.csv`, the library's
  3 137 nets with `--engines horn` at 5 s on the final engine, to set
  beside `horn-nets.csv`; and `horn-near.csv`, which is no harness
  output but a table drawn from two: 7 000 random programs near the Horn
  shape (one to four atoms and clauses, used once or under `!`, a
  marking, a goal replayed or random, mutations at the shape's edge, run
  as a problem file at 1 s), one row per program the Horn engine takes,
  with the Horn engine's verdict and time and the focused engine's
  (forced, `--copies none`) in each of the five modes (the linear ones
  only where the row takes the program), and the sequent with `;` for
  `,`. The generator stayed outside the repository; the sequents are
  the input.

## Heap profiles

What a search allocates is read with heaptrack from the flake's
nixpkgs, which is not in the devshell (its closure is a gigabyte of Qt
for a viewer nobody here uses):

```sh
CARGO_PROFILE_RELEASE_DEBUG=true cargo build --release --locked -p deduxit-bench --target-dir target/symbols
H=$(nix build --no-link --print-out-paths --inputs-from . nixpkgs#heaptrack)/bin
systemd-run --user --scope -p MemoryMax=8G -p MemorySwapMax=0 taskset -c 5 \
  $H/heaptrack --record-only -o OUT target/symbols/release/deduxit-bench one \
  --problem family:qbf:48:0 --mode given --engine auto --jobs 1 --timeout 20
$H/heaptrack_print -f OUT.zst -a 0 -T 0 -n 8 -s 1        # the summary and the peaks
$H/heaptrack_print -f OUT.zst -t 0 -p 0 -a 0 -T 0 --flamegraph-cost-type peak -F stacks.txt
```

- **`--record-only`, always**: without it `heaptrack` opens its viewer
  when the run ends, on the desktop of whoever sits there.
- The merged backtraces of `heaptrack_print` end in the allocator's own
  frames; what says which structure a byte belongs to is the collapsed
  stack file (`-F`, one line per stack, root first, the cost last; cost
  types `peak` and `allocations`), summed by its innermost `deduxit`
  frame with a few lines of awk. `-t 0` keeps the type names, without
  which every method reads `<>::insert`. A file of a run that
  allocates per node has millions of lines and takes minutes to sum.
- A run under heaptrack is slower by the allocations it makes, so a
  profile of five seconds is not five seconds of search: compare bytes
  per entry and allocations per stable sequent, not totals.

## CPU profiles

What the search spends its time on is read with perf from the flake's
nixpkgs, as text (`perf report`), never as a drawing:

```sh
CARGO_PROFILE_RELEASE_DEBUG=true cargo build --release --locked -p deduxit-bench --target-dir target/symbols
P=$(nix build --no-link --print-out-paths --inputs-from . nixpkgs#perf)/bin
systemd-run --user --scope -p MemoryMax=8G -p MemorySwapMax=0 taskset -c 10 \
  $P/perf record -e cpu_atom/cycles/u -F 999 --call-graph lbr -o OUT.data \
  target/symbols/release/deduxit-bench one --problem P --mode given --engine auto --jobs 1 --timeout 5
$P/perf report -i OUT.data --no-children --sort symbol --stdio   # self time
```

- **LBR call stacks, not DWARF**: perf 7.2.8's libdw unwinder takes a
  wrong load bias for this binary (lld puts the text segment at its file
  offset plus a page), so two thirds of the samples fail to unwind and
  the rest stop after a frame or two. LBR stacks are exact but 32 calls
  deep: self time and the callers of a leaf are right, the inclusive
  share of an outer frame (`prove`, `run`) is too low. `cpu_atom` is the
  event of the cores 4 to 15 (`cpu_core` of 0 to 3, as
  `/sys/devices/cpu_*/cpus` say); `perf_event_paranoid` is 2, so user
  space only (`:u`).
- Two perf sessions at once exceed the per-user `perf_event_mlock_kb`:
  give each `-m 32`.
- `deduxit-bench one` runs the problem in-process; under the default
  bias with exponentials it is two threads taking turns, which perf
  samples both of.
- The step that changes the engine takes the same rows with the same
  command on the same cores before and after (its report has the
  rows); for differences of a few percent, instruction counts
  (callgrind) and not times, which moved by −6 to +4 % between two runs
  of unchanged code by day.

## Instruction counts

valgrind's callgrind from the flake's nixpkgs, as perf, on the binary
with symbols, one row per core:

```sh
V=$(nix build --no-link --print-out-paths --inputs-from . nixpkgs#valgrind.out)/bin
systemd-run --user --scope -p MemoryMax=8G -p MemorySwapMax=0 taskset -c 9 \
  $V/valgrind --tool=callgrind --callgrind-out-file=OUT --toggle-collect='*Engine*run*' \
  target/symbols/release/deduxit-bench one --problem P --mode given --engine auto --jobs 1 \
  --timeout 900 --copies 3 --bias factors
$V/callgrind_annotate OUT | head -40   # by function; "Collected" in the log is the total
```

- **`nixpkgs#valgrind.out`, not `nixpkgs#valgrind`**: the default
  output printed first is the manual's, without `bin/`.
- **Collect inside `Engine::run` only** (`--toggle-collect`): the
  parse, the set-up and the check are the same before and after, and
  the default bias with exponentials alternates two searches whose
  waiting thread wakes once a millisecond, a count that depends on the
  time; name the bias (`--bias factors` or `rarer`) so that one search
  runs, and a row that ends at its copy bound counts as well as a
  decided one, since both are a function of the input.
- **A `memset` above 2 KiB counts per byte**: glibc clears with
  `rep stosb` there, which callgrind counts as one instruction a byte, so
  a change that moves bytes from a copy to a clear shows thousands of
  times its cost (a zone's range cleared and then copied read four times
  the instructions of the full copy it replaced, at a 40 % longer time);
  compare times or throughput where clears change.
- **Fifty times slower** than the run itself: a row of 0.1 s takes five
  seconds. The rows step 26 counted, and its before and after, are in
  its report.

## Decisions

The author's answers for the release (`plan/notes/api.md` §14), which
the fixes implement and later rounds judge against. Where a bullet above
still describes code that a decision changes, the decision holds, and
the commit that lands it rewrites that bullet.

- **The release profile has `lto = "fat"` and `codegen-units = 1`**, so
  every instruction count and every time is measured under it. A change
  of the profile moves every count: it re-records the ratchet's ceilings
  in a commit of its own that says why. The renderers gain much from it,
  and the gate's release build takes longer.
- **The classical refutation runs in the child as in the command**
  (`decide`): the stop answers a `Phase::Refute` poll with `false`, so a
  run its time limit ended is still refuted within
  `--classical-work N` (the library's default when not given, `0` for
  none, on `run` and `one`); `time_ms` includes it, so such a row may
  be `late` by the refutation's time.
