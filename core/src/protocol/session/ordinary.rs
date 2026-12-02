// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Ordinary logic's session over JSON.

use super::{Automatic, Changed, Judged, Session, SessionError, form, inverting, written};
use crate::ordinary::{
    self, Candidate, Context, Interactive, Logic, Needs, NodeId, Rule, Sequent, Side, Status, Step,
};
use crate::session::GoalId;
use crate::{Error, Progress, Settings, wire};
use serde::{Deserialize, Serialize};

/// Ordinary logic's session: a proof of a sequent of classical,
/// intuitionistic or minimal logic in LK or LJ, built step by step.
///
/// - [`start`](Session::start) takes the sequent, typed or as JSON, and the
///   logic's name; an intuitionistic or minimal sequent with nothing right
///   of `⊢` is read as `Γ ⊢ ⊥`.
/// - The session is [`Interactive`]'s document.
/// - The view is `{"layout", "logic", "calculus", "finished", "steps",
///   "goals", "inferences", "invertible", "opened"}`: each goal `{"goal",
///   "left", "right"}`, its formulas as text; `inferences` under the
///   settings' `view.structural`; `invertible` the goals closed by an
///   invertible rule ([`Interactive::invertible_steps`]); `opened` each
///   quantifier step's `inference` and `term` (left out without one).
/// - A place of [`candidates`](Session::candidates) is `{"side",
///   "position"}`, `side` `left` or `right`.
/// - A step is `{"side", "position", "rule", "split", "witness"}`: `rule`
///   by its name (`→L`), `split` the positions on each side going to the
///   first of two premises, `{"left", "right"}` (left out where they share
///   the context), `witness` an `∀L`'s or `∃R`'s term as text.
/// - [`close`](Session::close) and [`hint`](Session::hint) decide the goal
///   with the settings' ordinary options and answer ordinary logic's
///   outcome; a "not valid" outcome without a countermodel gets the SAT
///   solver's model of a propositional goal (feature `sat`).
///
/// Needs the cargo feature `protocol` (on by default).
#[derive(Clone, Copy, Debug, Default)]
pub struct OrdinarySession;

/// An open goal as a front end shows it.
#[derive(Serialize)]
struct OpenGoal {
    /// The goal's number, which every call on it takes.
    goal: GoalId,
    /// The formulas left of `⊢`, in the order of their positions.
    left: Vec<String>,
    /// The formulas right of `⊢`, likewise.
    right: Vec<String>,
}

/// What a front end shows of a session.
#[derive(Serialize)]
struct View {
    /// `tree`: a derivation.
    layout: &'static str,
    /// The session's logic.
    logic: Logic,
    /// Its calculus, `LK` or `LJ`.
    calculus: &'static str,
    /// Whether no goal is open.
    finished: bool,
    /// The steps taken.
    steps: usize,
    /// The open goals.
    goals: Vec<OpenGoal>,
    /// For each inference `i<n>` of the drawing, its goal, the structural
    /// rules shown as the settings' `view.structural` says.
    inferences: Vec<GoalId>,
    /// The goals closed by an invertible rule, in order.
    invertible: Vec<GoalId>,
    /// Every closed quantifier step with the term it took.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    opened: Vec<OpenedWith>,
}

/// A quantifier step and the term it took.
#[derive(Serialize)]
struct OpenedWith {
    /// The step's inference.
    inference: GoalId,
    /// The term as text, which the session's `witness` reads; `null` for a
    /// witness left open.
    term: Option<String>,
}

/// Returns a session's closed quantifier steps with their terms, in the
/// order of their inferences.
fn opened_with(state: &Interactive) -> Vec<OpenedWith> {
    // The explicit drawing shows every inference of the session.
    let mut goals = state.derivation_ids(crate::view::Structural::Explicit);
    goals.sort_unstable();
    goals
        .into_iter()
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

impl View {
    /// Returns the view of a session under the settings' view.
    fn of(state: &Interactive, settings: &Settings) -> Self {
        let formulas = state.formulas();
        let texts = |ids: &[NodeId]| -> Vec<String> {
            ids.iter()
                .map(|&id| formulas.formula(id).to_string())
                .collect()
        };
        let goals = state
            .goals()
            .filter_map(|goal| {
                let (left, right) = state.goal(goal).ok()?;
                Some(OpenGoal {
                    goal,
                    left: texts(left),
                    right: texts(right),
                })
            })
            .collect();
        Self {
            layout: "tree",
            logic: state.logic(),
            calculus: state.logic().calculus(),
            finished: state.is_finished(),
            steps: state.steps(),
            goals,
            inferences: state.derivation_ids(settings.view.structural),
            invertible: state.invertible_steps(),
            opened: opened_with(state),
        }
    }
}

/// Returns a session's document with its view and what a call said.
fn changed(
    state: &Interactive,
    settings: &Settings,
    said: impl Serialize,
) -> Result<String, SessionError> {
    written(&Changed {
        session: state,
        view: View::of(state, settings),
        said,
    })
}

/// A step as JSON.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StepForm {
    /// The side of the formula the rule acts on.
    side: Side,
    /// Its position on that side.
    position: usize,
    /// The rule.
    rule: Rule,
    /// The positions going to the first premise, or none for premises that
    /// share the goal's other formulas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    split: Option<SplitForm>,
    /// The witness's text, for `∀L` and `∃R`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    witness: Option<String>,
}

/// The formulas a split sends to the first premise of a rule with two,
/// by their positions on each side; the others go to the second.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SplitForm {
    /// The positions left of `⊢`.
    #[serde(default)]
    left: Vec<usize>,
    /// The positions right of `⊢`.
    #[serde(default)]
    right: Vec<usize>,
}

impl StepForm {
    /// Returns the library's step.
    fn step(&self) -> Step {
        let step = Step::new(self.side, self.position, self.rule);
        match &self.split {
            Some(split) => step.split(&split.left, &split.right),
            None => step,
        }
    }

    /// Returns the form of a step on `state`, its witness as text the
    /// session reads.
    fn of(step: &Step, state: &Interactive) -> Self {
        let split = match &step.context {
            Context::Split { left, right, .. } => Some(SplitForm {
                left: left.clone(),
                right: right.clone(),
            }),
            _ => None,
        };
        Self {
            side: step.side,
            position: step.position,
            rule: step.rule,
            split,
            witness: step.witness.and_then(|t| state.term_text(t)),
        }
    }
}

/// A place of a goal: a side and a position on it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Place {
    /// The side.
    side: Side,
    /// The formula's position on that side.
    position: usize,
}

/// What a step opened.
#[derive(Serialize)]
struct Opened {
    /// The goals the step opened; with `interactive.invertible` on, the
    /// goals the invertible steps after it left open, from left to right.
    opened: Vec<GoalId>,
    /// The invertible steps taken after it.
    #[serde(flatten)]
    automatic: Automatic,
}

/// What an undo reopened.
#[derive(Serialize)]
struct Reopened {
    /// The goal the undo reopened, `null` when no step was left.
    reopened: Option<GoalId>,
}

/// What closing a goal did.
#[derive(Serialize)]
struct Closing {
    /// The outcome of deciding the goal as a sequent of its own.
    outcome: ordinary::Outcome,
    /// `null` when the derivation was grafted or there was none, else the
    /// refusal of the graft by its size.
    refused: Option<serde_json::Value>,
}

/// What a hint found.
#[derive(Serialize)]
struct Hint {
    /// The outcome of deciding the goal.
    outcome: ordinary::Outcome,
    /// The first steps of the derivation found; empty unless the goal is
    /// valid.
    steps: Vec<StepForm>,
}

/// Reads a session document of LK or LJ.
fn session_of(input: &str, settings: &Settings) -> Result<Interactive, SessionError> {
    Ok(wire::read(input, &settings.limits)?)
}

/// Gives a "not valid" outcome without a countermodel the SAT solver's
/// model of a propositional goal: the session decides such a goal through
/// the embedding, which has no Kripke model in intuitionistic and minimal
/// logic. Where the solver gives none within the settings' limits, the
/// outcome stays as it is.
#[cfg(feature = "sat")]
fn with_countermodel(
    outcome: &mut ordinary::Outcome,
    state: &Interactive,
    goal: GoalId,
    settings: &Settings,
    stop: &mut dyn FnMut(Progress) -> bool,
) {
    if !matches!(outcome.verdict, ordinary::Verdict::NotValid(None))
        || state.formulas().is_first_order()
    {
        return;
    }
    let Ok((left, right)) = state.goal(goal) else {
        return;
    };
    let Ok(sequent) = Sequent::new(state.formulas().clone(), left.to_vec(), right.to_vec()) else {
        return;
    };
    if let Ok(found) = ordinary::sat::decide(&sequent, state.logic(), &settings.limits, stop)
        && let ordinary::Verdict::NotValid(Some(countermodel)) = found.verdict
    {
        outcome.verdict = ordinary::Verdict::NotValid(Some(countermodel));
    }
}

/// Leaves the outcome as it is: without the feature `sat` there is no
/// solver to find a model.
#[cfg(not(feature = "sat"))]
fn with_countermodel(
    _: &mut ordinary::Outcome,
    _: &Interactive,
    _: GoalId,
    _: &Settings,
    _: &mut dyn FnMut(Progress) -> bool,
) {
}

impl OrdinarySession {
    /// Applies every invertible rule to every open goal, whatever the
    /// settings say, and answers the session with `inverted`, how many
    /// steps that took.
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
        changed(&state, settings, automatic)
    }
}

impl Session for OrdinarySession {
    fn suite(&self) -> &'static str {
        "ordinary"
    }

    fn start(
        &self,
        statement: &str,
        parameter: &str,
        settings: &Settings,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<String, SessionError> {
        let logic: Logic = parameter.parse()?;
        let sequent: Sequent = if statement.trim_start().starts_with('{') {
            wire::read(statement, &settings.limits)?
        } else {
            Sequent::parse_within(statement, &settings.limits)?
        };
        let mut state = Interactive::within(&sequent, logic, &settings.limits)?;
        let mut automatic = Automatic::default();
        if settings.interactive.invertible {
            automatic.add(state.invert_all_within(&inverting(&settings.limits), stop));
        }
        changed(&state, settings, automatic)
    }

    fn view(&self, session: &str, settings: &Settings) -> Result<String, SessionError> {
        written(&View::of(&session_of(session, settings)?, settings))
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
            .candidates(goal, place.side, place.position)
            .map_err(Error::from)?;
        let judged: Vec<Judged<Rule, &str>> = candidates
            .into_iter()
            .map(|Candidate { rule, status, .. }| match status {
                Status::NeedsInput { needs, .. } => Judged::needs(
                    rule,
                    match needs {
                        Needs::Context => "context",
                        Needs::Witness => "witness",
                        _ => "input",
                    },
                ),
                Status::Refused(error) => Judged::refused(rule, &Error::from(error)),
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
        let step: StepForm = form(step, "step")?;
        let mut library = step.step();
        if let Some(text) = &step.witness {
            library = library.with_witness(state.witness(goal, text).map_err(Error::from)?);
        }
        let mut opened = state.apply(goal, &library).map_err(Error::from)?;
        let mut automatic = Automatic::default();
        if settings.interactive.invertible {
            let limits = inverting(&settings.limits);
            for goal in std::mem::take(&mut opened) {
                let inverted = state
                    .invert_within(goal, &limits, &mut *stop)
                    .map_err(Error::from)?;
                opened.extend(automatic.add(inverted));
            }
        }
        changed(&state, settings, Opened { opened, automatic })
    }

    fn undo(&self, session: &str, settings: &Settings) -> Result<String, SessionError> {
        let mut state = session_of(session, settings)?;
        let reopened = state.undo();
        changed(&state, settings, Reopened { reopened })
    }

    fn close(
        &self,
        session: &str,
        goal: GoalId,
        settings: &Settings,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<String, SessionError> {
        let mut state = session_of(session, settings)?;
        let closed = state.close(
            goal,
            &settings.ordinary_options(state.logic()),
            &settings.limits,
            &mut *stop,
        )?;
        let refused = closed
            .grafted
            .err()
            .and_then(|refusal| serde_json::to_value(Error::Refused(refusal)).ok());
        let mut outcome = closed.outcome;
        with_countermodel(&mut outcome, &state, goal, settings, stop);
        changed(&state, settings, Closing { outcome, refused })
    }

    fn hint(
        &self,
        session: &str,
        goal: GoalId,
        settings: &Settings,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<String, SessionError> {
        let state = session_of(session, settings)?;
        let hint = state.hint(
            goal,
            &settings.ordinary_options(state.logic()),
            &settings.limits,
            &mut *stop,
        )?;
        let mut outcome = hint.outcome;
        with_countermodel(&mut outcome, &state, goal, settings, stop);
        written(&Hint {
            steps: hint
                .steps
                .iter()
                .map(|step| StepForm::of(step, &state))
                .collect(),
            outcome,
        })
    }
}
