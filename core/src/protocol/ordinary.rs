// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The ordinary suite: a sequent decided in classical, intuitionistic or
//! minimal logic, a proof step by step, its translations, interpolants,
//! normal forms and resolution, and its renderings. Each operation is a
//! constant of this module, which [`Ordinary::only`] offers alone.

use serde::{Deserialize, Serialize};

use super::promises::{
    DECIDES, EQUISATISFIABLE, EQUIVALENT, EQUIVALID, EXACT, INTERPOLATES, PROVES, RENDERS,
    SAME_VERDICT,
};
use super::shared::{Term, Text};
use super::{
    Ask, Call, Check, Class, Cost, Kind, Limit, Offered, Operation, Parameter, Part, Produced,
    Status, Suite, Verdict, document, object, parameters, part, same_verdict, takes, verdict_of,
    written,
};
use crate::ordinary::interpolant::{self, Partition};
use crate::ordinary::{
    self, Counterexample, Derivation, Interactive, Logic, Method, Outcome, Sequent, Translation,
    negative, normal, resolution,
};
use crate::{Error, ErrorKind, Limits, Progress, Refusal};

/// The ordinary suite, with every operation in
/// [`Registry::all`](super::Registry::all), or with some
/// ([`Ordinary::only`]).
#[derive(Debug)]
pub struct Ordinary {
    /// The operations it offers.
    offered: Offered,
}

impl Ordinary {
    /// Returns the ordinary suite offering `operations` alone, constants of
    /// this module ([`DECIDE`], [`START`], …), and the kinds they take and
    /// make. A [`Registry`](super::Registry) of it runs and reads only
    /// those, and a program that names no other operation links only their
    /// code. A check that asks for another operation ([`TRANSLATE`]'s asks
    /// for [`DECIDE`]) needs that one in the registry too.
    ///
    /// # Panics
    ///
    /// Where an operation is not one of this suite's.
    pub const fn only(operations: &'static [Operation]) -> Self {
        Self {
            offered: Offered::only("ordinary", operations),
        }
    }
}

/// The ordinary suite with every operation.
pub(super) static ORDINARY: Ordinary = Ordinary {
    offered: Offered::every(OPERATIONS, KINDS),
};

/// Its kinds, each with its reader.
mod kind {
    use super::super::{Kind, Role};

    /// A statement.
    pub(super) const SEQUENT: Kind = Kind {
        name: "ordinary.sequent",
        role: Role::Statement,
        form: "ordinary_statement",
        level: Some(8),
        stored: true,
        label: "A sequent of ordinary logic, claimed in classical, intuitionistic or minimal logic",
        reader: Some(super::read_statement),
    };

    /// A session.
    pub(super) const SESSION: Kind = Kind {
        name: "ordinary.session",
        role: Role::Work,
        form: "ordinary_session",
        level: Some(8),
        stored: true,
        label: "A proof of ordinary logic in progress, in LK or LJ",
        reader: Some(super::read_session),
    };

    /// An outcome.
    pub(super) const OUTCOME: Kind = Kind {
        name: "ordinary.outcome",
        role: Role::Evidence,
        form: "ordinary_outcome",
        level: Some(12),
        stored: true,
        label: "A sequent decided: its verdict with a derivation or a countermodel",
        reader: Some(super::read_outcome),
    };

    /// A derivation.
    pub(super) const DERIVATION: Kind = Kind {
        name: "ordinary.derivation",
        role: Role::Evidence,
        form: "ordinary_derivation",
        level: Some(8),
        stored: true,
        label: "A derivation of LK or LJ",
        reader: Some(super::read_derivation),
    };

    /// An interpolant.
    pub(super) const INTERPOLANT: Kind = Kind {
        name: "ordinary.interpolant",
        role: Role::Evidence,
        form: "interpolant",
        level: None,
        stored: true,
        label: "A Craig interpolant with its two halves",
        reader: Some(super::read_interpolant),
    };

    /// A resolution's document.
    pub(super) const RESOLUTION: Kind = Kind {
        name: "ordinary.resolution",
        role: Role::Evidence,
        form: "clause_resolution",
        level: Some(22),
        stored: true,
        label: "The clauses of a sequent's negation decided: a refutation by resolution or a model",
        reader: Some(super::read_resolution),
    };

    /// Herbrand's theorem's document.
    #[cfg(feature = "sat")]
    pub(super) const INSTANCES: Kind = Kind {
        name: "ordinary.instances",
        role: Role::Evidence,
        form: "herbrand",
        level: Some(28),
        stored: true,
        label: "Ground instances of a sequent's clauses that have no model, with the derivation they give",
        reader: Some(super::read_instances),
    };
}

/// Its kinds.
static KINDS: &[Kind] = &[
    kind::SEQUENT,
    kind::SESSION,
    kind::OUTCOME,
    kind::DERIVATION,
    kind::INTERPOLANT,
    kind::RESOLUTION,
    #[cfg(feature = "sat")]
    kind::INSTANCES,
];

/// The parameters of a decision.
static DECIDE_PARAMETERS: [Parameter; 2] = [
    Parameter {
        name: "method",
        values: &[
            "embedding",
            "ljt",
            "sat",
            "table",
            "tableau",
            "connection",
            "grounding",
            "models",
        ],
        default: None,
        description: "How to decide; left out, the logic's default",
    },
    Parameter {
        name: "translation",
        values: &["affine", "cbn", "cbv", "01"],
        default: None,
        description: "The embedding into linear logic, for the method `embedding`; left out, the logic's default",
    },
];

/// The settings keys a draw reads.
#[cfg(feature = "export")]
static DRAW_READS: [&str; 7] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.derivation_bytes",
    "limits.work",
    "view",
    "export.svg",
];

/// The settings keys an export reads.
static EXPORT_READS: [&str; 9] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.derivation_bytes",
    "limits.work",
    "view",
    "export.text",
    "export.latex",
    "export.typst",
];

/// The settings keys a certificate reads.
#[cfg(feature = "rocq")]
static CERTIFICATE_READS: [&str; 7] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.derivation_bytes",
    "limits.work",
    "view",
    "export.rocq",
];

/// The settings keys a lambda-term reads.
static TERM_READS: [&str; 7] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.derivation_bytes",
    "limits.work",
    "view",
    "lambda",
];

/// The settings keys a normal form reads: the readers' sizes and the
/// rewriting's bounds.
static NORMAL_READS: [&str; 5] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.work",
    "limits.form_occurrences",
];

/// Returns the operation of a normal form.
const fn normal_form(
    name: &'static str,
    promise: &'static super::Promise,
    label: &'static str,
) -> Operation {
    Operation {
        name,
        from: &[&["ordinary.sequent"]],
        to: "ordinary.sequent",
        class: Class::Derived,
        cost: Cost::Instant,
        parameters: &[],
        reads: &NORMAL_READS,
        promise,
        label,
        runner: Some(run_normal),
        checker: Some(check_normal),
        kinds: &[&kind::SEQUENT],
    }
}

/// Returns the normal form an operation's name makes.
fn form_of(operation: &str) -> Option<normal::Form> {
    Some(match operation {
        "ordinary.nnf" => normal::Form::Nnf,
        "ordinary.cnf" => normal::Form::Cnf,
        "ordinary.dnf" => normal::Form::Dnf,
        "ordinary.tseitin" => normal::Form::Tseitin,
        "ordinary.plaisted_greenbaum" => normal::Form::PlaistedGreenbaum,
        "ordinary.prenex" => normal::Form::Prenex,
        "ordinary.miniscope" => normal::Form::Miniscope,
        "ordinary.skolem" => normal::Form::Skolem,
        "ordinary.herbrand" => normal::Form::Herbrand,
        "ordinary.clausal" => normal::Form::Clausal,
        _ => return None,
    })
}

/// Reads a statement of classical logic, which a normal form takes.
fn classical(value: &str, limits: &Limits) -> Result<Sequent, Error> {
    let (sequent, logic) = statement(value, limits)?;
    if logic != Logic::Classical {
        return Err(Error::InvalidOption {
            key: "logic",
            message: "a normal form is made of a sequent of classical logic".to_owned(),
        });
    }
    Ok(sequent)
}

/// The parameters of a resolution.
static RESOLVE_PARAMETERS: [Parameter; 4] = [
    Parameter {
        name: "method",
        values: &["saturation", "dpll"],
        default: Some("saturation"),
        description: "How to search: saturation by resolution, or DPLL with its steps",
    },
    Parameter {
        name: "form",
        values: &["cnf", "tseitin", "plaisted-greenbaum"],
        default: Some("cnf"),
        description: "How the sequent's negation becomes clauses",
    },
    Parameter {
        name: "clauses",
        values: &[],
        default: Some("2000"),
        description: "The most clauses saturation keeps, or null",
    },
    Parameter {
        name: "steps",
        values: &[],
        default: Some("100000"),
        description: "The most steps, resolvents made or steps of DPLL, or null",
    },
];

/// The settings keys a resolution reads: a normal form's, and the
/// searches' that check its promise.
static RESOLVE_READS: [&str; 12] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.work",
    "limits.form_occurrences",
    "limits.derivation_bytes",
    "limits.recursion_depth",
    "linear.search",
    "ordinary.path_length",
    "ordinary.restricted_backtracking",
    "ordinary.model_size",
    "ordinary.model_worlds",
];

/// The settings keys a decision of ordinary logic reads: a search's, and
/// the bounds of the methods that deepen. The method and the translation
/// are the call's parameters, never the settings'.
static DECIDE_READS: [&str; 12] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.derivation_bytes",
    "limits.work",
    "limits.recursion_depth",
    "limits.table_atoms",
    "linear.search",
    "ordinary.path_length",
    "ordinary.restricted_backtracking",
    "ordinary.model_size",
    "ordinary.model_worlds",
];

/// Returns the options a run decides in `logic` by: the settings' bounds
/// and the linear suite's [`search`](crate::settings::Linear::search) for the embedding,
/// without a method or a translation, which are the call's parameters.
fn deciding(settings: &crate::Settings, logic: Logic) -> ordinary::Options {
    settings
        .ordinary_options(logic)
        .with_translation(None)
        .with_method(None)
}

/// The settings keys Herbrand's theorem reads: the clausal form's, the
/// instances' and the derivation's bounds.
#[cfg(feature = "sat")]
static INSTANCES_READS: [&str; 5] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.work",
    "limits.form_occurrences",
];

/// The settings keys a session's derivation reads.
static FINISH_READS: [&str; 5] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.derivation_bytes",
    "limits.work",
];

/// `ordinary.decide`: a sequent decided in its logic, with a derivation or
/// a countermodel.
pub const DECIDE: Operation = Operation {
    name: "ordinary.decide",
    from: &[&["ordinary.sequent"]],
    to: "ordinary.outcome",
    class: Class::Derived,
    cost: Cost::Search,
    parameters: &DECIDE_PARAMETERS,
    reads: &DECIDE_READS,
    promise: &DECIDES,
    label: "A decision",
    runner: Some(run_decide),
    checker: Some(check_decides),
    kinds: &[&kind::SEQUENT, &kind::OUTCOME],
};

/// `ordinary.start`: a proof step by step of a sequent, in LK or LJ.
pub const START: Operation = Operation {
    name: "ordinary.start",
    from: &[&["ordinary.sequent"]],
    to: "ordinary.session",
    class: Class::Work,
    cost: Cost::Instant,
    parameters: &[],
    reads: &super::START,
    promise: &EXACT,
    label: "A proof step by step",
    runner: Some(run_start),
    checker: None,
    kinds: &[&kind::SEQUENT, &kind::SESSION],
};

/// `ordinary.goal`: a session's goal as a sequent of its own.
pub const GOAL: Operation = Operation {
    name: "ordinary.goal",
    from: &[&["ordinary.session"]],
    to: "ordinary.sequent",
    class: Class::Copy,
    cost: Cost::Instant,
    parameters: &[Parameter {
        name: "goal",
        values: &[],
        default: None,
        description: "The goal, by its number in the session",
    }],
    reads: &super::SIZES,
    promise: &EXACT,
    label: "A goal opened on its own",
    runner: Some(run_goal),
    checker: None,
    kinds: &[&kind::SESSION, &kind::SEQUENT],
};

/// `ordinary.derivation`: a finished session's or a valid outcome's
/// derivation.
pub const DERIVATION: Operation = Operation {
    name: "ordinary.derivation",
    from: &[&["ordinary.session", "ordinary.outcome"]],
    to: "ordinary.derivation",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &FINISH_READS,
    promise: &PROVES,
    label: "The derivation",
    runner: Some(run_derivation),
    checker: Some(check_derivation),
    kinds: &[&kind::SESSION, &kind::OUTCOME, &kind::DERIVATION],
};

/// `ordinary.translate`: a classical sequent's negative translation.
pub const TRANSLATE: Operation = Operation {
    name: "ordinary.translate",
    from: &[&["ordinary.sequent"]],
    to: "ordinary.sequent",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[
        Parameter {
            name: "translation",
            values: &["kolmogorov", "godel-gentzen", "kuroda", "glivenko"],
            default: Some("kolmogorov"),
            description: "The negative translation",
        },
        Parameter {
            name: "target",
            values: &["intuitionistic", "minimal"],
            default: None,
            description: "The logic the translation is claimed in; left out, the strongest result the translation gives",
        },
    ],
    reads: &super::SIZES,
    promise: &SAME_VERDICT,
    label: "A negative translation",
    runner: Some(run_translate),
    checker: Some(check_translation),
    kinds: &[&kind::SEQUENT],
};

/// `ordinary.interpolate`: a valid sequent's Craig interpolant.
pub const INTERPOLATE: Operation = Operation {
    name: "ordinary.interpolate",
    from: &[&["ordinary.sequent"]],
    to: "ordinary.interpolant",
    class: Class::Derived,
    cost: Cost::Search,
    parameters: &[
        Parameter {
            name: "partition",
            values: &[],
            default: None,
            description: "The first part, `{\"left\": [positions], \"right\": [positions]}`; left out, every formula left of ⊢",
        },
        Parameter {
            name: "method",
            values: &["embedding", "ljt", "sat"],
            default: None,
            description: "How to decide the sequent; left out, the SAT solver, then the embedding for a derivation",
        },
    ],
    reads: &DECIDE_READS,
    promise: &INTERPOLATES,
    label: "A Craig interpolant",
    runner: Some(run_interpolate),
    checker: Some(check_interpolant),
    kinds: &[&kind::SEQUENT, &kind::INTERPOLANT],
};

/// `ordinary.half`: one half of an interpolant, as a sequent.
pub const HALF: Operation = Operation {
    name: "ordinary.half",
    from: &[&["ordinary.interpolant"]],
    to: "ordinary.sequent",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[Parameter {
        name: "which",
        values: &["first", "second"],
        default: Some("first"),
        description: "The half: the first part with the interpolant right of ⊢, or the interpolant with the second part",
    }],
    reads: &super::SIZES,
    promise: &EXACT,
    label: "A part of an interpolant",
    runner: Some(run_half),
    checker: None,
    kinds: &[&kind::INTERPOLANT, &kind::SEQUENT],
};

/// `ordinary.embed`: a sequent's embedding into linear logic.
pub const EMBED: Operation = Operation {
    name: "ordinary.embed",
    from: &[&["ordinary.sequent"]],
    to: "linear.sequent",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[Parameter {
        name: "translation",
        values: &["affine", "cbn", "cbv", "01"],
        default: None,
        description: "The embedding; left out, the logic's default",
    }],
    reads: &super::SIZES,
    promise: &SAME_VERDICT,
    label: "The embedding into linear logic",
    runner: Some(run_embed),
    checker: Some(check_embedding),
    kinds: &[&kind::SEQUENT],
};

/// `ordinary.nnf`: a classical sequent's negation normal form.
pub const NNF: Operation = normal_form("ordinary.nnf", &EQUIVALENT, "Negation normal form");

/// `ordinary.cnf`: a classical sequent's conjunctive normal form.
pub const CNF: Operation = normal_form("ordinary.cnf", &EQUIVALENT, "Conjunctive normal form");

/// `ordinary.dnf`: a classical sequent's disjunctive normal form.
pub const DNF: Operation = normal_form("ordinary.dnf", &EQUIVALENT, "Disjunctive normal form");

/// `ordinary.tseitin`: a classical sequent's Tseitin's clauses.
pub const TSEITIN: Operation =
    normal_form("ordinary.tseitin", &EQUISATISFIABLE, "Tseitin's clauses");

/// `ordinary.plaisted_greenbaum`: a classical sequent's Plaisted and Greenbaum's clauses.
pub const PLAISTED_GREENBAUM: Operation = normal_form(
    "ordinary.plaisted_greenbaum",
    &EQUISATISFIABLE,
    "Plaisted and Greenbaum's clauses",
);

/// `ordinary.prenex`: a classical sequent's prenex normal form.
pub const PRENEX: Operation = normal_form("ordinary.prenex", &EQUIVALENT, "Prenex normal form");

/// `ordinary.miniscope`: a classical sequent's miniscope form.
pub const MINISCOPE: Operation = normal_form("ordinary.miniscope", &EQUIVALENT, "Miniscope form");

/// `ordinary.skolem`: a classical sequent's Skolem normal form.
pub const SKOLEM: Operation =
    normal_form("ordinary.skolem", &EQUISATISFIABLE, "Skolem normal form");

/// `ordinary.herbrand`: a classical sequent's Herbrand normal form.
pub const HERBRAND: Operation =
    normal_form("ordinary.herbrand", &EQUIVALID, "Herbrand normal form");

/// `ordinary.clausal`: a classical sequent's clausal normal form.
pub const CLAUSAL: Operation =
    normal_form("ordinary.clausal", &EQUISATISFIABLE, "Clausal normal form");

/// `ordinary.resolve`: a sequent's negation as clauses, decided by
/// resolution.
pub const RESOLVE: Operation = Operation {
    name: "ordinary.resolve",
    from: &[&["ordinary.sequent"]],
    to: "ordinary.resolution",
    class: Class::Derived,
    cost: Cost::Search,
    parameters: &RESOLVE_PARAMETERS,
    reads: &RESOLVE_READS,
    promise: &DECIDES,
    label: "A refutation by resolution",
    runner: Some(run_resolve),
    checker: Some(check_resolution),
    kinds: &[&kind::SEQUENT, &kind::RESOLUTION],
};

/// `ordinary.instances`: ground instances of a sequent's clauses by
/// Herbrand's theorem. Needs the cargo feature `sat` (on by default).
#[cfg(feature = "sat")]
pub const INSTANCES: Operation = Operation {
    name: "ordinary.instances",
    from: &[&["ordinary.sequent"]],
    to: "ordinary.instances",
    class: Class::Derived,
    cost: Cost::Search,
    parameters: &[Parameter {
        name: "depth",
        values: &[],
        default: Some("3"),
        description: "The deepest term put for a variable, a constant being of depth 0, or null",
    }],
    reads: &INSTANCES_READS,
    promise: &DECIDES,
    label: "Herbrand's theorem: ground instances",
    runner: Some(run_instances),
    checker: Some(check_instances),
    kinds: &[&kind::SEQUENT, &kind::INSTANCES],
};

/// `ordinary.term`: a derivation read as a lambda-term.
pub const TERM: Operation = Operation {
    name: "ordinary.term",
    from: &[&["ordinary.session", "ordinary.derivation"]],
    to: "term",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &TERM_READS,
    promise: &RENDERS,
    label: "The lambda-term",
    runner: Some(run_term),
    checker: None,
    kinds: &[&kind::SESSION, &kind::DERIVATION],
};

/// `ordinary.draw`: a derivation, a session or a countermodel drawn. Needs
/// the cargo feature `export` (on by default).
#[cfg(feature = "export")]
pub const DRAW: Operation = Operation {
    name: "ordinary.draw",
    from: &[&[
        "ordinary.session",
        "ordinary.derivation",
        "ordinary.outcome",
    ]],
    to: "drawing",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &DRAW_READS,
    promise: &RENDERS,
    label: "A drawing",
    runner: Some(run_draw),
    checker: None,
    kinds: &[&kind::SESSION, &kind::DERIVATION, &kind::OUTCOME],
};

/// `ordinary.export`: a derivation, a session or a countermodel as text,
/// LaTeX or Typst.
pub const EXPORT: Operation = Operation {
    name: "ordinary.export",
    from: &[&[
        "ordinary.session",
        "ordinary.derivation",
        "ordinary.outcome",
    ]],
    to: "text",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[Parameter {
        name: "format",
        values: &["text", "latex", "typst"],
        default: Some("text"),
        description: "The format",
    }],
    reads: &EXPORT_READS,
    promise: &RENDERS,
    label: "An export",
    runner: Some(run_export),
    checker: None,
    kinds: &[&kind::SESSION, &kind::DERIVATION, &kind::OUTCOME],
};

/// `ordinary.certificate`: a derivation's or a countermodel's Rocq
/// certificate. Needs the cargo feature `rocq` (on by default).
#[cfg(feature = "rocq")]
pub const CERTIFICATE: Operation = Operation {
    name: "ordinary.certificate",
    from: &[&["ordinary.derivation", "ordinary.outcome"]],
    to: "certificate",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &CERTIFICATE_READS,
    promise: &super::promises::CERTIFIES,
    label: "A Rocq certificate",
    runner: Some(run_certificate),
    checker: Some(super::certifies),
    kinds: &[&kind::DERIVATION, &kind::OUTCOME],
};

/// `ordinary.duplicate`: a copy of a statement, the user's from then on.
pub const DUPLICATE: Operation = Operation {
    name: "ordinary.duplicate",
    from: &[&["ordinary.sequent"]],
    to: "ordinary.sequent",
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
    START,
    GOAL,
    DERIVATION,
    TRANSLATE,
    INTERPOLATE,
    HALF,
    EMBED,
    NNF,
    CNF,
    DNF,
    TSEITIN,
    PLAISTED_GREENBAUM,
    PRENEX,
    MINISCOPE,
    SKOLEM,
    HERBRAND,
    CLAUSAL,
    RESOLVE,
    #[cfg(feature = "sat")]
    INSTANCES,
    TERM,
    #[cfg(feature = "export")]
    DRAW,
    EXPORT,
    #[cfg(feature = "rocq")]
    CERTIFICATE,
    DUPLICATE,
];

/// The keys a statement adds to its sequent's document.
#[derive(Deserialize)]
struct Claim {
    /// The logic.
    logic: Logic,
}

/// A statement as written: the sequent's document with its logic and how
/// it was typed.
#[derive(Serialize)]
struct Statement<'a> {
    /// The sequent's document.
    #[serde(flatten)]
    sequent: &'a Sequent,
    /// The logic it is claimed in.
    logic: Logic,
    /// The sequent as typed.
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<&'a str>,
}

/// Reads a statement: its sequent and its logic.
pub(super) fn statement(value: &str, limits: &Limits) -> Result<(Sequent, Logic), Error> {
    let claim: Claim = object(value, "ordinary statement")?;
    Ok((document(value, limits)?, claim.logic))
}

/// Writes a statement.
pub(crate) fn write_statement(sequent: &Sequent, logic: Logic) -> Result<String, Error> {
    typed_statement(sequent, logic, None)
}

/// Writes a statement with the text it was typed as.
pub(super) fn typed_statement(
    sequent: &Sequent,
    logic: Logic,
    text: Option<&str>,
) -> Result<String, Error> {
    written(&Statement {
        sequent,
        logic,
        text,
    })
}

/// An interpolant's value.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Interpolated {
    /// The logic.
    logic: Logic,
    /// The partition: the first part.
    partition: Partition,
    /// The sequent's outcome, as `ordinary.decide` writes one.
    outcome: serde_json::Value,
    /// The interpolant, where the sequent is valid and one was found.
    interpolant: Option<Found>,
}

/// An interpolant found.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Found {
    /// The formula, as typed.
    formula: String,
    /// The first half, `Γ₁ ⊢ Δ₁, I`, as a statement.
    first: serde_json::Value,
    /// The second half, `I, Γ₂ ⊢ Δ₂`, as a statement.
    second: serde_json::Value,
}

/// Which input a value is, where an operation takes several kinds.
#[derive(Deserialize)]
struct Probe {
    /// An outcome's verdict.
    verdict: Option<serde::de::IgnoredAny>,
    /// A session's history.
    history: Option<serde::de::IgnoredAny>,
}

/// What an input of several kinds is.
enum Input {
    /// A session.
    Session(Box<Interactive>),
    /// An outcome.
    Outcome(Box<Outcome>),
    /// A derivation.
    Derivation(Box<Derivation>),
}

/// Reads the first input of `call`, which may be a session, an outcome or
/// a derivation, refusing a kind the operation does not take.
fn input(call: &Call<'_>, limits: &Limits) -> Result<Input, Error> {
    let value = call.input(0);
    let probe: Probe = object(value, "ordinary value")?;
    Ok(if probe.verdict.is_some() {
        takes(call, "ordinary.outcome")?;
        Input::Outcome(Box::new(document(value, limits)?))
    } else if probe.history.is_some() {
        takes(call, "ordinary.session")?;
        Input::Session(Box::new(document(value, limits)?))
    } else {
        takes(call, "ordinary.derivation")?;
        Input::Derivation(Box::new(document(value, limits)?))
    })
}

/// Returns the derivation an input holds: a session's, finished or not
/// as `finished` asks, or a valid outcome's.
fn derivation_of(
    input: Input,
    finished: bool,
    call: &Call<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Derivation, Error> {
    let settings = call.settings;
    match input {
        Input::Session(session) if finished => session.finished(&settings.limits, stop),
        Input::Session(session) => {
            session.derivation_within(&settings.view, &settings.limits, stop)
        }
        Input::Outcome(outcome) => match &outcome.verdict {
            ordinary::Verdict::Valid(evidence) => evidence.derivation().cloned(),
            _ => Err(Error::NoDerivation {
                evidence: "no proof: the sequent is not shown valid",
            }),
        },
        Input::Derivation(derivation) => Ok(*derivation),
    }
}

/// Refuses a derivation whose drawing is estimated past
/// `limits.derivation_bytes` with [`Refusal::Output`]: a decided
/// outcome's derivation is built within the memory bound whatever its
/// drawn size, which only that bound holds.
fn drawable(derivation: &Derivation, limits: &Limits) -> Result<(), Error> {
    let Some(limit) = limits.derivation_bytes else {
        return Ok(());
    };
    let drawn = derivation.drawn_bytes();
    if drawn > limit {
        return Err(Error::Refused(Refusal::Output {
            what: "derivation",
            estimate_bytes: drawn,
            limit_bytes: limit,
            least_bytes: None,
        }));
    }
    Ok(())
}

impl From<&resolution::Bound> for Limit {
    /// Returns the limit a resolution's bound names: `clause_limit` or
    /// `step_limit`, which no settings key lifts (they are parameters of
    /// the call), else `stopped`.
    fn from(bound: &resolution::Bound) -> Self {
        Self::new(
            match bound {
                resolution::Bound::Clauses { .. } => "clause_limit",
                resolution::Bound::Steps { .. } => "step_limit",
                _ => "stopped",
            },
            None,
        )
    }
}

/// Returns the bound that ended a decision, where one did.
fn limit_of(outcome: &Outcome) -> Option<Limit> {
    match &outcome.verdict {
        ordinary::Verdict::Unknown(reason) => Some(Limit::from(reason)),
        _ => None,
    }
}

/// The parameters of a decision.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Decide {
    /// The method.
    method: Option<Method>,
    /// The embedding.
    translation: Option<Translation>,
}

/// The parameters of opening a goal.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Goal {
    /// The goal's number.
    goal: u32,
}

/// The parameters of an interpolant.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Interpolate {
    /// The first part.
    partition: Option<Partition>,
    /// The method.
    method: Option<Method>,
}

/// The parameters of taking a half.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Half {
    /// `second` for the second half.
    which: Option<String>,
}

/// The parameters of an embedding.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Embed {
    /// The embedding.
    translation: Option<Translation>,
}

/// Returns a check's part for a check's error: open where a bound or the
/// stop ended it, failed where it found a fault; any other error is
/// returned.
pub(super) fn checked(name: &'static str, result: Result<(), Error>) -> Result<Part, Error> {
    let status = match result {
        Ok(()) => Status::Held,
        Err(error) => match error.kind() {
            ErrorKind::Invalid | ErrorKind::Defect => Status::Failed,
            ErrorKind::Limit | ErrorKind::Stopped => Status::Open,
            _ => return Err(error),
        },
    };
    Ok(Part {
        name: name.to_owned(),
        status,
        verdict: None,
    })
}

/// The keys every ordinary outcome writes, and the clausal proof's.
#[derive(Deserialize)]
struct OutcomeKeys {
    /// The verdict's name.
    verdict: String,
    /// The logic decided, which a linear outcome lacks.
    #[expect(dead_code, reason = "read to refuse a value that has no logic")]
    logic: Logic,
    /// The proof's counts, for a valid sequent by the SAT solver.
    clausal_proof: Option<serde::de::IgnoredAny>,
}

/// Returns the verdict of an ordinary outcome, read by its reader; an
/// outcome valid by a clausal proof, which has no reader (its counts hold
/// no proof), by its keys alone.
fn outcome_verdict(value: &str, limits: &Limits) -> Result<Verdict, Error> {
    let keys: OutcomeKeys = object(value, "ordinary outcome")?;
    if keys.clausal_proof.is_some() && keys.verdict == "valid" {
        return Ok(Verdict::Valid);
    }
    document::<Outcome>(value, limits)?;
    verdict_of(value)
}

/// Returns a formula's text, as an interpolant's is written.
fn text_of(sequent: &Sequent, id: ordinary::NodeId) -> String {
    sequent.formulas().formula(id).to_string()
}

/// Reads an interpolant's value: where it holds one, its halves are
/// statements of its logic, the first with the formula last right of ⊢
/// and the second with it first left of ⊢.
fn interpolated(value: &str, limits: &Limits) -> Result<Interpolated, Error> {
    let read: Interpolated = object(value, "interpolant")?;
    if let Some(found) = &read.interpolant {
        let fault = |message: &str| Error::Json {
            form: "interpolant",
            message: message.to_owned(),
        };
        let (first, first_logic) = statement(&written(&found.first)?, limits)?;
        let (second, second_logic) = statement(&written(&found.second)?, limits)?;
        if first_logic != read.logic || second_logic != read.logic {
            return Err(fault("its halves are claimed in another logic"));
        }
        let (Some(&last), Some(&head)) = (first.right().last(), second.left().first()) else {
            return Err(fault("a half lacks the interpolant"));
        };
        if text_of(&first, last) != found.formula || text_of(&second, head) != found.formula {
            return Err(fault(
                "its halves hold another formula than the interpolant",
            ));
        }
    }
    Ok(read)
}

/// Returns the texts of the formulas at `ids` in `sequent`, sorted: a part
/// compared as a multiset.
fn texts(sequent: &Sequent, ids: impl IntoIterator<Item = ordinary::NodeId>) -> Vec<String> {
    let mut texts: Vec<String> = ids.into_iter().map(|id| text_of(sequent, id)).collect();
    texts.sort();
    texts
}

/// Returns whether an interpolant's halves are the input's parts by its
/// partition: `Γ₁ ⊢ Δ₁, I` and `I, Γ₂ ⊢ Δ₂`, each part compared as a
/// multiset of formulas.
fn halves_fit(input: &Sequent, partition: &Partition, one: &Sequent, two: &Sequent) -> bool {
    let first_side = |ids: &[ordinary::NodeId], chosen: &[usize], wanted: bool| {
        let picked = ids
            .iter()
            .enumerate()
            .filter(|(position, _)| chosen.contains(position) == wanted)
            .map(|(_, &id)| id);
        texts(input, picked)
    };
    let right = one.right();
    first_side(input.left(), &partition.left, true) == texts(one, one.left().iter().copied())
        && first_side(input.right(), &partition.right, true)
            == texts(one, right[..right.len() - 1].iter().copied())
        && first_side(input.left(), &partition.left, false)
            == texts(two, two.left()[1..].iter().copied())
        && first_side(input.right(), &partition.right, false)
            == texts(two, two.right().iter().copied())
}

/// Returns the names of the atoms of `roots` in `sequent`.
fn atom_names(sequent: &Sequent, roots: &[ordinary::NodeId]) -> Vec<String> {
    let formulas = sequent.formulas();
    let reached = crate::ordinary::atoms_of(formulas, roots);
    formulas
        .atom_names()
        .iter()
        .zip(reached)
        .filter(|&(_, reached)| reached)
        .map(|(name, _)| name.clone())
        .collect()
}

/// The parameter of a statement: the logic.
static PARAMETER: Parameter = Parameter::new(
    "logic",
    Logic::NAMES,
    None,
    "The logic the sequent is claimed in.",
);

impl Suite for Ordinary {
    fn session(&self) -> Option<&'static dyn super::Session> {
        Some(&super::OrdinarySession)
    }

    fn name(&self) -> &'static str {
        "ordinary"
    }

    fn label(&self) -> &'static str {
        "Ordinary"
    }

    fn parameter(&self) -> Option<&'static Parameter> {
        Some(&PARAMETER)
    }

    fn statement(&self, text: &str, logic: &str, limits: &Limits) -> Result<String, Error> {
        let logic: Logic = logic.parse()?;
        let sequent = Sequent::parse_within(text, limits)?;
        typed_statement(&sequent, logic, Some(text))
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

/// The parameters of the decision of a normal form's claim: the SAT
/// solver, whose clausal proof is checked, where the build has it.
#[cfg(feature = "sat")]
const CLAIMS: &str = r#"{"method": "sat"}"#;
/// The parameters of the decision of a normal form's claim: the SAT
/// solver, whose clausal proof is checked, where the build has it.
#[cfg(not(feature = "sat"))]
const CLAIMS: &str = "";

/// Checks a normal form's promise: makes the form again from the input
/// (for an encoding, whose definitions the output does not hold, and
/// compares the output with it), then decides each claim of the promise
/// in classical logic.
fn normal_check(
    call: &Call<'_>,
    output: &str,
    limits: &Limits,
    ask: &mut super::Ask<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let promise = call.operation.promise;
    let form = form_of(call.operation.name).unwrap_or_default();
    let input = classical(call.input(0), limits)?;
    let (given, logic) = statement(output, limits)?;
    // The output is claimed in classical logic, where its promise holds.
    let classical = Part {
        name: "logic".to_owned(),
        status: if logic == Logic::Classical {
            Status::Held
        } else {
            Status::Failed
        },
        verdict: None,
    };
    if classical.status == Status::Failed {
        return Ok(Check::of(promise, vec![classical]));
    }
    let options = normal::Options::default().with_form(form);
    let mut made = match normal::rewrite(&input, &options, limits, &mut *stop) {
        Ok(made) => made,
        Err(error) => return Ok(Check::of(promise, vec![checked("form", Err(error))?])),
    };
    let mut parts = Vec::new();
    match form.promise() {
        // The output itself is held to the input.
        normal::Promise::Equivalent => {
            made = normal::NormalForm::unchecked(
                made.form(),
                made.sequent().clone(),
                made.steps().to_vec(),
                given,
            );
        }
        // The definitions are the form's made again, so the output must
        // be that form.
        _ => {
            let same = made.result().to_string() == given.to_string();
            parts.push(Part {
                name: "form".to_owned(),
                status: if same { Status::Held } else { Status::Failed },
                verdict: None,
            });
            if !same {
                return Ok(Check::of(promise, parts));
            }
        }
    }
    let claims = match made.claims() {
        Ok(claims) => claims,
        Err(error) => {
            parts.push(checked("definitions", Err(error))?);
            return Ok(Check::of(promise, parts));
        }
    };
    // The SAT solver decides propositional claims; at first order the
    // logic's default does.
    let parameters = if input.formulas().is_first_order() {
        ""
    } else {
        CLAIMS
    };
    for (claim, sequent) in claims {
        let statement = write_statement(&sequent, Logic::Classical)?;
        let verdict = verdict_of(&ask("ordinary.decide", &[&statement], parameters)?)?;
        parts.push(part(claim.name(), verdict, Verdict::Valid));
    }
    Ok(Check::of(promise, parts))
}

/// The parameters of a resolution.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Resolve {
    /// The method.
    #[serde(default)]
    method: resolution::Method,
    /// The form that makes the clauses.
    #[serde(default)]
    form: normal::Form,
    /// The bound on clauses, `null` for none.
    #[serde(default = "clauses_bound", with = "crate::serialize::exact")]
    clauses: Option<u64>,
    /// The bound on steps, `null` for none.
    #[serde(default = "steps_bound", with = "crate::serialize::exact")]
    steps: Option<u64>,
}

impl Default for Resolve {
    /// The defaults of every parameter.
    fn default() -> Self {
        Self {
            method: resolution::Method::default(),
            form: normal::Form::default(),
            clauses: clauses_bound(),
            steps: steps_bound(),
        }
    }
}

/// The default bound on clauses.
const fn clauses_bound() -> Option<u64> {
    Some(resolution::Options::DEFAULT_CLAUSES)
}

/// The default bound on steps.
const fn steps_bound() -> Option<u64> {
    Some(resolution::Options::DEFAULT_STEPS)
}

impl Resolve {
    /// Returns the search's options.
    fn options(&self) -> resolution::Options {
        resolution::Options::default()
            .with_method(self.method)
            .with_clauses(self.clauses)
            .with_steps(self.steps)
    }
}

/// The keys of Herbrand's theorem applied that its check reads.
#[cfg(feature = "sat")]
#[derive(Deserialize)]
struct InstancesKeys {
    /// `valid` or `unknown`.
    verdict: String,
    /// The derivation built from the instances, for `valid` by one.
    derivation: Option<serde_json::Value>,
}

/// Checks Herbrand's evidence: the derivation it built derives the input
/// and passes the checker.
#[cfg(feature = "sat")]
fn instanced(
    call: &Call<'_>,
    output: &str,
    limits: &Limits,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let promise = call.operation.promise;
    let keys: InstancesKeys = object(output, "herbrand")?;
    if keys.verdict != "valid" {
        return Ok(Check::whole(promise, Status::None));
    }
    // A valid verdict without a derivation rests on the instances' clausal
    // proof, which has no reader.
    let Some(mut derivation) = keys.derivation else {
        return Ok(Check::whole(promise, Status::Recorded));
    };
    if let Some(fields) = derivation.as_object_mut() {
        fields.insert("version".to_owned(), crate::wire::LEVEL.into());
    }
    let derivation: Derivation = document(&derivation.to_string(), limits)?;
    let input = classical(call.input(0), limits)?;
    let texts = |formulas: &ordinary::Formulas, ids: &[ordinary::NodeId]| {
        let mut texts: Vec<String> = ids
            .iter()
            .map(|&k| formulas.formula(k).to_string())
            .collect();
        texts.sort_unstable();
        texts
    };
    let (left, right) = derivation.sides();
    let same = texts(derivation.formulas(), left) == texts(input.formulas(), input.left())
        && texts(derivation.formulas(), right) == texts(input.formulas(), input.right());
    let parts = vec![
        Part {
            name: "sequent".to_owned(),
            status: if same { Status::Held } else { Status::Failed },
            verdict: None,
        },
        checked("derivation", derivation.check(limits, &mut *stop))?,
    ];
    Ok(Check::of(promise, parts))
}

/// Decides a first-order sequent's clauses by first-order resolution,
/// within the bounds of `p`, which takes saturation and the clausal form
/// alone.
///
/// # Errors
///
/// [`Error::InvalidOption`] (key `parameters`) for DPLL or another form;
/// first-order resolution's errors.
#[cfg(feature = "sat")]
fn first_order_resolved(
    sequent: &Sequent,
    p: &Resolve,
    limits: &Limits,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Produced, Error> {
    use crate::ordinary::resolution::first_order::{self, Answer};
    if p.method != resolution::Method::Saturation || p.form != normal::Form::Cnf {
        return Err(Error::InvalidOption {
            key: "parameters",
            message: "a first-order sequent takes saturation on its clausal form".to_owned(),
        });
    }
    let found = first_order::resolve(sequent, &p.options(), limits, &mut *stop)?;
    let limit = match &found.answer {
        Answer::Unknown(bound) => Some(Limit::from(bound)),
        Answer::Saturated => Some(Limit::new("incomplete", None)),
        _ => None,
    };
    Ok(Produced {
        value: written(&found)?,
        limit,
    })
}

/// Returns whether `text` is first-order resolution's document: an object
/// with the key `clausal`, which the propositional one lacks.
#[cfg(feature = "sat")]
fn first_order_document(text: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(text)
        .is_ok_and(|value| value.get("clausal").is_some())
}

/// The keys of first-order resolution's document that its check reads.
#[cfg(feature = "sat")]
#[derive(Deserialize)]
struct FirstOrderKeys {
    /// `unsatisfiable`, `saturated` or `unknown`.
    verdict: String,
    /// The clauses the search started from, as text.
    clauses: Vec<String>,
    /// The refutation's inferences, for `unsatisfiable`.
    inferences: Option<Vec<FirstOrderStepKeys>>,
    /// The derivation read back, where it was.
    derivation: Option<serde_json::Value>,
}

/// The keys of a first-order inference that its check reads.
#[cfg(feature = "sat")]
#[derive(Deserialize)]
struct FirstOrderStepKeys {
    /// The step.
    #[serde(flatten)]
    step: crate::ordinary::resolution::first_order::Step,
    /// The unifier as text.
    unifier: Vec<String>,
    /// The clause made, as text.
    clause: String,
}

#[cfg(feature = "sat")]
/// Returns whether a document's unifier is the one made again: each
/// binding equal, or, where the made one is cut (it ends with `…`, as
/// `bindings_text` cuts a long term), the document's starting with what
/// was kept, since a document of 0.8.0 holds every binding whole.
pub(super) fn same_bindings(made: &[String], given: &[String]) -> bool {
    made.len() == given.len()
        && made.iter().zip(given).all(|(m, g)| {
            m == g
                || m.strip_suffix('…')
                    .is_some_and(|kept| g.len() > kept.len() && g.starts_with(kept))
        })
}

/// Checks first-order resolution's evidence: the clauses are the input's,
/// each inference made again from them gives its unifier and clause, the
/// last `□`, and a derivation read back derives the input and passes the
/// checker.
#[cfg(feature = "sat")]
fn first_order_checked(
    call: &Call<'_>,
    output: &str,
    limits: &Limits,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    use crate::ordinary::resolution::first_order;
    let promise = call.operation.promise;
    let keys: FirstOrderKeys = object(output, "clause resolution")?;
    let input = classical(call.input(0), limits)?;
    let (_, mut clauses) = first_order::clauses_of(&input, limits, &mut *stop)?;
    let given: Vec<String> = (0..clauses.clauses().len())
        .map(|k| clauses.text(k))
        .collect();
    let status = |held: bool| if held { Status::Held } else { Status::Failed };
    let mut parts = vec![Part {
        name: "clauses".to_owned(),
        status: status(given == keys.clauses),
        verdict: None,
    }];
    if keys.verdict != "unsatisfiable" {
        return Ok(Check::whole(promise, Status::None));
    }
    // A given `□` is a refutation of no step.
    let mut held = true;
    let mut last_empty = keys.inferences.as_ref().is_none_or(Vec::is_empty)
        && clauses.clauses().iter().any(|c| c.is_empty());
    // The steps are made again one by one, the stop asked at each: the
    // check runs in a workspace, where no clock ends a call.
    let mut stopped = false;
    for (n, step) in keys.inferences.unwrap_or_default().into_iter().enumerate() {
        if stop(Progress::new(crate::Phase::Check, 1, n as u64 + 1)) {
            stopped = true;
            break;
        }
        match clauses.infer(step.step) {
            Ok(inference) => {
                let same = clauses.text(inference.clause) == step.clause
                    && same_bindings(&clauses.bindings_text(&inference), &step.unifier);
                held &= same;
                last_empty = clauses.clauses()[inference.clause].is_empty();
            }
            Err(Error::InvalidOption { .. }) => held = false,
            Err(error) => return Err(error),
        }
        if !held {
            break;
        }
    }
    parts.push(Part {
        name: "refutation".to_owned(),
        status: if stopped {
            Status::Open
        } else {
            status(held && last_empty)
        },
        verdict: None,
    });
    if stopped {
        return Ok(Check::of(promise, parts));
    }
    if let Some(mut derivation) = keys.derivation {
        if let Some(fields) = derivation.as_object_mut() {
            fields.insert("version".to_owned(), crate::wire::LEVEL.into());
        }
        let derivation: Derivation = document(&derivation.to_string(), limits)?;
        let texts = |formulas: &ordinary::Formulas, ids: &[ordinary::NodeId]| {
            let mut texts: Vec<String> = ids
                .iter()
                .map(|&k| formulas.formula(k).to_string())
                .collect();
            texts.sort_unstable();
            texts
        };
        // The search ran with reflexivity among the hypotheses of a
        // sequent with `=`, and the derivation derives that sequent.
        let resolved =
            first_order::with_equality(&input, limits, resolution::Equality::Paramodulation)?;
        let (left, right) = derivation.sides();
        let same = texts(derivation.formulas(), left)
            == texts(resolved.formulas(), resolved.left())
            && texts(derivation.formulas(), right) == texts(resolved.formulas(), resolved.right());
        parts.push(Part {
            name: "sequent".to_owned(),
            status: status(same),
            verdict: None,
        });
        parts.push(checked("derivation", derivation.check(limits, &mut *stop))?);
    }
    Ok(Check::of(promise, parts))
}

/// The keys of a clause set decided that its check reads.
#[derive(Deserialize)]
struct ResolvedKeys {
    /// `unsatisfiable`, `satisfiable` or `unknown`.
    verdict: String,
    /// The atom names.
    atoms: Vec<String>,
    /// The clauses, as DIMACS writes them.
    clauses: Vec<Vec<i64>>,
    /// The refutation's resolvents.
    resolvents: Option<serde_json::Value>,
    /// The atoms a model makes true, counted from 1.
    true_atoms: Option<Vec<u64>>,
}

/// Checks a resolution's evidence: its clauses are the input's negation's
/// by the form named, and its refutation passes the check or its model
/// satisfies every clause.
fn resolved(
    call: &Call<'_>,
    output: &str,
    limits: &Limits,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let promise = call.operation.promise;
    let keys: ResolvedKeys = object(output, "clause resolution")?;
    // The refutation's document, with no resolvent for another verdict:
    // its reader checks the atoms and clauses.
    let refutation = serde_json::json!({
        "version": crate::wire::LEVEL,
        "atoms": keys.atoms,
        "clauses": keys.clauses,
        "resolvents": keys.resolvents.clone().unwrap_or_else(|| serde_json::json!([])),
    });
    let refutation: resolution::Refutation = document(&refutation.to_string(), limits)?;
    let input = classical(call.input(0), limits)?;
    let p: Resolve = parameters(call)?;
    let options = normal::Options::default().with_form(p.form);
    let rewritten = match p.form {
        normal::Form::Cnf => {
            let mut formulas = input.formulas().clone();
            let mut left = input.left().to_vec();
            for &d in input.right() {
                left.push(formulas.add(ordinary::Node::Not(d))?);
            }
            Sequent::new(formulas, left, Vec::new())?
        }
        _ => input,
    };
    let made = match normal::rewrite(&rewritten, &options, limits, &mut *stop) {
        Ok(made) => made,
        Err(error) => return Ok(Check::of(promise, vec![checked("clauses", Err(error))?])),
    };
    let same = resolution::Clauses::of_sequent(made.result())
        .is_ok_and(|clauses| &clauses == refutation.clauses());
    let mut parts = vec![Part {
        name: "clauses".to_owned(),
        status: if same { Status::Held } else { Status::Failed },
        verdict: None,
    }];
    match keys.verdict.as_str() {
        "unsatisfiable" => {
            parts.push(checked("refutation", refutation.check(limits, &mut *stop))?);
        }
        "satisfiable" => {
            let atoms = keys.true_atoms.unwrap_or_default();
            let count = refutation.clauses().atoms().len() as u64;
            let model: Option<Vec<u32>> = atoms
                .iter()
                .map(|&a| (a >= 1 && a <= count).then(|| (a - 1) as u32))
                .collect();
            let holds = model.is_some_and(|m| refutation.clauses().falsified(&m).is_none());
            parts.push(Part {
                name: "model".to_owned(),
                status: if holds { Status::Held } else { Status::Failed },
                verdict: None,
            });
        }
        _ => return Ok(Check::whole(promise, Status::None)),
    }
    Ok(Check::of(promise, parts))
}

/// Checks a decision's evidence, held to the decision's input: evidence
/// of another sequent proves or refutes nothing of it (part `sequent`).
fn decides(
    call: &Call<'_>,
    output: &str,
    limits: &Limits,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let promise = &DECIDES;
    let keys: OutcomeKeys = object(output, "ordinary outcome")?;
    if keys.clausal_proof.is_some() && keys.verdict == "valid" {
        // The SAT solver's proof was checked when it was made, and the
        // outcome keeps its counts alone.
        return Ok(Check::whole(promise, Status::Recorded));
    }
    let outcome: Outcome = document(output, limits)?;
    let (input, logic) = statement(call.input(0), limits)?;
    let held = |formulas: &ordinary::Formulas,
                left: &[ordinary::NodeId],
                right: &[ordinary::NodeId]|
     -> Result<Part, Error> {
        let same =
            outcome.logic == logic && of_input(formulas, left, right, &input, logic, limits)?;
        Ok(Part {
            name: "sequent".to_owned(),
            status: if same { Status::Held } else { Status::Failed },
            verdict: None,
        })
    };
    let parts = match &outcome.verdict {
        ordinary::Verdict::Valid(ordinary::Evidence::Derivation(derivation)) => {
            let (left, right) = derivation.sides();
            let mut sequent = held(derivation.formulas(), left, right)?;
            // A derivation proves its sequent in its own logic, and in the
            // logics that have more rules: LK proves nothing of LJ.
            if !proves_in(derivation.logic(), logic) {
                sequent.status = Status::Failed;
            }
            vec![
                sequent,
                checked("derivation", derivation.check(limits, stop))?,
            ]
        }
        ordinary::Verdict::Valid(_) => return Ok(Check::whole(promise, Status::Recorded)),
        ordinary::Verdict::NotValid(_) => {
            let (sequent, part) = match outcome.verdict.counterexample() {
                Some(Counterexample::Kripke(countermodel)) => (
                    &countermodel.sequent,
                    checked(
                        "countermodel",
                        countermodel.check(outcome.logic, limits, stop),
                    )?,
                ),
                Some(Counterexample::Structure(structure)) => (
                    &structure.sequent,
                    checked("structure", structure.check(outcome.logic, limits, stop))?,
                ),
                Some(Counterexample::KripkeStructure(kripke)) => (
                    &kripke.sequent,
                    checked(
                        "kripke_structure",
                        kripke.check(outcome.logic, limits, stop),
                    )?,
                ),
                None => return Ok(Check::whole(promise, Status::Recorded)),
            };
            vec![
                held(sequent.formulas(), sequent.left(), sequent.right())?,
                part,
            ]
        }
        ordinary::Verdict::Unknown(_) => return Ok(Check::whole(promise, Status::None)),
    };
    Ok(Check::of(promise, parts))
}

/// Returns whether a derivation of `derivation`'s logic proves a sequent
/// in `logic`: minimal logic's in every logic, intuitionistic logic's in
/// classical logic too.
fn proves_in(derivation: Logic, logic: Logic) -> bool {
    derivation == logic
        || matches!(
            (derivation, logic),
            (Logic::Minimal, Logic::Intuitionistic | Logic::Classical)
                | (Logic::Intuitionistic, Logic::Classical)
        )
}

/// Returns whether evidence of `left ⊢ right` in `formulas` is of the
/// sequent `input`, decided in `logic`: each side the input's as a
/// multiset of formulas, compared in one arena (their texts are not, since
/// a printer names a binder apart from the eigenvariables of its arena),
/// where the hypotheses may hold any of the equality axioms the decision
/// adds to a sequent with `=` (true in every structure, and valid), and
/// outside classical logic `⊥` may stand for an empty right side.
fn of_input(
    formulas: &ordinary::Formulas,
    left: &[ordinary::NodeId],
    right: &[ordinary::NodeId],
    input: &Sequent,
    logic: Logic,
    limits: &Limits,
) -> Result<bool, Error> {
    let with = ordinary::equality::with_axioms(input, limits)?;
    let full = with.as_ref().unwrap_or(input);
    let mut arena = full.formulas().clone();
    let roots: Vec<ordinary::NodeId> = left.iter().chain(right).copied().collect();
    let Some(mut ids) = ordinary::transfer::ids_in(&mut arena, formulas, &roots)? else {
        return Ok(false);
    };
    let mut answer_right = ids.split_off(left.len());
    let mut answer_left = ids;
    let hypotheses = full.left();
    let axioms = ordinary::equality::axiom_count(full.formulas(), hypotheses);
    let (own, pool) = hypotheses.split_at(hypotheses.len() - axioms);
    // Every hypothesis of the input's own, then each other one an axiom,
    // each used once.
    for formula in own {
        let Some(k) = answer_left.iter().position(|r| r == formula) else {
            return Ok(false);
        };
        answer_left.swap_remove(k);
    }
    let mut pool = pool.to_vec();
    for formula in &answer_left {
        let Some(k) = pool.iter().position(|a| a == formula) else {
            return Ok(false);
        };
        pool.swap_remove(k);
    }
    let mut problem = full.right().to_vec();
    answer_right.sort_unstable();
    problem.sort_unstable();
    if answer_right == problem {
        return Ok(true);
    }
    let bottom = arena.add(ordinary::Node::False)?;
    Ok(logic != Logic::Classical && problem.is_empty() && answer_right == [bottom])
}

/// Returns a lambda-term's value, written with the settings' `lambda`.
pub(super) fn term_value(
    term: &crate::lambda::Term,
    settings: &crate::Settings,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<String, Error> {
    let (options, limits) = (&settings.lambda, &settings.limits);
    let (mut text, mut judgement) = (String::new(), String::new());
    term.write(&mut text, options, limits, &mut *stop)?;
    term.write_judgement(&mut judgement, options, limits, &mut *stop)?;
    written(&Term { text, judgement })
}

/// Returns the error of a value this module wrote and could not read back.
fn json_error(error: &serde_json::Error) -> Error {
    Error::Json {
        form: "value",
        message: error.to_string(),
    }
}

/// Returns an outcome's countermodel as text (its own `Display`), a LaTeX
/// or a Typst table.
fn model_table(
    outcome: &ordinary::Outcome,
    format: &str,
    settings: &crate::Settings,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<String, Error> {
    let (logic, limits) = (outcome.logic, &settings.limits);
    #[cfg(feature = "export")]
    let styles = &settings.export;
    let found = outcome.verdict.counterexample();
    if let Some(countermodel) = found.and_then(Counterexample::kripke) {
        return match format {
            "text" => {
                countermodel.check(logic, limits, &mut *stop)?;
                Ok(countermodel.to_string())
            }
            #[cfg(feature = "export")]
            "latex" => {
                crate::export::latex::countermodel(countermodel, logic, &styles.latex, limits, stop)
            }
            #[cfg(feature = "export")]
            "typst" => {
                crate::export::typst::countermodel(countermodel, logic, &styles.typst, limits, stop)
            }
            other => Err(Error::UnknownName {
                what: "format",
                name: other.into(),
                known: super::shared::TEXT_FORMATS,
            }),
        };
    }
    match (
        format,
        found.and_then(Counterexample::structure),
        found.and_then(Counterexample::kripke_structure),
    ) {
        ("text", Some(structure), _) => {
            structure.check(logic, limits, &mut *stop)?;
            Ok(structure.structure.to_string())
        }
        ("text", None, Some(kripke)) => {
            kripke.check(logic, limits, &mut *stop)?;
            Ok(kripke.model.to_string())
        }
        #[cfg(feature = "export")]
        ("latex", Some(structure), _) => {
            crate::export::latex::structure(structure, logic, &styles.latex, limits, stop)
        }
        #[cfg(feature = "export")]
        ("latex", None, Some(kripke)) => {
            crate::export::latex::kripke_structure(kripke, logic, &styles.latex, limits, stop)
        }
        #[cfg(feature = "export")]
        ("typst", Some(structure), _) => {
            crate::export::typst::structure(structure, logic, &styles.typst, limits, stop)
        }
        #[cfg(feature = "export")]
        ("typst", None, Some(kripke)) => {
            crate::export::typst::kripke_structure(kripke, logic, &styles.typst, limits, stop)
        }
        (other, _, _) => Err(Error::UnknownName {
            what: "format",
            name: other.into(),
            known: super::shared::TEXT_FORMATS,
        }),
    }
}

/// Reads a statement and writes its sequent.
fn read_statement(value: &str, limits: &Limits) -> Result<String, Error> {
    Ok(statement(value, limits)?.0.to_string())
}

/// Reads a session and says how many goals are open.
fn read_session(value: &str, limits: &Limits) -> Result<String, Error> {
    let session: Interactive = document(value, limits)?;
    Ok(match session.goals().count() {
        0 => "Proved".to_owned(),
        1 => "1 open goal".to_owned(),
        goals => format!("{goals} open goals"),
    })
}

/// Reads an outcome and says its verdict. An outcome valid by a clausal
/// proof has no reader: its words are read alone.
fn read_outcome(value: &str, limits: &Limits) -> Result<String, Error> {
    Ok(match outcome_verdict(value, limits)? {
        Verdict::Valid => "Valid".to_owned(),
        Verdict::NotValid => "Not valid".to_owned(),
        Verdict::Unknown => "Not decided".to_owned(),
    })
}

/// Reads a derivation and names its calculus.
fn read_derivation(value: &str, limits: &Limits) -> Result<String, Error> {
    let derivation: Derivation = document(value, limits)?;
    Ok(format!("A derivation of {}", derivation.logic().calculus()))
}

/// Reads a resolution's document and says its verdict.
fn read_resolution(value: &str, limits: &Limits) -> Result<String, Error> {
    #[cfg(feature = "sat")]
    if first_order_document(value) {
        let keys: FirstOrderKeys = object(value, "clause resolution")?;
        return Ok(match keys.verdict.as_str() {
            "unsatisfiable" => "Unsatisfiable".to_owned(),
            _ => "Not decided".to_owned(),
        });
    }
    let keys: ResolvedKeys = object(value, "clause resolution")?;
    let refutation = serde_json::json!({
        "version": crate::wire::LEVEL,
        "atoms": keys.atoms,
        "clauses": keys.clauses,
        "resolvents": keys.resolvents.unwrap_or_else(|| serde_json::json!([])),
    });
    document::<resolution::Refutation>(&refutation.to_string(), limits)?;
    Ok(match keys.verdict.as_str() {
        "unsatisfiable" => "Unsatisfiable".to_owned(),
        "satisfiable" => "Satisfiable".to_owned(),
        _ => "Not decided".to_owned(),
    })
}

/// Reads Herbrand's theorem's document and says its verdict.
#[cfg(feature = "sat")]
fn read_instances(value: &str, _: &Limits) -> Result<String, Error> {
    let keys: InstancesKeys = object(value, "herbrand")?;
    Ok(match keys.verdict.as_str() {
        "valid" => "Valid by Herbrand's theorem".to_owned(),
        _ => "Not decided".to_owned(),
    })
}

/// Reads an interpolant and writes its formula.
fn read_interpolant(value: &str, limits: &Limits) -> Result<String, Error> {
    let read = interpolated(value, limits)?;
    Ok(match read.interpolant {
        Some(found) => format!("Interpolant {}", found.formula),
        None => "No interpolant".to_owned(),
    })
}

/// Checks [`DECIDE`]'s output.
fn check_decides(
    call: &Call<'_>,
    output: &str,
    _: &mut Ask<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    decides(call, output, &call.settings.limits, stop)
}

/// Checks [`RESOLVE`]'s output: the clauses made again and the
/// refutation or the model checked.
fn check_resolution(
    call: &Call<'_>,
    output: &str,
    _: &mut Ask<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let limits = &call.settings.limits;
    #[cfg(feature = "sat")]
    if first_order_document(output) {
        return first_order_checked(call, output, limits, stop);
    }
    resolved(call, output, limits, stop)
}

/// Checks [`INSTANCES`]'s output.
#[cfg(feature = "sat")]
fn check_instances(
    call: &Call<'_>,
    output: &str,
    _: &mut Ask<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    instanced(call, output, &call.settings.limits, stop)
}

/// Checks [`DERIVATION`]'s output: a derivation its checker accepts.
fn check_derivation(
    call: &Call<'_>,
    output: &str,
    _: &mut Ask<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let limits = &call.settings.limits;
    let derivation: Derivation = document(output, limits)?;
    let part = checked("derivation", derivation.check(limits, stop))?;
    Ok(Check::whole(call.operation.promise, part.status))
}

/// Checks [`EMBED`]'s output: the sequent and its image decided alike.
fn check_embedding(
    call: &Call<'_>,
    output: &str,
    ask: &mut Ask<'_>,
    _: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let limits = &call.settings.limits;
    let sequent = verdict_of(&ask("ordinary.decide", &[call.input(0)], "")?)?;
    let mut image = verdict_of(&ask("linear.prove", &[output], "")?)?;
    // At first order an unprovable image leaves the sequent open: the
    // translation may lose proofs there.
    let (input, _) = statement(call.input(0), limits)?;
    if input.formulas().is_first_order() && image == Verdict::NotValid {
        image = Verdict::Unknown;
    }
    Ok(same_verdict(
        call.operation.promise,
        ["sequent", "image"],
        [sequent, image],
    ))
}

/// Checks [`TRANSLATE`]'s output: the sequent and its translation
/// decided alike.
fn check_translation(
    call: &Call<'_>,
    output: &str,
    ask: &mut Ask<'_>,
    _: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let sequent = verdict_of(&ask("ordinary.decide", &[call.input(0)], "")?)?;
    let translation = verdict_of(&ask("ordinary.decide", &[output], "")?)?;
    Ok(same_verdict(
        call.operation.promise,
        ["sequent", "translation"],
        [sequent, translation],
    ))
}

/// Checks [`INTERPOLATE`]'s output: the halves fit the partition, the
/// interpolant's atoms are shared, and both halves are valid.
fn check_interpolant(
    call: &Call<'_>,
    output: &str,
    ask: &mut Ask<'_>,
    _: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let promise = call.operation.promise;
    let limits = &call.settings.limits;
    let read = interpolated(output, limits)?;
    let Some(found) = read.interpolant else {
        return Ok(Check::whole(promise, Status::None));
    };
    let (first, second) = (written(&found.first)?, written(&found.second)?);
    let (one, _) = statement(&first, limits)?;
    let (two, _) = statement(&second, limits)?;
    // `interpolated` read both halves with the formula in place.
    let (input, _) = statement(call.input(0), limits)?;
    let halves = Part {
        name: "halves".to_owned(),
        status: if halves_fit(&input, &read.partition, &one, &two) {
            Status::Held
        } else {
            Status::Failed
        },
        verdict: None,
    };
    let interpolant = atom_names(&one, &one.right()[one.right().len() - 1..]);
    let mut rest_one = one.left().to_vec();
    rest_one.extend_from_slice(&one.right()[..one.right().len() - 1]);
    let mut rest_two = two.left()[1..].to_vec();
    rest_two.extend_from_slice(two.right());
    let (rest_one, rest_two) = (atom_names(&one, &rest_one), atom_names(&two, &rest_two));
    let shared = interpolant
        .iter()
        .all(|atom| rest_one.contains(atom) && rest_two.contains(atom));
    let atoms = Part {
        name: "atoms".to_owned(),
        status: if shared { Status::Held } else { Status::Failed },
        verdict: None,
    };
    let first = verdict_of(&ask("ordinary.decide", &[&first], "")?)?;
    let second = verdict_of(&ask("ordinary.decide", &[&second], "")?)?;
    Ok(Check::of(
        promise,
        vec![
            halves,
            atoms,
            part("first", first, Verdict::Valid),
            part("second", second, Verdict::Valid),
        ],
    ))
}

/// Checks a normal form's output.
fn check_normal(
    call: &Call<'_>,
    output: &str,
    ask: &mut Ask<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    normal_check(call, output, &call.settings.limits, ask, stop)
}

/// Runs [`DECIDE`].
fn run_decide(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let settings = call.settings;
    let limits = &settings.limits;
    let (sequent, logic) = statement(call.input(0), limits)?;
    let p: Decide = parameters(call)?;
    let options = deciding(settings, logic)
        .with_translation(p.translation)
        .with_method(p.method);
    let outcome = ordinary::decide_within(&sequent, &options, limits, stop)?;
    Ok(Produced {
        value: written(&outcome)?,
        limit: limit_of(&outcome),
    })
}

/// Runs [`START`].
fn run_start(call: &Call<'_>, _: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let (sequent, logic) = statement(call.input(0), limits)?;
    Ok(Produced::done(written(&Interactive::within(
        &sequent, logic, limits,
    )?)?))
}

/// Runs [`GOAL`].
fn run_goal(call: &Call<'_>, _: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let session: Interactive = document(call.input(0), limits)?;
    let p: Goal = parameters(call)?;
    let (left, right) = session.goal(crate::session::GoalId::new(p.goal))?;
    let sequent = Sequent::new(session.formulas().clone(), left.to_vec(), right.to_vec())?;
    Ok(Produced::done(write_statement(&sequent, session.logic())?))
}

/// Runs [`DERIVATION`].
fn run_derivation(
    call: &Call<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let input = input(call, limits)?;
    Ok(Produced::done(written(&derivation_of(
        input, true, call, stop,
    )?)?))
}

/// Runs [`TRANSLATE`].
fn run_translate(call: &Call<'_>, _: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let (sequent, logic) = statement(call.input(0), limits)?;
    if logic != Logic::Classical {
        return Err(Error::InvalidOption {
            key: "logic",
            message: "a negative translation translates a sequent of classical logic".to_owned(),
        });
    }
    let options: negative::Options = parameters(call)?;
    let translated = negative::translate(&sequent, &options, limits)?;
    Ok(Produced::done(write_statement(
        &translated,
        options.target(),
    )?))
}

/// Runs [`INTERPOLATE`].
fn run_interpolate(
    call: &Call<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Produced, Error> {
    let settings = call.settings;
    let limits = &settings.limits;
    let (sequent, logic) = statement(call.input(0), limits)?;
    let p: Interpolate = parameters(call)?;
    let partition = p.partition.unwrap_or_default();
    let options = deciding(settings, logic).with_method(p.method);
    let interpolation =
        interpolant::interpolate_within(&sequent, &options, &partition, limits, stop)?;
    let found = match &interpolation.interpolant {
        Some(found) => Some(Found {
            formula: found.formula().to_string(),
            first: serde_json::from_str(&write_statement(found.first(), logic)?)
                .map_err(|e| json_error(&e))?,
            second: serde_json::from_str(&write_statement(found.second(), logic)?)
                .map_err(|e| json_error(&e))?,
        }),
        None => None,
    };
    let outcome =
        serde_json::from_str(&written(&interpolation.outcome)?).map_err(|e| json_error(&e))?;
    Ok(Produced {
        value: written(&Interpolated {
            logic,
            partition: interpolation.partition.clone(),
            outcome,
            interpolant: found,
        })?,
        limit: limit_of(&interpolation.outcome),
    })
}

/// Runs [`HALF`].
fn run_half(call: &Call<'_>, _: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let read = interpolated(call.input(0), limits)?;
    let p: Half = parameters(call)?;
    let found = read.interpolant.ok_or_else(|| Error::InvalidOption {
        key: "which",
        message: "the sequent has no interpolant to take a half of".to_owned(),
    })?;
    let half = match p.which.as_deref() {
        None | Some("first") => found.first,
        Some("second") => found.second,
        Some(other) => {
            return Err(Error::UnknownName {
                what: "half",
                name: other.into(),
                known: &["first", "second"],
            });
        }
    };
    let half = written(&half)?;
    statement(&half, limits)?;
    Ok(Produced::done(half))
}

/// Runs [`RESOLVE`].
fn run_resolve(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let settings = call.settings;
    let limits = &settings.limits;
    let sequent = classical(call.input(0), limits)?;
    let p: Resolve = parameters(call)?;
    #[cfg(feature = "sat")]
    if sequent.formulas().is_first_order() {
        return first_order_resolved(&sequent, &p, limits, stop);
    }
    let deciding = deciding(settings, Logic::Classical);
    let (clauses, _) = resolution::clauses_of(&sequent, p.form, &deciding, limits, &mut *stop)?;
    let options = p.options();
    let answer = resolution::decide(&clauses, &options, limits, &mut *stop)?;
    let limit = match &answer.verdict {
        resolution::Verdict::Unknown(bound) => Some(Limit::from(bound)),
        _ => None,
    };
    Ok(Produced {
        value: written(&answer)?,
        limit,
    })
}

/// Runs [`INSTANCES`].
#[cfg(feature = "sat")]
fn run_instances(
    call: &Call<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let sequent = classical(call.input(0), limits)?;
    let options: crate::ordinary::herbrand::Options = parameters(call)?;
    let found = crate::ordinary::herbrand::herbrand_within(&sequent, &options, limits, stop)?;
    let limit = match &found.verdict {
        ordinary::Verdict::Unknown(reason) => Some(Limit::from(reason)),
        _ => None,
    };
    Ok(Produced {
        value: written(&found)?,
        limit,
    })
}

/// Runs a normal form's operation ([`NNF`], [`CNF`], …).
fn run_normal(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let sequent = classical(call.input(0), limits)?;
    let options =
        normal::Options::default().with_form(form_of(call.operation.name).unwrap_or_default());
    let made = normal::rewrite(&sequent, &options, limits, &mut *stop)?;
    Ok(Produced::done(write_statement(
        made.result(),
        Logic::Classical,
    )?))
}

/// Runs [`EMBED`].
fn run_embed(call: &Call<'_>, _: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let (sequent, logic) = statement(call.input(0), limits)?;
    let p: Embed = parameters(call)?;
    let translation = p.translation.unwrap_or(Translation::default_for(logic));
    let image = ordinary::translate(&sequent, logic, translation, limits)?;
    Ok(Produced::done(super::linear::write_statement(
        image.sequent(),
        image.mode(),
    )?))
}

/// Runs [`TERM`].
fn run_term(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let settings = call.settings;
    let limits = &settings.limits;
    let input = input(call, limits)?;
    let derivation = derivation_of(input, false, call, stop)?;
    let term = derivation.term(limits, &mut *stop)?;
    Ok(Produced::done(term_value(&term, settings, stop)?))
}

/// Runs [`DRAW`].
#[cfg(feature = "export")]
fn run_draw(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let settings = call.settings;
    let limits = &settings.limits;
    let input = input(call, limits)?;
    let svg = match input {
        Input::Outcome(outcome) if outcome.verdict.counterexample().is_some() => {
            let style = &settings.export.svg;
            match outcome
                .verdict
                .counterexample()
                .unwrap_or_else(|| unreachable!("the guard found a countermodel"))
            {
                Counterexample::Kripke(countermodel) => crate::export::svg::countermodel(
                    countermodel,
                    outcome.logic,
                    style,
                    limits,
                    stop,
                )?,
                Counterexample::Structure(structure) => {
                    crate::export::svg::structure(structure, outcome.logic, style, limits, stop)?
                }
                Counterexample::KripkeStructure(kripke) => crate::export::svg::kripke_structure(
                    kripke,
                    outcome.logic,
                    style,
                    limits,
                    stop,
                )?,
            }
        }
        input => {
            let derivation = derivation_of(input, false, call, stop)?;
            drawable(&derivation, limits)?;
            let mut out = String::new();
            crate::export::svg::write(&derivation, &settings.export.svg, &mut out, stop)?;
            out
        }
    };
    Ok(Produced::done(written(&super::shared::Drawing { svg })?))
}

/// Runs [`EXPORT`].
fn run_export(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let settings = call.settings;
    let limits = &settings.limits;
    let input = input(call, limits)?;
    let p: super::shared::Format = parameters(call)?;
    if let Input::Outcome(outcome) = &input
        && outcome.verdict.counterexample().is_some()
    {
        let format = p.format.unwrap_or_else(|| "text".to_owned());
        let text = model_table(outcome, &format, settings, stop)?;
        return Ok(Produced::done(written(&Text { format, text })?));
    }
    let derivation = derivation_of(input, false, call, stop)?;
    drawable(&derivation, limits)?;
    let format = p.format.unwrap_or_else(|| "text".to_owned());
    let styles = &settings.export;
    let mut out = String::new();
    match format.as_str() {
        "text" => derivation.write_text(&styles.text, &mut out, stop)?,
        #[cfg(feature = "export")]
        "latex" => crate::export::latex::write(&derivation, &styles.latex, &mut out, stop)?,
        #[cfg(feature = "export")]
        "typst" => crate::export::typst::write(&derivation, &styles.typst, &mut out, stop)?,
        other => {
            return Err(Error::UnknownName {
                what: "format",
                name: other.into(),
                known: super::shared::TEXT_FORMATS,
            });
        }
    }
    Ok(Produced::done(written(&Text { format, text: out })?))
}

/// Runs [`CERTIFICATE`].
#[cfg(feature = "rocq")]
fn run_certificate(
    call: &Call<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Produced, Error> {
    let settings = call.settings;
    let limits = &settings.limits;
    let input = input(call, limits)?;
    let mut out = String::new();
    match input {
        Input::Outcome(outcome) if outcome.verdict.counterexample().is_some() => {
            let options = &settings.export.rocq;
            match outcome
                .verdict
                .counterexample()
                .unwrap_or_else(|| unreachable!("the guard found a countermodel"))
            {
                Counterexample::Kripke(countermodel) => {
                    crate::export::rocq::write_countermodel(
                        countermodel,
                        outcome.logic,
                        options,
                        limits,
                        &mut out,
                        stop,
                    )?;
                }
                Counterexample::Structure(structure) => {
                    crate::export::rocq::write_structure(
                        structure,
                        outcome.logic,
                        options,
                        limits,
                        &mut out,
                        stop,
                    )?;
                }
                Counterexample::KripkeStructure(kripke) => {
                    crate::export::rocq::write_kripke_structure(
                        kripke,
                        outcome.logic,
                        options,
                        limits,
                        &mut out,
                        stop,
                    )?;
                }
            }
        }
        input => {
            let derivation = derivation_of(input, true, call, stop)?;
            drawable(&derivation, limits)?;
            crate::export::rocq::write(&derivation, &settings.export.rocq, &mut out, stop)?;
        }
    }
    Ok(Produced::done(written(&super::shared::Certificate {
        text: out,
    })?))
}

/// Runs [`DUPLICATE`]: the input as it was given.
fn run_duplicate(call: &Call<'_>, _: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    statement(call.input(0), limits)?;
    Ok(Produced::done(call.input(0).to_owned()))
}
