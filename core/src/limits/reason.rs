// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

use super::Bytes;
#[cfg(doc)]
use super::Limits;
#[cfg(doc)]
use crate::linear;
#[cfg(doc)]
use crate::ordinary;
use std::fmt::{self, Display, Formatter};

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
    /// Every level up to the bound [`linear::Options::copies`] set hit its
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
    /// bound to a term deeper than [`linear::Options::witness_depth`], and
    /// found no proof.
    #[non_exhaustive]
    WitnessDepth {
        /// The witness depth.
        depth: u32,
    },
    /// A first-order search cut a branch where it would have held more
    /// instances of quantified formulas than [`linear::Options::instances`],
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
    #[non_exhaustive]
    PathLength {
        /// The bound.
        length: u32,
    },
    /// The finite model search tried every domain up to its bound
    /// ([`ordinary::Options::model_size`]) and found no structure that refutes
    /// the sequent.
    #[non_exhaustive]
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
    #[non_exhaustive]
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
        "linear.search.copies",
        "limits.memory_bytes",
        "limits.work",
        "linear.search.witness_depth",
        "linear.search.instances",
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
            Self::CopyBound { .. } => Some("linear.search.copies"),
            Self::MemoryLimit { .. } | Self::Unchecked { .. } => Some("limits.memory_bytes"),
            Self::WorkLimit { .. } => Some("limits.work"),
            Self::WitnessDepth { .. } => Some("linear.search.witness_depth"),
            Self::Instances { .. } => Some("linear.search.instances"),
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
