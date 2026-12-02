// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

use crate::argument_parsing::{CheckArgs, Format, ModeArgs};
use crate::io;
use crate::limit::Deadline;
use crate::prove::{Stop, on_large_stack, stopped};
use crate::settings::{Given, time_limit};
use crate::show::{
    FirstOrderModel, Show, Shown, abbreviated, countermodel_into, derivation, disproof_into,
    every_steps, first_order_certificate_into, first_order_model_drawn, lambda_json, lambda_line,
    linear_term, model_drawn, net_into, net_json, nets_exist,
};
use crate::{Status, exit_on_interrupt, interrupted};
use anyhow::{Context, Result, anyhow, bail};
use deduxit::{
    Error, ErrorKind, Limits,
    linear::{CheckError, ClassicalSequent, Disproof, Forest, Mode, Proof, Reading},
    ordinary,
};
use std::time::Instant;

/// Runs `check`: reads a proof, or a disproof, checks it in the mode the
/// file states, or the flags give where it states none, under the time
/// limit and the bounds, and prints the verdict and the proof's
/// derivation, or the verdict as JSON. An outcome of ordinary logic, or a
/// derivation of LK or LJ, is checked by the rules of its calculus, with
/// the image's proof or refutation that the embedding found.
///
/// # Errors
///
/// A mode no calculus has, a file that is no proof in JSON, a proof of a
/// goal, a proof or disproof of another mode than the flags name, or an
/// output that cannot be made; an invalid proof is a verdict, and a check
/// given up at a limit is unknown, neither an error.
pub(crate) fn check(args: &CheckArgs, given: &Given) -> Result<Status> {
    let start = Instant::now();
    let settings = args.settings(given)?;
    let deadline = Deadline::start(time_limit(&settings), start)?;
    let mode = args.common.mode.mode();
    mode.check()?;
    let quiet = args.common.output.quiet;
    let show = Show::new(&args.common.output, &settings)?;
    let path = args.common.output.output.clone();
    exit_on_interrupt();
    if args.tableau {
        return crate::tableau::check(args, (&settings, &show), &deadline);
    }
    if args.dimacs.is_some() {
        if show.format != Format::Text {
            bail!("check --dimacs writes text");
        }
        return crate::resolve::check_outside(args, &settings, &deadline);
    }
    // The file is read and parsed within the time limit, as `prove` reads
    // its sequent: a large proof file takes seconds to parse.
    let (source, limits) = (args.source(), settings.limits);
    let loaded = deadline.within(move || {
        let text = io::read(source.as_deref(), "proof", limits.memory_bytes)?;
        read_document(&text, &limits)
    })?;
    let Some(document) = loaded else {
        let limit = deadline.limit().expect("only a limit passes");
        let line = format!(
            "unknown: the time limit of {limit:?} was reached while the proof was read; \
             --timeout DURATION gives the check longer"
        );
        let mut out = io::Output::open(path.as_deref(), show.format.is_binary())?;
        let keep = if show.format == Format::Json {
            let checked = Checked::new("unknown").with_mode(mode).with_message(line);
            serde_json::to_writer(out.stream(), &checked)?;
            true
        } else {
            // An unknown is written whatever --no-verdict says, as the
            // check's own is.
            show.open(&mut out, Some(&line))?;
            show.close(&mut out, Shown::Nothing, Some(&line))?
        };
        if keep {
            out.finish()?;
        }
        return Ok(Status::Unknown);
    };
    let document = document?;
    if let (Some(_), false) = (&args.sequent, matches!(document, Document::Model(_))) {
        bail!("--sequent checks a Kripke model against a sequent, and the file is no model");
    }
    if let (Some(_), false) = (&args.system, matches!(document, Document::Model(_))) {
        bail!(
            "--system checks a Kripke model against a modal sequent, and the file is no model: a \
             modal outcome names its own system"
        );
    }
    if let (Some(_), false) = (&args.calculus, matches!(document, Document::Rules(_))) {
        bail!(
            "--calculus checks a derivation in a calculus given as data, and the file is none: \
             it names no calculus"
        );
    }
    let proof = match document {
        Document::Proof(proof) => *proof,
        Document::Model(model) if args.system.is_some() => {
            if args.common.mode.given() {
                bail!("--system checks modal logic, which has no mode: leave out the mode flags");
            }
            let (Some(sequent), Some(system)) = (&args.sequent, args.system) else {
                bail!(
                    "the file is a Kripke model, which is checked against a sequent: give \
                     --sequent and --system"
                );
            };
            let mut out = io::Output::open(path.as_deref(), show.format.is_binary())?;
            let (status, keep) = crate::modal::check_model(
                &model,
                (sequent, system),
                args.world,
                (&settings, &show),
                &deadline,
                &mut out,
            )?;
            if keep {
                out.finish()?;
            }
            return Ok(status);
        }
        Document::Model(model) => {
            let (Some(sequent), Some(logic)) = (&args.sequent, args.logic) else {
                bail!(
                    "the file is a Kripke model, which is checked against a sequent: give \
                     --sequent and --logic, or --system for a modal one"
                );
            };
            let mut out = io::Output::open(path.as_deref(), show.format.is_binary())?;
            let (status, keep) = check_model(
                &model,
                (sequent, logic.into()),
                args.world,
                (&settings, &show),
                &deadline,
                &mut out,
            )?;
            if keep {
                out.finish()?;
            }
            return Ok(status);
        }
        Document::Resolution(refutation) => {
            if args.common.mode.given() || args.logic.is_some() {
                bail!(
                    "a refutation by resolution is of classical clauses: leave out the mode \
                     flags and --logic"
                );
            }
            if show.format != Format::Text {
                bail!("check of a refutation by resolution writes text");
            }
            return crate::resolve::check_refutation(
                &refutation,
                &settings,
                path.as_deref(),
                &deadline,
            );
        }
        Document::Modal(outcome) => {
            if args.common.mode.given() || args.logic.is_some() {
                bail!(
                    "a modal outcome is checked in its own system: leave out the mode flags and --logic"
                );
            }
            let mut out = io::Output::open(path.as_deref(), show.format.is_binary())?;
            let (status, keep) = crate::modal::check_outcome(&outcome, &show, &deadline, &mut out)?;
            if keep {
                out.finish()?;
            }
            return Ok(status);
        }
        Document::Ordinary(outcome) => {
            return check_ordinary(
                *outcome,
                &args.common.mode,
                &settings,
                show,
                quiet,
                &deadline,
                io::Sink::Path(path),
            );
        }
        Document::Derivation(d) => {
            return on_large_stack(settings.limits.stack_bytes(), move || {
                let mut out = io::Output::open(path.as_deref(), show.format.is_binary())?;
                let (status, keep) = check_derivation(&d, None, &show, quiet, &deadline, &mut out)?;
                if keep {
                    out.finish()?;
                }
                anyhow::Ok(status)
            })?;
        }
        Document::Rules(derivation) => {
            if args.common.mode.given() || args.logic.is_some() {
                bail!(
                    "a derivation in a calculus given as data is checked by its calculus's \
                     rules: leave out the mode flags and --logic"
                );
            }
            let calculus =
                crate::calculus::calculus(args.calculus.as_deref(), &derivation, &settings.limits)?;
            let mut out = io::Output::open(path.as_deref(), show.format.is_binary())?;
            let (status, keep) = crate::calculus::check_rules(
                &derivation,
                &calculus,
                &show,
                quiet,
                &deadline,
                &mut out,
            )?;
            if keep {
                out.finish()?;
            }
            return Ok(status);
        }
        Document::Unchecked(line) => {
            let mut out = io::Output::open(path.as_deref(), show.format.is_binary())?;
            if unchecked_into(&line, None, &show, &mut out)? {
                out.finish()?;
            }
            return Ok(Status::Unknown);
        }
        Document::Disproof(disproof) => {
            // A refutation is a claim about the mode it was found in.
            if args.common.mode.given() && mode != disproof.mode() {
                bail!(
                    "the refutation is of {} and the flags ask for {mode}: pass the flags it was \
                     found with, or none",
                    disproof.mode()
                );
            }
            let mut out = io::Output::open(path.as_deref(), show.format.is_binary())?;
            let (status, keep) = check_disproof(*disproof, &show, &deadline, &mut out)?;
            if keep {
                out.finish()?;
            }
            return Ok(status);
        }
    };
    if proof.goal().is_some() {
        return Err(Error::GoalProof.into());
    }
    let mode = proof_mode(&proof, &args.common.mode)?;
    on_large_stack(settings.limits.stack_bytes(), move || {
        let mut out = io::Output::open(path.as_deref(), show.format.is_binary())?;
        let (status, keep) = check_into(&proof, mode, &show, quiet, &deadline, &mut out)?;
        if keep {
            out.finish()?;
        }
        anyhow::Ok(status)
    })?
}

/// Returns the mode a proof is checked in: the one its file states, or
/// the flags' where it states none.
///
/// # Errors
///
/// A file that states another mode than the flags name.
pub(crate) fn proof_mode(proof: &Proof, flags: &ModeArgs) -> Result<Mode> {
    let asked = flags.mode();
    match proof.mode() {
        Some(stated) if flags.given() && stated != asked => bail!(
            "the proof is of {stated} and the flags ask for {asked}: pass the flags it was found \
             with, or none"
        ),
        Some(stated) => Ok(stated),
        None => Ok(asked),
    }
}

/// What `check` reads: a proof, or a disproof, which an unprovable
/// outcome holds too, or an outcome or a derivation of ordinary logic.
pub(crate) enum Document {
    /// A proof.
    Proof(Box<Proof>),
    /// A disproof.
    Disproof(Box<Disproof>),
    /// The outcome of deciding an ordinary sequent.
    Ordinary(Box<ordinary::Outcome>),
    /// A derivation of LK or LJ.
    Derivation(Box<ordinary::Derivation>),
    /// A document that holds nothing to check, and the line that says
    /// why: an ordinary outcome valid by a clausal proof, kept as its
    /// counts.
    Unchecked(String),
    /// A Kripke model, checked against the sequent `--sequent` names.
    Model(Box<deduxit::kripke::Model>),
    /// A derivation in a calculus given as data.
    Rules(Box<deduxit::rules::Derivation>),
    /// The outcome of deciding a modal sequent.
    Modal(Box<deduxit::modal::Outcome>),
    /// A refutation of clauses by resolution.
    Resolution(Box<deduxit::ordinary::resolution::Refutation>),
}

/// Reads a proof file, or failing that a disproof, which an unprovable
/// outcome's keys make; its sequent within `limits.occurrences`.
///
/// # Errors
///
/// A document that is neither, or past the limit.
pub(crate) fn read_document(text: &str, limits: &Limits) -> Result<Document> {
    /// The keys that tell the documents apart; serde skips the rest
    /// without holding it.
    #[derive(serde::Deserialize)]
    struct Keys {
        /// The refutation, which a disproof has and a proof lacks.
        refutation: Option<serde::de::IgnoredAny>,
        /// The logic of an ordinary outcome or derivation.
        logic: Option<String>,
        /// The verdict of an outcome.
        verdict: Option<serde::de::IgnoredAny>,
        /// The counts of a clausal proof, in an ordinary outcome.
        clausal_proof: Option<serde::de::IgnoredAny>,
        /// The worlds of a Kripke model.
        worlds: Option<serde::de::IgnoredAny>,
        /// The calculus a derivation in a calculus given as data names.
        calculus: Option<serde::de::IgnoredAny>,
        /// The system of a modal outcome.
        system: Option<serde::de::IgnoredAny>,
        /// The resolvents of a refutation by resolution.
        resolvents: Option<serde::de::IgnoredAny>,
    }
    let keys = serde_json::from_str::<Keys>(text).ok();
    if keys.as_ref().is_some_and(|keys| keys.calculus.is_some()) {
        let mut document = serde_json::Deserializer::from_str(text);
        let derivation =
            deduxit::wire::upgrade::<deduxit::rules::Derivation, _>(&mut document, limits)
                .map_err(|error| limit_advice(error).unwrap_or_else(|error| error.into()))?;
        document
            .end()
            .context("not a derivation in JSON: more follows it")?;
        return Ok(Document::Rules(Box::new(derivation)));
    }
    if keys.as_ref().is_some_and(|keys| keys.resolvents.is_some()) {
        let mut document = serde_json::Deserializer::from_str(text);
        let refutation = deduxit::wire::upgrade::<deduxit::ordinary::resolution::Refutation, _>(
            &mut document,
            limits,
        )
        .map_err(|error| limit_advice(error).unwrap_or_else(|error| error.into()))?;
        document
            .end()
            .context("not a refutation in JSON: more follows it")?;
        return Ok(Document::Resolution(Box::new(refutation)));
    }
    if keys.as_ref().is_some_and(|keys| keys.system.is_some()) {
        let mut document = serde_json::Deserializer::from_str(text);
        let outcome = deduxit::wire::upgrade::<deduxit::modal::Outcome, _>(&mut document, limits)
            .map_err(|error| limit_advice(error).unwrap_or_else(|error| error.into()))?;
        document
            .end()
            .context("not a modal outcome in JSON: more follows it")?;
        return Ok(Document::Modal(Box::new(outcome)));
    }
    if keys.as_ref().is_some_and(|keys| keys.worlds.is_some()) {
        let mut document = serde_json::Deserializer::from_str(text);
        let model = deduxit::wire::upgrade::<deduxit::kripke::Model, _>(&mut document, limits)
            .map_err(|error| limit_advice(error).unwrap_or_else(|error| error.into()))?;
        document
            .end()
            .context("not a model in JSON: more follows it")?;
        return Ok(Document::Model(Box::new(model)));
    }
    if let Some(Keys {
        logic: Some(logic),
        verdict,
        clausal_proof,
        ..
    }) = &keys
    {
        if clausal_proof.is_some() {
            return Ok(Document::Unchecked(format!(
                "unknown: the file is the outcome of a sequent of {logic} logic valid by a clausal \
                 proof, which it keeps as its counts alone: it holds no proof to check"
            )));
        }
        let mut document = serde_json::Deserializer::from_str(text);
        let read = if verdict.is_some() {
            deduxit::wire::upgrade::<ordinary::Outcome, _>(&mut document, limits)
                .map(|outcome| Document::Ordinary(Box::new(outcome)))
        } else {
            deduxit::wire::upgrade::<ordinary::Derivation, _>(&mut document, limits)
                .map(|d| Document::Derivation(Box::new(d)))
        };
        let read =
            read.map_err(|error| limit_advice(error).unwrap_or_else(|error| error.into()))?;
        document
            .end()
            .context("not an outcome in JSON: more follows it")?;
        return Ok(read);
    }
    let error = match read_proof(text, limits) {
        Ok(proof) => return Ok(Document::Proof(Box::new(proof))),
        Err(error) => error,
    };
    let refuted = keys.is_some_and(|keys| keys.refutation.is_some());
    if !refuted {
        return Err(error);
    }
    let mut document = serde_json::Deserializer::from_str(text);
    let disproof = deduxit::wire::upgrade::<Disproof, _>(&mut document, limits)
        .map_err(|error| limit_advice(error).unwrap_or_else(|error| error.into()))?;
    document
        .end()
        .context("not a disproof in JSON: more follows it")?;
    Ok(Document::Disproof(Box::new(disproof)))
}

/// Returns a reader's refusal at a limit with the flag that raises it,
/// or the error back where it is none.
fn limit_advice(error: Error) -> std::result::Result<anyhow::Error, Error> {
    // Only the occurrence, term and memory bounds have flags (memory
    // holds the atoms' keys where terms are unbounded): the width of the
    // representation's indices is no setting.
    let flag = crate::settings::raise(
        error.setting(),
        &["limits.occurrences", "limits.terms", "limits.memory_bytes"],
    );
    match error.setting() {
        _ if !flag.is_empty() => Ok(anyhow!("{error}{flag}")),
        _ if error.kind() == ErrorKind::Limit => Ok(error.into()),
        _ => Err(error),
    }
}

/// Checks a disproof's refutation in the mode it states, within the
/// time limit, and writes the verdict, as text with the refutation's
/// phrase or as `check`'s JSON, and with `--format rocq` the certificate
/// of a refutation that holds; returns the verdict's status (valid 0,
/// invalid 1, unknown 3 for a refutation that rests on the search, the
/// time limit or a limit of the sequent) and whether the output is to be
/// finished.
pub(crate) fn check_disproof(
    disproof: Disproof,
    show: &Show,
    deadline: &Deadline,
    out: &mut io::Output,
) -> Result<(Status, bool)> {
    let mode = disproof.mode();
    // `None` where the time limit ended the check.
    let over = || interrupted() || deadline.passed() || io::closed();
    let result = match disproof.check_within(&show.limits, |_| over()) {
        Err(Error::Refused(deduxit::limits::Refusal::Stopped { .. })) if deadline.passed() => None,
        result => Some(result),
    };
    let status = match &result {
        Some(Ok(())) => Status::Yes,
        Some(Err(error)) if error.kind() == ErrorKind::Invalid => Status::No,
        Some(Err(_)) | None => Status::Unknown,
    };
    // A classical sequent written with hypotheses is shown so, as the
    // disproof's phrase speaks of its sides.
    let two_sided = !mode.is_intuitionistic()
        && disproof.sequent().antecedents().is_some_and(|n| n > 0)
        && disproof.goal().is_none();
    let sequent = match two_sided
        .then(|| ClassicalSequent::read_one_sided(disproof.sequent().clone(), &Limits::default()))
    {
        Some(Ok(written)) => {
            abbreviated(&written, show.abbreviate, disproof.sequent().roots().len())
        }
        _ => shown_sequent(disproof.sequent(), mode, show),
    };
    let line = match &result {
        Some(Ok(())) => format!("valid refutation of {sequent} ({mode}): {disproof}"),
        Some(Err(error)) if status == Status::No => {
            format!("invalid refutation of {sequent} ({mode}): {error}")
        }
        Some(Err(error)) => {
            format!("unknown: the refutation of {sequent} ({mode}) is not checked: {error}")
        }
        None => format!(
            "unknown: the refutation of {sequent} ({mode}) is not checked: the time limit of {:?} \
             was reached; --timeout DURATION gives the check longer",
            deadline.limit().expect("only a limit passes")
        ),
    };
    if show.format == Format::Json {
        let error = match &result {
            Some(Err(error)) => Some(error.clone()),
            _ => None,
        };
        let checked = Checked::new(match status {
            Status::Yes => "valid",
            Status::No => "invalid",
            _ => "unknown",
        })
        .with_mode(mode)
        .with_error(error)
        .with_message((status != Status::Yes).then_some(line));
        serde_json::to_writer(out.stream(), &checked)?;
        return Ok((status, true));
    }
    let line = (show.verdict || status != Status::Yes).then_some(line);
    let prefix = show.open(out, line.as_deref())?;
    let shown = if status == Status::Yes && show.format == Format::Rocq {
        disproof_into(&disproof, None, show, prefix.as_deref(), out)
    } else {
        Shown::Nothing
    };
    Ok((status, show.close(out, shown, line.as_deref())?))
}

/// Checks the outcome of deciding an ordinary sequent and writes the
/// verdict: a derivation by the rules of its calculus, with the image's
/// proof where the embedding found one; the image's proof alone where no
/// derivation was built; the image's refutation of a propositional
/// sequent. A sequent found not valid by LJT or the SAT solver, a
/// first-order one found not valid through its image, and one found
/// unknown, hold nothing to check: unknown.
///
/// # Errors
///
/// A mode flag beside it; an output that cannot be made.
pub(crate) fn check_ordinary(
    outcome: ordinary::Outcome,
    flags: &ModeArgs,
    settings: &deduxit::Settings,
    show: Show,
    quiet: bool,
    deadline: &Deadline,
    sink: io::Sink,
) -> Result<Status> {
    if flags.given() {
        bail!(
            "the file is an outcome of {} logic, which is checked by its own rules: leave out \
             the mode flags",
            outcome.logic
        );
    }
    let logic = outcome.logic;
    on_large_stack(settings.limits.stack_bytes(), move || {
        let image = match &outcome.search {
            ordinary::Search::Embedding { linear, .. } => Some(&**linear),
            _ => None,
        };
        let mut out = sink.open(show.format.is_binary())?;
        let (status, keep) = match (&outcome.verdict, image) {
            (ordinary::Verdict::Valid(ordinary::Evidence::Derivation(d)), image) => {
                let proof = image.and_then(|linear| match linear.verdict() {
                    deduxit::linear::Verdict::Proved(proof) => Some((&**proof, linear.mode())),
                    _ => None,
                });
                // The image's proof, checked beside the derivation, must be
                // of the derivation's sequent, translated as the file says.
                let why = (!crate::grade::proves_in(d.logic(), logic))
                    .then_some("the file's derivation is of a logic that proves nothing of its own")
                    .or_else(|| {
                        proof.and_then(|(proof, mode)| {
                            image_untied(&outcome, proof.sequent(), proof.goal().is_some(), mode)
                                .or_else(|| {
                                    (!derivation_translates_to(
                                        d,
                                        &outcome,
                                        proof.sequent(),
                                        &show.limits,
                                    ))
                                    .then_some(
                                        "the file's derivation is of another sequent than its \
                                     translation's proof",
                                    )
                                })
                        })
                    });
                match why {
                    Some(why) => {
                        let line = format!(
                            "unknown: {why}, so the file's outcome of {logic} logic is not \
                             confirmed"
                        );
                        (
                            Status::Unknown,
                            unchecked_into(&line, Some(logic), &show, &mut out)?,
                        )
                    }
                    None => check_derivation(d, proof, &show, quiet, deadline, &mut out)?,
                }
            }
            (ordinary::Verdict::Valid(_), Some(linear)) => match linear.verdict() {
                deduxit::linear::Verdict::Proved(proof) => {
                    let (proof, mode) = (&**proof, linear.mode());
                    // An intuitionistic image's proof claimed for minimal
                    // logic proves nothing of it (`false |- a`), and the
                    // image is all the file holds of the sequent.
                    let why = image_untied(&outcome, proof.sequent(), proof.goal().is_some(), mode)
                        .or_else(|| {
                            (logic == ordinary::Logic::Minimal
                                && reads_zero(proof.sequent(), &show.limits) != Some(false))
                            .then_some(
                                "the translated sequent reads ⊥ as 0, as intuitionistic logic's \
                                 images do, or its sides cannot be read",
                            )
                        });
                    match why {
                        Some(why) => {
                            let line = format!(
                                "unknown: {why}, so the file's outcome of {logic} logic is not \
                                 confirmed"
                            );
                            (
                                Status::Unknown,
                                unchecked_into(&line, Some(logic), &show, &mut out)?,
                            )
                        }
                        None => check_into(proof, mode, &show, quiet, deadline, &mut out)?,
                    }
                }
                _ => bail!("the outcome's image holds no proof"),
            },
            // A countermodel beside the image's refutation is checked
            // first: where it is wrong, that is the answer.
            (ordinary::Verdict::NotValid(_), Some(_))
                if outcome
                    .verdict
                    .counterexample()
                    .and_then(deduxit::ordinary::Counterexample::kripke)
                    .is_some_and(|countermodel| {
                        let over = || interrupted() || deadline.passed() || io::closed();
                        countermodel
                            .check(logic, &show.limits, |_| over())
                            .is_err_and(|error| !error.is_refusal())
                    }) =>
            {
                let countermodel = outcome
                    .verdict
                    .counterexample()
                    .and_then(deduxit::ordinary::Counterexample::kripke)
                    .expect("a countermodel");
                check_countermodel(countermodel, logic, &show, quiet, deadline, &mut out)?
            }
            // The translation may lose a first-order proof, so the image's
            // refutation leaves a first-order sequent open, as `prove`
            // says. A structure or Kripke structure beside the image would
            // be another sequent's for all the file shows (`prove` writes
            // none there), so it settles nothing either.
            (ordinary::Verdict::NotValid(_), Some(linear))
                if matches!(
                    linear.verdict(),
                    deduxit::linear::Verdict::Unprovable(disproof)
                        if first_order(disproof.sequent())
                ) =>
            {
                let line = format!(
                    "unknown: the file says a first-order sequent of {logic} logic is not valid \
                     by its translation's refutation, which leaves the sequent open, since the \
                     translation may lose its proofs"
                );
                (
                    Status::Unknown,
                    unchecked_into(&line, Some(logic), &show, &mut out)?,
                )
            }
            (ordinary::Verdict::NotValid(_), Some(linear)) => match linear.verdict() {
                // The refutation confirms the outcome only as the refutation
                // of the whole image in the translation's mode, with what
                // else the file holds of the same sequent: two pieces of
                // evidence of two sequents confirm neither.
                deduxit::linear::Verdict::Unprovable(disproof) => {
                    match untied(&outcome, disproof, &show.limits) {
                        Some(why) => {
                            let line = format!(
                                "unknown: {why}, so the file's outcome of {logic} logic is not \
                                 confirmed"
                            );
                            (
                                Status::Unknown,
                                unchecked_into(&line, Some(logic), &show, &mut out)?,
                            )
                        }
                        None => check_disproof((**disproof).clone(), &show, deadline, &mut out)?,
                    }
                }
                _ => bail!("the outcome's image holds no refutation"),
            },
            (ordinary::Verdict::NotValid(_), None)
                if outcome
                    .verdict
                    .counterexample()
                    .and_then(deduxit::ordinary::Counterexample::kripke)
                    .is_some() =>
            {
                let countermodel = outcome
                    .verdict
                    .counterexample()
                    .and_then(deduxit::ordinary::Counterexample::kripke)
                    .expect("a countermodel");
                check_countermodel(countermodel, logic, &show, quiet, deadline, &mut out)?
            }
            (ordinary::Verdict::NotValid(_), None)
                if outcome
                    .verdict
                    .counterexample()
                    .and_then(deduxit::ordinary::Counterexample::structure)
                    .is_some() =>
            {
                let structure = outcome
                    .verdict
                    .counterexample()
                    .and_then(deduxit::ordinary::Counterexample::structure)
                    .expect("a structure");
                check_structure(structure, logic, &show, quiet, deadline, &mut out)?
            }
            (ordinary::Verdict::NotValid(_), None)
                if outcome
                    .verdict
                    .counterexample()
                    .and_then(deduxit::ordinary::Counterexample::kripke_structure)
                    .is_some() =>
            {
                let kripke = outcome
                    .verdict
                    .counterexample()
                    .and_then(deduxit::ordinary::Counterexample::kripke_structure)
                    .expect("a Kripke model");
                check_kripke_structure(kripke, logic, &show, quiet, deadline, &mut out)?
            }
            (ordinary::Verdict::NotValid(_), None) => {
                let by = match outcome.method() {
                    Some(ordinary::Method::Sat) => "the SAT solver",
                    Some(ordinary::Method::Connection) => "the connection prover",
                    Some(ordinary::Method::Grounding) => "grounding",
                    Some(ordinary::Method::Models) => "the model search",
                    None => "a search outside deduxit",
                    _ => "LJT",
                };
                let line = format!(
                    "unknown: the file is the outcome of a sequent of {logic} logic found not valid by \
                     {by}, and holds no refutation to check"
                );
                (
                    Status::Unknown,
                    unchecked_into(&line, Some(logic), &show, &mut out)?,
                )
            }
            // The reader computed the table again and found the file's.
            (ordinary::Verdict::Valid(ordinary::Evidence::Table), None) => match &outcome.search {
                // A truth table decides classical logic alone.
                ordinary::Search::Table(_) if logic != ordinary::Logic::Classical => {
                    let line = format!(
                        "unknown: a truth table decides classical logic alone, so the file's \
                         outcome of {logic} logic is not confirmed"
                    );
                    (
                        Status::Unknown,
                        unchecked_into(&line, Some(logic), &show, &mut out)?,
                    )
                }
                ordinary::Search::Table(table) => {
                    (Status::Yes, checked_table(table, logic, &show, &mut out)?)
                }
                _ => bail!("the outcome is valid by a truth table it does not hold"),
            },
            _ => {
                let line = format!(
                    "unknown: the file is the outcome of a sequent of {logic} logic whose search \
                     found no verdict, and holds no proof to check"
                );
                (
                    Status::Unknown,
                    unchecked_into(&line, Some(logic), &show, &mut out)?,
                )
            }
        };
        if keep {
            out.finish()?;
        }
        anyhow::Ok(status)
    })?
}

/// Returns why the image's refutation `disproof` does not stand for the
/// propositional outcome as a whole, or `None` where it does: the
/// translation must decide the outcome's logic, and the refutation must
/// refute the whole image (no goal) in the mode the translation decides
/// its images in, no first-order countermodel may stand beside it, and a
/// countermodel (right, or too large to check: a wrong one is answered
/// before) must be of the sequent the image translates, its sequent
/// translated as the outcome says. A countermodel is propositional (its
/// check refuses a first-order arena), so that image holds no binder and
/// its text is the formula. A translation refused at a bound is no
/// agreement.
fn untied(
    outcome: &ordinary::Outcome,
    disproof: &Disproof,
    limits: &Limits,
) -> Option<&'static str> {
    let ordinary::Search::Embedding { translation, .. } = outcome.search else {
        return Some("the file's refutation is of no translation");
    };
    if let Some(why) = image_untied(
        outcome,
        disproof.sequent(),
        disproof.goal().is_some(),
        disproof.mode(),
    ) {
        return Some(why);
    }
    if outcome
        .verdict
        .counterexample()
        .and_then(deduxit::ordinary::Counterexample::structure)
        .is_some()
        || outcome
            .verdict
            .counterexample()
            .and_then(deduxit::ordinary::Counterexample::kripke_structure)
            .is_some()
    {
        return Some("a first-order countermodel stands beside a propositional translation");
    }
    let countermodel = outcome
        .verdict
        .counterexample()
        .and_then(deduxit::ordinary::Counterexample::kripke)?;
    let agrees = ordinary::translate(&countermodel.sequent, outcome.logic, translation, limits)
        .is_ok_and(|translated| translated.sequent().to_string() == disproof.sequent().to_string());
    (!agrees).then_some(
        "the file's countermodel is of another sequent than its translation's refutation",
    )
}

/// Returns why the evidence on the image `sequent`, a proof or refutation
/// in `mode` (of a goal of it where `goal`), cannot stand for the
/// outcome's claim, or `None` where it may: the translation must decide
/// the logic, the evidence be of the whole image in the translation's
/// mode, and an intuitionistic claim not rest on a minimal image, which
/// writes `⊥` as the atom [`ordinary::FALSE`] (no ordinary atom may be
/// called so). A minimal claim over an intuitionistic image, which writes
/// `⊥` as `0`, is not tested here: its refutation shows the claim anyway,
/// and [`reads_zero`] tests its proof.
fn image_untied(
    outcome: &ordinary::Outcome,
    sequent: &deduxit::linear::Sequent,
    goal: bool,
    mode: Mode,
) -> Option<&'static str> {
    let ordinary::Search::Embedding { translation, .. } = outcome.search else {
        return Some("the file's evidence is of no translation");
    };
    if !translation.decides(outcome.logic) {
        return Some("the file's translation does not decide its logic");
    }
    if goal {
        return Some(
            "the translation's evidence is of a goal, not of the whole translated sequent",
        );
    }
    if mode != translation.target().mode {
        return Some("the translation's evidence is in another mode than the translation's");
    }
    let reads_atom = sequent
        .atom_names()
        .iter()
        .any(|name| name == ordinary::FALSE);
    (outcome.logic == ordinary::Logic::Intuitionistic && reads_atom)
        .then_some("the translated sequent reads ⊥ as the atom false, as minimal logic's images do")
}

/// Returns whether the image `sequent`, read with its sides as
/// intuitionistic linear logic, holds `0`: an intuitionistic translation's
/// `⊥`, which a minimal one writes as the atom [`ordinary::FALSE`] (in the
/// one-sided sequent a `0` may be a hypothesis's `⊤` too, so the reading
/// tells). `None` where the reading is refused.
fn reads_zero(sequent: &deduxit::linear::Sequent, limits: &Limits) -> Option<bool> {
    let forest = Forest::within(sequent, limits).ok()?;
    let reading = Reading::new(&forest).ok()?;
    Some((0..forest.len()).any(|o| {
        u32::try_from(o).is_ok_and(|o| {
            reading.connective(deduxit::linear::OccId::new(o))
                == deduxit::linear::occurrences::IllConnective::Zero
        })
    }))
}

/// Returns whether the derivation `d`'s sequent, translated as `outcome`
/// says, is the image `image` the outcome's proof proves: the derivation
/// and the proof are then of one sequent. Compared as [`same_shape`] says,
/// not as text: the translation reads the derivation's eigenvariables as
/// constants of its own, and the printer then names a binder apart from
/// them (`∀a_1`).
fn derivation_translates_to(
    d: &ordinary::Derivation,
    outcome: &ordinary::Outcome,
    image: &deduxit::linear::Sequent,
    limits: &Limits,
) -> bool {
    let ordinary::Search::Embedding { translation, .. } = outcome.search else {
        return false;
    };
    let (left, right) = d.sequent();
    ordinary::Sequent::new(d.formulas().clone(), left.to_vec(), right.to_vec())
        .and_then(|sequent| ordinary::translate(&sequent, outcome.logic, translation, limits))
        .is_ok_and(|translated| same_shape(translated.sequent(), image))
}

/// Returns whether two linear sequents are one formula for formula: the
/// same roots and antecedents, each term the same connective over the same
/// operands, each atom of the same name (a predicate's with the same
/// arguments: a function symbol by its name and arity, a bound variable by
/// its index), walked from the roots through both JSON forms with a stack
/// of its own. Binders' names and the symbols no root reaches are not
/// compared.
fn same_shape(a: &deduxit::linear::Sequent, b: &deduxit::linear::Sequent) -> bool {
    use serde_json::Value;
    /// What a pair of indices points into.
    #[derive(Clone, Copy)]
    enum At {
        /// The terms.
        Term,
        /// The atoms.
        Atom,
        /// The first-order terms.
        Fo,
    }
    let (Ok(a), Ok(b)) = (serde_json::to_value(a), serde_json::to_value(b)) else {
        return false;
    };
    let at = |v: &Value, key: &str, i: u64| -> Option<Value> {
        v.get(key)?.get(usize::try_from(i).ok()?).cloned()
    };
    let symbol = |v: &Value, i: &Value| -> Option<Value> {
        v.get("symbols")?
            .get(usize::try_from(i.as_u64()?).ok()?)
            .cloned()
    };
    let (Some(roots_a), Some(roots_b)) = (a["roots"].as_array(), b["roots"].as_array()) else {
        return false;
    };
    if roots_a.len() != roots_b.len() || a.get("antecedents") != b.get("antecedents") {
        return false;
    }
    let mut stack: Vec<(At, Value, Value)> = roots_a
        .iter()
        .zip(roots_b)
        .map(|(x, y)| (At::Term, x.clone(), y.clone()))
        .collect();
    // Each pair once: the terms are a DAG, and a shared one walked as a
    // tree would cost its unfolded size.
    let mut seen = std::collections::HashSet::new();
    while let Some((kind, x, y)) = stack.pop() {
        let (Some(x), Some(y)) = (x.as_u64(), y.as_u64()) else {
            return false;
        };
        if !seen.insert((kind as u8, x, y)) {
            continue;
        }
        let key = match kind {
            At::Term => "terms",
            At::Atom => "atoms",
            At::Fo => "fo",
        };
        let (Some(tx), Some(ty)) = (at(&a, key, x), at(&b, key, y)) else {
            return false;
        };
        match (&tx, &ty) {
            // A unit, or a propositional atom by its name.
            (Value::String(p), Value::String(q)) => {
                if p != q {
                    return false;
                }
            }
            (Value::Object(p), Value::Object(q)) => {
                let (Some((kp, vp)), Some((kq, vq))) = (p.iter().next(), q.iter().next()) else {
                    return false;
                };
                if p.len() != 1 || q.len() != 1 || kp != kq {
                    return false;
                }
                match (kind, kp.as_str()) {
                    (At::Term, "V" | "D") => stack.push((At::Atom, vp.clone(), vq.clone())),
                    // A bound variable by its index.
                    (At::Fo, "B") => {
                        if vp != vq {
                            return false;
                        }
                    }
                    // A predicate or a function symbol and its arguments.
                    (At::Atom, "P") | (At::Fo, "F") => {
                        let (Some(sp), Some(sq)) = (vp.get(0), vq.get(0)) else {
                            return false;
                        };
                        if symbol(&a, sp).is_none() || symbol(&a, sp) != symbol(&b, sq) {
                            return false;
                        }
                        let (Some(ap), Some(aq)) = (
                            vp.get(1).and_then(Value::as_array),
                            vq.get(1).and_then(Value::as_array),
                        ) else {
                            return false;
                        };
                        if ap.len() != aq.len() {
                            return false;
                        }
                        stack.extend(
                            ap.iter()
                                .zip(aq)
                                .map(|(s, t)| (At::Fo, s.clone(), t.clone())),
                        );
                    }
                    (At::Term, _) => match (vp, vq) {
                        (Value::Array(xs), Value::Array(ys)) if xs.len() == ys.len() => {
                            stack.extend(
                                xs.iter()
                                    .zip(ys)
                                    .map(|(s, t)| (At::Term, s.clone(), t.clone())),
                            );
                        }
                        (Value::Number(_), Value::Number(_)) => {
                            stack.push((At::Term, vp.clone(), vq.clone()));
                        }
                        _ => return false,
                    },
                    // Anything else must be written alike.
                    _ => {
                        if vp != vq {
                            return false;
                        }
                    }
                }
            }
            _ => return false,
        }
    }
    true
}

/// Returns whether an image is a first-order sequent's: it has a
/// quantifier or an atom with arguments. Its first-order tables alone do
/// not say: a JSON sequent may leave them out beside a quantifier, or
/// hold predicates of no arguments.
fn first_order(sequent: &deduxit::linear::Sequent) -> bool {
    sequent.fragment().has_quantifiers()
        || (0..sequent.atom_names().len()).any(|atom| {
            u32::try_from(atom).is_ok_and(|atom| {
                sequent
                    .atom_predicate(deduxit::linear::Atom::new(atom))
                    .is_some_and(|(_, args)| !sequent.arguments(args).is_empty())
            })
        })
}

/// Writes the verdict on a truth table that shows its sequent valid, which
/// the reader computed again: as text, or as `check`'s JSON. Returns
/// whether the output is to be finished.
fn checked_table(
    table: &ordinary::TruthTable,
    logic: ordinary::Logic,
    show: &Show,
    out: &mut io::Output,
) -> Result<bool> {
    let sequent = abbreviated(table.sequent(), show.abbreviate, 0);
    let line = format!(
        "valid truth table of {sequent} ({logic} logic): none of its {} falsifies it",
        crate::show::counted(
            usize::try_from(table.rows()).unwrap_or(usize::MAX),
            "row",
            "rows"
        )
    );
    if show.format == Format::Json {
        let checked = Checked::new("valid").with_logic(logic);
        serde_json::to_writer(out.stream(), &checked)?;
        return Ok(true);
    }
    let line = show.verdict.then_some(line);
    show.open(out, line.as_deref())?;
    show.close(out, Shown::Nothing, line.as_deref())
}

/// Writes the line of a document that holds nothing to check, as text or
/// as `check`'s JSON, whatever `--no-verdict` says, and returns whether
/// the output is to be finished.
fn unchecked_into(
    line: &str,
    logic: Option<ordinary::Logic>,
    show: &Show,
    out: &mut io::Output,
) -> Result<bool> {
    if show.format == Format::Json {
        let checked = Checked::new("unknown")
            .with_logic(logic)
            .with_message(line.to_owned());
        serde_json::to_writer(out.stream(), &checked)?;
        return Ok(true);
    }
    show.open(out, Some(line))?;
    show.close(out, Shown::Nothing, Some(line))
}

/// Checks a derivation of LK or LJ by the rules of its calculus, and the
/// image's `proof` in its mode where the embedding found one, within the
/// time limit and the bounds, and writes the verdict and the derivation,
/// or the verdict as JSON; returns the verdict's status and whether the
/// output is to be finished.
///
/// # Errors
///
/// An output that cannot be written.
pub(crate) fn check_derivation(
    d: &ordinary::Derivation,
    proof: Option<(&Proof, Mode)>,
    show: &Show,
    quiet: bool,
    deadline: &Deadline,
    out: &mut io::Output,
) -> Result<(Status, bool)> {
    let over = || interrupted() || deadline.passed() || io::closed();
    let mut result = d.check(&show.limits, |_| over());
    if let (Ok(()), Some((proof, mode))) = (&result, proof)
        && let Err(error) = proof.check_within(mode, &show.limits, |_| over())
    {
        result = Err(Error::from(error));
    }
    let status = match &result {
        Ok(()) => Status::Yes,
        Err(error) if error.is_refusal() => Status::Unknown,
        Err(_) => Status::No,
    };
    let logic = d.logic();
    let calculus = logic.calculus();
    let (left, right) = d.sequent();
    let side = |ids: &[ordinary::NodeId]| {
        ids.iter()
            .map(|&id| d.formulas().formula(id).to_string())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let sequent = abbreviated(
        &match left {
            [] => format!("⊢ {}", side(right)),
            _ => format!("{} ⊢ {}", side(left), side(right)),
        },
        show.abbreviate,
        left.len() + right.len(),
    );
    let line = match &result {
        Ok(()) => format!("valid derivation in {calculus} of {sequent} ({logic} logic)"),
        Err(error) if status == Status::Unknown => {
            let flag = crate::settings::raise(error.setting(), crate::settings::LIMITS);
            let advice = match error.setting() {
                _ if !flag.is_empty() => flag,
                _ => match stopped(deadline) {
                    Some(Stop::Timeout(t)) => format!(
                        ": the time limit of {t:?} was reached; --timeout DURATION gives the \
                         check longer"
                    ),
                    _ => String::new(),
                },
            };
            format!(
                "unknown: the derivation in {calculus} of {sequent} ({logic} logic) is not \
                 checked: {error}{advice}"
            )
        }
        Err(error) => {
            format!("invalid derivation in {calculus} of {sequent} ({logic} logic): {error}")
        }
    };
    if show.format == Format::Json {
        let lambda = match (&result, show.lambda) {
            (Ok(()), Some(_)) => {
                let term = d.term(&show.limits, |_| over());
                Some(lambda_json(term, show, over)?)
            }
            _ => None,
        };
        let checked = Checked::of(status)
            .with_logic(logic)
            .with_error(result.as_ref().err().cloned())
            .with_message(result.is_err().then_some(line))
            .with_lambda(lambda);
        serde_json::to_writer(out.stream(), &checked)?;
        return Ok((status, true));
    }
    let line = (show.verdict || result.is_err()).then_some(line);
    let prefix = show.open(out, line.as_deref())?;
    if result.is_err() || quiet {
        return Ok((status, show.close(out, Shown::Nothing, line.as_deref())?));
    }
    let why = || Stop::why(stopped(deadline));
    // `--tree never` leaves the derivation out: neither built as a view
    // nor written, which for a deep formula is most of the time.
    let shown = if show.tree == crate::argument_parsing::Tree::Never {
        Shown::Nothing
    } else {
        crate::show::shown(
            crate::ordinary::shown(d.clone(), show),
            show.fit(),
            show,
            every_steps(&over),
            why,
            prefix.as_deref(),
            out,
        )?
    };
    let drawn = matches!(shown, Shown::Written | Shown::Rendered(_));
    let keep = show.close(out, shown, line.as_deref())?;
    if let (Some(_), Format::Text) = (show.lambda, show.format) {
        let term = d.term(&show.limits, |_| over());
        show.after(out, &lambda_line(term, show, over), drawn)?;
    }
    Ok((status, keep))
}

/// Checks that an outcome's Kripke model refutes its sequent in `logic`,
/// and writes the verdict and the model, or the verdict as JSON; returns
/// the verdict's status (valid 0, invalid 1, unknown 3) and whether the
/// output is to be finished.
///
/// # Errors
///
/// An output that cannot be written.
pub(crate) fn check_countermodel(
    countermodel: &ordinary::Countermodel,
    logic: ordinary::Logic,
    show: &Show,
    quiet: bool,
    deadline: &Deadline,
    out: &mut io::Output,
) -> Result<(Status, bool)> {
    let over = || interrupted() || deadline.passed() || io::closed();
    let result = countermodel.check(logic, &show.limits, |_| over());
    let status = match &result {
        Ok(()) => Status::Yes,
        // Two formulas right of `⊢` outside classical logic make no
        // refutation of that logic.
        Err(Error::Succedents { .. }) => Status::No,
        Err(error) if error.is_refusal() => Status::Unknown,
        Err(_) => Status::No,
    };
    let sequent = abbreviated(&countermodel.sequent, show.abbreviate, 0);
    let model = &countermodel.model;
    let line = match &result {
        Ok(()) => format!(
            "valid refutation of {sequent} ({logic} logic): a Kripke model of {} refutes it at \
             world {}",
            crate::show::counted(model.worlds.len(), "world", "worlds"),
            model.world
        ),
        Err(error) if status == Status::No => {
            format!("invalid refutation of {sequent} ({logic} logic): {error}")
        }
        Err(error) => {
            format!("unknown: the refutation of {sequent} ({logic} logic) is not checked: {error}")
        }
    };
    if show.format == Format::Json {
        let checked = Checked::of(status)
            .with_logic(logic)
            .with_error(result.as_ref().err().cloned())
            .with_message(result.is_err().then_some(line));
        serde_json::to_writer(out.stream(), &checked)?;
        return Ok((status, true));
    }
    let line = (show.verdict || result.is_err()).then_some(line);
    let prefix = show.open(out, line.as_deref())?;
    let shown = match show.format {
        _ if result.is_err() => Shown::Nothing,
        Format::Rocq => countermodel_into(countermodel, logic, show, prefix.as_deref(), out, over),
        Format::Svg | Format::Png | Format::Pdf | Format::Latex | Format::Typst => model_drawn(
            countermodel,
            logic,
            show,
            prefix.as_deref(),
            out,
            &over,
            &|| Stop::why(stopped(deadline)),
        )?,
        Format::Text | Format::Json => Shown::Nothing,
    };
    let keep = show.close(out, shown, line.as_deref())?;
    if result.is_ok() && !quiet && show.format == Format::Text {
        show.after(out, &countermodel.to_string(), false)?;
    }
    Ok((status, keep))
}

/// Checks that an outcome's finite structure refutes its first-order
/// sequent, and writes the verdict and the structure, or the verdict as
/// JSON; returns the verdict's status (valid 0, invalid 1, unknown 3) and
/// whether the output is to be finished.
///
/// # Errors
///
/// An output that cannot be written.
fn check_structure(
    countermodel: &ordinary::FiniteCountermodel,
    logic: ordinary::Logic,
    show: &Show,
    quiet: bool,
    deadline: &Deadline,
    out: &mut io::Output,
) -> Result<(Status, bool)> {
    let over = || interrupted() || deadline.passed() || io::closed();
    let result = countermodel.check(logic, &show.limits, |_| over());
    let structure = &countermodel.structure;
    let model = format!(
        "a finite structure of {}",
        crate::show::counted(structure.size as usize, "element", "elements")
    );
    let refuted = Refuted {
        sequent: &countermodel.sequent,
        model,
        text: structure,
        shown: FirstOrderModel::Structure(countermodel),
    };
    write_refuted(&refuted, result, (logic, deadline), show, quiet, out)
}

/// Checks that an outcome's Kripke model with growing domains refutes its
/// first-order sequent, and writes the verdict and the model, or the
/// verdict as `check`'s JSON; returns the status (0 for a valid
/// refutation, 1 for an invalid one, 3 for a check a bound or the time
/// limit gave up) and whether the output is to be finished.
fn check_kripke_structure(
    countermodel: &ordinary::KripkeCountermodel,
    logic: ordinary::Logic,
    show: &Show,
    quiet: bool,
    deadline: &Deadline,
    out: &mut io::Output,
) -> Result<(Status, bool)> {
    let over = || interrupted() || deadline.passed() || io::closed();
    let result = countermodel.check(logic, &show.limits, |_| over());
    let model = format!(
        "a Kripke model of {}",
        crate::show::counted(countermodel.model.worlds.len(), "world", "worlds")
    );
    let refuted = Refuted {
        sequent: &countermodel.sequent,
        model,
        text: &countermodel.model,
        shown: FirstOrderModel::Kripke(countermodel),
    };
    write_refuted(&refuted, result, (logic, deadline), show, quiet, out)
}

/// A first-order refutation by a model, as `check` writes it.
struct Refuted<'a> {
    /// The sequent refuted.
    sequent: &'a ordinary::Sequent,
    /// The model in words: `a finite structure of 2 elements`.
    model: String,
    /// The model, written as text after the verdict of a valid
    /// refutation only (a refused one may be too large to write).
    text: &'a dyn std::fmt::Display,
    /// The model, for its certificate and its drawing.
    shown: FirstOrderModel<'a>,
}

/// Writes the verdict of a checked first-order refutation by a model and
/// the model, or the verdict as `check`'s JSON; returns the status and
/// whether the output is to be finished.
fn write_refuted(
    refuted: &Refuted<'_>,
    result: Result<(), deduxit::Error>,
    (logic, deadline): (ordinary::Logic, &Deadline),
    show: &Show,
    quiet: bool,
    out: &mut io::Output,
) -> Result<(Status, bool)> {
    let status = match &result {
        Ok(()) => Status::Yes,
        Err(error) if error.is_refusal() => Status::Unknown,
        Err(_) => Status::No,
    };
    let sequent = abbreviated(refuted.sequent, show.abbreviate, 0);
    let line = match &result {
        Ok(()) => format!(
            "valid refutation of {sequent} ({logic} logic): {} refutes it",
            refuted.model
        ),
        Err(error) if status == Status::No => {
            format!("invalid refutation of {sequent} ({logic} logic): {error}")
        }
        Err(error) => {
            format!("unknown: the refutation of {sequent} ({logic} logic) is not checked: {error}")
        }
    };
    if show.format == Format::Json {
        let checked = Checked::of(status)
            .with_logic(logic)
            .with_error(result.as_ref().err().cloned())
            .with_message(result.is_err().then_some(line));
        serde_json::to_writer(out.stream(), &checked)?;
        return Ok((status, true));
    }
    let line = (show.verdict || result.is_err()).then_some(line);
    let prefix = show.open(out, line.as_deref())?;
    let over = || interrupted() || deadline.passed() || io::closed();
    let shown = match show.format {
        _ if result.is_err() => Shown::Nothing,
        Format::Rocq => {
            first_order_certificate_into(refuted.shown, logic, show, prefix.as_deref(), out, over)
        }
        Format::Svg | Format::Png | Format::Pdf | Format::Latex | Format::Typst => {
            first_order_model_drawn(
                refuted.shown,
                logic,
                show,
                prefix.as_deref(),
                out,
                &over,
                &|| Stop::why(stopped(deadline)),
            )?
        }
        Format::Text | Format::Json => Shown::Nothing,
    };
    let keep = show.close(out, shown, line.as_deref())?;
    if result.is_ok() && !quiet && show.format == Format::Text {
        show.after(out, &refuted.text.to_string(), false)?;
    }
    Ok((status, keep))
}

/// Checks a Kripke model the user gives against a sequent of ordinary
/// logic: that it is a model of the logic, then whether the sequent holds
/// at `world`, or at every world, and where it fails, at which world and
/// what that world forces of each subformula. Writes the verdict as text
/// or as `check`'s JSON; returns the status (0 where the sequent holds, 1
/// where it fails, 3 for a check a bound or the time limit gave up) and
/// whether the output is to be finished.
///
/// # Errors
///
/// A sequent that cannot be read, a model that is not one of the logic, a
/// world the model does not have, an output that cannot be written.
pub(crate) fn check_model(
    model: &deduxit::kripke::Model,
    (text, logic): (&str, ordinary::Logic),
    world: Option<u32>,
    (settings, show): (&deduxit::Settings, &Show),
    deadline: &Deadline,
    out: &mut io::Output,
) -> Result<(Status, bool)> {
    let limits = settings.limits;
    let sequent = ordinary::Sequent::parse_within(text, &limits).map_err(|error| match error {
        Error::Parse(_) => crate::parse_error(text, error),
        error => error.into(),
    })?;
    if let Some(w) = world {
        model.check_world(w)?;
    }
    let over = || interrupted() || deadline.passed() || io::closed();
    let forcing = match model.forcing(&sequent, logic, &limits, |_| over()) {
        Ok(forcing) => forcing,
        Err(Error::InvalidModel { reason, .. }) => {
            bail!("the file is no Kripke model of {logic} logic: {reason}")
        }
        Err(error @ Error::Succedents { .. }) => return Err(error.into()),
        Err(error) if error.is_refusal() => {
            let line = format!("unknown: the model is not checked: {error}");
            return Ok((
                Status::Unknown,
                unchecked_into(&line, Some(logic), show, out)?,
            ));
        }
        Err(error) => return Err(error.into()),
    };
    let shown = abbreviated(&sequent, show.abbreviate, 0);
    let at = |w: Option<u32>| match w {
        Some(w) => format!("at world {w}"),
        None => "at every world".to_owned(),
    };
    let failing = match world {
        Some(w) => forcing.failing(w),
        None => forcing.failing_anywhere(),
    };
    let formulas = sequent.formulas();
    let forced = |w: u32| -> Vec<(String, bool)> {
        forcing
            .at(w)
            .map(|(id, forced)| (formulas.formula(id).to_string(), forced))
            .collect()
    };
    let (status, line) = match failing {
        None => (
            Status::Yes,
            format!("the model satisfies {shown} {}", at(world)),
        ),
        Some(v) => (
            Status::No,
            format!(
                "the model does not satisfy {shown} {}: world {v} forces each formula left of ⊢ \
                 and not the one right of it",
                at(world)
            ),
        ),
    };
    if show.format == Format::Json {
        let failing = failing.map(|v| {
            let forcing: Vec<serde_json::Value> = forced(v)
                .into_iter()
                .map(|(formula, forced)| serde_json::json!({"formula": formula, "forced": forced}))
                .collect();
            serde_json::json!({"world": v, "forcing": forcing})
        });
        let checked = Checked::new(if status == Status::Yes {
            "valid"
        } else {
            "invalid"
        })
        .with_logic(logic)
        .with_message((status != Status::Yes).then_some(line))
        .with_failing(failing);
        serde_json::to_writer(out.stream(), &checked)?;
        return Ok((status, true));
    }
    let mut text = line;
    if let Some(v) = failing {
        for (formula, forced) in forced(v) {
            let word = if forced { "forced" } else { "not forced" };
            text.push_str(&format!("\n  at world {v}: {formula} {word}"));
        }
    }
    let prefix = show.open(out, Some(&text))?;
    // A failing world refutes the sequent: the model about it is a
    // countermodel, with its certificate and its drawing.
    let refuting = failing.map(|v| {
        ordinary::Countermodel::new(
            sequent.clone(),
            deduxit::kripke::Model::new(model.worlds.clone(), v),
        )
    });
    let shown = match (&refuting, show.format) {
        (None, _) | (Some(_), Format::Text | Format::Json) => Shown::Nothing,
        (Some(countermodel), Format::Rocq) => {
            countermodel_into(countermodel, logic, show, prefix.as_deref(), out, over)
        }
        (
            Some(countermodel),
            Format::Svg | Format::Png | Format::Pdf | Format::Latex | Format::Typst,
        ) => model_drawn(
            countermodel,
            logic,
            show,
            prefix.as_deref(),
            out,
            &over,
            &|| Stop::why(stopped(deadline)),
        )?,
    };
    let keep = show.close(out, shown, Some(&text))?;
    Ok((status, keep))
}

/// Returns a sequent as `check` names it in a verdict: two-sided in an
/// intuitionistic mode where it has the reading, one-sided otherwise.
fn shown_sequent(sequent: &deduxit::linear::Sequent, mode: Mode, show: &Show) -> String {
    let formulas = sequent.roots().len();
    match Forest::new(sequent)
        .ok()
        .filter(|_| mode.is_intuitionistic())
        .and_then(|forest| {
            Reading::of_mode(&forest, mode)
                .ok()
                .map(|reading| abbreviated(&reading, show.abbreviate, formulas))
        }) {
        Some(two_sided) => two_sided,
        None => abbreviated(sequent, show.abbreviate, formulas),
    }
}

/// The wire level of `check`'s JSON: level 1 holds a verdict, a mode and
/// an error whole.
pub(crate) const CHECKED_LEVEL: u32 = 1;

/// What `check --format json` writes.
#[derive(serde::Serialize)]
pub(crate) struct Checked {
    /// The wire level.
    pub(crate) version: u32,
    /// `valid`, `invalid` or `unknown`.
    pub(crate) verdict: &'static str,
    /// The mode checked in, for linear logic.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) mode: Option<Mode>,
    /// The logic checked in, for ordinary logic.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) logic: Option<ordinary::Logic>,
    /// The calculus checked in, for a derivation in a calculus given as
    /// data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) calculus: Option<String>,
    /// The modal system checked in, for a modal outcome or a model checked
    /// under --system.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) system: Option<deduxit::modal::System>,
    /// Why the proof is not valid, as the library writes its errors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) error: Option<Error>,
    /// The error's message with formulas for its ids, or why the check
    /// was not made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) message: Option<String>,
    /// The proof's lambda-term, where `--lambda` asks for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) lambda: Option<serde_json::Value>,
    /// Where a Kripke model fails a sequent: the world, and what it
    /// forces of each subformula.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) failing: Option<serde_json::Value>,
}

impl Checked {
    /// Returns the record of a verdict, `valid`, `invalid` or `unknown`,
    /// with nothing else set.
    pub(crate) const fn new(verdict: &'static str) -> Self {
        Self {
            version: CHECKED_LEVEL,
            verdict,
            mode: None,
            logic: None,
            calculus: None,
            system: None,
            error: None,
            message: None,
            lambda: None,
            failing: None,
        }
    }

    /// Returns the record of a check's status: `valid` for yes, `unknown`
    /// for unknown, else `invalid`.
    pub(crate) const fn of(status: Status) -> Self {
        Self::new(match status {
            Status::Yes => "valid",
            Status::Unknown => "unknown",
            _ => "invalid",
        })
    }

    /// Returns the record with the linear mode checked in.
    pub(crate) fn with_mode(self, mode: impl Into<Option<Mode>>) -> Self {
        Self {
            mode: mode.into(),
            ..self
        }
    }

    /// Returns the record with the ordinary logic checked in.
    pub(crate) fn with_logic(self, logic: impl Into<Option<ordinary::Logic>>) -> Self {
        Self {
            logic: logic.into(),
            ..self
        }
    }

    /// Returns the record with the calculus checked in.
    pub(crate) fn with_calculus(self, calculus: impl Into<Option<String>>) -> Self {
        Self {
            calculus: calculus.into(),
            ..self
        }
    }

    /// Returns the record with the modal system checked in.
    pub(crate) fn with_system(self, system: impl Into<Option<deduxit::modal::System>>) -> Self {
        Self {
            system: system.into(),
            ..self
        }
    }

    /// Returns the record with why the proof is not valid.
    pub(crate) fn with_error(self, error: impl Into<Option<Error>>) -> Self {
        Self {
            error: error.into(),
            ..self
        }
    }

    /// Returns the record with the error's message, or why the check was
    /// not made.
    pub(crate) fn with_message(self, message: impl Into<Option<String>>) -> Self {
        Self {
            message: message.into(),
            ..self
        }
    }

    /// Returns the record with the proof's lambda-term.
    pub(crate) fn with_lambda(self, lambda: impl Into<Option<serde_json::Value>>) -> Self {
        Self {
            lambda: lambda.into(),
            ..self
        }
    }

    /// Returns the record with where a Kripke model fails the sequent.
    pub(crate) fn with_failing(self, failing: impl Into<Option<serde_json::Value>>) -> Self {
        Self {
            failing: failing.into(),
            ..self
        }
    }
}

/// Reads a proof file, its sequent within `limits.occurrences`; the
/// outcome of a sequent that was not proved is refused with what it is.
///
/// # Errors
///
/// A document that is no proof, or past the limit.
pub(crate) fn read_proof(text: &str, limits: &Limits) -> Result<Proof> {
    let mut document = serde_json::Deserializer::from_str(text);
    match deduxit::wire::upgrade::<Proof, _>(&mut document, limits).map_err(limit_advice) {
        Ok(proof) => {
            document
                .end()
                .context("not a proof in JSON: more follows it")?;
            Ok(proof)
        }
        Err(Ok(refused)) => Err(refused),
        Err(Err(error)) => {
            // An outcome without a proof is a file the user may well hand
            // over; say what it is rather than which key it lacks.
            /// The keys of an outcome looked for; serde skips the rest
            /// without holding it.
            #[derive(serde::Deserialize)]
            struct Outcome {
                /// The outcome's verdict.
                verdict: Option<String>,
                /// The logic of an ordinary outcome or derivation.
                logic: Option<String>,
            }
            let outcome = serde_json::from_str::<Outcome>(text).ok();
            if let Some(Outcome {
                verdict,
                logic: Some(logic),
            }) = &outcome
            {
                let what = if verdict.is_some() {
                    "an outcome"
                } else {
                    "a derivation"
                };
                bail!(
                    "the file is {what} of {logic} logic, which `check` reads, and this command \
                     reads proofs of linear logic: `prove --logic {logic} --linear --format json` \
                     writes the proof of its image"
                );
            }
            let verdict = outcome.and_then(|outcome| outcome.verdict);
            if let Some(verdict) = verdict.filter(|v| v != "proved") {
                bail!(
                    "the file is the outcome of a sequent the search found {verdict}: it holds no proof to check"
                );
            }
            Err(error.into())
        }
    }
}

/// Checks the proof, writes the verdict and the derivation into `out`,
/// and returns the verdict's status and whether the output is to be
/// finished ([`Show::close`]); the time limit and a closed standard
/// output stop the check and the derivation after it (Ctrl-C ends the
/// command: `check` installs `exit_on_interrupt`).
pub(crate) fn check_into(
    proof: &Proof,
    mode: Mode,
    show: &Show,
    quiet: bool,
    deadline: &Deadline,
    out: &mut io::Output,
) -> Result<(Status, bool)> {
    let format = show.format;
    let over = || interrupted() || deadline.passed() || io::closed();
    let result = proof.check_within(mode, &show.limits, |_| over());
    let status = match &result {
        Ok(()) => Status::Yes,
        Err(CheckError::Refused(_)) => Status::Unknown,
        Err(_) => Status::No,
    };
    let report = |e: &deduxit::linear::CheckError| {
        e.describe(proof)
            .in_mode(mode)
            .abbreviated(show.abbreviate)
            .to_string()
    };
    if format == Format::Json {
        if show.net && result.is_ok() && !quiet {
            nets_exist(proof.sequent(), mode)?;
            let why = || Stop::why(stopped(deadline));
            if net_json(None, proof, mode, show, &over, &why, out)? {
                return Ok((status, true));
            }
        }
        let (error, message) = match &result {
            Ok(()) => (None, None),
            Err(e) => (Some(Error::from(e.clone())), Some(report(e))),
        };
        let lambda = match (&result, show.lambda) {
            (Ok(()), Some(_)) => {
                let term = linear_term(proof, mode, show, over);
                Some(lambda_json(term, show, over)?)
            }
            _ => None,
        };
        let checked = Checked::of(status)
            .with_mode(mode)
            .with_error(error)
            .with_message(message)
            .with_lambda(lambda);
        serde_json::to_writer(out.stream(), &checked)?;
        return Ok((status, true));
    }
    // A sequent with no intuitionistic reading is an invalid proof in
    // intuitionistic mode, printed one-sided.
    let sequent = shown_sequent(proof.sequent(), mode, show);
    let line = match &result {
        Ok(()) => format!("valid proof of {sequent} ({mode})"),
        Err(e @ CheckError::Refused(refused)) => {
            let flag = crate::settings::raise(refused.refusal.setting(), crate::settings::LIMITS);
            let advice = match refused.refusal.setting() {
                _ if !flag.is_empty() => flag,
                _ => match stopped(deadline) {
                    Some(Stop::Timeout(t)) => format!(
                        ": the time limit of {t:?} was reached; --timeout DURATION gives the \
                         check longer"
                    ),
                    _ => String::new(),
                },
            };
            format!("unknown: the proof of {sequent} ({mode}) is not checked: {e}{advice}")
        }
        Err(e) => format!("invalid proof of {sequent} ({mode}): {}", report(e)),
    };
    let line = (show.verdict || result.is_err()).then_some(line);
    let prefix = show.open(out, line.as_deref())?;
    // The other formats write the term into their drawing.
    let lambda = |out: &mut io::Output, drawn: bool| match (show.lambda, format) {
        (Some(_), Format::Text) => {
            let term = linear_term(proof, mode, show, over);
            show.after(out, &lambda_line(term, show, over), drawn)
        }
        _ => Ok(()),
    };
    if result.is_err() || quiet {
        let keep = show.close(out, Shown::Nothing, line.as_deref())?;
        if result.is_ok() {
            lambda(out, false)?;
        }
        return Ok((status, keep));
    }
    let why = || Stop::why(stopped(deadline));
    if show.net {
        nets_exist(proof.sequent(), mode)?;
        let shown = net_into(None, proof, mode, show, &over, &why, prefix.as_deref(), out)?;
        return Ok((status, show.close(out, shown, line.as_deref())?));
    }
    let halt = every_steps(&over);
    let shown = derivation(proof, mode, None, show, halt, why, prefix.as_deref(), out)?;
    let drawn = matches!(shown, Shown::Written | Shown::Rendered(_));
    let keep = show.close(out, shown, line.as_deref())?;
    lambda(out, drawn)?;
    Ok((status, keep))
}
