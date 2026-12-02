// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The journeys: small, deterministic runs of the library's hot paths.
//! They cover searches of the target set's rows and of the families, the
//! readers, the checker, a derivation, the renderers, a batch and
//! ordinary logic. The ratchet counts their instructions under callgrind
//! and compares the counts with committed ceilings.
//!
//! Each journey prepares its input first, then does the work it measures
//! inside [`measured`], which callgrind's `--toggle-collect` counts alone.
//! Every search runs on one thread, so a count is a function of the build
//! and the input.

/// The journeys of the linear suite beyond its searches.
mod linear_logic;
/// The journeys of ordinary logic's own engines.
mod ordinary_logic;
/// The journeys of modal logic, lambda-terms, rule files and the
/// workspace.
mod other_suites;

use anyhow::{Context, Result, bail};
use deduxit::export::{latex, svg, typst};
use deduxit::linear::search::batch;
use deduxit::linear::{Bias, Engine};
use deduxit::ordinary::{self, Logic, Translation};
use deduxit::view::{TextOptions, ViewOptions};
use deduxit::{
    Limits,
    linear::{Mode, Options, Proof, Sequent, Verdict},
};
use std::fmt::Write as _;
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

/// One journey.
pub struct Journey {
    /// The name the ratchet's file and the command use.
    pub name: &'static str,
    /// What it runs, for the listing.
    pub summary: &'static str,
    /// The run: its preparation, then its measured part in [`measured`].
    pub run: fn() -> Result<()>,
}

/// Every journey, in the order of the ceilings' file.
pub static JOURNEYS: &[Journey] = &[
    Journey {
        name: "search-qbf-20-2",
        summary: "the target set's qbf/20#2, the focused engine",
        run: || search_family("qbf", 20, 2),
    },
    Journey {
        name: "search-chain-128",
        summary: "the target set's chain/128, the focused engine with many copies",
        run: || search_family("chain", 128, 0),
    },
    Journey {
        name: "search-partition-no-5",
        summary: "the target set's partition-no/5, a refutation of the focused engine",
        run: || search_family("partition-no", 5, 0),
    },
    Journey {
        name: "search-wide-m2-256",
        summary: "wide-m2/256, every literal twice, the net engine",
        run: || search_net("wide-m2", 256),
    },
    Journey {
        name: "search-spec-chain",
        summary: "the reachability of the read-spec journey's chain, the Horn engine in affine mode",
        run: search_spec,
    },
    Journey {
        name: "search-chain-64-intuitionistic",
        summary: "chain/64 in intuitionistic mode, the two-sided engine",
        run: || search_intuitionistic("chain", 64),
    },
    Journey {
        name: "search-additive-14",
        summary: "additive/14, the additive path",
        run: || search_family("additive", 14, 0),
    },
    Journey {
        name: "read-text",
        summary: "the text syntax: wide-m1/2048 printed and read back",
        run: read_text,
    },
    Journey {
        name: "read-json",
        summary: "the JSON form of a sequent: wide-m1/2048",
        run: read_json,
    },
    Journey {
        name: "read-lltp",
        summary: "an LLTP problem of 2 000 clauses",
        run: read_lltp,
    },
    Journey {
        name: "read-tptp",
        summary: "a TPTP problem of 2 000 formulas",
        run: read_tptp,
    },
    Journey {
        name: "read-spec",
        summary: "a coverability problem of 2 000 rules in Mist's format",
        run: read_spec,
    },
    Journey {
        name: "check-qbf-20-2",
        summary: "the checker on the proof of qbf/20#2",
        run: || check("qbf", 20, 2, None),
    },
    Journey {
        name: "check-wide-m1-2048",
        summary: "the checker on the net engine's proof of wide-m1/2048",
        run: || check("wide-m1", 2048, 0, Some(Engine::Net)),
    },
    Journey {
        name: "derivation-chain-64",
        summary: "the derivation of chain/64's proof, built and written as text",
        run: derivation,
    },
    Journey {
        name: "render-latex",
        summary: "LaTeX of the derivation of chain/64",
        run: || render(Render::Latex),
    },
    Journey {
        name: "render-typst",
        summary: "Typst of the derivation of chain/64",
        run: || render(Render::Typst),
    },
    Journey {
        name: "render-svg",
        summary: "SVG of the derivation of chain/64",
        run: || render(Render::Svg),
    },
    Journey {
        name: "batch-families",
        summary: "a batch of the propositional families' smallest instances, one sequent per worker, each on one thread",
        run: batch,
    },
    Journey {
        name: "ordinary-pigeons",
        summary: "ordinary logic: a classical pigeonhole formula translated, proved, read back to LK and checked",
        run: ordinary,
    },
    Journey {
        name: "ordinary-sat-classical",
        summary: "the SAT method in classical logic on a pigeonhole formula, its clausal proof checked",
        run: ordinary_logic::sat_classical,
    },
    Journey {
        name: "ordinary-sat-intuitionistic",
        summary: "the SAT method in intuitionistic logic on ILTP's SYJ202, its derivation read off and checked",
        run: ordinary_logic::sat_intuitionistic,
    },
    Journey {
        name: "ordinary-ljt",
        summary: "LJT on Korn and Kreitz's formula (ILTP's SYJ205), its derivation checked",
        run: ordinary_logic::ljt,
    },
    Journey {
        name: "ordinary-connection-classical",
        summary: "the classical connection prover on a first-order chain, its derivation of LK checked",
        run: ordinary_logic::connection_classical,
    },
    Journey {
        name: "ordinary-connection-intuitionistic",
        summary: "the intuitionistic connection prover on a nest of implications, its derivation of LJ checked",
        run: ordinary_logic::connection_intuitionistic,
    },
    Journey {
        name: "ordinary-resolution",
        summary: "propositional resolution by saturation on pigeonhole clauses, its refutation checked",
        run: ordinary_logic::resolution,
    },
    Journey {
        name: "ordinary-resolution-first-order",
        summary: "first-order resolution on a first-order chain, its refutation checked and read back",
        run: ordinary_logic::resolution_first_order,
    },
    Journey {
        name: "ordinary-models",
        summary: "the finite model search in classical logic, a structure of three elements checked",
        run: ordinary_logic::models_finite,
    },
    Journey {
        name: "ordinary-kripke",
        summary: "the Kripke model search in intuitionistic logic, the model checked",
        run: ordinary_logic::models_kripke,
    },
    Journey {
        name: "session-ordinary",
        summary: "a session of classical logic: candidates everywhere, invertible steps applied, the rest closed",
        run: ordinary_logic::session,
    },
    Journey {
        name: "search-chain-fo-32",
        summary: "chain-fo/32, a first-order search of the focused engine",
        run: linear_logic::search_first_order,
    },
    Journey {
        name: "search-inverse",
        summary: "contraction/16#0, the inverse method forced",
        run: linear_logic::search_inverse,
    },
    Journey {
        name: "check-saturated",
        summary: "the check of the inverse method's saturated set refuting contraction/8#1",
        run: linear_logic::check_saturated,
    },
    Journey {
        name: "cut-elimination",
        summary: "cut elimination on a proof of !a ⊢ a ⊗ … ⊗ a through a cut on !a",
        run: linear_logic::cut_elimination,
    },
    Journey {
        name: "session-linear",
        summary: "a session in classical MALL on 16 conjuncts: candidates everywhere, invertible steps applied, the rest closed",
        run: linear_logic::session,
    },
    Journey {
        name: "session-linear-first-order",
        summary: "a first-order session in classical linear logic: 200 ∀ steps, then 200 ∃ steps with open witnesses, through apply",
        run: linear_logic::session_first_order,
    },
    Journey {
        name: "modal-tableau",
        summary: "the modal tableau in K on Halpern and Moses's formula, its countermodel checked",
        run: other_suites::modal_tableau,
    },
    Journey {
        name: "lambda-check",
        summary: "the type checker on a simply typed term of 4 000 nested redexes",
        run: other_suites::lambda_check,
    },
    Journey {
        name: "lambda-reduce",
        summary: "β-reduction of such a term of 100 redexes to its normal form, each term reached checked",
        run: other_suites::lambda_reduce,
    },
    Journey {
        name: "lambda-inhabit",
        summary: "the terms of a → … → a found, listed, counted and checked",
        run: other_suites::lambda_inhabit,
    },
    Journey {
        name: "session-rules",
        summary: "a session in natural deduction (NJ): candidates, →I and ∧I applied, the rest closed",
        run: other_suites::rules_session,
    },
    Journey {
        name: "rules-check",
        summary: "the checker of a rule file on a derivation of LK of a pigeonhole formula",
        run: other_suites::rules_check,
    },
    Journey {
        name: "workspace-run",
        summary: "a workspace that decides a chain of implications in intuitionistic logic, its promise checked",
        run: other_suites::workspace,
    },
    Journey {
        name: "refute-classical",
        summary: "the classical refuter on 176 triples of 44 atoms under ?, the search at copy bound 1",
        run: refute_classical,
    },
    Journey {
        name: "race-set-up",
        summary: "the race's set-up on chain/24576 in intuitionistic mode, four threads, stopped at its first poll",
        run: race_set_up,
    },
];

/// Runs `work` and returns its result. This is the part of a journey that
/// callgrind counts, and it records the part's wall-clock time. It is
/// never inlined, so that callgrind sees it by name.
#[inline(never)]
pub fn measured<R>(work: impl FnOnce() -> R) -> R {
    let start = Instant::now();
    let result = black_box(work());
    ELAPSED.store(
        u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX),
        Ordering::Relaxed,
    );
    result
}

/// The wall-clock time of the last [`measured`] part, in nanoseconds.
static ELAPSED: AtomicU64 = AtomicU64::new(0);

/// Runs the named journey once, or `repeat` times printing the wall-clock
/// time of each measured part in nanoseconds on a line of its own.
pub fn run(name: &str, repeat: Option<u32>) -> Result<()> {
    let Some(journey) = JOURNEYS.iter().find(|j| j.name == name) else {
        bail!("no journey {name:?}; `deduxit-bench journeys` lists them");
    };
    match repeat {
        None => (journey.run)(),
        Some(n) => {
            for _ in 0..n {
                (journey.run)()?;
                println!("{}", ELAPSED.load(Ordering::Relaxed));
            }
            Ok(())
        }
    }
}

/// Returns the options of a search of the target set: one thread, the
/// problem's copy bound or the default, and no check (the checker has
/// journeys of its own).
///
/// With exponentials the default bias runs two searches in turns, whose
/// waiting thread wakes on a clock, so a count would depend on the time.
/// Such a journey runs the rarer literal's search alone.
fn options(sequent: &Sequent, copies: Option<u32>) -> Options {
    let bias = if sequent.fragment().has_exponentials() {
        Bias::Rarer
    } else {
        Bias::Auto
    };
    Options::default()
        .with_jobs(1)
        .with_bias(bias)
        .with_copies(Some(copies.unwrap_or(Options::DEFAULT_COPIES)))
        .with_check(false)
}

/// Returns the options of a search inside another call (a session's
/// close, the embedding of ordinary logic): one thread, and the rarer
/// literal's search alone, whose count is a function of the input.
fn deterministic() -> Options {
    Options::default().with_jobs(1).with_bias(Bias::Rarer)
}

/// Returns an instance of a family.
fn instance(family: &str, size: u32, index: u32) -> Result<deduxit::linear::families::Instance> {
    let family =
        deduxit::linear::families::find(family).with_context(|| format!("no family {family}"))?;
    Ok(family.instance(size, index)?)
}

/// Decides an instance of a family as the target set does.
fn search_family(family: &str, size: u32, index: u32) -> Result<()> {
    let problem = instance(family, size, index)?;
    let options = options(&problem.sequent, problem.copies);
    let outcome = measured(|| deduxit::linear::prove(&problem.sequent, problem.mode, &options))?;
    decided(outcome.verdict(), problem.provable)
}

/// Decides an instance of a family on the net engine. The journey forces
/// it, since the library gives a classical sequent to the net engine only
/// after the focused engines stop on it.
fn search_net(family: &str, size: u32) -> Result<()> {
    let problem = instance(family, size, 0)?;
    let options = options(&problem.sequent, problem.copies).with_engine(Some(Engine::Net));
    let outcome = measured(|| deduxit::linear::prove(&problem.sequent, problem.mode, &options))?;
    decided(outcome.verdict(), problem.provable)
}

/// Decides an instance of a family in intuitionistic mode.
fn search_intuitionistic(family: &str, size: u32) -> Result<()> {
    let problem = instance(family, size, 0)?;
    let mut mode = Mode::INTUITIONISTIC;
    if problem.mode.is_affine() {
        mode = mode.with_affine();
    }
    if problem.mode.has_mix() {
        mode = mode.with_mix();
    }
    let options = options(&problem.sequent, problem.copies);
    let outcome = measured(|| deduxit::linear::prove(&problem.sequent, mode, &options))?;
    decided(outcome.verdict(), problem.provable)
}

/// Decides `⊢ ?(l ⊗ l ⊗ l), …`, 176 triples of literals over 44 atoms
/// drawn by a fixed generator: the search ends at copy bound 1, and the
/// classical refuter finds a literal false in every triple (a random
/// 3-SAT instance), which is what is measured beside the short search.
fn refute_classical() -> Result<()> {
    let mut state: u64 = 5;
    let mut next = |n: u64| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) % n
    };
    let mut triples = Vec::with_capacity(176);
    for _ in 0..176 {
        let mut literals = Vec::with_capacity(3);
        for _ in 0..3 {
            let neg = if next(2) == 0 { "~" } else { "" };
            literals.push(format!("{neg}a{}", next(44)));
        }
        triples.push(format!("?({})", literals.join(" * ")));
    }
    let sequent: Sequent = format!("|- {}", triples.join(", ")).parse()?;
    let options = Options::default().with_copies(Some(1));
    let outcome = measured(|| deduxit::linear::prove(&sequent, Mode::CLASSICAL, &options))?;
    decided(outcome.verdict(), false)
}

/// Races the search of a chain of 24 576 links in intuitionistic mode on
/// four threads, the pool never added and the stop asked at the first
/// poll: what is measured is the set-up's passes (the fragment, the
/// reading, the dispatch), which the race makes before any engine polls.
fn race_set_up() -> Result<()> {
    use deduxit::Reason;
    use deduxit::linear::search::race;
    use deduxit::linear::{Forest, Goal};
    let problem = instance("chain", 24_576, 0)?;
    let forest = Forest::new(&problem.sequent)?;
    let options = Options::default().with_jobs(4);
    let outcome = measured(|| {
        race(
            Goal::conclusion(&forest),
            Mode::INTUITIONISTIC,
            &options,
            &Limits::default(),
            |_| false,
            |_| true,
        )
    })?;
    match outcome.verdict() {
        Verdict::Unknown(Reason::Stopped) => Ok(()),
        other => bail!("expected the stop, got {other:?}"),
    }
}

/// Fails unless the verdict is the one expected, since a journey that
/// stops deciding measures something else.
fn decided(verdict: &Verdict, provable: bool) -> Result<()> {
    match verdict {
        Verdict::Proved(_) if provable => Ok(()),
        Verdict::Unprovable(_) if !provable => Ok(()),
        other => bail!(
            "expected {}, got {other:?}",
            if provable { "a proof" } else { "a refutation" }
        ),
    }
}

/// Returns a proof of a provable instance of a family.
fn proof(family: &str, size: u32, index: u32) -> Result<Proof> {
    proof_by(family, size, index, None)
}

/// Returns the proof of an instance by `engine`, or by the engine the
/// library picks.
fn proof_by(family: &str, size: u32, index: u32, engine: Option<Engine>) -> Result<Proof> {
    let problem = instance(family, size, index)?;
    match deduxit::linear::prove(
        &problem.sequent,
        problem.mode,
        &options(&problem.sequent, problem.copies).with_engine(engine),
    )?
    .into_verdict()
    {
        Verdict::Proved(proof) => Ok(*proof),
        other => bail!("{family}/{size}: {other:?}"),
    }
}

/// Returns the sequent the text and JSON readers' journeys read.
fn wide() -> Result<Sequent> {
    Ok(instance("wide-m1", 2048, 0)?.sequent)
}

/// Reads a sequent's text.
fn read_text() -> Result<()> {
    let text = wide()?.to_string();
    measured(|| text.parse::<Sequent>())?;
    Ok(())
}

/// Reads a sequent's JSON form.
fn read_json() -> Result<()> {
    let json = serde_json::to_string(&wide()?)?;
    measured(|| serde_json::from_str::<Sequent>(&json))?;
    Ok(())
}

/// The number of clauses, formulas or rules of the readers' problems.
const LINES: usize = 2000;

/// Reads an LLTP problem of a chain of clauses.
fn read_lltp() -> Result<()> {
    let mut text = String::from("% Status : Theorem\n");
    for i in 0..LINES {
        writeln!(
            text,
            "fof(c{i}, axiom, !(p{i} -o (p{} * (q{i} | ~q{i})))).",
            i + 1
        )?;
    }
    writeln!(
        text,
        "fof(start, axiom, p0).\nfof(goal, conjecture, p{LINES})."
    )?;
    measured(|| deduxit::linear::lltp::read(&text, &Limits::default()))?;
    Ok(())
}

/// Reads a TPTP problem of a chain of implications.
fn read_tptp() -> Result<()> {
    let mut text = String::from("% Status : Theorem\n");
    for i in 0..LINES {
        writeln!(text, "fof(a{i}, axiom, (p{i} => (p{} & ~ ~ q{i}))).", i + 1)?;
    }
    writeln!(text, "fof(c, conjecture, (p0 => p{LINES})).")?;
    measured(|| ordinary::read_tptp(&text, &Limits::default()))?;
    Ok(())
}

/// Returns a coverability problem of a chain of transitions, each moving
/// the one token on, so the last place is reachable.
fn spec() -> Result<String> {
    let mut text = String::from("vars\n");
    for i in 0..=LINES {
        write!(text, " v{i}")?;
    }
    text.push_str("\n\nrules\n");
    for i in 0..LINES {
        writeln!(
            text,
            "v{i} >= 1 -> v{i}' = v{i}-1, v{}' = v{}+1;",
            i + 1,
            i + 1
        )?;
    }
    text.push_str("\ninit\nv0=1");
    for i in 1..=LINES {
        write!(text, ", v{i}=0")?;
    }
    writeln!(text, "\n\ntarget\nv{LINES} >= 1")?;
    Ok(text)
}

/// Reads a coverability problem.
fn read_spec() -> Result<()> {
    let text = spec()?;
    measured(|| deduxit::linear::mist::read(&text, &Limits::default()))?;
    Ok(())
}

/// Decides a coverability problem as the harness does, in intuitionistic
/// affine mode.
fn search_spec() -> Result<()> {
    let problem = deduxit::linear::mist::read(&spec()?, &Limits::default())?;
    let mode = Mode::INTUITIONISTIC.with_affine();
    let options = options(&problem.sequent, None);
    let outcome = measured(|| deduxit::linear::prove(&problem.sequent, mode, &options))?;
    decided(outcome.verdict(), true)
}

/// Checks the proof of a provable instance of a family, found by `engine`
/// or by the engine the library picks.
fn check(family: &str, size: u32, index: u32, engine: Option<Engine>) -> Result<()> {
    let proof = proof_by(family, size, index, engine)?;
    measured(|| proof.check(Mode::CLASSICAL))?;
    Ok(())
}

/// Builds a derivation and writes it as text.
fn derivation() -> Result<()> {
    let proof = proof("chain", 64, 0)?;
    measured(|| -> Result<usize> {
        let derivation =
            proof.derivation_within(&ViewOptions::default(), &Limits::default(), |_| false)?;
        let mut text = String::new();
        derivation.write_text(&TextOptions::default(), &mut text, |_| false)?;
        Ok(text.len())
    })?;
    Ok(())
}

/// The renderers a journey measures.
enum Render {
    /// `export::latex`.
    Latex,
    /// `export::typst`.
    Typst,
    /// `export::svg`.
    Svg,
}

/// Returns what a renderer's `write` makes of a derivation.
fn written(write: impl FnOnce(&mut String) -> Result<(), deduxit::Error>) -> String {
    let mut out = String::new();
    write(&mut out).expect("a string takes any text and nothing stops");
    out
}

/// Renders the derivation of a proof.
fn render(format: Render) -> Result<()> {
    let proof = proof("chain", 64, 0)?;
    let derivation = proof.derivation()?;
    let length = measured(|| match format {
        Render::Latex => {
            written(|out| latex::write(&derivation, &latex::Options::default(), out, |_| false))
                .len()
        }
        Render::Typst => {
            written(|out| typst::write(&derivation, &typst::Options::default(), out, |_| false))
                .len()
        }
        Render::Svg => {
            written(|out| svg::write(&derivation, &svg::Style::default(), out, |_| false)).len()
        }
    });
    black_box(length);
    Ok(())
}

/// Decides the smallest instance of each family of [`BATCHED`] as one
/// batch.
fn batch() -> Result<()> {
    // A fixed list of propositional families: a family added to the
    // library stays out, so that the count measures the same batch.
    let mut problems: Vec<batch::Problem> = Vec::new();
    for family in deduxit::linear::families::FAMILIES {
        let problem = family.instance(family.sizes[0], 0)?;
        if BATCHED.contains(&family.name) {
            problems.push(batch::Problem::new(
                problem.name,
                problem.sequent,
                Some(problem.mode),
            ));
        }
    }
    let options = batch::Options::default().with_cores(batch::Cores::Across);
    // The rarer literal's search alone for every problem, as `options`
    // picks it with exponentials.
    let search = Options::default()
        .with_jobs(1)
        .with_bias(Bias::Rarer)
        .with_check(false);
    let decided =
        measured(|| batch::prove(problems, &options, &search, &Limits::default()).count());
    black_box(decided);
    Ok(())
}

/// The families whose smallest instances `batch-families` batches.
const BATCHED: [&str; 17] = [
    "3-partition-yes",
    "3-partition-no",
    "3-partition-mll-yes",
    "3-partition-mll-no",
    "partition-yes",
    "partition-no",
    "qbf",
    "wide-m1",
    "wide-m2",
    "wide-m3",
    "wide-m4",
    "mix",
    "counter",
    "counter-over",
    "growing",
    "chain",
    "additive",
];

/// Decides a classical pigeonhole formula through its translation, reads
/// the proof back to LK and checks it.
fn ordinary() -> Result<()> {
    // Three pigeons in two holes: some hole holds two of them.
    let p = |i: u32, h: u32| format!("p{i}{h}");
    let choices: Vec<String> = (0..3)
        .map(|i| format!("({} \\/ {})", p(i, 0), p(i, 1)))
        .collect();
    let mut text = choices.join(", ");
    text.push_str(" |- ");
    let mut clashes = Vec::new();
    for h in 0..2 {
        for i in 0..3 {
            for j in i + 1..3 {
                clashes.push(format!("({} /\\ {})", p(i, h), p(j, h)));
            }
        }
    }
    text.push_str(&clashes.join(" \\/ "));
    let sequent: ordinary::Sequent = text.parse()?;
    // The image's search options, from a translation outside the measured
    // part. `decide` translates again inside it.
    let image = ordinary::translate(
        &sequent,
        Logic::Classical,
        Translation::Affine,
        &Limits::default(),
    )?;
    let search = options(image.sequent(), None);
    let logic = ordinary::Options::new(Logic::Classical)
        .with_translation(Some(Translation::Affine))
        .with_embedding(search);
    measured(|| -> Result<()> {
        let outcome = ordinary::decide_within(&sequent, &logic, &Limits::default(), |_| false)?;
        let ordinary::Verdict::Valid(_) = outcome.verdict() else {
            bail!("the pigeonhole formula is valid: {:?}", outcome.verdict());
        };
        Ok(())
    })
}
