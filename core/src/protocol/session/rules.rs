// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The session of a calculus given as a rule file, over JSON.

use super::{Changed, Judged, Session, SessionError, form, written};
use crate::rules::{
    self, Apply, Calculus, Candidate, Derive, Drawing, Fitch, GoalId as NodeGoal, Interactive,
    LineId, Status, Undone,
};
use crate::session::GoalId;
use crate::view::Layout;
use crate::{Error, Limits, Progress, Settings, wire};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The session of a calculus given as a rule file: a derivation built
/// step by step, backwards and forwards, every step checked by the
/// calculus's checker. Every verdict is "valid in the calculus given".
///
/// - [`start`](Session::start) takes the goal, a sequent in the
///   calculus's own syntax, or `{"goal", "assumptions"}` with the
///   hypotheses as such sequents; the parameter is the calculus, a rule
///   file's JSON or a built-in calculus's name ([`rules::NAMES`]).
/// - The session is [`Interactive`]'s document, which holds the rule
///   file; reading it checks every step again.
/// - The view is `{"layout", "calculus", "sequent", "assumptions",
///   "finished", "steps", "goals", "inferences"}`: `layout` `list` under
///   the settings' `view.layout` `fitch`, else `tree`; `calculus` its
///   `name`, `description`, `zones` (each `name` and `mark`) and `rules`;
///   each goal `{"goal", "sequent", "zones", "hypotheses", "lines"}`, a line
///   `{"line", "fitch", "sequent"}`, `line` its number from 1, which the
///   calls take, and `fitch` its number in the session's Fitch proof;
///   `inferences` empty where the settings' bounds refuse the drawing.
/// - A goal's members are numbered across its zones, the first zone's
///   first. A place of [`candidates`](Session::candidates) is empty
///   (`""` or `{}`): every rule is judged, once per choice of members
///   where it is legal, each with `at`, the members it acts on.
/// - A step is `{"rule", "at", "given"}`: `at` the members the rule acts
///   on, `given` what the goal leaves open, a variable or a context of the
///   rule by name, mapped to its text.
/// - [`undo`](Session::undo) answers `removed` too, the number of the line
///   a forward step taken back had derived, `reopened` then `null`.
/// - [`close`](Session::close) and [`hint`](Session::hint) run in the
///   natural deduction files deduxit ships alone (`not_applicable`
///   otherwise), answering ordinary logic's outcome; a hint's steps are
///   `{"rule", "given"}`, `rule` `null` where the goal is a line in force,
///   which [`assume`](Self::assume) closes.
///
/// Needs the cargo feature `protocol` (on by default).
#[derive(Clone, Copy, Debug, Default)]
pub struct RulesSession;

/// What a front end shows of a rule file.
#[derive(Serialize)]
struct Described<'a> {
    /// The calculus's name.
    name: &'a str,
    /// Its description.
    description: &'a str,
    /// Its zones in order.
    zones: Vec<Zone<'a>>,
    /// Its rules' names, in the file's order.
    rules: Vec<&'a str>,
}

/// A zone of a calculus's sequents.
#[derive(Serialize)]
struct Zone<'a> {
    /// Its name.
    name: &'a str,
    /// The mark written before it, such as `⊢`, if any.
    mark: Option<&'a str>,
}

impl<'a> Described<'a> {
    /// Returns what a front end shows of `calculus`.
    fn of(calculus: &'a Calculus) -> Self {
        Self {
            name: calculus.name(),
            description: calculus.description(),
            zones: calculus
                .zones()
                .zip(calculus.marks())
                .map(|(name, mark)| Zone { name, mark })
                .collect(),
            rules: calculus.rules().collect(),
        }
    }
}

/// An open goal as a front end shows it.
#[derive(Serialize)]
struct OpenGoal {
    /// The goal's number, which every call on it takes.
    goal: NodeGoal,
    /// The goal as text, in the calculus's own syntax.
    sequent: String,
    /// The members of each zone as text, in the order of their numbers.
    zones: Vec<Vec<String>>,
    /// The hypotheses in force at the goal, the innermost first, the
    /// session's assumptions last.
    hypotheses: Vec<String>,
    /// The lines in force at the goal, in the order of their numbers.
    lines: Vec<LineView>,
}

/// A line in force at a goal.
#[derive(Serialize)]
struct LineView {
    /// Its number, from 1, which never changes while the line stands.
    line: u32,
    /// Its number in the session's Fitch proof, from 1; `null` where no
    /// Fitch proof writes the session or the bounds refuse it.
    fitch: Option<u32>,
    /// The line as text.
    sequent: String,
}

/// What a front end shows of a session.
#[derive(Serialize)]
struct View<'a> {
    /// `tree` for a derivation, `list` for a Fitch proof.
    layout: &'static str,
    /// The calculus.
    calculus: Described<'a>,
    /// The sequent derived, the session's first goal, as text.
    sequent: String,
    /// The session's assumptions as text, in order.
    assumptions: Vec<String>,
    /// Whether no goal is open.
    finished: bool,
    /// The steps taken.
    steps: usize,
    /// The open goals.
    goals: Vec<OpenGoal>,
    /// For each inference `i<n>` of the tree's drawing, its node: an open
    /// goal's number where the inference is one.
    inferences: Vec<NodeGoal>,
}

impl<'a> View<'a> {
    /// Returns the view of a session, its drawing's inferences within the
    /// settings' limits.
    fn of(state: &'a Interactive, settings: &Settings) -> Result<Self, Error> {
        let limits = &settings.limits;
        let (calculus, terms) = (state.calculus(), state.terms());
        let fitch = fitch_numbers(state, limits);
        let goals = state
            .goals()
            .map(|goal| -> Result<OpenGoal, Error> {
                let zones = state.goal(goal)?;
                Ok(OpenGoal {
                    goal,
                    sequent: calculus.show_zones(terms, zones).to_string(),
                    zones: zones
                        .iter()
                        .map(|zone| {
                            zone.iter()
                                .map(|&m| calculus.show(terms, m).to_string())
                                .collect()
                        })
                        .collect(),
                    hypotheses: state
                        .hypotheses(goal)
                        .into_iter()
                        .map(|h| calculus.show_zones(terms, h).to_string())
                        .collect(),
                    lines: state
                        .lines(goal)
                        .into_iter()
                        .map(|(line, sequent)| LineView {
                            line: line.number(),
                            fitch: fitch.as_ref().and_then(|numbers| {
                                numbers.get(line.number() as usize - 1).copied()
                            }),
                            sequent: calculus.show_zones(terms, sequent).to_string(),
                        })
                        .collect(),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let derivation = state.derivation()?;
        let nodes = state.derivation_ids()?;
        let inferences = Drawing::new(calculus, &derivation, limits).map_or_else(
            |_| Vec::new(),
            |drawing| drawing.nodes().map(|node| nodes[node.index()]).collect(),
        );
        Ok(Self {
            layout: if settings.view.layout == Layout::Fitch {
                "list"
            } else {
                "tree"
            },
            calculus: Described::of(calculus),
            sequent: calculus
                .show_zones(terms, state.goal(NodeGoal::new(0))?)
                .to_string(),
            assumptions: state
                .assumptions()
                .iter()
                .map(|a| calculus.show_zones(terms, a).to_string())
                .collect(),
            finished: state.is_finished(),
            steps: state.steps(),
            goals,
            inferences,
        })
    }
}

/// Returns, at index `n - 1`, the number of the session's line `n` in its
/// Fitch proof, or `None` where no Fitch proof writes the session within
/// `limits`.
fn fitch_numbers(state: &Interactive, limits: &Limits) -> Option<Vec<u32>> {
    let (derivation, lines) = state.fitch_derivation().ok()?;
    let fitch = Fitch::new(
        state.calculus(),
        &derivation,
        &rules::FitchOptions::default(),
        limits,
    )
    .ok()?;
    let mut numbers = vec![0; derivation.len()];
    for (number, node) in (1..).zip(fitch.nodes()) {
        numbers[node.index()] = number;
    }
    // Every line is drawn, an equal hypothesis as the first of its scope.
    lines
        .iter()
        .map(|node| Some(numbers[node.index()]).filter(|&number| number > 0))
        .collect()
}

/// Returns a session's document with its view and what a call said.
fn changed(
    state: &Interactive,
    settings: &Settings,
    said: impl Serialize,
) -> Result<String, SessionError> {
    written(&Changed {
        session: state,
        view: View::of(state, settings)?,
        said,
    })
}

/// Reads a rule file, its JSON or a built-in calculus's name.
fn calculus_of(input: &str, limits: &Limits) -> Result<Calculus, Error> {
    let text = rules::BUILT_IN
        .iter()
        .find(|(name, _)| *name == input)
        .map_or(input, |&(_, text)| text);
    wire::read(text, limits)
}

/// Reads a session document in a calculus given as data.
fn session_of(input: &str, settings: &Settings) -> Result<Interactive, SessionError> {
    Ok(wire::read(input, &settings.limits)?)
}

/// Returns the rule file's goal of a session's number.
const fn node(goal: GoalId) -> NodeGoal {
    NodeGoal::new(goal.get())
}

/// A statement as JSON: the goal and its hypotheses.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Statement {
    /// The goal, a sequent of the calculus.
    goal: String,
    /// The hypotheses, sequents of the calculus.
    #[serde(default)]
    assumptions: Vec<String>,
}

/// A step as JSON: `{"rule", "at", "given"}`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StepForm {
    /// The rule.
    rule: String,
    /// The members it acts on.
    #[serde(default)]
    at: Vec<u32>,
    /// The values given, by name.
    #[serde(default)]
    given: BTreeMap<String, String>,
}

/// A forward step as JSON: `{"rule", "lines", "given"}`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeriveForm {
    /// The rule.
    rule: String,
    /// The lines cited, by their numbers.
    #[serde(default)]
    lines: Vec<u32>,
    /// The values given, by name.
    #[serde(default)]
    given: BTreeMap<String, String>,
}

/// Returns the values given by name, as the library takes them.
fn pairs(given: &BTreeMap<String, String>) -> Vec<(&str, &str)> {
    given
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_str()))
        .collect()
}

/// What a step opened.
#[derive(Serialize)]
struct Opened {
    /// The goals the step opened, none when it closed its goal.
    opened: Vec<NodeGoal>,
}

/// What a forward step derived.
#[derive(Serialize)]
struct Derived {
    /// The number of the line the step derived.
    line: u32,
}

/// What a search on a goal found, beside the session.
#[derive(Serialize)]
struct Closing {
    /// The outcome of deciding the goal as a sequent of ordinary logic.
    outcome: crate::ordinary::Outcome,
    /// `null` when the proof was taken or there was none, else the refusal
    /// of a bound.
    refused: Option<serde_json::Value>,
}

/// What a hint found.
#[derive(Serialize)]
struct Hint {
    /// The outcome, as `close` answers it.
    outcome: crate::ordinary::Outcome,
    /// The proof's first step on the goal; empty unless the goal is valid.
    steps: Vec<Hinted>,
}

/// A hinted step.
#[derive(Serialize)]
struct Hinted {
    /// The rule, or `null` to close the goal by a line in force.
    rule: Option<String>,
    /// What the rule needs given, by name.
    given: BTreeMap<String, String>,
}

/// What an undo took back.
#[derive(Serialize)]
struct Reopened {
    /// The goal the undo reopened, `null` when no step was left or the step
    /// taken back was a forward one.
    reopened: Option<NodeGoal>,
    /// The number of the line a forward step taken back had derived.
    removed: Option<u32>,
}

impl RulesSession {
    /// Applies a rule forwards at an open goal, from lines in force there
    /// (`{"rule", "lines", "given"}`, the lines by their numbers) to a new
    /// line in the goal's subproof, and answers the session with `line`,
    /// the new line's number. A rule that discharges hypotheses is refused:
    /// it applies backwards.
    ///
    /// # Errors
    ///
    /// A step that is no such JSON; `step` for a line not in force, a rule
    /// the lines do not match or one that discharges; `step_needs` with the
    /// names of what the step needs given; `parse` for a given text.
    pub fn derive(
        &self,
        session: &str,
        goal: GoalId,
        step: &str,
        settings: &Settings,
    ) -> Result<String, SessionError> {
        let mut state = session_of(session, settings)?;
        let step: DeriveForm = form(step, "step")?;
        let lines: Vec<LineId> = step.lines.iter().copied().map(LineId::new).collect();
        let given = pairs(&step.given);
        let line = state.derive(
            node(goal),
            &Derive::new(&step.rule).lines(&lines).given(&given),
        )?;
        changed(
            &state,
            settings,
            Derived {
                line: line.number(),
            },
        )
    }

    /// Closes an open goal by a line in force at it, by the line's number
    /// from 1, and answers the session.
    ///
    /// # Errors
    ///
    /// `step` for a goal that is not open, a line not in force at it, and
    /// a line that is not the goal.
    pub fn cite(
        &self,
        session: &str,
        goal: GoalId,
        line: u32,
        settings: &Settings,
    ) -> Result<String, SessionError> {
        let mut state = session_of(session, settings)?;
        state.cite(node(goal), LineId::new(line))?;
        changed(&state, settings, serde_json::Map::new())
    }

    /// Closes an open goal by a hypothesis in force, and answers the
    /// session.
    ///
    /// # Errors
    ///
    /// `step` for a goal that no hypothesis in force is, or whose closing
    /// the rule that discharges the hypothesis refuses.
    pub fn assume(
        &self,
        session: &str,
        goal: GoalId,
        settings: &Settings,
    ) -> Result<String, SessionError> {
        let mut state = session_of(session, settings)?;
        state.assume(node(goal))?;
        changed(&state, settings, serde_json::Map::new())
    }
}

impl Session for RulesSession {
    fn suite(&self) -> &'static str {
        "rules"
    }

    fn start(
        &self,
        statement: &str,
        parameter: &str,
        settings: &Settings,
        _: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<String, SessionError> {
        let calculus = calculus_of(parameter, &settings.limits)?;
        let statement = if statement.trim_start().starts_with('{') {
            form(statement, "statement")?
        } else {
            Statement {
                goal: statement.to_owned(),
                assumptions: Vec::new(),
            }
        };
        let assumptions: Vec<&str> = statement.assumptions.iter().map(String::as_str).collect();
        let state = Interactive::within(calculus, &statement.goal, &assumptions, &settings.limits)?;
        changed(&state, settings, serde_json::Map::new())
    }

    fn view(&self, session: &str, settings: &Settings) -> Result<String, SessionError> {
        written(&View::of(&session_of(session, settings)?, settings)?)
    }

    fn candidates(
        &self,
        session: &str,
        goal: GoalId,
        place: &str,
        settings: &Settings,
    ) -> Result<String, SessionError> {
        let state = session_of(session, settings)?;
        if !place.trim().is_empty() {
            form::<BTreeMap<String, serde_json::Value>>(place, "place")?
                .is_empty()
                .then_some(())
                .ok_or_else(|| {
                    Error::invalid_option("place", "a rule file's goal takes no place")
                })?;
        }
        let judged: Vec<Judged<String, Vec<String>>> = state
            .candidates(node(goal))?
            .into_iter()
            .map(
                |Candidate {
                     rule, at, status, ..
                 }| {
                    let judged = match status {
                        Status::NeedsInput { needs, .. } => Judged::needs(rule, needs),
                        Status::Refused(error) => Judged::refused(rule, &error),
                        _ => Judged::applies(rule),
                    };
                    Judged {
                        at: Some(at),
                        ..judged
                    }
                },
            )
            .collect();
        written(&judged)
    }

    fn apply(
        &self,
        session: &str,
        goal: GoalId,
        step: &str,
        settings: &Settings,
        _: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<String, SessionError> {
        let mut state = session_of(session, settings)?;
        let step: StepForm = form(step, "step")?;
        let given = pairs(&step.given);
        let opened = state.apply(
            node(goal),
            &Apply::new(&step.rule).at(&step.at).given(&given),
        )?;
        changed(&state, settings, Opened { opened })
    }

    fn undo(&self, session: &str, settings: &Settings) -> Result<String, SessionError> {
        let mut state = session_of(session, settings)?;
        let (reopened, removed) = match state.undo() {
            Some(Undone::Reopened(goal)) => (Some(goal), None),
            Some(Undone::Removed(line)) => (None, Some(line.number())),
            _ => (None, None),
        };
        changed(&state, settings, Reopened { reopened, removed })
    }

    fn close(
        &self,
        session: &str,
        goal: GoalId,
        settings: &Settings,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<String, SessionError> {
        let mut state = session_of(session, settings)?;
        let closed = state.close(node(goal), &settings.linear.search, &settings.limits, stop)?;
        let refused = closed
            .grafted
            .err()
            .and_then(|refusal| serde_json::to_value(Error::Refused(refusal)).ok());
        changed(
            &state,
            settings,
            Closing {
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
        let hint = state.hint(node(goal), &settings.linear.search, &settings.limits, stop)?;
        written(&Hint {
            outcome: hint.outcome,
            steps: hint
                .steps
                .into_iter()
                .map(|step| Hinted {
                    rule: step.rule,
                    given: step.given.into_iter().collect(),
                })
                .collect(),
        })
    }
}
