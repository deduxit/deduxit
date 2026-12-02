// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Cut elimination on proof terms.
//!
//! [`step`] reduces one cut, the caller's or the strategy's, and says
//! which cut and by which case. [`eliminate`] takes steps by the strategy
//! until no cut is left or a bound is reached.
//!
//! Every proof a step makes lives over the forest of the proof it was
//! made from, and every cut it makes is on an occurrence of the cut
//! formula's tree: a key case cuts the subformulas of the formula cut,
//! and the other cases cut the occurrence they were given. A step copies
//! nothing in the forest. A contraction or a commutation over `&` makes a
//! second cut of a subproof that both cuts share, and a copy of a box
//! shares the box's subproof, as the arena shares any subproof.
//!
//! The exponentials are those of the dyadic calculus: a `?` step moves
//! its formula into the unrestricted zone, and a copy uses it from there.
//! So a box `!A` cut against a `?A⊥` that a `?` step took into the zone
//! moves up the other premise with that step. On its way:
//! - at a copy of `A⊥` it is a *dereliction*: the box's content is cut
//!   against the copy's premise;
//! - it is a *contraction* where that premise still uses `A⊥`: the
//!   content is cut, and the box is kept for the uses above;
//! - a box it meets, it enters;
//! - a subproof that does not use `A⊥` *weakens* the box away.
//!
//! At first order a member is an instance: an occurrence under binders,
//! with the terms they were opened with. The cases read members through
//! the proof's instance table and are the propositional ones, with one
//! more key case: `∀x.A` against `∃x.A⊥` with the witness `t` cuts `A`
//! with `t` for `x`, and substitutes the witness for the eigenvariable
//! throughout the `∀` premise. A subproof shared under the cut is
//! substituted in a copy. A `∀` step that a step remakes while the proof
//! still reads the original elsewhere gets an eigenvariable of its own, so
//! every eigenvariable stays introduced by one step.
//!
//! A step is checked, not trusted. [`step`] returns a proof the checker
//! accepts for the same conclusion in the mode it was given, and
//! [`eliminate`] checks every proof it reaches before its next step, and
//! the last one before it returns.

use crate::Error;
use crate::hash::{HashMap, HashSet};
use crate::limits::{Limits, Phase, Progress, Refusal};
use crate::linear::fragment::Mode;
use crate::linear::occurrences::{Forest, Member, OccId, Position, Reading};
use crate::linear::proofs::check::{self, Allowance, CheckError, Facts, Observer, State};
use crate::linear::proofs::multiset::Multiset;
use crate::linear::proofs::{Branch, Proof, ProofNode, ProofNodeId};
use crate::terms::{Eigen, FoTermId};

/// How an elimination proceeds and when it stops.
///
/// # JSON
///
/// With the feature `serialize` an object of the fields, the bounds a
/// number or `null`; a missing field takes its default and a misspelt one
/// is refused.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(default, deny_unknown_fields)
)]
pub struct Options {
    /// Which cut a step reduces when the caller names none.
    pub strategy: Strategy,
    /// The most steps [`eliminate`] takes.
    #[cfg_attr(feature = "serialize", serde(with = "crate::serialize::exact"))]
    pub steps: Option<u64>,
    /// The most nodes a proof made by a step may have. On a proof net
    /// ([`nets::cut`](crate::linear::nets::cut)), the most vertices a net
    /// made by a step may have.
    #[cfg_attr(feature = "serialize", serde(with = "crate::serialize::exact"))]
    pub nodes: Option<u64>,
    /// For a front end that draws every step of an elimination, on a proof
    /// or on a net, the most bytes those drawings take together. Past it,
    /// the steps are taken undrawn. The library draws none itself.
    #[cfg_attr(feature = "serialize", serde(with = "crate::serialize::exact"))]
    pub drawn_bytes: Option<u64>,
}

impl Options {
    /// The default bound on steps: ten thousand.
    pub const DEFAULT_STEPS: u64 = 10_000;
    /// The default bound on a proof's nodes: a hundred thousand, which is
    /// 1.6 MB of arena.
    pub const DEFAULT_NODES: u64 = 100_000;
    /// The default bound on the bytes the drawings of an elimination's
    /// steps take together: 256 MiB, four drawings at the default bound on
    /// one drawing.
    pub const DEFAULT_DRAWN_BYTES: u64 = 256 << 20;

    /// Returns the options with another [`strategy`](Self::strategy).
    #[must_use]
    pub const fn with_strategy(self, strategy: Strategy) -> Self {
        Self { strategy, ..self }
    }

    /// Returns the options with another bound on [`steps`](Self::steps).
    #[must_use]
    pub const fn with_steps(self, steps: Option<u64>) -> Self {
        Self { steps, ..self }
    }

    /// Returns the options with another bound on [`nodes`](Self::nodes).
    #[must_use]
    pub const fn with_nodes(self, nodes: Option<u64>) -> Self {
        Self { nodes, ..self }
    }

    /// Returns the options with another bound on
    /// [`drawn_bytes`](Self::drawn_bytes).
    #[must_use]
    pub const fn with_drawn_bytes(self, drawn_bytes: Option<u64>) -> Self {
        Self {
            drawn_bytes,
            ..self
        }
    }
}

impl Default for Options {
    /// The strategy [`Strategy::Topmost`] within
    /// [`DEFAULT_STEPS`](Self::DEFAULT_STEPS),
    /// [`DEFAULT_NODES`](Self::DEFAULT_NODES) and
    /// [`DEFAULT_DRAWN_BYTES`](Self::DEFAULT_DRAWN_BYTES).
    fn default() -> Self {
        Self {
            strategy: Strategy::default(),
            steps: Some(Self::DEFAULT_STEPS),
            nodes: Some(Self::DEFAULT_NODES),
            drawn_bytes: Some(Self::DEFAULT_DRAWN_BYTES),
        }
    }
}

/// Which cut a step reduces when the caller names none.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum Strategy {
    /// The cut that comes first in the proof's arena, so that no cut
    /// stands above it. Its steps, and those of the cuts they make, each
    /// work on a smaller formula or between smaller premises. That is the
    /// classical argument that elimination ends.
    #[default]
    Topmost,
}

impl Strategy {
    /// Returns the cut of `proof` the strategy reduces next, or `None`
    /// for a cut-free proof.
    pub fn pick(self, proof: &Proof) -> Option<ProofNodeId> {
        match self {
            Self::Topmost => proof
                .ids()
                .find(|&id| matches!(proof.node(id), ProofNode::Cut(..))),
        }
    }
}

/// What a step did to the cut it reduced, by the usual name of the case.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum Case {
    /// A premise is an axiom on the cut formula: the other premise takes
    /// the axiom's other literal in its place.
    Axiom,
    /// `A ⊗ B` against `A⊥ ⅋ B⊥`: two cuts, on `A` and on `B`.
    TensorPar,
    /// `1` against `⊥`: the `⊥` premise's own premise.
    OneBot,
    /// `A & B` against `A⊥ ⊕ B⊥`: one cut, on the subformula the `⊕`
    /// chose.
    WithPlus,
    /// A weakened formula. A box cut against a `?A⊥` that the rest of the
    /// subproof does not use, or that a `?w` brought in, is erased. In
    /// affine mode a weakened cut formula erases the other premise, whose
    /// formulas are weakened in.
    Weakening,
    /// A box cut against the last copy of `A⊥`: the box's content cut
    /// against the copy's premise.
    Dereliction,
    /// A box cut against a copy of `A⊥` whose premise uses `A⊥` again: the
    /// box's content is cut against the copy's premise, and the box kept
    /// for the other uses. Or a box cut against a rule both of whose
    /// premises use `A⊥`: the box is cut against each premise.
    Contraction,
    /// A box cut against a box whose content uses `A⊥`: the cut enters
    /// that box.
    BoxIntoBox,
    /// `∀x.A` against `∃x.A⊥` with the witness `t`: one cut, on `A` with
    /// `t` for `x`, and the witness substituted for the `∀` step's
    /// eigenvariable throughout its premise.
    ForallExists,
    /// The cut moves above a rule of one premise that does not act on the
    /// cut formula: into the premise of that rule that holds the formula,
    /// or into both premises of a `&`. At a `⊤`, which absorbs the cut
    /// formula, the cut and the other premise are gone.
    Commutative,
}

impl Case {
    /// Every case, in the order of declaration.
    pub const ALL: &'static [Self] = &[
        Self::Axiom,
        Self::TensorPar,
        Self::OneBot,
        Self::WithPlus,
        Self::Weakening,
        Self::Dereliction,
        Self::Contraction,
        Self::BoxIntoBox,
        Self::ForallExists,
        Self::Commutative,
    ];

    /// Returns the case's name as a phrase: `the axiom case`, `the key
    /// case of ⊗ and ⅋`, `weakening`, `a box entering a box`, `the key
    /// case of ∀ and ∃`, …
    pub const fn name(self) -> &'static str {
        match self {
            Self::Axiom => "the axiom case",
            Self::TensorPar => "the key case of ⊗ and ⅋",
            Self::OneBot => "the key case of 1 and ⊥",
            Self::WithPlus => "the key case of & and ⊕",
            Self::Weakening => "weakening",
            Self::Dereliction => "dereliction",
            Self::Contraction => "contraction",
            Self::BoxIntoBox => "a box entering a box",
            Self::ForallExists => "the key case of ∀ and ∃",
            Self::Commutative => "a commutative case",
        }
    }
}

/// One step of an elimination: which cut it reduced and how.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Step {
    /// The cut reduced, a node of the proof the step was taken on.
    pub cut: ProofNodeId,
    /// The occurrence of the cut formula it cut.
    pub formula: Member,
    /// The case.
    pub case: Case,
    /// The node of the proof the step was taken on where the step acted
    /// besides the cut, if any: the rule a commutative case moved the cut
    /// above, the copy a dereliction or a contraction opened, or the box
    /// that a box entered.
    pub above: Option<ProofNodeId>,
}

/// A step and the proof it made.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub struct Reduction {
    /// The proof after the step, over the same forest and of the same
    /// conclusion, which the checker accepted in the step's mode.
    pub proof: Proof,
    /// What the step did.
    pub step: Step,
}

/// Why an elimination ended.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// No cut is left.
    CutFree,
    /// A bound or the stop ended it, with the proof reached so far.
    Refused(Refusal),
}

/// The outcome of an elimination: the last proof it reached, the steps
/// that led there and why it ended.
///
/// # JSON
///
/// With the feature `serialize`, written only: `{"version": 6, "proof":
/// {…}, "steps": [{"cut": 7, "formula": 9, "case": "tensor_par"}, …],
/// "end": "cut_free"}`.
/// - `proof` is in [`Proof`]'s form without `version`.
/// - Each step's `cut` is a node of the proof it was taken on, `formula`
///   the occurrence it cut, `case` the [`Case`] in snake case, and
///   `above` the node [`Step::above`] names, where there is one.
/// - `end` is `cut_free`, or `refused` with `reason`, the refusal in an
///   error's form.
///
/// The wire level in `version` is the proof's: 6 for a sequent with cut
/// formulas ([`wire`](crate::wire)).
#[non_exhaustive]
#[derive(Clone, Debug)]
pub struct Elimination {
    /// The last proof reached, which the checker accepted: cut-free when
    /// the elimination ended at [`End::CutFree`].
    pub proof: Proof,
    /// The steps taken, in order, each on the proof the step before made.
    pub steps: Vec<Step>,
    /// Why the elimination ended.
    pub end: End,
}

/// Reduces one cut of `proof`: the one at `at`, or the one the strategy
/// of `options` picks.
///
/// It checks the proof in `mode`, takes the step and checks the proof the
/// step made, each check within `limits` and asking `stop`.
/// [`eliminate`] takes such steps until no cut is left.
///
/// # Errors
///
/// - The checker's error for a proof that is not one in `mode`.
/// - [`Error::NoCut`] for an `at` that is no cut, or a proof without one.
/// - [`Refusal::Elimination`] for a proof made past `options.nodes`, and
///   the refusals of the checks.
/// - [`Error::ReductionRejected`] where the checker refuses the proof made: a
///   defect of this crate.
pub fn step(
    proof: &Proof,
    mode: Mode,
    at: Option<ProofNodeId>,
    options: &Options,
    limits: &Limits,
    mut stop: impl FnMut(Progress) -> bool,
) -> Result<Reduction, Error> {
    stepped(proof, mode, at, options, limits, &mut stop)
}

/// [`step`] with the stop as a trait object, so that the step is
/// compiled once, not once per caller's closure.
fn stepped(
    proof: &Proof,
    mode: Mode,
    at: Option<ProofNodeId>,
    options: &Options,
    limits: &Limits,
    mut stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Reduction, Error> {
    let record = Record::of(proof, mode, limits, &mut stop).map_err(Error::Check)?;
    let cut = chosen(proof, at, options)?.ok_or(Error::NoCut { node: None })?;
    let (made, step) =
        reduce(proof, &record, mode, cut, options, limits, &mut stop).map_err(Error::Refused)?;
    let reading = check::reading(&made, mode).map_err(Error::Check)?;
    let allowance = Allowance::new(limits, Phase::Eliminate, &mut stop);
    match check::examine(
        &made,
        &made.conclusion(),
        mode,
        reading.as_ref(),
        allowance,
        &mut (),
    ) {
        Ok(()) => Ok(Reduction { proof: made, step }),
        Err(refused @ CheckError::Refused(_)) => Err(Error::Check(refused)),
        Err(invalid) => Err(Error::ReductionRejected(Box::new(invalid))),
    }
}

/// Eliminates the cuts of `proof` step by step, until none is left or a
/// bound or `stop` ends the elimination.
///
/// The first step reduces the cut at `at` where one is given; every other
/// step reduces the cut the strategy of `options` picks. When a bound of
/// `options` or `limits`, or `stop`, ends the elimination, the proof
/// reached is returned with its cuts and the refusal that ended it.
///
/// Every proof reached is checked in `mode` before the next step is taken
/// on it, and the last one before it is returned. `each` gets every step,
/// with the proof it was taken on, once the proof the step made has
/// passed its check: a caller draws every step there. `limits` bound each
/// check. `stop` is asked between steps and by the checks.
///
/// # Examples
///
/// A proof of `a ⊢ a` with a cut on `a`, made in a session, loses its cut
/// in one step:
///
#[cfg_attr(all(feature = "parse", feature = "interactive"), doc = "```")]
#[cfg_attr(
    not(all(feature = "parse", feature = "interactive")),
    doc = "```ignore"
)]
/// use deduxit::Limits;
/// use deduxit::linear::proofs::cut::{self, Case, End};
/// use deduxit::linear::{CutFormula, InputOptions, Interactive, Mode, Options, Sequent};
/// use deduxit::view::ViewOptions;
///
/// let (mode, limits) = (Mode::CLASSICAL, Limits::default());
/// let sequent: Sequent = "a |- a".parse()?;
/// let mut session = Interactive::new(&sequent, mode)?;
/// let goal = session.goals().next().unwrap();
/// let formula = CutFormula::parse_within("a", mode, &InputOptions::default(), &limits)?;
/// session.cut(goal, &formula, &[0], &limits)?;
/// // The closures `|_| false` never stop.
/// session.close_all(&Options::default(), &ViewOptions::default(), &limits, |_| false);
/// let proof = session.finished(&limits, |_| false)?;
/// assert!(!proof.is_cut_free());
///
/// let options = cut::Options::default();
/// let done = cut::eliminate(&proof, mode, None, &options, &limits, |_| false, |_, _| {})?;
/// assert_eq!(done.end, End::CutFree);
/// assert!(done.proof.is_cut_free());
/// let cases: Vec<Case> = done.steps.iter().map(|step| step.case).collect();
/// assert_eq!(cases, [Case::Axiom]);
/// # Ok::<(), deduxit::Error>(())
/// ```
///
/// # Errors
///
/// - The checker's error for a proof that is not one in `mode`, or its
///   refusal of the first check.
/// - [`Error::NoCut`] for an `at` that is no cut.
/// - [`Error::ReductionRejected`] where the checker refuses a proof a step made:
///   a defect of this crate.
pub fn eliminate(
    proof: &Proof,
    mode: Mode,
    at: Option<ProofNodeId>,
    options: &Options,
    limits: &Limits,
    mut stop: impl FnMut(Progress) -> bool,
    mut each: impl FnMut(&Proof, &Step),
) -> Result<Elimination, Error> {
    eliminated(proof, mode, at, options, limits, &mut stop, &mut each)
}

/// [`eliminate`] with the stop and `each` as trait objects, so that the
/// elimination is compiled once, not once per caller's closures.
fn eliminated(
    proof: &Proof,
    mode: Mode,
    at: Option<ProofNodeId>,
    options: &Options,
    limits: &Limits,
    mut stop: &mut dyn FnMut(Progress) -> bool,
    each: &mut dyn FnMut(&Proof, &Step),
) -> Result<Elimination, Error> {
    let mut steps: Vec<Step> = Vec::new();
    // The proof reached last, and the one before it: while the latest
    // waits for its check, that one is the last proof checked.
    let mut current = proof.clone();
    let mut checked: Option<Proof> = None;
    loop {
        let ended = |proof: Proof, steps: Vec<Step>, refusal: Refusal| Elimination {
            proof,
            steps,
            end: End::Refused(refusal),
        };
        let record = match Record::of(&current, mode, limits, &mut stop) {
            Ok(record) => record,
            Err(CheckError::Refused(refused)) => {
                let Some(checked) = checked else {
                    return Err(Error::Check(CheckError::Refused(refused)));
                };
                // The latest proof is unchecked, so the one before it is
                // the proof reached, and the step that made the latest is
                // dropped.
                steps.pop();
                return Ok(ended(checked, steps, refused.refusal));
            }
            Err(invalid) if checked.is_none() => return Err(Error::Check(invalid)),
            Err(invalid) => return Err(Error::ReductionRejected(Box::new(invalid))),
        };
        if let (Some(before), Some(last)) = (&checked, steps.last()) {
            each(before, last);
        }
        let Some(cut) = chosen(&current, at.filter(|_| steps.is_empty()), options)? else {
            return Ok(Elimination {
                proof: current,
                steps,
                end: End::CutFree,
            });
        };
        if let Some(limit) = options.steps
            && steps.len() as u64 >= limit
        {
            let refusal = Refusal::Elimination {
                what: crate::limits::Bound::Steps,
                limit,
            };
            return Ok(ended(current, steps, refusal));
        }
        if stop(Progress::new(Phase::Eliminate, 1, steps.len() as u64)) {
            let refusal = Refusal::stopped(Phase::Eliminate);
            return Ok(ended(current, steps, refusal));
        }
        match reduce(&current, &record, mode, cut, options, limits, &mut stop) {
            Ok((made, step)) => {
                steps.push(step);
                checked = Some(std::mem::replace(&mut current, made));
            }
            Err(refusal) => return Ok(ended(current, steps, refusal)),
        }
    }
}

/// Returns the cut a step reduces in `proof`: the node `at` where it is
/// given, else the one the strategy of `options` picks, or `None` where
/// the proof has none. An `at` that is no cut is [`Error::NoCut`].
fn chosen(
    proof: &Proof,
    at: Option<ProofNodeId>,
    options: &Options,
) -> Result<Option<ProofNodeId>, Error> {
    match at {
        Some(at) if matches!(proof.nodes().get(at.index()), Some(ProofNode::Cut(..))) => {
            Ok(Some(at))
        }
        Some(at) => Err(Error::NoCut {
            node: Some(at.get()),
        }),
        None => Ok(options.strategy.pick(proof)),
    }
}

/// What a step reads of the checker's pass over a proof: whether each
/// node's subproof absorbs any context through a `⊤`, and the linear zone
/// of every premise of a `⊗`, a Mix or a cut.
struct Record {
    /// Whether a `⊤` in a node's subproof absorbs any context.
    absorbs: Vec<bool>,
    /// Whether a node is a premise of a `⊗`, a Mix or a cut.
    kept: Vec<bool>,
    /// The linear zones of the kept nodes.
    zones: HashMap<ProofNodeId, Multiset<Member>>,
    /// The bytes of the zones kept so far; it saturates.
    held: u64,
}

impl Record {
    /// What a kept zone takes besides its members.
    const ENTRY: u64 = 96;

    /// Checks `proof` in `mode` within `limits` and returns what the check
    /// derived, or the checker's error.
    fn of(
        proof: &Proof,
        mode: Mode,
        limits: &Limits,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<Self, CheckError> {
        let len = proof.nodes().len();
        let mut kept = vec![false; len];
        for id in proof.ids() {
            if let node @ (ProofNode::Tensor(..) | ProofNode::Mix(..) | ProofNode::Cut(..)) =
                proof.node(id)
            {
                for p in node.premises() {
                    kept[p.index()] = true;
                }
            }
        }
        let mut record = Self {
            absorbs: vec![false; len],
            kept,
            zones: HashMap::default(),
            held: 0,
        };
        let reading = check::reading(proof, mode)?;
        check::examine(
            proof,
            &proof.conclusion(),
            mode,
            reading.as_ref(),
            Allowance::new(limits, Phase::Eliminate, stop),
            &mut record,
        )?;
        Ok(record)
    }

    /// Returns the linear zone the checker derived for a premise of a
    /// `⊗`, a Mix or a cut.
    fn zone(&self, id: ProofNodeId) -> &Multiset<Member> {
        &self.zones[&id]
    }
}

impl Observer for Record {
    fn bytes(&self) -> u64 {
        // Two flags for each of fewer than 2³² nodes, and the zones.
        self.held.saturating_add(self.kept.len() as u64 * 2)
    }

    fn derived(&mut self, id: ProofNodeId, state: &State, _: &Facts<'_>) {
        self.absorbs[id.index()] = state.absorbs();
        if self.kept[id.index()] {
            let zone = Multiset::of(
                state
                    .linear()
                    .flat_map(|(m, n)| std::iter::repeat_n(m, n as usize)),
            );
            let bytes = (zone.as_slice().len() as u64).saturating_mul(4);
            self.held = self.held.saturating_add(Self::ENTRY).saturating_add(bytes);
            self.zones.insert(id, zone);
        }
    }
}

/// Reduces the cut at `cut` of a checked proof whose record is `record`,
/// and returns the proof made, not yet checked, and the step.
///
/// Fails with the refusal of a proof past the bounds, or of `stop`, which
/// the specialized erasure and, at first order, the renaming of twin
/// eigenvariables ask.
fn reduce(
    proof: &Proof,
    record: &Record,
    mode: Mode,
    cut: ProofNodeId,
    options: &Options,
    limits: &Limits,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<(Proof, Step), Refusal> {
    // The proof was checked in `mode`, so it has a reading there.
    let reading = check::reading(proof, mode).unwrap_or_default();
    let most = options
        .nodes
        .map_or(usize::MAX, |n| usize::try_from(n).unwrap_or(usize::MAX));
    let mut rewrite = Rewrite {
        proof,
        forest: proof.forest(),
        record,
        reading,
        nodes: proof.nodes().to_vec(),
        overflowed: false,
        table: framed::Table::of(proof),
        most,
        memory: limits.memory_bytes,
    };
    // Every propositional rewrite but the specialized erasure adds fewer
    // nodes than the proof has for each of its passes. So only that one is
    // bounded on the way, by the nodes, the memory and the stop. At first
    // order a copy of a subproof is charged before it is made
    // (`Rewrite::afford`). The proof made is measured after.
    let (made, step) = rewrite.reduce(cut, mode)?;
    let mut root = match made {
        Made::Subproof(replacement) => rewrite.replace(cut, replacement, proof.root()),
        Made::Erasure { kept, proved } => {
            rewrite.specialize(cut, kept, &proved, most, limits.memory_bytes, stop)?
        }
    };
    rewrite.within_ids()?;
    let mut instances = None;
    if rewrite.table.is_some() {
        root = rewrite.apart(root, stop)?;
        instances = Some(rewrite.compact(root));
    }
    let nodes = rewrite.nodes;
    let forest = proof.forest.clone();
    let made = match instances {
        None => Proof::new(forest, nodes, root),
        Some(instances) => Proof::with_instances(forest, instances, nodes, root),
    }
    .map_err(|error| match error {
        Error::Refused(refusal) => refusal,
        error => unreachable!("a rewrite keeps the arena's order and the table: {error}"),
    })?;
    let count = made.nodes().len() as u64;
    if let Some(limit) = options.nodes
        && count > limit
    {
        return Err(Refusal::Elimination {
            what: crate::limits::Bound::Nodes,
            limit,
        });
    }
    let bytes = count.saturating_mul(size_of::<ProofNode>() as u64);
    if let Some(limit) = limits.memory_bytes
        && bytes > limit
    {
        return Err(Refusal::memory(Phase::Eliminate, limit, Some(bytes)));
    }
    let made = Proof {
        goal: proof.goal.clone(),
        mode: Some(mode),
        ..made
    };
    Ok((made, step))
}

/// What a reduction makes of its cut.
enum Made {
    /// A subproof of the cut's conclusion, which takes the cut's place
    /// wherever the proof reads it.
    Subproof(ProofNodeId),
    /// Over `kept`, which proves `proved` of the cut's context, the
    /// weakenings of the rest of that context, as each place that reads the
    /// cut gives it.
    Erasure {
        /// The subproof kept.
        kept: ProofNodeId,
        /// What it proves.
        proved: Multiset<Member>,
    },
}

/// A proof's arena as a step rewrites it: the proof's nodes, and after
/// them the nodes the step adds. A node is never changed in place, since
/// others may share it; a changed node is a new one.
struct Rewrite<'a> {
    /// The proof the step is taken on.
    proof: &'a Proof,
    /// Its forest.
    forest: &'a Forest,
    /// What the checker derived of it.
    record: &'a Record,
    /// The intuitionistic reading, in an intuitionistic mode.
    reading: Option<Reading<'a>>,
    /// The arena.
    nodes: Vec<ProofNode>,
    /// Whether the arena passed what a node id names, so that the step is
    /// refused rather than made of ids that alias.
    overflowed: bool,
    /// The proof's instance table and what the step adds to it, for a
    /// proof with one.
    table: Option<framed::Table>,
    /// The most nodes the step may add to the proof's arena by copies of
    /// subproofs: the bound on a proof's nodes.
    most: usize,
    /// The most bytes the arena may take.
    memory: Option<u64>,
}

impl Rewrite<'_> {
    /// Adds a node and returns its id. The arena grows by a few times the
    /// proof's nodes at most, which [`reduce`] measures after. Past what a
    /// node id names, the id returned is a placeholder and the step is
    /// refused.
    fn push(&mut self, node: ProofNode) -> ProofNodeId {
        let id = match u32::try_from(self.nodes.len()) {
            Ok(id) if id < u32::MAX => id,
            _ => {
                self.overflowed = true;
                u32::MAX
            }
        };
        self.nodes.push(node);
        ProofNodeId::new(id)
    }

    /// Returns the refusal of an arena past what a node id names.
    fn within_ids(&self) -> Result<(), Refusal> {
        if self.overflowed {
            return Err(Refusal::Index {
                what: crate::limits::Space::Node,
                count: self.nodes.len() as u64,
                most: u64::from(u32::MAX),
            });
        }
        Ok(())
    }

    /// Returns the node at `id`.
    fn node(&self, id: ProofNodeId) -> ProofNode {
        self.nodes[id.index()]
    }

    /// Adds the cut of `a` from `first` and `second`.
    fn cut(&mut self, a: Member, first: ProofNodeId, second: ProofNodeId) -> ProofNodeId {
        self.push(ProofNode::Cut(a, first, second))
    }

    /// Returns the occurrence a member stands for.
    fn occ(&self, m: Member) -> OccId {
        match &self.table {
            Some(table) => table.resolve(m).0,
            None => m.occ(),
        }
    }

    /// Returns the member that is the occurrence `o` under the frame of
    /// `like`, a member of an occurrence under as many binders.
    fn beside(&mut self, o: OccId, like: Member) -> Member {
        match &mut self.table {
            Some(table) => table.beside(o, like),
            None => Member::from(o),
        }
    }

    /// Returns the member of the left subformula of a connective's member.
    fn left(&mut self, m: Member) -> Member {
        let o = self.forest.left(self.occ(m)).expect("a connective");
        self.beside(o, m)
    }

    /// Returns the member of the right subformula of a binary
    /// connective's member.
    fn right(&mut self, m: Member) -> Member {
        let o = self.forest.right(self.occ(m)).expect("a binary connective");
        self.beside(o, m)
    }

    /// Returns the member of a binary connective's subformula on `side`.
    fn child(&mut self, m: Member, side: Branch) -> Member {
        match side {
            Branch::Left => self.left(m),
            Branch::Right => self.right(m),
        }
    }

    /// Returns the member of the dual of a member of a cut formula's tree.
    fn dual(&mut self, m: Member) -> Member {
        let o = self.forest.dual(self.occ(m)).expect("a cut formula's tree");
        self.beside(o, m)
    }

    /// Returns the member of the body of a binder's member, with `term`
    /// for its variable.
    fn body(&mut self, m: Member, term: FoTermId) -> Member {
        self.table
            .as_mut()
            .expect("a binder's proof has instances")
            .body(m, term)
    }

    /// Returns whether the derived zone of `id`, a premise of a `⊗`, a Mix
    /// or a cut, holds `x` beyond the occurrence `consumed` its rule takes
    /// from it.
    fn holds(&self, id: ProofNodeId, x: Member, consumed: Option<Member>) -> bool {
        let zone = self.record.zone(id).as_slice();
        let count = zone.partition_point(|&o| o <= x) - zone.partition_point(|&o| o < x);
        count > usize::from(consumed == Some(x))
    }

    /// Returns the premise of a two-premise rule, `first` or `second`, that
    /// an occurrence `x` of its conclusion comes from: the one whose zone
    /// holds it beyond what the rule takes from it, else one whose `⊤`
    /// absorbs it ([`absorber`](Self::absorber)).
    fn holder(
        &self,
        x: Member,
        first: (ProofNodeId, Option<Member>),
        second: (ProofNodeId, Option<Member>),
    ) -> Branch {
        if self.holds(first.0, x, first.1) {
            Branch::Left
        } else if self.holds(second.0, x, second.1) {
            Branch::Right
        } else {
            self.absorber(self.is_output(x), first, second)
        }
    }

    /// Returns the premise of a two-premise rule whose `⊤` takes formulas
    /// its zone lacks: the first that absorbs any. With `output`, the
    /// formulas include one right of `⊢`, which a premise that already has
    /// a formula there cannot take.
    fn absorber(
        &self,
        output: bool,
        first: (ProofNodeId, Option<Member>),
        second: (ProofNodeId, Option<Member>),
    ) -> Branch {
        let takes = |(id, taken): (ProofNodeId, Option<Member>)| {
            self.record.absorbs[id.index()] && !(output && self.has_output(id, taken))
        };
        if takes(first) || !takes(second) {
            Branch::Left
        } else {
            Branch::Right
        }
    }

    /// Returns whether an occurrence stands right of `⊢` under the reading.
    fn is_output(&self, x: Member) -> bool {
        self.reading
            .as_ref()
            .is_some_and(|reading| reading.position(self.occ(x)) == Position::Output)
    }

    /// Returns whether the sequent of `id` already has its formula right of
    /// `⊢`, in its derived zone or as the formula `taken` where a `⊤`
    /// absorbed it. `id` is a premise of a `⊗`, a Mix or a cut whose rule
    /// takes `taken` from it.
    fn has_output(&self, id: ProofNodeId, taken: Option<Member>) -> bool {
        self.reading.is_some()
            && (self
                .record
                .zone(id)
                .as_slice()
                .iter()
                .any(|&o| self.is_output(o))
                || taken.is_some_and(|t| self.is_output(t)))
    }

    /// Returns the two premises of a two-premise node and what its rule
    /// takes from each: `None` for any other node.
    fn split(&mut self, node: ProofNode) -> Option<[(ProofNodeId, Option<Member>); 2]> {
        match node {
            ProofNode::Tensor(o, p, q) => {
                let (l, r) = (self.left(o), self.right(o));
                Some([(p, Some(l)), (q, Some(r))])
            }
            ProofNode::Cut(b, p, q) => {
                let d = self.dual(b);
                Some([(p, Some(b)), (q, Some(d))])
            }
            ProofNode::Mix(p, q) => Some([(p, None), (q, None)]),
            _ => None,
        }
    }

    /// Reduces the cut at `cut` and returns what it makes and the step,
    /// or the refusal of a copy past the bounds.
    fn reduce(&mut self, cut: ProofNodeId, mode: Mode) -> Result<(Made, Step), Refusal> {
        let ProofNode::Cut(a, l, r) = self.node(cut) else {
            unreachable!("the node reduced is a cut")
        };
        let da = self.dual(a);
        let (nl, nr) = (self.node(l), self.node(r));
        let step = |case, above| Step {
            cut,
            formula: a,
            case,
            above,
        };
        if let ProofNode::Ax(x, y) = nl {
            let other = if x == a { y } else { x };
            let made = self.rename(r, da, other);
            return Ok((Made::Subproof(made), step(Case::Axiom, None)));
        }
        if let ProofNode::Ax(x, y) = nr {
            let other = if x == da { y } else { x };
            let made = self.rename(l, a, other);
            return Ok((Made::Subproof(made), step(Case::Axiom, None)));
        }
        if mode.affine {
            if let ProofNode::Weaken(w, k) = nl
                && w == a
            {
                return Ok((self.erase(k, l, a, r, da), step(Case::Weakening, None)));
            }
            if let ProofNode::Weaken(w, k) = nr
                && w == da
            {
                return Ok((self.erase(k, r, da, l, a), step(Case::Weakening, None)));
            }
        }
        if !principal(nl, a) {
            let made = self.commute(cut, Branch::Left);
            return Ok((Made::Subproof(made), step(Case::Commutative, Some(l))));
        }
        if !principal(nr, da) {
            let made = self.commute(cut, Branch::Right);
            return Ok((Made::Subproof(made), step(Case::Commutative, Some(r))));
        }
        let key = |made, case| (Made::Subproof(made), step(case, None));
        Ok(match (nl, nr) {
            (ProofNode::Tensor(_, l1, l2), ProofNode::Par(_, r1)) => {
                let (left, right) = (self.left(a), self.right(a));
                let inner = self.cut(right, l2, r1);
                key(self.cut(left, l1, inner), Case::TensorPar)
            }
            (ProofNode::Par(_, l1), ProofNode::Tensor(_, r1, r2)) => {
                let (left, right) = (self.left(a), self.right(a));
                let inner = self.cut(right, l1, r2);
                key(self.cut(left, inner, r1), Case::TensorPar)
            }
            (ProofNode::One(_), ProofNode::Bot(_, r1)) => key(r1, Case::OneBot),
            (ProofNode::Bot(_, l1), ProofNode::One(_)) => key(l1, Case::OneBot),
            (ProofNode::With(_, l1, l2), ProofNode::Plus(_, side, r1)) => {
                let premise = if side == Branch::Left { l1 } else { l2 };
                let child = self.child(a, side);
                key(self.cut(child, premise, r1), Case::WithPlus)
            }
            (ProofNode::Plus(_, side, l1), ProofNode::With(_, r1, r2)) => {
                let premise = if side == Branch::Left { r1 } else { r2 };
                let child = self.child(a, side);
                key(self.cut(child, l1, premise), Case::WithPlus)
            }
            (ProofNode::Bang(..), ProofNode::Weaken(_, r1)) => key(r1, Case::Weakening),
            (ProofNode::Weaken(_, l1), ProofNode::Bang(..)) => key(l1, Case::Weakening),
            (ProofNode::Bang(_, l1), ProofNode::Quest(_, r1)) => {
                let (made, case, above) = self.exponential(cut, Branch::Left, l1, r1);
                (Made::Subproof(made), step(case, above))
            }
            (ProofNode::Quest(_, l1), ProofNode::Bang(_, r1)) => {
                let (made, case, above) = self.exponential(cut, Branch::Right, r1, l1);
                (Made::Subproof(made), step(case, above))
            }
            (ProofNode::Forall(_, e, l1), ProofNode::Exists(_, w, r1)) => {
                let body = self.body(a, w);
                let l1 = self.substitute(l1, &witness(e, w))?;
                key(self.cut(body, l1, r1), Case::ForallExists)
            }
            (ProofNode::Exists(_, w, l1), ProofNode::Forall(_, e, r1)) => {
                let body = self.body(a, w);
                let r1 = self.substitute(r1, &witness(e, w))?;
                key(self.cut(body, l1, r1), Case::ForallExists)
            }
            (nl, nr) => unreachable!("no rule of a checked proof gives {nl} against {nr}"),
        })
    }

    /// Moves the cut at `cut` above the last rule of its premise `side`,
    /// which does not act on the cut formula, and returns the subproof
    /// made.
    fn commute(&mut self, cut: ProofNodeId, side: Branch) -> ProofNodeId {
        let ProofNode::Cut(a, l, r) = self.node(cut) else {
            unreachable!("the node reduced is a cut")
        };
        let (premise, x) = match side {
            Branch::Left => (l, a),
            Branch::Right => (r, self.dual(a)),
        };
        let cut_with = |this: &mut Self, p: ProofNodeId| match side {
            Branch::Left => this.cut(a, p, r),
            Branch::Right => this.cut(a, l, p),
        };
        let node = self.node(premise);
        if let ProofNode::Top(_) = node {
            // The `⊤` absorbs the cut formula, and with it the other
            // premise's context.
            return premise;
        }
        if let ProofNode::With(o, p, q) = node {
            let (p, q) = (cut_with(self, p), cut_with(self, q));
            return self.push(ProofNode::With(o, p, q));
        }
        if let Some([(p, tp), (q, tq)]) = self.split(node) {
            let made = match self.holder(x, (p, tp), (q, tq)) {
                Branch::Left => {
                    let p = cut_with(self, p);
                    node.with_premises(p, q)
                }
                Branch::Right => {
                    let q = cut_with(self, q);
                    node.with_premises(p, q)
                }
            };
            return self.push(made);
        }
        let [p] = node.premises().collect::<Vec<_>>()[..] else {
            unreachable!("{node} acts on the cut formula or has one premise")
        };
        let p = cut_with(self, p);
        self.push(node.map_premises(|_| p))
    }

    /// Reduces the exponential cases: a box at `cut`'s premise `boxed`
    /// (`Left` for `!A` in the first premise), whose content is `content`,
    /// against the `?` step of the other premise, whose premise is
    /// `quest`. Returns the subproof made, the case and the node acted at.
    fn exponential(
        &mut self,
        cut: ProofNodeId,
        boxed: Branch,
        content: ProofNodeId,
        quest: ProofNodeId,
    ) -> (ProofNodeId, Case, Option<ProofNodeId>) {
        let ProofNode::Cut(a, l, r) = self.node(cut) else {
            unreachable!("the node reduced is a cut")
        };
        // The box's content proves `inside`; the other premise uses its
        // dual `x` from the unrestricted zone.
        let inside = self.left(a);
        let x = match boxed {
            Branch::Left => self.dual(inside),
            Branch::Right => inside,
        };
        let uses = self.uses(quest, x);
        // The cut of the box against the `?` step over `p`, which keeps the
        // box for the uses of `x` in `p`.
        let wrap = |this: &mut Self, p: ProofNodeId| {
            if !uses[p.index()] {
                return p;
            }
            match boxed {
                Branch::Left => {
                    let ProofNode::Quest(q, _) = this.node(r) else {
                        unreachable!("the other premise is a ? step")
                    };
                    let p = this.push(ProofNode::Quest(q, p));
                    this.cut(a, l, p)
                }
                Branch::Right => {
                    let ProofNode::Quest(q, _) = this.node(l) else {
                        unreachable!("the other premise is a ? step")
                    };
                    let p = this.push(ProofNode::Quest(q, p));
                    this.cut(a, p, r)
                }
            }
        };
        // The cut of the box's content against a premise `p` that holds `x`.
        let open = |this: &mut Self, p: ProofNodeId| match boxed {
            Branch::Left => this.cut(inside, content, p),
            Branch::Right => this.cut(inside, p, content),
        };
        if !uses[quest.index()] {
            return (quest, Case::Weakening, None);
        }
        let node = self.node(quest);
        match node {
            ProofNode::Copy(o, p) if o == x => {
                if uses[p.index()] {
                    let kept = wrap(self, p);
                    (open(self, kept), Case::Contraction, Some(quest))
                } else {
                    (open(self, p), Case::Dereliction, Some(quest))
                }
            }
            ProofNode::Bang(o, p) => {
                let p = wrap(self, p);
                (
                    self.push(ProofNode::Bang(o, p)),
                    Case::BoxIntoBox,
                    Some(quest),
                )
            }
            ProofNode::With(o, p, q) => {
                let (p, q) = (wrap(self, p), wrap(self, q));
                (
                    self.push(ProofNode::With(o, p, q)),
                    Case::Commutative,
                    Some(quest),
                )
            }
            ProofNode::Tensor(_, p, q) | ProofNode::Mix(p, q) | ProofNode::Cut(_, p, q) => {
                let case = if uses[p.index()] && uses[q.index()] {
                    Case::Contraction
                } else {
                    Case::Commutative
                };
                let (p, q) = (wrap(self, p), wrap(self, q));
                (self.push(node.with_premises(p, q)), case, Some(quest))
            }
            node => {
                let [p] = node.premises().collect::<Vec<_>>()[..] else {
                    unreachable!("a node that uses the zone has premises")
                };
                let p = wrap(self, p);
                (
                    self.push(node.map_premises(|_| p)),
                    Case::Commutative,
                    Some(quest),
                )
            }
        }
    }

    /// Returns, for every node up to `top`, whether its subproof uses the
    /// unrestricted occurrence `x`: whether it has a copy of `x` that no
    /// `?` step of its formula below discharges. That is when the
    /// checker's least unrestricted zone holds `x`.
    fn uses(&mut self, top: ProofNodeId, x: Member) -> Vec<bool> {
        let quest = self.forest.parent(self.occ(x)).map(|q| self.beside(q, x));
        let mut uses = vec![false; top.index() + 1];
        for i in 0..=top.index() {
            uses[i] = match self.nodes[i] {
                ProofNode::Copy(o, p) => o == x || uses[p.index()],
                ProofNode::Quest(o, p) => Some(o) != quest && uses[p.index()],
                node => node.premises().any(|p| uses[p.index()]),
            };
        }
        uses
    }

    /// Returns a subproof that is the one at `top` with the occurrence of
    /// `from` in its conclusion renamed to `to`, a literal of the same
    /// atom and sign. The occurrence is followed up to the axiom (or the
    /// affine weakening) that introduces it, or the `⊤` that absorbs it,
    /// and every node on the way is made anew.
    fn rename(&mut self, top: ProofNodeId, from: Member, to: Member) -> ProofNodeId {
        let mut seen: HashSet<ProofNodeId> = HashSet::default();
        // The nodes on the way, and for a `⊗`, a Mix or a cut the premise
        // the occurrence comes from: only that one is made anew, even
        // where both premises are one shared subproof.
        let mut on: Vec<(ProofNodeId, Option<Branch>)> = Vec::new();
        let mut stack = vec![top];
        while let Some(id) = stack.pop() {
            if !seen.insert(id) {
                continue;
            }
            let node = self.node(id);
            let mut entered = None;
            match node {
                ProofNode::Ax(..) | ProofNode::One(_) | ProofNode::Top(_) => {}
                ProofNode::Weaken(o, _) if o == from => {}
                ProofNode::With(_, p, q) => stack.extend([p, q]),
                node => match self.split(node) {
                    Some([first, second]) => {
                        let side = self.holder(from, first, second);
                        entered = Some(side);
                        stack.push(match side {
                            Branch::Left => first.0,
                            Branch::Right => second.0,
                        });
                    }
                    None => stack.extend(node.premises()),
                },
            }
            on.push((id, entered));
        }
        on.sort_unstable_by_key(|&(id, _)| id);
        let mut made: HashMap<ProofNodeId, ProofNodeId> = HashMap::default();
        for (id, entered) in on {
            let old = self.node(id);
            let split = entered.and_then(|_| self.split(old));
            let new = |p: ProofNodeId| made.get(&p).copied().unwrap_or(p);
            let node = match (old, entered) {
                (ProofNode::Ax(x, y), _) if x == from => ProofNode::Ax(to, y),
                (ProofNode::Ax(x, y), _) if y == from => ProofNode::Ax(x, to),
                (ProofNode::Weaken(o, p), _) if o == from => ProofNode::Weaken(to, p),
                (node, Some(side)) => {
                    let [first, second] = split.expect("a rule of two premises");
                    match side {
                        Branch::Left => node.with_premises(new(first.0), second.0),
                        Branch::Right => node.with_premises(first.0, new(second.0)),
                    }
                }
                (node, None) => node.map_premises(new),
            };
            if node != old {
                let new = self.push(node);
                made.insert(id, new);
            }
        }
        made.get(&top).copied().unwrap_or(top)
    }

    /// Erases the premise `erased` of the cut, whose cut formula there is
    /// `theirs`, by the affine weakening at `weakened` of `ours` over
    /// `kept`: the erased premise's formulas are weakened over `kept`.
    ///
    /// Where the erased premise absorbs context through a `⊤` and the kept
    /// one does not, those formulas are what each place that reads the cut
    /// gives it, not only what the checker derived. That case returns
    /// [`Made::Erasure`] for [`specialize`](Self::specialize).
    fn erase(
        &mut self,
        kept: ProofNodeId,
        weakened: ProofNodeId,
        ours: Member,
        erased: ProofNodeId,
        theirs: Member,
    ) -> Made {
        let mut proved = self.record.zone(weakened).clone();
        proved.remove(ours);
        if self.record.absorbs[erased.index()] && !self.record.absorbs[kept.index()] {
            return Made::Erasure { kept, proved };
        }
        let mut context = self.record.zone(erased).clone();
        context.remove(theirs);
        Made::Subproof(self.weaken(kept, &context))
    }

    /// Returns the subproof that weakens every member of `context` over
    /// the one at `kept`.
    fn weaken(&mut self, kept: ProofNodeId, context: &Multiset<Member>) -> ProofNodeId {
        context
            .as_slice()
            .iter()
            .fold(kept, |p, &o| self.push(ProofNode::Weaken(o, p)))
    }

    /// Puts `replacement` in the place of the node at `at` wherever the
    /// proof at `root` reads it, making anew every node below it, and
    /// returns the root.
    fn replace(
        &mut self,
        at: ProofNodeId,
        replacement: ProofNodeId,
        root: ProofNodeId,
    ) -> ProofNodeId {
        let mut made: Vec<Option<ProofNodeId>> = vec![None; root.index() + 1];
        made[at.index()] = Some(replacement);
        for i in at.index() + 1..=root.index() {
            let node = self.nodes[i];
            if node.premises().any(|p| made[p.index()].is_some()) {
                let node = node.map_premises(|p| made[p.index()].unwrap_or(p));
                made[i] = Some(self.push(node));
            }
        }
        made[root.index()].unwrap_or(root)
    }

    /// Erases a cut whose context only the places that read it can tell,
    /// and returns the root.
    ///
    /// Every node from the root to the cut is made anew for each exact
    /// conclusion it has on the way there. Each place that reads the cut
    /// gets, over `kept`, the weakenings of its own conclusion's formulas
    /// beyond `proved`.
    ///
    /// Refuses more than `most` nodes made, more than `memory` bytes held
    /// by the conclusions it keeps and the nodes it makes, and a `stop`,
    /// which it asks every 4 096 pairs.
    fn specialize(
        &mut self,
        cut: ProofNodeId,
        kept: ProofNodeId,
        proved: &Multiset<Member>,
        most: usize,
        memory: Option<u64>,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<ProofNodeId, Refusal> {
        /// How many pairs pass between two polls of the stop.
        const POLL: usize = 4096;
        /// A node with an exact conclusion, and the pairs of its premises
        /// that lead to the cut.
        struct Pair {
            /// The node.
            id: ProofNodeId,
            /// Its exact conclusion.
            zone: Multiset<Member>,
            /// The pairs of its premises, in the rule's order, where they
            /// lead to the cut.
            premises: [Option<usize>; 2],
        }
        let root = self.proof.root();
        let mut reaches = vec![false; root.index() + 1];
        reaches[cut.index()] = true;
        for i in cut.index() + 1..=root.index() {
            reaches[i] = self.nodes[i].premises().any(|p| reaches[p.index()]);
        }
        let mut pairs = vec![Pair {
            id: root,
            zone: Multiset::of(self.proof.conclusion().into_iter().map(Member::from)),
            premises: [None; 2],
        }];
        let mut index: HashMap<(ProofNodeId, Multiset<Member>), usize> = HashMap::default();
        let mut stack = vec![0];
        let refused = || Refusal::Elimination {
            what: crate::limits::Bound::Nodes,
            limit: most as u64,
        };
        // The bytes held, saturating: eight a member, since each
        // conclusion is held twice (the pair's and the index's key) at
        // four bytes a member, and 64 a node made, for its sixteen bytes
        // and a table entry.
        let mut held: u64 = 0;
        let mut hold = |members: usize, nodes: usize| -> Result<(), Refusal> {
            held = held
                .saturating_add((members as u64).saturating_mul(8))
                .saturating_add((nodes as u64).saturating_mul(64));
            match memory {
                Some(limit) if held > limit => Err(Refusal::memory(Phase::Eliminate, limit, None)),
                _ => Ok(()),
            }
        };
        let mut popped: usize = 0;
        while let Some(k) = stack.pop() {
            // Each pair is popped once, and there are at most `most` of them.
            popped += 1;
            if popped.is_multiple_of(POLL)
                && stop(Progress::new(Phase::Eliminate, POLL as u64, popped as u64))
            {
                return Err(Refusal::stopped(Phase::Eliminate));
            }
            let id = pairs[k].id;
            if id == cut {
                continue;
            }
            let node = self.nodes[id.index()];
            let zone = pairs[k].zone.clone();
            let above = self.above(node, &zone);
            for (j, (p, zone)) in node.premises().zip(above).enumerate() {
                if !reaches[p.index()] {
                    continue;
                }
                let at = match index.get(&(p, zone.clone())) {
                    Some(&at) => at,
                    None => {
                        if pairs.len() >= most {
                            return Err(refused());
                        }
                        hold(zone.as_slice().len(), 1)?;
                        pairs.push(Pair {
                            id: p,
                            zone: zone.clone(),
                            premises: [None; 2],
                        });
                        index.insert((p, zone), pairs.len() - 1);
                        stack.push(pairs.len() - 1);
                        pairs.len() - 1
                    }
                };
                pairs[k].premises[j] = Some(at);
            }
        }
        // Each pair makes a node, and each place that reads the cut makes
        // the weakenings of its context. Count them before making any.
        let weakenings = pairs
            .iter()
            .filter(|pair| pair.id == cut)
            .fold(0usize, |sum, pair| {
                sum.saturating_add(pair.zone.difference(proved).as_slice().len())
            });
        if pairs.len().saturating_add(weakenings) > most {
            return Err(refused());
        }
        hold(0, weakenings)?;
        let mut order: Vec<usize> = (0..pairs.len()).collect();
        order.sort_unstable_by_key(|&k| pairs[k].id);
        let mut made = vec![ProofNodeId::new(0); pairs.len()];
        for k in order {
            let pair = &pairs[k];
            made[k] = if pair.id == cut {
                let context = pair.zone.difference(proved);
                self.weaken(kept, &context)
            } else {
                let node = self.nodes[pair.id.index()];
                let mut j = 0;
                let premises = pair.premises;
                let node = node.map_premises(|p| {
                    let at = premises[j];
                    j += 1;
                    at.map_or(p, |at| made[at])
                });
                self.push(node)
            };
        }
        Ok(made[0])
    }

    /// Returns the exact conclusions of the premises of `node`, in the
    /// rule's order, when its own is `zone`.
    ///
    /// For a rule of one premise, that is `zone` with what the rule takes
    /// away and adds. For a rule of two premises, each premise gets its
    /// derived zone, and the formula the rule takes from it where a `⊤`
    /// absorbed it; the rest of `zone` goes to a premise that absorbs it.
    fn above(&mut self, node: ProofNode, zone: &Multiset<Member>) -> Vec<Multiset<Member>> {
        let change = |removed: Option<Member>, added: &[Member]| {
            let mut up = zone.clone();
            if let Some(o) = removed {
                up.remove(o);
            }
            for &o in added {
                up.insert(o);
            }
            up
        };
        if let Some([(p, tp), (q, tq)]) = self.split(node) {
            let removed = match node {
                ProofNode::Tensor(o, ..) => Some(o),
                _ => None,
            };
            let mut rest = change(removed, &[]);
            let derived = |id: ProofNodeId, taken: Option<Member>| {
                let mut up = self.record.zone(id).clone();
                if let Some(t) = taken
                    && !up.contains(t)
                {
                    up.insert(t);
                }
                up
            };
            let (mut up_p, mut up_q) = (derived(p, tp), derived(q, tq));
            for (up, taken) in [(&up_p, tp), (&up_q, tq)] {
                let mut own = up.clone();
                if let Some(t) = taken {
                    own.remove(t);
                }
                rest = rest.difference(&own);
            }
            let output = rest.as_slice().iter().any(|&o| self.is_output(o));
            match self.absorber(output, (p, tp), (q, tq)) {
                Branch::Left => up_p = up_p.sum(&rest),
                Branch::Right => up_q = up_q.sum(&rest),
            }
            return vec![up_p, up_q];
        }
        match node {
            ProofNode::Par(o, _) => {
                let (l, r) = (self.left(o), self.right(o));
                vec![change(Some(o), &[l, r])]
            }
            ProofNode::Bang(o, _) => {
                let content = self.left(o);
                vec![change(Some(o), &[content])]
            }
            ProofNode::Bot(o, _) | ProofNode::Quest(o, _) | ProofNode::Weaken(o, _) => {
                vec![change(Some(o), &[])]
            }
            ProofNode::Plus(o, side, _) => {
                let child = self.child(o, side);
                vec![change(Some(o), &[child])]
            }
            ProofNode::With(o, ..) => {
                let (l, r) = (self.left(o), self.right(o));
                vec![change(Some(o), &[l]), change(Some(o), &[r])]
            }
            ProofNode::Copy(o, _) => vec![change(None, &[o])],
            ProofNode::Forall(o, a, _) => {
                let term = self
                    .table
                    .as_mut()
                    .expect("a binder's proof has instances")
                    .eigen(a);
                let body = self.body(o, term);
                vec![change(Some(o), &[body])]
            }
            ProofNode::Exists(o, w, _) => {
                let body = self.body(o, w);
                vec![change(Some(o), &[body])]
            }
            _ => vec![],
        }
    }
}

/// Returns whether the last rule of a premise acts on its occurrence `x`
/// of the cut formula: introduces it, or for `⊤` is it. A copy never
/// does: it adds to the linear zone, and introduces nothing there.
fn principal(node: ProofNode, x: Member) -> bool {
    match node {
        ProofNode::Ax(p, q) => p == x || q == x,
        ProofNode::Copy(..) | ProofNode::Mix(..) | ProofNode::Cut(..) => false,
        node => node.principal() == Some(x),
    }
}

/// Returns the substitution of the witness `w` for the eigenvariable `a`.
fn witness(a: Eigen, w: FoTermId) -> HashMap<Eigen, FoTermId> {
    let mut sigma = HashMap::default();
    sigma.insert(a, w);
    sigma
}

impl ProofNode {
    /// Returns the node of two premises with `first` and `second` for its
    /// premises.
    fn with_premises(self, first: ProofNodeId, second: ProofNodeId) -> Self {
        match self {
            Self::Tensor(o, ..) => Self::Tensor(o, first, second),
            Self::With(o, ..) => Self::With(o, first, second),
            Self::Mix(..) => Self::Mix(first, second),
            Self::Cut(o, ..) => Self::Cut(o, first, second),
            node => unreachable!("{node} has two premises"),
        }
    }
}

mod framed;

#[cfg(all(test, feature = "parse", feature = "interactive"))]
mod tests;
