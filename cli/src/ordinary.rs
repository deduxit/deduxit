// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Ordinary logic on the command line: a formula or sequent of classical,
//! intuitionistic or minimal logic read under `--logic`, translated into
//! linear logic, decided there, and its proof read back as LK or LJ.

use crate::argument_parsing::{Format, InputFormat, ProveArgs, Tree};
use crate::io::{self, Most, admit, bound, refused};
use crate::limit::Deadline;
use crate::prove::{Ended, Stop, advice, stopped, unknown};
use crate::show::{Show, Shown, every_steps, lambda_json, lambda_line, not_built};
use crate::{Status, catch_interrupt, interrupted};
use anyhow::{Result, anyhow, bail};
use deduxit::Reason;
use deduxit::linear::proofs::Sides;
use deduxit::linear::search::{Outcome, Verdict};
use deduxit::ordinary::{self, Derivation, Image, Logic, Method, Translation, ljt, sat};
use deduxit::view::{Structural, ViewOptions};
use deduxit::{
    Error, ErrorKind, Limits, Phase, Refusal, Settings,
    linear::{Forest, Proof},
};
use std::fmt::Write;
use std::time::{Duration, Instant};

/// Returns the ordinary sequent `text` holds in `format`: text in the
/// syntax of ordinary logic (a parse error points into `text`), or a TPTP
/// problem, refused at the first subformula past `most` occurrences.
///
/// # Errors
///
/// Text that is no ordinary sequent, with a caret under the place, no
/// TPTP problem, or one past `most`.
pub(crate) fn sequent_in(
    text: &str,
    format: InputFormat,
    most: crate::io::Most,
) -> Result<ordinary::Sequent> {
    let within = bound(most);
    let sequent = match format {
        // The library's error says that the text is no TPTP problem.
        InputFormat::Tptp => {
            ordinary::read_tptp(text, &within)
                .map_err(|e| refused(e, most))?
                .sequent
        }
        InputFormat::Text | InputFormat::Auto | InputFormat::Lines => {
            ordinary::Sequent::parse_within(text, &within).map_err(|e| match e {
                Error::Parse(_) => crate::parse_error(text, e),
                e => refused(e, most),
            })?
        }
        _ => bail!(
            "--logic reads text (one sequent, or one per line with --input-format lines) or TPTP problems"
        ),
    };
    Ok(sequent)
}

/// Returns `sequent` with the equality axioms as its last hypotheses where
/// it uses `=`, within `most`: `prove`, its batch, `interact` and `grade`
/// decide, prove by hand and grade the one sequent so, and every
/// derivation shows them. The transformations and `resolve` take the
/// sequent as written.
///
/// # Errors
///
/// The axioms past `most`.
pub(crate) fn with_equality(
    sequent: ordinary::Sequent,
    most: crate::io::Most,
) -> Result<ordinary::Sequent> {
    Ok(ordinary::equality::with_axioms(&sequent, &bound(most))
        .map_err(|e| refused(e, most))?
        .unwrap_or(sequent))
}

/// Returns what a verdict line adds for a derivation whose conclusion's
/// last `axioms` hypotheses are the equality axioms: nothing for none.
pub(crate) fn axioms_note(axioms: usize) -> String {
    match axioms {
        0 => String::new(),
        n => format!(", its last {n} hypotheses the equality axioms"),
    }
}

/// Returns how many of the last hypotheses of the ordinary sequent an
/// image translates are equality axioms.
pub(crate) fn image_axioms(image: &Image) -> usize {
    let sequent = image.ordinary();
    ordinary::equality::axiom_count(sequent.formulas(), sequent.left())
}

/// Returns how many of the last hypotheses of the derivation of a valid
/// outcome are equality axioms: `0` without a derivation.
fn outcome_axioms(outcome: &ordinary::Outcome) -> usize {
    match &outcome.verdict {
        ordinary::Verdict::Valid(ordinary::Evidence::Derivation(derivation)) => {
            ordinary::equality::axiom_count(derivation.formulas(), derivation.sequent().0)
        }
        _ => 0,
    }
}

/// Returns the image of an ordinary sequent in the logic, under the
/// translation, that `options` give, refused past `most` occurrences.
///
/// # Errors
///
/// The translation's error: one that does not decide the logic, more
/// than one formula right of `⊢` in intuitionistic or minimal logic, or
/// an image past `most`.
pub(crate) fn image(
    options: &ordinary::Options,
    sequent: &ordinary::Sequent,
    most: crate::io::Most,
) -> Result<Image> {
    ordinary::translate(sequent, options.logic, options.translation(), &bound(most))
        .map_err(|e| refused(e, most))
}

/// Returns the image of an ordinary sequent under the translation
/// `options` choose, with the image's forest, refused past
/// `limits.occurrences`.
///
/// # Errors
///
/// As [`image`], and an image past the bound.
pub(crate) fn translated(
    options: &ordinary::Options,
    sequent: &ordinary::Sequent,
    limits: &Limits,
) -> Result<(Forest, Image)> {
    let most = Most::of(limits);
    let image = image(options, sequent, most)?;
    let sequent = admit(image.sequent().clone(), most)?;
    Ok((Forest::from_owned(sequent, &bound(most))?, image))
}

/// Refuses `--translation` and `--linear`, which name the embedding,
/// beside a choice of LJT.
///
/// # Errors
///
/// Either flag beside `--method ljt` or `sat`, or beside a settings
/// file's `ordinary.method` of either.
pub(crate) fn method_given(args: &ProveArgs, options: &ordinary::Options) -> Result<()> {
    if let Some(
        method @ (Method::Ljt
        | Method::Sat
        | Method::Connection
        | Method::Grounding
        | Method::Models),
    ) = options.method
        && (args.logic.translation.is_some() || args.linear)
    {
        bail!(
            "--translation and --linear name the embedding, and {} decides without one: leave \
             them out, or give --method embedding",
            by(method)
        );
    }
    Ok(())
}

/// Returns how the verdict line names a method that decides without the
/// embedding: `LJT` or `the SAT solver`.
pub(crate) const fn by(method: Method) -> &'static str {
    match method {
        Method::Sat => "the SAT solver",
        Method::Table => "its truth table",
        Method::Tableau => "a tableau",
        Method::Connection => "the connection prover",
        Method::Grounding => "grounding",
        Method::Models => "the model search",
        Method::Embedding => "the embedding",
        _ => "LJT",
    }
}

/// Decides an ordinary sequent by a method other than the embedding, as
/// the options' method for it says, until `stop` says to stop. With no
/// method given, the SAT solver takes LJT's derivation where LJT gives one,
/// as the library's default does; a first-order sequent with no method
/// given is the library's default's ([`by_library`]) and never reaches it.
pub(crate) fn decide_natively(
    options: &ordinary::Options,
    sequent: &ordinary::Sequent,
    search: &deduxit::linear::search::Options,
    limits: &deduxit::Limits,
    stop: impl FnMut(deduxit::Progress) -> bool,
) -> Result<ordinary::Outcome, Error> {
    let logic = options.logic;
    // The embedding searches as the run does.
    let options = &options.clone().with_embedding(search.clone());
    match options.method_for(sequent) {
        Method::Grounding => ordinary::decide_within(
            sequent,
            &options.clone().with_method(Some(Method::Grounding)),
            limits,
            stop,
        ),
        Method::Connection => ordinary::connection::decide(sequent, options, limits, stop)
            .map(ordinary::Outcome::from),
        Method::Models => {
            ordinary::models::decide(sequent, options, limits, stop).map(ordinary::Outcome::from)
        }
        Method::Sat if options.method.is_none() => {
            sat::decide_preferring_ljt(sequent, logic, limits, stop).map(ordinary::Outcome::from)
        }
        Method::Sat => sat::decide(sequent, logic, limits, stop).map(ordinary::Outcome::from),
        Method::Table | Method::Tableau => ordinary::decide_within(sequent, options, limits, stop),
        _ => ljt::decide(sequent, logic, limits, stop).map(ordinary::Outcome::from),
    }
}

/// What deciding an ordinary sequent by its own method leaves to its
/// caller.
pub(crate) enum Native {
    /// The outcome, when its search began, and whether the search had
    /// decided and its read-back or a check had begun, where a stop ended
    /// it.
    Decided(Box<ordinary::Outcome>, Instant, bool),
    /// No outcome: the table or the tableau stopped. The line of the
    /// unknown verdict.
    Stopped(String),
    /// The logic's default ended at a bound, and the embedding decides in
    /// its place.
    GivesWay(GaveWay),
    /// The SAT solver decided a classical sequent by default, and the
    /// embedding is asked for its evidence within [`bounded`]; where it
    /// gives none, this outcome is the answer. The instant is the search's
    /// start.
    Solved(Box<ordinary::Outcome>, Instant),
}

/// Why the logic's default gave way to the embedding: the method and its
/// reason, or nothing where it did not run.
pub(crate) type GaveWay = Option<String>;

/// Returns whether the options' method is the classical default, the SAT
/// solver that keeps the embedding's evidence where the embedding gives
/// it within [`bounded`].
pub(crate) fn keeps_evidence(options: &ordinary::Options, sequent: &ordinary::Sequent) -> bool {
    options.method.is_none()
        && options.method_for(sequent) == Method::Sat
        && options.logic == Logic::Classical
}

/// Returns the limits of the embedding's translation and search for the
/// evidence of a sequent the SAT solver decided: at most
/// [`ordinary::EVIDENCE_WORK`] occurrences and units of work, or the
/// caller's bounds where they are lower, as the library's default has them.
pub(crate) fn bounded(limits: &Limits) -> Limits {
    let most = ordinary::EVIDENCE_WORK;
    limits
        .with_work(Some(limits.work.map_or(most, |w| w.min(most))))
        .with_occurrences(Some(limits.occurrences.map_or(most, |o| o.min(most))))
}

/// What the embedding gives for a sequent the SAT solver decided.
pub(crate) enum Embedded {
    /// No evidence: no verdict, or a proof whose derivation of LK a bound
    /// or the stop refused. The solver's outcome is written.
    Nothing,
    /// The derivation of LK of its proof, read back and checked.
    Derivation(Box<Derivation>),
    /// A refutation of the image.
    Refutation,
}

/// Gives the embedding's ordinary outcome the countermodel of the SAT
/// solver that decided first, where its refutation gave none (one by
/// exhaustion or by a count), as the library's default does.
pub(crate) fn solver_model(outcome: &mut ordinary::Outcome, solved: Option<&ordinary::Outcome>) {
    if let (ordinary::Verdict::NotValid(None), Some(solved)) = (&outcome.verdict, solved)
        && let Some(found) = solved
            .verdict
            .counterexample()
            .and_then(ordinary::Counterexample::kripke)
    {
        outcome.verdict = ordinary::Verdict::NotValid(Some(found.clone().into()));
    }
}

/// Returns the checker's refusal of a derivation the library read back
/// from the command's own proof as what it is: a defect of deduxit, not a
/// fault of the input (the library maps its own read-backs so; the command
/// reads back itself).
fn read_back_fault(error: Error) -> anyhow::Error {
    anyhow!(error)
        .context("the derivation read back fails its check, a defect of deduxit to report")
}

/// Returns what the embedding's `outcome` on the image gives for a
/// sequent the SAT solver `solved`, as the library's default asks.
pub(crate) fn evidence(
    outcome: &Outcome,
    image: &Image,
    solved: &ordinary::Outcome,
    limits: &Limits,
    halt: impl Fn() -> bool,
) -> Result<Embedded> {
    match (outcome.verdict(), &solved.verdict) {
        (Verdict::Proved(proof), ordinary::Verdict::Valid(_)) => {
            let derivation = match image.read_back(proof, limits, |_| halt()) {
                Ok(derivation) => derivation,
                Err(error @ Error::ReadBack { .. }) => return Err(error.into()),
                Err(_) => return Ok(Embedded::Nothing),
            };
            // A read-back the checker refuses is a defect, said as such.
            match derivation.check(limits, |_| halt()) {
                Ok(()) => Ok(Embedded::Derivation(Box::new(derivation))),
                Err(error @ Error::ReadBack { .. }) => Err(error.into()),
                Err(error @ Error::InvalidDerivation { .. }) => Err(read_back_fault(error)),
                Err(_) => Ok(Embedded::Nothing),
            }
        }
        (Verdict::Unprovable(_), ordinary::Verdict::NotValid(_)) => Ok(Embedded::Refutation),
        (Verdict::Unknown(_), _) => Ok(Embedded::Nothing),
        (Verdict::Proved(_) | Verdict::Unprovable(_), _) => {
            bail!("the embedding contradicts the SAT solver's verdict; this is a defect")
        }
    }
}

/// Returns why a method's answer gave way to the embedding: the method,
/// and the bound it ended at.
fn gave_way(method: Method, decided: &Result<ordinary::Outcome, Error>) -> GaveWay {
    let why = match decided {
        Ok(outcome) => match &outcome.verdict {
            // A method that passes a sequent outside its reach on (grounding
            // outside its classes) says nothing a user can act on.
            ordinary::Verdict::Unknown(Reason::Incomplete) => return None,
            ordinary::Verdict::Unknown(reason) => reason.to_string(),
            _ => return None,
        },
        Err(error) => error.to_string(),
    };
    Some(format!("{} gave no verdict: {why}", by(method)))
}

/// Returns whether the library's default decides a sequent whole: a
/// first-order one with no method and no translation given (a translation
/// names the embedding), where `--net` does not ask for the image's
/// linear proof. Its order of methods is the library's (a first attempt
/// each by grounding, the connection prover and the embedding, then the
/// model search, then the long attempts), so the command, the page and a
/// program take one path.
pub(crate) fn by_library(
    options: &ordinary::Options,
    sequent: &ordinary::Sequent,
    run: &crate::decide::Run<'_>,
) -> bool {
    options.method.is_none()
        && options.translation.is_none()
        && sequent.formulas().is_first_order()
        && !run.net
}

/// Decides a sequent [`by_library`] names by the library's default, until
/// Ctrl-C, the time limit or the batch's limit. A refusal is an unknown
/// verdict said by its line, with the flag that raises the bound; in a
/// batch it stays the library's error, which the entry's record holds.
///
/// # Errors
///
/// The library's errors other than a refusal, and in a batch a refusal.
fn by_default(
    options: &ordinary::Options,
    sequent: &ordinary::Sequent,
    run: &crate::decide::Run<'_>,
) -> Result<Native> {
    if run.own {
        catch_interrupt();
    }
    let start = Instant::now();
    let notice = run.notice(false);
    // The embedding searches as the run does.
    let options = options.clone().with_embedding(run.search.clone());
    let decided = ordinary::decide_within(sequent, &options, &run.limits, |_| run.halted());
    drop(notice);
    let refusal = match decided {
        Ok(outcome) => return Ok(Native::Decided(Box::new(outcome), start, false)),
        Err(Error::Refused(Refusal::Stopped { .. })) => Stop::why((run.stopped)()),
        Err(error) if !run.own => return Err(error.into()),
        Err(Error::Refused(refusal)) => {
            let flag = crate::settings::raise(refusal.setting(), crate::settings::LIMITS);
            format!("{refusal}{flag}")
        }
        Err(error) => return Err(error.into()),
    };
    Ok(Native::Stopped(format!(
        "unknown ({} logic by {}): {refusal}",
        options.logic,
        by(options.method_for(sequent))
    )))
}

/// Decides an ordinary sequent by its own method, as the options' method
/// says, for [`crate::decide::decide`]. Gives way where the logic's default
/// ends at a bound other than the time limit or Ctrl-C, or a bound refused
/// the derivation of the proof it found; asks the embedding for its
/// evidence where the classical default decided; with `--net`, the
/// classical default leaves the sequent to the embedding at once.
///
/// # Errors
///
/// `--net` beside any other method, which draws a linear proof; a refusal
/// that is no reason of an unknown (the tableau's steps past the
/// derivation's bound, a first-order read-back past the terms' bound),
/// which a call of its own says with the flag that raises it.
pub(crate) fn natively(
    options: &ordinary::Options,
    sequent: &ordinary::Sequent,
    run: &crate::decide::Run<'_>,
) -> Result<Native> {
    if by_library(options, sequent, run) {
        return by_default(options, sequent, run);
    }
    let method = options.method_for(sequent);
    let keeps = keeps_evidence(options, sequent);
    if run.net {
        if keeps {
            return Ok(Native::GivesWay(None));
        }
        let advice = if run.own {
            ": add --method embedding"
        } else {
            ""
        };
        bail!(
            "--net draws the proof net of a linear proof, and {} makes none{advice}",
            by(method)
        );
    }
    // The logic's default, which the embedding takes over from.
    let gives_way = options.method.is_none();
    if run.own {
        catch_interrupt();
    }
    let start = Instant::now();
    let notice = run.notice(false);
    // Whether the read-back or a check began, which the verdict line of a
    // stop says (LJT's and the SAT solver's follow their search).
    let after_search = std::cell::Cell::new(false);
    let decided = decide_natively(options, sequent, run.search, &run.limits, |p| {
        if p.phase != Phase::Search {
            after_search.set(true);
        }
        run.halted()
    });
    drop(notice);
    if gives_way && ordinary::gives_way(&decided) {
        return Ok(Native::GivesWay(gave_way(method, &decided)));
    }
    if keeps
        && let Ok(solved) = &decided
        && matches!(
            solved.verdict,
            ordinary::Verdict::Valid(_) | ordinary::Verdict::NotValid(_)
        )
    {
        return Ok(Native::Solved(Box::new(solved.clone()), start));
    }
    let after_search = after_search.get() && matches!(method, Method::Ljt | Method::Sat);
    match decided {
        Ok(outcome) => Ok(Native::Decided(Box::new(outcome), start, after_search)),
        // Only the table and the tableau answer the stop with no outcome,
        // since theirs holds the table or the tableau the stop left
        // unbuilt; every other method answers it as an unknown.
        Err(Error::Refused(Refusal::Stopped { .. })) => Ok(Native::Stopped(format!(
            "unknown ({} logic by {}): {}",
            options.logic,
            by(method),
            Stop::why((run.stopped)())
        ))),
        Err(error) if !run.own => Err(error.into()),
        Err(error @ Error::Refused(Refusal::Atoms { .. })) => bail!(
            "{error}; raise the limit with --table-atoms, or decide the sequent by another method \
             (--method tableau)"
        ),
        Err(error @ Error::Refused(_)) => {
            // Only the tableau's steps are held to the drawing's bound.
            let flags = if matches!(error, Error::Refused(Refusal::Output { .. })) {
                "--derivation-limit"
            } else {
                "--memory-limit, --work-limit"
            };
            bail!(
                "{} gave no verdict: {error}; raise the limit ({flags}), or decide through the \
                 embedding with --method embedding",
                by(method)
            )
        }
        Err(error) => Err(error.into()),
    }
}

/// Writes what `prove` writes for an ordinary sequent LJT or the SAT
/// solver decided: the verdict line, the checked derivation of LJ or LK,
/// its lambda-term and the statistics, or the outcome as JSON. Returns
/// the exit status.
///
/// # Errors
///
/// An output that cannot be written.
pub(crate) fn write_native(
    args: &ProveArgs,
    settings: &Settings,
    outcome: &ordinary::Outcome,
    ended: &Ended,
    deadline: &Deadline,
) -> Result<Status> {
    let format = args.output.format();
    let show = Show::new(&args.output, settings)?;
    let status = match &outcome.verdict {
        ordinary::Verdict::Valid(_) => Status::Yes,
        ordinary::Verdict::NotValid(_) => Status::No,
        _ => Status::Unknown,
    };
    let over = || interrupted() || deadline.passed() || crate::io::closed();
    let mut out = io::Output::open(args.output.output.as_deref(), format.is_binary())?;
    if format == Format::Json {
        write_json(outcome, &show, over, &mut out)?;
        out.finish()?;
        return Ok(status);
    }
    let line = show.verdict.then(|| native_verdict_line(outcome, ended));
    let prefix = show.open(&mut out, line.as_deref())?;
    let why = || Stop::why(stopped(deadline));
    // A truth table or a tableau is the text in place of a derivation.
    let laid_out = match &outcome.search {
        ordinary::Search::Table(table) => Some(table.to_string()),
        ordinary::Search::Tableau(tableau) => Some(tableau.to_string()),
        _ => None,
    };
    let shown = match (&outcome.verdict, args.output.quiet) {
        (_, false) if laid_out.is_some() && format == Format::Text => match (show.tree, laid_out) {
            (Tree::Never, _) | (_, None) => Shown::Nothing,
            (_, Some(text)) => {
                show.after(&mut out, &text, false)?;
                Shown::Written
            }
        },
        (ordinary::Verdict::Valid(_), false) if show.tree == Tree::Never => Shown::Nothing,
        (ordinary::Verdict::Valid(_), false) if over() => {
            Shown::LeftOut(format!("the derivation is not written: {}", why()))
        }
        (ordinary::Verdict::Valid(evidence), false) => match evidence.derivation() {
            Ok(d) => crate::show::shown(
                shown(d.clone(), &show),
                show.fit(),
                &show,
                every_steps(&over),
                why,
                prefix.as_deref(),
                &mut out,
            )?,
            // A clausal proof, which the verdict line names.
            Err(error) => Shown::LeftOut(error.to_string()),
        },
        (ordinary::Verdict::NotValid(_), false)
            if matches!(
                format,
                Format::Svg | Format::Png | Format::Pdf | Format::Latex | Format::Typst
            ) && show.tree != Tree::Never =>
        {
            match outcome
                .verdict
                .counterexample()
                .and_then(deduxit::ordinary::Counterexample::kripke)
            {
                Some(countermodel) => crate::show::model_drawn(
                    countermodel,
                    outcome.logic,
                    &show,
                    prefix.as_deref(),
                    &mut out,
                    &over,
                    &why,
                )?,
                None => match crate::show::FirstOrderModel::of(outcome) {
                    Some(model) => crate::show::first_order_model_drawn(
                        model,
                        outcome.logic,
                        &show,
                        prefix.as_deref(),
                        &mut out,
                        &over,
                        &why,
                    )?,
                    None => Shown::Nothing,
                },
            }
        }
        (ordinary::Verdict::NotValid(_), false) if format == Format::Rocq => {
            match outcome
                .verdict
                .counterexample()
                .and_then(deduxit::ordinary::Counterexample::kripke)
            {
                Some(countermodel) => crate::show::countermodel_into(
                    countermodel,
                    outcome.logic,
                    &show,
                    prefix.as_deref(),
                    &mut out,
                    over,
                ),
                None => match crate::show::FirstOrderModel::of(outcome) {
                    Some(model) => crate::show::first_order_certificate_into(
                        model,
                        outcome.logic,
                        &show,
                        prefix.as_deref(),
                        &mut out,
                        over,
                    ),
                    None => Shown::Nothing,
                },
            }
        }
        _ => Shown::Nothing,
    };
    let drawn = matches!(shown, Shown::Written | Shown::Rendered(_));
    let keep = show.close(&mut out, shown, line.as_deref())?;
    if let (ordinary::Verdict::Valid(evidence), Format::Text, Some(_)) =
        (&outcome.verdict, format, show.lambda)
    {
        let term = evidence
            .derivation()
            .and_then(|d| d.term(&show.limits, |_| over()));
        show.after(&mut out, &lambda_line(term, &show, over), drawn)?;
    }
    // The countermodel's worlds, after the verdict, as text; the drawing
    // formats show none.
    if let (ordinary::Verdict::NotValid(_), Some(countermodel), Format::Text, false) = (
        &outcome.verdict,
        outcome
            .verdict
            .counterexample()
            .and_then(deduxit::ordinary::Counterexample::kripke),
        format,
        args.output.quiet,
    ) && show.tree != Tree::Never
    {
        show.after(&mut out, &countermodel.to_string(), drawn)?;
    }
    // Grounding's finite structure, likewise.
    if let (ordinary::Verdict::NotValid(_), Some(structure), Format::Text, false) = (
        &outcome.verdict,
        outcome
            .verdict
            .counterexample()
            .and_then(deduxit::ordinary::Counterexample::structure),
        format,
        args.output.quiet,
    ) && show.tree != Tree::Never
    {
        show.after(&mut out, &structure.structure.to_string(), drawn)?;
    }
    // The model search's Kripke model, likewise.
    if let (ordinary::Verdict::NotValid(_), Some(kripke), Format::Text, false) = (
        &outcome.verdict,
        outcome
            .verdict
            .counterexample()
            .and_then(deduxit::ordinary::Counterexample::kripke_structure),
        format,
        args.output.quiet,
    ) && show.tree != Tree::Never
    {
        show.after(&mut out, &kripke.model.to_string(), drawn)?;
    }
    if args.stats {
        show.after(&mut out, &native_statistics(outcome, ended.elapsed), drawn)?;
    }
    if keep {
        out.finish()?;
    }
    Ok(status)
}

/// Writes an ordinary outcome as JSON, with the lambda-term of its
/// derivation under the key `lambda` where `--lambda` asks for one.
///
/// # Errors
///
/// An output that cannot be written.
pub(crate) fn write_json(
    outcome: &ordinary::Outcome,
    show: &Show,
    over: impl Fn() -> bool,
    out: &mut io::Output,
) -> Result<()> {
    match &outcome.verdict {
        ordinary::Verdict::Valid(evidence) if show.lambda.is_some() => {
            let term = evidence
                .derivation()
                .and_then(|d| d.term(&show.limits, |_| over()));
            let mut value = serde_json::to_value(outcome)?;
            if let Some(object) = value.as_object_mut() {
                object.insert("lambda".into(), lambda_json(term, show, over)?);
            }
            serde_json::to_writer(out.stream(), &value)?;
        }
        _ => serde_json::to_writer(out.stream(), outcome)?,
    }
    Ok(())
}

/// Returns the verdict line of an ordinary sequent decided by LJT or the
/// SAT solver: the verdict, the logic and the method, for a sequent valid
/// by a clausal proof that proof, and for an undecided sequent why.
pub(crate) fn native_verdict_line(outcome: &ordinary::Outcome, ended: &Ended) -> String {
    // The library's default decides some first-order sequents through the
    // embedding: their line is the embedding's.
    if let ordinary::Search::Embedding {
        translation,
        linear,
    } = &outcome.search
    {
        let incomplete = matches!(
            outcome.verdict,
            ordinary::Verdict::Unknown(Reason::Incomplete)
        ) && matches!(linear.verdict(), Verdict::Unprovable(_));
        return verdict_line(
            linear,
            outcome.logic,
            *translation,
            incomplete,
            outcome_axioms(outcome),
            ended,
        );
    }
    let method = outcome.method();
    let context = format!(
        "{} logic by {}",
        outcome.logic,
        method.map_or("a search outside deduxit", by)
    );
    match &outcome.verdict {
        ordinary::Verdict::Valid(ordinary::Evidence::Clausal(proof)) => {
            format!("valid ({context}): {proof}")
        }
        ordinary::Verdict::Valid(_) if method == Some(Method::Table) => {
            format!("valid ({context}): no row falsifies it")
        }
        ordinary::Verdict::Valid(_) if method == Some(Method::Tableau) => {
            format!("valid ({context}): every branch closes, a checked derivation of LK")
        }
        ordinary::Verdict::Valid(_) => {
            format!("valid ({context}){}", axioms_note(outcome_axioms(outcome)))
        }
        ordinary::Verdict::NotValid(_) => match &outcome.search {
            ordinary::Search::Table(table) => {
                let rows = table.rows();
                let falsifying = table.falsifying().len();
                let checked = outcome
                    .verdict
                    .counterexample()
                    .and_then(deduxit::ordinary::Counterexample::kripke)
                    .is_some();
                let rows = match (falsifying, checked) {
                    (1, true) => {
                        format!("1 of its {rows} rows falsifies it, a checked countermodel")
                    }
                    (1, false) => format!("1 of its {rows} rows falsifies it"),
                    (_, true) => format!(
                        "{falsifying} of its {rows} rows falsify it, the first a checked \
                         countermodel"
                    ),
                    (_, false) => format!("{falsifying} of its {rows} rows falsify it"),
                };
                format!("not valid ({context}): {rows}")
            }
            ordinary::Search::Tableau(_)
                if outcome
                    .verdict
                    .counterexample()
                    .and_then(deduxit::ordinary::Counterexample::kripke)
                    .is_some() =>
            {
                format!("not valid ({context}): an open branch gives a checked countermodel")
            }
            ordinary::Search::Tableau(_) => format!(
                "not valid ({context}): an open branch gives a countermodel, too large to check"
            ),
            _ => not_valid(outcome, method, &context),
        },
        // Grounding grounds nothing outside its classes, and outside
        // classical logic a valid ground sequent says nothing.
        ordinary::Verdict::Unknown(deduxit::Reason::Incomplete) if matches!(&outcome.search, ordinary::Search::Grounding(s) if s.domain == 0) =>
        {
            format!(
                "unknown ({context}): the sequent lies outside the classes grounding decides: \
                 no function symbols, and either no ∀ under an ∃ or no predicate of two or more \
                 arguments"
            )
        }
        ordinary::Verdict::Unknown(deduxit::Reason::Incomplete)
            if matches!(&outcome.search, ordinary::Search::Grounding(_)) =>
        {
            format!(
                "unknown ({context}): the sequent is valid in classical logic, which says nothing \
                 of {} logic",
                outcome.logic
            )
        }
        ordinary::Verdict::Unknown(reason) => {
            format!("unknown ({context}): {}", advice(*reason, "", ended))
        }
        _ => format!("unknown ({context})"),
    }
}

/// Returns the verdict line of a sequent LJT or the SAT solver found not
/// valid: with its countermodel, too large a one, or none.
fn not_valid(outcome: &ordinary::Outcome, method: Option<Method>, context: &str) -> String {
    if let Some(structure) = outcome
        .verdict
        .counterexample()
        .and_then(deduxit::ordinary::Counterexample::structure)
    {
        let elements = match structure.structure.size {
            1 => "1 element".to_owned(),
            n => format!("{n} elements"),
        };
        return format!(
            "not valid ({context}): a checked finite structure of {elements} refutes it"
        );
    }
    if let Some(kripke) = outcome
        .verdict
        .counterexample()
        .and_then(deduxit::ordinary::Counterexample::kripke_structure)
    {
        let worlds = match kripke.model.worlds.len() {
            1 => "1 world".to_owned(),
            n => format!("{n} worlds"),
        };
        return format!(
            "not valid ({context}): a checked Kripke model of {worlds} with growing domains \
             refutes it"
        );
    }
    if outcome
        .verdict
        .counterexample()
        .and_then(deduxit::ordinary::Counterexample::kripke)
        .is_some()
    {
        return format!("not valid ({context}): a checked countermodel refutes it");
    }
    if let ordinary::Search::Grounding(s) = &outcome.search {
        return format!(
            "not valid ({context}): a finite structure of {} elements refutes it, too large to \
             check",
            s.domain
        );
    }
    if method == Some(Method::Sat) {
        let worlds = match &outcome.search {
            ordinary::Search::Sat(s) => s.worlds,
            _ => 0,
        };
        return format!(
            "not valid ({context}): a countermodel of {worlds} worlds refutes it, too large to \
             show and check"
        );
    }
    format!("not valid ({context}): the search was exhaustive")
}

/// Returns the lines `--stats` prints for LJT or the SAT solver: its
/// counters, a line each, and the time.
pub(crate) fn native_statistics(outcome: &ordinary::Outcome, elapsed: Duration) -> String {
    // The embedding's are the linear search's.
    if let ordinary::Search::Embedding { linear, .. } = &outcome.search {
        return crate::prove::statistics(linear, elapsed);
    }
    let mut lines = String::new();
    let counters: &[(&str, u64)] = match &outcome.search {
        ordinary::Search::Ljt(s) => &[
            ("sequents expanded", s.sequents),
            ("memo hits", s.memo_hits),
            ("memo entries", s.memo_entries),
            ("refuted by an earlier failure", s.subsumed),
        ],
        ordinary::Search::Sat(s) => &[
            ("solver calls", s.calls),
            ("conflicts", s.conflicts),
            ("lemmas", s.lemmas),
            ("worlds", s.worlds),
            ("facts derived", s.facts),
            ("clauses", s.clauses),
            ("proof steps", s.proof_steps),
        ],
        ordinary::Search::Table(table) => &[
            ("rows", table.rows()),
            ("falsifying rows", table.falsifying().len() as u64),
        ],
        ordinary::Search::Connection(s) => &[
            ("steps", s.steps),
            ("extension steps", s.extensions),
            ("reduction steps", s.reductions),
            ("literals closed by a lemma", s.lemmata),
            ("bound on the active path", u64::from(s.path_length)),
        ],
        ordinary::Search::Grounding(s) => &[
            ("elements", s.domain),
            ("ground atoms", s.atoms),
            ("formulas of the ground sequent", s.nodes),
            ("solver calls", s.sat.calls),
            ("conflicts", s.sat.conflicts),
            ("proof steps", s.sat.proof_steps),
        ],
        ordinary::Search::Models(s) => &[
            ("largest structure tried, elements", s.size),
            ("worlds of the last Kripke model tried", s.worlds),
            ("atoms", s.atoms),
            ("formulas", s.nodes),
            ("solver calls", s.sat.calls),
            ("conflicts", s.sat.conflicts),
        ],
        ordinary::Search::Tableau(tableau) => &[
            ("lines", u64::from(tableau.line_count())),
            (
                "branches",
                tableau
                    .nodes()
                    .iter()
                    .filter(|n| n.children().is_empty())
                    .count() as u64,
            ),
        ],
        _ => &[],
    };
    // A finite structure's search tried no Kripke model.
    for (label, value) in counters
        .iter()
        .filter(|&&(label, value)| value > 0 || !label.starts_with("worlds of"))
    {
        writeln!(lines, "{label}: {value}").expect("a string takes it");
    }
    // LJT's search, where it gave the SAT solver's derivation.
    if let ordinary::Search::Sat(sat::Statistics { ljt: Some(s), .. }) = &outcome.search {
        writeln!(lines, "derivation by LJT: {} sequents expanded", s.sequents)
            .expect("a string takes it");
    }
    write!(lines, "time: {elapsed:.2?}").expect("a string takes it");
    lines
}

/// Returns the first line of the text output for an ordinary sequent
/// decided in `logic` through its image under `translation`: the verdict,
/// the logic and the translation, the engine, and for an undecided
/// sequent why. A valid one says that the last `axioms` hypotheses are the
/// equality axioms ([`image_axioms`]).
pub(crate) fn verdict_line(
    outcome: &Outcome,
    logic: Logic,
    translation: Translation,
    incomplete: bool,
    axioms: usize,
    ended: &Ended,
) -> String {
    let context = format!(
        "{logic} logic by the {translation} translation into {}, {} engine",
        translation.target(),
        outcome.engine()
    );
    match outcome.verdict() {
        Verdict::Proved(_) => format!("valid ({context}){}", axioms_note(axioms)),
        Verdict::Unprovable(_) if incomplete => format!(
            "unknown ({context}): the translated sequent is unprovable, which leaves a \
             first-order sequent open, since the translation may lose its proofs"
        ),
        Verdict::Unprovable(refutation) => {
            format!("not valid ({context}): the translated sequent is unprovable: {refutation}")
        }
        Verdict::Unknown(reason) => {
            format!("unknown ({context}): {}", unknown(*reason, outcome, ended))
        }
    }
}

/// Returns whether the image's search found its sequent unprovable where
/// that leaves the ordinary sequent unknown: at first order, where the
/// translation may lose proofs.
pub(crate) fn incomplete(outcome: &Outcome, image: &Image) -> bool {
    matches!(outcome.verdict(), Verdict::Unprovable(_))
        && image.ordinary().formulas().is_first_order()
}

/// Returns the exit status of an image's outcome: unknown where
/// [`incomplete`] says so, else the image's verdict's.
pub(crate) fn status(outcome: &Outcome, image: Option<&Image>) -> crate::Status {
    match image {
        Some(image) if incomplete(outcome, image) => crate::Status::Unknown,
        _ => crate::Status::from(outcome.verdict()),
    }
}

/// Makes the derivation of LK or LJ a proof of the image reads back as
/// and writes it in the format `show` names, as
/// [`derivation`](crate::show::derivation) does for a linear one: within
/// the view's bounds, the time limit and Ctrl-C, fitted to a terminal.
/// The read-back is checked before it is written; one that fails the
/// check is an error, a defect to report. A derivation `read` back and
/// checked already is written as it is.
#[expect(
    clippy::too_many_arguments,
    reason = "the output's parts, as show::derivation takes them"
)]
pub(crate) fn derivation(
    image: &Image,
    proof: &Proof,
    read: Option<Derivation>,
    show: &Show,
    mut halt: impl FnMut() -> bool,
    why: impl Fn() -> String,
    prefix: Option<&str>,
    out: &mut impl Write,
) -> Result<Shown> {
    if show.tree == Tree::Never {
        return Ok(Shown::Nothing);
    }
    let stopped = || Shown::LeftOut(format!("the derivation is not written: {}", why()));
    if let Some(d) = read {
        return crate::show::shown(shown(d, show), show.fit(), show, halt, why, prefix, out);
    }
    let d = match image.read_back(proof, &show.limits, |_| halt()) {
        Ok(d) => d,
        // The stop, whether the unfolding or the checker's pass in it
        // noticed it first.
        Err(error) if error.kind() == ErrorKind::Stopped => return Ok(stopped()),
        Err(error) if error.is_refusal() => {
            let sides = if image.mode().is_intuitionistic() {
                Sides::Two
            } else {
                Sides::One
            };
            let view = ViewOptions::default().with_sides(sides);
            let size = || {
                proof
                    .derivation_size(&view, &Limits::default(), |_| false)
                    .ok()
            };
            return Ok(Shown::LeftOut(not_built(&error, size, show.whole())));
        }
        Err(error @ Error::ReadBack { .. }) => return Err(error.into()),
        Err(error) => return Err(anyhow!(error).context("the proof cannot be unfolded")),
    };
    match d.check(&show.limits, |_| halt()) {
        Err(Error::Refused(Refusal::Stopped { .. })) => return Ok(stopped()),
        Err(error @ Error::InvalidDerivation { .. }) => return Err(read_back_fault(error)),
        checked => checked?,
    }
    crate::show::shown(shown(d, show), show.fit(), show, halt, why, prefix, out)
}

/// Returns a checked derivation of LK or LJ with its structural rules as
/// the view shows them, every one explicit in a certificate, which names
/// each formula it weakens.
pub(crate) fn shown(d: Derivation, show: &Show) -> Derivation {
    match (show.format, show.view.structural) {
        (Format::Rocq, _) | (_, Structural::Explicit) => d,
        (_, structural) => d.shown(structural).into_owned(),
    }
}

/// Returns the lambda-term of the LJ derivation read back from the proof
/// of an image, within the show's limits, or why it has none (a
/// derivation of LK).
pub(crate) fn term(
    image: &Image,
    proof: &deduxit::linear::Proof,
    show: &Show,
    halt: &dyn Fn() -> bool,
) -> Result<deduxit::lambda::Term, deduxit::Error> {
    let derivation = image.read_back(proof, &show.limits, |_| halt())?;
    derivation.term(&show.limits, |_| halt())
}

#[cfg(test)]
mod tests {
    use super::derivation;
    use crate::argument_parsing::{Cli, Command};
    use crate::settings::Given;
    use crate::show::{Show, Shown};
    use clap::Parser;
    use deduxit::linear::search::{Options, Verdict};
    use deduxit::ordinary::{self, Logic, Translation};

    /// A read-back the stop ends, in the unfolding or in the checker's
    /// pass inside it, is left out with the stop's reason.
    #[test]
    fn a_stopped_read_back_says_why() {
        let line = ["deduxit", "check", "--format", "latex", "--output", "x.tex"];
        let Command::Check(check) = Cli::try_parse_from(line).unwrap().command else {
            unreachable!("a check command")
        };
        let settings = check.settings(&Given::default()).unwrap();
        let show = Show::new(&check.common.output, &settings).unwrap();
        // Past the nodes the checker passes between two polls of its stop.
        let atoms: Vec<String> = (0..300).map(|i| format!("a{i}")).collect();
        let text = format!("{} |- {}", atoms.join(", "), atoms.join(" /\\ "));
        let sequent: ordinary::Sequent = text.parse().unwrap();
        let image = ordinary::translate(
            &sequent,
            Logic::Classical,
            Translation::Affine,
            &deduxit::Limits::default(),
        )
        .unwrap();
        let outcome =
            deduxit::linear::prove(image.sequent(), image.mode(), &Options::default()).unwrap();
        let Verdict::Proved(proof) = outcome.verdict() else {
            panic!("the image is provable")
        };
        let mut out = String::new();
        let shown = derivation(
            &image,
            proof,
            None,
            &show,
            || true,
            || "the time limit of 1s was reached".to_owned(),
            None,
            &mut out,
        )
        .unwrap();
        let Shown::LeftOut(line) = shown else {
            panic!("the derivation is left out")
        };
        assert_eq!(
            line,
            "the derivation is not written: the time limit of 1s was reached"
        );
    }

    /// A sequent valid by a clausal proof says so on its verdict line, by
    /// the SAT solver, and has no derivation to draw: the refusal names
    /// the method that gives one.
    #[test]
    fn a_clausal_proof_is_named_on_the_verdict_line() {
        let sequent: ordinary::Sequent = "|- ((a -> b) -> a) -> a".parse().unwrap();
        let outcome = ordinary::sat::decide(
            &sequent,
            Logic::Classical,
            &deduxit::Limits::default(),
            |_| false,
        )
        .unwrap();
        let outcome = ordinary::Outcome::from(outcome);
        let ended = super::Ended {
            stop: None,
            elapsed: std::time::Duration::ZERO,
            after_search: false,
        };
        let line = super::native_verdict_line(&outcome, &ended);
        assert!(
            line.starts_with(
                "valid (classical logic by the SAT solver): a checked clausal proof of "
            ),
            "{line}"
        );
        let ordinary::Verdict::Valid(evidence) = &outcome.verdict else {
            panic!("valid")
        };
        let refused = evidence.derivation().unwrap_err().to_string();
        assert!(refused.contains("the method embedding"), "{refused}");
    }
}
