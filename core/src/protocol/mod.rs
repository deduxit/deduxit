// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! What each suite offers, as data: the kinds of artifacts it makes, the
//! operations from artifacts to artifacts with their parameters, the
//! settings each operation reads and what it promises of its output, and
//! the functions that read, summarize, run and check them over JSON. A
//! front end lists the operations a value takes, runs one, and shows its
//! check beside the result, without code of its own per suite. Needs the
//! cargo feature `protocol` (on by default).
//!
//! # Values
//!
//! A value is JSON text:
//! - a value of a kind whose form is one of the wire forms ([`wire`]) is
//!   that form's document, with its `version`;
//! - a **statement**, a sequent with the calculus it is claimed in, is the
//!   sequent's document with one key more: `logic` in ordinary logic,
//!   `mode` in linear logic. The sequent's reader ignores it, so it raises
//!   no level. `text`, where present, is the sequent as typed;
//! - the other kinds (a sequent of a calculus given as data, an
//!   interpolant, the drawings and texts) are objects of this module's
//!   own. The manual's schema of the wire forms describes every one.
//!
//! # Runs
//!
//! [`run`] runs an operation on its inputs and gives its output;
//! [`check`] makes the check of what the operation promises, which may run
//! other operations (a translation's check decides both sequents). The
//! library reads no clock: a run's output is a function of its inputs, its
//! parameters and the settings the operation [`reads`](Operation::reads),
//! when the search runs on one thread (`linear.search.jobs` 1), so a caller may
//! keep it for those.
//!
//! # Suites
//!
//! [`Registry::all`] runs every operation of this build's suites. Each
//! suite is a module here, in the page's order ([`ordinary`], [`linear`],
//! [`modal`], [`lambda`], [`rules`]), whose constants are its operations;
//! its type's `only` makes the suite with some of them, and a
//! [`Registry`] of such suites makes a program link only their code: the
//! web module's registry offers what its page runs.
//!
//! # Examples
//!
//! ```
//! use deduxit::{Settings, protocol};
//!
//! let sequent = r#"{"version": 8, "formulas": [{"V": 0}, {"¬": 0}, {"∨": [0, 1]}],
//!     "atoms": ["a"], "left": [], "right": [2], "logic": "classical"}"#;
//! let settings = Settings::default().deterministic();
//! let translated = protocol::run(
//!     "ordinary.translate",
//!     &[sequent],
//!     r#"{"translation": "glivenko"}"#,
//!     &settings,
//!     |_| false,
//! )?;
//! assert_eq!(protocol::summary("ordinary.sequent", &translated.value, &settings.limits)?,
//!     "⊢ ¬¬(a ∨ ¬a)");
//! let check = protocol::check(
//!     "ordinary.translate",
//!     &[sequent],
//!     r#"{"translation": "glivenko"}"#,
//!     &translated.value,
//!     &settings,
//!     |_| false,
//! )?;
//! assert_eq!(check.status, protocol::Status::Held);
//! # Ok::<(), deduxit::Error>(())
//! ```

pub mod lambda;
pub mod linear;
pub mod modal;
pub mod ordinary;
/// The registry of suites and the lookups by name.
mod registry;
pub mod rules;
mod session;
mod shared;

pub use registry::Registry;
pub use session::{LinearSession, OrdinarySession, RulesSession, Session, SessionError};

#[cfg(test)]
pub(crate) use ordinary::write_statement as ordinary_statement;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::{Error, Limits, Progress, Settings, wire};

/// What a value is to a user: what a front end does with it.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// A sequent with the calculus it is claimed in.
    Statement,
    /// A calculus, given as a rule file.
    Definition,
    /// A session of step-by-step proving: the user's steps.
    Work,
    /// What a run found: an outcome, a proof, a derivation, a net.
    Evidence,
    /// A drawing or a text of something else, made again when asked for.
    Rendering,
}

/// How an operation's output relates to its inputs once made.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Class {
    /// A function of the inputs: made again when an input changes.
    Derived,
    /// Starts from the inputs and then holds the user's steps: never made
    /// again without being asked.
    Work,
    /// Starts as a copy and is the user's from then on: the operation only
    /// says where it came from.
    Copy,
}

/// What running something may cost.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Cost {
    /// About linear in the input: it meets no bound but the sizes.
    Instant,
    /// A search, which may end at a bound of the settings.
    Search,
}

/// A kind of value.
#[non_exhaustive]
#[derive(Clone, Debug, Serialize)]
pub struct Kind {
    /// Its name: `ordinary.sequent`, `drawing`.
    pub name: &'static str,
    /// What it is to a user.
    pub role: Role,
    /// The entry of the manual's schema of the wire forms that its value
    /// matches.
    pub form: &'static str,
    /// The lowest wire level of its document; `None` for a value of this
    /// module's own, which is no document.
    pub level: Option<u32>,
    /// Whether a value of it is worth storing: `false` for a rendering,
    /// which is quick to make again.
    pub stored: bool,
    /// What it is, in plain words.
    pub label: &'static str,
    /// How a suite of this crate reads a value of it; `None` for a kind of
    /// another crate's suite, which that suite's [`Suite::read`] reads.
    #[serde(skip)]
    pub(crate) reader: Option<Reader>,
}

impl Kind {
    /// Returns a kind: its name, its role, the entry of the manual's schema
    /// its value matches, the lowest wire level of its document (`None` for
    /// a value that is no document), whether a value of it is worth
    /// storing, and its label. A suite of another crate makes its kinds
    /// with it, as statics.
    pub const fn new(
        name: &'static str,
        role: Role,
        form: &'static str,
        level: Option<u32>,
        stored: bool,
        label: &'static str,
    ) -> Self {
        Self {
            name,
            role,
            form,
            level,
            stored,
            label,
            reader: None,
        }
    }
}

/// A parameter of an operation: a key of its JSON object of parameters.
#[non_exhaustive]
#[derive(Debug, Serialize)]
pub struct Parameter {
    /// The key.
    pub name: &'static str,
    /// The names it takes, where it is one of a list; empty where the
    /// description says what it takes.
    pub values: &'static [&'static str],
    /// The value taken where the key is left out, `None` where the
    /// description says what is done then.
    pub default: Option<&'static str>,
    /// What it chooses.
    pub description: &'static str,
}

impl Parameter {
    /// Returns a parameter: its key, the names it takes (empty where the
    /// description says), its default (`None` where the description says
    /// what is done without it) and what it chooses.
    pub const fn new(
        name: &'static str,
        values: &'static [&'static str],
        default: Option<&'static str>,
        description: &'static str,
    ) -> Self {
        Self {
            name,
            values,
            default,
            description,
        }
    }
}

/// What an operation promises of its output, and what checking it costs.
#[non_exhaustive]
#[derive(Debug, Serialize)]
pub struct Promise {
    /// Its name: `same_verdict`, `decides`.
    pub name: &'static str,
    /// What the check costs, `None` where deduxit has nothing to check
    /// (the promise holds by construction, or another program checks it).
    pub check: Option<Cost>,
    /// What it claims.
    pub description: &'static str,
}

impl Promise {
    /// Returns a promise: its name, what its check costs (`None` where
    /// there is nothing to check) and what it claims.
    pub const fn new(name: &'static str, check: Option<Cost>, description: &'static str) -> Self {
        Self {
            name,
            check,
            description,
        }
    }
}

/// An operation: what it takes, what it makes, and what it reads.
#[non_exhaustive]
#[derive(Debug, Serialize)]
pub struct Operation {
    /// Its name: `ordinary.translate`.
    pub name: &'static str,
    /// For each input in order, the kinds it takes.
    pub from: &'static [&'static [&'static str]],
    /// The kind of its output.
    pub to: &'static str,
    /// How its output relates to its inputs.
    pub class: Class,
    /// What a run costs.
    pub cost: Cost,
    /// Its parameters.
    pub parameters: &'static [Parameter],
    /// The settings keys its output depends on, besides its inputs and
    /// parameters. A key that names an object (`search`) stands for every
    /// key inside it. The time limits are no part of it: a stop ends a run
    /// without an output.
    pub reads: &'static [&'static str],
    /// What it promises of its output.
    pub promise: &'static Promise,
    /// Its name in plain words: "Glivenko's translation".
    pub label: &'static str,
    /// How a suite of this crate runs it; `None` for an operation of
    /// another crate's suite, which that suite's [`Suite::run`] runs.
    #[serde(skip)]
    pub(crate) runner: Option<Runner>,
    /// How a suite of this crate checks its promise; `None` where there is
    /// nothing to check, and for an operation of another crate's suite.
    #[serde(skip)]
    pub(crate) checker: Option<Checker>,
    /// The kinds of its suite it takes or makes, for a suite of this crate
    /// that offers some of its operations alone: the kinds that suite
    /// reads.
    #[serde(skip)]
    pub(crate) kinds: &'static [&'static Kind],
}

impl Operation {
    /// Returns an operation: its name, the kinds each input takes, the
    /// kind of its output, how the output relates to the inputs, what a
    /// run costs, its parameters, the settings keys it reads, its promise
    /// and its label, each as the field of that name says.
    #[expect(
        clippy::too_many_arguments,
        reason = "an operation is these nine things, each a field, made once as a static"
    )]
    pub const fn new(
        name: &'static str,
        from: &'static [&'static [&'static str]],
        to: &'static str,
        class: Class,
        cost: Cost,
        parameters: &'static [Parameter],
        reads: &'static [&'static str],
        promise: &'static Promise,
        label: &'static str,
    ) -> Self {
        Self {
            name,
            from,
            to,
            class,
            cost,
            parameters,
            reads,
            promise,
            label,
            runner: None,
            checker: None,
            kinds: &[],
        }
    }
}

/// An operation to run, with its inputs, parameters and settings.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Call<'a> {
    /// The operation.
    pub operation: &'static Operation,
    /// Its inputs' values, in order.
    pub inputs: &'a [&'a str],
    /// Its parameters as a JSON object; `""` for every default.
    pub parameters: &'a str,
    /// The settings it runs under.
    pub settings: &'a Settings,
}

impl<'a> Call<'a> {
    /// Returns the call of `operation` on `inputs`.
    pub const fn new(
        operation: &'static Operation,
        inputs: &'a [&'a str],
        parameters: &'a str,
        settings: &'a Settings,
    ) -> Self {
        Self {
            operation,
            inputs,
            parameters,
            settings,
        }
    }

    /// Returns input `index`.
    fn input(&self, index: usize) -> &'a str {
        self.inputs.get(index).copied().unwrap_or_default()
    }
}

/// The bound that ended a run before it decided, as the settings name it.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Limit {
    /// The library's name for it: `work_limit`, `copy_bound`.
    pub reason: &'static str,
    /// The settings key that lifts it, `None` where none does (an index
    /// space that is full).
    pub setting: Option<&'static str>,
}

impl Limit {
    /// Returns the limit of the library's name `reason` and the settings
    /// key `setting` that lifts it.
    pub const fn new(reason: &'static str, setting: Option<&'static str>) -> Self {
        Self { reason, setting }
    }
}

impl From<&crate::Reason> for Limit {
    /// Returns the limit a search's reason for giving up names.
    fn from(reason: &crate::Reason) -> Self {
        Self::new(reason.name(), reason.setting())
    }
}

/// What a run made.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Produced {
    /// The output's value.
    pub value: String,
    /// The bound that ended the run before it decided, where one did. The
    /// output then says "unknown".
    pub limit: Option<Limit>,
}

impl Produced {
    /// Returns an output, and the bound that ended its run before it
    /// decided where one did.
    pub const fn new(value: String, limit: Option<Limit>) -> Self {
        Self { value, limit }
    }

    /// Returns an output that no bound ended.
    const fn done(value: String) -> Self {
        Self::new(value, None)
    }
}

/// How a check ended.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Made, and it holds.
    Held,
    /// Made, and it does not hold: a fault of deduxit.
    Failed,
    /// A part could not be decided within the settings' bounds.
    Open,
    /// It held when the output was made, and the output holds nothing to
    /// check it by again (a clausal proof's counts).
    Recorded,
    /// Another program checks it (Rocq checks a certificate).
    Outside,
    /// There is nothing to check.
    None,
}

/// A verdict, in the words every suite shares.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// Valid, or proved.
    Valid,
    /// Not valid, or unprovable.
    NotValid,
    /// Not decided within the bounds.
    Unknown,
}

/// A part of a check.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct Part {
    /// What it is: `sequent`, `translation`, `atoms`, `first`.
    pub name: String,
    /// Whether it holds.
    pub status: Status,
    /// The verdict it rests on, where it rests on one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verdict: Option<Verdict>,
}

impl Part {
    /// Returns a part of a check: what it is, whether it holds, and the
    /// verdict it rests on where it rests on one.
    pub fn new(name: impl Into<String>, status: Status, verdict: Option<Verdict>) -> Self {
        Self {
            name: name.into(),
            status,
            verdict,
        }
    }
}

/// The check of what an operation promised of its output.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct Check {
    /// The promise checked.
    pub promise: String,
    /// The result.
    pub status: Status,
    /// Its parts, where it has several.
    pub parts: Vec<Part>,
}

impl Check {
    /// Returns the check of `promise` with no parts, of `status`.
    pub fn whole(promise: &Promise, status: Status) -> Self {
        Self {
            promise: promise.name.to_owned(),
            status,
            parts: Vec::new(),
        }
    }

    /// Returns the check of `promise` whose parts are `parts`: failed if
    /// one failed, open if one is open, else held.
    pub fn of(promise: &Promise, parts: Vec<Part>) -> Self {
        let status = if parts.iter().any(|p| p.status == Status::Failed) {
            Status::Failed
        } else if parts.iter().any(|p| p.status == Status::Open) {
            Status::Open
        } else {
            Status::Held
        };
        Self {
            promise: promise.name.to_owned(),
            status,
            parts,
        }
    }
}

/// Runs an operation through the caller, for a check that needs another
/// run: its name, inputs and parameters, answering its output's value.
pub type Ask<'a> = dyn FnMut(&str, &[&str], &str) -> Result<String, Error> + 'a;

/// How a suite of this crate runs one of its operations.
pub(crate) type Runner = fn(&Call<'_>, &mut dyn FnMut(Progress) -> bool) -> Result<Produced, Error>;

/// How a suite of this crate checks what one of its operations promised
/// of an output, running through the [`Ask`] any other operation it needs.
pub(crate) type Checker =
    fn(&Call<'_>, &str, &mut Ask<'_>, &mut dyn FnMut(Progress) -> bool) -> Result<Check, Error>;

/// How a suite of this crate reads a value of one of its kinds, answering
/// the line that names it.
pub(crate) type Reader = fn(&str, &Limits) -> Result<String, Error>;

/// The operations a suite of this crate offers, every one or some, with
/// the kinds they take and make. Each operation and kind carries its own
/// functions, so a build links only those of the operations it offers.
#[derive(Debug)]
struct Offered {
    /// The operations offered.
    operations: &'static [Operation],
    /// Every kind of the suite, where it offers every operation.
    every: Option<&'static [Kind]>,
    /// The kinds the operations offered take and make, in the order they
    /// first name them, kept at the first ask.
    named: std::sync::OnceLock<&'static [Kind]>,
}

impl Offered {
    /// Returns the offer of every operation of a suite, with every kind
    /// of it.
    const fn every(operations: &'static [Operation], kinds: &'static [Kind]) -> Self {
        Self {
            operations,
            every: Some(kinds),
            named: std::sync::OnceLock::new(),
        }
    }

    /// Returns the offer of `operations`, operations of the suite `suite`.
    ///
    /// # Panics
    ///
    /// Where one of `operations` is not one of the suite's own: one of
    /// another suite, or made by [`Operation::new`].
    const fn only(suite: &'static str, operations: &'static [Operation]) -> Self {
        let mut at = 0;
        while at < operations.len() {
            let operation = &operations[at];
            assert!(
                operation.runner.is_some() && prefixed(operation.name, suite),
                "a suite of deduxit offers its own operations alone"
            );
            at += 1;
        }
        Self {
            operations,
            every: None,
            named: std::sync::OnceLock::new(),
        }
    }

    /// Returns the kinds the operations offered take and make: every kind
    /// of the suite where it offers every operation.
    fn kinds(&self) -> &'static [Kind] {
        if let Some(every) = self.every {
            return every;
        }
        self.named.get_or_init(|| {
            let mut kinds: Vec<Kind> = Vec::new();
            for kind in self.operations.iter().flat_map(|operation| operation.kinds) {
                if kinds.iter().all(|known| known.name != kind.name) {
                    kinds.push((*kind).clone());
                }
            }
            Box::leak(kinds.into_boxed_slice())
        })
    }

    /// Returns the operation offered that `operation` names.
    fn offered(&self, operation: &Operation) -> Result<&'static Operation, Error> {
        self.operations
            .iter()
            .find(|offered| offered.name == operation.name)
            .ok_or_else(|| Error::UnknownName {
                what: "operation",
                name: operation.name.into(),
                known: registry::kept(self.operations.iter().map(|o| o.name).collect()),
            })
    }

    /// Returns the line that names `value`, a value of `kind`.
    fn summary(&self, kind: &Kind, value: &str, limits: &Limits) -> Result<String, Error> {
        let kinds = self.kinds();
        match kinds.iter().find(|known| known.name == kind.name) {
            Some(Kind {
                reader: Some(read), ..
            }) => read(value, limits),
            _ => Err(Error::UnknownName {
                what: "kind",
                name: kind.name.into(),
                known: registry::kept(kinds.iter().map(|kind| kind.name).collect()),
            }),
        }
    }

    /// Runs `call` by its operation's runner.
    fn run(
        &self,
        call: &Call<'_>,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<Produced, Error> {
        match self.offered(call.operation)?.runner {
            Some(run) => run(call, stop),
            None => Err(Error::UnknownName {
                what: "operation",
                name: call.operation.name.into(),
                known: &[],
            }),
        }
    }

    /// Makes the check of `call`'s promise by its operation's checker:
    /// [`Status::None`] where there is nothing to check.
    fn check(
        &self,
        call: &Call<'_>,
        output: &str,
        ask: &mut Ask<'_>,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<Check, Error> {
        match self.offered(call.operation)?.checker {
            Some(check) => check(call, output, ask, stop),
            None => Ok(Check::whole(call.operation.promise, Status::None)),
        }
    }
}

/// Checks a certificate's promise, which Rocq checks, not deduxit.
#[cfg(feature = "rocq")]
fn certifies(
    call: &Call<'_>,
    _: &str,
    _: &mut Ask<'_>,
    _: &mut dyn FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    Ok(Check::whole(call.operation.promise, Status::Outside))
}

/// Returns whether `name` is `suite` followed by a dot and more.
const fn prefixed(name: &str, suite: &str) -> bool {
    let (name, suite) = (name.as_bytes(), suite.as_bytes());
    if name.len() <= suite.len() + 1 || name[suite.len()] != b'.' {
        return false;
    }
    let mut at = 0;
    while at < suite.len() {
        if name[at] != suite[at] {
            return false;
        }
        at += 1;
    }
    true
}

/// What a suite offers. Each suite of the crate implements it, and a
/// suite of another crate may: its kinds, operations and promises are made
/// by their `new` constructors, its outputs by [`Produced::new`] and its
/// checks by [`Check::whole`] and [`Check::of`], and a [`Registry`] made
/// of it runs it. [`suites`] lists this build's. It is
/// [`RefUnwindSafe`](std::panic::RefUnwindSafe), as every type without
/// interior mutability is, so that a workspace that holds suites is
/// unwind safe.
pub trait Suite: Sync + std::panic::RefUnwindSafe {
    /// Its name, the prefix of its kinds and operations: `ordinary`.
    fn name(&self) -> &'static str;

    /// Its name in plain words.
    fn label(&self) -> &'static str;

    /// Its kinds.
    fn kinds(&self) -> &'static [Kind];

    /// Its operations.
    fn operations(&self) -> &'static [Operation];

    /// The parameter its [`statement`](Self::statement) takes beside the
    /// text: a logic, a mode, a system or a calculus, with its values;
    /// `None` (the default) for a suite that makes no statement from
    /// text.
    fn parameter(&self) -> Option<&'static Parameter> {
        None
    }

    /// Returns the statement of `text`, typed in the suite's syntax, under
    /// `parameter`, one of its [`parameter`](Self::parameter)'s values:
    /// the value a workspace's sequent holds, with the text kept beside
    /// it.
    ///
    /// # Errors
    ///
    /// An unknown value of the parameter, the parser's error, a text past
    /// `limits`; and [`Error::InvalidOption`] (key `suite`), the default,
    /// for a suite that makes none.
    fn statement(&self, text: &str, parameter: &str, limits: &Limits) -> Result<String, Error> {
        let _ = (text, parameter, limits);
        Err(Error::InvalidOption {
            key: "suite",
            message: format!("the suite {} makes no statement from text", self.name()),
        })
    }

    /// Its step-by-step proving over JSON, `None` (the default) for a
    /// suite without one.
    fn session(&self) -> Option<&'static dyn Session> {
        None
    }

    /// Checks that `value` is a value of `kind`, one of [`kinds`](Self::kinds),
    /// within `limits`.
    ///
    /// # Errors
    ///
    /// The error of the kind's reader.
    fn read(&self, kind: &Kind, value: &str, limits: &Limits) -> Result<(), Error>;

    /// Returns one line that names a value of `kind` in a list: a sequent's
    /// text, a verdict.
    ///
    /// # Errors
    ///
    /// As [`read`](Self::read).
    fn summary(&self, kind: &Kind, value: &str, limits: &Limits) -> Result<String, Error>;

    /// Runs one of [`operations`](Self::operations).
    ///
    /// # Errors
    ///
    /// An input of another kind, parameters the operation does not take,
    /// and the operation's own refusals.
    fn run(
        &self,
        call: &Call<'_>,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<Produced, Error>;

    /// Makes the check of what `call`'s operation promised of `output`,
    /// running through `ask` any other operation it needs.
    ///
    /// # Errors
    ///
    /// As [`run`](Self::run), and the errors of `ask`.
    fn check(
        &self,
        call: &Call<'_>,
        output: &str,
        ask: &mut Ask<'_>,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<Check, Error>;
}

/// The suites of this build, in the order a front end shows them:
/// [`Registry::all`]'s.
pub fn suites() -> &'static [&'static dyn Suite] {
    Registry::all().suites()
}

/// The kinds no suite owns: the renderings every suite makes.
pub const fn shared() -> &'static [Kind] {
    &shared::KINDS
}

/// Returns an operation by name, with its suite: [`Registry::all`]'s
/// [`operation`](Registry::operation).
///
/// # Errors
///
/// [`Error::UnknownName`] for a name no suite of this build has.
pub fn operation(name: &str) -> Result<(&'static dyn Suite, &'static Operation), Error> {
    Registry::all().operation(name)
}

/// Returns a kind by name, with its suite (`None` for a shared kind):
/// [`Registry::all`]'s [`kind`](Registry::kind).
///
/// # Errors
///
/// [`Error::UnknownName`] for a name this build does not have.
pub fn kind(name: &str) -> Result<(Option<&'static dyn Suite>, &'static Kind), Error> {
    Registry::all().kind(name)
}

/// Checks that `value` is a value of the kind named `kind`, within
/// `limits`: [`Registry::all`]'s [`read`](Registry::read).
///
/// # Errors
///
/// An unknown kind, and the error of the kind's reader.
pub fn read(kind: &str, value: &str, limits: &Limits) -> Result<(), Error> {
    Registry::all().read(kind, value, limits)
}

/// Returns one line that names a value of the kind named `kind`:
/// [`Registry::all`]'s [`summary`](Registry::summary).
///
/// # Errors
///
/// As [`read`].
pub fn summary(kind: &str, value: &str, limits: &Limits) -> Result<String, Error> {
    Registry::all().summary(kind, value, limits)
}

/// Runs the operation named `operation` on `inputs` with `parameters`
/// (a JSON object, `""` for every default) under `settings`, `stop` asked
/// as the operation goes: [`Registry::all`]'s [`run`](Registry::run).
///
/// # Errors
///
/// An unknown operation, a number of inputs other than it takes, an input
/// of another kind, parameters it does not take, and its own refusals.
pub fn run(
    operation: &str,
    inputs: &[&str],
    parameters: &str,
    settings: &Settings,
    stop: impl FnMut(Progress) -> bool,
) -> Result<Produced, Error> {
    Registry::all().run(operation, inputs, parameters, settings, stop)
}

/// Makes the check of what the operation named `operation` promised of
/// `output`, its output on `inputs` with `parameters`: [`Registry::all`]'s
/// [`check`](Registry::check). The operations the check needs are run
/// directly, under the same settings.
///
/// # Errors
///
/// As [`run`].
pub fn check(
    operation: &str,
    inputs: &[&str],
    parameters: &str,
    output: &str,
    settings: &Settings,
    stop: impl FnMut(Progress) -> bool,
) -> Result<Check, Error> {
    Registry::all().check(operation, inputs, parameters, output, settings, stop)
}

/// The error of an input of a kind the operation does not take.
fn kinds(call: &Call<'_>) -> Error {
    Error::Json {
        form: "input",
        message: format!(
            "{} takes {}",
            call.operation.name,
            call.operation
                .from
                .first()
                .map_or(String::new(), |kinds| kinds.join(" or "))
        ),
    }
}

/// Refuses an input of a kind other than the operation's first input
/// takes.
fn takes(call: &Call<'_>, kind: &str) -> Result<(), Error> {
    if call
        .operation
        .from
        .first()
        .is_some_and(|kinds| kinds.contains(&kind))
    {
        Ok(())
    } else {
        Err(kinds(call))
    }
}

/// Returns the statement of a sequent typed in a suite's syntax, the value
/// a workspace's sequent holds: [`Registry::all`]'s
/// [`statement`](Registry::statement). `suite` is `ordinary` with
/// `parameter` a logic, `linear` with `parameter` a mode, whose
/// intuitionistic modes read the sequent two-sided in the syntax of
/// intuitionistic linear logic, `modal` with `parameter` a system (`S4`),
/// or `lambda` with a lambda-term for the sequent and `parameter` a
/// calculus (`simple`). The text is kept beside the sequent or the term as
/// typed.
///
/// # Errors
///
/// An unknown suite, logic, mode, system or calculus, the parser's error,
/// and a sequent past `limits.occurrences`.
pub fn statement(
    suite: &str,
    text: &str,
    parameter: &str,
    limits: &Limits,
) -> Result<String, Error> {
    Registry::all().statement(suite, text, parameter, limits)
}

/// Refuses a call with another number of inputs than its operation takes.
fn arity(call: &Call<'_>) -> Result<(), Error> {
    let takes = call.operation.from.len();
    if call.inputs.len() == takes {
        Ok(())
    } else {
        Err(Error::InvalidOption {
            key: "inputs",
            message: format!(
                "{} takes {takes} input{}, not {}",
                call.operation.name,
                if takes == 1 { "" } else { "s" },
                call.inputs.len()
            ),
        })
    }
}

/// The catalogue of a registry: every suite with its kinds and operations,
/// and the shared kinds. Its JSON is what a front end builds its menus
/// from.
#[derive(Debug, Serialize)]
pub struct Catalogue {
    /// The build's version.
    deduxit: &'static str,
    /// The highest wire level the build reads and writes.
    level: u32,
    /// The suites.
    suites: Vec<Described>,
    /// The shared kinds.
    shared: &'static [Kind],
}

/// A suite as the catalogue writes it.
#[derive(Debug, Serialize)]
struct Described {
    /// Its name.
    suite: &'static str,
    /// Its name in plain words.
    label: &'static str,
    /// Its kinds.
    kinds: &'static [Kind],
    /// Its operations.
    operations: &'static [Operation],
}

/// Returns the catalogue of this build: [`Registry::all`]'s.
pub fn catalogue() -> Catalogue {
    Registry::all().catalogue()
}

impl Catalogue {
    /// Returns the catalogue of `suites`.
    fn of(suites: &[&'static dyn Suite]) -> Self {
        Self {
            deduxit: env!("CARGO_PKG_VERSION"),
            level: wire::LEVEL,
            suites: suites
                .iter()
                .map(|suite| Described {
                    suite: suite.name(),
                    label: suite.label(),
                    kinds: suite.kinds(),
                    operations: suite.operations(),
                })
                .collect(),
            shared: &shared::KINDS,
        }
    }
}

/// Reads a document of the form `T` within `limits`, and nothing after it.
fn document<T: wire::Readable>(text: &str, limits: &Limits) -> Result<T, Error> {
    wire::read(text, limits)
}

/// Reads an object of this module's own, `form` naming it in an error.
fn object<T: DeserializeOwned>(text: &str, form: &'static str) -> Result<T, Error> {
    serde_json::from_str(text).map_err(|error| Error::Json {
        form,
        message: error.to_string(),
    })
}

/// Reads an operation's parameters: `""` is every default.
fn parameters<T: DeserializeOwned + Default>(call: &Call<'_>) -> Result<T, Error> {
    if call.parameters.trim().is_empty() {
        return Ok(T::default());
    }
    serde_json::from_str(call.parameters).map_err(|error| Error::InvalidOption {
        key: "parameters",
        message: format!("{}: {error}", call.operation.name),
    })
}

/// Writes a value as JSON. A value of the crate always writes.
fn written(value: &impl Serialize) -> Result<String, Error> {
    serde_json::to_string(value).map_err(|error| Error::Json {
        form: "value",
        message: error.to_string(),
    })
}

/// The keys every outcome writes, read without the outcome's own reader,
/// which refuses one valid by a clausal proof.
#[derive(serde::Deserialize)]
struct Verdicted {
    /// The verdict's name.
    verdict: String,
}

/// Returns the verdict an outcome's value writes, in the shared words.
fn verdict_of(outcome: &str) -> Result<Verdict, Error> {
    let read: Verdicted = object(outcome, "outcome")?;
    Ok(match read.verdict.as_str() {
        "valid" | "proved" => Verdict::Valid,
        "not_valid" | "unprovable" => Verdict::NotValid,
        _ => Verdict::Unknown,
    })
}

/// Returns the part of a check that rests on `verdict`, which should be
/// `expected`: held if it is, open if it is unknown, failed otherwise.
fn part(name: &'static str, verdict: Verdict, expected: Verdict) -> Part {
    let status = match verdict {
        Verdict::Unknown => Status::Open,
        found if found == expected => Status::Held,
        _ => Status::Failed,
    };
    Part {
        name: name.to_owned(),
        status,
        verdict: Some(verdict),
    }
}

/// Returns the check that two verdicts agree: held if they do, failed if
/// they differ, open if either is unknown.
fn same_verdict(
    promise: &'static Promise,
    names: [&'static str; 2],
    verdicts: [Verdict; 2],
) -> Check {
    // A side not decided leaves the check open: the decided side is no
    // fault while the other has no verdict to compare.
    let open = verdicts.contains(&Verdict::Unknown);
    let agree = verdicts[0] == verdicts[1];
    let status = |verdict| match verdict {
        Verdict::Unknown => Status::Open,
        _ if agree || open => Status::Held,
        _ => Status::Failed,
    };
    Check::of(
        promise,
        vec![
            Part {
                name: names[0].to_owned(),
                status: status(verdicts[0]),
                verdict: Some(verdicts[0]),
            },
            Part {
                name: names[1].to_owned(),
                status: status(verdicts[1]),
                verdict: Some(verdicts[1]),
            },
        ],
    )
}

/// The promises the suites share.
mod promises {
    use super::{Cost, Promise};

    /// The output is read off the input.
    pub(super) static EXACT: Promise = Promise {
        name: "exact",
        check: None,
        description: "The output is read off the input: a goal, a half, a start or a copy.",
    };

    /// A verdict has its evidence.
    pub(super) static DECIDES: Promise = Promise {
        name: "decides",
        check: Some(Cost::Instant),
        description: "A verdict has its evidence, of the input's sequent, which deduxit's checker accepts: a proof or derivation, a refutation or a countermodel.",
    };

    /// A proof proves its sequent.
    pub(super) static PROVES: Promise = Promise {
        name: "proves",
        check: Some(Cost::Instant),
        description: "The proof, derivation or net proves its sequent, which deduxit's checker accepts.",
    };

    /// Two sequents are valid together or not.
    pub(super) static SAME_VERDICT: Promise = Promise {
        name: "same_verdict",
        check: Some(Cost::Search),
        description: "The input and the output are valid together or not: both are decided and the verdicts compared.",
    };

    /// An interpolant's three conditions.
    pub(super) static INTERPOLATES: Promise = Promise {
        name: "interpolates",
        check: Some(Cost::Search),
        description: "The interpolant's atoms occur in both parts, and both halves are valid.",
    };

    /// Each formula is equivalent to its normal form.
    pub(super) static EQUIVALENT: Promise = Promise {
        name: "equivalent",
        check: Some(Cost::Search),
        description: "Each formula of the output is equivalent to the input's formula in its place, which a decision of their equivalence shows.",
    };

    /// The clauses are satisfiable exactly when the input's negation is.
    pub(super) static EQUISATISFIABLE: Promise = Promise {
        name: "equisatisfiable",
        check: Some(Cost::Search),
        description: "The output's clauses can be satisfied exactly when the input can be false: the clauses imply the input's negation, and for an encoding the input with the new atoms' definitions implies the clauses, for Skolem's terms each new symbol stands for its quantifier's witness, which a structural check confirms.",
    };

    /// The output is valid exactly when the input is, its sides kept.
    pub(super) static EQUIVALID: Promise = Promise {
        name: "equivalid",
        check: Some(Cost::Search),
        description: "The output is valid exactly when the input is: the input implies the output side by side, and each new symbol stands for its quantifier's witness, which a structural check confirms.",
    };

    /// A term is well typed.
    pub(super) static WELL_TYPED: Promise = Promise {
        name: "well_typed",
        check: Some(Cost::Instant),
        description: "Every term is well typed in its calculus, of the type asked for where one was, which deduxit's type checker accepts.",
    };

    /// Each step reduces a redex by β, and every term is checked.
    pub(super) static REDUCES: Promise = Promise {
        name: "reduces",
        check: Some(Cost::Search),
        description: "Each step reduces the redex its strategy picks by β, every term reached is accepted by deduxit's checker, and the end is as the bounds say: the reduction is made again and compared.",
    };

    /// A term is typed at its principal type.
    pub(super) static PRINCIPAL: Promise = Promise {
        name: "principal",
        check: Some(Cost::Instant),
        description: "The output is the input with the types of its principal typing, of which every typing of the input is an instance; deduxit's type checker accepts it, and the type is inferred again and compared.",
    };

    /// A drawing or a text shows its input.
    pub(super) static RENDERS: Promise = Promise {
        name: "renders",
        check: None,
        description: "The drawing or text shows its input.",
    };

    /// A proof assistant accepts the certificate.
    #[cfg(feature = "rocq")]
    pub(super) static CERTIFIES: Promise = Promise {
        name: "certifies",
        check: None,
        description: "Rocq accepts the certificate; deduxit checked what it writes, and Rocq checks the file.",
    };
}

/// The settings keys every operation that reads a sequent reads: the
/// readers count a document's formulas against them.
const SIZES: [&str; 2] = ["limits.occurrences", "limits.terms"];

/// The settings keys a session's start reads: the readers' sizes, and the
/// bounds its first state is held to.
const START: [&str; 4] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.derivation_bytes",
];

/// The settings keys a search reads: every bound, the search's options,
/// and the derivation a valid sequent is read back to.
const SEARCH: [&str; 8] = [
    "limits.memory_bytes",
    "limits.occurrences",
    "limits.terms",
    "limits.derivation_bytes",
    "limits.work",
    "limits.recursion_depth",
    "limits.table_atoms",
    "linear.search",
];

#[cfg(test)]
mod tests;
