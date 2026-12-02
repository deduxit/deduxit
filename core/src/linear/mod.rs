// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Linear logic: classical and intuitionistic, affine or with Mix,
//! cyclic and the Lambek calculus, propositional and first-order.
//!
//! [`prove`] says whether a [`Sequent`] is provable in a [`Mode`] under
//! [`Options`]. Its [`Outcome`] holds a [`Verdict`]: a [`Proof`] that the
//! checker accepted, a [`Disproof`] that says why there is none, or
//! unknown with the [`Reason`](crate::Reason) the search stopped.
//! [`prove_within`] does the same under the caller's bounds and stop. A
//! proof prints as a derivation ([`Proof::derivation`]), checks again
//! ([`Proof::check`]), and reads as a proof net ([`nets`]); `Interactive`
//! proves step by step (feature `interactive`). [`Engine`] describes the
//! crate's searches, and [`search::prove_with`] runs one of your own.
//!
#![cfg_attr(all(feature = "parse", feature = "search"), doc = "```")]
#![cfg_attr(not(all(feature = "parse", feature = "search")), doc = "```ignore")]
//! use deduxit::linear::{Mode, Options, Sequent, Verdict, prove};
//!
//! let sequent: Sequent = "A, A -o B |- B".parse()?;
//! for mode in [Mode::CLASSICAL, Mode::INTUITIONISTIC] {
//!     let outcome = prove(&sequent, mode, &Options::default())?;
//!     let Verdict::Proved(proof) = outcome.verdict() else {
//!         panic!("provable in {mode}");
//!     };
//!     // Checked before it was returned; checked again here.
//!     proof.check(mode)?;
//! }
//!
//! let unprovable: Sequent = "A |- B".parse()?;
//! let outcome = prove(&unprovable, Mode::CLASSICAL, &Options::default())?;
//! let Verdict::Unprovable(disproof) = outcome.verdict() else {
//!     panic!("A ⊢ B has no proof");
//! };
//! assert_eq!(disproof.to_string(), "A on the left has no A on the right to meet in an axiom");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! Proofs, nets and the errors of this suite name the *occurrences* of a
//! sequent: an occurrence is one place of a subformula in the sequent,
//! and the sequent's [`Forest`] numbers them.

/// Which document of the linear suite a JSON text is.
#[cfg(feature = "protocol")]
mod document;
pub mod families;
/// Fragments of linear logic, modes of proof search, and fragment detection.
pub(crate) mod fragment;
#[cfg(feature = "parse")]
pub mod lltp;
#[cfg(feature = "parse")]
pub mod mist;
pub mod nets;
/// The occurrence forest of a sequent and sets over it.
pub(crate) mod occurrences;
/// Parsing sequents from text.
#[cfg(feature = "parse")]
mod parse;
/// Proofs, their checker, derivations and step-by-step proving.
pub(crate) mod proofs;
pub mod search;
/// Sequents and the nodes they are built from.
pub(crate) mod sequents;

#[cfg(feature = "protocol")]
pub use document::{Document, DocumentForm};
pub use fragment::{Fragment, Mode, Order};
pub use occurrences::{
    ClassicalSequent, Forest, FrameId, IllConnective, IllFormula, IllSequent, IllSyntax,
    InputOptions, Instances, Member, OccId, Polarity, Position, Reading, ShapeError, Sign, Written,
};
pub use proofs::cut;
#[cfg(feature = "interactive")]
pub use proofs::interactive::{
    Applicable, Candidate, Closed, CutFormula, EigenCause, Hint, Hinted, Interactive, Needs, Split,
    SplitCause, Status, Step, StepError, TermNode, Witness,
};
pub use proofs::{
    Branch, CheckError, ClassicalRule, ClassicalSides, Compact, Derivation, Division, Dyadic,
    Fault, Inference, Invalid, Named, Proof, ProofNode, ProofNodeId, Refused, Rule, Sides, Size,
    TwoSided,
};
pub use search::engine::{Counter, Engine, NotTaken};
pub use search::front::Goal;
#[cfg(feature = "search")]
pub use search::front::{prove, prove_goal, prove_within};
pub use search::options::{Bias, Options};
pub use search::outcome::{Outcome, Statistics, Verdict};
pub use search::refutation::{Disproof, Refutation};
pub use sequents::{Atom, Formula, Formulas, Kind, Node, NodeId, Sequent};
