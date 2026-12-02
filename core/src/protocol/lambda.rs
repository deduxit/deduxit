// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The suite of lambda-terms: a term checked, reduced and typed at its
//! principal type, a type's term found, and a type's terms listed and
//! counted. Each operation is a constant of this module, which
//! [`Lambda::only`] offers alone.

use serde::{Deserialize, Serialize};

use super::ordinary::{checked, term_value};
use super::promises::{DECIDES, EXACT, PRINCIPAL, REDUCES, RENDERS, WELL_TYPED};
use super::{
    Ask, Call, Check, Class, Cost, Kind, Offered, Operation, Parameter, Part, Produced, Status,
    Suite, document, object, parameters, written,
};
use crate::lambda::{self, Calculus, InhabitOptions, Inhabitation, ReduceOptions, Term, Typing};
use crate::ordinary::{Logic, Sequent};
use crate::{Error, Limits, Progress};

/// The suite of lambda-terms, with every operation in
/// [`Registry::all`](super::Registry::all), or with some
/// ([`Lambda::only`]).
#[derive(Debug)]
pub struct Lambda {
    /// The operations it offers.
    offered: Offered,
}

impl Lambda {
    /// Returns the suite of lambda-terms offering `operations` alone,
    /// constants of this module ([`CHECK`], [`REDUCE`], …), and the kinds
    /// they take and make. A [`Registry`](super::Registry) of it runs and
    /// reads only those, and a program that names no other operation
    /// links only their code.
    ///
    /// # Panics
    ///
    /// Where an operation is not one of this suite's.
    pub const fn only(operations: &'static [Operation]) -> Self {
        Self {
            offered: Offered::only("lambda", operations),
        }
    }
}

/// The suite of lambda-terms with every operation.
pub(super) static LAMBDA: Lambda = Lambda {
    offered: Offered::every(OPERATIONS, &KINDS),
};

/// Its kinds, each with its reader.
mod kind {
    use super::super::{Kind, Role};

    /// A term.
    pub(super) const TERM: Kind = Kind {
        name: "lambda.term",
        role: Role::Statement,
        form: "typed_term",
        level: Some(23),
        stored: true,
        label: "A lambda-term with its free variables' types, claimed well typed; an untyped one \
                with its free variables, claimed to use them as its calculus allows",
        reader: Some(super::read_term),
    };

    /// A term checked.
    pub(super) const TYPING: Kind = Kind {
        name: "lambda.typing",
        role: Role::Evidence,
        form: "lambda_typing",
        level: Some(23),
        stored: true,
        label: "A lambda-term checked: the type of every node, and its judgement",
        reader: Some(super::read_term),
    };

    /// Whether a type has a term.
    pub(super) const INHABITATION: Kind = Kind {
        name: "lambda.inhabitation",
        role: Role::Evidence,
        form: "lambda_inhabitation",
        level: Some(24),
        stored: true,
        label: "Whether a type has a term: the term, or that it has none",
        reader: Some(super::read_inhabitation),
    };

    /// A type's terms.
    pub(super) const INHABITANTS: Kind = Kind {
        name: "lambda.inhabitants",
        role: Role::Evidence,
        form: "lambda_inhabitants",
        level: Some(24),
        stored: true,
        label: "A type's terms, listed and counted",
        reader: Some(super::read_inhabitants),
    };

    /// A reduction.
    pub(super) const REDUCTION: Kind = Kind {
        name: "lambda.reduction",
        role: Role::Evidence,
        form: "lambda_reduction",
        level: Some(30),
        stored: true,
        label: "A term reduced by β step by step: the term reached, each step's redex and how \
                the reduction ended",
        reader: Some(super::read_reduction),
    };
}

/// Its kinds.
static KINDS: [Kind; 5] = [
    kind::TERM,
    kind::TYPING,
    kind::INHABITATION,
    kind::INHABITANTS,
    kind::REDUCTION,
];

/// The settings keys a check of a term reads: the term's sizes, the
/// check's bounds, and how its judgement is written.
static CHECK_READS: [&str; 5] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.derivation_bytes",
    "limits.work",
    "lambda",
];

/// The settings keys a search for terms reads: the type's sizes, and the
/// bounds of the engines, the read-back and the checker.
static INHABIT_READS: [&str; 5] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.derivation_bytes",
    "limits.work",
    "limits.terms",
];

/// The settings keys a drawing or an export of a typing derivation
/// reads: the check's bounds, the drawing's, how a judgement is written,
/// and the formats' styles.
#[cfg(feature = "export")]
static DRAW_READS: [&str; 8] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.derivation_bytes",
    "limits.work",
    "lambda",
    "export.svg",
    "export.latex",
    "export.typst",
];

/// `lambda.check`: the term checked, with the type of every node and its
/// judgement.
pub const CHECK: Operation = Operation {
    name: "lambda.check",
    from: &[&["lambda.term"]],
    to: "lambda.typing",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &CHECK_READS,
    promise: &WELL_TYPED,
    label: "The term checked",
    runner: Some(run_check),
    checker: Some(check_typing),
    kinds: &[&kind::TERM, &kind::TYPING],
};

/// `lambda.reduce`: the term reduced by β step by step.
pub const REDUCE: Operation = Operation {
    name: "lambda.reduce",
    from: &[&["lambda.term"]],
    to: "lambda.reduction",
    class: Class::Derived,
    cost: Cost::Search,
    parameters: &[
        Parameter {
            name: "strategy",
            values: lambda::Strategy::NAMES,
            default: Some("normal-order"),
            description: "Which redex each step reduces: the leftmost outermost, or the \
                          leftmost innermost",
        },
        Parameter {
            name: "steps",
            values: &[],
            default: Some("1000"),
            description: "The most steps taken, or null for no bound",
        },
        Parameter {
            name: "nodes",
            values: &[],
            default: Some("100000"),
            description: "The most nodes a term a step makes may have, or null for no bound",
        },
    ],
    reads: &CHECK_READS,
    promise: &REDUCES,
    label: "The term reduced step by step",
    runner: Some(run_reduce),
    checker: Some(check_reduction),
    kinds: &[&kind::TERM, &kind::REDUCTION],
};

/// `lambda.infer`: an untyped term typed at its principal type.
pub const INFER: Operation = Operation {
    name: "lambda.infer",
    from: &[&["lambda.term"]],
    to: "lambda.term",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &CHECK_READS,
    promise: &PRINCIPAL,
    label: "The untyped term typed at its principal type",
    runner: Some(run_infer),
    checker: Some(check_principal),
    kinds: &[&kind::TERM],
};

/// `lambda.render`: the term written out, with its judgement.
pub const RENDER: Operation = Operation {
    name: "lambda.render",
    from: &[&["lambda.term"]],
    to: "term",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &CHECK_READS,
    promise: &RENDERS,
    label: "The term written out, with its judgement",
    runner: Some(run_render),
    checker: None,
    kinds: &[&kind::TERM],
};

/// `lambda.inhabit`: a term of a type, or that it has none.
pub const INHABIT: Operation = Operation {
    name: "lambda.inhabit",
    from: &[&["ordinary.sequent"]],
    to: "lambda.inhabitation",
    class: Class::Derived,
    cost: Cost::Search,
    parameters: &[],
    reads: &INHABIT_READS,
    promise: &DECIDES,
    label: "A term of the type, or that it has none",
    runner: Some(run_inhabit),
    checker: Some(check_inhabitation),
    kinds: &[&kind::INHABITATION],
};

/// `lambda.enumerate`: a type's terms, listed and counted.
pub const ENUMERATE: Operation = Operation {
    name: "lambda.enumerate",
    from: &[&["ordinary.sequent"]],
    to: "lambda.inhabitants",
    class: Class::Derived,
    cost: Cost::Search,
    parameters: &[
        Parameter {
            name: "depth",
            values: &[],
            default: Some("8"),
            description: "How deep a term may nest: variables applied inside each other's \
                          arguments",
        },
        Parameter {
            name: "max_terms",
            values: &[],
            default: Some("32"),
            description: "The most terms listed; the count goes on past them",
        },
    ],
    reads: &INHABIT_READS,
    promise: &WELL_TYPED,
    label: "The type's terms, listed and counted",
    runner: Some(run_enumerate),
    checker: Some(check_inhabitants),
    kinds: &[&kind::INHABITANTS],
};

/// `lambda.draw`: a checked term's typing derivation drawn. Needs the
/// cargo feature `export` (on by default).
#[cfg(feature = "export")]
pub const DRAW: Operation = Operation {
    name: "lambda.draw",
    from: &[&["lambda.typing"]],
    to: "drawing",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &DRAW_READS,
    promise: &RENDERS,
    label: "The typing derivation drawn",
    runner: Some(run_draw),
    checker: None,
    kinds: &[&kind::TYPING],
};

/// `lambda.export`: a checked term's typing derivation in LaTeX or Typst.
/// Needs the cargo feature `export` (on by default).
#[cfg(feature = "export")]
pub const EXPORT: Operation = Operation {
    name: "lambda.export",
    from: &[&["lambda.typing"]],
    to: "text",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[Parameter {
        name: "format",
        values: &["latex", "typst"],
        default: Some("latex"),
        description: "The format",
    }],
    reads: &DRAW_READS,
    promise: &RENDERS,
    label: "The typing derivation in a format",
    runner: Some(run_export),
    checker: None,
    kinds: &[&kind::TYPING],
};

/// `lambda.duplicate`: a copy of a term, the user's from then on.
pub const DUPLICATE: Operation = Operation {
    name: "lambda.duplicate",
    from: &[&["lambda.term"]],
    to: "lambda.term",
    class: Class::Copy,
    cost: Cost::Instant,
    parameters: &[],
    reads: &super::SIZES,
    promise: &EXACT,
    label: "A copy",
    runner: Some(run_duplicate),
    checker: None,
    kinds: &[&kind::TERM],
};

/// Its operations.
static OPERATIONS: &[Operation] = &[
    CHECK,
    REDUCE,
    INFER,
    RENDER,
    INHABIT,
    ENUMERATE,
    #[cfg(feature = "export")]
    DRAW,
    #[cfg(feature = "export")]
    EXPORT,
    DUPLICATE,
];

/// A statement as written: the term's document and how it was typed.
#[derive(Serialize)]
struct Statement<'a> {
    /// The term's document.
    #[serde(flatten)]
    term: &'a Term,
    /// The term as typed.
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<&'a str>,
}

/// Returns a reduction's document as this build writes it: one written
/// below level 32 spells the strategy and the term's calculus with `_`
/// (`normal_order`), and is the same reduction.
fn written_now(mut reduction: serde_json::Value) -> serde_json::Value {
    /// Writes a name again as this build spells it, where `T` reads it.
    fn respelt<T: serde::de::DeserializeOwned + serde::Serialize>(
        name: Option<&mut serde_json::Value>,
    ) {
        if let Some(name) = name
            && let Ok(read) = serde_json::from_value::<T>(name.clone())
            && let Ok(now) = serde_json::to_value(read)
        {
            *name = now;
        }
    }
    if let Some(keys) = reduction.as_object_mut()
        && keys.get("version").is_some_and(serde_json::Value::is_u64)
    {
        keys.insert("version".to_owned(), crate::wire::RELEASE_0_9.into());
        respelt::<lambda::Strategy>(keys.get_mut("strategy"));
        respelt::<Calculus>(
            keys.get_mut("term")
                .and_then(serde_json::Value::as_object_mut)
                .and_then(|term| term.get_mut("calculus")),
        );
    }
    reduction
}

/// Reads a term's text in a calculus and writes it as a statement.
pub(super) fn typed_statement(
    text: &str,
    calculus: Calculus,
    limits: &Limits,
) -> Result<String, Error> {
    let term = Term::parse(text, calculus, limits)?;
    written(&Statement {
        term: &term,
        text: Some(text),
    })
}

/// A checked term as written: the term's document, the type of every
/// node and the judgement.
#[derive(Serialize)]
struct Typed<'a> {
    /// The term's document.
    #[serde(flatten)]
    term: &'a Term,
    /// The type of every node.
    typing: &'a Typing,
    /// The judgement with every type.
    judgement: String,
}

/// What a check reads of a checked term's value besides the term.
#[derive(Deserialize)]
struct TypedKeys {
    /// The type of every node.
    typing: serde_json::Value,
}

/// What a check and a summary read of an answer about a type.
#[derive(Deserialize)]
struct Answer {
    /// `inhabited`, `empty` or `unknown`.
    #[serde(default)]
    verdict: Option<String>,
    /// The term, for `inhabited`.
    #[serde(default)]
    term: Option<serde_json::Value>,
    /// The count, for a list of terms.
    #[serde(default)]
    count: Option<CountForm>,
    /// The terms listed.
    #[serde(default)]
    terms: Vec<serde_json::Value>,
}

/// A count as written.
#[derive(Deserialize)]
struct CountForm {
    /// `exactly`, `infinite` or `at_least`.
    kind: String,
    /// The number, where there is one.
    #[serde(default)]
    count: Option<u64>,
}

/// What a summary reads of a reduction.
#[derive(Deserialize)]
struct Reduced {
    /// The steps.
    steps: Vec<serde_json::Value>,
    /// How it ended.
    end: String,
}

/// Returns the typing derivation of a checked term's value, laid out
/// for the exports.
#[cfg(feature = "export")]
fn drawing_of(
    value: &str,
    settings: &crate::Settings,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<lambda::Drawing, Error> {
    let term: Term = document(value, &settings.limits)?;
    lambda::Drawing::new(&term, &settings.lambda, &settings.limits, stop)
}

/// The parameters of `lambda.enumerate`.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Bounds {
    /// How deep a term may nest.
    depth: Option<u32>,
    /// The most terms listed.
    max_terms: Option<u32>,
}

/// Reads a type: an ordinary statement claimed in intuitionistic logic,
/// whose formula right of `⊢` is the type and whose formulas left of it
/// are the free variables' types.
fn type_of(value: &str, limits: &Limits) -> Result<Sequent, Error> {
    let (sequent, logic) = super::ordinary::statement(value, limits)?;
    if logic == Logic::Intuitionistic {
        Ok(sequent)
    } else {
        Err(Error::InvalidOption {
            key: "logic",
            message: format!(
                "a type is a formula of intuitionistic logic, not of {} logic",
                logic.name()
            ),
        })
    }
}

/// Reads a term out of a JSON value.
fn term_in(value: &serde_json::Value, limits: &Limits) -> Result<Term, Error> {
    document(&value.to_string(), limits)
}

/// Checks a term found for a type: well typed, and of that type with
/// those free variables.
fn holds(
    term: &Term,
    sequent: &Sequent,
    limits: &Limits,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Part, Error> {
    if term.calculus() != Calculus::Simple {
        return Ok(Part {
            name: "calculus".to_owned(),
            status: Status::Failed,
            verdict: None,
        });
    }
    let part = checked("typing", term.check(limits, &mut *stop).map(drop))?;
    if part.status != Status::Held {
        return Ok(part);
    }
    Ok(Part {
        name: "type".to_owned(),
        status: if lambda::has_type(term, sequent) {
            Status::Held
        } else {
            Status::Failed
        },
        verdict: None,
    })
}

/// The parameter of a statement: the calculus.
static PARAMETER: Parameter = Parameter::new(
    "calculus",
    Calculus::NAMES,
    Some("simple"),
    "The calculus the term is typed in, or an untyped calculus.",
);

impl Suite for Lambda {
    fn name(&self) -> &'static str {
        "lambda"
    }

    fn label(&self) -> &'static str {
        "Lambda-terms"
    }

    fn parameter(&self) -> Option<&'static Parameter> {
        Some(&PARAMETER)
    }

    fn statement(&self, text: &str, calculus: &str, limits: &Limits) -> Result<String, Error> {
        typed_statement(text, calculus.parse()?, limits)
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

/// Reads a term, or a checked term, and writes it.
fn read_term(value: &str, limits: &Limits) -> Result<String, Error> {
    let term: Term = document(value, limits)?;
    Ok(term.to_string())
}

/// Reads a reduction and says how it ended.
fn read_reduction(value: &str, _: &Limits) -> Result<String, Error> {
    let reduced: Reduced = object(value, "lambda reduction")?;
    let steps = match reduced.steps.len() {
        1 => "1 step".to_owned(),
        n => format!("{n} steps"),
    };
    Ok(match reduced.end.as_str() {
        "normal_form" => format!("Normal form after {steps}"),
        _ => format!("Not finished after {steps}"),
    })
}

/// Reads an answer to whether a type has a term and says it.
fn read_inhabitation(value: &str, _: &Limits) -> Result<String, Error> {
    let answer: Answer = object(value, "lambda inhabitation")?;
    Ok(match answer.verdict.as_deref() {
        Some("inhabited") => "Has a term".to_owned(),
        Some("empty") => "Has no term".to_owned(),
        _ => "Not decided".to_owned(),
    })
}

/// Reads a type's terms and says how many there are.
fn read_inhabitants(value: &str, _: &Limits) -> Result<String, Error> {
    let answer: Answer = object(value, "lambda inhabitants")?;
    let count = answer.count.ok_or_else(|| Error::Json {
        form: "lambda inhabitants",
        message: "missing field `count`".to_owned(),
    })?;
    Ok(match (count.kind.as_str(), count.count) {
        ("exactly", Some(1)) => "Exactly 1 term".to_owned(),
        ("exactly", Some(n)) => format!("Exactly {n} terms"),
        ("infinite", _) => "Infinitely many terms".to_owned(),
        (_, n) => format!("At least {} terms", n.unwrap_or(0)),
    })
}

/// Runs [`CHECK`].
fn run_check(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let settings = call.settings;
    let limits = &settings.limits;
    let term: Term = document(call.input(0), limits)?;
    let typing = term.check(limits, &mut *stop)?;
    let mut judgement = String::new();
    let options = settings.lambda.with_types(true);
    term.write_judgement(&mut judgement, &options, limits, &mut *stop)?;
    Ok(Produced::done(written(&Typed {
        term: &term,
        typing: &typing,
        judgement,
    })?))
}

/// Runs [`REDUCE`].
fn run_reduce(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let term: Term = document(call.input(0), limits)?;
    let options: ReduceOptions = parameters(call)?;
    let reduced = term.reduce(&options, limits, &mut *stop, |_, _| {})?;
    Ok(Produced::done(written(&reduced)?))
}

/// Runs [`INFER`].
fn run_infer(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let term: Term = document(call.input(0), limits)?;
    Ok(Produced::done(written(
        &term.principal_type(limits, &mut *stop)?,
    )?))
}

/// Runs [`RENDER`].
fn run_render(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let term: Term = document(call.input(0), &call.settings.limits)?;
    Ok(Produced::done(term_value(&term, call.settings, stop)?))
}

/// Runs [`INHABIT`].
fn run_inhabit(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let sequent = type_of(call.input(0), limits)?;
    let answer = lambda::inhabit(&sequent, limits, &mut *stop)?;
    let limit = match &answer {
        Inhabitation::Unknown(reason) => Some(super::Limit::from(reason)),
        _ => None,
    };
    Ok(Produced {
        value: written(&answer)?,
        limit,
    })
}

/// Runs [`ENUMERATE`].
fn run_enumerate(
    call: &Call<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let sequent = type_of(call.input(0), limits)?;
    let bounds: Bounds = parameters(call)?;
    let defaults = InhabitOptions::default();
    let options = defaults
        .with_depth(bounds.depth.unwrap_or(defaults.depth))
        .with_max_terms(bounds.max_terms.unwrap_or(defaults.max_terms));
    let found = lambda::enumerate(&sequent, &options, limits, &mut *stop)?;
    Ok(Produced::done(written(&found)?))
}

/// Runs [`DRAW`].
#[cfg(feature = "export")]
fn run_draw(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let settings = call.settings;
    let drawing = drawing_of(call.input(0), settings, &mut *stop)?;
    let mut svg = String::new();
    crate::export::svg::write(&drawing, &settings.export.svg, &mut svg, &mut *stop)?;
    Ok(Produced::done(written(&super::shared::Drawing { svg })?))
}

/// Runs [`EXPORT`].
#[cfg(feature = "export")]
fn run_export(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let settings = call.settings;
    let drawing = drawing_of(call.input(0), settings, &mut *stop)?;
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
    Ok(Produced::done(written(&super::shared::Text {
        format,
        text,
    })?))
}

/// Runs [`DUPLICATE`]: the input as it was given.
fn run_duplicate(call: &Call<'_>, _: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    document::<Term>(call.input(0), &call.settings.limits)?;
    Ok(Produced::done(call.input(0).to_owned()))
}

/// Checks [`CHECK`]'s output: the term given, with the typing the
/// checker gives it.
fn check_typing(
    call: &Call<'_>,
    output: &str,
    _: &mut Ask<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let promise = call.operation.promise;
    let limits = &call.settings.limits;
    let given: Term = document(call.input(0), limits)?;
    let term: Term = document(output, limits)?;
    if term != given {
        return Ok(Check::whole(promise, Status::Failed));
    }
    let typing = match term.check(limits, &mut *stop) {
        Ok(typing) => typing,
        Err(error) => {
            let part = checked("typing", Err(error))?;
            return Ok(Check::whole(promise, part.status));
        }
    };
    let keys: TypedKeys = object(output, "lambda typing")?;
    let again = serde_json::to_value(&typing).ok();
    let status = if again.as_ref() == Some(&keys.typing) {
        Status::Held
    } else {
        Status::Failed
    };
    Ok(Check::whole(promise, status))
}

/// Checks [`REDUCE`]'s output: the reduction made again.
fn check_reduction(
    call: &Call<'_>,
    output: &str,
    _: &mut Ask<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let promise = call.operation.promise;
    let limits = &call.settings.limits;
    let term: Term = document(call.input(0), limits)?;
    let options: ReduceOptions = parameters(call)?;
    let again = match term.reduce(&options, limits, &mut *stop, |_, _| {}) {
        Ok(again) => written(&again)?,
        Err(error) => {
            let part = checked("reduction", Err(error))?;
            return Ok(Check::whole(promise, part.status));
        }
    };
    let same = serde_json::from_str::<serde_json::Value>(output)
        .ok()
        .map(written_now)
        == serde_json::from_str::<serde_json::Value>(&again).ok();
    let status = if same { Status::Held } else { Status::Failed };
    Ok(Check::whole(promise, status))
}

/// Checks [`INFER`]'s output: well typed, and the principal type found
/// again.
fn check_principal(
    call: &Call<'_>,
    output: &str,
    _: &mut Ask<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let promise = call.operation.promise;
    let limits = &call.settings.limits;
    let given: Term = document(call.input(0), limits)?;
    let typed: Term = document(output, limits)?;
    let part = checked("typing", typed.check(limits, &mut *stop).map(drop))?;
    if part.status != Status::Held {
        return Ok(Check::whole(promise, part.status));
    }
    let status = match given.principal_type(limits, &mut *stop) {
        Ok(again) if again == typed => Status::Held,
        Ok(_) => Status::Failed,
        Err(error) => checked("principal type", Err(error))?.status,
    };
    Ok(Check::whole(promise, status))
}

/// Checks [`INHABIT`]'s output: the term found holds the type.
fn check_inhabitation(
    call: &Call<'_>,
    output: &str,
    _: &mut Ask<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let promise = call.operation.promise;
    let limits = &call.settings.limits;
    let sequent = type_of(call.input(0), limits)?;
    let answer: Answer = object(output, "lambda inhabitation")?;
    let status = match (answer.verdict.as_deref(), &answer.term) {
        (Some("inhabited"), Some(term)) => {
            holds(&term_in(term, limits)?, &sequent, limits, stop)?.status
        }
        // The engines checked the countermodel, or LJT's search was
        // exhaustive; the value holds no evidence to check.
        (Some("empty"), _) => Status::Recorded,
        (Some("unknown"), _) => Status::None,
        _ => Status::Failed,
    };
    Ok(Check::whole(promise, status))
}

/// Checks [`ENUMERATE`]'s output: each term listed holds the type.
fn check_inhabitants(
    call: &Call<'_>,
    output: &str,
    _: &mut Ask<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let promise = call.operation.promise;
    let limits = &call.settings.limits;
    let sequent = type_of(call.input(0), limits)?;
    let answer: Answer = object(output, "lambda inhabitants")?;
    let mut status = Status::Held;
    for term in &answer.terms {
        let part = holds(&term_in(term, limits)?, &sequent, limits, stop)?;
        if part.status != Status::Held {
            status = part.status;
            break;
        }
    }
    Ok(Check::whole(promise, status))
}
