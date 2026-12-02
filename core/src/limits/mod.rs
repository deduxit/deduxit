// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The resources a call may use, what a long call tells its stop, why a
//! call was refused without an answer, and why a search gave up without
//! deciding.
//!
//! Every long call of the crate takes a [`Limits`] and a stop. The stop is
//! a closure `FnMut(Progress) -> bool`. The call asks it after a bounded
//! amount of work, and ends when it returns `true`; `|_| false` never
//! stops. The crate reads no clock. A front end with a deadline reads its
//! own clock in the stop, as often as the work done ([`Progress::work`])
//! says it should. A call that a bound or the stop ends answers with a
//! [`Refusal`], which is never a verdict on its input.
//!
//! An engine, the crate's own or one written outside it, counts its work
//! through a [`Meter`], which asks the stop and refuses past
//! [`Limits::work`], and builds its other refusals with [`Refusal`]'s
//! constructors. A search that ends without deciding gives a [`Reason`].
//!
//! The long calls, the fields of [`Limits`] that bound each, and how often
//! each asks its stop:
//!
//! | call | bound by | asks the stop |
//! |---|---|---|
//! | `Sequent::parse_within`, `lltp::read`, `mist::read`, `ordinary::Sequent::parse_within`, `ordinary::read_tptp`, `modal::Sequent::parse_within`, `lambda::Term::parse`, `wire::upgrade`, `wire::Within` | `occurrences` | never: linear in the input |
//! | `Forest::within`, `Interactive::within`, `ordinary::translate` | `occurrences` | never: linear in the bound |
//! | `linear::prove_within`, `linear::prove_goal` | `memory_bytes`, `recursion_depth`, `occurrences`, `work` (the search's and the check's) | at every node an engine searches, and in its long passes |
//! | `linear::search::batch::run`, `linear::search::batch::prove` | each search's limits, the batch's memory shared out | through each problem's work, and `Results::cancel` |
//! | `Proof::check_within` | `memory_bytes`, `work` | every 4 096 nodes or 65 536 units of work |
//! | `linear::cut::step`, `linear::cut::eliminate` | `cut::Options::steps` and `nodes`; `memory_bytes` and `work` for each check, `memory_bytes` for a step's specialized erasure and the proof it makes | between steps, as each check does, and every 4 096 places a specialized erasure makes |
//! | `Proof::derivation_size`, `Proof::derivation_within`, `Interactive::derivation_within` | `derivation_bytes`, `memory_bytes` | as the check, then at every inference built |
//! | `Interactive::close`, `close_with`, `close_all`, `proof` | the search's and the derivation's | as the search and the derivation |
//! | `ProofStructure::is_correct` | none: its memory is linear in the structure | at every round of the criterion |
//! | `ProofStructure::from_proof`, `ProofStructure::sequentialize` | `memory_bytes` | at every node, at every stage |
//! | `ordinary::Image::read_back`, `ordinary::Derivation::check` | `memory_bytes`; `work` inferences checked | at every inference |
//! | `ordinary::decide` | all of the above it runs | as each step |
//! | `ordinary::Interactive::within` | `occurrences` | never: linear in the bound |
//! | `ordinary::Interactive::apply` | `derivation_bytes` of the start, for the run of structural rules an axiom or a shared rule makes, by an estimate before it is made | never: within the bound |
//! | `ordinary::Interactive::close`, `hint` | as `ordinary::decide`; `derivation_bytes` for the graft | as `ordinary::decide` |
//! | `ordinary::Interactive::derivation_within`, `finished` | `derivation_bytes` by an estimate before anything is built; `work` for the check | before building, then as the check |
//! | `export::{latex, typst, svg, rocq}::write`, `Derivation::write_text`, `write_steps` | none: a linear derivation was made within `derivation_bytes`, and an ordinary one's drawing is estimated by `ordinary::Derivation::drawn_bytes` | at every inference written |
//! | `export::rocq::{write_labelled, write_modal_outcome, write_modal_countermodel}` | `derivation_bytes` for the text; the check's `work` and `memory_bytes` | at every node or world written |
//! | `export::{latex, typst, svg}::sequent` | `derivation_bytes`, by an estimate before anything is laid out | never: linear in the estimate |
//! | `export::svg::net` | `derivation_bytes` | as the criterion |
//! | `export::{png, pdf}::from_svg` | `memory_bytes`, the pixel bound of the options | never: refused before the render starts |
//! | `ordinary::ljt::decide` | `work` (a sequent expanded), `memory_bytes`; both again for the check | every 256 sequents expanded, sooner where they are large, and once per inference of the translation |
//! | `ordinary::sat::decide` | `work` (a conflict or a call of the solver; again for the check), `memory_bytes` | at every decision and call of the solver and every 256 pairs of the worlds' scan; in classical logic every 4 096 formulas encoded, clauses given or units of the clausal proof's check |
//! | `ordinary::connection::decide` | `occurrences`, `terms`, `work` (a step), `memory_bytes`; the search options' path length | every 1 024 steps, and in the matrix's build and the read-back |
//! | `ordinary::grounding::decide`, `ordinary::models::decide` | `occurrences`, `memory_bytes`, the solver's `work`; the model search the search options' model size and worlds | every 4 096 steps, then as the solver and the structure's check |
//! | `ordinary::resolution::decide` | the options' clauses and steps, `memory_bytes`; `work` for the check | once per clause given or step of DPLL |
//! | `ordinary::resolution::first_order::resolve` | the options' bounds, `terms`, `memory_bytes`; `work` for the check | once per inference, and every 4 096 places paramodulation walks |
//! | `ordinary::resolution::check_proof` | `occurrences`, `memory_bytes`, `work` | every 4 096 units of the check |
//! | `ordinary::herbrand::herbrand` | the options' depth, `form_occurrences`, `terms`, `occurrences`, `memory_bytes`, `work` | every 1 024 terms or instances, at every step of the read-back, and as the solver |
//! | `ordinary::normal::rewrite` | `form_occurrences`, `work` (a node a pass reaches), `memory_bytes` | once per step |
//! | `ordinary::normal::normalize` | `form_occurrences`, `work` (a node a pass reaches), `memory_bytes`; each claim's decision `work` whole | once per step, and before each claim |
//! | `ordinary::truth_table` | `table_atoms`, `memory_bytes`, `work` (a row) | once per row |
//! | `ordinary::decide_within` with `Method::Tableau` | `work` (a step), `memory_bytes`, `derivation_bytes` for the derivation | once per step and per branch closed |
//! | `modal::decide_within` | `work`, `memory_bytes`; `derivation_bytes` for the derivation | every 256 units of the search, every 4 096 members of the derivation built |
//! | `kripke::Model::frame_fault`, `kripke::Model::truth`, `modal::Countermodel::check`, `modal::Outcome::check` | `work`; for the truths `memory_bytes` and a bound on the model's cells, before anything is built | every 4 096 units |
//! | `lambda::Term::check` | `work`, `memory_bytes` | every 1 024 units |
//! | `lambda::Term::reduce`, `lambda::Term::principal_type` | the options' steps, `work` (a node made or a step of unification), `memory_bytes` | every 4 096 units, and as the check of each term made |
//! | `lambda::inhabit` | as `ordinary::decide`; `work` and `memory_bytes` for the term's check | as `ordinary::decide`, then as the term's check |
//! | `lambda::enumerate` | the options' depth, `work`, `memory_bytes` | every 1 024 units |
//! | a rule file read through `wire::upgrade`, `rules::Interactive::within` | `occurrences`, `memory_bytes` for the compiled rules | never: linear in the input |
//! | `rules::Derivation::check`, `rules::Interactive::finished` | `work`, `memory_bytes` | at every node and every 4 096 units |
//! | `rules::Derivation::natural` | `work` (a node), `memory_bytes` | every 1 024 nodes |
//! | `rules::Interactive::close`, `hint` | as `ordinary::decide` and `rules::Derivation::natural`; the session's limits for each step | as those |
//! | `protocol::run`, `protocol::check` | the settings' limits that the operation reads | as the operation's call |
//! | `workspace::Workspace::run`, `workspace::Workspace::compute` | `workspace.records`, each node's own limits | as each operation |
//! | `workspace::Workspace::edit`, `read_trusted` | `workspace`: nodes, bytes, log and records | never: no search |

#[cfg(doc)]
use crate::linear::search;
#[cfg(doc)]
use crate::ordinary;

#[cfg(feature = "serialize")]
use serde::{Deserialize, Serialize};

/// [`Progress`] and [`Phase`], what a long call tells its stop.
pub(crate) mod progress;
/// [`Reason`], why a search stopped without deciding.
pub(crate) mod reason;
/// [`Refusal`], why a call was given up without an answer.
pub(crate) mod refusal;
/// [`Limits`], the resources a call may use.
pub(crate) mod resources;

pub(crate) use progress::{Phase, Progress};
pub(crate) use reason::Reason;
pub(crate) use refusal::Refusal;
pub(crate) use resources::Limits;

/// The bounds of a workspace: how much of each thing it holds at once.
/// `None` in a field means no bound.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serialize",
    derive(Serialize, Deserialize),
    serde(default, deny_unknown_fields)
)]
pub struct WorkspaceLimits {
    /// The most nodes alive.
    #[cfg_attr(feature = "serialize", serde(with = "crate::serialize::exact"))]
    pub nodes: Option<u64>,
    /// The most records of runs kept; the oldest that no node shows and no
    /// edit names give way first.
    #[cfg_attr(feature = "serialize", serde(with = "crate::serialize::exact"))]
    pub records: Option<u64>,
    /// The most edits that undo can take back; the oldest is forgotten
    /// past it, and a document past it is refused.
    #[cfg_attr(feature = "serialize", serde(with = "crate::serialize::exact"))]
    pub log: Option<u64>,
    /// The most bytes of the values held, as their JSON's length.
    #[cfg_attr(feature = "serialize", serde(with = "crate::serialize::exact"))]
    pub bytes: Option<u64>,
}

impl WorkspaceLimits {
    /// The default bound on nodes.
    pub const DEFAULT_NODES: u64 = 1024;
    /// The default bound on records.
    pub const DEFAULT_RECORDS: u64 = 4096;
    /// The default bound on the edits undo keeps.
    pub const DEFAULT_LOG: u64 = 256;
    /// The default bound on the values' bytes: 64 mebibytes.
    pub const DEFAULT_BYTES: u64 = 64 << 20;

    /// No bound.
    pub const UNBOUNDED: Self = Self {
        nodes: None,
        records: None,
        log: None,
        bytes: None,
    };

    /// Returns the bounds with another bound on nodes.
    #[must_use]
    pub const fn with_nodes(mut self, nodes: Option<u64>) -> Self {
        self.nodes = nodes;
        self
    }

    /// Returns the bounds with another bound on records.
    #[must_use]
    pub const fn with_records(mut self, records: Option<u64>) -> Self {
        self.records = records;
        self
    }

    /// Returns the bounds with another bound on the edits kept.
    #[must_use]
    pub const fn with_log(mut self, log: Option<u64>) -> Self {
        self.log = log;
        self
    }

    /// Returns the bounds with another bound on bytes.
    #[must_use]
    pub const fn with_bytes(mut self, bytes: Option<u64>) -> Self {
        self.bytes = bytes;
        self
    }
}

impl Default for WorkspaceLimits {
    /// Returns the default bounds, each a named constant.
    fn default() -> Self {
        Self {
            nodes: Some(Self::DEFAULT_NODES),
            records: Some(Self::DEFAULT_RECORDS),
            log: Some(Self::DEFAULT_LOG),
            bytes: Some(Self::DEFAULT_BYTES),
        }
    }
}

/// What a [`Refusal::Workspace`] counts.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serialize",
    derive(Serialize),
    serde(rename_all = "snake_case")
)]
pub enum Held {
    /// Nodes alive.
    Nodes,
    /// Records of runs kept.
    Records,
    /// Edits in the log, of a document read.
    Log,
    /// Bytes of the values held.
    Bytes,
}

impl Held {
    /// Returns the settings key of its bound.
    pub const fn setting(self) -> &'static str {
        match self {
            Self::Nodes => "limits.workspace.nodes",
            Self::Records => "limits.workspace.records",
            Self::Log => "limits.workspace.log",
            Self::Bytes => "limits.workspace.bytes",
        }
    }

    /// Returns its name in the plural, for a message.
    const fn plural(self) -> &'static str {
        match self {
            Self::Nodes => "nodes",
            Self::Records => "records",
            Self::Log => "edits",
            Self::Bytes => "bytes",
        }
    }
}

/// What a count of [`Refusal::Index`] counts: the spaces whose indices
/// have a fixed width.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serialize",
    derive(Serialize),
    serde(rename_all = "snake_case")
)]
pub enum Space {
    /// The atoms of a sequent.
    Atom,
    /// The terms of a sequent's arena.
    Term,
    /// The nodes of a proof.
    Node,
    /// The occurrences of a forest.
    Occurrence,
    /// The members of a sequent of a proof, a derivation or a session.
    Member,
    /// The vertices of a proof structure.
    Vertex,
    /// The inferences of a derivation.
    Inference,
    /// The formulas of an ordinary arena.
    Formula,
    /// The symbols of a sequent's first-order tables.
    Symbol,
    /// The worlds of a Kripke model.
    World,
    /// The scopes of a derivation in a calculus given as data.
    Scope,
}

impl Space {
    /// Returns the noun that names one member of the space.
    pub(crate) const fn singular(self) -> &'static str {
        match self {
            Self::Atom => "atom",
            Self::Term => "term",
            Self::Node => "node",
            Self::Occurrence => "occurrence",
            Self::Member => "member",
            Self::Vertex => "vertex",
            Self::Inference => "inference",
            Self::Formula => "formula",
            Self::Symbol => "symbol",
            Self::World => "world",
            Self::Scope => "scope",
        }
    }

    /// Returns the plural noun that counts members of the space.
    pub const fn plural(self) -> &'static str {
        match self {
            Self::Atom => "atoms",
            Self::Term => "terms",
            Self::Node => "nodes",
            Self::Occurrence => "occurrences",
            Self::Member => "members",
            Self::Vertex => "vertices",
            Self::Inference => "inferences",
            Self::Formula => "formulas",
            Self::Symbol => "symbols",
            Self::World => "worlds",
            Self::Scope => "scopes",
        }
    }
}

/// Which bound of cut elimination a [`Refusal::Elimination`] reached.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serialize",
    derive(Serialize),
    serde(rename_all = "snake_case")
)]
pub enum Bound {
    /// The number of steps.
    Steps,
    /// The nodes of a proof a step makes.
    Nodes,
    /// The vertices of a proof net a step makes.
    Vertices,
}

/// A call's count of its work, held to [`Limits::work`], which asks the
/// call's stop every so many units: what an engine runs its loops through.
///
/// It is for engines, the crate's own and one written outside it. Each
/// [`tick`](Self::tick) counts units of work. Past the bound it refuses
/// with [`Refusal::Work`]. Once `every` units have passed since the stop
/// was last asked, it asks it, with a [`Progress`] of the units done since
/// then and in all, and refuses with [`Refusal::Stopped`] when the stop
/// ends the call. A front end does not need one: it gives a call its stop
/// and reads the refusal the call returns.
///
/// # Examples
///
/// ```
/// use deduxit::limits::Meter;
/// use deduxit::{Limits, Phase, Refusal};
///
/// let limits = Limits::default().with_work(Some(10_000));
/// let mut meter = Meter::new(Phase::Search, limits.work, 1024);
/// let mut asked = 0;
/// let refused = (0..20_000).try_for_each(|_| {
///     meter.tick(1, |_| {
///         asked += 1;
///         false
///     })
/// });
/// assert_eq!(refused, Err(Refusal::work(10_000)));
/// assert_eq!(meter.done(), 10_001);
/// assert_eq!(asked, 9);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Meter {
    /// What the call is doing, which the progress and the stop's refusal
    /// name.
    phase: Phase,
    /// The bound, or `u64::MAX` for none, which a saturating count never
    /// passes.
    limit: u64,
    /// The units between two asks of the stop.
    every: u64,
    /// The units done, saturating.
    done: u64,
    /// The units done when the stop was last asked.
    asked: u64,
    /// The units done at which the stop is asked next.
    next: u64,
}

impl Meter {
    /// Returns a meter of a call in `phase` with no work done, held to
    /// `limit` units ([`Limits::work`]; `None` for no bound), which asks
    /// the stop once `every` units have passed since it last asked, the
    /// first time after `every` units.
    pub const fn new(phase: Phase, limit: Option<u64>, every: u64) -> Self {
        Self {
            phase,
            limit: match limit {
                Some(limit) => limit,
                None => u64::MAX,
            },
            every,
            done: 0,
            asked: 0,
            next: every,
        }
    }

    /// Returns the meter asking the stop at its first tick too, so that a
    /// stop that has already fired ends the call before it has done
    /// `every` units.
    #[must_use]
    pub const fn asking_at_once(mut self) -> Self {
        self.next = 0;
        self
    }

    /// Counts `units` of work, and asks `stop` where an ask is due.
    ///
    /// # Errors
    ///
    /// [`Refusal::Work`] past the bound, before the stop is asked, and else
    /// [`Refusal::Stopped`] when `stop` returns `true`.
    #[inline(always)]
    pub fn tick(&mut self, units: u64, stop: impl FnMut(Progress) -> bool) -> Result<(), Refusal> {
        self.done = self.done.saturating_add(units);
        if self.done > self.limit {
            return Err(Refusal::work(self.limit));
        }
        if self.done >= self.next {
            return self.ask(stop);
        }
        Ok(())
    }

    /// Asks `stop` now, whatever the units since it was last asked. The
    /// next ask is due `every` units from now.
    ///
    /// # Errors
    ///
    /// [`Refusal::Stopped`] when `stop` returns `true`.
    pub fn ask(&mut self, mut stop: impl FnMut(Progress) -> bool) -> Result<(), Refusal> {
        // `asked` is a value `done` had, and `done` only grows.
        let progress = Progress::new(self.phase, self.done - self.asked, self.done);
        self.asked = self.done;
        self.next = self.done.saturating_add(self.every);
        if stop(progress) {
            Err(Refusal::stopped(self.phase))
        } else {
            Ok(())
        }
    }

    /// Returns the units done, saturating.
    pub const fn done(&self) -> u64 {
        self.done
    }
}

/// A number of bytes, printed in the largest binary unit that divides it
/// exactly: `1 GiB`, `512 MiB`, `1500 B`.
struct Bytes(u64);

impl std::fmt::Display for Bytes {
    /// Writes the number with its unit.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let units = [(30, "GiB"), (20, "MiB"), (10, "KiB")];
        match units
            .into_iter()
            .find(|&(shift, _)| self.0 != 0 && self.0.is_multiple_of(1 << shift))
        {
            Some((shift, unit)) => write!(f, "{} {unit}", self.0 >> shift),
            None => write!(f, "{} B", self.0),
        }
    }
}

/// Turns a stop into the plain condition that a loop asks once per unit
/// of work in `phase`. Each call tells the stop one unit and the units
/// done.
pub(crate) fn counting(
    mut stop: impl FnMut(Progress) -> bool,
    phase: Phase,
) -> impl FnMut() -> bool {
    let mut done = 0u64;
    move || {
        done = done.saturating_add(1);
        stop(Progress::new(phase, 1, done))
    }
}

#[cfg(test)]
mod tests {
    use super::{Meter, Phase, Progress, Refusal};

    /// A meter tells the stop the units since its last ask and in all,
    /// asks at once where asked to, and refuses with the stop's phase.
    #[test]
    fn a_meter_asks_with_the_units_since_its_last_ask() {
        let mut seen = Vec::new();
        let mut meter = Meter::new(Phase::Check, None, 10).asking_at_once();
        for units in [3, 4, 9, 2, 1] {
            meter
                .tick(units, |p: Progress| {
                    seen.push((p.work, p.done));
                    false
                })
                .unwrap();
        }
        assert_eq!(seen, [(3, 3), (13, 16)]);
        assert_eq!(meter.ask(|_| true), Err(Refusal::stopped(Phase::Check)));
        assert_eq!(meter.done(), 19);
    }
}
