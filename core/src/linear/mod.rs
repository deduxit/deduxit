// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The linear suite: sequents of classical and intuitionistic linear
//! logic, their fragments and modes, the occurrence forest, proofs and
//! their checker, proof nets, and the search that decides a sequent and
//! returns a checked proof or a refutation. The items a caller starts
//! from are re-exported here.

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
