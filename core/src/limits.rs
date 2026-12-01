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
//! | `search::prove_within`, `search::prove_goal` | `memory_bytes`, `recursion_depth`, `occurrences`, `work` (the search's and the check's) | at every node an engine searches, and in its long passes |
//! | `search::batch::run`, `search::batch::prove` | each search's limits, the batch's memory shared out | through each problem's work, and `Results::cancel` |
//! | `Proof::check_within` | `memory_bytes`, `work` | every 4 096 nodes or 65 536 units of work |
//! | `proofs::cut::step`, `proofs::cut::eliminate` | `cut::Options::steps` and `nodes`; `memory_bytes` and `work` for each check, `memory_bytes` for a step's specialized erasure and the proof it makes | between steps, as each check does, and every 4 096 places a specialized erasure makes |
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

use crate::errors::counted;
#[cfg(doc)]
use crate::linear::search;
#[cfg(doc)]
use crate::ordinary;
use std::fmt::{self, Display, Formatter};

#[cfg(feature = "serialize")]
use serde::{Deserialize, Serialize};

/// The resources a call may use, which the library enforces. `None` in an
/// optional field means no bound. The defaults are the named constants.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serialize",
    derive(Serialize, Deserialize),
    serde(default, deny_unknown_fields)
)]
pub struct Limits {
    /// The most bytes a call holds at once: a search's growing structures,
    /// a check's pass, a derivation's making, a render's estimate.
    ///
    /// A search counts its input too, the sequent and its forest. Other
    /// calls do not: there the input is bounded by
    /// [`occurrences`](Self::occurrences). The proof returned, the threads'
    /// stacks and the allocator's own overhead are never counted.
    #[cfg_attr(feature = "serialize", serde(with = "crate::serialize::exact"))]
    pub memory_bytes: Option<u64>,
    /// The most subformula occurrences a sequent may unfold to, on every
    /// reader and wherever a forest is built. The text readers also refuse
    /// a text nested deeper than the bound (more `(` or `~` open at once),
    /// as if it had that many occurrences.
    #[cfg_attr(feature = "serialize", serde(with = "crate::serialize::exact"))]
    pub occurrences: Option<u64>,
    /// The most first-order terms a sequent's atoms may unfold to
    /// ([`Sequent::fo_size`](crate::linear::Sequent::fo_size)), and the most
    /// entries a proof's instance table may hold, on every reader. A short
    /// document of shared terms can name an atom of exponential length.
    #[cfg_attr(feature = "serialize", serde(with = "crate::serialize::exact"))]
    pub terms: Option<u64>,
    /// The most bytes the drawing of a derivation, a net or a sequent may
    /// be estimated at. Past it a linear derivation is not made and
    /// nothing is drawn; a derivation of LK or LJ is made within
    /// `memory_bytes` whatever its drawing's size.
    #[cfg_attr(feature = "serialize", serde(with = "crate::serialize::exact"))]
    pub derivation_bytes: Option<u64>,
    /// The most units of work a call may do. The unit depends on the
    /// call:
    /// - the proof checker counts a node, or an entry of a sequent its
    ///   rules handle;
    /// - the ordinary checker counts an inference;
    /// - a search counts its engine's unit, which each
    ///   [`Engine`](crate::linear::search::Engine) variant names. Where
    ///   another engine takes a goal over at an engine's limit, the units of
    ///   both count together.
    ///
    /// A search past the bound is unknown with `Reason::WorkLimit`, and so
    /// is a search whose proof's check passes it. A check alone refuses
    /// with `Error::Check(CheckError::Refused)`.
    #[cfg_attr(feature = "serialize", serde(with = "crate::serialize::exact"))]
    pub work: Option<u64>,
    /// The most atoms a truth table may have: its rows double with each.
    /// [`DEFAULT_TABLE_ATOMS`](Self::DEFAULT_TABLE_ATOMS) by default.
    pub table_atoms: Option<u32>,
    /// The most subformula occurrences a normal form may unfold to, and
    /// each sequent on the way to it (`deduxit::ordinary::normal`):
    /// distribution can make a formula exponentially longer.
    /// [`DEFAULT_FORM_OCCURRENCES`](Self::DEFAULT_FORM_OCCURRENCES) by
    /// default.
    #[cfg_attr(feature = "serialize", serde(with = "crate::serialize::exact"))]
    pub form_occurrences: Option<u64>,
    /// The deepest recursion on any one stack. Every thread the library
    /// starts is sized for it ([`stack_bytes`](Self::stack_bytes)).
    ///
    /// The focused engine takes a level per asynchronous phase, per stable
    /// sequent and per focus. A chain of `⅋`, `⊥` and `?` rules, or of
    /// forced splits, takes none. So a formula copied `k` times on a
    /// branch takes `k` focus levels. The additive path takes a level per
    /// pair.
    pub recursion_depth: u32,
    /// The bounds of a workspace of linked values
    /// (`deduxit::workspace`), each refused at its edge.
    pub workspace: WorkspaceLimits,
}

impl Limits {
    /// The default memory bound: one gibibyte.
    pub const DEFAULT_MEMORY_BYTES: u64 = 1 << 30;
    /// The default bound on occurrences: fifty million, above the largest
    /// problem of the LLTP library (27.8 million). A forest takes about
    /// 25 bytes an occurrence.
    pub const DEFAULT_OCCURRENCES: u64 = 50_000_000;
    /// The default bound on first-order terms: as many as occurrences, so
    /// that a sequent's terms take no more room than its forest.
    pub const DEFAULT_TERMS: u64 = 50_000_000;
    /// The default bound on a derivation's estimated size: 64 mebibytes.
    pub const DEFAULT_DERIVATION_BYTES: u64 = 64 << 20;
    /// The default bound on a truth table's atoms: ten, so 1024 rows, about
    /// as many as a reader scans; a table that large is refused unless the
    /// bound is raised.
    pub const DEFAULT_TABLE_ATOMS: u32 = 10;
    /// The default bound on a normal form's occurrences: ten thousand,
    /// some pages of text, which every step of the rewriting is shown
    /// with; a larger form is refused unless the bound is raised.
    pub const DEFAULT_FORM_OCCURRENCES: u64 = 10_000;
    /// The default recursion depth: 2048 levels, which fit a main
    /// thread's stack of 8 MiB in an optimized build.
    pub const DEFAULT_RECURSION_DEPTH: u32 = 2048;

    /// No bound but the default recursion depth, which every stack needs.
    pub const UNBOUNDED: Self = Self {
        memory_bytes: None,
        occurrences: None,
        terms: None,
        derivation_bytes: None,
        work: None,
        table_atoms: None,
        form_occurrences: None,
        recursion_depth: Self::DEFAULT_RECURSION_DEPTH,
        workspace: WorkspaceLimits::UNBOUNDED,
    };

    /// The stack one level of the search's recursion may take: twice the
    /// most it was measured to take on x86-64. The deepest was a Mix of
    /// pairs whose parts are recursed into (6.5 KiB unoptimized, 1.4 KiB
    /// optimized), against a chain of tensors whose splits are searched
    /// (5.8 KiB, 1.2 KiB) and nested `&` (1.4 KiB, 0.4 KiB).
    const PER_LEVEL: usize = if cfg!(debug_assertions) { 13312 } else { 3072 };

    /// What a thread needs besides the recursion: the frames of its caller,
    /// the search's set-up and the check of its proof.
    const RESERVE: usize = 1 << 20;

    /// Returns the stack a thread needs to recurse to
    /// [`recursion_depth`](Self::recursion_depth), at least a main
    /// thread's 8 MiB.
    #[must_use]
    pub const fn stack_bytes(&self) -> usize {
        let needed = (self.recursion_depth as usize)
            .saturating_mul(Self::PER_LEVEL)
            .saturating_add(Self::RESERVE);
        if needed > 8 << 20 { needed } else { 8 << 20 }
    }

    /// Returns the deepest recursion a stack of `bytes` holds. It is the
    /// inverse of [`stack_bytes`](Self::stack_bytes) above its floor of
    /// 8 MiB.
    #[must_use]
    pub const fn recursion_depth_for_stack(bytes: usize) -> u32 {
        let levels = bytes.saturating_sub(Self::RESERVE) / Self::PER_LEVEL;
        if levels > u32::MAX as usize {
            u32::MAX
        } else {
            levels as u32
        }
    }

    /// Returns the limits with another memory bound.
    #[must_use]
    pub const fn with_memory_bytes(mut self, memory_bytes: Option<u64>) -> Self {
        self.memory_bytes = memory_bytes;
        self
    }

    /// Returns the limits with another bound on occurrences.
    #[must_use]
    pub const fn with_occurrences(mut self, occurrences: Option<u64>) -> Self {
        self.occurrences = occurrences;
        self
    }

    /// Returns the limits with another bound on first-order terms.
    #[must_use]
    pub const fn with_terms(mut self, terms: Option<u64>) -> Self {
        self.terms = terms;
        self
    }

    /// Returns the limits with another bound on a derivation's size.
    #[must_use]
    pub const fn with_derivation_bytes(mut self, derivation_bytes: Option<u64>) -> Self {
        self.derivation_bytes = derivation_bytes;
        self
    }

    /// Returns the limits with another bound on a search's work.
    #[must_use]
    pub const fn with_work(mut self, work: Option<u64>) -> Self {
        self.work = work;
        self
    }

    /// Returns the limits with another bound on a truth table's atoms.
    #[must_use]
    pub const fn with_table_atoms(mut self, table_atoms: Option<u32>) -> Self {
        self.table_atoms = table_atoms;
        self
    }

    /// Returns the limits with another bound on a normal form's
    /// occurrences.
    #[must_use]
    pub const fn with_form_occurrences(mut self, form_occurrences: Option<u64>) -> Self {
        self.form_occurrences = form_occurrences;
        self
    }

    /// Returns the limits with another recursion depth.
    #[must_use]
    pub const fn with_recursion_depth(mut self, recursion_depth: u32) -> Self {
        self.recursion_depth = recursion_depth;
        self
    }

    /// Returns the limits with other bounds of a workspace.
    #[must_use]
    pub const fn with_workspace(mut self, workspace: WorkspaceLimits) -> Self {
        self.workspace = workspace;
        self
    }
}

impl Default for Limits {
    /// Returns the default bounds, each a named constant.
    fn default() -> Self {
        Self {
            memory_bytes: Some(Self::DEFAULT_MEMORY_BYTES),
            occurrences: Some(Self::DEFAULT_OCCURRENCES),
            terms: Some(Self::DEFAULT_TERMS),
            derivation_bytes: Some(Self::DEFAULT_DERIVATION_BYTES),
            work: None,
            table_atoms: Some(Self::DEFAULT_TABLE_ATOMS),
            form_occurrences: Some(Self::DEFAULT_FORM_OCCURRENCES),
            recursion_depth: Self::DEFAULT_RECURSION_DEPTH,
            workspace: WorkspaceLimits::default(),
        }
    }
}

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

/// What a long call tells its stop each time it asks it.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
pub struct Progress {
    /// The units of work done since the previous poll, in the unit of
    /// [`Limits::work`].
    pub work: u64,
    /// The units of work done since the call began.
    pub done: u64,
    /// The bytes the call holds now, by its own count. The proof checker's
    /// pass and the calls built on it fill it in. The net calls give their
    /// estimate, and the criterion alone its working memory. A search
    /// leaves it zero, since the two searches of its default bias each
    /// count their own share.
    pub held_bytes: u64,
    /// What the call is doing.
    pub phase: Phase,
    /// The place of the item being worked on, in a call that runs several:
    /// a goal of a session's `close_all`. Zero for every other call.
    pub item: u32,
}

impl Progress {
    /// Returns the progress of a call in `phase` that has done `done`
    /// units of work, `work` of them since the previous poll, holding no
    /// bytes it counts and working on no item of several.
    ///
    /// It is for engines: what one tells the stop it was given, as the
    /// crate's own do. A [`Meter`] makes it for an engine that counts its
    /// work through one.
    pub const fn new(phase: Phase, work: u64, done: u64) -> Self {
        Self {
            work,
            done,
            held_bytes: 0,
            phase,
            item: 0,
        }
    }
}

/// What a long call is doing when it asks its stop or is refused.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serialize",
    derive(Serialize),
    serde(rename_all = "snake_case")
)]
pub enum Phase {
    /// Reading an input.
    #[default]
    Read,
    /// Searching for a proof.
    Search,
    /// Refuting a sequent after a search.
    Refute,
    /// Checking a proof.
    Check,
    /// Making a derivation.
    View,
    /// Writing a derivation in a format.
    Write,
    /// Rendering a drawing.
    Render,
    /// Building or judging a proof net.
    Net,
    /// Reading a proof back as one of ordinary logic or as a lambda-term.
    ReadBack,
    /// Eliminating the cuts of a proof.
    Eliminate,
    /// Rewriting a formula into a normal form.
    Rewrite,
    /// Reducing a lambda-term, or inferring its type.
    Reduce,
}

impl Phase {
    /// Returns the phase as a lowercase noun phrase, as messages use it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Read => "reading",
            Self::Search => "search",
            Self::Refute => "refutation",
            Self::Check => "check",
            Self::View => "derivation",
            Self::Write => "writing",
            Self::Render => "render",
            Self::Net => "net",
            Self::ReadBack => "read-back",
            Self::Eliminate => "elimination",
            Self::Rewrite => "rewriting",
            Self::Reduce => "reduction",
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

/// Why a call was given up without an answer: a bound, set or default,
/// refused it, or the caller's stop ended it. A refusal says nothing of
/// the input. With the bound lifted, the call may answer.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(
    feature = "serialize",
    derive(Serialize),
    serde(tag = "kind", rename_all = "snake_case")
)]
pub enum Refusal {
    /// The caller's stop ended the call.
    #[non_exhaustive]
    Stopped {
        /// What the call was doing.
        phase: Phase,
    },
    /// The call would have held more memory than its bound.
    #[non_exhaustive]
    Memory {
        /// What the call was doing.
        phase: Phase,
        /// The bound, [`Limits::memory_bytes`].
        limit_bytes: u64,
        /// What the call would have needed, where it was estimated before
        /// anything was made.
        needed_bytes: Option<u64>,
    },
    /// A sequent unfolds to more occurrences than the bound. The count is
    /// exact, or the number at which counting stopped.
    #[non_exhaustive]
    Occurrences {
        /// How many occurrences, or a number past the bound.
        occurrences: u64,
        /// The bound, [`Limits::occurrences`].
        limit: u64,
    },
    /// A sequent's atoms unfold to more first-order terms than the bound,
    /// or a proof's instance table holds more entries. The count is exact,
    /// or the number at which counting stopped.
    #[non_exhaustive]
    Terms {
        /// How many terms or entries, or a number past the bound.
        terms: u64,
        /// The bound, [`Limits::terms`].
        limit: u64,
    },
    /// An output is estimated past its bound. Nothing was made.
    #[non_exhaustive]
    Output {
        /// What was to be made: a derivation, a drawing.
        what: &'static str,
        /// The estimate.
        estimate_bytes: u64,
        /// The bound, [`Limits::derivation_bytes`].
        limit_bytes: u64,
        /// The least a smaller form of the output would take, where one
        /// was tried: a compact derivation's lower bound.
        least_bytes: Option<u64>,
    },
    /// A call did the most work its bound allows.
    #[non_exhaustive]
    Work {
        /// The bound, [`Limits::work`].
        limit: u64,
    },
    /// An image would have more pixels than its options allow.
    #[non_exhaustive]
    Pixels {
        /// The image's pixels.
        pixels: u64,
        /// The bound of the image's options.
        limit: u64,
    },
    /// Cut elimination reached its bound on steps or on a proof's nodes.
    #[non_exhaustive]
    Elimination {
        /// The bound reached.
        what: Bound,
        /// Its value, [`cut::Options::steps`](crate::linear::proofs::cut::Options::steps)
        /// or [`cut::Options::nodes`](crate::linear::proofs::cut::Options::nodes).
        limit: u64,
    },
    /// A truth table would have more atoms than the bound, and so more
    /// rows than it allows.
    #[non_exhaustive]
    Atoms {
        /// The sequent's atoms.
        atoms: u64,
        /// The bound, [`Limits::table_atoms`].
        limit: u64,
    },
    /// A workspace would hold more than a bound of
    /// [`Limits::workspace`] allows.
    #[non_exhaustive]
    Workspace {
        /// What is counted.
        what: Held,
        /// The count.
        count: u64,
        /// The bound.
        limit: u64,
    },
    /// A count passes what a representation's indices can name, whatever
    /// the bounds say.
    #[non_exhaustive]
    Index {
        /// What is counted.
        what: Space,
        /// The count, or a number past the most.
        count: u64,
        /// The most the representation holds.
        most: u64,
    },
    /// A normal form, or a sequent on the way to it, would unfold to more
    /// occurrences than the bound. The count is the first past it.
    #[non_exhaustive]
    Form {
        /// The occurrences the rewriting reached.
        occurrences: u64,
        /// The bound, [`Limits::form_occurrences`].
        limit: u64,
    },
}

impl Refusal {
    /// Returns the refusal of a call that the caller's stop ended while
    /// it was in `phase`.
    ///
    /// This and [`work`](Self::work) and [`memory`](Self::memory) are for
    /// engines: they refuse as the crate's own engines do, so that a
    /// refusal of an engine written outside the crate reads, and sorts by
    /// [`Error::kind`](crate::Error::kind), as theirs. A front end builds
    /// none: it reads the refusal the call returns.
    pub const fn stopped(phase: Phase) -> Self {
        Self::Stopped { phase }
    }

    /// Returns the refusal of a call that did the most work its bound
    /// allows: `limit` units, [`Limits::work`]. For engines, as
    /// [`stopped`](Self::stopped) says.
    pub const fn work(limit: u64) -> Self {
        Self::Work { limit }
    }

    /// Returns the refusal of a call in `phase` that would have held more
    /// than `limit_bytes`, [`Limits::memory_bytes`]. `needed_bytes` is what
    /// it would have needed, where that was estimated before anything was
    /// made. For engines, as [`stopped`](Self::stopped) says.
    pub const fn memory(phase: Phase, limit_bytes: u64, needed_bytes: Option<u64>) -> Self {
        Self::Memory {
            phase,
            limit_bytes,
            needed_bytes,
        }
    }

    /// Returns the stable name of the refusal that a program branches on.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Stopped { .. } => "stopped",
            Self::Memory { .. } => "memory_limit",
            Self::Occurrences { .. } => "too_many_occurrences",
            Self::Terms { .. } => "too_many_terms",
            Self::Output { .. } => "output_too_large",
            Self::Work { .. } => "work_limit",
            Self::Pixels { .. } => "too_many_pixels",
            Self::Elimination { .. } => "elimination_limit",
            Self::Atoms { .. } => "too_many_atoms",
            Self::Workspace { .. } => "workspace_limit",
            Self::Index { .. } => "index_limit",
            Self::Form { .. } => "form_too_large",
        }
    }

    /// Every settings key [`setting`](Self::setting) names, once each:
    /// what a record read back may name, held to the refusals themselves.
    #[cfg(feature = "protocol")]
    pub(crate) const SETTINGS: &'static [&'static str] = &[
        "limits.memory_bytes",
        "limits.occurrences",
        "limits.terms",
        "limits.derivation_bytes",
        "limits.work",
        "limits.table_atoms",
        "limits.form_occurrences",
        "limits.workspace.nodes",
        "limits.workspace.records",
        "limits.workspace.log",
        "limits.workspace.bytes",
        "styles.png.pixels",
        "cut.steps",
        "cut.nodes",
    ];

    /// Returns the settings key whose bound refused the call. `None` for
    /// the stop and for a representation's width, which no setting lifts.
    pub const fn setting(&self) -> Option<&'static str> {
        match self {
            Self::Memory { .. } => Some("limits.memory_bytes"),
            Self::Occurrences { .. } => Some("limits.occurrences"),
            Self::Terms { .. } => Some("limits.terms"),
            Self::Output { .. } => Some("limits.derivation_bytes"),
            Self::Work { .. } => Some("limits.work"),
            Self::Atoms { .. } => Some("limits.table_atoms"),
            Self::Form { .. } => Some("limits.form_occurrences"),
            Self::Workspace { what, .. } => Some(what.setting()),
            Self::Pixels { .. } => Some("styles.png.pixels"),
            Self::Elimination {
                what: Bound::Steps, ..
            } => Some("cut.steps"),
            Self::Elimination {
                what: Bound::Nodes | Bound::Vertices,
                ..
            } => Some("cut.nodes"),
            Self::Stopped { .. } | Self::Index { .. } => None,
        }
    }

    /// Returns whether the caller's stop ended the call, not a bound.
    pub const fn is_stop(&self) -> bool {
        matches!(self, Self::Stopped { .. })
    }
}

impl Display for Refusal {
    /// Writes the reason in a sentence without a full stop.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stopped { phase } => write!(f, "the {} was stopped", phase.name()),
            Self::Memory {
                phase,
                limit_bytes,
                needed_bytes: Some(needed),
            } => write!(
                f,
                "the {} would take {}, more than the memory limit of {}",
                phase.name(),
                counted(*needed, "byte", "bytes"),
                counted(*limit_bytes, "byte", "bytes")
            ),
            Self::Memory {
                phase,
                limit_bytes,
                needed_bytes: None,
            } => write!(
                f,
                "the {} takes more than the memory limit of {}",
                phase.name(),
                counted(*limit_bytes, "byte", "bytes")
            ),
            Self::Occurrences { occurrences, limit } => write!(
                f,
                "the sequent unfolds to at least {}, more than the limit of {limit}",
                counted(
                    *occurrences,
                    "subformula occurrence",
                    "subformula occurrences"
                )
            ),
            Self::Terms { terms, limit } => write!(
                f,
                "the first-order terms unfold to at least {}, more than the limit of {limit}",
                counted(*terms, "term", "terms")
            ),
            Self::Output {
                what,
                estimate_bytes,
                limit_bytes,
                least_bytes,
            } => {
                write!(
                    f,
                    "the {what} is estimated at {}, more than the limit of {limit_bytes}",
                    counted(*estimate_bytes, "byte", "bytes")
                )?;
                match least_bytes {
                    Some(least) => write!(
                        f,
                        ", and a compact one at {} at least",
                        counted(*least, "byte", "bytes")
                    ),
                    None => Ok(()),
                }
            }
            Self::Work { limit } => {
                write!(
                    f,
                    "the call did the most work allowed, {}",
                    counted(*limit, "unit", "units")
                )
            }
            Self::Pixels { pixels, limit } => write!(
                f,
                "the image would have {}, more than the limit of {limit}",
                counted(*pixels, "pixel", "pixels")
            ),
            Self::Elimination {
                what: Bound::Steps,
                limit,
            } => write!(f, "the elimination took the most steps allowed, {limit}"),
            Self::Elimination {
                what: Bound::Nodes,
                limit,
            } => write!(
                f,
                "the next step of the elimination makes a proof of more than {}",
                counted(*limit, "node", "nodes")
            ),
            Self::Elimination {
                what: Bound::Vertices,
                limit,
            } => write!(
                f,
                "the next step of the elimination makes a net of more than {}",
                counted(*limit, "vertex", "vertices")
            ),
            Self::Atoms { atoms, limit } => write!(
                f,
                "the truth table of {} would have 2^{atoms} rows, more than the limit of {} \
                 allows",
                counted(*atoms, "atom", "atoms"),
                counted(*limit, "atom", "atoms")
            ),
            Self::Workspace { what, count, limit } => write!(
                f,
                "the workspace would hold {count} {}, more than the limit of {limit}",
                what.plural()
            ),
            Self::Index { what, count, most } => write!(
                f,
                "{count} {} are more than this representation can index ({most})",
                what.plural()
            ),
            Self::Form { occurrences, limit } => write!(
                f,
                "the normal form would grow to {occurrences} occurrences, more than the \
                 limit of {limit}"
            ),
        }
    }
}

impl std::error::Error for Refusal {}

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

/// Why a search stopped without deciding: the reason of every suite's
/// unknown verdict.
///
/// In JSON (feature `serialize`), a reason is tagged by `kind`:
/// `{"kind": "stopped"}`, `{"kind": "recursion_limit", "depth": 2048}`,
/// `{"kind": "copy_bound", "copies": 3}`, `{"kind": "memory_limit",
/// "limit_bytes": 1073741824}`, `{"kind": "index_limit"}`, `{"kind":
/// "work_limit", "limit": 1048576}`, `{"kind": "unchecked",
/// "limit_bytes": 1073741824}`, `{"kind": "witness_depth", "depth": 64}`,
/// `{"kind": "instances", "instances": 65536}`, `{"kind": "incomplete"}`,
/// `{"kind": "path_length", "length": 8}`, `{"kind": "model_size",
/// "size": 6}` or `{"kind": "kripke_size", "worlds": 4, "size": 6}`.
/// A reader refuses a kind it does not know.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Reason {
    /// The caller's stop condition fired: a time limit or an interruption.
    Stopped,
    /// The engine's recursion reached [`Limits::recursion_depth`].
    #[non_exhaustive]
    RecursionLimit {
        /// The recursion depth the limits allowed.
        depth: u32,
    },
    /// Every level up to the bound [`search::Options::copies`] set hit its
    /// bound on some branch. So a proof with more copies of a `?` formula per
    /// branch may exist.
    #[non_exhaustive]
    CopyBound {
        /// The copy bound.
        copies: u32,
    },
    /// The search would have held more than [`Limits::memory_bytes`].
    ///
    /// That is with its memo emptied, where it keeps one. Or there was no
    /// room left for a memo, the Horn engine's markings, or a proof's nodes.
    #[non_exhaustive]
    MemoryLimit {
        /// The memory bound, in bytes. It is `u64::MAX` where there was no
        /// bound and the allocator refused what the search asked for.
        limit_bytes: u64,
    },
    /// A structure of the search outgrew what its indices address.
    ///
    /// The limits: the proof arena at 2³¹ nodes, the additive path's at 2³²
    /// nodes, the count invariants at 2³² row entries, the Horn engine's
    /// markings at 2³², and a count of its tokens at 2³². Only a search
    /// without a memory bound gets this far, except for the tokens: a clause
    /// that adds thousands of them at each firing can pass the limit in a few
    /// hundred thousand markings.
    IndexLimit,
    /// The search did the most work [`Limits::work`] allows, or the check of
    /// the proof it found would have done more.
    #[non_exhaustive]
    WorkLimit {
        /// The bound on work.
        limit: u64,
    },
    /// The search found a proof whose check would have held more than
    /// [`Limits::memory_bytes`]. No proof is returned that has not passed the
    /// checker.
    #[non_exhaustive]
    Unchecked {
        /// The memory bound, in bytes.
        limit_bytes: u64,
    },
    /// A first-order search cut a branch where a metavariable would have been
    /// bound to a term deeper than [`search::Options::witness_depth`], and
    /// found no proof.
    #[non_exhaustive]
    WitnessDepth {
        /// The witness depth.
        depth: u32,
    },
    /// A first-order search cut a branch where it would have held more
    /// instances of quantified formulas than [`search::Options::instances`],
    /// and found no proof.
    #[non_exhaustive]
    Instances {
        /// The bound on instances.
        instances: u32,
    },
    /// A search that may miss proofs ended without one, so the sequent may
    /// still hold. An ordinary first-order sequent whose image the linear
    /// search finds unprovable is unknown for this reason: the embedding is
    /// not shown complete at first order (the classical image has no
    /// contraction).
    Incomplete,
    /// The connection prover reached its bound on the active path
    /// ([`ordinary::Options::path_length`]) without a proof.
    PathLength {
        /// The bound.
        length: u32,
    },
    /// The finite model search tried every domain up to its bound
    /// ([`ordinary::Options::model_size`]) and found no structure that refutes
    /// the sequent.
    ModelSize {
        /// The bound.
        size: u32,
    },
    /// The finite model search tried every Kripke model of its kind within
    /// its bounds on worlds ([`ordinary::Options::model_worlds`]) and elements
    /// a world ([`ordinary::Options::model_size`]) and found none that refutes
    /// the sequent. Its kind: every world's domain an initial segment of one
    /// numbering of the elements, so two worlds that are not ordered add the
    /// same new elements (models over a tree lose nothing by it).
    KripkeSize {
        /// The bound on worlds.
        worlds: u32,
        /// The bound on elements a world.
        size: u32,
    },
}

impl Reason {
    /// The words of the reasons, as [`Reason::name`] gives them and the
    /// JSON form's `kind` writes them.
    pub const NAMES: &'static [&'static str] = &[
        "stopped",
        "recursion_limit",
        "copy_bound",
        "memory_limit",
        "index_limit",
        "work_limit",
        "unchecked",
        "witness_depth",
        "instances",
        "incomplete",
        "path_length",
        "model_size",
        "kripke_size",
    ];

    /// Returns the reason's word, its `kind` in the JSON form.
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Stopped => "stopped",
            Self::RecursionLimit { .. } => "recursion_limit",
            Self::CopyBound { .. } => "copy_bound",
            Self::MemoryLimit { .. } => "memory_limit",
            Self::IndexLimit => "index_limit",
            Self::WorkLimit { .. } => "work_limit",
            Self::Unchecked { .. } => "unchecked",
            Self::WitnessDepth { .. } => "witness_depth",
            Self::Instances { .. } => "instances",
            Self::Incomplete => "incomplete",
            Self::PathLength { .. } => "path_length",
            Self::ModelSize { .. } => "model_size",
            Self::KripkeSize { .. } => "kripke_size",
        }
    }

    /// Every settings key [`setting`](Self::setting) names, once each:
    /// what a record read back may name, held to the reasons themselves.
    #[cfg(feature = "protocol")]
    pub(crate) const SETTINGS: &'static [&'static str] = &[
        "limits.recursion_depth",
        "search.copies",
        "limits.memory_bytes",
        "limits.work",
        "search.witness_depth",
        "search.instances",
        "ordinary.path_length",
        "ordinary.model_size",
        "ordinary.model_worlds",
    ];

    /// Returns the settings key whose bound the search reached, which a
    /// caller raises to search further.
    ///
    /// It is `None` for what no setting lifts: the stop, the indices, and
    /// the allocator's refusal where there was no memory bound.
    pub const fn setting(&self) -> Option<&'static str> {
        match self {
            Self::Stopped
            | Self::IndexLimit
            | Self::Incomplete
            | Self::MemoryLimit {
                limit_bytes: u64::MAX,
            } => None,
            Self::RecursionLimit { .. } => Some("limits.recursion_depth"),
            Self::CopyBound { .. } => Some("search.copies"),
            Self::MemoryLimit { .. } | Self::Unchecked { .. } => Some("limits.memory_bytes"),
            Self::WorkLimit { .. } => Some("limits.work"),
            Self::WitnessDepth { .. } => Some("search.witness_depth"),
            Self::Instances { .. } => Some("search.instances"),
            Self::PathLength { .. } => Some("ordinary.path_length"),
            Self::ModelSize { .. } => Some("ordinary.model_size"),
            Self::KripkeSize { .. } => Some("ordinary.model_worlds"),
        }
    }
}

impl Display for Reason {
    /// Writes the reason as a phrase, such as `the copy bound of 3 was
    /// reached`.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Reason::Stopped => f.write_str("the search was stopped"),
            Reason::RecursionLimit { depth } => {
                write!(f, "the recursion limit of {depth} was reached")
            }
            Reason::CopyBound { copies } => {
                write!(f, "the copy bound of {copies} was reached")
            }
            Reason::MemoryLimit {
                limit_bytes: u64::MAX,
            } => f.write_str("the memory the allocator would give was used up"),
            Reason::MemoryLimit { limit_bytes } => {
                write!(f, "the memory limit of {} was reached", Bytes(*limit_bytes))
            }
            Reason::IndexLimit => f.write_str("the search outgrew what its indices address"),
            Reason::WorkLimit { limit } => write!(f, "the work limit of {limit} was reached"),
            Reason::Unchecked { limit_bytes } => write!(
                f,
                "a proof was found, but its check would hold more than the memory limit of {}",
                Bytes(*limit_bytes)
            ),
            Reason::WitnessDepth { depth } => {
                write!(f, "the witness depth of {depth} was reached")
            }
            Reason::Instances { instances } => {
                write!(f, "the bound of {instances} instances was reached")
            }
            Reason::Incomplete => {
                f.write_str("no proof was found, but the search may miss proofs here")
            }
            Reason::PathLength { length } => {
                write!(f, "the bound of {length} on the active path was reached")
            }
            Reason::ModelSize { size } => {
                write!(f, "no structure of up to {size} elements refutes it")
            }
            Reason::KripkeSize { worlds, size } => write!(
                f,
                "the search found no Kripke model of up to {worlds} worlds, each of up to {size} \
                 elements, that refutes it"
            ),
        }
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
