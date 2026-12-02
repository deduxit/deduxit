// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The calls of an ordinary tab, over JSON text as the linear calls are.
//! The page proves a sequent of classical, intuitionistic or minimal
//! logic step by step, by the rules of the sequent calculi LK (classical)
//! or LJ (intuitionistic and minimal).
//!
//! The session document is the library's session of ordinary sequents,
//! `{"version", "logic", "sequent", "inferences", "history"}`. The page
//! keeps it and sends it with every call. A formula of a goal is named by
//! its side of `⊢` and its position there.

use crate::Failure;
use crate::tab;
use deduxit::export::{latex, rocq, svg, typst};
use deduxit::ordinary::interpolant::{self, Partition};
use deduxit::ordinary::negative;
use deduxit::ordinary::{
    self, Applicable, Interactive, Logic, Method, Needs, NodeId, Rule, Sequent, Side,
    WrittenTableau,
};
use deduxit::ordinary::{normal, resolution};
use deduxit::protocol::OrdinarySession;
use deduxit::session::GoalId;
use deduxit::{Settings, wire};
use serde::{Deserialize, Serialize};

/// A rule a formula takes, as the page lists it.
#[derive(Serialize)]
struct Offered {
    /// The rule's name.
    rule: Rule,
    /// Whether it has two premises. They share the goal's other formulas
    /// unless a step splits them.
    split: bool,
    /// Whether a step of it takes a witness term (`∀L`, `∃R`); written only
    /// then.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    witness: bool,
}

impl From<Applicable> for Offered {
    /// The rule and whether a step of it can take a split.
    fn from(applicable: Applicable) -> Self {
        Self {
            rule: applicable.rule,
            split: matches!(applicable.needs, Needs::Context),
            witness: matches!(applicable.needs, Needs::Witness),
        }
    }
}

/// Returns the rules that act on the formula at a position of a side
/// (`left` or `right`) of a goal, by its connective and the logic:
/// `[{"rule", "split"}]`. [`apply`] may still refuse a rule listed, with
/// the reason: for the step's split, or in LJ for what its premises would
/// hold right of `⊢`.
///
/// # Errors
///
/// An unknown side, and the step error for a goal that is not open or a
/// position outside its side.
pub fn rules(
    session: &str,
    goal: u32,
    side: &str,
    position: u32,
    settings: &str,
) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let state = session_of(session, &settings)?;
    let rules = state
        .rules(GoalId::new(goal), side_of(side)?, position as usize)
        .map_err(|e| Failure::from(deduxit::Error::from(e)))?;
    written(&rules.into_iter().map(Offered::from).collect::<Vec<_>>())
}

/// Applies every invertible rule to every open goal
/// (`Interactive::invert_all`), whatever the settings say, and returns
/// the session with `inverted`, how many steps that took: what the page
/// calls when `interactive.invertible` is turned on during a session.
/// LK's rules of the connectives are invertible; LJ's `→L`, `¬L` and
/// `∨R₁`, `∨R₂` are not.
///
/// # Errors
///
/// As the session's reader.
pub fn invert_all(session: &str, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    OrdinarySession
        .invert_all(session, &settings, crate::unstopped())
        .map_err(crate::thrown)
}

/// What the check of a Kripke model found.
#[derive(Serialize)]
struct Checked {
    /// Whether the sequent holds at the world asked, or at every world.
    holds: bool,
    /// Where it does not: a world at or above the one asked that forces
    /// each formula left of `⊢` and not the one right of it, and what it
    /// forces of every subformula, each before the formulas made of it.
    failing: Option<Failing>,
}

/// A world where a sequent fails, and what it forces.
#[derive(Serialize)]
struct Failing {
    /// The world, by index.
    world: u32,
    /// Each subformula of the sequent and whether the world forces it.
    forcing: Vec<Forced>,
}

/// Whether a world forces a formula.
#[derive(Serialize)]
struct Forced {
    /// The formula, as the page prints formulas.
    formula: String,
    /// Whether the world forces it.
    forced: bool,
}

/// Checks a Kripke model, in its JSON form (`{"worlds": [{"atoms",
/// "falsity", "arrows"}], "world"}`), against a sequent of `logic`: that
/// it is a model of the logic, then whether the sequent holds at `world`,
/// or at every world when `world` is `None`. Answers `{"holds",
/// "failing"}`, `failing` the world where the sequent fails, with what it
/// forces of every subformula, or `null`.
///
/// # Errors
///
/// A model or a sequent that cannot be read, an unknown logic, a world
/// the model does not have, and a model that is not one of the logic
/// (code `invalid_model`, its reason).
pub fn model(
    model: &str,
    sequent: &str,
    logic: &str,
    world: Option<u32>,
    settings: &str,
) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let logic: Logic = logic.parse().map_err(Failure::from)?;
    let sequent = sequent_of(sequent, &settings)?;
    let model: deduxit::kripke::Model =
        wire::read(model, &settings.limits).map_err(Failure::from)?;
    if let Some(w) = world {
        model.check_world(w).map_err(Failure::from)?;
    }
    let forcing = model
        .forcing(&sequent, logic, &settings.limits, crate::unstopped())
        .map_err(Failure::from)?;
    let failing = match world {
        Some(w) => forcing.failing(w),
        None => forcing.failing_anywhere(),
    };
    let formulas = sequent.formulas();
    let failing = failing.map(|w| Failing {
        world: w,
        forcing: forcing
            .at(w)
            .map(|(id, forced)| Forced {
                formula: formulas.formula(id).to_string(),
                forced,
            })
            .collect(),
    });
    written(&Checked {
        holds: failing.is_none(),
        failing,
    })
}

/// What a finite structure makes of a first-order sequent.
#[derive(Serialize)]
struct Evaluated {
    /// Whether the structure refutes the sequent in its logic, by
    /// `FiniteCountermodel::check`.
    refutes: bool,
    /// The check's reason where it does not: the first formula the
    /// structure gets wrong.
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
    /// Each formula left of `⊢` and whether the structure makes it true.
    left: Vec<Valued>,
    /// Each formula right of `⊢`, likewise.
    right: Vec<Valued>,
}

/// A formula of a sequent and its value in a structure.
#[derive(Serialize)]
struct Valued {
    /// The formula, as the page prints formulas.
    formula: String,
    /// Whether the structure makes it true.
    #[serde(rename = "true")]
    holds: bool,
}

/// Checks a finite structure, in its JSON form (`{"size", "constants",
/// "functions", "predicates"}`), against a first-order sequent of `logic`.
/// Answers `{"refutes", "reason", "left", "right"}`: whether the structure
/// refutes the sequent, the check's reason where it does not, and each
/// formula with whether it is true there (`{"formula", "true"}`), each
/// evaluated as a sequent of that formula alone.
///
/// # Errors
///
/// A structure or a sequent that cannot be read, an unknown logic, a
/// structure that cannot interpret the sequent (code
/// `invalid_structure`, its reason), and the evaluation past the
/// settings' `limits.work` or `limits.memory_bytes`.
pub fn structure(
    structure: &str,
    sequent: &str,
    logic: &str,
    settings: &str,
) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let logic: Logic = logic.parse().map_err(Failure::from)?;
    let sequent = sequent_of(sequent, &settings)?;
    let mut document = serde_json::Deserializer::from_str(structure);
    let structure: ordinary::Structure =
        serde::Deserialize::deserialize(&mut document).map_err(Failure::json)?;
    document.end().map_err(Failure::json)?;
    // Each formula as the one hypothesis of a sequent: the structure
    // refutes `A ⊢` exactly where it makes `A` true.
    let true_in = |formula: NodeId| -> Result<Valued, Failure> {
        let alone = Sequent::new(sequent.formulas().clone(), vec![formula], Vec::new())
            .map_err(Failure::from)?;
        let evaluation = structure
            .refutes(&alone, &settings.limits, crate::unstopped())
            .map_err(Failure::from)?;
        Ok(Valued {
            formula: sequent.formulas().formula(formula).to_string(),
            holds: evaluation == ordinary::Evaluation::Refutes,
        })
    };
    let left = sequent
        .left()
        .iter()
        .map(|&f| true_in(f))
        .collect::<Result<_, _>>()?;
    let right = sequent
        .right()
        .iter()
        .map(|&f| true_in(f))
        .collect::<Result<_, _>>()?;
    // Every formula was interpreted above, so a refusal of the check is
    // the structure not refuting the sequent.
    let checked = ordinary::FiniteCountermodel::new(sequent, structure).check(
        logic,
        &settings.limits,
        crate::unstopped(),
    );
    let reason = match checked {
        Ok(()) => None,
        Err(error @ deduxit::Error::InvalidStructure { .. }) => Some(error.to_string()),
        Err(error) => return Err(Failure::from(error)),
    };
    written(&Evaluated {
        refutes: reason.is_none(),
        reason,
        left,
        right,
    })
}

/// Decides a sequent of classical logic by its truth table and answers
/// the outcome: `{"version": 14, "verdict", "logic", "search": {"method":
/// "table", "table": {"sequent", "rows", "falsifying"}}, "countermodel"}`,
/// a row a `T` or `F` per formula of the sequent's form, from every atom
/// true to every atom false; `countermodel` the first falsifying row,
/// checked, for `not_valid`.
///
/// # Errors
///
/// A sequent that cannot be read, and more atoms than the settings'
/// `limits.table_atoms` (code `too_many_atoms`).
pub fn table(sequent: &str, settings: &str) -> Result<String, Failure> {
    decided(sequent, Method::Table, settings)
}

/// Decides a sequent of classical logic by a signed tableau and answers
/// the outcome: `{"version": 14, "verdict", "logic", "search": {"method":
/// "tableau", "tableau": {"sequent", "nodes"}}, "derivation" |
/// "countermodel"}`, the nodes each before its children, each with its
/// `lines` (`["T", formula]`), and `expands` and `children`, or `end`; a
/// closed tableau's derivation of LK and an open branch's countermodel,
/// both checked.
///
/// # Errors
///
/// A sequent that cannot be read, and a refusal of a bound of the
/// settings.
pub fn tableau(sequent: &str, settings: &str) -> Result<String, Failure> {
    decided(sequent, Method::Tableau, settings)
}

/// Reviews a signed tableau of classical logic written by hand, as text,
/// step by step against the built-in rule file `tableau` and, where
/// `sequent` is not `""`, against that sequent (text or JSON); answers the
/// review: `{"version": 14, "standing", "sequent", "text_line", "line",
/// "message", "countermodel"}`, `standing` being `closed`, `open`,
/// `unfinished` or `wrong`, `text_line` the line of the text (from 1) that
/// `message` is about, `line` the tableau's own number for it, and
/// `countermodel` the checked model of an open tableau.
///
/// # Errors
///
/// A text that is no tableau, a failure of code `parse` placed in the
/// text with a hint; a sequent that cannot be read; the settings' bounds.
pub fn tableau_review(text: &str, sequent: &str, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let tableau = WrittenTableau::parse_within(text, &settings.limits).map_err(Failure::from)?;
    let expected = if sequent.trim().is_empty() {
        None
    } else {
        Some(sequent_of(sequent, &settings)?)
    };
    let calculus: deduxit::rules::Calculus =
        wire::read(deduxit::rules::TABLEAU, &settings.limits).map_err(Failure::from)?;
    let review = tableau
        .review(
            &calculus,
            expected.as_ref(),
            &settings.limits,
            crate::unstopped(),
        )
        .map_err(Failure::from)?;
    written(&review)
}

/// Translates a sequent of classical logic by a negative translation,
/// decides it in classical logic and its translation in the target logic,
/// and answers the comparison: `{"version": 16, "translation", "target",
/// "agreement", "sequent", "translated", "classical", "decided"}`, both
/// outcomes with their evidence, `agreement` being `valid`, `not_valid`
/// or `unknown`. `options` is `{"translation": "kolmogorov", "target":
/// "minimal"}`, every key optional (the translation `kolmogorov`, the
/// target the translation's own), or `""` for the defaults.
///
/// # Errors
///
/// A sequent or options that cannot be read, a target the translation
/// does not reach (code `negative_target`), and verdicts that differ
/// (code `claim_fails`, a defect).
pub fn translate(sequent: &str, options: &str, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let sequent = sequent_of(sequent, &settings)?;
    let options: negative::Options = if options.trim().is_empty() {
        negative::Options::default()
    } else {
        serde_json::from_str(options).map_err(Failure::json)?
    };
    // The library's bounds, not the tab's.
    let deciding = deduxit::ordinary::Options::new(Logic::Classical);
    let compared = negative::compare_within(
        &sequent,
        &options,
        &deciding,
        &settings.limits,
        crate::unstopped(),
    )
    .map_err(Failure::from)?;
    written(&compared)
}

/// Decides a sequent of `logic` and answers its interpolant for
/// `partition`: `{"version": 16, "logic", "partition", "outcome",
/// "interpolant": {"text", "first": {"sequent", "outcome"}, "second":
/// {…}}}`, the interpolant absent for a sequent that is not valid or not
/// decided. `partition` is `{"left": [0], "right": []}`, the positions of
/// the first half's formulas on each side, or `""` for every hypothesis
/// first. Both halves are decided again and the interpolant's atoms
/// compared before it is answered.
///
/// # Errors
///
/// A sequent, logic or partition that cannot be read, a partition that is
/// not one of the sequent (code `partition`), and an interpolant that
/// fails its check (code `claim_fails`, a defect).
pub fn interpolate(
    sequent: &str,
    logic: &str,
    partition: &str,
    settings: &str,
) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let logic: Logic = logic.parse().map_err(Failure::from)?;
    let sequent = sequent_of(sequent, &settings)?;
    let partition = if partition.trim().is_empty() {
        Partition::hypotheses(&sequent)
    } else {
        serde_json::from_str(partition).map_err(Failure::json)?
    };
    // The library's bounds, not the tab's.
    let options = deduxit::ordinary::Options::new(logic);
    let found = interpolant::interpolate_within(
        &sequent,
        &options,
        &partition,
        &settings.limits,
        crate::unstopped(),
    )
    .map_err(Failure::from)?;
    written(&found)
}

/// Rewrites a sequent of classical logic into a normal form step by step
/// and checks the form's promise, answering the normal form: `{"version":
/// 21, "form", "promise", "checked", "sequent", "result", "steps":
/// [{"rule", "law", "before", "after", "left", "right", "added"}, …],
/// "checks"}`, the steps' numbers indices of `result.formulas`, the
/// sequent after a step its `left` with the clauses `added` by it and by
/// every step before it. `options` is `{"form": "cnf"}` (`nnf`, `cnf`, `dnf`, `tseitin`,
/// `plaisted-greenbaum`), or `""` for conjunctive normal form.
///
/// # Errors
///
/// A sequent or options that cannot be read, a form past
/// `limits.form_occurrences` (code `form_too_large`), and a promise found
/// false (code `claim_fails`, a defect).
pub fn normalize(sequent: &str, options: &str, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let sequent = sequent_of(sequent, &settings)?;
    let options: normal::Options = if options.trim().is_empty() {
        normal::Options::default()
    } else {
        serde_json::from_str(options).map_err(Failure::json)?
    };
    // The library's bounds, not the tab's.
    let deciding = deduxit::ordinary::Options::new(Logic::Classical);
    let made = normal::normalize_within(
        &sequent,
        &options,
        &deciding,
        &settings.limits,
        crate::unstopped(),
    )
    .map_err(Failure::from)?;
    written(&made)
}

/// How [`resolve`] makes and decides the clauses.
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Resolving {
    /// The form that turns the sequent's negation into clauses.
    form: normal::Form,
    /// The method.
    method: resolution::Method,
    /// The bound on clauses, `null` for none.
    clauses: Option<u64>,
    /// The bound on steps, `null` for none.
    steps: Option<u64>,
}

impl Default for Resolving {
    /// Conjunctive normal form, saturation, the library's bounds.
    fn default() -> Self {
        let options = resolution::Options::default();
        Self {
            form: normal::Form::Cnf,
            method: options.method,
            clauses: options.clauses,
            steps: options.steps,
        }
    }
}

/// Turns a sequent of classical logic's negation into clauses and decides
/// them, answering the clause set decided: `{"version": 22, "method",
/// "verdict", "atoms", "clauses", "resolvents", "true_atoms", "bound",
/// "trace", "statistics"}`, `verdict` `unsatisfiable` (the sequent is
/// valid) with the checked refutation's `resolvents` (each `{"first",
/// "second", "atom", "clause"}`: the clauses by number from 0, the atom
/// from 1), `satisfiable` with a checked model's `true_atoms`, or
/// `unknown` with the `bound`; `trace` DPLL's steps. `options` is
/// `{"form": "cnf", "method": "saturation", "clauses": 2000, "steps":
/// 100000}`, every key optional, or `""` for those defaults.
///
/// # Errors
///
/// A sequent or options that cannot be read, a form past
/// `limits.form_occurrences`, and an answer or a rewriting that fails its
/// check (code `claim_fails`, a defect).
pub fn resolve(sequent: &str, options: &str, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let sequent = sequent_of(sequent, &settings)?;
    let options: Resolving = if options.trim().is_empty() {
        Resolving::default()
    } else {
        serde_json::from_str(options).map_err(Failure::json)?
    };
    // The library's bounds, not the tab's.
    let deciding = deduxit::ordinary::Options::new(Logic::Classical);
    let (clauses, _) = resolution::clauses_of(
        &sequent,
        options.form,
        &deciding,
        &settings.limits,
        crate::unstopped(),
    )
    .map_err(Failure::from)?;
    let decide = resolution::Options::default()
        .with_method(options.method)
        .with_clauses(options.clauses)
        .with_steps(options.steps);
    let answer = resolution::decide(&clauses, &decide, &settings.limits, crate::unstopped())
        .map_err(Failure::from)?;
    written(&answer)
}

/// Starts a refutation by hand: the clauses of a classical sequent's
/// negation by `form` (`cnf`, `tseitin` or `plaisted-greenbaum`; `""` for
/// `cnf`), as a refutation with no resolvent yet: `{"version": 22,
/// "atoms", "clauses", "resolvents": []}`.
///
/// # Errors
///
/// A sequent or form that cannot be read, a form that gives no clauses
/// (code `invalid_option`), and a rewriting that fails its check.
pub fn clauses(sequent: &str, form: &str, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let sequent = sequent_of(sequent, &settings)?;
    let form: normal::Form = if form.trim().is_empty() {
        normal::Form::Cnf
    } else {
        form.parse().map_err(Failure::from)?
    };
    // The library's bounds, not the tab's.
    let deciding = deduxit::ordinary::Options::new(Logic::Classical);
    let (clauses, _) = resolution::clauses_of(
        &sequent,
        form,
        &deciding,
        &settings.limits,
        crate::unstopped(),
    )
    .map_err(Failure::from)?;
    written(&resolution::Refutation::new(clauses))
}

/// Reads a refutation the page holds, checking its numbers.
fn refutation_of(refutation: &str, settings: &Settings) -> Result<resolution::Refutation, Failure> {
    wire::read(refutation, &settings.limits).map_err(Failure::from)
}

/// Takes a step of a refutation by hand: resolves the clauses numbered
/// `first` and `second` (from 0) on the atom numbered `atom` (from 1, as
/// the document numbers atoms), one holding the atom and the other its
/// negation, and answers `{"refutation": {…}, "added": n, "finished":
/// bool}`: the refutation with the resolvent added as clause `n`, and
/// whether the empty clause is derived. The refutation read is checked
/// again first, so a document changed by hand is refused.
///
/// # Errors
///
/// A refutation that cannot be read or does not check
/// (`invalid_clause_refutation`), a number that is no integer, and a step
/// the clauses do not allow (code `step`).
pub fn resolve_step(
    refutation: &str,
    first: f64,
    second: f64,
    atom: f64,
    settings: &str,
) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let mut refutation = refutation_of(refutation, &settings)?;
    refutation
        .check_steps(&settings.limits, crate::unstopped())
        .map_err(Failure::from)?;
    let first = crate::calls::index(first, "first")?;
    let second = crate::calls::index(second, "second")?;
    let atom = crate::calls::index(atom, "atom")?;
    // Atoms are counted from 1; a 0 names no atom, which `resolve` refuses.
    let atom = atom.checked_sub(1).unwrap_or(u32::MAX);
    let added = refutation
        .resolve(first as usize, second as usize, atom)
        .map_err(Failure::from)?;
    let answer = serde_json::json!({
        "refutation": refutation,
        "added": added,
        "finished": refutation.is_finished(),
    });
    Ok(answer.to_string())
}

/// Checks a refutation the page holds and answers `{"finished": bool}`:
/// whether the empty clause is derived. Every step is checked, finished
/// or not.
///
/// # Errors
///
/// A refutation that cannot be read, and one whose step does not hold
/// (code `invalid_clause_refutation`).
pub fn refutation_check(refutation: &str, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let refutation = refutation_of(refutation, &settings)?;
    refutation
        .check_steps(&settings.limits, crate::unstopped())
        .map_err(Failure::from)?;
    Ok(serde_json::json!({"finished": refutation.is_finished()}).to_string())
}

/// Decides a sequent of classical logic by `method` and answers the
/// outcome as JSON.
fn decided(sequent: &str, method: Method, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let sequent = sequent_of(sequent, &settings)?;
    // The library's bounds, not the tab's.
    let options = deduxit::ordinary::Options::new(Logic::Classical).with_method(Some(method));
    let outcome =
        deduxit::ordinary::decide_within(&sequent, &options, &settings.limits, crate::unstopped())
            .map_err(Failure::from)?;
    written(&outcome)
}

/// Returns the lambda-term of a session's derivation
/// ([`ordinary::Derivation::term`]). A finished derivation of LJ gives a
/// term of the simply typed lambda calculus.
///
/// The answer is as the linear [`calls::term`](crate::calls::term)
/// answers: the term's JSON with its `text` and `judgement`. Where there
/// is no term, it is `{"error": …}`: `no_term` for a derivation of LK or
/// one with open goals, or the refusal of a bound of the settings.
///
/// # Errors
///
/// A session the reader refuses.
pub fn term(session: &str, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let state = session_of(session, &settings)?;
    let term = state
        .derivation_within(&settings.view, &settings.limits, crate::unstopped())
        .and_then(|derivation| derivation.term(&settings.limits, crate::unstopped()));
    crate::calls::termed(term, &settings)
}

/// Returns a session's derivation, open goals as bare leaves, as an SVG
/// drawing in the settings' style (`styles.svg`). It shows the structural
/// rules as `view.structural` says. Every inference has the id `i<n>`,
/// and the view's `inferences` names its goal. It is [`export`] in `svg`.
///
/// # Errors
///
/// As [`export`].
pub fn draw(session: &str, settings: &str) -> Result<String, Failure> {
    export(session, "svg", settings)
}

/// Returns a session's derivation in a format:
///
/// - `text`, `latex`, `typst` or `svg`: open goals as bare leaves, and
///   the structural rules as the settings' `view.structural` says;
/// - `rocq`: the certificate of the finished derivation over `Prop`,
///   checked first, with every structural rule in it.
///
/// For PNG and PDF, the renderers' module (`deduxit-web-render`) renders
/// the SVG drawing.
///
/// # Errors
///
/// An unknown format, a derivation past `limits.derivation_bytes`,
/// `open_goals` for a certificate of an unfinished proof, and what the
/// format refuses.
pub fn export(session: &str, format: &str, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let state = session_of(session, &settings)?;
    let (limits, styles) = (&settings.limits, &settings.styles);
    let mut out = String::new();
    if format == "rocq" {
        let derivation = state
            .finished(limits, crate::unstopped())
            .map_err(Failure::from)?;
        rocq::write(&derivation, &styles.rocq, &mut out, crate::unstopped())
            .map_err(Failure::from)?;
        return Ok(out);
    }
    let derivation = state
        .derivation_within(&settings.view, limits, crate::unstopped())
        .map_err(Failure::from)?;
    match format {
        "text" => derivation.write_text(&styles.text, &mut out, crate::unstopped()),
        "latex" => latex::write(&derivation, &styles.latex, &mut out, crate::unstopped()),
        "typst" => typst::write(&derivation, &styles.typst, &mut out, crate::unstopped()),
        "svg" => svg::write(&derivation, &styles.svg, &mut out, crate::unstopped()),
        _ => {
            return Err(Failure::from(deduxit::Error::unknown_name(
                "format",
                format,
                &["text", "latex", "typst", "svg", "rocq"],
            )));
        }
    }
    .map_err(Failure::from)?;
    Ok(out)
}

/// Reads an ordinary outcome (as [`close`] and [`hint`] answer it, or
/// as `prove --logic --format json` writes it) and returns its
/// countermodel and logic.
fn countermodel_of(
    outcome: &str,
    settings: &Settings,
) -> Result<(ordinary::Countermodel, Logic), Failure> {
    let outcome: ordinary::Outcome =
        wire::read(outcome, &settings.limits).map_err(Failure::from)?;
    match outcome.verdict {
        ordinary::Verdict::NotValid(Some(ordinary::Counterexample::Kripke(countermodel))) => {
            Ok((*countermodel, outcome.logic))
        }
        _ => Err(Failure::from(deduxit::Error::invalid_option(
            "inputs",
            "the outcome holds no countermodel: only a sequent found not valid has one, and a \
             model too large to check is left out",
        ))),
    }
}

/// Draws the countermodel of an ordinary outcome as SVG: each world a
/// box with the atoms it forces, an arrow up to each world directly
/// above it, and the model's world, where the sequent fails, outlined.
/// The model is checked first.
///
/// # Errors
///
/// An outcome that cannot be read, `invalid_option` naming `inputs` for
/// one without a countermodel (as the protocol's `modal.countermodel`), `invalid_model` for a model that does not refute its
/// sequent, and a drawing past `limits.derivation_bytes`.
pub fn model_drawing(outcome: &str, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let (countermodel, logic) = countermodel_of(outcome, &settings)?;
    svg::countermodel(
        &countermodel,
        logic,
        &settings.styles.svg,
        &settings.limits,
        crate::unstopped(),
    )
    .map_err(Failure::from)
}

/// Writes the Rocq certificate of the countermodel of an ordinary
/// outcome, in the settings' `styles.rocq`: in intuitionistic and minimal
/// logic a lemma of deduxit's Rocq library that LJ or LM does not derive
/// the sequent, proved from the model; in classical logic the
/// certificate over `Prop` of the model's one world. The model is
/// checked first.
///
/// # Errors
///
/// As [`model_drawing`], the text past `limits.derivation_bytes`.
pub fn model_certificate(outcome: &str, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let (countermodel, logic) = countermodel_of(outcome, &settings)?;
    let mut out = String::new();
    rocq::write_countermodel(
        &countermodel,
        logic,
        &settings.styles.rocq,
        &settings.limits,
        &mut out,
        crate::unstopped(),
    )
    .map_err(Failure::from)?;
    Ok(out)
}

/// What [`read`] found: the sequent as JSON and as text.
#[derive(Serialize)]
struct Read {
    /// `sequent`, as the linear `read` names what it read.
    kind: &'static str,
    /// The sequent as JSON.
    sequent: Sequent,
    /// The sequent in the parser's Unicode syntax.
    text: String,
    /// The logic it is read for.
    logic: Logic,
}

/// Reads a sequent of ordinary logic, typed or as JSON, for `logic`, and
/// answers `{"kind": "sequent", "sequent", "text", "logic"}`: what the
/// page shows before the proof starts. A sequent with more than one
/// formula right of `⊢` is refused outside classical logic, as `start`
/// refuses it.
///
/// # Errors
///
/// A parse error with its place, an unknown logic, and `succedents`.
pub fn read(input: &str, logic: &str, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let logic: Logic = logic.parse().map_err(Failure::from)?;
    let sequent = sequent_of(input, &settings)?;
    // A session refuses the sequent where the logic does: two formulas
    // right of ⊢ outside classical logic.
    Interactive::within(&sequent, logic, &settings.limits).map_err(Failure::from)?;
    written(&Read {
        kind: "sequent",
        text: sequent.to_string(),
        sequent,
        logic,
    })
}

/// Returns the Rocq certificate of an ordinary outcome: of its checked
/// derivation where the sequent is valid, of its countermodel where it is
/// not. The certificate is over `Prop` and needs no library.
///
/// # Errors
///
/// An outcome that cannot be read (one valid by a clausal proof keeps no
/// proof to certify), `no_certificate` for an outcome with neither a
/// derivation nor a countermodel, and the certificate's own refusals.
pub fn certificate(outcome: &str, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    let outcome: ordinary::Outcome =
        wire::read(outcome, &settings.limits).map_err(Failure::from)?;
    let mut out = String::new();
    match &outcome.verdict {
        ordinary::Verdict::Valid(evidence) => {
            let derivation = evidence.derivation().map_err(Failure::from)?;
            rocq::write(
                derivation,
                &settings.styles.rocq,
                &mut out,
                crate::unstopped(),
            )
        }
        ordinary::Verdict::NotValid(Some(ordinary::Counterexample::Kripke(countermodel))) => {
            rocq::write_countermodel(
                countermodel,
                outcome.logic,
                &settings.styles.rocq,
                &settings.limits,
                &mut out,
                crate::unstopped(),
            )
        }
        _ => {
            return Err(Failure::from(deduxit::Error::NoCertificate(
                rocq::Unsupported::NoEvidence,
            )));
        }
    }
    .map_err(Failure::from)?;
    Ok(out)
}

/// Reads a side by its name, `left` or `right`.
fn side_of(side: &str) -> Result<Side, Failure> {
    match side {
        "left" => Ok(Side::Left),
        "right" => Ok(Side::Right),
        _ => Err(Failure::from(deduxit::Error::unknown_name(
            "side",
            side,
            &["left", "right"],
        ))),
    }
}

/// Reads an ordinary sequent, typed or as JSON.
fn sequent_of(input: &str, settings: &Settings) -> Result<Sequent, Failure> {
    if input.trim_start().starts_with('{') {
        wire::read(input, &settings.limits).map_err(Failure::from)
    } else {
        Sequent::parse_within(input, &settings.limits).map_err(Failure::from)
    }
}

/// Reads a session document of LK or LJ.
fn session_of(input: &str, settings: &Settings) -> Result<Interactive, Failure> {
    wire::read(input, &settings.limits).map_err(Failure::from)
}

/// Writes a value as JSON.
fn written(value: &impl Serialize) -> Result<String, Failure> {
    serde_json::to_string(value).map_err(Failure::json)
}
