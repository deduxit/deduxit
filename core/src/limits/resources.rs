// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

use super::WorkspaceLimits;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The resources a call may use, which the library enforces. `None` in an
/// optional field means no bound. The defaults are the named constants.
///
/// # Examples
///
#[cfg_attr(all(feature = "parse", feature = "search"), doc = "```")]
#[cfg_attr(not(all(feature = "parse", feature = "search")), doc = "```ignore")]
/// use deduxit::{Limits, ordinary::{Logic, Options, Sequent, Verdict, decide_within}};
///
/// let limits = Limits::default().with_memory_bytes(Some(64 << 20)).with_work(Some(1_000_000));
/// let sequent: Sequent = "a \\/ ~a".parse()?;
/// let outcome = decide_within(&sequent, &Options::new(Logic::Classical), &limits, |_| false)?;
/// assert!(matches!(outcome.verdict(), Verdict::Valid(_)));
/// # Ok::<(), deduxit::Error>(())
/// ```
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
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
    #[cfg_attr(feature = "serde", serde(with = "crate::serialize::exact"))]
    pub memory_bytes: Option<u64>,
    /// The most subformula occurrences a sequent may unfold to, on every
    /// reader and wherever a forest is built. The text readers also refuse
    /// a text nested deeper than the bound (more `(` or `~` open at once),
    /// as if it had that many occurrences.
    #[cfg_attr(feature = "serde", serde(with = "crate::serialize::exact"))]
    pub occurrences: Option<u64>,
    /// The most first-order terms a sequent's atoms may unfold to
    /// ([`Sequent::fo_size`](crate::linear::Sequent::fo_size)), and the most
    /// entries a proof's instance table may hold, on every reader. A short
    /// document of shared terms can name an atom of exponential length.
    #[cfg_attr(feature = "serde", serde(with = "crate::serialize::exact"))]
    pub terms: Option<u64>,
    /// The most bytes the drawing of a derivation, a net or a sequent may
    /// be estimated at. Past it a linear derivation is not made and
    /// nothing is drawn; a derivation of LK or LJ is made within
    /// `memory_bytes` whatever its drawing's size.
    #[cfg_attr(feature = "serde", serde(with = "crate::serialize::exact"))]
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
    #[cfg_attr(feature = "serde", serde(with = "crate::serialize::exact"))]
    pub work: Option<u64>,
    /// The most atoms a truth table may have: its rows double with each.
    /// [`DEFAULT_TABLE_ATOMS`](Self::DEFAULT_TABLE_ATOMS) by default.
    pub table_atoms: Option<u32>,
    /// The most subformula occurrences a normal form may unfold to, and
    /// each sequent on the way to it (`deduxit::ordinary::normal`):
    /// distribution can make a formula exponentially longer.
    /// [`DEFAULT_FORM_OCCURRENCES`](Self::DEFAULT_FORM_OCCURRENCES) by
    /// default.
    #[cfg_attr(feature = "serde", serde(with = "crate::serialize::exact"))]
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
