// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The calls of a tab that builds a derivation in a calculus given as
//! data: a rule file the page holds, one of the built-in calculi or the
//! visitor's own.
//!
//! The session document is the library's session in a calculus,
//! `{"version", "calculus", "terms", "scopes", "nodes", "history"}`,
//! which holds the rule file itself. The page keeps it, saves it and
//! sends it with every call; reading it checks every step taken again.
//! A member of a goal is named by its number across the goal's zones,
//! the first zone's members first, and a line by its number from 1, as
//! the session numbers its hypotheses and the lines a forward step
//! derived. Every verdict is "valid in the calculus given": nothing says
//! the calculus's rules are sound.

use crate::Failure;
use crate::tab;
use deduxit::export::Drawable;
use deduxit::export::{latex, svg, typst};
use deduxit::protocol::RulesSession;
use deduxit::rules::{self, Calculus, Drawing, Fitch, GoalId, Interactive};
use deduxit::view::Layout;
use deduxit::{Settings, wire};
use serde::Serialize;

/// Returns the rule file of a built-in calculus by its name
/// ([`rules::NAMES`]:
/// the sequent calculi `LK`, `LJ`, `LM`, `LL`, the `tableau`, and natural
/// deduction's `NJ`, `NK`, `NM` and their variants): the JSON text a
/// visitor starts their own calculus from.
///
/// # Errors
///
/// `unknown_name` for a name that is none of them.
pub fn calculus(name: &str) -> Result<String, Failure> {
    rules::BUILT_IN
        .iter()
        .find(|(known, _)| *known == name)
        .map(|&(_, text)| text.to_owned())
        .ok_or_else(|| Failure::from(deduxit::Error::unknown_name("calculus", name, rules::NAMES)))
}

/// What the page shows of a rule file: its name, description, zones and
/// rules.
#[derive(Serialize)]
struct Described<'a> {
    /// The calculus's name.
    name: &'a str,
    /// Its description.
    description: &'a str,
    /// Its zones in order, each its name and the mark written before it.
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
    /// Returns what the page shows of `calculus`.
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

/// Reads a rule file, its JSON or a built-in calculus's name, and returns
/// what the page shows of it: `{"name", "description", "zones": [{"name",
/// "mark"}], "rules"}`. The page calls it to check a rule file the
/// visitor wrote before it starts a session in it.
///
/// # Errors
///
/// `invalid_calculus` with the reason for a rule file the library
/// refuses, and the refusals of the settings' bounds.
pub fn read(calculus: &str, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let calculus = calculus_of(calculus, &settings)?;
    written(&Described::of(&calculus))
}

/// A step the page may take, as [`rules`](self::rules) lists it.
#[derive(Serialize)]
struct Offered {
    /// The rule's name.
    rule: String,
    /// The members it acts on, by their numbers.
    at: Vec<u32>,
    /// What the step needs given by name, empty when it can be taken as
    /// it is.
    needs: Vec<String>,
}

/// Returns the steps that apply to an open goal: `[{"rule", "at",
/// "needs"}]`, a rule once for each choice of the members it acts on.
/// A step with `needs` empty can be taken as it is; one with names needs a
/// value given for each (a formula only a premise holds, how a context
/// splits).
///
/// # Errors
///
/// `step` for a goal that is not open, and the refusals of the
/// settings' bounds.
pub fn rules(session: &str, goal: u32, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let state = session_of(session, &settings)?;
    let offered: Vec<Offered> = state
        .rules(GoalId::new(goal))
        .map_err(Failure::from)?
        .into_iter()
        .map(|a| Offered {
            rule: a.rule,
            at: a.at,
            needs: a.needs,
        })
        .collect();
    written(&offered)
}

/// Applies a rule forwards ([`DeriveForm`]) at an open goal: from lines
/// in force there to a new line in the goal's subproof, which the goal
/// and every goal inside the subproof may cite. Returns the session with
/// `line`, the new line's number. A rule that discharges hypotheses is
/// refused: it applies backwards, which opens its subproof.
///
/// # Errors
///
/// A step that is no such JSON; `step` with the reason for a line
/// not in force, a rule the lines do not match, or one that discharges;
/// `step_needs` with the names of what the step needs given; `parse` for
/// a given text that is no term.
pub fn derive(session: &str, goal: u32, step: &str, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    RulesSession
        .derive(
            session,
            deduxit::session::GoalId::new(goal),
            step,
            &settings,
        )
        .map_err(crate::thrown)
}

/// Closes an open goal by a line in force at it, by the line's number
/// from 1, and returns the session.
///
/// # Errors
///
/// `step` for a goal that is not open, a line not in force at
/// it, and a line that is not the goal.
pub fn cite(session: &str, goal: u32, line: u32, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    RulesSession
        .cite(
            session,
            deduxit::session::GoalId::new(goal),
            line,
            &settings,
        )
        .map_err(crate::thrown)
}

/// Closes an open goal by a hypothesis in force, and returns the session.
///
/// # Errors
///
/// `step` for a goal that no hypothesis in force is, or whose
/// closing the rule that discharges the hypothesis refuses.
pub fn assume(session: &str, goal: u32, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    RulesSession
        .assume(session, deduxit::session::GoalId::new(goal), &settings)
        .map_err(crate::thrown)
}

/// The verdict on a finished derivation.
#[derive(Serialize)]
struct Checked<'a> {
    /// The calculus the derivation is valid in.
    calculus: &'a str,
    /// What the verdict says: always "valid in the calculus given".
    verdict: &'static str,
    /// The derivation, as `check --calculus` reads one.
    derivation: rules::Derivation,
}

/// Checks a finished session's whole derivation by the calculus's
/// checker and returns `{"calculus", "verdict", "derivation"}`, the
/// verdict "valid in the calculus given" and the derivation's document.
///
/// # Errors
///
/// `open_goals` with their count while a goal is open,
/// `invalid_derivation` should the check refuse it, and the refusals of
/// the settings' bounds.
pub fn check(session: &str, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let state = session_of(session, &settings)?;
    let derivation = state.finished(crate::unstopped()).map_err(Failure::from)?;
    written(&Checked {
        calculus: state.calculus().name(),
        verdict: "valid in the calculus given",
        derivation,
    })
}

/// Returns a session's derivation as an SVG drawing in the settings'
/// style (`styles.svg`), open goals as the style draws them. In a tree
/// every inference has the id `i<n>`, and the view's `inferences` names
/// its node in the session; in a Fitch proof (`view.layout` `fitch`)
/// every line's formula has the id `l<n>`, `n` its number. It is
/// [`export`] in `svg`.
///
/// # Errors
///
/// As [`export`].
pub fn draw(session: &str, settings: &str) -> Result<String, Failure> {
    export(session, "svg", settings)
}

/// Returns a session's derivation in a format, `latex`, `typst` or
/// `svg`, open goals as the settings' style draws them: a tree, or with
/// `view.layout` `fitch` a Fitch proof, its numbered lines and
/// subproofs, the text `styles.fitch` sets. [`check`] gives a finished
/// derivation's document.
///
/// # Errors
///
/// An unknown format, a drawing estimated past `limits.derivation_bytes`,
/// `not_fitch` with the reason for a derivation no Fitch proof writes
/// (the tree draws it), and what the format refuses.
pub fn export(session: &str, format: &str, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let state = session_of(session, &settings)?;
    let styles = &settings.styles;
    let write = |drawable: Drawable<'_>| -> Result<String, Failure> {
        let mut out = String::new();
        match format {
            "latex" => latex::write(drawable, &styles.latex, &mut out, crate::unstopped()),
            "typst" => typst::write(drawable, &styles.typst, &mut out, crate::unstopped()),
            "svg" => svg::write(drawable, &styles.svg, &mut out, crate::unstopped()),
            _ => {
                return Err(Failure::from(deduxit::Error::unknown_name(
                    "format",
                    format,
                    &["latex", "typst", "svg"],
                )));
            }
        }
        .map_err(Failure::from)?;
        Ok(out)
    };
    let calculus = state.calculus();
    if settings.view.layout == Layout::Fitch {
        // Every subproof opens with its hypotheses, those no step cites yet too.
        let (derivation, _) = state.fitch_derivation().map_err(Failure::from)?;
        let fitch = Fitch::new(calculus, &derivation, &styles.fitch, &settings.limits)
            .map_err(Failure::from)?;
        write(Drawable::from(&fitch))
    } else {
        let derivation = state.derivation().map_err(Failure::from)?;
        let tree = Drawing::new(calculus, &derivation, &settings.limits).map_err(Failure::from)?;
        write(Drawable::from(&tree))
    }
}

/// Reads a rule file, its JSON or a built-in calculus's name.
fn calculus_of(input: &str, settings: &Settings) -> Result<Calculus, Failure> {
    let text = rules::BUILT_IN
        .iter()
        .find(|(name, _)| *name == input)
        .map_or(input, |&(_, text)| text);
    wire::read(text, &settings.limits).map_err(Failure::from)
}

/// Reads a session document in a calculus given as data.
fn session_of(input: &str, settings: &Settings) -> Result<Interactive, Failure> {
    wire::read(input, &settings.limits).map_err(Failure::from)
}

/// Writes a value as JSON.
fn written(value: &impl Serialize) -> Result<String, Failure> {
    serde_json::to_string(value).map_err(Failure::json)
}
