// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! What the front door and every engine share: the [`Task`] an engine is
//! handed, the [`Answer`] it gives, and the trait [`BuiltIn`] each engine
//! of the crate implements; and for an engine from outside the crate, the
//! trait [`Decide`] and what it found, [`Found`].

use super::{Counter, Goal, NotTaken, Options, Refutation, Statistics};
#[cfg(doc)]
use super::{Disproof, Engine, Outcome, Verdict, prove_with};
#[cfg(feature = "search")]
use super::{Work, horn};
use crate::Error;
#[cfg(doc)]
use crate::limits::Progress;
#[cfg(feature = "search")]
use crate::limits::Refusal;
use crate::limits::{Limits, Reason};
#[cfg(feature = "search")]
use crate::linear::fragment::Fragment;
use crate::linear::fragment::Mode;
use crate::linear::nets::ProofStructure;
#[cfg(feature = "search")]
use crate::linear::occurrences::{Forest, OccId, Reading};
use crate::linear::proofs::Proof;
#[cfg(feature = "search")]
use crate::linear::proofs::{ProofNode, ProofNodeId};
#[cfg(feature = "search")]
use crate::memory;
#[cfg(feature = "search")]
use std::sync::OnceLock;

#[cfg(feature = "search")]
/// A goal as the engines are handed it: its occurrences of the forest,
/// the fragment and the mode it is searched in, and in intuitionistic
/// mode the forest's reading.
pub(crate) struct Task<'a> {
    /// The forest.
    pub(crate) forest: &'a Forest,
    /// The goal's occurrences. When the goal is the sequent itself, they
    /// are the roots in the forest's order.
    pub(crate) goal: &'a [OccId],
    /// The fragment searched in: the goal's own, or the one the options
    /// assert.
    pub(crate) fragment: Fragment,
    /// The mode.
    pub(crate) mode: Mode,
    /// The intuitionistic reading, in intuitionistic mode.
    pub(crate) reading: Option<&'a Reading<'a>>,
    /// Whether the goal is the sequent's roots.
    pub(crate) roots: bool,
    /// The Horn program the goal is, or `None` when it is none.
    ///
    /// The first to ask reads it: the dispatch's feature, the Horn
    /// engine's `admits` or its search. So a goal is read once.
    pub(super) program: OnceLock<Option<horn::Program>>,
}

#[cfg(feature = "search")]
/// What a search that keeps its proofs in an arena ended with: the
/// result, the arena, the counters and, for a first-order proof, its
/// instance table.
pub(crate) struct Finished {
    /// The node proving the goal, `None` for an unprovable goal, or why
    /// the search stopped.
    pub(crate) result: Result<Option<ProofNodeId>, Reason>,
    /// The arena the node lives in.
    pub(crate) nodes: Vec<ProofNode>,
    /// The counters.
    pub(crate) statistics: Statistics,
    /// The instance table of a first-order proof, whose members and
    /// witnesses the arena's nodes name; `None` for a propositional one.
    pub(crate) instances: Option<Box<crate::linear::Instances>>,
}

#[cfg(feature = "search")]
impl Finished {
    /// Returns the end of a search that gave up for `reason` before it
    /// found anything.
    pub(crate) fn gave_up(reason: Reason) -> Self {
        Self {
            result: Err(reason),
            nodes: Vec::new(),
            statistics: Statistics::default(),
            instances: None,
        }
    }
}

/// What an engine's search ended with: the result, its counters, the
/// proof net the net engine read its proof off, and the engine's own
/// refutation.
pub(crate) struct Answer {
    /// The proof, `None` for an unprovable goal, or why the search
    /// stopped.
    pub(crate) result: Result<Option<Proof>, Reason>,
    /// The counters.
    pub(crate) statistics: Statistics,
    /// The net found, from the net engine.
    pub(crate) net: Option<ProofStructure>,
    /// For an unprovable goal, why it is unprovable, where the engine
    /// knows more than that its search was exhaustive.
    pub(crate) refutation: Option<Refutation>,
}

impl Answer {
    #[cfg(feature = "search")]
    /// Returns the answer of an engine that keeps its proofs as nodes of
    /// an arena.
    ///
    /// The proof is built in the arena's own vector. The build asks
    /// `stop` as it goes, and a stop there ends it as a stop of the
    /// search does.
    pub(crate) fn of_arena(
        forest: &Forest,
        Finished {
            result,
            nodes,
            statistics,
            instances,
        }: Finished,
        stop: &mut dyn FnMut(u64) -> bool,
    ) -> Self {
        let result = result.and_then(|root| {
            root.map(|root| match instances {
                // A table that the proof's ids no longer number has run
                // past its indices.
                Some(table) => Proof::with_instances(forest.clone(), &table, nodes, root)
                    .map_err(|_| Reason::IndexLimit),
                None => {
                    Proof::polled(forest.clone(), nodes, root, &mut || stop(0)).map_err(|e| match e
                    {
                        Error::Refused(Refusal::Stopped { .. }) => Reason::Stopped,
                        e => panic!("the engine pushes premises before conclusions: {e}"),
                    })
                }
            })
            .transpose()
        });
        Self {
            result,
            statistics,
            net: None,
            refutation: None,
        }
    }
}

#[cfg(feature = "search")]
/// What every engine of the crate implements: which goals it takes, and
/// how it decides one.
///
/// An engine reads the options its variant of [`Engine`] names, and no
/// others. An engine from outside the crate implements [`Decide`]
/// instead.
pub(crate) trait BuiltIn {
    /// Refuses a goal the engine does not decide.
    ///
    /// # Errors
    ///
    /// The error the options get when they force the engine there:
    /// [`Error::EngineRefused`] with the [`NotTaken`] that says why.
    fn admits(&self, task: &Task<'_>) -> Result<(), Error>;

    /// Decides the goal under the options, and returns the engine's
    /// answer.
    ///
    /// It polls `stop` with the units of work done since the last poll,
    /// which `work` adds up for every thread of the search. It charges
    /// what the search holds to `account`.
    ///
    /// # Errors
    ///
    /// [`Error::ThreadPool`] when the threads of a parallel search cannot
    /// start.
    fn decide(
        &self,
        task: &Task<'_>,
        options: &Options,
        limits: &Limits,
        account: &memory::Account,
        work: &Work,
        stop: &mut dyn FnMut(u64) -> bool,
    ) -> Result<Answer, Error>;
}

/// A search for linear logic written outside the crate, which
/// [`prove_with`] runs as the crate runs its own engines.
///
/// The front door does around the engine what it does around its own: it
/// refuses a goal the mode or the fragment rule out, counts the engine's
/// work against [`Limits::work`] and tells the caller's stop the
/// [`Progress`], checks a proof with the crate's checker and a refutation
/// with [`Disproof::check`]'s checks, and looks for a refutation of its own
/// where the engine found none. The [`Outcome`] it answers names the engine
/// by [`name`](Self::name).
///
/// The memory an engine holds is its own: [`Limits::memory_bytes`] bounds
/// only what the front door holds (the goal's forest, the check, the
/// refutation). An engine that should keep to the bound counts what it
/// holds itself and answers [`Reason::MemoryLimit`].
///
/// The manual's chapter "Write your own engine" builds one step by step.
///
/// # Examples
///
/// An engine that proves `⊢ A, ~A` for an atom `A`, and leaves every other
/// goal undecided:
///
#[cfg_attr(feature = "parse", doc = "```")]
#[cfg_attr(not(feature = "parse"), doc = "```ignore")]
/// use deduxit::linear::{Proof, ProofNode, ProofNodeId};
/// use deduxit::linear::search::{Decide, Found, prove_with};
/// use deduxit::linear::{Forest, Goal, Member, Mode, Options, Sequent, Statistics, Verdict};
/// use deduxit::{Error, Limits, Reason};
///
/// struct Axioms;
///
/// impl Decide for Axioms {
///     fn name(&self) -> &'static str {
///         "axioms"
///     }
///
///     fn decide(
///         &self,
///         goal: Goal<'_>,
///         _: Mode,
///         _: &Options,
///         limits: &Limits,
///         _: &mut Statistics,
///         stop: &mut dyn FnMut(u64) -> bool,
///     ) -> Result<Found, Error> {
///         let forest = goal.forest();
///         let members = goal.occurrences();
///         if stop(1) {
///             return Ok(Found::Unknown(Reason::Stopped));
///         }
///         match *members {
///             [a, b] if forest.dual_literals(a, b) => {
///                 let nodes = vec![ProofNode::Ax(Member::from(a), Member::from(b))];
///                 let proof = Proof::build(forest.clone(), nodes, ProofNodeId::new(0), limits, |_| false)?;
///                 Ok(Found::Proved(Box::new(proof)))
///             }
///             _ => Ok(Found::Unknown(Reason::Incomplete)),
///         }
///     }
/// }
///
/// let sequent: Sequent = "A |- A".parse()?;
/// let forest = Forest::new(&sequent)?;
/// let (options, limits) = (Options::default(), Limits::default());
/// let outcome = prove_with(&Axioms, Goal::conclusion(&forest), Mode::CLASSICAL, &options, &limits, |_| false)?;
/// assert!(matches!(outcome.verdict(), Verdict::Proved(_)));
/// assert!(outcome.is_checked());
/// assert_eq!(outcome.engine().name(), "axioms");
/// # Ok::<(), deduxit::Error>(())
/// ```
pub trait Decide {
    /// Returns the engine's name, which the outcome names it by. Pick one
    /// that no engine of the crate has ([`Engine::NAMES`]), so that a
    /// reader of the outcome's JSON form tells them apart.
    fn name(&self) -> &'static str;

    /// Returns the counters of [`Statistics`] the engine fills, each with
    /// its label and what it counts for this engine ([`Counter::new`]).
    ///
    /// By default, `work` alone, which the front door fills.
    fn counters(&self) -> &'static [Counter] {
        Counter::WORK_ONLY
    }

    /// Returns whether the engine takes the goal in the mode, and if not,
    /// why: [`NotTaken::fragment`], [`NotTaken::mode`], [`NotTaken::Goal`]
    /// or [`NotTaken::Shape`]. The front door asks it before
    /// [`decide`](Self::decide), and answers a refusal with
    /// [`Error::EngineRefused`].
    ///
    /// By default it takes every goal.
    ///
    /// # Errors
    ///
    /// The [`NotTaken`] that says why the engine does not take the goal.
    fn admits(&self, goal: Goal<'_>, mode: Mode) -> Result<(), NotTaken> {
        let _ = (goal, mode);
        Ok(())
    }

    /// Decides the goal in the mode: a proof, that it has none, or that
    /// the engine could not tell.
    ///
    /// The goal's sequent is [`Goal::occurrences`] of [`Goal::forest`]. A
    /// proof is built over a clone of that forest
    /// ([`Proof::build`](crate::linear::proofs::Proof::build)), its root
    /// concluding the goal's occurrences. In an intuitionistic mode the
    /// forest's reading tells which occurrence is the goal's output
    /// ([`Reading::of_mode`](crate::linear::Reading::of_mode)).
    ///
    /// Ask `stop` often, with the units of work done since the last ask,
    /// in the engine's own unit; a count past `u64::MAX` stays there. It answers true once the caller's stop
    /// fired or the work passed [`Limits::work`]: then return
    /// [`Found::Unknown`] with [`Reason::Stopped`], which the front door
    /// turns into [`Reason::WorkLimit`] where the work bound ended it. The
    /// counters of [`Statistics`] the engine lists in
    /// [`counters`](Self::counters) are its to set; the front door sets
    /// `work`, the units told to `stop`.
    ///
    /// # Errors
    ///
    /// Whatever stops the engine from answering. A refusal at a bound
    /// ([`Refusal`]) is better given as [`Found::Unknown`] with the
    /// [`Reason`] it stands for, which the outcome then carries.
    fn decide(
        &self,
        goal: Goal<'_>,
        mode: Mode,
        options: &Options,
        limits: &Limits,
        statistics: &mut Statistics,
        stop: &mut dyn FnMut(u64) -> bool,
    ) -> Result<Found, Error>;
}

/// What an engine from outside the crate found ([`Decide::decide`]).
///
/// [`prove_with`] makes the outcome's [`Verdict`] of it: it checks a proof
/// and a refutation before it says the goal is proved or unprovable.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub enum Found {
    /// A proof of the goal, which the crate's checker then checks.
    Proved(Box<Proof>),
    /// The goal has no proof. With a refutation, why: it is checked as
    /// [`Disproof::check`] checks one, and refused where it does not hold.
    /// A saturated set or a basis is the refutation of last resort, as
    /// for the crate's own engines: where the counts or a classical
    /// assignment refute the goal, the verdict takes theirs. Without a
    /// refutation, or with [`Refutation::Exhausted`], the verdict rests on
    /// the engine's search, unless the front door finds one of its own.
    Unprovable(Option<Refutation>),
    /// The engine could not tell, for the reason given.
    Unknown(Reason),
}
