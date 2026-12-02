// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The registry: the suites a front end or a workspace runs, and the
//! lookups by name over them.

use std::sync::{LazyLock, Mutex, PoisonError};

use super::{Ask, Call, Catalogue, Check, Kind, Operation, Produced, Suite, shared};
use crate::{Error, Limits, Progress, Settings};

/// The suites a front end or a [`Workspace`](crate::workspace::Workspace)
/// runs: every operation and kind they offer, found by name.
/// [`Registry::all`] holds this build's suites; [`Registry::new`] makes
/// one of any list, a suite of another crate among them.
///
/// The free functions of [`protocol`](super) ([`run`](super::run),
/// [`check`](super::check), [`operation`](super::operation), …) are
/// [`Registry::all`]'s.
#[derive(Clone)]
pub struct Registry {
    /// The suites, in the order a front end shows them.
    suites: Vec<&'static dyn Suite>,
    /// The suites' names, in their order.
    names: &'static [&'static str],
    /// The names of the suites that make a statement from text.
    statements: &'static [&'static str],
    /// Every operation's name, in the suites' order.
    operations: &'static [&'static str],
    /// Every kind's name: the suites' in order, then the shared kinds.
    kinds: &'static [&'static str],
}

/// The registry of this build's suites.
static ALL: LazyLock<Registry> = LazyLock::new(|| {
    Registry::made(&[
        &super::ordinary::ORDINARY,
        &super::linear::LINEAR,
        &super::modal::MODAL,
        &super::lambda::LAMBDA,
        &super::rules::RULES,
    ])
});

impl Registry {
    /// Returns the registry of this build's suites, in the order a front
    /// end shows them: ordinary logic, linear logic, modal logic,
    /// lambda-terms, then the calculi given as rule files.
    pub fn all() -> &'static Self {
        &ALL
    }

    /// Returns the registry of `suites`, in their order: this build's
    /// ([`Registry::all`]'s, each reached through
    /// [`suite`](Self::suite)), this build's with some of their operations
    /// ([`Ordinary::only`](super::ordinary::Ordinary::only) and its kin in
    /// each suite's module), and any of another crate. A program that names
    /// no registry but one made of suites with some operations links only
    /// those operations' code.
    ///
    /// Its lists of names, which an [`Error::UnknownName`] holds, are kept
    /// for the rest of the program, once per distinct list of suites.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidOption`] (key `suites`) for a name two suites, two
    /// operations or two kinds share, a shared kind's among them.
    ///
    /// # Examples
    ///
    /// ```
    /// use deduxit::protocol::{Registry, modal};
    ///
    /// let all = Registry::all();
    /// let linear = Registry::new(&[all.suite("linear")?])?;
    /// assert!(linear.operation("linear.prove").is_ok());
    /// assert!(linear.operation("ordinary.decide").is_err());
    ///
    /// // Modal logic with its decision and its countermodel alone.
    /// static MODAL: modal::Modal = modal::Modal::only(&[modal::DECIDE, modal::COUNTERMODEL]);
    /// let some = Registry::new(&[&MODAL])?;
    /// assert!(some.operation("modal.decide").is_ok());
    /// assert!(some.operation("modal.evaluate").is_err());
    /// # Ok::<(), deduxit::Error>(())
    /// ```
    pub fn new(suites: &[&'static dyn Suite]) -> Result<Self, Error> {
        let registry = Self::made(suites);
        let twice = |names: &[&str]| {
            let mut sorted = names.to_vec();
            sorted.sort_unstable();
            sorted
                .windows(2)
                .find(|pair| pair[0] == pair[1])
                .map(|pair| pair[0].to_owned())
        };
        let found = twice(registry.names)
            .map(|name| ("suite", name))
            .or_else(|| twice(registry.operations).map(|name| ("operation", name)))
            .or_else(|| twice(registry.kinds).map(|name| ("kind", name)));
        match found {
            Some((what, name)) => Err(Error::InvalidOption {
                key: "suites",
                message: format!("two {what}s are named {name}"),
            }),
            None => Ok(registry),
        }
    }

    /// Returns the registry of `suites` without checking their names.
    fn made(suites: &[&'static dyn Suite]) -> Self {
        let names = kept(suites.iter().map(|suite| suite.name()).collect());
        let statements = kept(
            suites
                .iter()
                .filter(|suite| suite.parameter().is_some())
                .map(|suite| suite.name())
                .collect(),
        );
        let operations = kept(
            suites
                .iter()
                .flat_map(|suite| suite.operations())
                .map(|operation| operation.name)
                .collect(),
        );
        let kinds = kept(
            suites
                .iter()
                .flat_map(|suite| suite.kinds())
                .chain(shared())
                .map(|kind| kind.name)
                .collect(),
        );
        Self {
            suites: suites.to_vec(),
            names,
            statements,
            operations,
            kinds,
        }
    }

    /// Returns the suites, in their order.
    pub fn suites(&self) -> &[&'static dyn Suite] {
        &self.suites
    }

    /// Returns the suite named `name`.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownName`] for a name no suite of the registry has.
    pub fn suite(&self, name: &str) -> Result<&'static dyn Suite, Error> {
        self.suites
            .iter()
            .find(|suite| suite.name() == name)
            .copied()
            .ok_or_else(|| Error::UnknownName {
                what: "suite",
                name: name.into(),
                known: self.names,
            })
    }

    /// Returns the step-by-step proving of the suite named `name`
    /// ([`Suite::session`]).
    ///
    /// # Errors
    ///
    /// [`Error::UnknownName`] for a name no suite of the registry has, and
    /// [`Error::InvalidOption`] (key `suite`) for a suite without
    /// step-by-step proving.
    pub fn session(&self, name: &str) -> Result<&'static dyn super::Session, Error> {
        self.suite(name)?
            .session()
            .ok_or_else(|| Error::InvalidOption {
                key: "suite",
                message: format!("the suite {name} has no step-by-step proving"),
            })
    }

    /// Returns an operation by name, with its suite.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownName`] for a name no suite of the registry has.
    pub fn operation(&self, name: &str) -> Result<(&'static dyn Suite, &'static Operation), Error> {
        self.suites
            .iter()
            .find_map(|suite| {
                suite
                    .operations()
                    .iter()
                    .find(|operation| operation.name == name)
                    .map(|operation| (*suite, operation))
            })
            .ok_or_else(|| Error::UnknownName {
                what: "operation",
                name: name.into(),
                known: self.operations,
            })
    }

    /// Returns a kind by name, with its suite (`None` for a shared kind).
    ///
    /// # Errors
    ///
    /// [`Error::UnknownName`] for a name the registry does not have.
    pub fn kind(&self, name: &str) -> Result<(Option<&'static dyn Suite>, &'static Kind), Error> {
        if let Some(kind) = shared().iter().find(|kind| kind.name == name) {
            return Ok((None, kind));
        }
        self.suites
            .iter()
            .find_map(|suite| {
                suite
                    .kinds()
                    .iter()
                    .find(|kind| kind.name == name)
                    .map(|kind| (Some(*suite), kind))
            })
            .ok_or_else(|| Error::UnknownName {
                what: "kind",
                name: name.into(),
                known: self.kinds,
            })
    }

    /// Checks that `value` is a value of the kind named `kind`, within
    /// `limits`.
    ///
    /// # Errors
    ///
    /// An unknown kind, and the error of the kind's reader.
    pub fn read(&self, kind: &str, value: &str, limits: &Limits) -> Result<(), Error> {
        match self.kind(kind)? {
            (Some(suite), kind) => suite.read(kind, value, limits),
            (None, kind) => shared::read(kind, value),
        }
    }

    /// Returns one line that names a value of the kind named `kind`.
    ///
    /// # Errors
    ///
    /// As [`read`](Self::read).
    pub fn summary(&self, kind: &str, value: &str, limits: &Limits) -> Result<String, Error> {
        match self.kind(kind)? {
            (Some(suite), kind) => suite.summary(kind, value, limits),
            (None, kind) => shared::summary(kind, value),
        }
    }

    /// Runs the operation named `operation` on `inputs` with `parameters`
    /// (a JSON object, `""` for every default) under `settings`, `stop`
    /// asked as the operation goes.
    ///
    /// # Errors
    ///
    /// An unknown operation, a number of inputs other than it takes, an
    /// input of another kind, parameters it does not take, and its own
    /// refusals.
    pub fn run(
        &self,
        operation: &str,
        inputs: &[&str],
        parameters: &str,
        settings: &Settings,
        mut stop: impl FnMut(Progress) -> bool,
    ) -> Result<Produced, Error> {
        self.ran(operation, inputs, parameters, settings, &mut stop)
    }

    /// [`run`](Self::run)'s body, with the stop as a trait object.
    fn ran(
        &self,
        operation: &str,
        inputs: &[&str],
        parameters: &str,
        settings: &Settings,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<Produced, Error> {
        let (suite, operation) = self.operation(operation)?;
        let call = Call::new(operation, inputs, parameters, settings);
        super::arity(&call)?;
        suite.run(&call, stop)
    }

    /// Makes the check of what the operation named `operation` promised of
    /// `output`, its output on `inputs` with `parameters`. The operations
    /// the check needs are run directly, in this registry, under the same
    /// settings.
    ///
    /// # Errors
    ///
    /// As [`run`](Self::run).
    pub fn check(
        &self,
        operation: &str,
        inputs: &[&str],
        parameters: &str,
        output: &str,
        settings: &Settings,
        mut stop: impl FnMut(Progress) -> bool,
    ) -> Result<Check, Error> {
        let (suite, operation) = self.operation(operation)?;
        let call = Call::new(operation, inputs, parameters, settings);
        super::arity(&call)?;
        // The check's own work and the runs it asks for take turns, so one
        // stop serves both.
        let stop = std::cell::RefCell::new(&mut stop);
        let mut ask = |name: &str, inputs: &[&str], parameters: &str| {
            self.ran(name, inputs, parameters, settings, &mut |progress| {
                (stop.borrow_mut())(progress)
            })
            .map(|produced| produced.value)
        };
        let ask: &mut Ask<'_> = &mut ask;
        suite.check(&call, output, ask, &mut |progress| {
            (stop.borrow_mut())(progress)
        })
    }

    /// Returns the statement of a text typed in the syntax of the suite
    /// named `suite`, the value a workspace's sequent holds: the suite's
    /// [`statement`](Suite::statement) with its
    /// [`parameter`](Suite::parameter) (a logic, a mode, a system, a
    /// calculus).
    ///
    /// # Errors
    ///
    /// [`Error::UnknownName`] for a suite that makes no statement, and the
    /// suite's errors.
    pub fn statement(
        &self,
        suite: &str,
        text: &str,
        parameter: &str,
        limits: &Limits,
    ) -> Result<String, Error> {
        let found = self
            .suites
            .iter()
            .find(|each| each.name() == suite && each.parameter().is_some())
            .ok_or_else(|| Error::UnknownName {
                what: "suite",
                name: suite.into(),
                known: self.statements,
            })?;
        found.statement(text, parameter, limits)
    }

    /// Returns the catalogue of the registry: every suite with its kinds
    /// and operations, and the shared kinds.
    pub fn catalogue(&self) -> Catalogue {
        Catalogue::of(&self.suites)
    }
}

impl Default for Registry {
    /// Returns [`Registry::all`].
    fn default() -> Self {
        Self::all().clone()
    }
}

impl std::fmt::Debug for Registry {
    /// Writes the suites' names.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Registry")
            .field("suites", &self.names)
            .finish_non_exhaustive()
    }
}

/// Returns `names` as a list kept for the rest of the program, the same
/// one for an equal list: an error lists names it borrows for as long.
pub(super) fn kept(names: Vec<&'static str>) -> &'static [&'static str] {
    /// The lists kept so far.
    static KEPT: Mutex<Vec<&'static [&'static str]>> = Mutex::new(Vec::new());
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(&found) = kept.iter().find(|&&list| list == names.as_slice()) {
        return found;
    }
    let made: &'static [&'static str] = Box::leak(names.into_boxed_slice());
    kept.push(made);
    made
}
