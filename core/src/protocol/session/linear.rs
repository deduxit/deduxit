// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The linear suite's session over JSON.

use super::{Automatic, Changed, Judged, Session, SessionError, form, inverting, refusal, written};
use crate::linear::Step;
use crate::linear::nets::{MellStructure, NetError};
use crate::linear::proofs::interactive::{Candidate, Needs, Split, Status};
use crate::linear::{
    ClassicalSequent, CutFormula, Disproof, Document, DocumentForm, Fragment, IllSequent,
    IllSyntax, Interactive, Mode, Named, Outcome, Position, Sequent, Verdict, nets,
};
use crate::session::GoalId;
use crate::{Error, Limits, Progress, Settings, wire};
use serde::{Deserialize, Serialize};

/// The linear suite's session: a proof of a sequent of linear logic in a
/// mode, built step by step in the one-sided sequent calculus (or the
/// two-sided one of an intuitionistic mode).
///
/// - [`start`](Session::start) takes the sequent, typed or as JSON, and the
///   mode's name (`classical`, `affine`, `mix`, `intuitionistic`, …). In an
///   intuitionistic mode a typed sequent is read in the syntax the
///   settings' `linear.input.intuitionistic` names; in a commutative classical
///   mode it keeps how it was written ([`Interactive::writing`]).
/// - The session is [`Interactive`]'s document.
/// - The view is `{"layout", "mode", "fragment", "finished", "steps",
///   "goals", "inferences", "invertible", "cuts", "net", "opened",
///   "forest"}`: each goal `{"goal", "formulas"}`, a formula `{"text",
///   "occurrence", "side", "reading"}`; `invertible` the goals closed by an
///   invertible rule ([`Interactive::invertible_steps`]), `cuts` each cut's
///   `inference` and its `formula` as typed in the mode's syntax, `net`
///   `null` where the sequent has proof nets and otherwise the refusal
///   that says why not, `opened` each quantifier step's `inference` and
///   `term` (left out without quantifiers), `forest` the number of the
///   sequent's occurrences in a session with quantifiers.
/// - A place of [`candidates`](Session::candidates) is `{"position"}`.
/// - A step is `{"position", "rule", "left", "witness"}`: `left` the
///   positions going to the left premise of a `⊗` or Mix, `witness` an
///   `∃R`'s or `∀L`'s term as text ([`Interactive::witness`]), left out
///   for one left open.
/// - [`close`](Session::close) answers `refutation_checked` too, whether
///   an unprovable goal's refutation passed its check (`null` for another
///   outcome or where a bound ended the check); [`hint`](Session::hint)
///   answers `invertible`, whether the last step is invertible.
///
/// Needs the cargo feature `protocol` (on by default).
#[derive(Clone, Copy, Debug, Default)]
pub struct LinearSession;

/// A formula of a goal as a front end shows it.
#[derive(Serialize)]
struct Formula {
    /// The formula in the parser's Unicode syntax. In an intuitionistic
    /// mode it is the same as `reading`.
    text: String,
    /// Its occurrence in the sequent's forest.
    occurrence: crate::linear::OccId,
    /// In an intuitionistic mode, `input` for a hypothesis and `output`
    /// for the goal; `null` in a classical mode.
    side: Option<&'static str>,
    /// In an intuitionistic mode, the formula as the two-sided sequent
    /// writes it in its position. Left out in a classical mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    reading: Option<String>,
}

/// An open goal.
#[derive(Serialize)]
struct Goal {
    /// The goal's number, which every call on it takes.
    goal: GoalId,
    /// Its formulas in the order of their positions.
    formulas: Vec<Formula>,
}

/// What a front end shows of a session.
#[derive(Serialize)]
struct View {
    /// `tree`: a derivation.
    layout: &'static str,
    /// The session's mode.
    mode: Mode,
    /// The smallest fragment of the sequent, named in the mode.
    fragment: &'static str,
    /// Whether no goal is open.
    finished: bool,
    /// The steps taken.
    steps: usize,
    /// The open goals.
    goals: Vec<Goal>,
    /// For each inference `i<n>` of the drawing, its goal.
    inferences: Vec<GoalId>,
    /// The goals closed by an invertible rule, in order.
    invertible: Vec<GoalId>,
    /// The session's cuts, each with its formula as typed.
    cuts: Vec<CutMade>,
    /// `null` where the sequent has proof nets, else the refusal that
    /// says why not.
    net: Option<serde_json::Value>,
    /// The closed quantifier steps with the terms they took.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    opened: Vec<OpenedWith>,
    /// In a session with quantifiers, the number of the sequent's
    /// occurrences: a member below it is an occurrence, one past it an
    /// entry of the session's `instances.members`.
    #[serde(skip_serializing_if = "Option::is_none")]
    forest: Option<usize>,
}

/// A quantifier step and the term it took.
#[derive(Serialize)]
struct OpenedWith {
    /// The step's inference.
    inference: GoalId,
    /// The term as text; `null` for a witness left open.
    term: Option<String>,
}

/// A cut of a session: its inference and its formula as typed.
#[derive(Serialize)]
struct CutMade {
    /// The cut's inference.
    inference: GoalId,
    /// The cut formula in the mode's syntax: two-sided in an
    /// intuitionistic mode, as written in a classical session that keeps
    /// its record, else one-sided.
    formula: String,
}

impl View {
    /// Returns the view of a session.
    fn of(state: &Interactive) -> Self {
        let reading = state.reading();
        let fragment = state.sequent().fragment();
        let goals = state
            .goals()
            .map(|goal| Goal {
                goal,
                formulas: state
                    .goal(goal)
                    .unwrap_or_default()
                    .iter()
                    .map(|&member| {
                        let occurrence = state.occurrence(member);
                        let text = state.formula(member).to_string();
                        Formula {
                            occurrence,
                            side: reading.as_ref().map(|reading| {
                                match reading.position(occurrence) {
                                    Position::Input => "input",
                                    Position::Output => "output",
                                }
                            }),
                            // The session writes under its reading, an
                            // instance with its frame's terms.
                            reading: reading.as_ref().map(|_| text.clone()),
                            text,
                        }
                    })
                    .collect(),
            })
            .collect();
        let cuts = (state.cuts().into_iter())
            .map(|(goal, a)| CutMade {
                inference: goal,
                formula: match state.formula_as_written(a) {
                    Some(written) if !state.mode().is_intuitionistic() => written.to_string(),
                    _ => state.formula(a).to_string(),
                },
            })
            .collect();
        Self {
            layout: "tree",
            mode: state.mode(),
            fragment: fragment.name_in(state.mode()),
            finished: state.is_finished(),
            steps: state.steps(),
            goals,
            inferences: state.derivation_ids(),
            invertible: state.invertible_steps(),
            cuts,
            net: nets_exist(fragment, state.mode())
                .err()
                .and_then(|refusal| serde_json::to_value(Error::from(refusal)).ok()),
            opened: opened_with(state),
            forest: state.forest().has_binders().then(|| state.forest().len()),
        }
    }
}

/// Returns a session's closed quantifier steps with their terms.
fn opened_with(state: &Interactive) -> Vec<OpenedWith> {
    if !state.forest().has_binders() {
        return Vec::new();
    }
    // The session numbers its inferences with a `u32`, so the count fits.
    (0..state.derivation_ids().len() as u32)
        .map(GoalId::new)
        .filter_map(|goal| {
            let term = state.opened_term(goal)?;
            // An open witness is written with a `$`, which no term holds.
            let term = (!term.starts_with('$')).then_some(term);
            Some(OpenedWith {
                inference: goal,
                term,
            })
        })
        .collect()
}

/// Returns `Ok` where a sequent of `fragment` has proof nets in `mode`:
/// with boxes for exponentials.
fn nets_exist(fragment: Fragment, mode: Mode) -> Result<(), NetError> {
    if fragment.has_exponentials() {
        MellStructure::exist(fragment, mode)
    } else {
        nets::exist(fragment, mode)
    }
}

/// Returns a session's document with its view and what a call said.
fn changed(state: &Interactive, said: impl Serialize) -> Result<String, SessionError> {
    written(&Changed {
        session: state,
        view: View::of(state),
        said,
    })
}

/// A step as JSON: `{"position", "rule", "left", "witness"}`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StepForm {
    /// The position of the formula the rule acts on.
    position: usize,
    /// The rule's name.
    rule: String,
    /// The positions that go to the left premise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    left: Option<Vec<usize>>,
    /// The witness as text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    witness: Option<String>,
}

impl StepForm {
    /// Returns the step it names, its witness read in the session.
    fn step(&self, state: &Interactive) -> Result<Step, SessionError> {
        let rule: Named = self.rule.parse()?;
        let step = Step::new(self.position, rule);
        let step = match &self.left {
            Some(left) => step.left(left),
            None => step,
        };
        Ok(match &self.witness {
            Some(text) => step.with_witness(
                state
                    .witness(text)
                    .map_err(|e| SessionError::described(e.into(), state))?,
            ),
            None => step,
        })
    }

    /// Returns the form of a step, with no witness.
    fn of(step: &Step) -> Self {
        Self {
            position: step.position,
            rule: step.rule.to_string(),
            left: match &step.split {
                Split::Left { positions, .. } => Some(positions.clone()),
                _ => None,
            },
            witness: None,
        }
    }
}

/// A place of a goal: the position of a formula.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Place {
    /// The formula's position.
    position: usize,
}

/// What a step opened.
#[derive(Serialize)]
struct Opened {
    /// The goals the step opened, in the order of the rule's premises; with
    /// `session.invertible` on, the goals the invertible steps after it
    /// left open, from left to right.
    opened: Vec<GoalId>,
    /// The invertible steps taken after it.
    #[serde(flatten)]
    automatic: Automatic,
}

/// What closing a goal did.
#[derive(Serialize)]
struct Closing {
    /// The search's outcome. A proof in it proves the goal alone.
    outcome: Outcome,
    /// `null` when the proof was grafted or there was none, else the
    /// refusal of the graft.
    refused: Option<serde_json::Value>,
    /// For an unprovable goal, whether its refutation passed its check.
    refutation_checked: Option<bool>,
}

/// What a hint found.
#[derive(Serialize)]
struct Hint {
    /// The search's outcome on the goal.
    outcome: Outcome,
    /// The first steps of the proof found, `null` where there are none.
    steps: Option<Vec<StepForm>>,
    /// Whether the last of the steps is invertible, `null` without steps.
    invertible: Option<bool>,
}

/// What an undo reopened.
#[derive(Serialize)]
struct Reopened {
    /// The goal the undo reopened, `null` when no step was left.
    reopened: Option<GoalId>,
}

/// What a fill closed.
#[derive(Serialize)]
struct Filled {
    /// The goal the source's proof closed.
    filled: GoalId,
}

/// What closing one of the goals did, or why it failed.
#[derive(Serialize)]
struct Each {
    /// The goal.
    goal: GoalId,
    /// The search's outcome.
    #[serde(skip_serializing_if = "Option::is_none")]
    outcome: Option<Outcome>,
    /// The graft's refusal.
    #[serde(skip_serializing_if = "Option::is_none")]
    refused: Option<serde_json::Value>,
    /// The error of a goal whose search failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<serde_json::Value>,
    /// The work its search did (`statistics.work`), which the budget
    /// counts.
    work: u64,
}

/// What closing every goal did.
#[derive(Serialize)]
struct All {
    /// Each goal open before the call, in order.
    results: Vec<Each>,
}

/// Returns whether a refutation passes its own check within `limits`,
/// `None` for another outcome and where a bound ended the check.
fn refutation_checked(
    outcome: &Outcome,
    limits: &Limits,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Option<bool> {
    let Verdict::Unprovable(disproof) = outcome.verdict() else {
        return None;
    };
    checked(disproof, limits, stop)
}

/// Returns whether a refutation passes its check, `None` where a bound
/// ended it.
fn checked(
    disproof: &Disproof,
    limits: &Limits,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Option<bool> {
    match disproof.check_within(limits, stop) {
        Ok(()) => Some(true),
        Err(Error::Refused(_)) => None,
        Err(_) => Some(false),
    }
}

/// Reads a session document.
fn session_of(input: &str, settings: &Settings) -> Result<Interactive, SessionError> {
    Ok(wire::read(input, &settings.limits)?)
}

/// Returns whether a text is a JSON document rather than a typed sequent.
fn is_json(input: &str) -> bool {
    input.trim_start().starts_with('{')
}

impl LinearSession {
    /// Reads the sequent a session in `mode` starts from: typed, or as
    /// JSON. In the modes `intuitionistic` and `intuitionistic-affine` it
    /// is read as [`intuitionistic`](Self::intuitionistic) reads it.
    ///
    /// # Errors
    ///
    /// The reader's error, and the refusals of the settings' bounds.
    pub fn sequent(&self, input: &str, mode: Mode, settings: &Settings) -> Result<Sequent, Error> {
        if mode.is_intuitionistic() && !mode.is_ordered() {
            return self
                .intuitionistic(input, settings)
                .map(IllSequent::into_sequent);
        }
        if is_json(input) {
            wire::read(input, &settings.limits)
        } else {
            Sequent::parse_within(input, &settings.limits)
        }
    }

    /// Reads an intuitionistic sequent: typed, in the syntax the settings'
    /// `linear.input.intuitionistic` names; as JSON, an intuitionistic sequent's
    /// document (told by its `hypotheses`) or a one-sided sequent read as
    /// intuitionistic.
    ///
    /// # Errors
    ///
    /// The reader's error, a sequent without an intuitionistic reading,
    /// and the refusals of the settings' bounds.
    pub fn intuitionistic(&self, input: &str, settings: &Settings) -> Result<IllSequent, Error> {
        let limits = &settings.limits;
        if is_json(input) {
            if Document::form_of(input)? == DocumentForm::IllSequent {
                return wire::read(input, limits);
            }
            // Any other document is read as a one-sided sequent, whose
            // reader says what it lacks.
            return IllSequent::read_one_sided(wire::read(input, limits)?, limits);
        }
        match settings.linear.input.intuitionistic {
            IllSyntax::OneSided => {
                IllSequent::read_one_sided(Sequent::parse_within(input, limits)?, limits)
            }
            // A syntax a later version adds reads as the strict one here.
            _ => IllSequent::parse_within(input, limits),
        }
    }

    /// Reads a step's JSON (`{"position", "rule", "left", "witness"}`) on
    /// a session, its witness in the session.
    ///
    /// # Errors
    ///
    /// A step that is no such JSON, an unknown rule, and a witness that
    /// does not read.
    pub fn step(&self, step: &str, state: &Interactive) -> Result<Step, SessionError> {
        form::<StepForm>(step, "step")?.step(state)
    }

    /// Cuts an open goal on a formula typed in the mode's syntax and
    /// answers the session with `opened`, the cut's two goals, and
    /// `inverted`, as [`apply`](Session::apply) does ([`Interactive::cut`]).
    /// The first goal proves the formula from the goal's formulas at the
    /// positions `left`, a JSON array; the second takes it as a hypothesis
    /// with the goal's other formulas.
    ///
    /// # Errors
    ///
    /// A formula that does not read, the cut's refusal, and the session's
    /// reader's.
    pub fn cut(
        &self,
        session: &str,
        goal: GoalId,
        formula: &str,
        left: &str,
        settings: &Settings,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<String, SessionError> {
        let mut state = session_of(session, settings)?;
        let left: Vec<usize> = form(left, "positions")?;
        let formula = CutFormula::parse_within(
            formula,
            state.mode(),
            &settings.linear.input,
            &settings.limits,
        )?;
        let opened = state
            .cut(goal, &formula, &left, &settings.limits)
            .map_err(|e| SessionError::described(e, &state))?
            .to_vec();
        let (opened, automatic) = inverted_after(&mut state, opened, settings, stop)?;
        changed(&state, Opened { opened, automatic })
    }

    /// Applies every invertible rule to every open goal, whatever the
    /// settings say, and answers the session with `inverted`.
    ///
    /// # Errors
    ///
    /// As the session's reader.
    pub fn invert_all(
        &self,
        session: &str,
        settings: &Settings,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<String, SessionError> {
        let mut state = session_of(session, settings)?;
        let mut automatic = Automatic::default();
        automatic.add(state.invert_all_within(&inverting(&settings.limits), stop));
        changed(&state, automatic)
    }

    /// Closes an open goal with the proof of another finished session
    /// whose sequent is the goal's up to the order of its formulas
    /// ([`Interactive::fill`]), and answers the session with `filled`.
    ///
    /// # Errors
    ///
    /// A goal that is not open, a source not finished (`open_goals`), of
    /// another sequent (`sequent_mismatch`) or whose proof this session's
    /// mode refuses (`invalid_proof`); the session is unchanged.
    pub fn fill(
        &self,
        session: &str,
        goal: GoalId,
        source: &str,
        settings: &Settings,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<String, SessionError> {
        let mut state = session_of(session, settings)?;
        let from = session_of(source, settings)?;
        let proof = from
            .finished(&settings.limits, &mut *stop)
            .map_err(|e| SessionError::described(e, &from))?;
        state
            .fill(goal, &proof, &settings.view, &settings.limits, stop)
            .map_err(|e| SessionError::described(e, &state))?;
        changed(&state, Filled { filled: goal })
    }

    /// Runs the search on every open goal in turn, takes every proof it
    /// finds, and answers the session with `results`, one per goal open
    /// before the call: `{"goal", "outcome", "refused", "error", "work"}`.
    /// The searches share one work budget, `limits.work`: each gets what
    /// the searches before it left of it.
    ///
    /// # Errors
    ///
    /// As the session's reader.
    pub fn close_all(
        &self,
        session: &str,
        settings: &Settings,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<String, SessionError> {
        let mut state = session_of(session, settings)?;
        let goals: Vec<GoalId> = state.goals().collect();
        let mut left = settings.limits.work;
        let mut results = Vec::with_capacity(goals.len());
        for goal in goals {
            let limits = settings.limits.with_work(left);
            let closed = state.close(
                goal,
                &settings.linear.search,
                &settings.view,
                &limits,
                &mut *stop,
            );
            let work = closed
                .as_ref()
                .map_or(0, |closed| closed.outcome.statistics().work);
            left = left.map(|left| left.saturating_sub(work));
            results.push(match closed {
                Ok(closed) => Each {
                    goal,
                    refused: closed.grafted.err().map(refusal),
                    outcome: Some(closed.outcome),
                    error: None,
                    work,
                },
                Err(error) => Each {
                    goal,
                    outcome: None,
                    refused: None,
                    error: serde_json::to_value(error.describe(&state)).ok(),
                    work,
                },
            });
        }
        changed(&state, All { results })
    }
}

/// Applies the invertible rules to the goals a step opened where the
/// settings' `session.invertible` asks it, and returns the goals left
/// open with what they did.
fn inverted_after(
    state: &mut Interactive,
    mut opened: Vec<GoalId>,
    settings: &Settings,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<(Vec<GoalId>, Automatic), SessionError> {
    let mut automatic = Automatic::default();
    if settings.session.invertible {
        let limits = inverting(&settings.limits);
        for goal in std::mem::take(&mut opened) {
            let inverted = state
                .invert_within(goal, &limits, &mut *stop)
                .map_err(|e| SessionError::described(e.into(), state))?;
            opened.extend(automatic.add(inverted));
        }
    }
    Ok((opened, automatic))
}

impl Session for LinearSession {
    fn suite(&self) -> &'static str {
        "linear"
    }

    fn start(
        &self,
        statement: &str,
        parameter: &str,
        settings: &Settings,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<String, SessionError> {
        let mode: Mode = parameter.parse()?;
        // A typed classical sequent keeps how it was written, so that the
        // proof can be drawn two-sided at any point.
        let mut state = if !mode.is_intuitionistic() && !mode.is_ordered() && !is_json(statement) {
            let written = ClassicalSequent::parse_within(statement, &settings.limits)?;
            Interactive::of_classical(&written, mode, &settings.limits)
        } else {
            Interactive::within(
                &self.sequent(statement, mode, settings)?,
                mode,
                &settings.limits,
            )
        }?;
        let mut automatic = Automatic::default();
        if settings.session.invertible {
            automatic.add(state.invert_all_within(&inverting(&settings.limits), stop));
        }
        changed(&state, automatic)
    }

    fn view(&self, session: &str, settings: &Settings) -> Result<String, SessionError> {
        written(&View::of(&session_of(session, settings)?))
    }

    fn candidates(
        &self,
        session: &str,
        goal: GoalId,
        place: &str,
        settings: &Settings,
    ) -> Result<String, SessionError> {
        let state = session_of(session, settings)?;
        let place: Place = form(place, "place")?;
        let candidates = state
            .candidates(goal, place.position)
            .map_err(|e| SessionError::described(e.into(), &state))?;
        let judged: Vec<Judged<Named, &str>> = candidates
            .into_iter()
            .map(|Candidate { rule, status, .. }| match status {
                Status::NeedsInput { needs, .. } => Judged::needs(
                    rule,
                    match needs {
                        Needs::Split => "split",
                        Needs::Witness => "witness",
                        _ => "input",
                    },
                ),
                Status::Refused(error) => {
                    Judged::refused(rule, &Error::from(error).describe(&state))
                }
                _ => Judged::applies(rule),
            })
            .collect();
        written(&judged)
    }

    fn apply(
        &self,
        session: &str,
        goal: GoalId,
        step: &str,
        settings: &Settings,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<String, SessionError> {
        let mut state = session_of(session, settings)?;
        let step = self.step(step, &state)?;
        let opened = state
            .apply(goal, &step)
            .map_err(|e| SessionError::described(e.into(), &state))?;
        let (opened, automatic) = inverted_after(&mut state, opened, settings, stop)?;
        changed(&state, Opened { opened, automatic })
    }

    fn undo(&self, session: &str, settings: &Settings) -> Result<String, SessionError> {
        let mut state = session_of(session, settings)?;
        let reopened = state.undo();
        changed(&state, Reopened { reopened })
    }

    fn close(
        &self,
        session: &str,
        goal: GoalId,
        settings: &Settings,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<String, SessionError> {
        let mut state = session_of(session, settings)?;
        let closed = state
            .close(
                goal,
                &settings.linear.search,
                &settings.view,
                &settings.limits,
                &mut *stop,
            )
            .map_err(|e| SessionError::described(e, &state))?;
        let refused = closed.grafted.err().map(refusal);
        changed(
            &state,
            Closing {
                refutation_checked: refutation_checked(&closed.outcome, &settings.limits, stop),
                outcome: closed.outcome,
                refused,
            },
        )
    }

    fn hint(
        &self,
        session: &str,
        goal: GoalId,
        settings: &Settings,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<String, SessionError> {
        let state = session_of(session, settings)?;
        let hint = state
            .hint(
                goal,
                &settings.linear.search,
                &settings.view,
                &settings.limits,
                stop,
            )
            .map_err(|e| SessionError::described(e, &state))?;
        let steps: Vec<StepForm> = (hint.steps.iter())
            .map(|hinted| StepForm {
                witness: hinted.witness.clone(),
                ..StepForm::of(&hinted.step)
            })
            .collect();
        let some = !steps.is_empty();
        written(&Hint {
            outcome: hint.outcome,
            steps: some.then_some(steps),
            invertible: some.then_some(hint.invertible),
        })
    }
}
