// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The suite of modal logic: a sequent decided in a system from K to
//! S5, with its derivation or its countermodel, and a model checked
//! against a sequent. Each operation is a constant of this module, which
//! [`Modal::only`] offers alone.

use serde::{Deserialize, Serialize};

use super::ordinary::checked;
#[cfg(feature = "export")]
use super::promises::RENDERS;
use super::promises::{DECIDES, EXACT, PROVES};
#[cfg(feature = "export")]
use super::shared::Text;
use super::{
    Ask, Call, Check, Class, Cost, Kind, Limit, Offered, Operation, Parameter, Part, Produced,
    Status, Suite, document, object, parameters, written,
};
use crate::kripke::Model;
use crate::modal::{self, Evidence, Outcome, Sequent, System, Verdict};
use crate::{Error, Limits, Progress};

/// The suite of modal logic, with every operation in
/// [`Registry::all`](super::Registry::all), or with some
/// ([`Modal::only`]).
#[derive(Debug)]
pub struct Modal {
    /// The operations it offers.
    offered: Offered,
}

impl Modal {
    /// Returns the suite of modal logic offering `operations` alone,
    /// constants of this module ([`DECIDE`], [`EVALUATE`], …), and the
    /// kinds they take and make. A [`Registry`](super::Registry) of it runs
    /// and reads only those, and a program that names no other operation
    /// links only their code.
    ///
    /// # Panics
    ///
    /// Where an operation is not one of this suite's.
    pub const fn only(operations: &'static [Operation]) -> Self {
        Self {
            offered: Offered::only("modal", operations),
        }
    }
}

/// The suite of modal logic with every operation.
pub(super) static MODAL: Modal = Modal {
    offered: Offered::every(OPERATIONS, &KINDS),
};

/// Its kinds, each with its reader.
mod kind {
    use super::super::{Kind, Role};

    /// A statement.
    pub(super) const SEQUENT: Kind = Kind {
        name: "modal.sequent",
        role: Role::Statement,
        form: "modal_statement",
        level: Some(20),
        stored: true,
        label: "A sequent of modal logic, with the system it is claimed in",
        reader: Some(super::read_statement),
    };

    /// An outcome.
    pub(super) const OUTCOME: Kind = Kind {
        name: "modal.outcome",
        role: Role::Evidence,
        form: "modal_outcome",
        level: Some(20),
        stored: true,
        label: "A modal sequent decided: its verdict with a derivation or a countermodel",
        reader: Some(super::read_outcome),
    };

    /// A Kripke model.
    pub(super) const MODEL: Kind = Kind {
        name: "modal.model",
        role: Role::Evidence,
        form: "kripke_model",
        level: Some(13),
        stored: true,
        label: "A Kripke model, each world's arrows the worlds it sees",
        reader: Some(super::read_model),
    };

    /// A model checked against a statement.
    pub(super) const EVALUATION: Kind = Kind {
        name: "modal.evaluation",
        role: Role::Evidence,
        form: "modal_evaluation",
        level: None,
        stored: true,
        label: "A Kripke model checked against a modal sequent",
        reader: Some(super::read_evaluation),
    };
}

/// Its kinds.
static KINDS: [Kind; 4] = [kind::SEQUENT, kind::OUTCOME, kind::MODEL, kind::EVALUATION];

/// The settings keys a decision reads: every bound the search and its
/// evidence keep to.
static DECIDE_READS: [&str; 4] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.derivation_bytes",
    "limits.work",
];

/// The settings keys reading an outcome's derivation reads.
static DERIVATION_READS: [&str; 4] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.work",
];

/// The settings keys an evaluation reads: the readers' sizes, and the
/// bounds of the frame check and the model check.
static EVALUATE_READS: [&str; 4] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.work",
];

/// The settings keys an export reads.
#[cfg(feature = "export")]
static EXPORT_READS: [&str; 7] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.derivation_bytes",
    "limits.work",
    "export.latex",
    "export.typst",
];

/// The settings keys a draw reads.
#[cfg(feature = "export")]
static DRAW_READS: [&str; 6] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.derivation_bytes",
    "limits.work",
    "export.svg",
];

/// `modal.decide`: a sequent decided in its system, with a derivation or a
/// countermodel.
pub const DECIDE: Operation = Operation {
    name: "modal.decide",
    from: &[&["modal.sequent"]],
    to: "modal.outcome",
    class: Class::Derived,
    cost: Cost::Search,
    parameters: &[],
    reads: &DECIDE_READS,
    promise: &DECIDES,
    label: "A decision",
    runner: Some(run_decide),
    checker: Some(check_decides),
    kinds: &[&kind::SEQUENT, &kind::OUTCOME],
};

/// `modal.countermodel`: the countermodel a not-valid outcome holds.
pub const COUNTERMODEL: Operation = Operation {
    name: "modal.countermodel",
    from: &[&["modal.outcome"]],
    to: "modal.model",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &DERIVATION_READS,
    promise: &EXACT,
    label: "The countermodel",
    runner: Some(run_countermodel),
    checker: None,
    kinds: &[&kind::OUTCOME, &kind::MODEL],
};

/// `modal.evaluate`: a Kripke model checked against a sequent.
pub const EVALUATE: Operation = Operation {
    name: "modal.evaluate",
    from: &[&["modal.sequent"], &["modal.model"]],
    to: "modal.evaluation",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[Parameter {
        name: "world",
        values: &[],
        default: None,
        description: "The world to check the sequent at, by its number; every world where \
                      left out",
    }],
    reads: &EVALUATE_READS,
    promise: &EXACT,
    label: "The model checked against the sequent",
    runner: Some(run_evaluate),
    checker: None,
    kinds: &[&kind::SEQUENT, &kind::MODEL, &kind::EVALUATION],
};

/// `modal.derivation`: the derivation a valid outcome holds, in the
/// system's labelled calculus.
pub const DERIVATION: Operation = Operation {
    name: "modal.derivation",
    from: &[&["modal.outcome"]],
    to: "rules.derivation",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &DERIVATION_READS,
    promise: &PROVES,
    label: "The derivation in the system's labelled calculus",
    runner: Some(run_derivation),
    checker: Some(check_proves),
    kinds: &[&kind::OUTCOME],
};

/// `modal.calculus`: the system's labelled calculus as a rule file.
pub const CALCULUS: Operation = Operation {
    name: "modal.calculus",
    from: &[&["modal.sequent"]],
    to: "rules.calculus",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &super::SIZES,
    promise: &EXACT,
    label: "The system's labelled calculus as a rule file",
    runner: Some(run_calculus),
    checker: None,
    kinds: &[&kind::SEQUENT],
};

/// `modal.draw`: an outcome drawn, its derivation or its countermodel.
/// Needs the cargo feature `export` (on by default).
#[cfg(feature = "export")]
pub const DRAW: Operation = Operation {
    name: "modal.draw",
    from: &[&["modal.outcome"]],
    to: "drawing",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &DRAW_READS,
    promise: &RENDERS,
    label: "A drawing: the derivation, or the countermodel",
    runner: Some(run_draw),
    checker: None,
    kinds: &[&kind::OUTCOME],
};

/// `modal.export`: an outcome's derivation in LaTeX or Typst. Needs the
/// cargo feature `export` (on by default).
#[cfg(feature = "export")]
pub const EXPORT: Operation = Operation {
    name: "modal.export",
    from: &[&["modal.outcome"]],
    to: "text",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[Parameter {
        name: "format",
        values: &["latex", "typst"],
        default: Some("latex"),
        description: "The format",
    }],
    reads: &EXPORT_READS,
    promise: &RENDERS,
    label: "The derivation in a format",
    runner: Some(run_export),
    checker: None,
    kinds: &[&kind::OUTCOME],
};

/// `modal.duplicate`: a copy of a statement, the user's from then on.
pub const DUPLICATE: Operation = Operation {
    name: "modal.duplicate",
    from: &[&["modal.sequent"]],
    to: "modal.sequent",
    class: Class::Copy,
    cost: Cost::Instant,
    parameters: &[],
    reads: &super::SIZES,
    promise: &EXACT,
    label: "A copy",
    runner: Some(run_duplicate),
    checker: None,
    kinds: &[&kind::SEQUENT],
};

/// Its operations.
static OPERATIONS: &[Operation] = &[
    DECIDE,
    COUNTERMODEL,
    EVALUATE,
    DERIVATION,
    CALCULUS,
    #[cfg(feature = "export")]
    DRAW,
    #[cfg(feature = "export")]
    EXPORT,
    DUPLICATE,
];

/// What a statement claims beside its sequent: the system.
#[derive(Deserialize)]
struct Claim {
    /// The system.
    system: System,
}

/// A statement as written: the sequent's document with its system and
/// how it was typed.
#[derive(Serialize)]
struct Statement<'a> {
    /// The sequent's document.
    #[serde(flatten)]
    sequent: &'a Sequent,
    /// The system it is claimed in.
    system: System,
    /// The sequent as typed.
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<&'a str>,
}

/// Writes a statement with the text it was typed as.
pub(super) fn typed_statement(
    sequent: &Sequent,
    system: System,
    text: Option<&str>,
) -> Result<String, Error> {
    written(&Statement {
        sequent,
        system,
        text,
    })
}

/// Reads a statement: its sequent and its system.
fn statement(value: &str, limits: &Limits) -> Result<(Sequent, System), Error> {
    let claim: Claim = object(value, "modal statement")?;
    Ok((document(value, limits)?, claim.system))
}

/// Returns the derivation a valid outcome holds, or the error that says
/// it has none.
fn derivation_of(outcome: &Outcome) -> Result<&crate::rules::Derivation, Error> {
    match &outcome.verdict {
        Verdict::Valid(Evidence::Derivation(derivation)) => Ok(derivation),
        _ => Err(Error::NoDerivation {
            evidence: "no proof: the sequent is not shown valid",
        }),
    }
}

/// A model checked against a statement, as `modal.evaluate` writes it:
/// the frame condition the model fails, or whether the sequent holds and
/// the values where it fails.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Evaluation {
    /// The system the model was checked in.
    system: System,
    /// The world asked about, where one was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    world: Option<u32>,
    /// The frame condition the model's arrows fail; then nothing else was
    /// checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    frame: Option<FrameFault>,
    /// Whether the sequent holds at the world asked about, or at every
    /// world.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    holds: Option<bool>,
    /// The world where the sequent fails.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    failing: Option<u32>,
    /// Each compound subformula's value at that world.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    values: Vec<Value>,
}

/// A frame condition a model fails, with the worlds that show it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FrameFault {
    /// The condition, by its name: `reflexive`.
    condition: String,
    /// The worlds that show it, in the order the condition's words name
    /// them.
    worlds: Vec<u32>,
}

/// A formula's value at a world.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Value {
    /// The formula, as text.
    formula: String,
    /// Whether it is true there.
    #[serde(rename = "true")]
    holds: bool,
    /// For a false `□A` or a true `◇A`, the world that shows it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    witness: Option<u32>,
}

/// The parameters of an evaluation.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct At {
    /// The world to check the sequent at; every world where absent.
    world: Option<u32>,
}

/// Checks `model` against `sequent` in `system`, at `world` or at every
/// world.
fn evaluate(
    sequent: &Sequent,
    system: System,
    model: &Model,
    world: Option<u32>,
    limits: &Limits,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Evaluation, Error> {
    let mut evaluation = Evaluation {
        system,
        world,
        frame: None,
        holds: None,
        failing: None,
        values: Vec::new(),
    };
    if let Some(w) = world {
        model.check_world(w)?;
    }
    if let Some(frame) = model.frame_fault(system, limits, &mut *stop)? {
        evaluation.frame = Some(FrameFault {
            condition: frame.condition.name().to_owned(),
            worlds: frame.worlds,
        });
        return Ok(evaluation);
    }
    let truth = model.truth(sequent, system, limits, &mut *stop)?;
    let failing = match world {
        Some(w) => (!truth.sequent_holds(w)).then_some(w),
        None => truth.failing(),
    };
    evaluation.holds = Some(failing.is_none());
    evaluation.failing = failing;
    if let Some(w) = failing {
        let formulas = sequent.formulas();
        evaluation.values = truth
            .at(w)
            .filter(|&(id, _)| {
                !matches!(
                    formulas.node(id),
                    modal::Node::Atom(_) | modal::Node::True | modal::Node::False
                )
            })
            .map(|(id, holds)| Value {
                formula: formulas.formula(id).to_string(),
                holds,
                witness: truth.witness(sequent, w, id),
            })
            .collect();
    }
    Ok(evaluation)
}

/// Returns the countermodel a not-valid outcome holds, or the error that
/// says it has none.
fn countermodel_of(outcome: &Outcome) -> Result<&Model, Error> {
    outcome
        .verdict
        .counterexample()
        .and_then(modal::Counterexample::kripke)
        .map(|countermodel| &countermodel.model)
        .ok_or_else(|| Error::InvalidOption {
            key: "inputs",
            message: "modal.countermodel: the outcome holds no countermodel".to_owned(),
        })
}

/// The parameter of a statement: the system.
static PARAMETER: Parameter = Parameter::new(
    "system",
    System::NAMES,
    None,
    "The modal system the sequent is claimed in, from K to S5.",
);

impl Suite for Modal {
    fn name(&self) -> &'static str {
        "modal"
    }

    fn label(&self) -> &'static str {
        "Modal"
    }

    fn parameter(&self) -> Option<&'static Parameter> {
        Some(&PARAMETER)
    }

    fn statement(&self, text: &str, system: &str, limits: &Limits) -> Result<String, Error> {
        let system: System = system.parse()?;
        let sequent = Sequent::parse_within(text, limits)?;
        typed_statement(&sequent, system, Some(text))
    }

    fn kinds(&self) -> &'static [Kind] {
        self.offered.kinds()
    }

    fn operations(&self) -> &'static [Operation] {
        self.offered.operations
    }

    fn read(&self, kind: &Kind, value: &str, limits: &Limits) -> Result<(), Error> {
        self.summary(kind, value, limits).map(drop)
    }

    fn summary(&self, kind: &Kind, value: &str, limits: &Limits) -> Result<String, Error> {
        self.offered.summary(kind, value, limits)
    }

    fn run(
        &self,
        call: &Call<'_>,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<Produced, Error> {
        self.offered.run(call, stop)
    }

    fn check(
        &self,
        call: &Call<'_>,
        output: &str,
        ask: &mut Ask<'_>,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<Check, Error> {
        self.offered.check(call, output, ask, stop)
    }
}

/// Reads a statement and writes its sequent.
fn read_statement(value: &str, limits: &Limits) -> Result<String, Error> {
    Ok(statement(value, limits)?.0.to_string())
}

/// Reads an outcome and says its verdict.
fn read_outcome(value: &str, limits: &Limits) -> Result<String, Error> {
    let outcome: Outcome = document(value, limits)?;
    Ok(match outcome.verdict {
        Verdict::Valid(_) => "Valid".to_owned(),
        Verdict::NotValid(_) => "Not valid".to_owned(),
        _ => "Not decided".to_owned(),
    })
}

/// Reads a Kripke model and says how many worlds it has.
fn read_model(value: &str, limits: &Limits) -> Result<String, Error> {
    let model: Model = document(value, limits)?;
    Ok(match model.worlds.len() {
        1 => "A model of 1 world".to_owned(),
        worlds => format!("A model of {worlds} worlds"),
    })
}

/// Reads an evaluation and says what it found.
fn read_evaluation(value: &str, _: &Limits) -> Result<String, Error> {
    let evaluation: Evaluation = object(value, "modal evaluation")?;
    Ok(match (evaluation.frame, evaluation.failing) {
        (Some(frame), _) => {
            format!("No model of {}: not {}", evaluation.system, frame.condition)
        }
        (None, Some(w)) => format!("Fails at world {w}"),
        (None, None) => "Holds".to_owned(),
    })
}

/// Runs [`DECIDE`].
fn run_decide(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let (sequent, system) = statement(call.input(0), limits)?;
    let options = modal::Options::new(system);
    let outcome = modal::decide_within(&sequent, &options, limits, stop)?;
    let limit = match &outcome.verdict {
        Verdict::Unknown(reason) => Some(Limit::from(reason)),
        _ => None,
    };
    Ok(Produced {
        value: written(&outcome)?,
        limit,
    })
}

/// Runs [`DERIVATION`].
fn run_derivation(call: &Call<'_>, _: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let outcome: Outcome = document(call.input(0), &call.settings.limits)?;
    Ok(Produced::done(written(derivation_of(&outcome)?)?))
}

/// Runs [`COUNTERMODEL`].
fn run_countermodel(
    call: &Call<'_>,
    _: &mut dyn FnMut(Progress) -> bool,
) -> Result<Produced, Error> {
    let outcome: Outcome = document(call.input(0), &call.settings.limits)?;
    Ok(Produced::done(written(countermodel_of(&outcome)?)?))
}

/// Runs [`EVALUATE`].
fn run_evaluate(
    call: &Call<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let (sequent, system) = statement(call.input(0), limits)?;
    let model: Model = document(call.input(1), limits)?;
    let at: At = parameters(call)?;
    Ok(Produced::done(written(&evaluate(
        &sequent, system, &model, at.world, limits, stop,
    )?)?))
}

/// Runs [`CALCULUS`].
fn run_calculus(call: &Call<'_>, _: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let (_, system) = statement(call.input(0), limits)?;
    Ok(Produced::done(written(&modal::calculus(system, limits)?)?))
}

/// Runs [`EXPORT`].
#[cfg(feature = "export")]
fn run_export(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let settings = call.settings;
    let limits = &settings.limits;
    let outcome: Outcome = document(call.input(0), limits)?;
    let derivation = derivation_of(&outcome)?;
    let calculus = modal::calculus(outcome.system, limits)?;
    let drawing = crate::rules::Drawing::new(&calculus, derivation, limits)?;
    let p: super::shared::Format = parameters(call)?;
    let format = p.format.unwrap_or_else(|| "latex".to_owned());
    let styles = &settings.export;
    let mut text = String::new();
    match format.as_str() {
        "latex" => {
            crate::export::latex::write(&drawing, &styles.latex, &mut text, &mut *stop)?;
        }
        "typst" => {
            crate::export::typst::write(&drawing, &styles.typst, &mut text, &mut *stop)?;
        }
        other => {
            return Err(Error::UnknownName {
                what: "format",
                name: other.into(),
                known: super::shared::DRAWN_FORMATS,
            });
        }
    }
    Ok(Produced::done(written(&Text { format, text })?))
}

/// Runs [`DRAW`].
#[cfg(feature = "export")]
fn run_draw(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let settings = call.settings;
    let limits = &settings.limits;
    let outcome: Outcome = document(call.input(0), limits)?;
    let style = &settings.export.svg;
    let svg = match outcome
        .verdict
        .counterexample()
        .and_then(modal::Counterexample::kripke)
    {
        Some(countermodel) => {
            crate::export::svg::modal_countermodel(countermodel, style, limits, stop)?
        }
        _ => {
            let derivation = derivation_of(&outcome)?;
            let calculus = modal::calculus(outcome.system, limits)?;
            let drawing = crate::rules::Drawing::new(&calculus, derivation, limits)?;
            let mut svg = String::new();
            crate::export::svg::write(&drawing, style, &mut svg, &mut *stop)?;
            svg
        }
    };
    Ok(Produced::done(written(&super::shared::Drawing { svg })?))
}

/// Runs [`DUPLICATE`]: the input as it was given.
fn run_duplicate(call: &Call<'_>, _: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    statement(call.input(0), &call.settings.limits)?;
    Ok(Produced::done(call.input(0).to_owned()))
}

/// Checks [`DECIDE`]'s output: an outcome of the input, its evidence
/// checked.
fn check_decides(
    call: &Call<'_>,
    output: &str,
    _: &mut Ask<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let promise = call.operation.promise;
    let limits = &call.settings.limits;
    let outcome: Outcome = document(output, limits)?;
    // The evidence is held to the input first: an outcome of another
    // sequent or system says nothing of it, and a workspace file can claim
    // any output.
    let (input, system) = statement(call.input(0), limits)?;
    let sequent = Part {
        name: "sequent".to_owned(),
        status: if outcome.system == system && outcome.sequent.to_string() == input.to_string() {
            Status::Held
        } else {
            Status::Failed
        },
        verdict: None,
    };
    let parts = match &outcome.verdict {
        Verdict::Unknown(_) => return Ok(Check::whole(promise, Status::None)),
        Verdict::NotValid(None) if sequent.status == Status::Held => {
            return Ok(Check::whole(promise, Status::Recorded));
        }
        Verdict::NotValid(None) => vec![sequent],
        _ => vec![sequent, checked("evidence", outcome.check(limits, stop))?],
    };
    Ok(Check::of(promise, parts))
}

/// Checks [`DERIVATION`]'s output: a derivation in the system's
/// calculus.
fn check_proves(
    call: &Call<'_>,
    output: &str,
    _: &mut Ask<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let promise = call.operation.promise;
    let limits = &call.settings.limits;
    let outcome: Outcome = document(call.input(0), limits)?;
    let derivation: crate::rules::Derivation = document(output, limits)?;
    let calculus = modal::calculus(outcome.system, limits)?;
    let part = checked("derivation", derivation.check(&calculus, limits, stop))?;
    Ok(Check::whole(promise, part.status))
}
