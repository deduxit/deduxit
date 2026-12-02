// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The linear suite: a sequent proved or refuted in a mode, a proof
//! step by step, its proof net, its cuts eliminated, and its renderings.
//! Each operation is a constant of this module, which [`Linear::only`]
//! offers alone.

use serde::{Deserialize, Serialize};

use super::ordinary::{checked, term_value};
use super::promises::{DECIDES, EXACT, PROVES, RENDERS};
use super::shared::Text;
use super::{
    Ask, Call, Check, Class, Cost, Kind, Limit, Offered, Operation, Parameter, Part, Produced,
    Status, Suite, Verdict, document, kinds, object, parameters, verdict_of, written,
};
use crate::linear::nets::{Net, ProofStructure};
use crate::linear::occurrences::reading::Position;
use crate::linear::search::{Outcome, Verdict as Found};
use crate::linear::{Document, DocumentForm, IllSequent, Interactive, Mode, Proof, Sequent};
use crate::session::GoalId;
use crate::{Error, Limits, Progress};

/// The linear suite, with every operation in
/// [`Registry::all`](super::Registry::all), or with some
/// ([`Linear::only`]).
#[derive(Debug)]
pub struct Linear {
    /// The operations it offers.
    offered: Offered,
}

impl Linear {
    /// Returns the linear suite offering `operations` alone, constants of
    /// this module ([`PROVE`], [`START`], …), and the kinds they take and
    /// make; with none, it proves step by step ([`Suite::session`]) and
    /// offers no operation. A [`Registry`](super::Registry) of it runs and
    /// reads only those, and a program that names no other operation links
    /// only their code.
    ///
    /// # Panics
    ///
    /// Where an operation is not one of this suite's.
    pub const fn only(operations: &'static [Operation]) -> Self {
        Self {
            offered: Offered::only("linear", operations),
        }
    }
}

/// The linear suite with every operation.
pub(super) static LINEAR: Linear = Linear {
    offered: Offered::every(OPERATIONS, &KINDS),
};

/// Its kinds, each with its reader.
mod kind {
    use super::super::{Kind, Role};

    /// A statement.
    pub(super) const SEQUENT: Kind = Kind {
        name: "linear.sequent",
        role: Role::Statement,
        form: "linear_statement",
        level: Some(1),
        stored: true,
        label: "A sequent of linear logic, claimed in a mode",
        reader: Some(super::read_statement),
    };

    /// A session.
    pub(super) const SESSION: Kind = Kind {
        name: "linear.session",
        role: Role::Work,
        form: "session",
        level: Some(1),
        stored: true,
        label: "A proof of linear logic in progress",
        reader: Some(super::read_session),
    };

    /// An outcome.
    pub(super) const OUTCOME: Kind = Kind {
        name: "linear.outcome",
        role: Role::Evidence,
        form: "outcome",
        level: Some(1),
        stored: true,
        label: "A sequent decided: proved with a proof, or unprovable with a refutation",
        reader: Some(super::read_outcome),
    };

    /// A proof.
    pub(super) const PROOF: Kind = Kind {
        name: "linear.proof",
        role: Role::Evidence,
        form: "proof",
        level: Some(1),
        stored: true,
        label: "A proof of linear logic",
        reader: Some(super::read_proof),
    };

    /// A proof net.
    pub(super) const NET: Kind = Kind {
        name: "linear.net",
        role: Role::Evidence,
        form: "net",
        level: Some(1),
        stored: true,
        label: "A proof net",
        reader: Some(super::read_net),
    };
}

/// Its kinds.
static KINDS: [Kind; 5] = [
    kind::SEQUENT,
    kind::SESSION,
    kind::OUTCOME,
    kind::PROOF,
    kind::NET,
];

/// The settings keys a proof's check reads.
static PROOF_READS: [&str; 4] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.work",
];

/// The settings keys a cut elimination reads.
static ELIMINATE_READS: [&str; 5] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.work",
    "linear.cut",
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

/// `linear.prove`: a sequent proved or refuted in its mode.
pub const PROVE: Operation = Operation {
    name: "linear.prove",
    from: &[&["linear.sequent"]],
    to: "linear.outcome",
    class: Class::Derived,
    cost: Cost::Search,
    parameters: &[],
    reads: &super::SEARCH,
    promise: &DECIDES,
    label: "A search",
    runner: Some(run_prove),
    checker: Some(check_decides),
    kinds: &[&kind::SEQUENT, &kind::OUTCOME],
};

/// `linear.start`: a proof step by step of a sequent.
pub const START: Operation = Operation {
    name: "linear.start",
    from: &[&["linear.sequent"]],
    to: "linear.session",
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

/// `linear.goal`: a session's goal as a sequent of its own.
pub const GOAL: Operation = Operation {
    name: "linear.goal",
    from: &[&["linear.session"]],
    to: "linear.sequent",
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

/// `linear.proof`: a finished session's proof.
pub const PROOF: Operation = Operation {
    name: "linear.proof",
    from: &[&["linear.session"]],
    to: "linear.proof",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &PROOF_READS,
    promise: &PROVES,
    label: "The proof",
    runner: Some(run_proof),
    checker: Some(check_proof),
    kinds: &[&kind::SESSION, &kind::PROOF],
};

/// `linear.net`: a proof's proof net.
pub const NET: Operation = Operation {
    name: "linear.net",
    from: &[&["linear.proof"]],
    to: "linear.net",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &PROOF_READS,
    promise: &PROVES,
    label: "The proof net",
    runner: Some(run_net),
    checker: Some(check_net),
    kinds: &[&kind::PROOF, &kind::NET],
};

/// `linear.eliminate`: a proof with its cuts eliminated.
pub const ELIMINATE: Operation = Operation {
    name: "linear.eliminate",
    from: &[&["linear.proof"]],
    to: "linear.proof",
    class: Class::Derived,
    cost: Cost::Search,
    parameters: &[],
    reads: &ELIMINATE_READS,
    promise: &PROVES,
    label: "The cuts eliminated",
    runner: Some(run_eliminate),
    checker: Some(check_proof),
    kinds: &[&kind::PROOF],
};

/// `linear.term`: a proof read as a lambda-term.
pub const TERM: Operation = Operation {
    name: "linear.term",
    from: &[&["linear.session", "linear.proof"]],
    to: "term",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &TERM_READS,
    promise: &RENDERS,
    label: "The lambda-term",
    runner: Some(run_term),
    checker: None,
    kinds: &[&kind::SESSION, &kind::PROOF],
};

/// `linear.draw`: a proof, a session or a net drawn. Needs the cargo feature
/// `export` (on by default).
#[cfg(feature = "export")]
pub const DRAW: Operation = Operation {
    name: "linear.draw",
    from: &[&["linear.session", "linear.proof", "linear.net"]],
    to: "drawing",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &DRAW_READS,
    promise: &RENDERS,
    label: "A drawing",
    runner: Some(run_draw),
    checker: None,
    kinds: &[&kind::SESSION, &kind::PROOF, &kind::NET],
};

/// `linear.export`: a proof or a session as text, LaTeX or Typst.
pub const EXPORT: Operation = Operation {
    name: "linear.export",
    from: &[&["linear.session", "linear.proof"]],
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
    kinds: &[&kind::SESSION, &kind::PROOF],
};

/// `linear.certificate`: a proof's or an outcome's Rocq certificate. Needs
/// the cargo feature `rocq` (on by default).
#[cfg(feature = "rocq")]
pub const CERTIFICATE: Operation = Operation {
    name: "linear.certificate",
    from: &[&["linear.proof", "linear.outcome"]],
    to: "certificate",
    class: Class::Derived,
    cost: Cost::Instant,
    parameters: &[],
    reads: &CERTIFICATE_READS,
    promise: &super::promises::CERTIFIES,
    label: "A Rocq certificate",
    runner: Some(run_certificate),
    checker: Some(super::certifies),
    kinds: &[&kind::PROOF, &kind::OUTCOME],
};

/// `linear.duplicate`: a copy of a statement, the user's from then on.
pub const DUPLICATE: Operation = Operation {
    name: "linear.duplicate",
    from: &[&["linear.sequent"]],
    to: "linear.sequent",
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
    PROVE,
    START,
    GOAL,
    PROOF,
    NET,
    ELIMINATE,
    TERM,
    #[cfg(feature = "export")]
    DRAW,
    EXPORT,
    #[cfg(feature = "rocq")]
    CERTIFICATE,
    DUPLICATE,
];

/// The keys a statement adds to its sequent's document, and the key that
/// tells an intuitionistic sequent's document.
#[derive(Deserialize)]
struct Claim {
    /// The mode's name.
    mode: String,
    /// An intuitionistic sequent's hypotheses.
    hypotheses: Option<serde::de::IgnoredAny>,
}

/// A statement as written: the one-sided sequent's document with its mode.
#[derive(Serialize)]
struct Statement<'a> {
    /// The sequent's document.
    #[serde(flatten)]
    sequent: &'a Sequent,
    /// The mode it is claimed in.
    mode: Mode,
    /// The sequent as typed.
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<&'a str>,
}

/// Reads a statement: its one-sided sequent and its mode. An
/// intuitionistic sequent's document reads as its lowering.
fn statement(value: &str, limits: &Limits) -> Result<(Sequent, Mode), Error> {
    let claim: Claim = object(value, "linear statement")?;
    let mode: Mode = claim.mode.parse()?;
    let sequent = if claim.hypotheses.is_some() {
        document::<IllSequent>(value, limits)?.into_sequent()
    } else {
        document(value, limits)?
    };
    Ok((sequent, mode))
}

/// Writes a statement.
pub(super) fn write_statement(sequent: &Sequent, mode: Mode) -> Result<String, Error> {
    typed_statement(sequent, mode, None)
}

/// Writes a statement with the text it was typed as.
pub(super) fn typed_statement(
    sequent: &Sequent,
    mode: Mode,
    text: Option<&str>,
) -> Result<String, Error> {
    written(&Statement {
        sequent,
        mode,
        text,
    })
}

/// What an input of several kinds is.
enum Input {
    /// A session.
    Session(Box<Interactive>),
    /// A proof.
    Proof(Box<Proof>),
    /// A proof net, plain or with boxes.
    #[cfg_attr(
        not(feature = "export"),
        expect(dead_code, reason = "only a drawing reads a net given as an input")
    )]
    Net(Box<Net>),
    /// An outcome.
    #[cfg_attr(
        not(feature = "rocq"),
        expect(
            dead_code,
            reason = "only a certificate reads an outcome given as an input"
        )
    )]
    Outcome(Box<Outcome>),
}

/// Returns which linear document `value` is, `form` naming the value in
/// the error of text that is no JSON object.
fn form_of(value: &str, form: &'static str) -> Result<DocumentForm, Error> {
    Document::form_of(value).map_err(|error| match error {
        Error::Json { message, .. } => Error::Json { form, message },
        other => other,
    })
}

/// Reads a proof net, with boxes where it has `vertices`, else plain.
fn net_of(value: &str, limits: &Limits) -> Result<Net, Error> {
    Ok(
        if form_of(value, "proof structure")? == DocumentForm::NetWithBoxes {
            Net::Boxes(document(value, limits)?)
        } else {
            Net::Plain(document::<ProofStructure>(value, limits)?)
        },
    )
}

/// Reads an input that may be a session, a proof, a net or an outcome;
/// any other document is read as a proof, whose reader says what it
/// lacks.
fn input(value: &str, limits: &Limits) -> Result<Input, Error> {
    Ok(match form_of(value, "linear value")? {
        DocumentForm::Session => Input::Session(Box::new(document(value, limits)?)),
        DocumentForm::Net | DocumentForm::NetWithBoxes => {
            Input::Net(Box::new(net_of(value, limits)?))
        }
        DocumentForm::Outcome => Input::Outcome(Box::new(document(value, limits)?)),
        _ => Input::Proof(Box::new(document(value, limits)?)),
    })
}

/// Reads a proof. An outcome of a proof, which the proof's reader takes
/// too, is refused: it is a value of another kind.
fn proof_of(value: &str, limits: &Limits) -> Result<Proof, Error> {
    /// The key of an outcome.
    #[derive(Deserialize)]
    struct Verdicted {
        /// Its verdict.
        verdict: Option<serde::de::IgnoredAny>,
    }
    if object::<Verdicted>(value, "proof")?.verdict.is_some() {
        return Err(Error::Json {
            form: "proof",
            message: "an outcome, which is no proof here".to_owned(),
        });
    }
    document(value, limits)
}

/// Returns a proof's mode: the one it records, else classical.
fn mode_of(proof: &Proof) -> Mode {
    proof.mode().unwrap_or(Mode::CLASSICAL)
}

/// The parameters of opening a goal.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Goal {
    /// The goal's number.
    goal: u32,
}

/// Returns a goal of a session as a statement in the session's mode.
fn goal(session: &Interactive, goal: GoalId) -> Result<String, Error> {
    let members = session.goal(goal)?;
    let forest = session.forest();
    if members.iter().any(|member| member.index() >= forest.len()) {
        return Err(Error::InvalidOption {
            key: "goal",
            message: "the goal holds instances of quantified formulas, which no sequent of its own names yet"
                .to_owned(),
        });
    }
    let whole = forest.sequent();
    let mut occurrences: Vec<_> = members.iter().map(|member| member.occ()).collect();
    // In an intuitionistic mode the hypotheses come first, so that the
    // sides are written and the reading takes them as they were.
    let antecedents = match session.reading() {
        Some(reading) => {
            occurrences.sort_by_key(|&o| reading.position(o) != Position::Input);
            occurrences
                .iter()
                .filter(|&&o| reading.position(o) == Position::Input)
                .count()
        }
        None => 0,
    };
    let roots = occurrences.iter().map(|&o| forest.node(o)).collect();
    let mut sequent = Sequent::from_parts(
        whole.nodes().to_vec(),
        roots,
        whole.atom_names().to_vec(),
        u32::try_from(antecedents).ok(),
        crate::terms::FirstOrder::new(),
    );
    debug_assert!(sequent.check().is_ok());
    sequent.optimize();
    write_statement(&sequent, session.mode())
}

/// The parameter of a statement: the mode.
static PARAMETER: Parameter = Parameter::new(
    "mode",
    Mode::NAMES,
    None,
    "The mode the sequent is claimed in; an intuitionistic mode reads the text two-sided, in the syntax of intuitionistic linear logic.",
);

impl Suite for Linear {
    fn session(&self) -> Option<&'static dyn super::Session> {
        Some(&super::LinearSession)
    }

    fn name(&self) -> &'static str {
        "linear"
    }

    fn label(&self) -> &'static str {
        "Linear"
    }

    fn parameter(&self) -> Option<&'static Parameter> {
        Some(&PARAMETER)
    }

    fn statement(&self, text: &str, mode: &str, limits: &Limits) -> Result<String, Error> {
        let mode: Mode = mode.parse()?;
        let sequent = if mode.is_intuitionistic() && !mode.is_ordered() {
            IllSequent::parse_within(text, limits)?.into_sequent()
        } else if mode.is_ordered() {
            Sequent::parse_ordered(text, mode.order(), limits)?
        } else {
            Sequent::parse_within(text, limits)?
        };
        typed_statement(&sequent, mode, Some(text))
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

/// Reads a session and says how many goals are open.
fn read_session(value: &str, limits: &Limits) -> Result<String, Error> {
    let session: Interactive = document(value, limits)?;
    Ok(match session.goals().count() {
        0 => "Proved".to_owned(),
        1 => "1 open goal".to_owned(),
        goals => format!("{goals} open goals"),
    })
}

/// Reads an outcome and says its verdict.
fn read_outcome(value: &str, limits: &Limits) -> Result<String, Error> {
    document::<Outcome>(value, limits)?;
    Ok(match verdict_of(value)? {
        Verdict::Valid => "Proved".to_owned(),
        Verdict::NotValid => "Unprovable".to_owned(),
        Verdict::Unknown => "Not decided".to_owned(),
    })
}

/// Reads a proof.
fn read_proof(value: &str, limits: &Limits) -> Result<String, Error> {
    proof_of(value, limits)?;
    Ok("A proof".to_owned())
}

/// Reads a proof net.
fn read_net(value: &str, limits: &Limits) -> Result<String, Error> {
    net_of(value, limits)?;
    Ok("A proof net".to_owned())
}

/// Checks [`PROVE`]'s output: an outcome of the input, its proof or its
/// refutation checked.
fn check_decides(
    call: &Call<'_>,
    output: &str,
    _: &mut Ask<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let promise = call.operation.promise;
    let limits = &call.settings.limits;
    let outcome: Outcome = document(output, limits)?;
    // The evidence is held to the input first: a proof or a refutation of
    // another sequent, or in another mode, says nothing of it, and a
    // workspace file can claim any output.
    let (input, mode) = statement(call.input(0), limits)?;
    let held = |sequent: &crate::linear::Sequent, of_goal: bool| Part {
        name: "sequent".to_owned(),
        status: if outcome.mode == mode && !of_goal && sequent.to_string() == input.to_string() {
            Status::Held
        } else {
            Status::Failed
        },
        verdict: None,
    };
    let parts = match &outcome.verdict {
        Found::Proved(proof) => {
            let checked_proof = proof
                .check_within(outcome.mode, limits, &mut *stop)
                .map_err(Error::Check);
            vec![
                held(proof.sequent(), proof.goal().is_some()),
                checked("proof", checked_proof)?,
            ]
        }
        Found::Unprovable(disproof) => {
            let sequent = held(disproof.sequent(), disproof.goal().is_some());
            match disproof.check_within(limits, &mut *stop) {
                Err(error) if error.code() == "uncertified" => {
                    if sequent.status == Status::Failed {
                        vec![sequent]
                    } else {
                        return Ok(Check::whole(promise, Status::Recorded));
                    }
                }
                result => vec![sequent, checked("refutation", result)?],
            }
        }
        Found::Unknown(_) => return Ok(Check::whole(promise, Status::None)),
    };
    Ok(Check::of(promise, parts))
}

/// Checks [`NET`]'s output: a correct proof net.
fn check_net(
    call: &Call<'_>,
    output: &str,
    _: &mut Ask<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let result = net_of(output, &call.settings.limits)?.is_correct(&mut *stop);
    let part = checked("net", result.map_err(|error| Error::Net(Box::new(error))))?;
    Ok(Check::whole(call.operation.promise, part.status))
}

/// Checks the output of [`PROOF`] and [`ELIMINATE`]: a proof its checker
/// accepts.
fn check_proof(
    call: &Call<'_>,
    output: &str,
    _: &mut Ask<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    let limits = &call.settings.limits;
    let proof: Proof = document(output, limits)?;
    let result = proof
        .check_within(mode_of(&proof), limits, &mut *stop)
        .map_err(Error::Check);
    Ok(Check::whole(
        call.operation.promise,
        checked("proof", result)?.status,
    ))
}

/// Runs [`PROVE`].
fn run_prove(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let settings = call.settings;
    let limits = &settings.limits;
    let (sequent, mode) = statement(call.input(0), limits)?;
    let outcome =
        crate::linear::prove_within(&sequent, mode, &settings.linear.search, limits, stop)?;
    let limit = match &outcome.verdict {
        Found::Unknown(reason) => Some(Limit::from(reason)),
        _ => None,
    };
    Ok(Produced {
        value: written(&outcome)?,
        limit,
    })
}

/// Runs [`START`].
fn run_start(call: &Call<'_>, _: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let (sequent, mode) = statement(call.input(0), limits)?;
    Ok(Produced::done(written(&Interactive::within(
        &sequent, mode, limits,
    )?)?))
}

/// Runs [`GOAL`].
fn run_goal(call: &Call<'_>, _: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let session: Interactive = document(call.input(0), limits)?;
    let p: Goal = parameters(call)?;
    Ok(Produced::done(goal(&session, GoalId::new(p.goal))?))
}

/// Runs [`PROOF`].
fn run_proof(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let session: Interactive = document(call.input(0), limits)?;
    Ok(Produced::done(written(&session.finished(limits, stop)?)?))
}

/// Runs [`NET`].
fn run_net(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let limits = &call.settings.limits;
    let proof = proof_of(call.input(0), limits)?;
    Ok(Produced::done(written(&Net::of(
        &proof,
        mode_of(&proof),
        limits,
        &mut *stop,
    )?)?))
}

/// Runs [`ELIMINATE`].
fn run_eliminate(
    call: &Call<'_>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Produced, Error> {
    let settings = call.settings;
    let limits = &settings.limits;
    let proof = proof_of(call.input(0), limits)?;
    let mode = mode_of(&proof);
    let elimination = crate::linear::proofs::cut::eliminate(
        &proof,
        mode,
        None,
        &settings.linear.cut,
        limits,
        stop,
        |_, _| {},
    )?;
    Ok(Produced::done(written(&elimination.proof)?))
}

/// Runs [`TERM`].
fn run_term(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let settings = call.settings;
    let limits = &settings.limits;
    let term = match input(call.input(0), limits)? {
        Input::Session(session) => session
            .derivation_within(&settings.view, limits, &mut *stop)?
            .term(limits, &mut *stop)?,
        Input::Proof(proof) => proof
            .derivation_within(&settings.view, limits, &mut *stop)?
            .term(limits, &mut *stop)?,
        _ => return Err(kinds(call)),
    };
    Ok(Produced::done(term_value(&term, settings, stop)?))
}

/// Runs [`DRAW`].
#[cfg(feature = "export")]
fn run_draw(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let settings = call.settings;
    let limits = &settings.limits;
    let style = &settings.export.svg;
    let svg = match input(call.input(0), limits)? {
        Input::Session(session) => {
            let derivation = session.derivation_within(&settings.view, limits, &mut *stop)?;
            let mut out = String::new();
            crate::export::svg::write(&derivation, style, &mut out, stop)?;
            out
        }
        Input::Proof(proof) => {
            let derivation = proof.derivation_within(&settings.view, limits, &mut *stop)?;
            let mut out = String::new();
            crate::export::svg::write(&derivation, style, &mut out, stop)?;
            out
        }
        Input::Net(net) => crate::export::svg::proof_net(&net, None, style, limits, stop)?,
        Input::Outcome(_) => return Err(kinds(call)),
    };
    Ok(Produced::done(written(&super::shared::Drawing { svg })?))
}

/// Runs [`EXPORT`].
fn run_export(call: &Call<'_>, stop: &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error> {
    let settings = call.settings;
    let limits = &settings.limits;
    let p: super::shared::Format = parameters(call)?;
    let format = p.format.unwrap_or_else(|| "text".to_owned());
    let input = input(call.input(0), limits)?;
    let session;
    let proof;
    let derivation = match &input {
        Input::Session(state) => {
            session = state;
            session.derivation_within(&settings.view, limits, &mut *stop)?
        }
        Input::Proof(read) => {
            proof = read;
            proof.derivation_within(&settings.view, limits, &mut *stop)?
        }
        _ => return Err(kinds(call)),
    };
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
    let rocq = &settings.export.rocq;
    let view = settings
        .view
        .with_compact(crate::linear::proofs::derivation::Compact::Never);
    let mut out = String::new();
    match input(call.input(0), limits)? {
        Input::Proof(proof) => {
            let derivation = proof.derivation_within(&view, limits, &mut *stop)?;
            crate::export::rocq::write(&derivation, rocq, &mut out, stop)?;
        }
        Input::Outcome(outcome) => match &outcome.verdict {
            Found::Proved(proof) => {
                let derivation = proof.derivation_within(&view, limits, &mut *stop)?;
                crate::export::rocq::write(&derivation, rocq, &mut out, stop)?;
            }
            Found::Unprovable(disproof) => {
                crate::export::rocq::write_disproof(disproof, rocq, &mut out)?;
            }
            Found::Unknown(_) => {
                return Err(Error::InvalidOption {
                    key: "inputs",
                    message: "an outcome that is not decided has no certificate".to_owned(),
                });
            }
        },
        _ => return Err(kinds(call)),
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
