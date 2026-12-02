// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! What a search returns: the [`Outcome`], its [`Verdict`], the
//! [`Reason`] it gave up and its [`Statistics`].

#[cfg(doc)]
use super::{Bias, Engine, Refutation, Schedule};
use super::{Decider, Disproof, Options};
#[cfg(doc)]
use crate::limits::Progress;
use crate::limits::{Limits, Reason};
use crate::linear::fragment::{Fragment, Mode};
use crate::linear::nets::ProofStructure;
use crate::linear::proofs::Proof;

/// What a search returned: the verdict, and how it was reached.
///
/// Only a search makes an outcome: [`prove`](super::prove) and the other
/// calls of the front door, and [`prove_with`](super::prove_with) for an
/// engine from outside the crate. So an outcome that says its proof is
/// checked ([`is_checked`](Self::is_checked)) is one whose proof passed
/// the checker, unless it was read from a document.
///
/// # JSON
///
/// With the feature `serde`, an outcome is written as one object
/// ([`wire`](crate::wire)) and read back from it. Its keys:
/// - `version`, and `deduxit`, the version of the crate that wrote it;
/// - `verdict`: `"proved"`, `"unprovable"` or `"unknown"`;
/// - `checked`, for a proved sequent;
/// - `refutation`, for an unprovable one, in the form [`Refutation`]
///   gives;
/// - `reason`, for an unknown one, in the form [`Reason`] gives, tagged
///   by `kind`;
/// - `fragment`, its name in the mode, as [`Fragment::name_in`] gives it;
/// - `mode`, its name;
/// - `engine`, its name ([`Decider::name`]), and `statistics`;
/// - for a proved sequent, the proof's own keys `sequent`, `nodes` and
///   `goal`, so that the outcome reads back as a [`Proof`];
/// - for an unprovable one, the [`Disproof`]'s `sequent` and `goal`.
///
/// The command's `prove --format json` writes it. Reading checks every
/// index the proof or the disproof names, not the proof or the
/// refutation: [`Proof::check`] and [`Disproof::check`] do that. An engine
/// name of no engine of this crate is kept as it is ([`Decider`], with no
/// counters), the `deduxit` key is not read, `checked` is the document's
/// word and false where it is missing, and [`net`](Self::net) is `None`.
///
#[cfg_attr(
    all(feature = "parse", feature = "serde", feature = "search"),
    doc = "```"
)]
#[cfg_attr(
    not(all(feature = "parse", feature = "serde", feature = "search")),
    doc = "```ignore"
)]
/// use deduxit::linear::{Mode, Options, Outcome, Sequent, prove};
///
/// let sequent: Sequent = "A |- A".parse()?;
/// let text = serde_json::to_string(&prove(&sequent, Mode::CLASSICAL, &Options::default())?)?;
/// let outcome: Outcome = serde_json::from_str(&text)?;
/// if let Some(proof) = outcome.verdict().proof() {
///     proof.check(outcome.mode())?;
/// }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Examples
///
#[cfg_attr(all(feature = "parse", feature = "search"), doc = "```")]
#[cfg_attr(not(all(feature = "parse", feature = "search")), doc = "```ignore")]
/// use deduxit::linear::{Engine, Options, prove};
/// use deduxit::linear::{Mode, Sequent};
///
/// let sequent: Sequent = "|- a, ~a".parse()?;
/// let outcome = prove(&sequent, Mode::CLASSICAL, &Options::default())?;
/// assert_eq!(outcome.verdict().name(), "proved");
/// assert!(outcome.is_checked());
/// assert_eq!(*outcome.engine(), Engine::Focus);
/// println!("{} units of work", outcome.statistics().work);
/// # Ok::<(), deduxit::Error>(())
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Outcome {
    /// The verdict, with the proof if there is one.
    pub(crate) verdict: Verdict,
    /// The fragment searched in.
    pub(crate) fragment: Fragment,
    /// The mode searched in.
    pub(crate) mode: Mode,
    /// The engine that ran.
    pub(crate) engine: Decider,
    /// What the search cost.
    pub(crate) statistics: Statistics,
    /// The proof net the net engine read its proof off.
    pub(crate) net: Option<Box<ProofStructure>>,
    /// Whether the proof passed the checker.
    pub(crate) checked: bool,
}

impl Outcome {
    /// Returns the verdict, with the proof or the disproof.
    pub const fn verdict(&self) -> &Verdict {
        &self.verdict
    }

    /// Returns the verdict, with the proof or the disproof, and drops the
    /// rest.
    pub fn into_verdict(self) -> Verdict {
        self.verdict
    }

    /// Returns the fragment searched in: the one detected, or the one the
    /// options asserted.
    pub const fn fragment(&self) -> Fragment {
        self.fragment
    }

    /// Returns the mode searched in.
    pub const fn mode(&self) -> Mode {
        self.mode
    }

    /// Returns the engine that decided: of this crate, or from outside it.
    pub const fn engine(&self) -> &Decider {
        &self.engine
    }

    /// Returns what the search cost.
    pub const fn statistics(&self) -> &Statistics {
        &self.statistics
    }

    /// Returns the proof net the proof was read off, where the net engine
    /// found one; `None` for the other engines and for any other verdict.
    pub fn net(&self) -> Option<&ProofStructure> {
        self.net.as_deref()
    }

    /// Returns whether the proof passed the checker before the search
    /// returned it. It is false only where [`Options::check`] switched the
    /// check off, and for every verdict but a proof. In an outcome read
    /// from a document it is what the document says, and the proof has
    /// passed no check whatever it says: [`Proof::check`] checks it.
    pub const fn is_checked(&self) -> bool {
        self.checked
    }
}

/// What a search found: a proof, that there is none, or that it could not
/// tell.
///
/// What a value inside a verdict has passed depends on where it came
/// from. In an outcome a search returned, a proof passed the checker
/// where [`Outcome::is_checked`] is true, and a disproof whose refutation
/// is a certificate (every kind but [`Refutation::Exhausted`]) passed the
/// checks of [`Disproof::check`], unless [`Options::check`] switched the
/// checks off. That holds whatever engine searched, an outside one too
/// ([`prove_with`](super::prove_with)). A proof or disproof built, or read
/// from a document, has passed no check: [`Proof::check`] and
/// [`Disproof::check`] are the checks to run.
///
/// # Examples
///
#[cfg_attr(all(feature = "parse", feature = "search"), doc = "```")]
#[cfg_attr(not(all(feature = "parse", feature = "search")), doc = "```ignore")]
/// use deduxit::linear::{Options, Verdict, prove};
/// use deduxit::linear::{Mode, Sequent};
///
/// let sequent: Sequent = "|- a, a".parse()?;
/// let outcome = prove(&sequent, Mode::CLASSICAL, &Options::default())?;
/// match outcome.verdict() {
///     Verdict::Proved(proof) => println!("{}", proof.derivation()?),
///     // The disproof prints why the sequent has no proof.
///     Verdict::Unprovable(d) => println!("{d}"),
///     Verdict::Unknown(reason) => println!("unknown: {reason}"),
/// }
/// assert!(matches!(outcome.verdict(), Verdict::Unprovable(_)));
/// # Ok::<(), deduxit::Error>(())
/// ```
#[derive(Clone, Debug)]
pub enum Verdict {
    /// The sequent is provable, with a proof. It is boxed because a proof
    /// carries its forest. From a search of this crate it passed the
    /// checker where the outcome's `checked` is true.
    Proved(Box<Proof>),
    /// The sequent is not provable, with what can be said of why. The
    /// search was exhaustive, or a refuter found a refutation. It is boxed
    /// as a proof is. Every refutation but [`Refutation::Exhausted`] is a
    /// certificate, which [`Disproof::check`] verifies from the sequent
    /// alone. From a search it passed those checks before the search
    /// returned it, unless [`Options::check`] is off; an `Exhausted` one
    /// rests on the search.
    Unprovable(Box<Disproof>),
    /// The search stopped before it could decide, for the reason given.
    Unknown(Reason),
}

impl Verdict {
    /// The words of the verdicts, as [`Verdict::name`] gives them and the
    /// JSON form's `verdict` writes them.
    pub const NAMES: &'static [&'static str] = &["proved", "unprovable", "unknown"];

    /// Returns the verdict's word: `proved`, `unprovable` or `unknown`.
    pub const fn name(&self) -> &'static str {
        match self {
            Verdict::Proved(_) => "proved",
            Verdict::Unprovable(_) => "unprovable",
            Verdict::Unknown(_) => "unknown",
        }
    }

    /// Returns the proof, if the sequent was proved.
    pub fn proof(&self) -> Option<&Proof> {
        match self {
            Verdict::Proved(proof) => Some(proof),
            _ => None,
        }
    }
}

/// Returns the reason a search under the options gives up with, given
/// the `reason` one of its searches gave.
///
/// A copy bound is [`Options::copies`], the least bound every search
/// ran within. A memory limit is [`Limits::memory_bytes`], of which a
/// search may have had a part.
pub(crate) fn as_set(reason: Reason, options: &Options, limits: &Limits) -> Reason {
    match reason {
        Reason::CopyBound { .. } => Reason::CopyBound {
            copies: options.copy_bound(),
        },
        Reason::MemoryLimit { limit_bytes: bytes } => Reason::MemoryLimit {
            limit_bytes: limits.memory_bytes.unwrap_or(bytes),
        },
        reason => reason,
    }
}

/// What a search cost.
///
/// [`Engine::counters`] says which counters an engine fills, and what
/// each counts for it. Every engine counts `work`. The counters an engine
/// does not list stay zero.
///
/// In JSON (feature `serde`), it is an object of the counters by
/// name. A missing one reads back as zero. The first-order counters are
/// written only where they are not zero, so a propositional search's
/// object has no first-order keys.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
#[non_exhaustive]
pub struct Statistics {
    /// The nodes of the search. They are, by engine:
    /// - the focused engines: the stable sequents visited, memo hits
    ///   included;
    /// - the net engine: the literals it chose a partner for;
    /// - the additive path: the pairs of subformulas it decided;
    /// - the Horn engine: the markings it reached, the initial one
    ///   included, with those its backward search reached from the goal
    ///   (in affine mode, the elements it computed backward).
    ///
    /// [`Engine::counters`] lists every engine's.
    pub nodes: u64,
    /// The visits answered from the memo. For the focused engines, a
    /// failure that waits on an open ancestor answers some too. For the
    /// Horn engine, the markings it had kept already, in either direction,
    /// and in affine mode the elements an element kept already covers.
    pub memo_hits: u64,
    /// The most stable sequents the memo held at once.
    ///
    /// - On a pool, whose memo is shards each emptied by itself, it is the
    ///   sum of the shards' peaks, which bounds it from above.
    /// - Of the default bias's two searches, where they ran together, it
    ///   is the two memos' together. Where they took turns from their
    ///   start, it is the most of one turn.
    /// - For the additive path, it is the pairs of subformulas its memo
    ///   held at once.
    /// - For the Horn engine, it is the markings it kept in either
    ///   direction, or in affine mode the elements.
    ///
    /// It is a `u64` on every target, as every counter is.
    pub memo_entries: u64,
    /// The context splits examined for `⊗` and Mix. The counts reject most
    /// of them.
    pub splits: u64,
    /// The axiom links the net engine tried. Each was made, and taken back
    /// again unless it is part of the net found.
    pub links: u64,
    /// The exact acyclicity tests the net engine ran.
    pub tests: u64,
    /// The copy bound the last level of the focused engine's deepening
    /// began under. So it says how far a search without a bound got before
    /// it was stopped.
    ///
    /// It is that of the search that decided, else of the one under
    /// [`Options::copies`] (the backward one of the default bias's two).
    /// It is zero without exponentials and for the other engines.
    pub copies: u32,
    /// The copy bound the last level of the forward search of
    /// [`Bias::Auto`] began under. That search runs within
    /// [`Options::forward_copies`] on a Horn program. It is zero where the
    /// forward search did not run.
    pub forward_copies: u32,
    /// The units of work the search did, in its engine's unit (each
    /// [`Engine`] variant says which).
    ///
    /// Where another engine took the goal over at a limit, or the inverse
    /// method took turns beside the engine, it is every engine's units
    /// together. Where every search runs on the calling thread (one
    /// thread, and the default bias's two searches in
    /// [`Schedule::Turns`]), it is what the [`Progress::work`] of the polls
    /// adds up to. Other threads' units come into [`Progress::done`] only.
    pub work: u64,
    /// The unifications of two literals the focused engines tried on a
    /// first-order sequent, at an identity or against a copy of the
    /// unrestricted zone, whether they unified or not.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "is_zero"))]
    pub unifications: u64,
    /// The bindings of a metavariable the focused engines made on a
    /// first-order sequent. A binding that an undo took back and the
    /// search made again counts again.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "is_zero"))]
    pub bindings: u64,
}

/// Returns whether a counter is zero, which its JSON then leaves out.
#[cfg(feature = "serde")]
#[cfg_attr(
    target_pointer_width = "64",
    expect(
        clippy::trivially_copy_pass_by_ref,
        reason = "serde's skip_serializing_if passes a reference"
    )
)]
fn is_zero(n: &u64) -> bool {
    *n == 0
}

impl Statistics {
    /// Adds the counters of another search, one that ran beside this one
    /// or after it, to these.
    ///
    /// The work done adds up. The memo's peak and the copy bounds reached
    /// are the larger of the two, since each search had a memo and a
    /// deepening of its own.
    pub fn add(&mut self, other: &Statistics) {
        self.add_run(other);
        self.memo_hits += other.memo_hits;
        self.memo_entries = self.memo_entries.max(other.memo_entries);
        self.forward_copies = self.forward_copies.max(other.forward_copies);
        self.work += other.work;
    }

    /// Adds another engine's counters to these, except the memo's. Those
    /// describe a table, not a run, and a parallel search reads them off
    /// the one table its workers share.
    pub(crate) fn add_run(&mut self, other: &Statistics) {
        self.nodes += other.nodes;
        self.splits += other.splits;
        self.links += other.links;
        self.tests += other.tests;
        self.copies = self.copies.max(other.copies);
        self.unifications += other.unifications;
        self.bindings += other.bindings;
    }
}
