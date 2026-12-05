// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! `deduxit-bench`, the benchmark harness of deduxit.
//!
//! It runs problems through deduxit's engines: the generated families,
//! the LLTP library, coverability problems in Mist's `.spec` format, its
//! own problem files, and TPTP problems of ordinary logic (the ILTP
//! library). Each run is a child process with a time limit and writes one
//! CSV row. The harness prints CSV files as Markdown tables, or compares
//! them. It also counts the instructions of the library's hot paths and
//! compares them with committed ceilings (the ratchet).

/// Two sets of rows compared problem by problem.
mod compare;
/// The growing sets: which runs end a configuration's series on a
/// family's shape.
mod growth;
/// Small deterministic runs of the library's hot paths, counted by the
/// ratchet.
mod journeys;
/// The child's run of a problem of ordinary logic, through the embedding
/// or by LJT.
mod ordinary;
/// Where problems come from: the families, LLTP files, `.spec` files,
/// problem files, TPTP problems of ordinary logic.
mod problems;
/// The comparison of tools: per tool the problems solved, those outside
/// its fragment, the translation times, and where tools contradict each
/// other.
mod ranking;
/// The journeys' instruction counts against their ceilings.
mod ratchet;
/// Running problems: the parent that spawns a child per run, and the child.
mod run;
/// Markdown tables from the CSV rows.
mod summary;
/// The comparison's runs: deduxit's command and other provers, each
/// process measured by BenchExec.
mod tools;
/// Problems written in other provers' syntax.
mod translate;

use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;

/// Benchmark deduxit's engines on generated families, the LLTP library,
/// `.spec` coverability problems, problem files and TPTP problems of
/// ordinary logic, and count the instructions of the library's hot paths
/// against their ceilings
#[derive(Parser, Debug)]
#[command(name = "deduxit-bench", version)]
struct Cli {
    /// What to do
    #[command(subcommand)]
    command: Command,
}

/// The commands.
#[derive(Subcommand, Debug)]
enum Command {
    /// Run problems, each in a child process with a time limit, and write
    /// one CSV row per run
    Run(Box<RunArgs>),
    /// Print Markdown tables of CSV files that `run` wrote: the problems
    /// solved within the time limit per family and configuration, and the
    /// time of every generated or listed problem per configuration
    Summary {
        /// The CSV files
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// Instead, compare every file, problem by problem, with the file
        /// of the same name in this directory (an earlier baseline). Given
        /// more than once, oldest first: print every baseline side by side
        /// too, and compare the files with the last
        #[arg(long, value_name = "DIR", conflicts_with = "against")]
        before: Vec<PathBuf>,
        /// Instead, compare every other file with this one, problem by
        /// problem, whatever the files' names (such as the passes under one
        /// atom bias against the default)
        #[arg(long, value_name = "FILE")]
        against: Option<PathBuf>,
        /// With --against, list every problem both decide alike on one
        /// thread whose engine counters (nodes, splits, memo hits and
        /// entries, links, tests) differ. A change that must not alter the
        /// search is checked this way against the target set's committed
        /// file
        #[arg(long, requires = "against")]
        counters: bool,
        /// Fail after the tables when a run's verdict contradicts the known
        /// one, two configurations decide a problem differently in one
        /// mode, a run ended in an error, a crash or a kill, or the files
        /// hold no run. The flake's `bench` check runs with it
        #[arg(long, conflicts_with_all = ["before", "against"])]
        strict: bool,
    },
    /// Print the comparison of tools in CSV files of `run --tools` as
    /// Markdown: per tool the problems solved within the time limit and
    /// how the others ended, per group of problems, deduxit against each
    /// other tool, the translation times and peak memory, and every
    /// problem on which tools contradict each other or the known verdict
    Ranking {
        /// The CSV files
        #[arg(required = true)]
        files: Vec<PathBuf>,
    },
    /// List the generated families with their default sizes
    Families,
    /// Print the generated families' instances as JSON Lines: the name,
    /// the mode, whether the instance is provable by construction, and the
    /// sequent's JSON, which `deduxit seq print linear --input-format json`
    /// writes as text
    Instances {
        /// The families, by name; every family when absent
        #[arg(long, value_name = "NAME")]
        family: Vec<String>,
        /// The sizes; each family's smallest default size when absent
        #[arg(long, value_name = "N", value_delimiter = ',')]
        size: Vec<u32>,
    },
    /// Run one problem and print its result as the tail of a CSV row; `run`
    /// starts one for every run
    #[command(hide = true)]
    One(OneArgs),
    /// List the journeys: small deterministic runs of the library's hot
    /// paths whose instruction counts the ratchet keeps
    Journeys,
    /// Run one journey once, as callgrind counts it, or `--repeat` times,
    /// printing the wall-clock time of each measured part in nanoseconds
    Journey {
        /// The journey
        name: String,
        /// Run it this many times and print the times
        #[arg(long, value_name = "N")]
        repeat: Option<u32>,
    },
    /// Count every journey's instructions under callgrind (valgrind on the
    /// path, or VALGRIND) and compare them with the ceilings
    Ratchet {
        /// Fail when a count passes its ceiling by more than the tolerance,
        /// or a journey has no ceiling
        #[arg(long, conflicts_with = "lower")]
        check: bool,
        /// Write the counts that went down, and those of new journeys, as
        /// their ceilings. A ceiling is never raised
        #[arg(long)]
        lower: bool,
        /// The ceilings' file
        #[arg(long, value_name = "FILE", default_value = ratchet::CEILINGS)]
        ceilings: PathBuf,
        /// The file of recorded cache misses, which the misses of the cache
        /// model are compared with (a difference never fails)
        #[arg(long, value_name = "FILE", default_value = ratchet::MISSES)]
        misses: PathBuf,
        /// Write the misses counted as the new record
        #[arg(long)]
        record_misses: bool,
        /// Count only these journeys
        #[arg(long, value_name = "NAME")]
        only: Vec<String>,
        /// Run this many journeys at a time
        #[arg(long, value_name = "N", default_value_t = 1)]
        jobs: usize,
        /// Keep callgrind's files in this directory, for callgrind_annotate
        #[arg(long, value_name = "DIR")]
        keep: Option<PathBuf>,
    },
}

/// The seconds a child gets to load its problem by default: several times
/// what the largest file of the LLTP library takes (16 s for 103 MB).
const DEFAULT_LOAD_LIMIT: f64 = 120.0;

/// The arguments of `run`.
#[derive(Args, Debug)]
pub struct RunArgs {
    /// A generated family, with its default sizes or the sizes given
    /// (`--family partition-no=4,5,6`); repeatable
    #[arg(long, value_name = "NAME[=SIZES]")]
    family: Vec<String>,
    /// Every generated family at its default sizes
    #[arg(long)]
    all_families: bool,
    /// Every family that has a growing set, at its growth sizes
    /// (`families` lists them with their claims). A configuration whose
    /// run of a shape is refused, or not decided within the time limit or
    /// the memory bound, skips that shape's larger sizes
    #[arg(long)]
    growing: bool,
    /// With --tools: a tool's run of one size of a series that is not
    /// decided within the time limit or the memory bound skips that
    /// series' larger sizes for that tool. A series is a generated family's
    /// instances of one index, the sizes of an ILTP or LLTP problem of a
    /// generated family (`SYJ201+1.005.p`), or of an LLTP Petri net. Each
    /// series runs in order of size, in one shard
    #[arg(long, requires = "tools")]
    stop_series: bool,
    /// An LLTP problem file, or a directory searched for `*.p` files. A
    /// problem under a directory named `ILL` is intuitionistic, any other
    /// classical. Repeatable
    #[arg(long, value_name = "PATH")]
    lltp: Vec<PathBuf>,
    /// A coverability problem in Mist's `.spec` format, or a directory
    /// searched for `*.spec` files, run in intuitionistic affine mode.
    /// Repeatable
    #[arg(long, value_name = "PATH")]
    spec: Vec<PathBuf>,
    /// A problem file of lines `name; mode; expected; copies; sequent` (see
    /// `bench/problems/`). Repeatable
    #[arg(long, value_name = "FILE")]
    problems: Vec<PathBuf>,
    /// A TPTP problem of ordinary propositional logic, as in the ILTP
    /// library, or a directory searched for `*.p` files. Each runs in
    /// every logic of `--logics`. Repeatable
    #[arg(long, value_name = "PATH")]
    tptp: Vec<PathBuf>,
    /// The logics to run every TPTP problem in: `classical`,
    /// `intuitionistic` or `minimal`
    #[arg(long, value_delimiter = ',', default_value = "intuitionistic")]
    logics: Vec<deduxit::ordinary::Logic>,
    /// Run only the problems whose `FAMILY/NAME` (such as
    /// `ILL/KLE-cbn/KLE017+1.p`) contains one of these texts
    #[arg(long, value_delimiter = ',', value_name = "TEXT")]
    only: Vec<String>,
    /// Run the problems in reverse order. Two runs over one library, one of
    /// them reversed, then reach its largest problems at different times
    #[arg(long)]
    reverse: bool,
    /// The modes to run every problem in: `given` (the problem's own),
    /// `classical` or `intuitionistic`
    #[arg(long, value_delimiter = ',', default_value = "given")]
    modes: Vec<run::ModeChoice>,
    /// The engines to run every problem with: `auto` (the one the library
    /// picks for the problem's fragment and mode), `focus`, `net`,
    /// `two-sided`, `additive`, `horn`, `essential` or `inverse`. A forced
    /// engine that does not apply to a problem gives a `refused` row. A
    /// TPTP problem also takes the methods of ordinary logic: `embedding`
    /// (its image searched by the engine the library picks, or by the
    /// linear engine named), `ljt`, `sat`, `table`, `tableau`,
    /// `connection`, `grounding` or `models`. On a TPTP problem, `auto` is
    /// the logic's default method
    #[arg(long, value_delimiter = ',', default_value = "auto", value_parser = run::EngineChoice::parser())]
    engines: Vec<run::EngineChoice>,
    /// The thread counts to run every problem with; `all` is every core
    #[arg(long, value_delimiter = ',', default_value = "1")]
    jobs: Vec<String>,
    /// The copy bound, overriding the one a problem names. `none` is a
    /// search that deepens until it decides or its time limit passes, as
    /// the command's default does (default: the problem's, else 3)
    #[arg(long, value_name = "N")]
    copies: Option<run::Bound>,
    /// How the focused engines pick the positive literal of every atom:
    /// `auto`, `rarer` or `factors`
    #[arg(long, default_value = "auto")]
    bias: run::BiasChoice,
    /// The copy bound of the forward search that the bias `auto` runs on
    /// a Horn program (default: the library's)
    #[arg(long)]
    forward_copies: Option<u32>,
    /// The most work the classical refutation may do after a search that
    /// did not prove a problem, 0 for none (default: the library's)
    #[arg(long, value_name = "N")]
    classical_work: Option<u64>,
    /// The most bytes a search may hold at once, 0 for no bound (default:
    /// the library's)
    #[arg(long, value_name = "BYTES")]
    memory_limit: Option<u64>,
    /// The net engine's links between two exact acyclicity tests
    /// (default: every link up to 200 occurrences, every fourth above)
    #[arg(long)]
    test_period: Option<u32>,
    /// The recursion limit of the search (default 2048), which the LLTP
    /// library's Petri nets with long markings reach
    #[arg(long)]
    recursion_limit: Option<u32>,
    /// Seconds one thread searches alone before a pool of the other
    /// `--jobs` threads searches beside it. The first to decide answers, as
    /// in the command's default. It takes effect from `--jobs 3` (default:
    /// every thread from the start)
    #[arg(value_parser = seconds, long, value_name = "SECONDS")]
    pool_after: Option<f64>,
    /// The most decided sequents the search's memo holds at once, 0 for
    /// no memo, to measure what the memo gains (default: the library's)
    #[arg(long, value_name = "N")]
    memo_limit: Option<u32>,
    /// The time limit per run, in seconds: CPU time for a run on one
    /// thread, wall-clock time for a run on more
    #[arg(value_parser = seconds, long, default_value_t = 60.0)]
    timeout: f64,
    /// Seconds a child may run past its time limit before it is killed,
    /// for the pool's teardown and the proof check. The kill counts
    /// wall-clock time from the end of the load, and gives a run on one
    /// thread twice its limit before the grace, since its CPU time falls
    /// behind while it waits for a CPU (default: a tenth of the limit plus
    /// five seconds)
    #[arg(value_parser = seconds, long, value_name = "SECONDS")]
    grace: Option<f64>,
    /// Seconds a child may take to load its problem, before its search
    /// starts and the time limit counts. A child that takes longer is
    /// killed
    #[arg(value_parser = seconds, long, value_name = "SECONDS", default_value_t = DEFAULT_LOAD_LIMIT)]
    load_limit: f64,
    /// How often to run a problem whose first run took less than
    /// `--repeat-under` seconds. The summary takes the median
    #[arg(long, default_value_t = 1)]
    repeat: u32,
    /// Repeat only runs faster than this many seconds
    #[arg(long, default_value_t = 1.0)]
    repeat_under: f64,
    /// Write the CSV here instead of to standard output (with --tools, to
    /// `tools.csv` by default)
    #[arg(long, short)]
    output: Option<PathBuf>,
    /// Append to the output file, writing the header only if it is empty
    #[arg(long, requires = "output")]
    append: bool,
    /// Skip every problem and configuration the output file already has a
    /// row for, to finish an interrupted run
    #[arg(long, requires = "append")]
    resume: bool,
    /// Run every problem with each of these provers instead of deduxit's
    /// engines in a child: `deduxit` (the command on one thread),
    /// `deduxit-default` (the command as a user runs it) and the other
    /// provers' drivers. BenchExec's `runexec` measures each process under
    /// --timeout and --memory-limit (default 4 GiB). A TPTP problem runs in
    /// each logic of --logics, with the tools that read TPTP (deduxit's
    /// two, `intuit` and `intuitr`, the last two in intuitionistic logic
    /// alone). The options of deduxit's engines are refused beside it
    #[arg(
        long,
        value_delimiter = ',',
        value_name = "TOOL",
        conflicts_with_all = ["engines", "jobs", "copies", "bias", "forward_copies",
            "classical_work", "test_period", "recursion_limit", "pool_after", "memo_limit",
            "repeat"]
    )]
    tools: Vec<String>,
    /// Run only the K-th of N shards of the problems, K from 1: every N-th
    /// problem in the order they are listed, so the N shards partition
    /// them. A shard runs every tool of its problems, and with --growing
    /// every size of its shapes
    #[arg(long, value_name = "K/N")]
    shard: Option<run::Shard>,
    /// With --tools, the directory of each run's input and log, which are
    /// removed after the run (default: one beside the output file)
    #[arg(long, value_name = "DIR", requires = "tools")]
    work: Option<PathBuf>,
}

/// The arguments of `one`.
#[derive(Args, Debug)]
pub struct OneArgs {
    /// The problem, as `run` names it (`family:NAME:SIZE:INDEX`,
    /// `lltp:PATH`, `spec:PATH`, `file:PATH:LINE`, `tptp:PATH`)
    #[arg(long)]
    problem: String,
    /// The mode to run in
    #[arg(long, default_value = "given")]
    mode: run::ModeChoice,
    /// The logic to run a TPTP problem in
    #[arg(long)]
    logic: Option<deduxit::ordinary::Logic>,
    /// The engine to run
    #[arg(long, value_parser = run::EngineChoice::parser())]
    engine: run::EngineChoice,
    /// The number of threads
    #[arg(long)]
    jobs: usize,
    /// The copy bound, overriding the problem's, or `none`
    #[arg(long)]
    copies: Option<run::Bound>,
    /// How the focused engines pick the positive literal of every atom
    #[arg(long, default_value = "auto")]
    bias: run::BiasChoice,
    /// The forward search's copy bound
    #[arg(long)]
    forward_copies: Option<u32>,
    /// The classical refutation's bound on work
    #[arg(long)]
    classical_work: Option<u64>,
    /// The memory bound in bytes, 0 for none
    #[arg(long)]
    memory_limit: Option<u64>,
    /// The net engine's test period
    #[arg(long)]
    test_period: Option<u32>,
    /// The recursion limit
    #[arg(long)]
    recursion_limit: Option<u32>,
    /// Seconds one thread searches alone before the pool searches beside it
    #[arg(value_parser = seconds, long)]
    pool_after: Option<f64>,
    /// The most entries of the memo, 0 for no memo
    #[arg(long)]
    memo_limit: Option<u32>,
    /// The time limit, in seconds: CPU time on one thread, wall-clock
    /// time on more
    #[arg(value_parser = seconds, long)]
    timeout: f64,
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::Run(args) => run::run(&args),
        Command::Summary {
            files,
            before,
            against,
            counters,
            strict,
        } => match against {
            _ if !before.is_empty() => compare::before(&before, &files),
            Some(file) => compare::against(&file, &files, counters),
            None => summary::summary(&files, strict),
        },
        Command::Ranking { files } => ranking::ranking(&files),
        Command::Families => {
            for family in deduxit::linear::families::FAMILIES {
                let sizes: Vec<String> = family.sizes.iter().map(u32::to_string).collect();
                println!("{} ({}): {}", family.name, sizes.join(","), family.summary);
                if !family.growth.is_empty() {
                    let growth: Vec<String> = family.growth.iter().map(u32::to_string).collect();
                    println!("  growing ({}): {}", growth.join(","), family.claim);
                }
            }
            Ok(())
        }
        Command::Instances { family, size } => instances(&family, &size),
        Command::One(args) => run::one(args),
        Command::Journeys => {
            for journey in journeys::JOURNEYS {
                println!("{}: {}", journey.name, journey.summary);
            }
            Ok(())
        }
        Command::Journey { name, repeat } => journeys::run(&name, repeat),
        Command::Ratchet {
            check,
            lower,
            ceilings,
            misses,
            record_misses,
            only,
            jobs,
            keep,
        } => {
            let action = match (check, lower) {
                (true, _) => ratchet::Action::Check,
                (_, true) => ratchet::Action::Lower,
                _ => ratchet::Action::Show,
            };
            ratchet::ratchet(
                action,
                &ceilings,
                &misses,
                record_misses,
                &only,
                jobs,
                keep.as_deref(),
            )
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::from(2)
        }
    }
}

/// Parses a number of seconds, refusing what no duration is: a negative
/// number, NaN or infinity.
fn seconds(text: &str) -> Result<f64, String> {
    let value: f64 = text
        .parse()
        .map_err(|_| format!("{text:?} is not a number of seconds"))?;
    std::time::Duration::try_from_secs_f64(value)
        .map(|_| value)
        .map_err(|_| format!("{text:?} is not a number of seconds a time limit can be"))
}

/// Prints the instances of the families named, every family when none
/// is, at the sizes given or each family's smallest default size, one
/// JSON object per line.
///
/// # Errors
///
/// A family that does not exist, a size it has no instance of, or a
/// sequent that cannot be written.
fn instances(names: &[String], sizes: &[u32]) -> anyhow::Result<()> {
    use std::io::Write as _;
    let families: Vec<&deduxit::linear::families::Family> = if names.is_empty() {
        deduxit::linear::families::FAMILIES.iter().collect()
    } else {
        names
            .iter()
            .map(|name| {
                deduxit::linear::families::find(name)
                    .ok_or_else(|| anyhow::anyhow!("no family {name}"))
            })
            .collect::<anyhow::Result<_>>()?
    };
    let mut out = std::io::stdout().lock();
    for family in families {
        let sizes = if sizes.is_empty() {
            &family.sizes[..1]
        } else {
            sizes
        };
        for &size in sizes {
            for index in 0..family.instances {
                let instance = family.instance(size, index)?;
                let line = serde_json::json!({
                    "name": instance.name,
                    "family": family.name,
                    "size": size,
                    "mode": instance.mode.name(),
                    "provable": instance.provable,
                    "sequent": instance.sequent,
                });
                writeln!(out, "{line}")?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    /// The clap definitions are consistent.
    #[test]
    fn arguments() {
        Cli::command().debug_assert();
    }
}
