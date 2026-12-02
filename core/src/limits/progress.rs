// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

#[cfg(doc)]
use super::{Limits, Meter};
#[cfg(feature = "serialize")]
use serde::Serialize;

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
