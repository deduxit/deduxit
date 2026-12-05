// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Provers side by side (`run --tools`). Each problem runs with each tool
//! of a list, deduxit's command among them. Every tool gets the same time
//! and memory limit.
//!
//! Each run is a process of its own, measured by BenchExec's `runexec`: the
//! wall time, the CPU time and the peak memory of the process and its
//! children, in a cgroup with the memory limit.
//!
//! A tool is a [`Driver`]. It says whether the tool covers a problem's
//! fragment and mode, how the problem is written for it, its command line,
//! and how its verdict is read. A problem outside a tool's fragment is not
//! run: its row has the verdict `refused` and the reason `fragment`.
//!
//! A TPTP problem of ordinary logic runs in each logic asked for, with the
//! tools whose driver has an [`Ordinary`] part that decides the logic. Each
//! reads the problem's file as it is.

use crate::growth::{Ended, SKIPPED, TOOL_SERIES};
use crate::problems::{self, Problem, Reference, mode_name};
use crate::run::HEADER;
use crate::translate;
use anyhow::{Context, Result, anyhow, bail};
use deduxit::linear::{Fragment, Mode};
use deduxit::ordinary::{self, Logic};
use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

/// How a driver hands a problem to its tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// deduxit's command: an LLTP or `.spec` file as it is, anything else
    /// as the sequent's JSON.
    Deduxit,
    /// A file the translator writes, with this extension.
    Translated(&'static str),
}

/// One tool: its name in the CSV, the program on the path that runs it,
/// what it covers, how it reads a problem and how its answer is read.
pub struct Driver {
    /// The name of the `tool` column and of `--tools`.
    pub name: &'static str,
    /// The program, found on the path.
    pub program: &'static str,
    /// What the tool is, for the record of a run.
    pub summary: &'static str,
    /// Whether it runs a problem of this fragment in this mode.
    pub covers: fn(Fragment, Mode) -> bool,
    /// How the problem reaches it.
    pub input: Input,
    /// The problem in the tool's own syntax, for a translated input.
    pub translate: fn(&Problem) -> Result<String>,
    /// The arguments after the program, given the input file, the time
    /// limit in seconds and the memory limit in bytes.
    pub arguments: fn(&Path, &Problem, f64, u64) -> Vec<String>,
    /// The verdict, its reason and the engine, from the tool's output and
    /// exit status on the problem.
    pub read: fn(&str, i32, &Problem) -> Answer,
    /// Threads the tool runs: the `jobs` column.
    pub jobs: &'static str,
    /// Whether the tool checks a proof before it reports it.
    pub checks: bool,
    /// How the tool decides a TPTP problem of ordinary logic, if it reads
    /// one.
    pub ordinary: Option<Ordinary>,
}

/// How a tool decides a TPTP problem of ordinary logic. It reads the
/// problem's file as it is.
pub struct Ordinary {
    /// Whether it decides a problem in this logic.
    pub decides: fn(Logic) -> bool,
    /// Whether it reads first-order problems: a propositional tool is
    /// refused one for its fragment, where it would answer a parse error.
    pub first_order: bool,
    /// The arguments after the program, given the file, the logic, the time
    /// limit in seconds and the memory limit in bytes.
    pub arguments: fn(&Path, Logic, f64, u64) -> Vec<String>,
    /// The verdict and its reason, from the tool's output and exit status.
    pub read: fn(&str, i32) -> Answer,
}

/// A tool's answer on one problem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    /// `proved`, `unprovable`, `unknown` or `error`.
    pub verdict: &'static str,
    /// Why it is unknown or an error, else empty.
    pub reason: String,
    /// The engine that decided, where the tool names one.
    pub engine: String,
    /// The `checked` column of a refutation the driver checked itself, or
    /// `None`, where [`Driver::checks`] decides the column.
    pub checked: Option<String>,
}

impl Answer {
    /// An answer with a verdict and nothing else.
    pub fn plain(verdict: &'static str, reason: &str) -> Self {
        Self {
            verdict,
            reason: reason.to_owned(),
            engine: String::new(),
            checked: None,
        }
    }
}

/// Whether a mode is plain intuitionistic linear logic, neither affine nor
/// with Mix.
fn intuitionistic(mode: Mode) -> bool {
    mode.is_intuitionistic() && !mode.is_affine() && !mode.has_mix()
}

/// Whether a mode is plain classical linear logic.
fn classical(mode: Mode) -> bool {
    !mode.is_intuitionistic() && !mode.is_affine() && !mode.has_mix()
}

/// Whether a fragment has no quantifier. Every prover but deduxit and
/// LinearOne runs on such sequents alone: its translator writes an atom by
/// its index, which drops a first-order atom's arguments.
const fn propositional(fragment: Fragment) -> bool {
    !fragment.has_quantifiers()
}

/// Returns true: deduxit covers every problem the harness has.
const fn everything(_: Fragment, _: Mode) -> bool {
    true
}

/// Returns false: intuit and intuitR read no problem of linear logic, so
/// the linear parts of their drivers are never called.
const fn nothing(_: Fragment, _: Mode) -> bool {
    false
}

/// Returns true: deduxit decides every logic.
const fn every_logic(_: Logic) -> bool {
    true
}

/// Returns an empty text: deduxit reads its input itself.
fn untranslated(_: &Problem) -> Result<String> {
    Ok(String::new())
}

/// Returns the arguments of `deduxit prove linear` that both of deduxit's
/// columns pass: the input file and its format, the mode, the limits, and
/// JSON output.
fn deduxit_arguments(file: &Path, problem: &Problem, timeout: f64, memory: u64) -> Vec<String> {
    let format = match file.extension().and_then(|e| e.to_str()) {
        Some("p") => "lltp",
        Some("spec") => "spec",
        _ => "json",
    };
    let mut arguments: Vec<String> = ["prove", "linear", "--file"]
        .into_iter()
        .map(String::from)
        .chain([file.display().to_string()])
        .chain(["--input-format".into(), format.into()])
        .collect();
    // The mode as the columns have always run it: intuitionistic or
    // classical, with weakening and Mix where the problem has them, an
    // ordered problem's order left out.
    let problem_mode = problem.mode;
    let mut mode = if problem_mode.is_intuitionistic() {
        Mode::INTUITIONISTIC
    } else {
        Mode::CLASSICAL
    };
    if problem_mode.is_affine() {
        mode = mode.with_affine();
    }
    if problem_mode.has_mix() {
        mode = mode.with_mix();
    }
    arguments.extend(["--mode".into(), mode.name().into()]);
    arguments.extend([
        "--timeout".into(),
        format!("{timeout}s"),
        "--memory-limit".into(),
        format!("{memory}B"),
        // JSON, since an unprovable outcome holds the refutation that the
        // driver checks.
        "--format".into(),
        "json".into(),
        "--quiet".into(),
    ]);
    arguments
}

/// Returns the arguments of deduxit on one thread (`--deterministic`), whose
/// counters are a function of the input.
fn deduxit_one(file: &Path, problem: &Problem, timeout: f64, memory: u64) -> Vec<String> {
    let mut arguments = deduxit_arguments(file, problem, timeout, memory);
    arguments.push("--deterministic".into());
    arguments
}

/// Returns the arguments of `deduxit prove ordinary` on a TPTP problem in a logic,
/// with the limits and JSON output of [`deduxit_arguments`].
fn deduxit_ordinary(file: &Path, logic: Logic, timeout: f64, memory: u64) -> Vec<String> {
    [
        "prove",
        "ordinary",
        "--file",
        &file.display().to_string(),
        "--input-format",
        "tptp",
        "--logic",
        logic.name(),
        "--timeout",
        &format!("{timeout}s"),
        "--memory-limit",
        &format!("{memory}B"),
        "--format",
        "json",
        "--quiet",
    ]
    .map(String::from)
    .to_vec()
}

/// Returns the arguments of deduxit on one thread on a TPTP problem.
fn deduxit_ordinary_one(file: &Path, logic: Logic, timeout: f64, memory: u64) -> Vec<String> {
    let mut arguments = deduxit_ordinary(file, logic, timeout, memory);
    arguments.push("--deterministic".into());
    arguments
}

/// Reads intuit's or intuitR's verdict line, `+++ RESULT: Valid` or
/// `+++ RESULT: CounterSatisfiable`. Anything else is an error, named by
/// the output's last line, which holds a parse error's message.
fn intuit_read(output: &str, _: i32) -> Answer {
    if output.contains("+++ RESULT: Valid") {
        Answer::plain("proved", "")
    } else if output.contains("+++ RESULT: CounterSatisfiable") {
        Answer::plain("unprovable", "")
    } else {
        let last = output.lines().rev().find(|l| !l.trim().is_empty());
        Answer::plain("error", last.unwrap_or(""))
    }
}

/// Reads the answer of one of Jens Otten's connection provers from the
/// last line its driver prints, `verdict(theorem)`, `verdict(non-theorem)`
/// or `verdict(timeout)`; SWI-Prolog at its stacks' limit is the memory
/// limit.
fn cop_read(output: &str, _: i32) -> Answer {
    let verdict = output
        .lines()
        .rev()
        .find_map(|l| l.trim().strip_prefix("verdict(")?.strip_suffix(')'));
    match verdict {
        Some("theorem") => Answer::plain("proved", ""),
        Some("non-theorem") => Answer::plain("unprovable", ""),
        Some("timeout") => Answer::plain("unknown", "timeout"),
        _ if prolog_out_of_memory(output) => Answer::plain("unknown", "memory_limit"),
        _ => {
            let last = output.lines().rev().find(|l| !l.trim().is_empty());
            Answer::plain("error", last.unwrap_or(""))
        }
    }
}

/// Returns the arguments of a connection prover's command: the TPTP file,
/// the time limit in whole seconds (at least one), and the memory limit as
/// the limit of SWI-Prolog's stacks.
fn cop_arguments(file: &Path, _: Logic, timeout: f64, memory: u64) -> Vec<String> {
    vec![
        file.display().to_string(),
        format!("{timeout}"),
        memory.to_string(),
    ]
}

/// The driver of one of Jens Otten's connection provers on SWI-Prolog,
/// which reads a TPTP problem of ordinary logic and nothing of linear
/// logic.
const fn cop(name: &'static str, summary: &'static str, decides: fn(Logic) -> bool) -> Driver {
    Driver {
        name,
        program: name,
        summary,
        covers: nothing,
        input: Input::Translated("p"),
        translate: untranslated,
        arguments: |_, _, _, _| Vec::new(),
        read: |_, _, _| Answer::plain("error", "no problem of linear logic"),
        jobs: "1",
        checks: false,
        ordinary: Some(Ordinary {
            decides,
            first_order: true,
            arguments: cop_arguments,
            read: cop_read,
        }),
    }
}

/// Reads deduxit's answer from its exit status and its outcome in JSON,
/// as [`deduxit_answer`] does, and checks an unprovable verdict's
/// refutation with `Disproof::check` ([`refutation_checked`]).
fn deduxit_read(output: &str, status: i32, _: &Problem) -> Answer {
    let mut answer = deduxit_answer(output, status);
    if answer.verdict == "unprovable" {
        answer.checked = Some(refutation_checked(output));
    }
    answer
}

/// Reads deduxit's answer from its exit status (0 proved, 1 unprovable, 3
/// unknown, 2 an error) and its outcome in JSON, which gives the engine and
/// an unknown verdict's reason.
fn deduxit_answer(output: &str, status: i32) -> Answer {
    let line = output.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let outcome = output
        .lines()
        .find_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .unwrap_or_default();
    let text = |value: &serde_json::Value| value.as_str().unwrap_or("").to_owned();
    let engine = text(&outcome["engine"]);
    let (verdict, reason) = match status {
        0 => ("proved", String::new()),
        1 => ("unprovable", String::new()),
        3 => {
            // The reason is the bound that stopped the search, and its stop
            // is the time limit here. Without an outcome, the verdict line
            // names that bound in words first, and may name another after
            // it ("… at a copy bound of 410"), so the first one named wins.
            let reason = match text(&outcome["reason"]["kind"]).as_str() {
                "stopped" => "timeout".to_owned(),
                "" => {
                    let why = line.split_once("): ").map_or("", |(_, why)| why);
                    [
                        ("time limit", "timeout"),
                        ("memory", "memory_limit"),
                        ("copy bound", "copy_bound"),
                        ("recursion", "recursion_limit"),
                        ("work limit", "work_limit"),
                        ("index", "index_limit"),
                    ]
                    .iter()
                    .filter_map(|&(words, reason)| why.find(words).map(|at| (at, reason)))
                    .min_by_key(|&(at, _)| at)
                    .map_or(why, |(_, reason)| reason)
                    .to_owned()
                }
                kind => kind.to_owned(),
            };
            ("unknown", reason)
        }
        _ => ("error", line.to_owned()),
    };
    Answer {
        verdict,
        reason,
        engine,
        checked: None,
    }
}

/// Returns the `checked` column of deduxit's unprovable outcome, whose JSON
/// holds a disproof:
/// - `ok` where `Disproof::check` accepts the refutation;
/// - `failed: …` where it does not hold or cannot be read;
/// - empty for an exhausted search, which has nothing to check.
fn refutation_checked(output: &str) -> String {
    let read = output.lines().find_map(|l| {
        let mut document = serde_json::Deserializer::from_str(l);
        deduxit::wire::upgrade::<deduxit::linear::Disproof, _>(
            &mut document,
            &deduxit::Limits::default(),
        )
        .ok()
    });
    match read {
        Some(disproof) => crate::run::refutation_checked(&disproof),
        None => "failed: no disproof in the output".to_owned(),
    }
}

/// Every driver, deduxit's two columns first.
pub const DRIVERS: &[Driver] = &[
    Driver {
        name: "deduxit",
        program: "deduxit",
        summary: "deduxit prove linear --deterministic: one thread",
        covers: everything,
        input: Input::Deduxit,
        translate: untranslated,
        arguments: deduxit_one,
        read: deduxit_read,
        jobs: "1",
        checks: true,
        ordinary: Some(Ordinary {
            decides: every_logic,
            first_order: true,
            arguments: deduxit_ordinary_one,
            read: deduxit_answer,
        }),
    },
    Driver {
        name: "deduxit-default",
        program: "deduxit",
        summary: "deduxit prove linear as a user runs it: one thread, then a pool beside it",
        covers: everything,
        input: Input::Deduxit,
        translate: untranslated,
        arguments: deduxit_arguments,
        read: deduxit_read,
        jobs: "all",
        checks: true,
        ordinary: Some(Ordinary {
            decides: every_logic,
            first_order: true,
            arguments: deduxit_ordinary,
            read: deduxit_answer,
        }),
    },
    Driver {
        name: "click-and-collect",
        program: "click-and-collect",
        summary: "Click & coLLecT's automatic prover (focused search, exponential bound \
                  raised step by step), called as its web server's handler calls it",
        covers: |fragment, mode| classical(mode) && propositional(fragment),
        input: Input::Translated("txt"),
        translate: translate::click_and_collect,
        arguments: |file, _, timeout, _| {
            vec![
                file.display().to_string(),
                "--seconds".into(),
                timeout.to_string(),
            ]
        },
        read: |output, status, _| match status {
            0 => Answer::plain("proved", ""),
            1 => Answer::plain("unprovable", ""),
            3 => Answer::plain("unknown", "timeout"),
            _ => Answer::plain("error", output.lines().next().unwrap_or("")),
        },
        jobs: "1",
        checks: false,
        ordinary: None,
    },
    Driver {
        name: "maude-ill",
        program: "maude-ll",
        summary: "the Maude prover's focused system for ILL, its solve under the copy \
                  bound of its own script for the LLTP library",
        covers: |fragment, mode| intuitionistic(mode) && propositional(fragment),
        input: Input::Translated("maude"),
        translate: translate::maude_ill,
        arguments: |file, _, _, _| vec!["ill".into(), file.display().to_string()],
        read: |output, _, problem| {
            if output.contains("result Bool: true") {
                Answer::plain("proved", "")
            } else if output.contains("result Bool: false") {
                // The search under a copy bound is exhaustive only where no
                // `!` can be copied.
                if problem.sequent.fragment().has_exponentials() {
                    Answer::plain("unknown", "copy_bound")
                } else {
                    Answer::plain("unprovable", "")
                }
            } else {
                Answer::plain("error", maude_error(output))
            }
        },
        jobs: "1",
        checks: false,
        ordinary: None,
    },
    Driver {
        name: "maude-cll",
        program: "maude-ll",
        summary: "the Maude prover's focused system for classical LL, a search for a \
                  proof without a bound",
        covers: |fragment, mode| classical(mode) && propositional(fragment),
        input: Input::Translated("maude"),
        translate: translate::maude_cll,
        arguments: |file, _, _, _| vec!["cll".into(), file.display().to_string()],
        read: |output, _, _| {
            if output.contains("Solution 1") {
                Answer::plain("proved", "")
            } else if output.contains("No solution") {
                Answer::plain("unprovable", "")
            } else {
                Answer::plain("error", maude_error(output))
            }
        },
        jobs: "1",
        checks: false,
        ordinary: None,
    },
    Driver {
        name: "llprover-cll",
        program: "llprover",
        summary: "llprover's classical system cll(full), its default threshold of 5 cuts \
                  and contractions per path",
        covers: |fragment, mode| classical(mode) && propositional(fragment),
        input: Input::Translated("ll"),
        translate: translate::llprover_cll,
        arguments: prolog_arguments,
        read: llprover_read,
        jobs: "1",
        checks: false,
        ordinary: None,
    },
    Driver {
        name: "llprover-ill",
        program: "llprover",
        summary: "llprover's intuitionistic system ill(full), its default threshold of 5 \
                  cuts and contractions per path",
        covers: |fragment, mode| intuitionistic(mode) && propositional(fragment),
        input: Input::Translated("ll"),
        translate: translate::llprover_ill,
        arguments: prolog_arguments,
        read: llprover_read,
        jobs: "1",
        checks: false,
        ordinary: None,
    },
    Driver {
        name: "lintap",
        program: "lintap",
        summary: "linTAP on the ⅋ of the sequent's formulas, its exponential limit raised \
                  without end as its prove/1 does",
        covers: |fragment, mode| {
            classical(mode)
                && propositional(fragment)
                && !fragment.has_additives()
                && !fragment.has_additive_units()
        },
        input: Input::Translated("pl"),
        translate: translate::lintap,
        arguments: prolog_arguments,
        read: |output, status, _| match status {
            _ if prolog_out_of_memory(output) => Answer::plain("unknown", "out_of_memory"),
            0 => Answer::plain("proved", ""),
            1 => Answer::plain("unprovable", ""),
            _ => Answer::plain("error", output.lines().next().unwrap_or("")),
        },
        jobs: "1",
        checks: false,
        ordinary: None,
    },
    Driver {
        name: "linearone",
        program: "linearone",
        summary: "LinearOne's first_proof on the sequent, multiplicative intuitionistic, \
                  first-order",
        covers: |fragment, mode| intuitionistic(mode) && Fragment::MLL1.contains(fragment),
        input: Input::Translated("pl"),
        translate: translate::linearone,
        arguments: prolog_arguments,
        read: |output, status, _| match status {
            _ if prolog_out_of_memory(output) => Answer::plain("unknown", "out_of_memory"),
            0 => Answer::plain("proved", ""),
            1 => Answer::plain("unprovable", ""),
            _ => Answer::plain("error", output.lines().last().unwrap_or("")),
        },
        jobs: "1",
        checks: false,
        ordinary: None,
    },
    Driver {
        name: "sympli",
        program: "sympli",
        summary: "Sympli's inverse method on (⊗Γ) ⊸ A, its proofs validated by its own \
                  checker",
        covers: |fragment, mode| intuitionistic(mode) && propositional(fragment),
        input: Input::Translated("sym"),
        translate: translate::sympli,
        arguments: |file, _, _, _| vec![file.display().to_string()],
        read: |output, _, _| {
            if output.contains("certificate OK") {
                Answer::plain("proved", "")
            } else if output.contains("ABORT: Saturated") {
                Answer::plain("unprovable", "")
            } else {
                let error = output.lines().find(|l| l.to_lowercase().contains("error"));
                Answer::plain("error", error.unwrap_or(""))
            }
        },
        jobs: "1",
        checks: true,
        ordinary: None,
    },
    Driver {
        name: "lolli",
        program: "lolli",
        summary: "lolli's focused search under its default depth of 100",
        covers: |fragment, mode| classical(mode) && propositional(fragment),
        input: Input::Translated("txt"),
        translate: translate::lolli,
        arguments: |file, _, _, _| vec![file.display().to_string()],
        read: |output, _, _| {
            if output.contains("NOT PROVABLE") {
                Answer::plain("unknown", "depth")
            } else if output.contains("PROVABLE") {
                Answer::plain("proved", "")
            } else {
                Answer::plain("error", output.lines().next().unwrap_or(""))
            }
        },
        jobs: "1",
        checks: false,
        ordinary: None,
    },
    Driver {
        name: "apll-ll",
        program: "apll",
        summary: "APLL's focused backward search for LL under its default bound of 3 \
                  contractions",
        covers: |fragment, mode| classical(mode) && propositional(fragment),
        input: Input::Translated("txt"),
        translate: translate::apll_ll,
        arguments: |file, _, _, _| vec!["-t".into(), file.display().to_string()],
        read: apll_read,
        jobs: "1",
        checks: false,
        ordinary: None,
    },
    Driver {
        name: "apll-ill",
        program: "apll",
        summary: "APLL's focused backward search for ILL under its default bound of 3 \
                  contractions",
        covers: |fragment, mode| intuitionistic(mode) && propositional(fragment),
        input: Input::Translated("txt"),
        translate: translate::apll_ill,
        arguments: |file, _, _, _| vec!["-ill".into(), "-t".into(), file.display().to_string()],
        read: apll_read,
        jobs: "1",
        checks: false,
        ordinary: None,
    },
    Driver {
        name: "intuit",
        program: "intuit",
        summary: "intuit (Claessen and Rosén): intuitionistic propositional logic by a SAT \
                  solver and intuitionistic implications, on the TPTP file as it is",
        covers: nothing,
        input: Input::Translated("p"),
        translate: untranslated,
        arguments: |_, _, _, _| Vec::new(),
        read: |_, _, _| Answer::plain("error", "no problem of linear logic"),
        jobs: "1",
        checks: false,
        ordinary: Some(Ordinary {
            decides: |logic| logic == Logic::Intuitionistic,
            first_order: false,
            arguments: |file, _, _, _| vec![file.display().to_string()],
            read: intuit_read,
        }),
    },
    Driver {
        name: "intuitr",
        program: "intuitR",
        summary: "intuitR (Fiorentini): intuit with restarts, its default weak \
                  clausification, on the TPTP file as it is",
        covers: nothing,
        input: Input::Translated("p"),
        translate: untranslated,
        arguments: |_, _, _, _| Vec::new(),
        read: |_, _, _| Answer::plain("error", "no problem of linear logic"),
        jobs: "1",
        checks: false,
        ordinary: Some(Ordinary {
            decides: |logic| logic == Logic::Intuitionistic,
            first_order: false,
            arguments: |file, _, _, _| vec![file.display().to_string()],
            read: intuit_read,
        }),
    },
    cop(
        "leancop",
        "leanCoP 2.1 (Otten): clausal connection calculus for classical first-order logic, \
         its script's strategies with equality axioms added, on SWI-Prolog",
        |logic| logic == Logic::Classical,
    ),
    cop(
        "nanocop",
        "nanoCoP 2.0 (Otten): non-clausal connection calculus for classical first-order \
         logic, its script's strategies, on SWI-Prolog",
        |logic| logic == Logic::Classical,
    ),
    cop(
        "nanocopi",
        "nanoCoP-i 2.0 (Otten): non-clausal connection calculus for intuitionistic \
         first-order logic, its script's strategies, on SWI-Prolog",
        |logic| logic == Logic::Intuitionistic,
    ),
    cop(
        "ileancop",
        "iLeanCoP 1.2 (Otten): clausal connection calculus for intuitionistic first-order \
         logic with prefixes, its script's strategies, on SWI-Prolog in place of ECLiPSe",
        |logic| logic == Logic::Intuitionistic,
    ),
];

/// Reads APLL's answer from the line before its time: `P` is provable, `N`
/// refuted by a search that never met its bound, and `-` the bound met.
fn apll_read(output: &str, _: i32, _: &Problem) -> Answer {
    let mut lines = output.lines().rev().filter(|l| !l.trim().is_empty());
    let _time = lines.next();
    match lines.next().map(str::trim) {
        Some("P") => Answer::plain("proved", ""),
        Some("N") => Answer::plain("unprovable", ""),
        Some("-") => Answer::plain("unknown", "bound"),
        _ => Answer::plain("error", output.lines().next().unwrap_or("")),
    }
}

/// Returns the arguments of a prover on SWI-Prolog: the file, and the
/// memory limit as the limit of its stacks. SWI-Prolog's own default limit
/// is 1 GiB.
fn prolog_arguments(file: &Path, _: &Problem, _: f64, memory: u64) -> Vec<String> {
    vec![file.display().to_string(), memory.to_string()]
}

/// Whether SWI-Prolog stopped at its stacks' limit.
fn prolog_out_of_memory(output: &str) -> bool {
    output.contains("Stack limit") || output.contains("resource_error")
}

/// Reads llprover's verdict line. A failure is a refutation only where the
/// sequent has no `!` or `?`. With one, the failure may be the search's
/// threshold.
fn llprover_read(output: &str, _: i32, problem: &Problem) -> Answer {
    if prolog_out_of_memory(output) {
        Answer::plain("unknown", "out_of_memory")
    } else if output.contains("Succeed in proving") {
        Answer::plain("proved", "")
    } else if output.contains("Fail to prove") {
        if problem.sequent.fragment().has_exponentials() {
            Answer::plain("unknown", "threshold")
        } else {
            Answer::plain("unprovable", "")
        }
    } else {
        let error = output.lines().find(|l| l.to_lowercase().contains("error"));
        Answer::plain("error", error.unwrap_or(""))
    }
}

/// Returns Maude's first warning or error line, else its output's first
/// line that is not blank.
fn maude_error(output: &str) -> &str {
    let mut lines = output.lines().filter(|l| !l.trim().is_empty());
    output
        .lines()
        .find(|l| l.starts_with("Warning") || l.starts_with("Error"))
        .or_else(|| lines.next())
        .unwrap_or("")
}

/// Returns the driver of a tool's name.
pub fn driver(name: &str) -> Result<&'static Driver> {
    DRIVERS.iter().find(|d| d.name == name).ok_or_else(|| {
        let names: Vec<&str> = DRIVERS.iter().map(|d| d.name).collect();
        anyhow!("no tool `{name}`; the tools are {}", names.join(", "))
    })
}

/// What `runexec` measured of one run.
#[derive(Debug, Default)]
struct Measured {
    /// Wall time in milliseconds.
    wall_ms: f64,
    /// CPU time in milliseconds, children included.
    cpu_ms: f64,
    /// The cgroup's peak memory in bytes.
    peak_bytes: u64,
    /// The exit status, or 128 plus the signal that ended the process.
    status: i32,
    /// Why runexec ended the process (`walltime`, `memory`, …), or empty
    /// when it ended by itself.
    terminated: String,
}

/// Reads `runexec`'s `key=value` lines.
fn measured(stdout: &str) -> Measured {
    let mut m = Measured::default();
    // runexec writes durations as seconds with an `s`, memory with a `B`.
    let number = |v: &str| v.trim_end_matches(['s', 'B']).parse::<f64>().unwrap_or(0.0);
    for (key, value) in stdout.lines().filter_map(|l| l.split_once('=')) {
        match key {
            "walltime" => m.wall_ms = number(value) * 1000.0,
            "cputime" => m.cpu_ms = number(value) * 1000.0,
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a count of bytes runexec wrote as an integer"
            )]
            "memory" => m.peak_bytes = number(value) as u64,
            "returnvalue" => m.status = value.parse().unwrap_or(-1),
            "exitsignal" => m.status = 128 + value.parse::<i32>().unwrap_or(0),
            "terminationreason" => value.clone_into(&mut m.terminated),
            _ => {}
        }
    }
    m
}

/// Returns the tool's own output in runexec's log. runexec writes the
/// command line and a line of dashes first; the output follows them.
fn tool_output(log: &str) -> &str {
    let dashes = "-".repeat(80);
    log.split_once(dashes.as_str())
        .map_or(log, |(_, rest)| rest.trim_start_matches('\n'))
}

/// The settings of a comparison run, which every row and the run's record
/// name.
pub struct Settings<'a> {
    /// The tools, in the order each problem runs them.
    pub drivers: Vec<&'static Driver>,
    /// The logics a TPTP problem of ordinary logic runs in.
    pub logics: Vec<Logic>,
    /// The time limit in seconds, the same for every tool.
    pub timeout: f64,
    /// The memory limit in bytes, the same for every tool.
    pub memory: u64,
    /// Seconds a tool may run past the limit before runexec ends it, so
    /// that deduxit's own stop answers first.
    pub grace: f64,
    /// The directory of the runs' inputs and logs. A run's part is removed
    /// after the run, and the directory when the comparison ends.
    pub work: &'a Path,
    /// Each tool's version, from the record of the tools that the
    /// environment names.
    pub versions: std::collections::HashMap<String, String>,
}

/// Runs every problem with every tool and writes a row per pair into
/// `out`. It skips the pairs whose key (source, family, problem, mode,
/// tool) is in `done`. With `growing`, a family's larger sizes past a
/// series' end get a `skipped` row and are not run.
pub fn run(
    references: &[Reference],
    settings: &Settings,
    done: &HashSet<String>,
    mut growing: Option<Ended>,
    out: &mut dyn Write,
) -> Result<()> {
    std::fs::create_dir_all(settings.work)?;
    let total = references
        .iter()
        .map(|r| {
            if r.is_ordinary() {
                settings.logics.len()
            } else {
                1
            }
        })
        .sum::<usize>()
        * settings.drivers.len();
    let start = Instant::now();
    let (mut count, mut ran) = (0, 0);
    for reference in references {
        // What the problem runs in: its mode, or each logic for a problem of
        // ordinary logic. The `mode` column holds the name.
        let runs: Vec<(&str, Option<Logic>)> = if reference.is_ordinary() {
            settings
                .logics
                .iter()
                .map(|&logic| (logic.name(), Some(logic)))
                .collect()
        } else {
            vec![(mode_name(reference.mode), None)]
        };
        let key = |mode: &str, tool: &str| {
            [
                reference.source,
                &reference.family,
                &reference.name,
                mode,
                tool,
            ]
            .join(",")
        };
        let pairs = runs.len() * settings.drivers.len();
        if runs.iter().all(|&(mode, _)| {
            settings
                .drivers
                .iter()
                .all(|d| done.contains(&key(mode, d.name)))
        }) {
            count += pairs;
            continue;
        }
        let index = reference.index.map_or(String::new(), |i| i.to_string());
        let series = |tool| {
            [
                reference.family.clone(),
                index.clone(),
                mode_name(reference.mode).to_owned(),
                tool,
            ]
        };
        let skipped = |growing: &Option<Ended>, tool: &str| {
            growing
                .as_ref()
                .filter(|_| reference.source == "family")
                .and_then(|e| e.skipped(&series(tool.to_owned()).each_ref().map(String::as_str)))
        };
        let problem = if reference.is_ordinary() {
            problems::load_ordinary(&reference.id).map(Loaded::Ordinary)
        } else {
            problems::load(&reference.id).map(Loaded::Linear)
        };
        for &(mode, logic) in &runs {
            for driver in &settings.drivers {
                count += 1;
                if done.contains(&key(mode, driver.name)) {
                    continue;
                }
                if let Some(reason) = skipped(&growing, driver.name) {
                    let filled = [("verdict", SKIPPED.to_owned()), ("reason", reason)];
                    writeln!(
                        out,
                        "{}",
                        full_row(reference, mode, driver, settings, &filled)
                    )?;
                    continue;
                }
                ran += 1;
                let row = match (&problem, logic) {
                    (Ok(Loaded::Linear(problem)), _) => one(reference, problem, driver, settings)?,
                    (Ok(Loaded::Ordinary(problem)), Some(logic)) => {
                        one_ordinary(reference, problem, logic, driver, settings)?
                    }
                    (Ok(Loaded::Ordinary(_)), None) => {
                        bail!("{} is ordinary logic, which runs in a logic", reference.id)
                    }
                    (Err(error), _) => vec![
                        ("verdict", "error".into()),
                        ("reason", crate::run::clean(&format!("{error:#}"))),
                    ],
                };
                let line = full_row(reference, mode, driver, settings, &row);
                writeln!(out, "{line}")?;
                out.flush()?;
                let get = |name: &str| {
                    row.iter()
                        .find(|(n, _)| *n == name)
                        .map_or("", |(_, v)| v.as_str())
                };
                if let Some(growing) = &mut growing
                    && reference.source == "family"
                {
                    growing.record(
                        &series(driver.name.to_owned())
                            .each_ref()
                            .map(String::as_str),
                        &reference.size.map_or(String::new(), |s| s.to_string()),
                        get("verdict"),
                        get("reason"),
                        crate::run::measured_ms(get("limit_clock"), get("time_ms"), get("cpu_ms")),
                        settings.timeout,
                    );
                }
                let left = start.elapsed().as_secs_f64() / f64::from(ran) * (total - count) as f64;
                eprintln!(
                    "[{count}/{total}] {}/{} ({mode}) {}: {} {} {} ms, about {:.0} min left",
                    reference.family,
                    reference.name,
                    driver.name,
                    get("verdict"),
                    get("reason"),
                    get("time_ms"),
                    left / 60.0,
                );
            }
        }
    }
    Ok(())
}

/// A problem as loaded for the tools: linear, or a TPTP problem of
/// ordinary logic.
enum Loaded {
    /// A problem of linear logic.
    Linear(Problem),
    /// A TPTP problem of ordinary logic.
    Ordinary(ordinary::Problem),
}

/// Runs one problem with one tool and returns the row's fields that
/// depend on the run.
fn one(
    reference: &Reference,
    problem: &Problem,
    driver: &Driver,
    settings: &Settings,
) -> Result<Vec<(&'static str, String)>> {
    let fragment = problem.sequent.fragment();
    let expected = match problem.expected {
        Some(true) => "provable",
        Some(false) => "unprovable",
        None => "",
    };
    let mut row = vec![
        ("expected", expected.to_owned()),
        ("fragment", fragment.name_in(problem.mode).to_string()),
    ];
    row.push(("occurrences", problem.sequent.occurrences().to_string()));
    if !(driver.covers)(fragment, problem.mode) {
        row.extend([("verdict", "refused".into()), ("reason", "fragment".into())]);
        return Ok(row);
    }
    let dir = work_dir(settings, driver)?;
    let started = Instant::now();
    let input = match driver.input {
        Input::Deduxit if matches!(reference.source, "lltp" | "spec") => {
            PathBuf::from(reference.id.split_once(':').map_or("", |(_, path)| path))
        }
        Input::Deduxit => {
            let file = dir.join("problem.json");
            std::fs::write(&file, serde_json::to_string(&problem.sequent)?)?;
            file
        }
        Input::Translated(extension) => match (driver.translate)(problem) {
            Ok(text) => {
                let file = dir.join(format!("problem.{extension}"));
                std::fs::write(&file, text)?;
                file
            }
            Err(error) => {
                row.extend([
                    ("verdict", "refused".into()),
                    (
                        "reason",
                        crate::run::clean(&format!("translation: {error:#}")),
                    ),
                ]);
                return Ok(row);
            }
        },
    };
    let translate_ms = started.elapsed().as_secs_f64() * 1000.0;
    let input = std::path::absolute(&input)?;
    let arguments = (driver.arguments)(&input, problem, settings.timeout, settings.memory);
    execute(
        reference,
        driver,
        settings,
        &arguments,
        translate_ms,
        row,
        |output, status| (driver.read)(output, status, problem),
    )
}

/// Runs a TPTP problem of ordinary logic in a logic with one tool and
/// returns the row's fields that depend on the run. The tool reads the
/// problem's file as it is.
fn one_ordinary(
    reference: &Reference,
    problem: &ordinary::Problem,
    logic: Logic,
    driver: &Driver,
    settings: &Settings,
) -> Result<Vec<(&'static str, String)>> {
    let row = vec![(
        "expected",
        crate::ordinary::expected(problem.status, logic).to_owned(),
    )];
    let first_order = problem.sequent.formulas().is_first_order();
    let Some(tool) = driver
        .ordinary
        .as_ref()
        .filter(|o| (o.decides)(logic) && (o.first_order || !first_order))
    else {
        let mut row = row;
        row.extend([("verdict", "refused".into()), ("reason", "fragment".into())]);
        return Ok(row);
    };
    let path = reference.id.split_once(':').map_or("", |(_, path)| path);
    let input = std::path::absolute(path)?;
    work_dir(settings, driver)?;
    let arguments = (tool.arguments)(&input, logic, settings.timeout, settings.memory);
    execute(reference, driver, settings, &arguments, 0.0, row, tool.read)
}

/// Returns the empty directory of a tool's run, made afresh.
fn work_dir(settings: &Settings, driver: &Driver) -> Result<PathBuf> {
    let dir = settings.work.join(driver.name);
    if dir.exists() {
        std::fs::remove_dir_all(&dir)?;
    }
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Runs the tool under `runexec` with the arguments in its work directory,
/// reads its answer with `read`, and returns `row` with the run's fields
/// added. The directory is removed after the run.
fn execute(
    reference: &Reference,
    driver: &Driver,
    settings: &Settings,
    arguments: &[String],
    translate_ms: f64,
    mut row: Vec<(&'static str, String)>,
    read: impl Fn(&str, i32) -> Answer,
) -> Result<Vec<(&'static str, String)>> {
    let dir = settings.work.join(driver.name);
    let log = dir.join("output.log");
    // A tool on one thread is limited in CPU time, as deduxit's engines
    // are, with twice the limit in wall-clock time so that waiting for a
    // CPU does not end it. A tool's own time limit, which some use to
    // plan their strategies, stays its own clock.
    let limit = settings.timeout + settings.grace;
    let limits = if driver.jobs == "1" {
        vec![
            "--timelimit".to_owned(),
            format!("{}", limit.ceil()),
            "--walltimelimit".to_owned(),
            format!("{}", (settings.timeout + limit).ceil()),
        ]
    } else {
        vec!["--walltimelimit".to_owned(), format!("{}", limit.ceil())]
    };
    let result = Command::new("runexec")
        .args(["--no-container", "--quiet"])
        .args(&limits)
        .arg("--memlimit")
        .arg(settings.memory.to_string())
        .arg("--output")
        .arg(&log)
        .arg("--dir")
        .arg(&dir)
        .arg("--")
        .arg(driver.program)
        .args(arguments)
        .output()
        .context("starting runexec, which BenchExec provides")?;
    let m = measured(&String::from_utf8_lossy(&result.stdout));
    let log = std::fs::read_to_string(&log).unwrap_or_default();
    if !result.status.success() || m.wall_ms == 0.0 && m.terminated.is_empty() {
        bail!(
            "runexec failed on {} with {}: {}",
            reference.id,
            driver.name,
            String::from_utf8_lossy(&result.stderr).trim()
        );
    }
    let answer = match m.terminated.as_str() {
        "" => read(tool_output(&log), m.status),
        "memory" => Answer::plain("unknown", "out_of_memory"),
        "walltime" | "cputime" => Answer::plain("unknown", "timeout"),
        other => Answer::plain("unknown", other),
    };
    let raw = tool_output(&log)
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("");
    let checked = match (&answer.checked, answer.verdict, driver.checks) {
        (Some(checked), _, _) => checked.clone(),
        (None, "proved", true) => "ok".to_owned(),
        (None, "proved", false) => "unchecked: no checker".to_owned(),
        _ => String::new(),
    };
    row.extend([
        ("verdict", answer.verdict.into()),
        ("reason", crate::run::clean(&answer.reason)),
        ("checked", checked),
        ("engine", answer.engine),
        ("time_ms", format!("{:.1}", m.wall_ms)),
        ("cpu_ms", format!("{:.1}", m.cpu_ms)),
        ("translate_ms", format!("{translate_ms:.1}")),
        ("peak_bytes", m.peak_bytes.to_string()),
        (
            "raw",
            crate::run::clean(raw.chars().take(120).collect::<String>().trim()),
        ),
    ]);
    std::fs::remove_dir_all(&dir)?;
    Ok(row)
}

/// Returns the whole CSV row of one run: the problem's columns, the mode
/// or logic it ran in, the driver's, the settings' and the run's.
fn full_row(
    reference: &Reference,
    mode: &str,
    driver: &Driver,
    settings: &Settings,
    filled: &[(&str, String)],
) -> String {
    let problem = [
        ("source", reference.source.to_owned()),
        ("family", reference.family.clone()),
        (
            "size",
            reference.size.map_or(String::new(), |s| s.to_string()),
        ),
        (
            "index",
            reference.index.map_or(String::new(), |i| i.to_string()),
        ),
        ("problem", reference.name.clone()),
        ("mode", mode.to_owned()),
        ("jobs", driver.jobs.to_owned()),
        (
            "limit_clock",
            if driver.jobs == "1" { "cpu" } else { "wall" }.to_owned(),
        ),
        ("timeout_s", settings.timeout.to_string()),
        ("run", "0".into()),
        ("memory_limit", settings.memory.to_string()),
        ("tool", driver.name.to_owned()),
        (
            "tool_version",
            settings
                .versions
                .get(driver.name)
                .cloned()
                .unwrap_or_default(),
        ),
    ];
    HEADER
        .split(',')
        .map(|column| {
            filled
                .iter()
                .chain(problem.iter())
                .find(|(name, _)| *name == column)
                .map_or("", |(_, value)| value.as_str())
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// The memory limit of every tool, 4 GiB, when `--memory-limit` is absent
/// or 0.
pub const DEFAULT_MEMORY: u64 = 4 << 30;

/// Seconds past the time limit before runexec ends a run. deduxit stops
/// itself at the limit and needs a moment to say so.
const GRACE: f64 = 1.0;

/// The environment variable naming the record of the tools: a JSON object
/// from each tool's name to its version, source and licence. The flake
/// writes it beside the tools.
const TOOLS_RECORD: &str = "DEDUXIT_COMPARISON_TOOLS";

/// Runs `run --tools`: the problems listed with every tool named. It writes
/// the rows to the output, appending and resuming as `run` does, and the
/// record of the run beside it, `NAME.env.json`.
pub fn main(args: &crate::RunArgs, references: Vec<Reference>) -> Result<()> {
    let drivers = args
        .tools
        .iter()
        .map(|name| driver(name))
        .collect::<Result<Vec<_>>>()?;
    let tools: serde_json::Value = match std::env::var_os(TOOLS_RECORD) {
        Some(path) => serde_json::from_str(&std::fs::read_to_string(&path)?)
            .with_context(|| format!("reading {}", Path::new(&path).display()))?,
        None => serde_json::Value::Null,
    };
    let versions = drivers
        .iter()
        .filter_map(|d| {
            let version = tools.get(d.name)?.get("version")?.as_str()?;
            Some((d.name.to_owned(), version.to_owned()))
        })
        .collect();
    let output = args
        .output
        .clone()
        .unwrap_or_else(|| PathBuf::from("tools.csv"));
    let work = args
        .work
        .clone()
        .unwrap_or_else(|| output.with_extension("work"));
    let settings = Settings {
        drivers,
        logics: args.logics.clone(),
        timeout: args.timeout,
        memory: args
            .memory_limit
            .filter(|&m| m > 0)
            .unwrap_or(DEFAULT_MEMORY),
        grace: GRACE,
        work: &work,
        versions,
    };
    let done = if args.resume {
        done(&output)?
    } else {
        HashSet::new()
    };
    let file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(args.append)
        .truncate(!args.append)
        .open(&output)
        .with_context(|| format!("opening {}", output.display()))?;
    let empty = file.metadata()?.len() == 0;
    let mut out = std::io::BufWriter::new(file);
    if empty {
        writeln!(out, "{HEADER}")?;
    }
    record(&output.with_extension("env.json"), &settings, &tools)?;
    let ended = if args.resume && args.growing {
        Ended::read(&output, &TOOL_SERIES)?
    } else {
        Ended::default()
    };
    let result = run(
        &references,
        &settings,
        &done,
        args.growing.then_some(ended),
        &mut out,
    );
    std::fs::remove_dir_all(&work).ok();
    result
}

/// Returns the problems and tools that a file of `run --tools` has a row
/// for, each as its source, family, problem, mode and tool joined by
/// commas.
fn done(path: &Path) -> Result<HashSet<String>> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Ok(HashSet::new());
    };
    let mut lines = text.lines();
    if lines.next().unwrap_or("") != HEADER {
        bail!(
            "{} has other columns than this version writes; resume into a new file",
            path.display()
        );
    }
    let columns: Vec<&str> = HEADER.split(',').collect();
    let key: Vec<usize> = ["source", "family", "problem", "mode", "tool"]
        .iter()
        .filter_map(|name| columns.iter().position(|c| c == name))
        .collect();
    Ok(lines
        .map(|line| {
            let fields: Vec<&str> = line.split(',').collect();
            key.iter()
                .map(|&i| fields.get(i).copied().unwrap_or(""))
                .collect::<Vec<_>>()
                .join(",")
        })
        .collect())
}

/// Writes the record of a run, as the run sees it:
/// - the command line and the limits;
/// - every tool with its program, summary and source record;
/// - deduxit's version, and its commit where `DEDUXIT_COMMIT` names it;
/// - the machine: processor, the CPUs this process may use, memory and
///   kernel.
fn record(path: &Path, settings: &Settings, tools: &serde_json::Value) -> Result<()> {
    let read = |file: &str| std::fs::read_to_string(file).unwrap_or_default();
    let cpuinfo = read("/proc/cpuinfo");
    let processor = cpuinfo
        .lines()
        .find_map(|l| l.strip_prefix("model name"))
        .map_or("", |l| l.trim_start_matches([' ', '\t', ':']));
    let memory = read("/proc/meminfo")
        .lines()
        .find_map(|l| l.strip_prefix("MemTotal:"))
        .map_or(String::new(), |m| m.trim().to_owned());
    let allowed = read("/proc/self/status")
        .lines()
        .find_map(|l| l.strip_prefix("Cpus_allowed_list:"))
        .map_or(String::new(), |c| c.trim().to_owned());
    let version = |program: &str| {
        Command::new(program)
            .arg("--version")
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
            .unwrap_or_default()
    };
    let record = serde_json::json!({
        "command": std::env::args().collect::<Vec<_>>(),
        "timeout_s": settings.timeout,
        "memory_limit_bytes": settings.memory,
        "grace_s": settings.grace,
        "measured_by": format!("runexec {}", version("runexec")),
        "deduxit": version("deduxit"),
        "deduxit_commit": std::env::var("DEDUXIT_COMMIT").unwrap_or_default(),
        "tools": settings.drivers.iter().map(|d| serde_json::json!({
            "name": d.name,
            "program": d.program,
            "summary": d.summary,
            "source": tools.get(d.name).cloned().unwrap_or_default(),
        })).collect::<Vec<_>>(),
        "machine": {
            "processor": processor,
            "cpus_allowed": allowed,
            "memory": memory,
            "kernel": read("/proc/sys/kernel/osrelease").trim(),
        },
    });
    std::fs::write(path, serde_json::to_string_pretty(&record)? + "\n")
        .with_context(|| format!("writing {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// deduxit's unprovable outcome is checked by its refutation: `ok`
    /// where it holds, `failed: …` where a planted change breaks it, and
    /// empty for an exhausted search.
    #[test]
    fn deduxit_s_refutations_are_checked() {
        let outcome = |input: &str, mode: Mode| {
            let sequent: deduxit::linear::Sequent = input.parse().unwrap();
            let outcome =
                deduxit::linear::prove(&sequent, mode, &deduxit::linear::Options::default())
                    .unwrap();
            serde_json::to_string(&outcome).unwrap()
        };
        let counted = outcome("!d, !((c * d * d) -o 1) |- c * c", Mode::CLASSICAL);
        assert!(counted.contains(r#""kind":"one_sided""#), "{counted}");
        assert_eq!(refutation_checked(&counted), "ok");
        let wrong = counted.replace(r#""least":2,"most":2"#, r#""least":1,"most":2"#);
        assert_ne!(wrong, counted);
        assert!(refutation_checked(&wrong).starts_with("failed: "));
        let net = outcome(
            "!(a -o a * a), !(a * c -o b * c), a |- b",
            Mode::INTUITIONISTIC,
        );
        assert!(net.contains(r#""kind":"state_equation""#), "{net}");
        assert_eq!(refutation_checked(&net), "ok");
        let exhausted = outcome("A & B |- A * B", Mode::CLASSICAL);
        assert_eq!(refutation_checked(&exhausted), "");
    }

    /// intuit's and intuitR's result lines are read as verdicts, and an
    /// output without one is an error named by its last line.
    #[test]
    fn intuit_s_result_lines_are_read() {
        let valid = "+++ Proving.\n+++ RESULT: Valid (intuitionistically)\n";
        assert_eq!(intuit_read(valid, 0), Answer::plain("proved", ""));
        let countermodel = "+++ RESULT: CounterSatisfiable (intuitionistically)\n\
                            Prover time:         0.000 sec\n";
        assert_eq!(
            intuit_read(countermodel, 0),
            Answer::plain("unprovable", "")
        );
        let parse = "+++ Reading file 'p.p'...\nintuitR: user error (parse error)\n\n";
        assert_eq!(
            intuit_read(parse, 1),
            Answer::plain("error", "intuitR: user error (parse error)")
        );
    }

    /// The reason is the bound that stopped the search. From an outcome it
    /// is the outcome's kind, even where the search deepened its copy bound
    /// before it met the recursion limit. From a verdict line it is the
    /// bound named first, not a copy bound named after it.
    #[test]
    fn deduxit_reason_is_the_bound_named_first() {
        let problem = Problem {
            sequent: "|- a".parse().unwrap(),
            mode: Mode::CLASSICAL,
            expected: None,
            copies: None,
            witness_depth: None,
        };
        let chain: deduxit::linear::Sequent =
            "!(p0 -o p1 & p2), !(p1 -o p2 & p3), !(p2 -o p3 & p4), \
                                      !(p3 -o p4 & p5), p0 |- p5"
                .parse()
                .unwrap();
        let options = deduxit::linear::Options::default()
            .with_copies(None)
            .with_engine(Some(deduxit::linear::Engine::Focus));
        let limits = deduxit::Limits::default().with_recursion_depth(4);
        let outcome =
            deduxit::linear::prove_within(&chain, Mode::CLASSICAL, &options, &limits, |_| false)
                .unwrap();
        let json = serde_json::to_string(&outcome).unwrap();
        assert_eq!(
            deduxit_read(&json, 3, &problem).reason,
            "recursion_limit",
            "{json}"
        );
        let line = "unknown (classical MELL, focus engine): the recursion limit of 2048 was \
                    reached after 0.30s at a copy bound of 410; raise it with --recursion-limit N";
        assert_eq!(deduxit_read(line, 3, &problem).reason, "recursion_limit");
        let line = "unknown (classical MELL, focus engine): the copy bound of 3 was reached \
                    after 1.00ms; raise it with --copies N";
        assert_eq!(deduxit_read(line, 3, &problem).reason, "copy_bound");
    }
}
