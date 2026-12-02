// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

#[cfg(doc)]
use super::Limits;
use super::{Bound, Held, Phase, Space};
use crate::errors::counted;
#[cfg(feature = "serialize")]
use serde::Serialize;
use std::fmt::{self, Display, Formatter};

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
        "export.png.pixels",
        "linear.cut.steps",
        "linear.cut.nodes",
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
            Self::Pixels { .. } => Some("export.png.pixels"),
            Self::Elimination {
                what: Bound::Steps, ..
            } => Some("linear.cut.steps"),
            Self::Elimination {
                what: Bound::Nodes | Bound::Vertices,
                ..
            } => Some("linear.cut.nodes"),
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
