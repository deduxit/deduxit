# deduxit beside the other provers

What each prover of linear logic we could find can do, and what each of
those that run in batch decides on the same problems under the same
limits. Every cell of the matrix was read from the tool's own source or
page on 2026-10-15; the numbers come from one night on one machine, and
`bench/comparison.sh` reproduces them on any machine with Nix.

## The tools

| | deduxit | Maude LL prover | llprover | linTAP | Click & coLLecT | Sympli | LinearOne | lolli | APLL | Proof Net Calculator |
|---|---|---|---|---|---|---|---|---|---|---|
| authors | this repository | Olarte et al. | Tamura | Mantel, Otten | Callies, Laurent | Chaudhuri | Moot | ibrahimcesar | Wu | Matsuoka |
| fragments | MLL to full LL, propositional and first order, units | full LL and full ILL, propositional, units | full LL, first order | MLL with units and `?` | full LL, propositional, units | ILL: `! ⊗ & ⊕ ⊸ 1 0 ⊤` | MILL (`⊗ ⊸`), first order | MLL, MALL, MELL with units | full LL and full ILL, propositional, units | unit-free MLL |
| modes | classical, intuitionistic, affine, Mix | classical, intuitionistic | classical, intuitionistic | classical | classical | intuitionistic | intuitionistic | classical | classical, intuitionistic | — |
| automatic | ✓ | ✓ | ✓ | ✓ | ✓ (and interactive) | ✓ | ✓ | ✓ (and a REPL) | ✓ (backward search or inverse method) | ✗ (net checks and enumeration) |
| interactive | ✓ (`deduxit interact`) | ✗ | ✗ | ✗ | ✓ (web) | ✗ | ✗ | REPL only | ✗ | GUI for drawing nets |
| decides unprovability | ✓ (an exhaustive search or a refutation) | without `!`; with `!` up to a copy bound | without exponentials; with them up to a threshold | without `?` | ✓ when the search is exhaustive | ✓ (saturation) | ✓ | ✗ (a depth limit) | ✓ unless its bound of contractions is met | — |
| proofs output | ✓ (terms, derivations) | ✓ (LaTeX tree, ILL) | ✓ (ASCII, LaTeX, Prolog term) | ✗ (yes or no) | ✓ | ✓ (proof terms) | ✓ (λ-terms, LaTeX) | ✓ (tree, λ-term) | ✓ (its proof trees, LaTeX) | nets |
| proof nets | ✓ (MLL, search and criterion) | ✗ | ✓ (an output style) | ✗ | ✗ | ✗ | ✓ (TikZ) | ✗ | ✗ | ✓ |
| checker | ✓ (independent, every proof) | ✗ | ✗ | ✗ | unverified | ✓ (its own validation) | unverified | ✗ | ✗ | ✓ (correctness criteria) |
| certificates | ✓ (Rocq, NanoYalla) | ✗ | ✗ | ✗ | ✓ (Coq, NanoYalla) | ✗ | ✗ | ✗ | ✓ (Coq, Yalla) | ✗ |
| exports | LaTeX, Typst, SVG, PNG, PDF, Rocq, JSON | LaTeX | LaTeX | — | LaTeX, PDF, PNG, ASCII, Coq | — | LaTeX, TikZ | LaTeX, DOT, SVG | LaTeX, Coq | — |
| limits | time, memory, copies, recursion, work | copy bound | threshold of contractions | — | 3 s of CPU (fixed) | — | — | depth | bound of contractions | — |
| threads | one, or a pool (`--jobs`) | one | one | one | one | one | one | one | one | unverified |
| input formats | text, JSON, LLTP, `.spec`, TPTP, batch files | Maude terms (a sed script for LLTP) | its sequents | Prolog terms | its sequents | its scripts | Prolog terms | its sequents | its sequents, LLTP | its formulas |
| licence | EUPL-1.2 | none stated | none formal ("freely distribute or modify") | GPL, no version | LGPL-2.1 | BSD-2-Clause | LGPL-2.1 | MIT | none stated | none stated |
| last activity | 2026-10 | 2020-11-03 | 2020-12-30 (SWI port) | 2012-03-30 (file) | 2025-04-07 | 2018-07-27 | 2026-06-11 | 2025-12-05 | 2019-04-29 | 2023-09-21 (page) |
| runs here in batch | ✓ | ✓ (Maude 3.5.1) | ✓ (SWI-Prolog 10) | ✓ (a driver of ours) | ✓ (a driver of ours) | ✓ (a patch for MLton) | ✓ (a driver of ours) | ✓ | ✓ (OCaml 4.14, native) | ✗ |

Sources, all read on 2026-10-15:

- **deduxit**: README, "What exists and what is planned"; the crate's
  documentation, "Features", and the dispatch table on `Engine`; `deduxit
  prove --help` for the limits and input formats.
- **Maude LL prover**: github.com/carlosolarte/Linear-Logic-Prover-in-Maude
  at `5e1da7f` (its README, `maude-prover/*.maude`, and
  `utils/exec-ILLTP-flat-file.sh`, the script of its LLTP runs: `solve(5,
  …)`); the LLTP library's status files are its runs of 2018.
- **llprover**: cspsat.gitlab.io/llprover, `llprover.pl` (version 2.0,
  the SWI port of 2020-12-30, lines 5, 57–63, 120–122, 381) and
  `guide.pdf` (sections 1, 3 and 4).
- **linTAP**: leancop.de/lintap and `programs/lintap.pl` (version 1.08e,
  its header and `pp/2`); its `prove/1` raises the exponential limit for
  ever on a formula it cannot prove, so the driver of this repository
  replays its search under each limit in turn.
- **Click & coLLecT**: github.com/ComputerAidedLL/click-and-collect at
  `6b1c25f` (`LICENSE`, `ll_lexer.mll`, `ll_parser.mly`,
  `focused_proof.ml` lines 470–484, `export_as_coq.ml`, `main.ml`).
- **Sympli**: github.com/chaudhuri/sympli at `50e76a6` (`LICENSE`,
  README, `Engine2_Focusing`, `Proof.test`).
- **LinearOne**: github.com/RichardMoot/LinearOne at `d9379a5` (`LICENSE`,
  `mill1.pl` lines 672–709, `first_proof/3`); whether it checks its
  proofs is unverified. Its first-order syntax (read again on 2026-10-30
  at the same commit: `README.md`, `mill1.pl` lines 300–315 and
  674–760, its examples at lines 929–981): `forall(X, A)` and
  `exists(X, A)` over a Prolog variable `X`, an atom `at(p, [t, …])`
  whose arguments are Prolog terms, and the problem one term, so that
  every binder of it names a variable of its own.
- **SWI-Prolog**, which runs llprover, linTAP and LinearOne: the flake's
  nixpkgs at its lock, version 10.0.2, licence BSD-2-Clause (its
  `meta.license`); a tool of the comparison, never a dependency of the
  crates, as the provers are.
- **lolli**: github.com/ibrahimcesar/lolli at `cb09efc` (`LICENSE`,
  README, which calls it "not suitable for batch processing", and the
  command's `prove --depth`).
- **APLL**: github.com/wujuihsuan2016/LL_prover at `c55f59d` (its
  README, which the LLTP library's README names beside the Maude prover,
  and `src/prover.ml`, `foc_ill_bwd.ml` lines 307–320: `N` only when the
  bound was never met); no licence file.
- **Proof Net Calculator**: staff.aist.go.jp/s-matsuoka/PNCalculator
  (page of 2023-09-21) and `ProofNetCalculator-Ver0.0.12.zip`
  (2021-07-04): a Scala library and GUI that checks, transforms and
  enumerates unit-free MLL nets, no prover of a given sequent, built with
  sbt from the network. It is no column of the tables.

Not provers in this sense: Celf, LolliMon and Lolli (logic programming
over fragments of ILL), Grail (categorial parsing), Yalla and the Lean
and Isabelle formalisations (no automation).

## Provers of intuitionistic propositional logic

deduxit also decides ordinary propositional logic (`prove ordinary`). Two
provers of intuitionistic propositional logic run beside it on the ILTP
library's 274 propositional problems. Both use a SAT solver.

| | deduxit | intuit | intuitR |
|---|---|---|---|
| authors | this repository | Claessen, Rosén | Fiorentini |
| logics | classical, intuitionistic, minimal | intuitionistic | intuitionistic |
| method | LJT (Dyckhoff's calculus), or the embedding into linear logic | MiniSat, with the implications as a theory of their own | intuit with restarts |
| proofs output | ✓ (LJ and LK derivations) | ✗ (valid or not) | a derivation or a Kripke countermodel, with `-t`, as LaTeX and Graphviz |
| checker | ✓ (every derivation) | ✗ | ✗ |
| input | text, TPTP | TPTP: `fof` axioms and one conjecture | TPTP, and its own syntax of formulas |
| licence | EUPL-1.2 | none stated (an empty `LICENSE` file) | BSD-3-Clause |
| last activity | 2026-11 | 2020-09-21 | 2026-10-27 |
| runs here in batch | ✓ | ✓ (GHC 9.10) | ✓ (GHC 9.10) |

Sources, all read on 2026-11-14:

- **intuit**: github.com/koengit/intuit at `dd965ce` (README;
  `intuit.cabal`, whose `license` field is commented out; `LICENSE`,
  empty; `Intuit.hs` lines 21–25 and 114–115, the result lines;
  `ParseProblem.hs`, the TPTP reader). Koen Claessen and Dan Rosén, "SAT
  modulo intuitionistic implications", LPAR 2015, LNCS 9450.
- **intuitR**: github.com/cfiorentini/intuitR at `0cbf0fd` (`LICENSE`,
  README, `intuitR.cabal`, `src/IntuitR.hs` for the options, weak
  clausification the default, `src/ProverPlain.hs` lines 81–84 for the
  result lines, `src/ParserTPTP.hs`). Camillo Fiorentini, "Efficient
  SAT-based proof search in intuitionistic propositional logic", CADE
  2021, LNCS 12699.
- Both are built from these commits with the GHC of the flake's nixpkgs
  (9.10) and its Haskell package `minisat` 0.1.4 (BSD-3-Clause), which
  bundles MiniSat. intuit's sources lose the pragma
  `MonadFailDesugaring`, which GHC no longer knows (its behaviour is the
  only one since GHC 8.8). intuitR needs `partial-order`, which nixpkgs
  marks broken for its tests; it is built without them. No check builds
  either prover, so neither binary is in the public cache.

How they run: `run --tools deduxit,deduxit-default,intuit,intuitr
--tptp DIR` gives each tool the ILTP file as it is, in each logic of
`--logics`. intuit and intuitR decide intuitionistic logic alone, so
their rows in the other logics are `refused`. Their verdict is the line
`+++ RESULT: Valid` (proved) or `+++ RESULT: CounterSatisfiable`
(unprovable); they take no time limit, so `runexec` ends them, about
two seconds after the run's limit (3 s at a limit of 1 s). The known verdict is the file's `Status (intuit.)`.

A first run, 2026-11-14, of the 12 smallest problems and SYN915+1,
SYN916+1 (the two with `$true` and `$false`) and SYN001+1 at 10 s, all
four tools on one core: every verdict agrees with the file's status (10
theorems, 5 non-theorems). It checks the drivers, not the times; the
comparison of times on all 274 problems is not made yet.

## Connection provers of first-order logic

deduxit decides first-order ordinary logic too: grounding for the
Bernays–Schönfinkel and the monadic class, a non-clausal connection
prover in classical logic, the embedding into linear logic in the
others. Jens Otten's connection provers run beside it on ILTP's
first-order problems.

| | deduxit | leanCoP | nanoCoP | nanoCoP-i | iLeanCoP |
|---|---|---|---|---|---|
| authors | this repository | Otten | Otten | Otten | Otten |
| version | — | 2.1 (2009) | 2.0 | 2.0 | 1.2 (2007) |
| logics | classical, intuitionistic, minimal | classical | classical | intuitionistic | intuitionistic |
| method | grounding (two decidable classes), a non-clausal connection prover, the embedding | clausal connection calculus, definitional clausal form | non-clausal connection calculus | non-clausal connection calculus with prefixes | clausal connection calculus with prefixes |
| equality | ✗ (refused) | axioms added | axioms added | axioms added | axioms added |
| proofs output | ✓ (LK and LJ derivations, clausal proofs, finite structures) | ✓ (connection proofs) | ✓ (connection proofs) | ✓ (connection proofs) | ✗ (valid or not) |
| checker | ✓ (every derivation and structure) | ✗ | ✗ | ✗ | ✗ |
| input | text, JSON, TPTP | TPTP or leanCoP's syntax | TPTP or leanCoP's syntax | TPTP or leanCoP's syntax | leanCoP's syntax (TPTP through TPTP2X) |
| Prolog | — | ECLiPSe, SICStus or SWI | ECLiPSe or SWI | ECLiPSe or SWI | ECLiPSe |
| licence | EUPL-1.2 | GPL, no version | GPL, no version | GPL, no version | GPL, no version |
| runs here in batch | ✓ | ✓ (SWI-Prolog, a driver of ours) | ✓ (SWI-Prolog, a driver of ours) | ✓ (SWI-Prolog, a driver of ours) | ✓ (SWI-Prolog, two lines replaced) |

Sources, all read on 2026-11-21 from leancop.de: the archives
`programs/leancop21.tar.gz`, `programs/ileancop12.tar.gz`,
`nanocop/programs/nanoCoP20.tar.gz` and
`nanocop-i/programs/nanoCoP-i20.tar.gz`, each with its ReadMe (the
syntax, the output lines) and its shell script (the strategies and the
shares of the time limit). Jens Otten, "leanCoP 2.0 and ileanCoP 1.2:
High performance lean theorem proving in classical and intuitionistic
logic", IJCAR 2008, LNCS 5195; "nanoCoP: A non-clausal connection
prover", IJCAR 2016, LNCS 9706; "The nanoCoP 2.0 connection provers
for classical, intuitionistic and modal logics", TABLEAUX 2021, LNCS
12842.

How they run (`modules/_provers/cop.nix`): the flake fetches each
archive and runs its own files on nixpkgs' SWI-Prolog. Each release's
script runs its prover once per strategy, a Prolog process each, and
polls the process's CPU time with `ps` once a second, so no answer
comes before a second has passed. Our driver (`cop.pl`) runs the same
strategies in the same order with the same shares of the time limit in
one process, each under `call_with_time_limit`, trusting a strategy's
"not valid" only where the script does. iLeanCoP's release runs on
ECLiPSe alone, which nixpkgs lacks: its `lib(iso)` is left out, ECLiPSe's
global occurs check becomes SWI-Prolog's, ECLiPSe's `retract_all/1` is
SWI-Prolog's `retractall/1`, and a TPTP problem is read by leanCoP 2.1's
TPTP reader (`ileancop_main.pl`) in place of TPTP2X. That file follows
leanCoP 2.1's `leancop_main.pl` closely, so it is under the GPL
(`GPL-3.0-or-later`; leanCoP states the GPL without a version), the one
file of the repository not under the EUPL: benchmark glue run against
the fetched provers, in no crate. `run --tools
deduxit,leancop,nanocop,nanocopi,ileancop --tptp DIR --logics
classical,intuitionistic` runs them; a problem's includes are read from
`$TPTP` by deduxit and from the library's root above the problem by the
others.

## How the comparison is made

- **The problems**: the LLTP library's intuitionistic problems (`ILL/`,
  4 495 of them, 3 137 of them Petri nets) and classical ones (`CLL/`,
  17), qcover's 176 coverability problems (intuitionistic affine) and
  the generated families of `deduxit-bench families` at their default
  sizes, with their known verdicts where the source states one.
- **Every tool runs every problem of its fragment and mode**, translated
  from deduxit's reading of the problem into the tool's own syntax by
  `bench/src/translate.rs`, which prints through the library's public
  walk over a formula (atoms renamed `p0`, `p1`, …, every compound
  formula in parentheses). A problem outside a tool's fragment or mode
  is counted apart and not run; no tool but deduxit has an affine or a
  Mix mode, so the coverability problems and the Mix family are
  deduxit's alone, and a classical tool never gets an intuitionistic
  problem. deduxit reads the LLTP and `.spec` files itself. The
  translation's time is stated per tool and is not part of a run.
- **Every tool in its own documented configuration**: APLL's backward
  search under its default bound of 3 contractions, the Maude prover's
  ILL search with the copy bound 5 of its own LLTP script, llprover's
  default threshold 5, lolli's default depth 100, linTAP's search with
  its exponential limit raised without end as its `prove/1` does, Click &
  coLLecT's prover as its web server calls it with its limit of CPU time
  set to the run's, Sympli's inverse method on `(⊗Γ) ⊸ A`. A tool's
  bounded failure is `unknown`, never `unprovable`.
- **deduxit in two columns**: `deduxit`, the command on one thread
  (`--deterministic`), the main column, since every other tool is
  sequential; and `deduxit-default`, the command as a user runs it (one
  thread, then a pool beside it), on four cores. Those four are the
  machine's low-power cluster (3.7 GHz, no share of the last-level
  cache), slower than the efficiency cores (4.0 GHz) every sequential
  tool and deduxit's own one-thread column ran on, so the default column
  is measured on slower cores than the others.
- **Measured with BenchExec** (`runexec` 3.27, cgroups v2): each run is a
  process of its own under the same limits, wall time of the whole
  process (its start, its parse and, for deduxit, the check of its proof
  included), CPU time and the cgroup's peak memory. deduxit gets
  `--timeout` and `--memory-limit` equal to the limits BenchExec
  enforces; a run the cgroup ends for memory is that tool's, deduxit's
  included.
- **Results up to 2026-12-05 ran under 10 s of wall time** (2 s for
  ILTP's first-order problems), and that limit disadvantages a tool that
  answers late: Sympli and the Maude prover had many answers between
  5 s and 10 s and after it, deduxit few. The tables list every answer
  that came after it, and the Maude prover's own results of 2018 in the
  LLTP library stand beside them as a reference.

## How the comparison is fair

The setup `bench/comparison.sh` runs from 2026-12-06 on follows
BenchExec's rules (Beyer, Löwe and Wendler, "Reliable benchmarking:
requirements and solutions", STTT 21, 2019) and CASC's:

- **The limit is 60 s of CPU time** for every tool on one thread
  (`runexec --timelimit`, with twice the limit as `--walltimelimit` so
  that waiting for a CPU does not end a run), and 60 s of wall time for
  deduxit's default, whose point is its threads. 60 s is six times the
  old limit and what about a night allows; CASC gives at least 120 s,
  the ILLTP paper 300 s. A tool's own time-limit argument gets the same
  60 s and stays its own clock, since some tools share it out among
  their strategies.
- **An answer after the limit does not count** (as in CASC); the
  tables list it.
- **Every tool runs a problem on the same core**: each stream takes its
  share of the problems and runs every tool on each, one after the
  other, on its one core. So two tools are always compared on the same
  core under the same load, though the streams' cores differ in speed.
  BenchExec measured up to 22 % more CPU time with eight runs side by
  side on one CPU; that cost falls on every tool of a problem alike.
- **A series stops at its first failure, for every tool alike**
  (`run --stop-series`): the sizes of a generated family's shape, of an
  ILTP or LLTP problem of a generated family, and of an LLTP Petri net
  run smallest first, and a tool that does not decide one size within
  the limits is not run on the larger ones (`skipped` in the ranking).
  Without it, 60 s would take about six nights: in the 10 s run of
  2026-10-15 it would have saved 10 280 of the 13 375 runs that met the
  limit, and lost 35 problems solved at a larger size after a smaller
  one failed (24 of deduxit's, 10 of Sympli's, 1 of the Maude
  prover's).
- **Memory**: 4 GiB a run, and no more streams than the machine's
  memory holds at 4 GiB each.
- **The record**: each stream's file has the tool versions and command
  lines (`*.env.json`), and `starts.txt` the cores, the limit and how
  long the package throttled.
- **The ranking is the number of problems solved within the limit**, a
  verdict of proved or unprovable in time, as CASC and the SAT
  competition rank; times are in the figures, never averaged into
  ratios.
- **Contradictions are listed**, between two tools or against a known
  verdict, each verdict marked checked or not: deduxit checks every proof
  it reports with a checker that shares no code with its search, Sympli
  validates its own. In the comparisons of 2026-10-15 and 2026-11-03 no
  `unprovable` was checked, deduxit's included; since then deduxit writes
  its outcome as JSON (`--format json`), and the driver reads an
  unprovable one's refutation and marks it checked where the library's
  `Disproof::check` accepts it, which it does for every refutation but
  an exhausted search.

Reproduce, on any Linux machine with Nix and a systemd user session:

```sh
bench/comparison.sh --out comparison --cores 2,3,4,5,6,7,8,9,10,11,12 --default-cores 13,14
```

The CI workflow `Comparison` runs the same script on GitHub's runners in
ten shards (`workflow_dispatch`) and uploads the rows, tables and figures.

## Results

One run on 2026-10-15 on an Intel Core Ultra X9 388H (16 cores, 64 GB,
Linux 7.2.9): the sequential tools and deduxit's one-thread column each
on one efficiency core (4.0 GHz, cores 6–11, six streams side by side),
deduxit's default on the four low-power cores (12–15, 3.7 GHz), every run
under 10 s and 4 GiB, measured by BenchExec 3.27. deduxit was built from
commit 60226b2c (signed since as 8a06dd9c, the same tree; six runs of
its default at e0215978, below), every other tool at the version the
flake pins (`comparison/2026-10-15/*.env.json` records each, with the
command lines). The rows are `comparison/2026-10-15/runs.csv` (62 543
runs), the tables `comparison/2026-10-15/ranking.md` (`deduxit-bench
ranking runs.csv`), the figures `comparison/2026-10-15/figures/`
(`bench/plots.py`).

### Solved within 10 s

| tool | solved | proved | unprovable | wrong | ended at the limit | out of memory | the tool's bound | error | outside its fragment |
|---|---|---|---|---|---|---|---|---|---|
| deduxit, default (4 low-power cores) | 4 204 | 3 907 | 297 | 0 | 547 | 1 | 59 | 0 | 0 |
| **deduxit, one thread** | **4 181** | 3 899 | 282 | 0 | 571 | 0 | 59 | 0 | 0 |
| Sympli | 1 684 | 1 439 | 245 | 0 | 1 935 | 876 | 0 | 0 | 316 |
| Maude, ILL | 768 | 742 | 26 | 0 | 2 940 | 71 | 700 | 16 | 316 |
| APLL, ILL | 612 | 544 | 68 | **1 296** | 2 015 | 20 | 412 | 140 | 316 |
| llprover, ILL | 479 | 453 | 26 | 0 | 3 857 | 0 | 19 | 140 | 316 |
| LinearOne | 69 | 46 | 23 | 0 | 0 | 0 | 0 | 0 | 4 742 |
| APLL, LL | 31 | 22 | 9 | **12** | 78 | 0 | 13 | 0 | 4 677 |
| Click & coLLecT | 31 | 23 | 8 | **12** | 91 | 0 | 0 | 0 | 4 677 |
| Maude, LL | 31 | 20 | 11 | 0 | 82 | 21 | 0 | 0 | 4 677 |
| linTAP | 15 | 14 | 1 | 0 | 37 | 21 | 0 | 0 | 4 738 |
| lolli | 14 | 14 | 0 | 0 | 54 | 35 | 23 | 6 | 4 679 |
| llprover, LL | 11 | 10 | 1 | 0 | 123 | 0 | 0 | 0 | 4 677 |

4 811 problems. "Ended at the limit" includes the answers that came
after 10 s and before the kill a second later (late: 38 of the Maude
prover's, 14 of Sympli's, 5 of llprover's; `ranking.md` lists them).
An error is mostly a stack overflow on a deep formula (APLL 140,
llprover 129 of its 140).

| problems | deduxit | deduxit, default | Maude | llprover | Sympli | APLL | LinearOne | Click & coLLecT | linTAP | lolli |
|---|---|---|---|---|---|---|---|---|---|---|
| LLTP intuitionistic, 1 358 | 829 | 852 | 613 | 479 | **873** | 548 | 69 / 69 | – | – | – |
| LLTP Petri nets, 3 137 | **3 072** | 3 072 | 155 | 0 | 811 | 64 | – | – | – | – |
| LLTP classical, 17 | **17** | 17 | 12 | 10 | – | 13 | – | 15 | 2 / 6 | 7 |
| qcover, 176 (intuitionistic affine) | **162** | 162 | – | – | – | – | – | – | – | – |
| generated families, 123 | **101** | 101 | 19 / 117 | 1 / 117 | – | 18 / 117 | – | 16 / 117 | 13 / 67 | 7 / 115 |

A dash is a set outside the tool's fragment or mode; `n / m` where the
tool covers only `m` of the set.

### Where deduxit loses

- **Sympli solves 132 intuitionistic LLTP problems that deduxit on one
  thread does not**: 122 refutations (unchecked), most of them in the
  SYJ collections (96), where Sympli's inverse method saturates in
  milliseconds what deduxit's backward search leaves at its time limit or
  its copy bound, and 10 proofs (SYJ, call-by-name). On the
  intuitionistic problems other than Petri nets Sympli solves 873
  against deduxit's 829.
- **deduxit's default solves 23 that its one thread does not** (it races
  a second search on a pool). In the night's run it ended 3 runs at the
  4 GiB cgroup limit (SYJ206+1.020 in 01, SYJ212+1.020 in 01 and cbn):
  its memory bound left out the input, the forest of 17 to 30 million
  occurrences (0.6 to 0.8 GiB), so the process held the input beside a
  search that kept to 4 GiB. The bound counts the input now, and the
  default's six runs of those two problems (all three translations)
  were run again at commit e0215978 under the same settings
  (2026-10-17, `comparison/2026-10-15/default-rerun.env.json`): none
  is solved, as before; SYJ212+1.020 in 01 ends at deduxit's own memory
  bound after 7.5 s, the other five at the time limit, at peaks of 2.8
  to 3.5 GiB. The table counts that one as out of memory.
- **APLL's ILL search refutes 31 Petri nets that deduxit does not
  decide**, against their headers (Theorem). Since APLL refutes 1 296
  nets that deduxit proves with checked proofs (below), these 31 are
  most likely wrong too; they count as solved, since nothing here
  proves them.

### Wrong answers

deduxit gave none: every proof it reported passed its checker, and no
tool proves a sequent deduxit refutes. Wrong, and not counted as solved:

- **APLL (ILL)** refutes 1 296 Petri nets that deduxit proves with checked
  proofs; APLL answers the same on the library's own files read by its
  own LLTP reader (`-lltp`), so the translation is not the cause. Its
  `N` is meant to come only from a search that never met its bound of 3
  contractions.
- **APLL (LL) and Click & coLLecT** each refute the same 12 generated
  classical MLL sequents (`wide-m*` at 256 literals and more, and
  `partition-yes` at 24 and 28), provable by construction; 10 of them
  deduxit proves with checked proofs, also from the very file Click &
  coLLecT was given. Click & coLLecT's `NOT PROVABLE` comes only from a
  search it calls exhaustive; the two share the structure of their
  focused search.
- **The cause of both, found on 2026-11-03** by running the tools by
  hand on the harness's files and on sequents written by hand, and
  reading their sources: each counts the splits of the context `Γ` of
  a focused `⊗` down from `fast_exp_2 (List.length gamma) - 1` (Click &
  coLLecT's `focused_proof.ml` line 280, APLL's `foc_ll_bwd.ml` line 157
  and `foc_ill_bwd.ml` line 72, and for a `⊸` focused on the left at
  line 163), which OCaml's 63-bit integers
  make −1 from 63 formulas on, so that the `⊗` gets no premise and the
  search reports a refutation. `wide-m1` flips at 63 pairs (64
  formulas), `⊢ p ⊗ ⋯ ⊗ p, p⊥, …, p⊥` with 63 factors is refuted and
  with 62 is not; every refuted Petri net has 63 tokens or more in its
  initial marking, and none with fewer is refuted. The translation is
  not the cause. The manual's chapter of the growing sets' comparison
  (`docs/src/results/provers-2026-11-03.md`) has the probe.

### The library's headers

29 LLTP files have a header that deduxit's answers contradict (checked
proofs of 9 marked Non-Theorem, refutations of 20 marked Theorem; most of
them known from deduxit's earlier baselines), and Sympli refutes 18
more marked Theorem that deduxit leaves undecided. 15 of those 18 have a
classical countermodel once linearity is forgotten (`!` erased, `⊸` as
implication, `0` as falsity), so their headers are wrong and Sympli is
right; KLE075 in its three translations has none and stays open. Such
verdicts count as solved and are listed in `ranking.md`.

### What the 10 s limit costs a slower tool

The Maude prover's own results in the LLTP library, at five minutes on a
2 GHz virtual CPU (the ILLTP paper, arXiv 1904.06850, Table 1, whose
counts the status files match), beside its results here at 10 s. The
library has changed since: the problem counts differ in some sets.

| set | problems then | Maude 2018, 300 s | Maude here, 10 s | deduxit here, 10 s |
|---|---|---|---|---|
| ILLTP-SYJ-01 | 248 | 39 | 30 of 252 | 56 |
| ILLTP-SYJ-cbn | 248 | 45 | 30 of 252 | 106 |
| ILLTP-SYJ-cbv | 248 | 39 | 33 of 252 | 99 |
| ILLTP-SYN-01, -cbn, -cbv | 20 each | 11 each | 8 of 19 each | 16 each |
| KLE-01 | 88 | 77 | 74 of 88 | 79 |
| KLE-cbn | 88 | 76 | 74 of 88 | 83 |
| KLE-cbv | 88 | 79 | 74 of 88 | 81 |
| KLE-IMP-CONJ | 271 | 271 (limit not stated) | 222 of 222 | 222 |
| ILLTP-LCL (three) | 2 each | 0 | 0 | 3 of 6 |

The 10 s limit is what one night allows for every tool on every
problem; a longer one on the problems no tool solved is open.

### Figures

![Cactus plot, intuitionistic problems](comparison/2026-10-15/figures/cactus-intuitionistic.svg)

![Cactus plot, classical problems](comparison/2026-10-15/figures/cactus-classical.svg)

Scatter plots of deduxit on one thread against each tool, one point per
problem both cover (a run not solved at the limit's line), are in
`comparison/2026-10-15/figures/scatter-*.svg`.

## The first-order families

deduxit's first-order families against LinearOne, the only other prover
of first-order linear logic here that is run (llprover is not, since its
threshold of 5 contractions makes its failures bounded): `lambek-fo`
(the Lambek calculus in Moot and Piazza's translation into MILL1, at
16, 64, 256 and 512 formulas, five shapes) and the MILL1 shapes of
`witness-fo` (#2 and #3, a witness among 4, 8, 10 and 12); its MALL1
shapes #0 and #1 are outside LinearOne's fragment, and `chain-fo`
(MELL1) too. The translator writes a predicate `p<i>` and a function
symbol `f<i>` by the symbol's index and the binders' variables `X0`,
`X1`, … across the problem.

**The verdicts** (`comparison/first-order/verdicts.csv`, `ranking.md`
and `verdicts.env.json` beside them; 2026-10-30, `deduxit-bench run
--tools deduxit,linearone --family lambek-fo --family witness-fo
--timeout 10 --memory-limit 4294967296` under runexec 3.35 on core 2 of
a machine in use, so the times in the rows are not a measurement):

| tool | in its fragment | proved | unprovable | undecided | wrong |
|---|---|---|---|---|---|
| deduxit, one thread | 36 | 18 | 15 | 3 | 0 |
| LinearOne | 28 | 16 | 12 | 0 | 0 |

No contradiction: on the 25 problems both decide the verdicts are
equal, and every verdict of either equals the family's by
construction. LinearOne alone decides three: `lambek-fo/512` #0 and #2,
where deduxit's two-sided search meets its recursion limit of 2 048 (the
chains of 512 implications are searched one level of recursion per
step and more), and `witness-fo/12#3`, which deduxit leaves at the time
limit while LinearOne refutes it at once: its search has no memo for a
first-order goal yet and tries the witnesses of the twelve factors
∃x.p(x) in every order, where a proof net's unification sees at once
that `q(b)` meets nothing. Our LinearOne driver printed the proof's
λ-term until 2026-10-30, which SWI-Prolog's printer refused at 256
formulas (`portray_nesting`); it prints the verdict alone now.

**The times** (`comparison/first-order/times-1.csv` and `times-2.csv`,
2026-10-30, summed up in `bench/COMPARISON.md`), taken by this command
from a checkout with `nix build .#comparison`'s `bin` on the path (the
release build, BenchExec and every prover), under the machine's lock:

```sh
taskset -c 2 deduxit-bench run --tools deduxit,linearone --family lambek-fo --family witness-fo \
  --timeout 10 --memory-limit 4294967296 --shard 1/2 --output first-order-1.csv &
taskset -c 3 deduxit-bench run --tools deduxit,linearone --family lambek-fo --family witness-fo \
  --timeout 10 --memory-limit 4294967296 --shard 2/2 --output first-order-2.csv
```
