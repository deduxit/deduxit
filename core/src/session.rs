// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! What the step-by-step sessions of every suite share: the number of a
//! goal ([`GoalId`]), whether a session takes steps of its own
//! ([`Options`]) and what a run of invertible steps did ([`Inverted`]).
//! The sessions are [`linear::Interactive`](crate::linear::Interactive)
//! and [`ordinary::Interactive`](crate::ordinary::Interactive). Needs the
//! cargo feature `interactive` (on by default).

use crate::limits::Refusal;
use crate::view::InfId;

/// The number of a goal of a session: the number of its inference in
/// the session's own order, the root `0` and every step's premises after
/// it.
///
/// It names the goals that a session's `apply`, `close` and `undo` take
/// and return. The session's derivation numbers its inferences otherwise
/// ([`InfId`]); its `derivation_ids` maps one to the other.
///
/// In JSON (feature `serialize`), the number.
///
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
pub struct GoalId(u32);

impl GoalId {
    /// Wraps a raw goal number.
    pub const fn new(raw: u32) -> Self {
        Self(raw)
    }

    /// Returns the raw goal number.
    pub const fn get(self) -> u32 {
        self.0
    }

    /// Returns the number as a `usize`.
    pub const fn index(self) -> usize {
        self.0 as usize
    }

    /// Returns the goal as the index of its inference in the session.
    pub(crate) const fn inf(self) -> InfId {
        InfId::new(self.0)
    }

    /// Returns the goal that an inference of the session is.
    pub(crate) const fn of(id: InfId) -> Self {
        Self(id.get())
    }
}

/// Whether a session takes steps of its own: a plain value a front end
/// keeps with its other settings.
///
/// # JSON
///
/// With the feature `serialize`, `{"invertible": false}`. A missing field
/// takes its default, and a misspelt one is refused.
///
/// Needs the cargo feature `interactive` (on by default).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(default, deny_unknown_fields)
)]
pub struct Options {
    /// Whether a front end applies every invertible rule (a session's
    /// `invert`) to the goals each step opens and to the sequent a session
    /// starts from.
    pub invertible: bool,
}

impl Options {
    /// Off, so that every step a newcomer sees is one they took, until
    /// they ask for the invertible rules.
    pub const DEFAULT_INVERTIBLE: bool = false;

    /// Returns the options with another [`invertible`](Self::invertible).
    #[must_use]
    pub const fn with_invertible(self, invertible: bool) -> Self {
        Self { invertible }
    }
}

impl Default for Options {
    /// Returns the options with
    /// [`DEFAULT_INVERTIBLE`](Self::DEFAULT_INVERTIBLE).
    fn default() -> Self {
        Self {
            invertible: Self::DEFAULT_INVERTIBLE,
        }
    }
}

/// What a session's run of invertible steps did: `invert` and
/// `invert_all` of [`linear::Interactive`](crate::linear::Interactive) and
/// of [`ordinary::Interactive`](crate::ordinary::Interactive).
///
/// Needs the cargo feature `interactive` (on by default).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inverted {
    /// How many steps it took. Each is an ordinary step of the session,
    /// which the session's `undo` takes back one at a time, the last
    /// first.
    pub steps: usize,
    /// The goals it left open, from left to right: each goal it was given
    /// and took no step on, and each goal its steps opened and it took no
    /// step on.
    pub open: Vec<GoalId>,
    /// `Ok` when no invertible rule applies to any goal of
    /// [`open`](Self::open). Otherwise the memory bound, the session's
    /// bound on terms (a `∀` step whose instance would pass it,
    /// [`Refusal::Terms`]), the eigenvariables a `u32` numbers
    /// ([`Refusal::Index`]) or the caller's stop ended it, and the steps
    /// it took stand.
    pub finished: Result<(), Refusal>,
}
