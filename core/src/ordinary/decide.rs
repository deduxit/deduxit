// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Deciding an ordinary sequent in one call, by the method the options
//! choose: through the embedding (the translation, the search on the
//! image, and for a valid sequent the derivation of LK or LJ read back and
//! checked), by LJT or by the SAT solver.

#[cfg(feature = "search")]
use super::ljt;
use super::{Derivation, Logic, Method, Sequent, Translation};
#[cfg(feature = "search")]
use super::{Options, translate};
use crate::Error;
#[cfg(feature = "search")]
use crate::Refusal;
use crate::limits::{Limits, Progress, Reason};
use crate::linear::search;

/// What deciding an ordinary sequent found: the verdict with what shows it
/// (a derivation or a countermodel), the logic, and how the method
/// searched and what that cost.
///
/// # JSON
///
/// With the feature `serde` an outcome is the document
/// `{"version": 12, "deduxit": "0.9.0", "verdict": "valid", "logic":
/// "classical", "search": {"method": "embedding", "translation": "affine",
/// "image": {…}}, "derivation": {…}}` ([`wire`](crate::wire)). It is
/// written at level 12, or 14 when a truth table or a tableau decided it,
/// or 25 when its derivation is first-order or it is unknown for the
/// reason `incomplete` (a first-order sequent whose image is unprovable).
///
/// - `verdict` is `valid`, `not_valid` or `unknown`; an unknown one has
///   its `reason`, as a linear outcome writes it.
/// - `search` says how the sequent was searched, tagged by `method`:
///   `embedding` has the `translation` and the `image`, the outcome of the
///   image's search (a linear outcome's keys without `version` and
///   `deduxit`); `ljt` and `sat` have the method's `statistics`
///   ([`ljt::Statistics`], or `sat::Statistics`); `given`, an outcome made
///   of what a caller gave ([`Search::Given`]), has nothing more and is
///   written at level 32.
/// - A valid outcome holds `derivation`, in the form of a
///   [`Derivation`]. One valid by a clausal proof (the SAT solver in
///   classical logic) holds `"clausal_proof": {"variables": …, "clauses":
///   …, "steps": …}` instead, the counts of the proof the checker
///   accepted. One with neither rests on the image's proof
///   ([`Evidence::Image`]).
/// - A `not_valid` outcome holds its [`Counterexample`], where it has
///   one, under a key of its kind: `"countermodel": {"sequent": {…},
///   "model": {…}}` for a Kripke model (the sequent in the form of a
///   [`Sequent`], the model in the form of a
///   [`kripke::Model`](crate::kripke::Model)), `"structure": {"sequent",
///   "structure"}` for a finite structure and `"kripke_structure":
///   {"sequent", "model"}` for a Kripke model with growing domains, none
///   with a `version`.
///
/// An outcome reads back through [`wire::upgrade`](crate::wire::upgrade),
/// its derivation and the image's proof or disproof unchecked. The reader
/// refuses an outcome below level 12, which has no `search`; one valid by
/// a clausal proof, since the counts hold no proof; one whose verdict the
/// image's outcome does not bear out; one with a countermodel beside a
/// verdict other than `not_valid`; and one with two of the three keys.
///
/// Its fields are read through accessors, as a linear outcome's are: only
/// a search, the JSON reader and the constructors that check what they
/// are given ([`of_derivation`](Self::of_derivation),
/// [`of_countermodel`](Self::of_countermodel)) make one.
///
/// # Examples
///
#[cfg_attr(all(feature = "parse", feature = "search"), doc = "```")]
#[cfg_attr(not(all(feature = "parse", feature = "search")), doc = "```ignore")]
/// use deduxit::ordinary::{Logic, Options, Sequent, Verdict, decide};
///
/// let sequent: Sequent = "a -> b, a |- b".parse()?;
/// let outcome = decide(&sequent, &Options::new(Logic::Minimal))?;
/// assert!(matches!(outcome.verdict(), Verdict::Valid(_)));
/// assert_eq!(outcome.logic(), Logic::Minimal);
/// # Ok::<(), deduxit::Error>(())
/// ```
#[non_exhaustive]
#[derive(Clone, Debug)]
pub struct Outcome {
    /// The verdict, with the evidence of a valid sequent or the
    /// countermodel of one that is not valid.
    pub(crate) verdict: Verdict,
    /// The logic decided.
    pub(crate) logic: Logic,
    /// How the sequent was searched, and what the search found and cost.
    pub(crate) search: Search,
}

/// How an ordinary sequent was searched, by its [`Method`].
#[non_exhaustive]
#[derive(Clone, Debug)]
pub enum Search {
    /// Through the embedding: the translation the image was made by, and
    /// the linear search's outcome on the image.
    Embedding {
        /// The translation the image was made by.
        translation: Translation,
        /// The search's outcome on the image.
        linear: Box<search::Outcome>,
    },
    #[cfg(feature = "search")]
    /// By LJT, and what its search cost.
    ///
    /// Needs the cargo feature `search` (on by default).
    Ljt(ljt::Statistics),
    /// By the SAT solver, and what its search cost. Needs the cargo
    /// feature `sat`.
    #[cfg(feature = "sat")]
    Sat(super::sat::Statistics),
    /// By the truth table, which the outcome holds.
    Table(Box<super::TruthTable>),
    /// By a tableau, which the outcome holds. Needs the cargo feature
    /// `interactive`.
    #[cfg(feature = "interactive")]
    Tableau(Box<super::Tableau>),
    #[cfg(feature = "search")]
    /// By the connection prover, and what its search cost.
    ///
    /// Needs the cargo feature `search` (on by default).
    Connection(super::connection::Statistics),
    /// By grounding over the constants and the SAT solver, and what it
    /// cost. Needs the cargo feature `sat`.
    #[cfg(feature = "sat")]
    Grounding(super::grounding::Statistics),
    /// By the finite model search, and what it cost. Needs the cargo
    /// feature `sat`.
    #[cfg(feature = "sat")]
    Models(super::models::Statistics),
    /// By none of this crate's methods: the outcome was made of evidence a
    /// caller gave ([`Outcome::of_derivation`],
    /// [`Outcome::of_countermodel`]) or of the reason a caller's own
    /// search gave up ([`Outcome::unknown`]).
    Given,
}

impl Search {
    /// Returns the counters of the method's search, each with its value,
    /// in the order a front end lists them (the command's `--stats`). A
    /// counter's key is its field's name in the search's JSON form, dotted
    /// where it is nested (`sat.calls`); the truth table's and the
    /// tableau's are counted from them (`rows`, `branches`). The
    /// embedding's counters are its linear outcome's
    /// ([`Engine::counters`](crate::linear::Engine::counters)), and an
    /// outcome a caller gave has none: both give an empty list. The
    /// worlds of the model search are left out where it tried no Kripke
    /// model.
    pub fn counters(&self) -> Vec<(search::Counter, u64)> {
        use search::Counter;
        match self {
            Self::Embedding { .. } | Self::Given => Vec::new(),
            #[cfg(feature = "search")]
            Self::Ljt(s) => vec![
                (
                    Counter::new(
                        "sequents",
                        "sequents expanded",
                        "the sequents LJT took apart",
                    ),
                    s.sequents,
                ),
                (
                    Counter::new("memo_hits", "memo hits", "the sequents decided earlier"),
                    s.memo_hits,
                ),
                (
                    Counter::new("memo_entries", "memo entries", "the sequents kept decided"),
                    s.memo_entries,
                ),
                (
                    Counter::new(
                        "subsumed",
                        "refuted by an earlier failure",
                        "the sequents a failed sequent with more hypotheses refuted",
                    ),
                    s.subsumed,
                ),
            ],
            #[cfg(feature = "sat")]
            Self::Sat(s) => vec![
                (
                    Counter::new("calls", "solver calls", "the calls of the SAT solver"),
                    s.calls,
                ),
                (
                    Counter::new("conflicts", "conflicts", "the clauses the solver learnt"),
                    s.conflicts,
                ),
                (
                    Counter::new("lemmas", "lemmas", "the implications the search learnt"),
                    s.lemmas,
                ),
                (
                    Counter::new("worlds", "worlds", "the worlds of the last round"),
                    s.worlds,
                ),
                (
                    Counter::new("facts", "facts derived", "the facts the read-back derived"),
                    s.facts,
                ),
                (
                    Counter::new("clauses", "clauses", "the clauses given to the solver"),
                    s.clauses,
                ),
                (
                    Counter::new(
                        "proof_steps",
                        "proof steps",
                        "the steps of the clausal proof",
                    ),
                    s.proof_steps,
                ),
            ],
            Self::Table(table) => vec![
                (
                    Counter::new("rows", "rows", "the rows of the truth table"),
                    table.rows(),
                ),
                (
                    Counter::new(
                        "falsifying",
                        "falsifying rows",
                        "the rows where the sequent is false",
                    ),
                    table.falsifying().len() as u64,
                ),
            ],
            #[cfg(feature = "interactive")]
            Self::Tableau(tableau) => vec![
                (
                    Counter::new("lines", "lines", "the lines of the tableau"),
                    u64::from(tableau.line_count()),
                ),
                (
                    Counter::new("branches", "branches", "the branches of the tableau"),
                    tableau
                        .nodes()
                        .iter()
                        .filter(|n| n.children().is_empty())
                        .count() as u64,
                ),
            ],
            #[cfg(feature = "search")]
            Self::Connection(s) => vec![
                (
                    Counter::new("steps", "steps", "the steps of the search"),
                    s.steps,
                ),
                (
                    Counter::new("extensions", "extension steps", "the extension steps"),
                    s.extensions,
                ),
                (
                    Counter::new("reductions", "reduction steps", "the reduction steps"),
                    s.reductions,
                ),
                (
                    Counter::new(
                        "lemmata",
                        "literals closed by a lemma",
                        "the literals a lemma closed",
                    ),
                    s.lemmata,
                ),
                (
                    Counter::new(
                        "path_length",
                        "bound on the active path",
                        "the bound the last round searched within",
                    ),
                    u64::from(s.path_length),
                ),
            ],
            #[cfg(feature = "sat")]
            Self::Grounding(s) => vec![
                (
                    Counter::new("domain", "elements", "the elements of the domain"),
                    s.domain,
                ),
                (
                    Counter::new("atoms", "ground atoms", "the atoms of the ground sequent"),
                    s.atoms,
                ),
                (
                    Counter::new(
                        "nodes",
                        "formulas of the ground sequent",
                        "the formulas of the ground sequent",
                    ),
                    s.nodes,
                ),
                (
                    Counter::new("sat.calls", "solver calls", "the calls of the SAT solver"),
                    s.sat.calls,
                ),
                (
                    Counter::new(
                        "sat.conflicts",
                        "conflicts",
                        "the clauses the solver learnt",
                    ),
                    s.sat.conflicts,
                ),
                (
                    Counter::new(
                        "sat.proof_steps",
                        "proof steps",
                        "the steps of the clausal proof",
                    ),
                    s.sat.proof_steps,
                ),
            ],
            #[cfg(feature = "sat")]
            Self::Models(s) => {
                let mut counters = vec![(
                    Counter::new(
                        "size",
                        "largest structure tried, elements",
                        "the elements of the largest structure tried",
                    ),
                    s.size,
                )];
                if s.worlds > 0 {
                    counters.push((
                        Counter::new(
                            "worlds",
                            "worlds of the last Kripke model tried",
                            "the worlds of the last Kripke model tried",
                        ),
                        s.worlds,
                    ));
                }
                counters.extend([
                    (
                        Counter::new("atoms", "atoms", "the atoms of the last size's sequent"),
                        s.atoms,
                    ),
                    (
                        Counter::new(
                            "nodes",
                            "formulas",
                            "the formulas of the last size's sequent",
                        ),
                        s.nodes,
                    ),
                    (
                        Counter::new("sat.calls", "solver calls", "the calls of the SAT solver"),
                        s.sat.calls,
                    ),
                    (
                        Counter::new(
                            "sat.conflicts",
                            "conflicts",
                            "the clauses the solver learnt",
                        ),
                        s.sat.conflicts,
                    ),
                ]);
                counters
            }
        }
    }
}

impl Outcome {
    /// Returns the verdict, with the evidence of a valid sequent or the
    /// countermodel of one that is not valid.
    pub const fn verdict(&self) -> &Verdict {
        &self.verdict
    }

    /// Returns the verdict, giving the outcome up.
    pub fn into_verdict(self) -> Verdict {
        self.verdict
    }

    /// Returns the logic decided.
    pub const fn logic(&self) -> Logic {
        self.logic
    }

    /// Returns how the sequent was searched, and what the search found
    /// and cost.
    pub const fn search(&self) -> &Search {
        &self.search
    }

    /// Returns the method the sequent was decided by, or `None` for an
    /// outcome made of what a caller gave ([`Search::Given`]).
    pub const fn method(&self) -> Option<Method> {
        Some(match self.search {
            Search::Embedding { .. } => Method::Embedding,
            #[cfg(feature = "search")]
            Search::Ljt(_) => Method::Ljt,
            #[cfg(feature = "sat")]
            Search::Sat(_) => Method::Sat,
            Search::Table(_) => Method::Table,
            #[cfg(feature = "interactive")]
            Search::Tableau(_) => Method::Tableau,
            #[cfg(feature = "search")]
            Search::Connection(_) => Method::Connection,
            #[cfg(feature = "sat")]
            Search::Grounding(_) => Method::Grounding,
            #[cfg(feature = "sat")]
            Search::Models(_) => Method::Models,
            Search::Given => return None,
        })
    }

    /// Returns the outcome that `derivation` shows its sequent valid in the
    /// derivation's logic, once [`Derivation::check`] accepted it within
    /// `limits` and until `stop` fires.
    ///
    /// It is for a search of ordinary logic written outside the crate: its
    /// answer is then an outcome as the crate's methods give one, written,
    /// read back and shown alike, and holds only what passed the check.
    /// Its search is [`Search::Given`].
    ///
    /// # Errors
    ///
    /// Those of [`Derivation::check`]: [`Error::InvalidDerivation`] for a
    /// derivation that breaks a rule, a refusal where a bound or `stop`
    /// ended the check.
    ///
    /// # Examples
    ///
    #[cfg_attr(all(feature = "parse", feature = "search"), doc = "```")]
    #[cfg_attr(not(all(feature = "parse", feature = "search")), doc = "```ignore")]
    /// use deduxit::Limits;
    /// use deduxit::ordinary::{Logic, Options, Outcome, Sequent, Verdict, decide};
    ///
    /// // A derivation from anywhere: here the crate's own.
    /// let sequent: Sequent = "a |- a".parse()?;
    /// let decided = decide(&sequent, &Options::new(Logic::Classical))?;
    /// let Verdict::Valid(evidence) = decided.verdict() else {
    ///     panic!("a |- a is valid");
    /// };
    /// let derivation = evidence.derivation()?.clone();
    /// let outcome = Outcome::of_derivation(derivation, &Limits::default(), |_| false)?;
    /// assert!(matches!(outcome.verdict(), Verdict::Valid(_)));
    /// assert_eq!(outcome.method(), None);
    /// # Ok::<(), deduxit::Error>(())
    /// ```
    pub fn of_derivation(
        derivation: Derivation,
        limits: &Limits,
        mut stop: impl FnMut(Progress) -> bool,
    ) -> Result<Self, Error> {
        derivation.check(limits, &mut stop)?;
        Ok(Self {
            logic: derivation.logic(),
            verdict: Verdict::Valid(Evidence::Derivation(Box::new(derivation))),
            search: Search::Given,
        })
    }

    /// Returns the outcome that `found` refutes its sequent in `logic`,
    /// once [`Counterexample::check`] accepted it within `limits` and until
    /// `stop` fires. As [`of_derivation`](Self::of_derivation), it is for a
    /// search written outside the crate, and its search is
    /// [`Search::Given`].
    ///
    /// # Errors
    ///
    /// Those of [`Counterexample::check`]: [`Error::InvalidModel`] or
    /// [`Error::InvalidStructure`] for a countermodel that does not refute its
    /// sequent, a refusal where a bound or `stop` ended the check.
    pub fn of_countermodel(
        found: Counterexample,
        logic: Logic,
        limits: &Limits,
        stop: impl FnMut(Progress) -> bool,
    ) -> Result<Self, Error> {
        found.check(logic, limits, stop)?;
        Ok(Self {
            verdict: Verdict::NotValid(Some(found)),
            logic,
            search: Search::Given,
        })
    }

    /// Returns the outcome with `found` as the countermodel of its "not
    /// valid", once [`Counterexample::check`] accepted it in the outcome's
    /// logic within `limits` and until `stop` fires: for a front end that
    /// decided a sequent by one method and found its countermodel by
    /// another. An outcome that is not "not valid", or holds a
    /// countermodel already, is returned as it is.
    ///
    /// # Errors
    ///
    /// Those of [`Counterexample::check`], as for
    /// [`of_countermodel`](Self::of_countermodel).
    pub fn with_countermodel(
        mut self,
        found: Counterexample,
        limits: &Limits,
        stop: impl FnMut(Progress) -> bool,
    ) -> Result<Self, Error> {
        if matches!(self.verdict, Verdict::NotValid(None)) {
            found.check(self.logic, limits, stop)?;
            self.verdict = Verdict::NotValid(Some(found));
        }
        Ok(self)
    }

    /// Returns the outcome of a search in `logic` that gave up for
    /// `reason`. Its search is [`Search::Given`].
    pub const fn unknown(logic: Logic, reason: Reason) -> Self {
        Self {
            verdict: Verdict::Unknown(reason),
            logic,
            search: Search::Given,
        }
    }
}

#[cfg(feature = "sat")]
impl From<super::sat::Outcome> for Outcome {
    /// The outcome of the SAT solver as an outcome of deciding an ordinary
    /// sequent.
    fn from(outcome: super::sat::Outcome) -> Self {
        Self {
            verdict: outcome.verdict,
            logic: outcome.logic,
            search: Search::Sat(outcome.statistics),
        }
    }
}

#[cfg(feature = "sat")]
impl From<super::grounding::Outcome> for Outcome {
    /// The outcome of grounding as an outcome of deciding an ordinary
    /// sequent.
    fn from(outcome: super::grounding::Outcome) -> Self {
        Self {
            verdict: outcome.verdict,
            logic: outcome.logic,
            search: Search::Grounding(outcome.statistics),
        }
    }
}

#[cfg(feature = "sat")]
impl From<super::models::Outcome> for Outcome {
    /// The outcome of the finite model search as an outcome of deciding an
    /// ordinary sequent.
    fn from(outcome: super::models::Outcome) -> Self {
        Self {
            verdict: outcome.verdict,
            logic: outcome.logic,
            search: Search::Models(outcome.statistics),
        }
    }
}

#[cfg(feature = "search")]
impl From<super::connection::Outcome> for Outcome {
    /// The outcome of the connection prover as an outcome of deciding an
    /// ordinary sequent.
    fn from(outcome: super::connection::Outcome) -> Self {
        Self {
            verdict: outcome.verdict,
            logic: outcome.logic,
            search: Search::Connection(outcome.statistics),
        }
    }
}

#[cfg(feature = "search")]
impl From<ljt::Outcome> for Outcome {
    /// The outcome of LJT as an outcome of deciding an ordinary sequent.
    fn from(outcome: ljt::Outcome) -> Self {
        Self {
            verdict: outcome.verdict,
            logic: outcome.logic,
            search: Search::Ljt(outcome.statistics),
        }
    }
}

/// Decides `sequent` by grounding, as the default within
/// [`grounding::DEFAULT_NODES`](super::grounding::DEFAULT_NODES) nodes of
/// the ground formula. Where the default chose it in classical
/// logic, a valid sequent takes the connection prover's derivation of LK
/// where it gives one within [`EVIDENCE_WORK`]. A sequent grounding gives
/// way on (a bound other than the stop, or outside its classes) is the
/// caller's to pass on. With a `budget`, grounding itself stops once the
/// work its polls report passes it, and the second value says so.
#[cfg(feature = "sat")]
fn by_grounding(
    sequent: &Sequent,
    options: &Options,
    default: bool,
    limits: &Limits,
    budget: Option<u64>,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> (Result<Outcome, Error>, bool) {
    let logic = options.logic;
    let classical = default && logic == Logic::Classical;
    // The default grounds within a bound of its own and gives way past it.
    let bounded_grounding;
    let grounding_limits = if default {
        let most = super::grounding::DEFAULT_NODES;
        bounded_grounding =
            limits.with_occurrences(Some(limits.occurrences.map_or(most, |o| o.min(most))));
        &bounded_grounding
    } else {
        limits
    };
    let (decided, spent) = within_budget(budget, stop, |stop| {
        super::grounding::decide(sequent, logic, grounding_limits, stop)
    });
    if spent {
        return (
            Err(Refusal::stopped(crate::limits::Phase::Search).into()),
            true,
        );
    }
    let grounded = match decided {
        Ok(Some(grounded)) => Ok(Outcome::from(grounded)),
        Ok(None) => Ok(Outcome {
            verdict: Verdict::Unknown(Reason::Incomplete),
            logic,
            search: Search::Grounding(super::grounding::Statistics::default()),
        }),
        Err(error) => Err(error),
    };
    if classical
        && let Ok(Outcome {
            verdict: Verdict::Valid(_),
            ..
        }) = &grounded
    {
        let bounded = limits.with_work(Some(
            limits.work.map_or(EVIDENCE_WORK, |w| w.min(EVIDENCE_WORK)),
        ));
        if let Ok(connected) = super::connection::decide(sequent, options, &bounded, &mut *stop)
            && matches!(connected.verdict, Verdict::Valid(Evidence::Derivation(_)))
        {
            return (Ok(Outcome::from(connected)), false);
        }
    }
    (grounded, false)
}

/// Whether an ordinary sequent is valid in its logic, with what shows it.
///
/// A verdict a search of this crate returned has passed a check: its
/// [`Evidence`] or [`Counterexample`] passed the check its type names
/// before the verdict was given, and a "not valid" without one rests on
/// the search alone. A verdict built, or read from JSON, has passed no
/// check: [`Derivation::check`] and [`Counterexample::check`] are the
/// checks to run.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub enum Verdict {
    /// The sequent is valid, with the evidence.
    Valid(Evidence),
    /// The sequent is not valid, with the countermodel that refutes it
    /// where one was found small enough to check. Without one the verdict
    /// is the search's word: LJT or the connection prover searched every
    /// way to a derivation, the embedding's image is unprovable (the
    /// outcome's [`Search::Embedding`] holds its disproof), or the model
    /// was too large to check (past
    /// [`MODEL_CELLS`](crate::kripke::MODEL_CELLS) or
    /// `limits.memory_bytes`).
    NotValid(Option<Counterexample>),
    /// The search stopped before it could decide, for the reason given.
    Unknown(Reason),
}

impl Verdict {
    #[cfg(any(feature = "search", feature = "serde"))]
    /// Returns the verdict with `found` as the countermodel of a "not
    /// valid" that has none yet; any other verdict as it is, which a
    /// search gives no countermodel beside.
    pub(crate) fn with_counterexample(self, found: Option<Counterexample>) -> Self {
        match self {
            Self::NotValid(None) => Self::NotValid(found),
            decided @ (Self::NotValid(Some(_)) | Self::Valid(_) | Self::Unknown(_)) => {
                debug_assert!(found.is_none(), "a countermodel beside {decided:?}");
                decided
            }
        }
    }

    /// Returns the countermodel of a "not valid" that has one.
    pub const fn counterexample(&self) -> Option<&Counterexample> {
        match self {
            Self::NotValid(found) => found.as_ref(),
            Self::Valid(_) | Self::Unknown(_) => None,
        }
    }
}

/// What refutes an ordinary sequent: a countermodel, of one kind per
/// variant, with the sequent it refutes.
///
/// Inside a verdict a search of this crate returned, it passed its check
/// ([`check`](Self::check)) before the verdict was given. Built or read
/// from JSON it has passed none: a countermodel is a claim until `check`
/// accepts it.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub enum Counterexample {
    /// A Kripke model of a propositional sequent (one world in classical
    /// logic): the SAT solver's, the embedding's classical assignment, a
    /// truth table's falsifying row or a tableau's open branch.
    Kripke(Box<super::Countermodel>),
    /// A finite structure of a first-order sequent: grounding's or the
    /// finite model search's. It refutes the sequent in every logic, a
    /// classical structure being a Kripke model of one world.
    Structure(Box<super::FiniteCountermodel>),
    /// A Kripke model with growing domains of a first-order sequent in
    /// intuitionistic or minimal logic: the finite model search's, where
    /// no finite structure refutes the sequent.
    KripkeStructure(Box<super::KripkeCountermodel>),
}

impl Counterexample {
    /// Returns the sequent the countermodel is said to refute.
    pub const fn sequent(&self) -> &Sequent {
        match self {
            Self::Kripke(found) => &found.sequent,
            Self::Structure(found) => &found.sequent,
            Self::KripkeStructure(found) => &found.sequent,
        }
    }

    /// Checks that the countermodel refutes its sequent in `logic`, by the
    /// check of its kind: [`Countermodel::check`](super::Countermodel::check),
    /// [`FiniteCountermodel::check`](super::FiniteCountermodel::check) or
    /// [`KripkeCountermodel::check`](super::KripkeCountermodel::check).
    ///
    /// # Errors
    ///
    /// As the check of its kind: [`Error::InvalidModel`] or [`Error::InvalidStructure`]
    /// for a countermodel that does not refute its sequent, a refusal
    /// where a bound or the stop ended the check.
    pub fn check(
        &self,
        logic: Logic,
        limits: &Limits,
        stop: impl FnMut(Progress) -> bool,
    ) -> Result<(), Error> {
        match self {
            Self::Kripke(found) => found.check(logic, limits, stop),
            Self::Structure(found) => found.check(logic, limits, stop),
            Self::KripkeStructure(found) => found.check(logic, limits, stop),
        }
    }

    /// Returns the Kripke model of a propositional sequent, where it is one.
    pub const fn kripke(&self) -> Option<&super::Countermodel> {
        match self {
            Self::Kripke(found) => Some(found),
            Self::Structure(_) | Self::KripkeStructure(_) => None,
        }
    }

    /// Returns the finite structure of a first-order sequent, where it is
    /// one.
    pub const fn structure(&self) -> Option<&super::FiniteCountermodel> {
        match self {
            Self::Structure(found) => Some(found),
            Self::Kripke(_) | Self::KripkeStructure(_) => None,
        }
    }

    /// Returns the Kripke model with growing domains of a first-order
    /// sequent, where it is one.
    pub const fn kripke_structure(&self) -> Option<&super::KripkeCountermodel> {
        match self {
            Self::KripkeStructure(found) => Some(found),
            Self::Kripke(_) | Self::Structure(_) => None,
        }
    }
}

impl From<super::Countermodel> for Counterexample {
    /// The Kripke model of a propositional sequent.
    fn from(found: super::Countermodel) -> Self {
        Self::Kripke(Box::new(found))
    }
}

impl From<super::FiniteCountermodel> for Counterexample {
    /// The finite structure of a first-order sequent.
    fn from(found: super::FiniteCountermodel) -> Self {
        Self::Structure(Box::new(found))
    }
}

impl From<super::KripkeCountermodel> for Counterexample {
    /// The Kripke model with growing domains of a first-order sequent.
    fn from(found: super::KripkeCountermodel) -> Self {
        Self::KripkeStructure(Box::new(found))
    }
}

/// What shows a valid sequent valid. A method checks it before it gives
/// the verdict; evidence read from JSON is unchecked until its checker
/// runs ([`Derivation::check`], `Proof::check`).
///
/// Every method but the SAT solver in classical logic gives a derivation.
/// There the SAT solver gives a clausal proof, which has no derivation to
/// draw, export or read as a lambda-term. [`Method::Embedding`] gives the
/// derivation of LK, and so does the default wherever the embedding
/// gives it within [`EVIDENCE_WORK`].
#[non_exhaustive]
#[derive(Clone, Debug)]
pub enum Evidence {
    /// A derivation of LK or LJ that [`Derivation::check`] accepted.
    Derivation(Box<Derivation>),
    /// A clausal proof that the clauses of the sequent's negation have no
    /// model, which this crate's checker accepted. Needs the cargo feature
    /// `sat`.
    #[cfg(feature = "sat")]
    Clausal(super::sat::ClausalProof),
    /// The image's proof alone, which the outcome's [`Search::Embedding`]
    /// holds: a bound or the stop refused its derivation of LK or LJ. Only
    /// [`Image::outcome`](super::Image::outcome) gives it, after the linear
    /// checker accepted the proof; [`decide`] never does.
    Image,
    /// The truth table, which the outcome's [`Search::Table`] holds: no
    /// row falsifies the sequent.
    Table,
}

impl Evidence {
    /// Returns the derivation, for a call that needs one: an export, a
    /// drawing, a lambda-term.
    ///
    /// # Errors
    ///
    /// [`Error::NoDerivation`] for a clausal proof and a truth table,
    /// [`Error::NotBuilt`] for the image's proof alone.
    pub fn derivation(&self) -> Result<&Derivation, Error> {
        match self {
            Self::Derivation(derivation) => Ok(derivation),
            #[cfg(feature = "sat")]
            Self::Clausal(_) => Err(Error::NoDerivation {
                evidence: "a checked clausal proof",
            }),
            Self::Table => Err(Error::NoDerivation {
                evidence: "its truth table",
            }),
            Self::Image => Err(Error::NotBuilt),
        }
    }
}

#[cfg(feature = "search")]
/// Returns the reason an outcome is unknown where `error` is a bound or
/// the stop that ended the read-back or a check after the search decided,
/// or the error itself where it is no such bound (a defect stays an
/// error). Every method answers such an end as an unknown with its
/// search's statistics, as it answers a bound that ends its search.
pub(crate) fn ended(error: Error) -> Result<Reason, Error> {
    let Error::Refused(refusal) = &error else {
        return Err(error);
    };
    match *refusal {
        Refusal::Stopped { .. } => Ok(Reason::Stopped),
        Refusal::Memory { limit_bytes, .. } => Ok(Reason::MemoryLimit { limit_bytes }),
        Refusal::Work { limit } => Ok(Reason::WorkLimit { limit }),
        Refusal::Index { .. } => Ok(Reason::IndexLimit),
        // No reason of a search names these: a first-order read-back past
        // the terms' bound stays that refusal, and the others end no
        // read-back or check.
        Refusal::Occurrences { .. }
        | Refusal::Terms { .. }
        | Refusal::Output { .. }
        | Refusal::Pixels { .. }
        | Refusal::Elimination { .. }
        | Refusal::Atoms { .. }
        | Refusal::Workspace { .. }
        | Refusal::Form { .. } => Err(error),
    }
}

#[cfg(feature = "search")]
/// Returns whether a method's answer leaves the sequent to the embedding,
/// where the method is the logic's default and was not named. It does
/// when the method gave no verdict and the embedding may give one: the
/// method stopped at a bound other than the caller's stop (the memory,
/// the work), or a bound refused the derivation of the proof it found
/// (its size, the memory).
///
/// Needs the cargo feature `search` (on by default).
pub fn gives_way(decided: &Result<Outcome, Error>) -> bool {
    match decided {
        Ok(outcome) => {
            matches!(outcome.verdict, Verdict::Unknown(reason) if reason != Reason::Stopped)
        }
        Err(error) => matches!(error, Error::Refused(r) if !matches!(r, Refusal::Stopped { .. })),
    }
}

#[cfg(feature = "search")]
/// The most units of work (the prover's steps) the default's connection
/// prover does on a first-order classical sequent before it gives way to
/// the embedding and the model search, or the caller's lower bound.
/// Without it a sequent with no proof and no finite model (an irreflexive,
/// transitive and serial relation) kept the prover's deepening to its path
/// length of 8 busy for minutes. On ILTP's 2 670 first-order problems at
/// 2 s, the equality problems with their axioms, the default's prover
/// proves 863 theorems, the most work 42 723 414 steps (SET108+1,
/// 1.3 s); the bound is 1.57 times that. A step's cost varies tenfold
/// between sequents, so on the serial relation the bound is minutes of
/// search, where without it the search did not end.
pub(crate) const CONNECTION_WORK: u64 = 1 << 26;

#[cfg(feature = "search")]
/// Returns the default's connection prover's outcome on a first-order
/// classical sequent, its search within [`CONNECTION_WORK`] units of work
/// (or the caller's lower bound), past which it gives way.
///
/// # Errors
///
/// As [`connection::decide`](super::connection::decide).
fn connected_by_default(
    sequent: &Sequent,
    options: &Options,
    limits: &Limits,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Outcome, Error> {
    super::connection::decide(sequent, options, &connection_limits(limits), stop).map(Outcome::from)
}

#[cfg(feature = "search")]
/// Returns `limits` with the work bounded by [`CONNECTION_WORK`], or by the
/// caller's lower bound.
fn connection_limits(limits: &Limits) -> Limits {
    limits.with_work(Some(
        limits
            .work
            .map_or(CONNECTION_WORK, |w| w.min(CONNECTION_WORK)),
    ))
}

/// The units of work the default's finite model search does on a
/// first-order sequent between the first attempts and the long ones (see
/// [`decide_within`]): the units its stop is told of
/// ([`Progress::work`]), summed over the whole search. Needs the cargo
/// feature `sat`.
///
/// On ILTP's 2 670 first-order problems, the model search refutes 474 at
/// 2 s with at most 26 736 166 units (NLP240+1, classical logic); 2²⁴
/// would lose two of them. The units
/// count the solver's decisions, not its propagations, so they track the
/// search's time on the problems it refutes far better than on theorems:
/// the budget is a few hundred milliseconds on the first, and seconds on a
/// large theory, which only a theorem the first attempts do not prove
/// waits for.
#[cfg(feature = "sat")]
const MODEL_WORK: u64 = 1 << 25;

/// What the default's model search gave in its turn before the provers.
#[cfg(feature = "sat")]
enum Turn {
    /// The answer: a checked refutation, or the unknown the caller's stop
    /// left, after which no step runs.
    Answer(Box<Outcome>),
    /// It spent [`MODEL_WORK`] without one, and may go on after the
    /// embedding.
    Spent,
    /// It ended without one within its budget, at its bounds or at another
    /// refusal.
    Ended,
}

#[cfg(feature = "search")]
/// Runs `run` under `stop` and, with a `budget`, a stop that also fires
/// once the units of work its polls report ([`Progress::work`]) pass the
/// budget; returns its result and whether the budget ran out.
#[cfg(feature = "sat")]
fn within_budget<T>(
    budget: Option<u64>,
    stop: &mut dyn FnMut(Progress) -> bool,
    run: impl FnOnce(&mut dyn FnMut(Progress) -> bool) -> T,
) -> (T, bool) {
    let Some(budget) = budget else {
        return (run(stop), false);
    };
    let (mut spent, mut over) = (0_u64, false);
    let result = run(&mut |p: Progress| {
        spent = spent.saturating_add(p.work);
        over = over || spent > budget;
        over || stop(p)
    });
    (result, over)
}

#[cfg(feature = "search")]
/// Runs the default's model search within [`MODEL_WORK`] units of work
/// and the caller's limits, until `stop` fires.
///
/// # Errors
///
/// [`Error::Countermodel`], a model that fails its check, a defect; the
/// refusal of the caller's stop where the model search answers it so.
#[cfg(feature = "sat")]
fn model_turn(
    sequent: &Sequent,
    options: &Options,
    limits: &Limits,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Turn, Error> {
    let (modelled, over) = within_budget(Some(MODEL_WORK), stop, |stop| {
        super::models::decide(sequent, options, limits, stop)
    });
    match modelled {
        Ok(
            refuted @ super::models::Outcome {
                verdict: Verdict::NotValid(_),
                ..
            },
        ) => Ok(Turn::Answer(Box::new(Outcome::from(refuted)))),
        Err(error @ Error::Countermodel { .. }) => Err(error),
        Ok(_) | Err(_) if over => Ok(Turn::Spent),
        // The caller's stop: nothing runs after it.
        Ok(
            stopped @ super::models::Outcome {
                verdict: Verdict::Unknown(Reason::Stopped),
                ..
            },
        ) => Ok(Turn::Answer(Box::new(Outcome::from(stopped)))),
        Err(error @ Error::Refused(Refusal::Stopped { .. })) => Err(error),
        Ok(_) | Err(_) => Ok(Turn::Ended),
    }
}

#[cfg(feature = "search")]
/// The most units of work the embedding's search may do for the evidence
/// of a classical sequent the SAT solver decided by default: a derivation
/// of LK, or a refutation of the image. The 124 problems of ILTP whose
/// evidence the embedding gives within 2 s (123 derivations and one
/// refutation) need at most 177 136.
///
/// It bounds the image's occurrences too. Translating and setting up a
/// search visit every occurrence before the search counts a unit, so an
/// image larger than the bound costs more than the bound before its
/// first: ILTP's largest images (12.6 million occurrences) took 0.8 s
/// for no evidence, where the solver answers in milliseconds. Those 124
/// images have at most 175 occurrences.
///
/// Needs the cargo feature `search` (on by default).
pub const EVIDENCE_WORK: u64 = 1 << 20;

#[cfg(feature = "search")]
/// Returns the outcome of a classical sequent the SAT solver decided,
/// with the embedding's evidence where the embedding gives it. The
/// embedding translates within [`EVIDENCE_WORK`] occurrences and searches
/// within as many units of work (or the caller's lower bounds), and for a
/// proof reads the derivation of LK back
/// and checks it within the caller's limits. Where the embedding gives no
/// verdict, a bound refuses its derivation or `stop` fires, the solver's
/// outcome stands.
///
/// # Errors
///
/// [`Error::ReadBack`] where the embedding contradicts the solver, or
/// where its derivation fails the check, a defect.
#[cfg(feature = "sat")]
fn with_evidence(
    solved: Outcome,
    sequent: &Sequent,
    translation: Translation,
    search: &search::Options,
    limits: &Limits,
    mut stop: impl FnMut(Progress) -> bool,
) -> Result<Outcome, Error> {
    let logic = solved.logic;
    let work = limits.work.map_or(EVIDENCE_WORK, |w| w.min(EVIDENCE_WORK));
    let occurrences = limits
        .occurrences
        .map_or(EVIDENCE_WORK, |o| o.min(EVIDENCE_WORK));
    let bounded = limits
        .with_work(Some(work))
        .with_occurrences(Some(occurrences));
    let Ok(image) = translate(sequent, logic, translation, &bounded) else {
        return Ok(solved);
    };
    let Ok(linear) =
        search::prove_within(image.sequent(), image.mode(), search, &bounded, &mut stop)
    else {
        return Ok(solved);
    };
    let contradiction = || Error::ReadBack {
        calculus: logic.calculus(),
        reason: "the embedding contradicts the SAT solver".to_owned(),
    };
    let verdict = match (&linear.verdict, &solved.verdict) {
        (search::Verdict::Proved(proof), Verdict::Valid(_)) => {
            let derivation = match image.read_back(proof, limits, &mut stop) {
                Ok(derivation) => derivation,
                Err(error @ Error::ReadBack { .. }) => return Err(error),
                Err(_) => return Ok(solved),
            };
            match derivation
                .check(limits, &mut stop)
                .map_err(|e| derivation.own_fault(e))
            {
                Ok(()) => Verdict::Valid(Evidence::Derivation(Box::new(derivation))),
                Err(error @ Error::ReadBack { .. }) => return Err(error),
                Err(_) => return Ok(solved),
            }
        }
        (search::Verdict::Unprovable(_), Verdict::NotValid(_)) => Verdict::NotValid(None),
        (search::Verdict::Proved(_), _) | (search::Verdict::Unprovable(_), _) => {
            return Err(contradiction());
        }
        (search::Verdict::Unknown(_), _) => return Ok(solved),
    };
    // The embedding's assignment where it gave one, else the solver's
    // model: a refutation by exhaustion or by a count gives none.
    let verdict = match verdict {
        Verdict::NotValid(_) => match image.countermodel(&linear, limits, &mut stop)? {
            Some(countermodel) => Verdict::NotValid(Some(countermodel.into())),
            None => match solved.verdict {
                Verdict::NotValid(found) => Verdict::NotValid(found),
                Verdict::Valid(_) | Verdict::Unknown(_) => Verdict::NotValid(None),
            },
        },
        decided @ (Verdict::Valid(_) | Verdict::Unknown(_)) => decided,
    };
    Ok(Outcome {
        verdict,
        logic,
        search: Search::Embedding {
            translation,
            linear: Box::new(linear),
        },
    })
}

#[cfg(feature = "search")]
/// Decides an ordinary sequent as `options` say, within the default
/// [`Limits`]. [`decide_within`] takes bounds and a stop.
///
/// Needs the cargo feature `search` (on by default).
///
/// # Errors
///
/// As [`decide_within`].
///
/// # Examples
///
#[cfg_attr(feature = "parse", doc = "```")]
#[cfg_attr(not(feature = "parse"), doc = "```ignore")]
/// use deduxit::ordinary::{self, Logic, Options, Verdict};
///
/// let sequent: ordinary::Sequent = "|- ((a -> b) -> a) -> a".parse()?;
/// let outcome = ordinary::decide(&sequent, &Options::new(Logic::Classical))?;
/// assert!(matches!(outcome.verdict(), Verdict::Valid(_)));
/// # Ok::<(), deduxit::Error>(())
/// ```
pub fn decide(sequent: &Sequent, options: &Options) -> Result<Outcome, Error> {
    decide_within(sequent, options, &Limits::default(), |_| false)
}

#[cfg(feature = "search")]
impl super::Image {
    /// Returns the outcome of deciding the ordinary sequent through this
    /// image, from `linear`, the outcome of a search of the image that the
    /// caller ran. It is for a front end that runs its own search (a race,
    /// a pool).
    ///
    /// For a proof the verdict is valid, with the derivation of LK or LJ
    /// read back and checked within `limits` and until `stop` fires; where
    /// a bound or the stop refuses that derivation, the image's proof
    /// stands as [`Evidence::Image`]. For a refutation the verdict is not
    /// valid, and otherwise unknown. At first order an unprovable image,
    /// and a proof that takes an open witness of the sequent as a
    /// quantifier's term, leave the sequent unknown
    /// ([`Reason::Incomplete`]).
    ///
    /// # Errors
    ///
    /// [`Error::ReadBack`] where the derivation read back fails its check,
    /// a defect.
    pub fn outcome(
        &self,
        linear: search::Outcome,
        limits: &Limits,
        mut stop: impl FnMut(Progress) -> bool,
    ) -> Result<Outcome, Error> {
        let verdict = match &linear.verdict {
            search::Verdict::Proved(proof) => match self.checked(proof, limits, &mut stop) {
                Ok(Some(derivation)) => Verdict::Valid(Evidence::Derivation(Box::new(derivation))),
                Ok(None) => Verdict::Unknown(Reason::Incomplete),
                Err(error) if error.is_refusal() => Verdict::Valid(Evidence::Image),
                Err(error) => return Err(error),
            },
            search::Verdict::Unprovable(_) => self.unprovable(),
            search::Verdict::Unknown(reason) => Verdict::Unknown(*reason),
        };
        let verdict = match verdict {
            Verdict::NotValid(_) => Verdict::NotValid(
                self.countermodel(&linear, limits, &mut stop)?
                    .map(Counterexample::from),
            ),
            decided @ (Verdict::Valid(_) | Verdict::Unknown(_)) => decided,
        };
        Ok(Outcome {
            verdict,
            logic: self.logic(),
            search: Search::Embedding {
                translation: self.translation(),
                linear: Box::new(linear),
            },
        })
    }

    /// Returns the derivation `proof` reads back to, checked; `None` where
    /// it would take an open witness of the sequent as a quantifier's term,
    /// which no derivation names.
    fn checked(
        &self,
        proof: &crate::linear::Proof,
        limits: &Limits,
        mut stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<Option<Derivation>, Error> {
        // The stop goes on as `&mut stop`, as `decide` passed it before, so
        // the read-back and the check are the instances they were.
        let derivation = match self.read_back(proof, limits, &mut stop) {
            Err(Error::ReadBack { reason, .. }) if reason == super::derivation::OPEN_WITNESS => {
                return Ok(None);
            }
            read => read?,
        };
        derivation
            .check(limits, &mut stop)
            .map_err(|e| derivation.own_fault(e))?;
        Ok(Some(derivation))
    }

    /// Returns the verdict on the ordinary sequent where its image is
    /// unprovable: not valid, but unknown at first order
    /// ([`Reason::Incomplete`]), where the embedding is not shown complete.
    fn unprovable(&self) -> Verdict {
        if self.ordinary().formulas().is_first_order() {
            Verdict::Unknown(Reason::Incomplete)
        } else {
            Verdict::NotValid(None)
        }
    }

    /// Returns the countermodel the image's refutation gives in classical
    /// logic: its assignment as a model of one world, which must refute
    /// the ordinary sequent; `None` in the other logics, at first order,
    /// for every other refutation and every other verdict, and where the
    /// model is too large to check or the stop ended its check.
    ///
    /// # Errors
    ///
    /// [`Error::Countermodel`] where the assignment does not refute the
    /// ordinary sequent, a defect.
    fn countermodel(
        &self,
        linear: &search::Outcome,
        limits: &Limits,
        mut stop: impl FnMut(Progress) -> bool,
    ) -> Result<Option<super::Countermodel>, Error> {
        let search::Verdict::Unprovable(disproof) = &linear.verdict else {
            return Ok(None);
        };
        let crate::linear::Refutation::Classical(classical) = disproof.refutation() else {
            return Ok(None);
        };
        if self.logic() != Logic::Classical || self.ordinary().formulas().is_first_order() {
            return Ok(None);
        }
        let names = disproof.sequent().atom_names();
        let atoms = names
            .iter()
            .zip(&classical.assignment)
            .filter(|&(_, &value)| value)
            .map(|(name, _)| name.clone())
            .collect();
        let world = crate::kripke::World::new(atoms, false, Vec::new());
        let model = crate::kripke::Model::new(vec![world], 0);
        // A model the stop ended the check of is not kept: the verdict
        // stands without it.
        match super::Countermodel::found(
            self.ordinary().clone(),
            model,
            Logic::Classical,
            limits,
            &mut stop,
        ) {
            Err(Error::Refused(Refusal::Stopped { .. })) => Ok(None),
            found => found,
        }
    }
}

#[cfg(feature = "search")]
/// Decides an ordinary sequent as `options` say, within `limits` and
/// until `stop` fires: [`decide`] with the bounds and stop a caller
/// chooses. The embedding searches the image under the options'
/// [`embedding`](Options::embedding).
///
/// By the embedding it translates the sequent, searches the image in its
/// mode, and for a proof reads the derivation of LK or LJ back and checks
/// it. By LJT it is [`ljt::decide`], and by the SAT solver `sat::decide`;
/// neither reads the embedding's options.
///
/// The method is [`Options::method_for`] the sequent: at first order
/// grounding, the connection prover or the embedding, unless another is
/// given; the propositional methods refuse a first-order sequent
/// ([`Error::FirstOrder`]). Through the embedding a valid sequent gets a
/// checked derivation with the quantifier rules, and one whose image is
/// unprovable is unknown ([`Reason::Incomplete`]), since the translation
/// may lose first-order proofs.
///
/// With no method given, a first-order sequent is decided in this order:
///
/// 1. a first attempt by each method that applies: grounding where the
///    sequent lies in its classes, within 2²² units of the work its stop
///    is told of; the connection prover in classical logic, within 2²¹ of
///    its steps; the embedding, within 2²⁰ units of work in classical
///    logic and 2²³ in the others;
/// 2. the finite model search ([`Method::Models`]) within 2²⁵ units of
///    the work its stop is told of;
/// 3. each attempt that ended at its budget again, in that order, the
///    prover within its own bound of 2²⁶ steps;
/// 4. the model search again, where its budget ran out and the embedding
///    ends unknown at a bound, within `options.model_size` elements.
///
/// Each step runs where those before it gave no verdict at a bound other
/// than `stop`, and a bound of the caller's in `limits.work` below a budget
/// is the bound. The first attempts prove what is quick to prove; the
/// model search comes before the long attempts because a caller with a
/// clock stops those first, since they search until the stop on most
/// sequents they do not prove. The budgets are counted, not timed, so the
/// order is the same on any machine; a theorem the first attempts miss
/// waits for the model search's budget. Without the feature `sat` there is
/// neither grounding nor the model search, and the connection prover gives
/// way to the embedding.
///
/// With no method and no translation given, the method is the logic's
/// default, [`Method::default_for`]: the SAT solver with the feature
/// `sat`; without it, the embedding in classical logic and LJT in the
/// others. In
/// intuitionistic and minimal logic the SAT solver takes LJT's derivation
/// where LJT gives one (`sat::decide_preferring_ljt`); in classical logic
/// the outcome takes the embedding's evidence where the embedding gives
/// it within [`EVIDENCE_WORK`]. Where a default method [`gives_way`], the
/// embedding decides in its place.
///
/// Needs the cargo feature `search` (on by default).
///
/// # Errors
///
/// As [`translate()`], [`search::prove_within`], [`Image::read_back`] and
/// [`Derivation::check`], or as [`ljt::decide`] or `sat::decide`. Through
/// the embedding, a proof whose derivation a bound or the stop refused is
/// that refusal, not a verdict; by every other method, a bound or the
/// stop that ends the derivation or a check after the search decided is
/// no error, the outcome unknown with that reason. A derivation that fails
/// the check is [`Error::ReadBack`], a defect.
///
/// [`Image::read_back`]: super::Image::read_back
///
/// # Examples
///
#[cfg_attr(feature = "parse", doc = "```")]
#[cfg_attr(not(feature = "parse"), doc = "```ignore")]
/// use deduxit::Limits;
/// use deduxit::ordinary::{self, Evidence, Logic, Verdict};
///
/// let sequent: ordinary::Sequent = "|- ((a -> b) -> a) -> a".parse()?;
/// let options = ordinary::Options::new(Logic::Classical);
/// let outcome = ordinary::decide_within(&sequent, &options, &Limits::default(), |_| false)?;
/// let Verdict::Valid(Evidence::Derivation(derivation)) = outcome.verdict() else {
///     panic!("Peirce's law holds classically");
/// };
/// assert_eq!(derivation.logic(), Logic::Classical);
/// let options = options.with_logic(Logic::Intuitionistic);
/// let outcome = ordinary::decide_within(&sequent, &options, &Limits::default(), |_| false)?;
/// assert!(matches!(outcome.verdict(), Verdict::NotValid(_)));
/// # Ok::<(), deduxit::Error>(())
/// ```
pub fn decide_within(
    sequent: &Sequent,
    options: &Options,
    limits: &Limits,
    mut stop: impl FnMut(Progress) -> bool,
) -> Result<Outcome, Error> {
    within(sequent, options, limits, &mut stop)
}

#[cfg(feature = "search")]
/// Returns whether `method` decides first-order sequents: the embedding,
/// the connection prover, grounding and the finite model search.
pub(super) const fn takes_first_order(method: Method) -> bool {
    match method {
        Method::Embedding | Method::Connection => true,
        #[cfg(feature = "sat")]
        Method::Grounding | Method::Models => true,
        Method::Ljt | Method::Table => false,
        #[cfg(feature = "sat")]
        Method::Sat => false,
        #[cfg(feature = "interactive")]
        Method::Tableau => false,
    }
}

#[cfg(feature = "search")]
/// [`decide_within`] with the stop as a trait object, so that every
/// method is compiled once, not once per caller's closure.
fn within(
    sequent: &Sequent,
    options: &Options,
    limits: &Limits,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Outcome, Error> {
    // A sequent with `=` is decided with the equality axioms as
    // hypotheses, whoever added them (the command adds them as it reads).
    // Valid with them is valid; "not valid" stands only on a checked
    // structure, which reads `=` as identity.
    if !sequent.formulas().has_equality() {
        return dispatch(sequent, options, limits, stop);
    }
    let with = super::equality::with_axioms(sequent, limits)?;
    let mut outcome = dispatch(with.as_ref().unwrap_or(sequent), options, limits, stop)?;
    if matches!(outcome.verdict, Verdict::NotValid(_))
        && outcome
            .verdict
            .counterexample()
            .and_then(Counterexample::structure)
            .is_none()
    {
        outcome.verdict = Verdict::Unknown(Reason::Incomplete);
    }
    Ok(outcome)
}

#[cfg(feature = "search")]
/// Decides `sequent` by the method `options` choose, as [`within`] does
/// once the equality axioms are among the hypotheses.
fn dispatch(
    sequent: &Sequent,
    options: &Options,
    limits: &Limits,
    mut stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Outcome, Error> {
    // At first order the embedding, the connection prover, grounding and
    // the model search decide: every other method refuses at its door.
    let method = options.method_for(sequent);
    if !takes_first_order(method) {
        sequent.formulas().propositional(method.title())?;
    }
    #[cfg(feature = "sat")]
    if options.method.is_none() && sequent.formulas().is_first_order() {
        return first_order(sequent, options, limits, stop);
    }
    let (logic, translation) = (options.logic, options.translation());
    let search = &options.embedding;
    let decided = match method {
        Method::Embedding => None,
        Method::Ljt => Some(ljt::decide(sequent, logic, limits, &mut stop).map(Outcome::from)),
        // The default of classical logic keeps the embedding's evidence
        // where the embedding gives it within its bound.
        #[cfg(feature = "sat")]
        Method::Sat if options.method.is_none() && logic == Logic::Classical => {
            let decided = super::sat::decide(sequent, logic, limits, &mut stop).map(Outcome::from);
            match decided {
                Ok(
                    solved @ Outcome {
                        verdict: Verdict::Valid(_) | Verdict::NotValid(_),
                        ..
                    },
                ) => {
                    return with_evidence(solved, sequent, translation, search, limits, stop);
                }
                decided => Some(decided),
            }
        }
        // The default prefers LJT's derivation; the SAT solver named gives
        // the one read off its search.
        #[cfg(feature = "sat")]
        Method::Sat if options.method.is_none() => Some(
            super::sat::decide_preferring_ljt(sequent, logic, limits, &mut stop).map(Outcome::from),
        ),
        #[cfg(feature = "sat")]
        Method::Sat => {
            Some(super::sat::decide(sequent, logic, limits, &mut stop).map(Outcome::from))
        }
        Method::Table => Some(super::table::decide(sequent, logic, limits, &mut stop)),
        #[cfg(feature = "interactive")]
        Method::Tableau => Some(super::tableau::decide(sequent, logic, limits, &mut stop)),
        Method::Connection if options.method.is_none() => {
            Some(connected_by_default(sequent, options, limits, &mut stop))
        }
        Method::Connection => {
            Some(super::connection::decide(sequent, options, limits, &mut stop).map(Outcome::from))
        }
        #[cfg(feature = "sat")]
        Method::Models => {
            Some(super::models::decide(sequent, options, limits, &mut stop).map(Outcome::from))
        }
        #[cfg(feature = "sat")]
        Method::Grounding => Some(
            by_grounding(
                sequent,
                options,
                options.method.is_none(),
                limits,
                None,
                stop,
            )
            .0,
        ),
    };
    if let Some(decided) = decided
        && (options.method.is_some() || !gives_way(&decided))
    {
        return decided;
    }
    embedded(sequent, logic, translation, search, (limits, limits), stop)
}

#[cfg(feature = "search")]
/// Decides `sequent` through the embedding: translates it, searches the
/// image in its mode within `searched` (a budget's lower work, or
/// `limits`), and for a proof reads the derivation of LK or LJ back and
/// checks it within `limits`, so that a budget bounds the search alone.
fn embedded(
    sequent: &Sequent,
    logic: Logic,
    translation: Translation,
    search: &search::Options,
    (limits, searched): (&Limits, &Limits),
    mut stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Outcome, Error> {
    let image = translate(sequent, logic, translation, limits)?;
    let linear = search::prove_within(image.sequent(), image.mode(), search, searched, &mut stop)?;
    let verdict = match &linear.verdict {
        search::Verdict::Proved(proof) => match image.read_back(proof, limits, &mut stop) {
            // A proof that takes an open witness as a quantifier's term,
            // which no derivation names.
            Err(Error::ReadBack { reason, .. }) if reason == super::derivation::OPEN_WITNESS => {
                Verdict::Unknown(Reason::Incomplete)
            }
            // A bound or the stop that ends the read-back or its check
            // stays that refusal: beside a proved image an unknown verdict
            // is a document the outcome's reader refuses. The command keeps
            // the image's proof as the evidence there (`Image::outcome`).
            read => {
                let derivation = read?;
                derivation
                    .check(limits, &mut stop)
                    .map_err(|e| derivation.own_fault(e))?;
                Verdict::Valid(Evidence::Derivation(Box::new(derivation)))
            }
        },
        search::Verdict::Unprovable(_) => image.unprovable(),
        search::Verdict::Unknown(reason) => Verdict::Unknown(*reason),
    };
    let verdict = match verdict {
        Verdict::NotValid(_) => Verdict::NotValid(
            image
                .countermodel(&linear, limits, &mut stop)?
                .map(Counterexample::from),
        ),
        decided @ (Verdict::Valid(_) | Verdict::Unknown(_)) => decided,
    };
    Ok(Outcome {
        verdict,
        logic,
        search: Search::Embedding {
            translation,
            linear: Box::new(linear),
        },
    })
}

/// The units of work of the default's first attempt by grounding at a
/// first-order sequent in its classes, before the other first attempts:
/// the units its stop is told of, summed, as for [`MODEL_WORK`]. On ILTP's
/// first-order problems it decides 456 of the 467 classical sequents and
/// 82 of the 90 intuitionistic ones grounding decides at 2 s (two
/// theorems it proved in 0.6 s, KRS162+1 and SYN723+1, need more); past
/// it, grounding ran until a 2 s limit on sequents the model search
/// refutes in milliseconds (SYN514+1) or the embedding proves
/// (SYJ036+1).
#[cfg(feature = "sat")]
const FIRST_GROUNDING_WORK: u64 = 1 << 22;

/// The units of work (the prover's steps) of the default's first attempt
/// by the connection prover at a first-order classical sequent, before
/// the model search's turn. It spends a median of 84 ms on ILTP's
/// first-order problems where it proves nothing. At 2 s the default proves
/// 812 of them by the prover, which proves 848 when it runs alone for 1.4
/// s: the rest need more steps and then wait for the model search.
/// 2²² would leave the model search too little of a 2 s limit for
/// SYN324+1's structure, where 2²¹ of the prover's steps take 1.7 s.
#[cfg(feature = "sat")]
const FIRST_CONNECTION_WORK: u64 = 1 << 21;

#[cfg(feature = "search")]
/// The units of work of the default's first attempt through the
/// embedding at a first-order sequent, before the model search's turn:
/// the linear search's units ([`limits.work`](Limits::work)), by logic.
/// In classical logic every one of the 60 ILTP theorems the embedding
/// proved at 2 s takes at most 2²⁰, a median of 239 ms where it proves
/// nothing (the affine image's search costs more time per unit). In the
/// others, about 155 ms of search where it proves nothing, the default
/// proves 395 intuitionistic theorems through the embedding at 2 s, of the
/// 435 it proves running alone for 1.9 s; 2²⁴ would leave the model
/// search too little time for two of its Kripke models.
#[cfg(feature = "sat")]
const fn first_embedding_work(logic: Logic) -> u64 {
    match logic {
        Logic::Classical => 1 << 20,
        Logic::Intuitionistic | Logic::Minimal => 1 << 23,
    }
}

/// How an attempt within a work budget of the default's ended: decided
/// (or stopped), so that its outcome is the answer; given way at the
/// budget, so that a longer attempt follows the model search's turn; or
/// given way otherwise, for good.
#[cfg(feature = "sat")]
enum Attempt {
    /// The answer: a verdict, the caller's stop, or an error.
    Answer(Result<Outcome, Error>),
    /// It ended at the budget, which a longer attempt lifts.
    Budget(Outcome),
    /// It gave way at another bound, and runs no more.
    Done(Result<Outcome, Error>),
}

#[cfg(feature = "search")]
/// Sorts an attempt's `decided` outcome, searched within a budget of
/// `budget` units of work where the caller's bound was `caller`.
#[cfg(feature = "sat")]
fn attempt(decided: Result<Outcome, Error>, budget: u64, caller: Option<u64>) -> Attempt {
    if !gives_way(&decided) {
        return Attempt::Answer(decided);
    }
    let at_budget = caller.is_none_or(|w| w > budget);
    match decided {
        Ok(
            outcome @ Outcome {
                verdict: Verdict::Unknown(Reason::WorkLimit { limit }),
                ..
            },
        ) if at_budget && limit == budget => Attempt::Budget(outcome),
        decided => Attempt::Done(decided),
    }
}

#[cfg(feature = "search")]
/// Decides a first-order sequent by the default, with no method given:
/// a first attempt within a budget each, by grounding where the sequent
/// lies in its classes ([`FIRST_GROUNDING_WORK`]), by the connection
/// prover in classical logic ([`FIRST_CONNECTION_WORK`]) and through the
/// embedding ([`first_embedding_work`]); then the model search within
/// [`MODEL_WORK`]; then each attempt that ended at its budget again,
/// within the prover's own bound ([`CONNECTION_WORK`]) and the caller's
/// limits; and last the model search again, where its budget ran out and
/// the embedding ends unknown at a bound. A step runs where those before
/// it gave no verdict at a bound other than `stop`.
///
/// The first attempts prove what is quick to prove, and the model search
/// comes before the long attempts because a caller with a clock stops
/// those first: they search until the stop on most sequents they do not
/// prove. The budgets are counted, not timed, so the order is the same on
/// any machine.
#[cfg(feature = "sat")]
fn first_order(
    sequent: &Sequent,
    options: &Options,
    limits: &Limits,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Result<Outcome, Error> {
    let (logic, translation) = (options.logic, options.translation());
    let search = &options.embedding;
    let method = options.method_for(sequent);
    let mut long_grounding = false;
    if method == Method::Grounding {
        let budget = Some(FIRST_GROUNDING_WORK);
        match by_grounding(sequent, options, true, limits, budget, &mut *stop) {
            (_, true) => long_grounding = true,
            (grounded, false) if !gives_way(&grounded) => return grounded,
            (_, false) => {}
        }
    }
    let within =
        |budget: u64| limits.with_work(Some(limits.work.map_or(budget, |w| w.min(budget))));
    // The first attempts.
    let prover =
        matches!(method, Method::Connection | Method::Grounding) && logic == Logic::Classical;
    let mut long_prover = false;
    if prover {
        let first = FIRST_CONNECTION_WORK;
        let decided = super::connection::decide(sequent, options, &within(first), &mut *stop)
            .map(Outcome::from);
        match attempt(decided, first, limits.work) {
            Attempt::Answer(answer) => return answer,
            Attempt::Budget(_) => long_prover = true,
            Attempt::Done(_) => {}
        }
    }
    let first = first_embedding_work(logic);
    let decided = embedded(
        sequent,
        logic,
        translation,
        search,
        (limits, &within(first)),
        &mut *stop,
    );
    let (mut last, long_embedding) = match attempt(decided, first, limits.work) {
        Attempt::Answer(answer) => return answer,
        Attempt::Budget(outcome) => (Ok(outcome), true),
        Attempt::Done(decided) => (decided, false),
    };
    // The model search's turn.
    let turn = model_turn(sequent, options, limits, &mut *stop)?;
    if let Turn::Answer(outcome) = turn {
        return Ok(*outcome);
    }
    // The long attempts.
    if long_grounding {
        let (grounded, _) = by_grounding(sequent, options, true, limits, None, &mut *stop);
        if !gives_way(&grounded) {
            return grounded;
        }
    }
    if long_prover {
        let decided = connected_by_default(sequent, options, limits, &mut *stop);
        if !gives_way(&decided) {
            return decided;
        }
    }
    if long_embedding {
        last = embedded(
            sequent,
            logic,
            translation,
            search,
            (limits, limits),
            &mut *stop,
        );
        if !gives_way(&last) {
            return last;
        }
    }
    // The model search goes on where its turn spent its budget and the
    // embedding ends unknown at a bound, unstopped.
    if matches!(turn, Turn::Spent)
        && matches!(&last, Ok(Outcome { verdict: Verdict::Unknown(reason), .. }) if *reason != Reason::Stopped)
    {
        match super::models::decide(sequent, options, limits, &mut *stop) {
            Ok(
                modelled @ super::models::Outcome {
                    verdict: Verdict::NotValid(_),
                    ..
                },
            ) => return Ok(Outcome::from(modelled)),
            // Anything else leaves the embedding's answer, but a defect.
            Err(error @ Error::Countermodel { .. }) => return Err(error),
            Ok(_) | Err(_) => {}
        }
    }
    last
}

#[cfg(all(feature = "search", test, feature = "parse"))]
mod tests {
    use super::{Method, Options, Search, Verdict, decide_within};
    use crate::Limits;
    use crate::linear::search;
    use crate::ordinary::{Logic, Sequent, Translation};

    /// A translation given names the embedding unless a method is given,
    /// and LJT's outcome says so: its `search` is written with the method
    /// `ljt` and no translation. By default LJT gives way where a bound
    /// stops it.
    #[test]
    fn the_options_choose_the_method() {
        let options = Options::new(Logic::Intuitionistic);
        assert_eq!(options.method(), Method::default_for(Logic::Intuitionistic));
        let translated = options
            .clone()
            .with_translation(Some(Translation::CallByValue));
        assert_eq!(translated.method(), Method::Embedding);
        let ljt = translated.clone().with_method(Some(Method::Ljt));
        assert_eq!(ljt.method(), Method::Ljt);

        let sequent: Sequent = "~~(a \\/ ~a)".parse().unwrap();
        let limits = Limits::default();
        let outcome = decide_within(&sequent, &ljt, &limits, |_| false).unwrap();
        assert!(matches!(outcome.verdict, Verdict::Valid(_)));
        assert!(matches!(outcome.search, Search::Ljt(_)));
        #[cfg(feature = "serde")]
        {
            let json = serde_json::to_value(&outcome).unwrap();
            assert_eq!(json["search"]["method"], "ljt");
            assert!(json["search"].get("translation").is_none());
            assert!(json["search"]["statistics"]["sequents"].as_u64().unwrap() > 0);
        }
        let embedded = decide_within(&sequent, &translated, &limits, |_| false).unwrap();
        assert_eq!(embedded.method(), Some(Method::Embedding));
        let classical = ljt.clone().with_logic(Logic::Classical);
        assert!(decide_within(&sequent, &classical, &limits, |_| false).is_err());

        // By default LJT gives way to the embedding where a bound stops it
        // (the memory: the bound on a drawing bounds no derivation built);
        // named, it reports the bound.
        let small = limits.with_memory_bytes(Some(64));
        let refused = super::ljt::decide(&sequent, Logic::Intuitionistic, &small, |_| false);
        assert!(super::gives_way(&refused.map(Into::into)), "the memory");
        let named = decide_within(&sequent, &ljt, &small, |_| false);
        assert!(
            !matches!(&named, Ok(outcome) if matches!(outcome.verdict, Verdict::Valid(_))),
            "{named:?}"
        );
        let stopped = super::ljt::decide(&sequent, Logic::Intuitionistic, &limits, |_| true);
        assert!(!super::gives_way(&stopped.map(Into::into)), "the stop");
        let classical = super::ljt::decide(&sequent, Logic::Classical, &limits, |_| false);
        assert!(!super::gives_way(&classical.map(Into::into)), "the logic");
    }

    /// The reader takes one countermodel, of one kind, beside a "not
    /// valid" alone: a structure beside another verdict is refused by its
    /// key's name, and a structure beside a Kripke model at all.
    #[cfg(all(feature = "serde", feature = "sat"))]
    #[test]
    fn an_outcome_holds_one_countermodel_of_one_kind() {
        let limits = Limits::default();
        let read = |json: &str| {
            let mut document = serde_json::Deserializer::from_str(json);
            crate::wire::upgrade::<super::Outcome, _>(&mut document, &limits)
                .map(|_| ())
                .map_err(|error| error.to_string())
        };
        let decided = |text: &str, logic, method| {
            let sequent: Sequent = text.parse().unwrap();
            let options = Options::new(logic).with_method(Some(method));
            let outcome = decide_within(&sequent, &options, &limits, |_| false).unwrap();
            assert!(
                matches!(outcome.verdict, Verdict::NotValid(Some(_))),
                "{text}"
            );
            serde_json::to_string(&outcome).unwrap()
        };
        let structure = decided(
            "exists x. p(x) |- forall x. p(x)",
            Logic::Classical,
            Method::Grounding,
        );
        assert_eq!(read(&structure), Ok(()));
        let unknown = structure.replace(
            r#""verdict":"not_valid""#,
            r#""verdict":"unknown","reason":{"kind":"incomplete"}"#,
        );
        let refused = read(&unknown).unwrap_err();
        assert!(
            refused.contains("a structure beside a verdict other than not_valid"),
            "{refused}"
        );
        // The Kripke model, the last key of its outcome, beside the structure.
        let kripke = decided("|- a \\/ ~a", Logic::Intuitionistic, Method::Sat);
        let model = &kripke[kripke.find(r#","countermodel":"#).unwrap()..kripke.len() - 1];
        let both = format!("{}{model}}}", &structure[..structure.len() - 1]);
        let refused = read(&both).unwrap_err();
        assert!(
            refused.contains("an outcome holds one countermodel"),
            "{refused}"
        );
    }

    /// Every kind of ordinary outcome reads back through the wire and
    /// writes the same bytes: the embedding's three verdicts, its proof
    /// without a derivation, LJT and the SAT solver; an outcome below
    /// level 12 and one valid by a clausal proof are refused.
    #[cfg(feature = "serde")]
    #[test]
    fn outcomes_read_back() {
        use super::super::Image;
        let limits = Limits::default();
        let round = |outcome: &super::Outcome| {
            let json = serde_json::to_string(outcome).unwrap();
            let mut document = serde_json::Deserializer::from_str(&json);
            let read: super::Outcome = crate::wire::upgrade(&mut document, &limits)
                .unwrap_or_else(|e| panic!("{json}: {e}"));
            assert_eq!(serde_json::to_string(&read).unwrap(), json);
        };
        let classical = Options::new(Logic::Classical).with_method(Some(Method::Embedding));
        for text in ["|- a \\/ ~a", "a |- b"] {
            let sequent: Sequent = text.parse().unwrap();
            round(&decide_within(&sequent, &classical, &limits, |_| false).unwrap());
        }
        let sequent: Sequent = "~~a -> a".parse().unwrap();
        for method in [Method::Ljt, Method::Embedding] {
            let options = Options::new(Logic::Intuitionistic).with_method(Some(method));
            round(&decide_within(&sequent, &options, &limits, |_| false).unwrap());
        }
        let stopped = Options::new(Logic::Intuitionistic);
        let options = stopped.clone().with_method(Some(Method::Embedding));
        let unknown = decide_within(&sequent, &options, &limits, |_| true).unwrap();
        assert!(matches!(unknown.verdict, Verdict::Unknown(_)));
        round(&unknown);
        #[cfg(feature = "sat")]
        round(&decide_within(&sequent, &stopped, &limits, |_| false).unwrap());

        // The image's proof stands where its derivation is refused (by the
        // memory: the bound on a drawing bounds no derivation built).
        let peirce: Sequent = "((a -> b) -> a) -> a".parse().unwrap();
        let image: Image =
            super::super::translate(&peirce, Logic::Classical, Translation::Affine, &limits)
                .unwrap();
        let linear =
            search::prove(image.sequent(), image.mode(), &search::Options::default()).unwrap();
        let small = limits.with_memory_bytes(Some(64));
        let outcome = image.outcome(linear, &small, |_| false).unwrap();
        assert!(matches!(
            outcome.verdict,
            Verdict::Valid(super::Evidence::Image)
        ));
        round(&outcome);

        let refused = |json: &str| {
            let mut document = serde_json::Deserializer::from_str(json);
            crate::wire::upgrade::<super::Outcome, _>(&mut document, &limits).unwrap_err()
        };
        let old = r#"{"version":8,"verdict":"not_valid","logic":"classical","translation":"affine","engine":"focus","statistics":{}}"#;
        assert!(refused(old).to_string().contains("below level 12"));
        #[cfg(feature = "sat")]
        {
            let options = Options::new(Logic::Classical).with_method(Some(Method::Sat));
            let outcome = decide_within(&peirce, &options, &limits, |_| false).unwrap();
            let json = serde_json::to_string(&outcome).unwrap();
            assert!(refused(&json).to_string().contains("clausal proof"));
        }
    }

    /// By default the SAT solver decides a classical sequent and the
    /// embedding gives its evidence; where the embedding ends without it,
    /// here by the stop right after the solver's answer, the solver's
    /// clausal proof stands.
    #[cfg(feature = "sat")]
    #[test]
    fn the_classical_default_keeps_the_embedding_s_evidence() {
        use super::Evidence;
        let options = Options::new(Logic::Classical);
        let limits = Limits::default();
        let sequent: Sequent = "|- ((a -> b) -> a) -> a".parse().unwrap();
        let outcome = decide_within(&sequent, &options, &limits, |_| false).unwrap();
        assert!(matches!(
            outcome.verdict,
            Verdict::Valid(Evidence::Derivation(_))
        ));
        assert_eq!(outcome.method(), Some(Method::Embedding));
        let refuted: Sequent = "a |- b".parse().unwrap();
        let outcome = decide_within(&refuted, &options, &limits, |_| false).unwrap();
        assert!(matches!(outcome.verdict, Verdict::NotValid(_)));
        assert_eq!(outcome.method(), Some(Method::Embedding));

        let mut polls = 0_usize;
        let solved = super::super::sat::decide(&sequent, Logic::Classical, &limits, |_| {
            polls += 1;
            false
        });
        assert!(solved.is_ok());
        let mut asked = 0_usize;
        let outcome = decide_within(&sequent, &options, &limits, |_| {
            asked += 1;
            asked > polls
        })
        .unwrap();
        assert!(matches!(
            outcome.verdict,
            Verdict::Valid(Evidence::Clausal(_))
        ));
        assert_eq!(outcome.method(), Some(Method::Sat));
    }

    /// An image of more occurrences than the evidence's bound of work is
    /// refused as it is translated: the solver's answer stands, and the
    /// stop is asked no more often than by the solver alone, so no search
    /// of the image ran.
    #[cfg(feature = "sat")]
    #[test]
    fn a_large_image_gives_no_evidence_and_costs_no_search() {
        use super::{EVIDENCE_WORK, Evidence};
        use crate::ordinary::translate;
        // Each `↔` is two implications in the image, so it doubles per level.
        let chain = (1..17).fold("a0".to_owned(), |f, i| format!("({f} <-> a{i})"));
        let sequent: Sequent = format!("|- {chain} <-> {chain}").parse().unwrap();
        let limits = Limits::default();
        let image = translate(&sequent, Logic::Classical, Translation::Affine, &limits).unwrap();
        assert!(image.sequent().occurrences() > EVIDENCE_WORK);
        let mut polls = 0_usize;
        super::super::sat::decide(&sequent, Logic::Classical, &limits, |_| {
            polls += 1;
            false
        })
        .unwrap();
        let options = Options::new(Logic::Classical);
        let mut asked = 0_usize;
        let outcome = decide_within(&sequent, &options, &limits, |_| {
            asked += 1;
            false
        })
        .unwrap();
        assert!(matches!(
            outcome.verdict,
            Verdict::Valid(Evidence::Clausal(_))
        ));
        assert_eq!(outcome.method(), Some(Method::Sat));
        assert_eq!(asked, polls);
    }

    /// A first-order sequent is decided by the connection prover in
    /// classical logic and through the embedding in the others by
    /// default: valid with a checked derivation. Through the embedding it
    /// is else unknown, never not valid, since an unprovable image says
    /// nothing at first order.
    #[test]
    fn a_first_order_sequent_is_valid_or_unknown() {
        use crate::limits::Reason;
        use crate::ordinary::Evidence;
        let limits = Limits::default();
        let decide = |text: &str, logic: Logic| {
            let sequent: Sequent = text.parse().unwrap();
            let options = Options::new(logic);
            decide_within(&sequent, &options, &limits, |_| false).unwrap()
        };
        for &logic in Logic::ALL {
            let outcome = decide("forall x. p(x) |- exists y. p(y)", logic);
            let Verdict::Valid(Evidence::Derivation(derivation)) = &outcome.verdict else {
                panic!("{logic:?}: {:?}", outcome.verdict);
            };
            derivation.check(&limits, |_| false).unwrap();
            // The connection prover is classical logic's default there.
            let default = if logic == Logic::Classical {
                Method::Connection
            } else {
                Method::Embedding
            };
            assert_eq!(outcome.method(), Some(default));
            let sequent: Sequent = "p(a) |- p(b)".parse().unwrap();
            let options = Options::new(logic).with_method(Some(Method::Embedding));
            let refuted = decide_within(&sequent, &options, &limits, |_| false).unwrap();
            assert!(matches!(
                refuted.verdict,
                Verdict::Unknown(Reason::Incomplete)
            ));
            assert!(refuted.verdict.counterexample().is_none());
            #[cfg(feature = "serde")]
            {
                let json = serde_json::to_string(&refuted).unwrap();
                assert!(json.contains(r#""version":25"#), "{json}");
                assert!(json.contains(r#""reason":{"kind":"incomplete"}"#), "{json}");
                let mut document = serde_json::Deserializer::from_str(&json);
                let read: super::Outcome = crate::wire::upgrade(&mut document, &limits).unwrap();
                assert!(matches!(read.verdict, Verdict::Unknown(Reason::Incomplete)));
            }
        }
        // A sequent over a derivation's arena holds its eigenvariable, a
        // free parameter: read as a constant, apart from the proof's own.
        let valid = decide("forall x. p(x) |- forall y. p(y)", Logic::Intuitionistic);
        let Verdict::Valid(Evidence::Derivation(derivation)) = &valid.verdict else {
            panic!("valid");
        };
        for inference in derivation.inferences() {
            let sequent = Sequent::new(
                derivation.formulas().clone(),
                inference.left().to_vec(),
                inference.right().to_vec(),
            )
            .unwrap();
            for &logic in Logic::ALL {
                let options = Options::new(logic);
                let outcome = decide_within(&sequent, &options, &limits, |_| false).unwrap();
                assert!(matches!(outcome.verdict, Verdict::Valid(_)), "{sequent}");
            }
        }
        let parameter = Sequent::new(
            derivation.formulas().clone(),
            derivation.inferences()[0].left().to_vec(),
            derivation.inferences().last().unwrap().right().to_vec(),
        )
        .unwrap();
        let outcome = decide_within(
            &parameter,
            &Options::new(Logic::Intuitionistic),
            &limits,
            |_| false,
        )
        .unwrap();
        assert!(
            matches!(outcome.verdict, Verdict::Unknown(_)),
            "{parameter}"
        );
        // An open witness of a session's arena is a parameter too, but no
        // derivation names it as a quantifier's term: a proof that takes
        // it there leaves the sequent unknown.
        #[cfg(feature = "interactive")]
        {
            use crate::ordinary::{Interactive, Rule, Side, Step};
            let text = "forall x. (p(x) /\\ ~q(x)), forall y. (p(y) -> q(y)) |- false";
            for &logic in Logic::ALL {
                let mut state = Interactive::new(&text.parse().unwrap(), logic).unwrap();
                let goal = state.goals().next().unwrap();
                let step = Step::new(Side::Left, 0, Rule::ForallLeft);
                let [opened] = state.apply(goal, &step).unwrap()[..] else {
                    panic!("one goal");
                };
                let (left, right) = state.goal(opened).unwrap();
                let sequent =
                    Sequent::new(state.formulas().clone(), left.to_vec(), right.to_vec()).unwrap();
                let options = Options::new(logic);
                let outcome = decide_within(&sequent, &options, &limits, |_| false).unwrap();
                assert!(
                    matches!(
                        outcome.verdict,
                        Verdict::Valid(_) | Verdict::Unknown(Reason::Incomplete)
                    ),
                    "{sequent}: {:?}",
                    outcome.verdict
                );
            }
        }
        // The drinker's sequent needs its witness twice, which the
        // classical image cannot copy and the connection prover can.
        let text = "|- exists x. (p(x) -> forall y. p(y))";
        let drinker: Sequent = text.parse().unwrap();
        let options = Options::new(Logic::Classical).with_method(Some(Method::Embedding));
        let embedded = decide_within(&drinker, &options, &limits, |_| false).unwrap();
        assert!(
            matches!(embedded.verdict, Verdict::Unknown(_)),
            "{:?}",
            embedded.verdict
        );
        let connected = decide(text, Logic::Classical);
        assert!(matches!(connected.verdict, Verdict::Valid(_)));
        assert_eq!(connected.method(), Some(Method::Connection));
    }

    /// The default gives the model search its turn before the long
    /// attempts. Under a stop that stands for a caller's clock, firing long
    /// before the provers' own bounds, a sequent with a finite countermodel
    /// and no proof is refuted: in classical logic after the connection
    /// prover's first attempt, in intuitionistic logic (the manual's Kripke
    /// example, in grounding's classes and valid classically) after the
    /// embedding's.
    #[cfg(feature = "sat")]
    #[test]
    fn the_model_search_has_its_turn_before_the_long_attempts() {
        let limits = Limits::default();
        let clock = 4 * super::FIRST_CONNECTION_WORK
            .max(super::first_embedding_work(Logic::Intuitionistic));
        for (text, logic, worlds) in [
            (
                "forall x y z. (r(x, y) /\\ r(y, z) -> r(x, z)), forall x. exists y. r(x, y) |- exists x. r(x, x) /\\ q",
                Logic::Classical,
                0,
            ),
            (
                "~(forall x. p(x)) |- exists x. ~p(x)",
                Logic::Intuitionistic,
                2,
            ),
        ] {
            let sequent: Sequent = text.parse().unwrap();
            let options = Options::new(logic)
                .with_path_length(None)
                .with_embedding(search::Options::default().with_copies(None));
            // The embedding's search recurses as deep as the limits let it.
            let outcome = std::thread::scope(|scope| {
                std::thread::Builder::new()
                    .stack_size(limits.stack_bytes())
                    .spawn_scoped(scope, || {
                        let mut done = 0_u64;
                        decide_within(&sequent, &options, &limits, |p| {
                            done = done.saturating_add(p.work);
                            done > clock
                        })
                    })
                    .unwrap()
                    .join()
                    .unwrap()
            })
            .unwrap();
            assert!(
                matches!(outcome.verdict, Verdict::NotValid(_)),
                "{text}: {:?}",
                outcome.verdict
            );
            assert_eq!(outcome.method(), Some(Method::Models), "{text}");
            let found = outcome
                .verdict
                .counterexample()
                .and_then(super::Counterexample::kripke_structure)
                .map_or(0, |k| k.model.worlds.len());
            assert_eq!(found, worlds, "{text}");
        }
    }

    /// A budget of the embedding's bounds its search alone: each classical
    /// negation is an inference of LK and nothing in the affine image, so
    /// the derivation read back has far more inferences than the image's
    /// search does units of work, and a check held to the search's budget
    /// refused a proof the search had found.
    #[test]
    fn a_budget_bounds_the_embedding_s_search_alone() {
        use crate::{Error, Refusal};
        let text = format!("a |- {}a", "~".repeat(400));
        let sequent: Sequent = text.parse().unwrap();
        let (search, limits) = (search::Options::default(), Limits::default());
        let mut stop = |_| false;
        let both = |limits: &Limits, searched: &Limits, stop: &mut dyn FnMut(_) -> bool| {
            let translation = Translation::Affine;
            super::embedded(
                &sequent,
                Logic::Classical,
                translation,
                &search,
                (limits, searched),
                stop,
            )
        };
        let whole = both(&limits, &limits, &mut stop).unwrap();
        let Search::Embedding { linear, .. } = &whole.search else {
            panic!("the embedding's outcome");
        };
        let Verdict::Valid(super::Evidence::Derivation(derivation)) = &whole.verdict else {
            panic!("valid: {:?}", whole.verdict);
        };
        let (work, inferences) = (linear.statistics.work, derivation.inferences().len() as u64);
        assert!(work < inferences, "{work} units, {inferences} inferences");
        let budget = limits.with_work(Some(work));
        let alone = both(&limits, &budget, &mut stop).unwrap();
        assert!(
            matches!(alone.verdict, Verdict::Valid(_)),
            "{:?}",
            alone.verdict
        );
        let held = both(&budget, &budget, &mut stop);
        assert!(
            matches!(held, Err(Error::Refused(Refusal::Work { .. }))),
            "{held:?}"
        );
    }

    /// The default's connection prover searches within its bound, the
    /// default's own or the caller's lower one, and the default gives way
    /// past it: on a sequent with no proof and no finite model the outcome
    /// is the embedding's, not the prover's.
    #[test]
    fn the_default_s_prover_gives_way_past_its_bound() {
        let sequent: Sequent = "forall x. ~r(x, x), forall x y z. (r(x, y) /\\ r(y, z) -> r(x, z)), forall x. exists y. r(x, y) |-"
            .parse()
            .unwrap();
        let limits = Limits::default().with_work(Some(1 << 12));
        let options = Options::new(Logic::Classical);
        let connected =
            super::connected_by_default(&sequent, &options, &limits, &mut |_| false).unwrap();
        assert!(matches!(
            connected.verdict,
            Verdict::Unknown(crate::limits::Reason::WorkLimit { limit: 4096 })
        ));
        let decided = decide_within(&sequent, &options, &limits, |_| false).unwrap();
        assert!(
            !matches!(decided.search, Search::Connection(_)),
            "{:?}",
            decided.search
        );
        // Without a bound of the caller's the default's own applies; a
        // lower one of the caller's stays.
        let unbounded = Limits::default().with_work(None);
        assert_eq!(
            super::connection_limits(&unbounded).work,
            Some(super::CONNECTION_WORK)
        );
        assert_eq!(super::connection_limits(&limits).work, Some(1 << 12));
    }
}
