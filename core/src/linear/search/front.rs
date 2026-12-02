// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

#[cfg(all(doc, feature = "search"))]
use super::BuiltIn;
#[cfg(doc)]
use super::{Decide, NotTaken};
#[cfg(feature = "search")]
use super::{Options, Work, decide_goal};
use super::{Outcome, Verdict, checked};
use crate::Error;
use crate::limits::{Limits, Progress};
use crate::linear::fragment::{Fragment, Mode};
use crate::linear::occurrences::{Forest, Member, OccId, Reading};
use crate::linear::proofs::Proof;
use crate::linear::sequents::Sequent;
#[cfg(feature = "search")]
use crate::memory;
#[cfg(doc)]
use crate::{Phase, Reason, Refusal};

#[cfg(feature = "search")]
/// Decides a sequent in a mode, and returns the outcome.
///
/// The outcome holds the verdict (with the proof, if there is one), the
/// fragment detected, the engine that ran and the statistics of the run.
/// The engine is the one the sequent's fragment and the mode call for,
/// unless the options force one. The search runs under the default
/// [`Limits`] and never stops early; [`prove_within`] takes limits and a
/// stop condition.
///
/// Every proof returned has passed the checker, unless [`Options::check`]
/// is off.
///
/// Needs the cargo feature `search` (on by default).
///
/// # Errors
///
/// - [`Error::FragmentMismatch`]: the sequent is outside the fragment the
///   options assert.
/// - [`Error::NotIntuitionistic`]: in intuitionistic mode, the sequent
///   has no intuitionistic reading.
/// - [`Error::IntuitionisticMix`]: intuitionistic mode with Mix.
/// - [`Error::EngineRefused`]: the options force an engine that does not
///   search this sequent, with the [`NotTaken`] that says why. The net
///   engine takes unit-free MLL only, and not in affine mode. The focused
///   engine is refused in intuitionistic mode, the two-sided engine in
///   classical mode. The additive engine takes two additive-only formulas
///   only, the Horn engine a Horn program only.
/// - [`Refusal::Occurrences`]: the sequent unfolds to more subformula
///   occurrences than `limits.occurrences` allows.
/// - [`Error::Rejected`]: the checker rejects a proof an engine found.
///   This is a defect of the library, not a verdict.
/// - [`Error::ThreadPool`]: on several threads, they cannot start.
///
/// A check of the proof that a bound or the stop gives up is no error.
/// The verdict is then [`Verdict::Unknown`]: with [`Reason::Unchecked`]
/// when the check would hold more than `limits.memory_bytes`, and with
/// [`Reason::WorkLimit`] or [`Reason::Stopped`] when `limits.work` or the
/// stop ends it.
///
/// # Examples
///
#[cfg_attr(feature = "parse", doc = "```")]
#[cfg_attr(not(feature = "parse"), doc = "```ignore")]
/// use deduxit::linear::{Engine, Fragment, Mode, Options, Sequent, Verdict, prove};
///
/// let sequent: Sequent = "A, A -o B |- B".parse()?;
/// let outcome = prove(&sequent, Mode::CLASSICAL, &Options::default())?;
/// assert_eq!(outcome.fragment(), Fragment::MLL);
/// assert_eq!(*outcome.engine(), Engine::Focus);
/// let net = Options::default().with_engine(Some(Engine::Net));
/// let by_net = prove(&sequent, Mode::CLASSICAL, &net)?;
/// assert!(by_net.net().is_some(), "the net engine returns the net it found");
/// let Verdict::Proved(proof) = outcome.verdict() else {
///     panic!("provable");
/// };
/// assert_eq!(
///     proof.derivation()?.to_string(),
///     "─────── ax   ─────── ax\n\
///      ⊢ ~A, A      ⊢ ~B, B\n\
///      ──────────────────── ⊗\n\
///     \x20 ⊢ ~A, A ⊗ ~B, B"
/// );
///
/// let sequent: Sequent = "|- A par B, ~A, ~B".parse()?;
/// let outcome = prove(&sequent, Mode::CLASSICAL, &Options::default())?;
/// assert!(matches!(outcome.verdict(), Verdict::Unprovable(_)));
/// let outcome = prove(&sequent, Mode::CLASSICAL.with_mix(), &Options::default())?;
/// assert!(matches!(outcome.verdict(), Verdict::Proved(_)));
/// # Ok::<(), deduxit::Error>(())
/// ```
pub fn prove(sequent: &Sequent, mode: Mode, options: &Options) -> Result<Outcome, Error> {
    prove_within(sequent, mode, options, &Limits::default(), |_| false)
}

#[cfg(feature = "search")]
/// Decides a sequent as [`prove`] does, within `limits`, and gives up
/// with [`Reason::Stopped`] once `stop` returns true.
///
/// The limits bound:
/// - the sequent's forest, by `limits.occurrences`;
/// - the search's structures and the check of its proof, by
///   `limits.memory_bytes`;
/// - the search's recursion, by `limits.recursion_depth`;
/// - the search's work, and the check's, each by `limits.work`.
///
/// The stop condition is the caller's: a deadline on the caller's clock,
/// or a flag an interrupt handler sets. This crate has no clock of its
/// own. `|_| false` never stops. The condition is told the [`Progress`]
/// at every poll: [`Phase::Search`] during the
/// search, [`Phase::Refute`] while a refuter looks
/// for a disproof after it, and [`Phase::Check`]
/// while what it found is checked.
///
/// Where it is polled: the engines poll at every stable sequent or
/// literal chosen, and inside every loop that can run long between two of
/// them. On a forest of tens of thousands of occurrences, they also poll
/// between the passes that set the search up. The check of a proof found
/// polls every 4 096 nodes. The building of the forest before the search
/// is not polled, nor are single passes over the forest, each linear in
/// it.
///
/// Make the condition cheap to ask, and ask it at every poll. One that
/// reads a clock only every so many polls is late by that many polls, and
/// on a large sequent a poll can come many milliseconds after the last.
///
/// Needs the cargo feature `search` (on by default).
///
/// # Errors
///
/// Those of [`prove`], under `limits`.
///
/// # Examples
///
#[cfg_attr(feature = "parse", doc = "```")]
#[cfg_attr(not(feature = "parse"), doc = "```ignore")]
/// use deduxit::linear::{Options, Verdict, prove_within};
/// use deduxit::{Limits, Phase, Progress, Reason, linear::{Mode, Sequent}};
/// use std::time::{Duration, Instant};
///
/// let sequent: Sequent = "|- (a & b) + (a & c), ~a par (~b & ~c)".parse()?;
/// let (options, limits) = (Options::default(), Limits::default());
///
/// // `|_| false` never stops: the search ends at a verdict or a bound.
/// let outcome = prove_within(&sequent, Mode::CLASSICAL, &options, &limits, |_| false)?;
/// assert!(!matches!(outcome.verdict(), Verdict::Unknown(_)));
///
/// // A deadline on the caller's clock.
/// let deadline = Instant::now() + Duration::from_secs(10);
/// let outcome = prove_within(&sequent, Mode::CLASSICAL, &options, &limits, |_| {
///     Instant::now() >= deadline
/// })?;
/// assert!(!matches!(outcome.verdict(), Verdict::Unknown(Reason::Stopped)));
///
/// // A deadline for the search alone. What runs after the search (the
/// // refuters, the check) runs on within its own bounds.
/// let outcome = prove_within(&sequent, Mode::CLASSICAL, &options, &limits, |p: Progress| {
///     p.phase == Phase::Search && Instant::now() >= deadline
/// })?;
/// assert!(!matches!(outcome.verdict(), Verdict::Unknown(Reason::Stopped)));
/// # Ok::<(), deduxit::Error>(())
/// ```
pub fn prove_within(
    sequent: &Sequent,
    mode: Mode,
    options: &Options,
    limits: &Limits,
    stop: impl FnMut(Progress) -> bool,
) -> Result<Outcome, Error> {
    let forest = Forest::within(sequent, limits)?;
    prove_goal(Goal::conclusion(&forest), mode, options, limits, stop)
}

/// Decides a goal of a forest with cut formulas by `run` on a forest of
/// its own, so that no engine sees a cut formula.
///
/// The own forest is that of a cut-free sequent over the same arena,
/// whose roots are the goal's formulas. Intuitionistically, the
/// hypotheses come first, left of `⊢`, then the goal's output. It
/// numbers each formula's occurrences as the goal's forest does, shifted.
///
/// A proof found is carried back by the shift, as a proof of the goal.
/// It is checked again there when it was checked. A disproof is the own
/// sequent's, whose formulas are the goal's.
pub(super) fn on_own_forest(
    goal: Goal<'_>,
    mode: Mode,
    limits: &Limits,
    stop: &mut dyn FnMut(Progress) -> bool,
    run: impl FnOnce(&Forest, &mut dyn FnMut(Progress) -> bool) -> Result<Outcome, Error>,
) -> Result<Outcome, Error> {
    let forest = goal.forest;
    let mut members: Vec<OccId> = goal.occurrences().into_owned();
    let antecedents = if mode.is_intuitionistic() {
        let reading = Reading::of_mode(forest, mode).map_err(Error::NotIntuitionistic)?;
        let outputs = reading.outputs(members.iter().copied());
        if outputs != 1 {
            return Err(Error::GoalOutputs { count: outputs });
        }
        // Stable, so the hypotheses keep their order.
        members.sort_by_key(|&o| reading.position(o) == crate::linear::Position::Output);
        Some(members.len() as u32 - 1)
    } else {
        None
    };
    let sequent = forest.sequent();
    let own = Sequent::from_parts(
        sequent.nodes().to_vec(),
        members.iter().map(|&o| forest.node(o)).collect(),
        sequent.atom_names().to_vec(),
        antecedents,
        sequent.fo.clone(),
    );
    let own = Forest::within(&own, limits)?;
    let mut outcome = run(&own, stop)?;
    let Verdict::Proved(proof) = &outcome.verdict else {
        return Ok(outcome);
    };
    // An occurrence of the own forest, in the goal's forest: its formula's
    // member, plus how far into the formula it lies.
    let lift = |m: Member| {
        let o = m.occ();
        let root = own.root(o);
        let i = own.roots().partition_point(|&r| r < root);
        Ok::<_, Error>(Member::from(OccId::new(
            members[i].get() + (o.get() - root.get()),
        )))
    };
    let nodes = proof
        .nodes()
        .iter()
        .map(|&node| node.renamed(lift))
        .collect::<Result<Vec<_>, _>>()?;
    let carried = if goal.conclusion {
        Proof::new(forest.clone(), nodes, proof.root())?
    } else {
        Proof::new_of_goal(forest.clone(), goal.members, nodes, proof.root())?
    };
    let carried = match proof.mode() {
        Some(mode) => carried.with_mode(mode),
        None => carried,
    };
    if outcome.checked
        && let Some(reason) = checked(&carried, mode, limits, limits, &mut *stop)?
    {
        // A check the bounds or the stop gave up is no fault of the input,
        // as `conclude` answers it.
        outcome.verdict = Verdict::Unknown(reason);
        outcome.checked = false;
        return Ok(outcome);
    }
    outcome.verdict = Verdict::Proved(Box::new(carried));
    Ok(outcome)
}

/// What a search decides: a multiset of a forest's occurrences, read as
/// the sequent of those subformulas.
///
/// It is the forest's conclusion (its roots, in any order) or any other
/// multiset of its occurrences, such as a goal an interactive proof left
/// open. [`prove_goal`] decides it.
#[derive(Clone, Copy, Debug)]
pub struct Goal<'a> {
    /// The forest.
    pub(super) forest: &'a Forest,
    /// The members, as given; empty for the conclusion.
    pub(super) members: &'a [Member],
    /// Whether the members are the roots.
    pub(super) conclusion: bool,
}

impl<'a> Goal<'a> {
    /// Returns the forest's conclusion, the sequent itself, as a goal.
    pub fn conclusion(forest: &'a Forest) -> Self {
        Self {
            forest,
            members: &[],
            conclusion: true,
        }
    }

    /// Returns the goal of the members given, in any order and with
    /// repeats. The roots in any order are the conclusion.
    ///
    /// A goal is a sequent of closed formulas, so no member may lie below a
    /// quantifier, whose variable it may hold. The searches would read such
    /// a variable by its depth: one variable as two atoms below binders of
    /// two depths (`p(#0)` and `p(#1)` for one `x`), and two variables as
    /// one atom at the same depth (`p(#0)` for `x` and for `y`). A member
    /// that does not use the variable is refused all the same.
    ///
    /// # Errors
    ///
    /// [`Error::IndexOutOfBounds`] for a member outside the forest, and
    /// [`Error::GoalBelowQuantifier`] for one below a quantifier.
    pub fn new(forest: &'a Forest, members: &'a [Member]) -> Result<Self, Error> {
        if let Some(m) = members.iter().find(|m| m.index() >= forest.len()) {
            return Err(Error::IndexOutOfBounds {
                space: crate::limits::Space::Occurrence,
                index: m.index(),
                len: forest.len(),
            });
        }
        if forest.has_binders()
            && let Some(m) = members.iter().find(|m| below_binder(forest, m.occ()))
        {
            return Err(Error::GoalBelowQuantifier { member: m.index() });
        }
        let occurrences: Vec<OccId> = members.iter().map(|m| m.occ()).collect();
        Ok(Self {
            forest,
            members,
            conclusion: forest.is_roots(&occurrences),
        })
    }

    /// Returns whether the goal is the forest's conclusion.
    pub fn is_conclusion(&self) -> bool {
        self.conclusion
    }

    /// Returns the forest.
    pub fn forest(&self) -> &'a Forest {
        self.forest
    }

    /// Returns the goal's occurrences, the sequent an engine must prove:
    /// the roots in the forest's order for the conclusion, the members as
    /// given otherwise, repeats and all.
    ///
    /// # Examples
    ///
    #[cfg_attr(feature = "parse", doc = "```")]
    #[cfg_attr(not(feature = "parse"), doc = "```ignore")]
    /// use deduxit::linear::{Forest, Goal, Member, OccId, Sequent};
    ///
    /// let sequent: Sequent = "|- ~A, A * B, ~B".parse()?;
    /// let forest = Forest::new(&sequent)?;
    /// let roots = Goal::conclusion(&forest);
    /// assert_eq!(*roots.occurrences(), *forest.roots());
    ///
    /// // The `A` and the `~A`: what a proof of `A * B` leaves on one side.
    /// let members = [Member::new(2), Member::new(0)];
    /// let goal = Goal::new(&forest, &members)?;
    /// assert_eq!(*goal.occurrences(), [OccId::new(2), OccId::new(0)]);
    /// # Ok::<(), deduxit::Error>(())
    /// ```
    pub fn occurrences(&self) -> std::borrow::Cow<'a, [OccId]> {
        if self.conclusion {
            std::borrow::Cow::Borrowed(self.forest.roots())
        } else {
            std::borrow::Cow::Owned(self.members.iter().map(|m| m.occ()).collect())
        }
    }
}

/// Returns whether `o` lies below a quantifier: a binder among the
/// occurrences before it in its root's subtree, in preorder, whose subtree
/// holds it.
fn below_binder(forest: &Forest, o: OccId) -> bool {
    forest
        .subtree(forest.root(o))
        .take_while(|&b| b < o)
        .any(|b| forest.kind(b).is_binder() && forest.is_below(o, b))
}

#[cfg(feature = "search")]
/// Decides a [`Goal`] within `limits` and until `stop` returns true, as
/// [`prove_within`] does.
///
/// A goal is a multiset of a forest's occurrences, given in any order,
/// read as the sequent of those subformulas. The roots are the sequent
/// itself, and [`prove_within`] is this function on them. Any other goal
/// is one an interactive proof leaves open. The engine is the one the
/// goal's own fragment calls for, except that the net engine works on the
/// roots only.
///
/// The proof of a goal other than the roots is a [`Proof`] whose root
/// concludes the goal. It records the goal ([`Proof::goal`]), and
/// [`Proof::check`] checks it against that goal. It is meant to be
/// grafted onto the goal, as the interactive state does. Where a proof of
/// the sequent is needed, it is refused ([`Error::GoalProof`]). Every
/// proof records the mode it was found in ([`Proof::mode`]).
///
/// Needs the cargo feature `search` (on by default).
///
/// # Errors
///
/// Those of [`prove`], plus [`Error::GoalOutputs`] for an
/// intuitionistic goal without exactly one formula on the right of `⊢`,
/// and [`Error::EngineRefused`] with [`NotTaken::Goal`] for the net engine
/// forced on a goal other than the roots.
///
/// # Examples
///
#[cfg_attr(feature = "parse", doc = "```")]
#[cfg_attr(not(feature = "parse"), doc = "```ignore")]
/// use deduxit::linear::{Goal, Options, Verdict, prove_goal};
/// use deduxit::{Limits, linear::{Forest, Member, Mode, Sequent}};
///
/// // The sequent is ⊢ ~A, A ⊗ ~B, B, with the occurrences 0: ~A,
/// // 1: A ⊗ ~B, 2: A, 3: ~B, 4: B. The goal ⊢ ~A, A is the left premise
/// // of the ⊗.
/// let sequent: Sequent = "A, A -o B |- B".parse()?;
/// let forest = Forest::new(&sequent)?;
/// let members = [Member::new(0), Member::new(2)];
/// let goal = Goal::new(&forest, &members)?;
/// let limits = Limits::default();
/// let outcome = prove_goal(goal, Mode::CLASSICAL, &Options::default(), &limits, |_| false)?;
/// assert!(matches!(outcome.verdict(), Verdict::Proved(_)));
/// # Ok::<(), deduxit::Error>(())
/// ```
pub fn prove_goal(
    goal: Goal<'_>,
    mode: Mode,
    options: &Options,
    limits: &Limits,
    mut stop: impl FnMut(Progress) -> bool,
) -> Result<Outcome, Error> {
    if goal.forest.has_cuts() {
        return on_own_forest(goal, mode, limits, &mut stop, |own, stop| {
            prove_goal(Goal::conclusion(own), mode, options, limits, stop)
        });
    }
    // The search holds the input as long as it runs, so the bound counts
    // the input too.
    let account = memory::Account::holding(limits.memory_bytes, goal.forest.held_bytes() as u64);
    let work = Work::new(limits.work);
    decide_goal(goal, mode, options, limits, &account, &work, &mut stop)
}

/// Returns the smallest fragment the goal's subformulas lie in: the
/// sequent's own fragment for the roots, and possibly a smaller one for an
/// open goal deeper in the forest.
pub(crate) fn goal_fragment(forest: &Forest, goal: &[OccId]) -> Fragment {
    let mut fragment = Fragment::EMPTY;
    for &o in goal {
        for x in forest.subtree(o) {
            fragment |= forest.kind(x).fragment();
        }
    }
    fragment
}
