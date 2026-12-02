// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The suite of calculi given as data: a derivation step by step in a
//! rule file's calculus, and an ordinary derivation as one in LK, LJ or
//! LM. Each operation is a constant of this module, which
//! [`Rules::only`] offers alone.

use serde::{Deserialize, Serialize};

use super::ordinary::checked;
#[cfg(feature = "export")]
use super::promises::RENDERS;
use super::promises::{EXACT, PROVES};
#[cfg(feature = "export")]
use super::shared::Text;
use super::{
    Ask, Call, Check, Class, Cost, Kind, Offered, Operation, Produced, Suite, document, object,
    written,
};
#[cfg(feature = "export")]
use super::{Parameter, parameters};
use crate::rules::{Calculus, Derivation, Interactive};
use crate::{Error, Limits, Progress};

/// The suite of calculi given as data, with every operation in
/// [`Registry::all`](super::Registry::all), or with some
/// ([`Rules::only`]).
#[derive(Debug)]
pub struct Rules {
    /// The operations it offers.
    offered: Offered,
}

impl Rules {
    /// Returns the suite of calculi given as data offering `operations`
    /// alone, constants of this module ([`START`], [`DERIVATION`], …), and
    /// the kinds they take and make; with none, it proves step by step
    /// ([`Suite::session`]) and offers no operation. A
    /// [`Registry`](super::Registry) of it runs and reads only those, and a
    /// program that names no other operation links only their code.
    ///
    /// # Panics
    ///
    /// Where an operation is not one of this suite's.
    pub const fn only(operations: &'static [Operation]) -> Self {
        Self {
            offered: Offered::only("rules", operations),
        }
    }
}

/// The suite of calculi given as data with every operation.
pub(super) static RULES: Rules = Rules {
    offered: Offered::every(OPERATIONS, &KINDS),
};

/// Its kinds, each with its reader.
mod kind {
    use super::super::{Kind, Role};

    /// A rule file.
    pub(super) const CALCULUS: Kind = Kind {
        name: "rules.calculus",
        role: Role::Definition,
        form: "calculus",
        level: Some(15),
        stored: true,
        label: "A calculus given as a rule file",
        reader: Some(super::read_calculus),
    };

    /// A sequent to derive.
    pub(super) const SEQUENT: Kind = Kind {
        name: "rules.sequent",
        role: Role::Statement,
        form: "rules_statement",
        level: None,
        stored: true,
        label: "A sequent to derive in a calculus given as data, with its assumptions",
        reader: Some(super::read_statement),
    };

    /// A session.
    pub(super) const SESSION: Kind = Kind {
        name: "rules.session",
        role: Role::Work,
        form: "rules_session",
        level: Some(17),
        stored: true,
        label: "A derivation in progress in a calculus given as data",
        reader: Some(super::read_session),
    };

    /// A derivation.
    pub(super) const DERIVATION: Kind = Kind {
        name: "rules.derivation",
        role: Role::Evidence,
        form: "rules_derivation",
        level: Some(15),
        stored: true,
        label: "A derivation in a calculus given as data",
        reader: Some(super::read_derivation),
    };
}

/// Its kinds.
static KINDS: [Kind; 4] = [
    kind::CALCULUS,
    kind::SEQUENT,
    kind::SESSION,
    kind::DERIVATION,
];

/// The settings keys a session's derivation reads.
static FINISH_READS: [&str; 4] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.work",
];

/// The settings keys a draw reads.
#[cfg(feature = "export")]
static DRAW_READS: [&str; 8] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.derivation_bytes",
    "limits.work",
    "view",
    "export.svg",
    "export.fitch",
];

/// The settings keys an export reads.
#[cfg(feature = "export")]
static EXPORT_READS: [&str; 9] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.derivation_bytes",
    "limits.work",
    "view",
    "export.latex",
    "export.typst",
    "export.fitch",
];

/// `rules.start`: a derivation step by step of a sequent in a rule file's
/// calculus.
pub const START: Operation = Operation {
    name: "rules.start",
    from: &[&["rules.calculus"], &["rules.sequent"]],
    to: "rules.session",
    class: Class::Work,
    cost: Cost::Instant,
    parameters: &[],
    reads: &super::START,
    promise: &EXACT,
    label: "A derivation step by step",
    runner: Some(run_start),
    checker: None,
    kinds: &[&kind::CALCULUS, &kind::SEQUENT, &kind::SESSION],
};

/// `rules.derivation`: a finished session's derivation.
pub const DERIVATION: Operation = Operation {
    name: "rules.derivation",
    from: &[&["rules.session"]],
    to: "rules.derivation",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &FINISH_READS,
    promise: &PROVES,
    label: "The derivation",
    runner: Some(run_derivation),
    checker: Some(check_session_derivation),
    kinds: &[&kind::SESSION, &kind::DERIVATION],
};

/// `rules.from_ordinary`: an ordinary derivation as one in the rule file
/// of LK, LJ or LM.
pub const FROM_ORDINARY: Operation = Operation {
    name: "rules.from_ordinary",
    from: &[&["ordinary.derivation"]],
    to: "rules.derivation",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &FINISH_READS,
    promise: &PROVES,
    label: "The derivation in LK, LJ or LM as rule files",
    runner: Some(run_from_ordinary),
    checker: Some(check_from_ordinary),
    kinds: &[&kind::DERIVATION],
};

/// `rules.draw`: a session's derivation drawn. Needs the cargo feature
/// `export` (on by default).
#[cfg(feature = "export")]
pub const DRAW: Operation = Operation {
    name: "rules.draw",
    from: &[&["rules.session"]],
    to: "drawing",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &DRAW_READS,
    promise: &RENDERS,
    label: "A drawing",
    runner: Some(run_draw),
    checker: None,
    kinds: &[&kind::SESSION],
};

/// `rules.export`: a session's derivation in LaTeX or Typst. Needs the
/// cargo feature `export` (on by default).
#[cfg(feature = "export")]
pub const EXPORT: Operation = Operation {
    name: "rules.export",
    from: &[&["rules.session"]],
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
    label: "An export",
    runner: Some(run_export),
    checker: None,
    kinds: &[&kind::SESSION],
};

/// `rules.duplicate`: a copy of a sequent, the user's from then on.
pub const DUPLICATE: Operation = Operation {
    name: "rules.duplicate",
    from: &[&["rules.sequent"]],
    to: "rules.sequent",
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
    START,
    DERIVATION,
    FROM_ORDINARY,
    #[cfg(feature = "export")]
    DRAW,
    #[cfg(feature = "export")]
    EXPORT,
    DUPLICATE,
];

/// A sequent of a calculus given as data: text the calculus reads.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Statement {
    /// The sequent to derive.
    goal: String,
    /// The hypotheses it may be derived from, each a sequent.
    #[serde(default)]
    assumptions: Vec<String>,
}

/// Returns a built-in rule file by its calculus's name.
fn built_in(name: &str) -> Option<&'static str> {
    crate::rules::BUILT_IN
        .iter()
        .find(|(known, _)| *known == name)
        .map(|&(_, text)| text)
}

/// Writes a session's derivation as the settings' layout draws it, with
/// `write` given the drawable.
#[cfg(feature = "export")]
fn drawn(
    session: &Interactive,
    call: &Call<'_>,
    write: impl FnOnce(crate::export::Drawable<'_>) -> Result<(), Error>,
) -> Result<(), Error> {
    let settings = call.settings;
    let calculus = session.calculus();
    if settings.view.layout == crate::view::Layout::Fitch {
        // A session's Fitch proof opens every subproof with its
        // hypotheses, cited or not.
        let (derivation, _) = session.fitch_derivation()?;
        let fitch = crate::rules::Fitch::new(
            calculus,
            &derivation,
            &settings.export.fitch,
            &settings.limits,
        )?;
        write((&fitch).into())
    } else {
        let derivation = session.derivation()?;
        let drawing = crate::rules::Drawing::new(calculus, &derivation, &settings.limits)?;
        write((&drawing).into())
    }
}

impl Suite for Rules {
    fn session(&self) -> Option<&'static dyn super::Session> {
        Some(&super::RulesSession)
    }

    fn name(&self) -> &'static str {
        "rules"
    }

    fn label(&self) -> &'static str {
        "Custom calculus"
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

/// Reads a rule file and writes its calculus's name.
fn read_calculus(value: &str, limits: &Limits) -> Result<String, Error> {
    Ok(document::<Calculus>(value, limits)?.name().to_owned())
}

/// Reads a statement and writes its goal.
fn read_statement(value: &str, _: &Limits) -> Result<String, Error> {
    Ok(object::<Statement>(value, "rules statement")?.goal)
}

/// Reads a session and says how many goals are open.
fn read_session(value: &str, limits: &Limits) -> Result<String, Error> {
    let session: Interactive = document(value, limits)?;
    Ok(match session.goals().count() {
        0 => "Derived".to_owned(),
        1 => "1 open goal".to_owned(),
        goals => format!("{goals} open goals"),
    })
}

/// Reads a derivation.
fn read_derivation(value: &str, limits: &Limits) -> Result<String, Error> {
    document::<Derivation>(value, limits)?;
    Ok("A derivation".to_owned())
}

/// Runs [`START`].
fn run_start(call: &Call<'_>, _: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let calculus: Calculus = document(call.input(0), limits)?;
    let statement: Statement = object(call.input(1), "rules statement")?;
    let assumptions: Vec<&str> = statement.assumptions.iter().map(String::as_str).collect();
    Ok(Produced::done(written(&Interactive::within(
        calculus,
        &statement.goal,
        &assumptions,
        limits,
    )?)?))
}

/// Runs [`DERIVATION`].
fn run_derivation(
    call: &Call<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Produced, Error> {
    let session: Interactive = document(call.input(0), &call.settings.limits)?;
    Ok(Produced::done(written(&session.finished(stop)?)?))
}

/// Runs [`FROM_ORDINARY`].
fn run_from_ordinary(
    call: &Call<'_>,
    _: &mut dyn FnMut(Progress) -> bool,
) -> Result<Produced, Error> {
    let derivation: crate::ordinary::Derivation = document(call.input(0), &call.settings.limits)?;
    Ok(Produced::done(written(&Derivation::from_ordinary(
        &derivation,
    )?)?))
}

/// Runs [`DRAW`].
#[cfg(feature = "export")]
fn run_draw(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let settings = call.settings;
    let session: Interactive = document(call.input(0), &settings.limits)?;
    let mut svg = String::new();
    drawn(&session, call, |drawable| {
        crate::export::svg::write(drawable, &settings.export.svg, &mut svg, &mut *stop)
    })?;
    Ok(Produced::done(written(&super::shared::Drawing { svg })?))
}

/// Runs [`EXPORT`].
#[cfg(feature = "export")]
fn run_export(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let settings = call.settings;
    let session: Interactive = document(call.input(0), &settings.limits)?;
    let p: super::shared::Format = parameters(call)?;
    let format = p.format.unwrap_or_else(|| "latex".to_owned());
    let styles = &settings.export;
    let mut out = String::new();
    drawn(&session, call, |drawable| match format.as_str() {
        "latex" => crate::export::latex::write(drawable, &styles.latex, &mut out, &mut *stop),
        "typst" => crate::export::typst::write(drawable, &styles.typst, &mut out, &mut *stop),
        other => Err(Error::UnknownName {
            what: "format",
            name: other.into(),
            known: super::shared::DRAWN_FORMATS,
        }),
    })?;
    Ok(Produced::done(written(&Text { format, text: out })?))
}

/// Runs [`DUPLICATE`]: the input as it was given.
fn run_duplicate(call: &Call<'_>, _: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    object::<Statement>(call.input(0), "rules statement")?;
    Ok(Produced::done(call.input(0).to_owned()))
}

/// Checks [`DERIVATION`]'s output: a derivation in the session's
/// calculus.
fn check_session_derivation(
    call: &Call<'_>,
    output: &str,
    _: &mut Ask<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let limits = &call.settings.limits;
    let derivation: Derivation = document(output, limits)?;
    let session: Interactive = document(call.input(0), limits)?;
    let part = checked(
        "derivation",
        derivation.check(session.calculus(), limits, stop),
    )?;
    Ok(Check::whole(call.operation.promise, part.status))
}

/// Checks [`FROM_ORDINARY`]'s output: a derivation in the built-in rule
/// file of the ordinary derivation's calculus.
fn check_from_ordinary(
    call: &Call<'_>,
    output: &str,
    _: &mut Ask<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let limits = &call.settings.limits;
    let derivation: Derivation = document(output, limits)?;
    let from: crate::ordinary::Derivation = document(call.input(0), limits)?;
    let text = built_in(from.logic().calculus()).ok_or_else(|| Error::UnknownName {
        what: "calculus",
        name: from.logic().calculus().into(),
        known: &["LK", "LJ", "LM"],
    })?;
    let calculus: Calculus = document(text, limits)?;
    let part = checked("derivation", derivation.check(&calculus, limits, stop))?;
    Ok(Check::whole(call.operation.promise, part.status))
}
