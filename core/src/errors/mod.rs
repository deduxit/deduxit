// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

/// Errors printed with formulas for their occurrence ids.
pub(crate) mod describe;
/// The error type for text that is not a sequent.
#[cfg(feature = "parse")]
mod parse;
/// Why a step of a proof by hand is refused, as fields.
mod step;

pub(crate) use describe::Subject;
pub use describe::{Described, Owner};
#[cfg(feature = "parse")]
pub use parse::ParseError;
#[cfg(feature = "interactive")]
pub use step::WitnessFault;
pub use step::{Backwards, RefusedStep, StepFault};

use crate::limits::{Refusal, Space};
use crate::linear::fragment::{Fragment, Mode};
use crate::linear::nets::NetError;
use crate::linear::occurrences::ShapeError;
use crate::linear::proofs::CheckError;
#[cfg(test)]
use crate::linear::search::Engine;
use crate::linear::search::{Decider, NotTaken};
use crate::terms::SymbolFault;
use thiserror::Error;

/// Everything that can go wrong in a call of this crate.
///
/// [`kind`](Self::kind) says what sort of failure it is, so that a
/// refusal is never read as a fault. [`code`](Self::code) is a stable name
/// that a program branches on. The specific errors a caller may match on
/// are variants of it, converted without loss: [`CheckError`],
/// [`NetError`], [`ShapeError`], the session's `StepError`, the parser's
/// `ParseError` and Rocq's `Unsupported`.
///
/// # JSON
///
/// With the feature `serialize` an error is written, never read, as
/// `{"code": …, "kind": …, "message": …, "setting": …, "details": …}`:
/// - `code` is one of [`CODES`](Self::CODES), stable from the first
///   release. A client branches on it, and reads a code it does not know
///   by its `kind`.
/// - `kind` is the [`ErrorKind`] in snake case.
/// - `message` is the English text, with formulas when written through
///   [`describe`](Self::describe).
/// - `setting` is the settings key that lifts the bound that refused the
///   call ([`setting`](Self::setting)). It is present only where a bound
///   refused the call.
/// - `details` are the variant's fields, or the wrapped error's: a
///   `ParseError`'s span in bytes and in UTF-16 code units, its line and
///   character and what was expected; a [`CheckError`]'s node, its rule
///   as a proof writes it, the fault and the premises' sequents; a
///   [`Refusal`]'s `kind` and fields.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum Error {
    /// The input is not a sequent: where and why.
    ///
    /// Needs the cargo feature `parse`.
    #[cfg(feature = "parse")]
    #[error("cannot parse the sequent: {0}")]
    Parse(Box<ParseError>),
    /// The input is not an LLTP problem, for the reason given.
    ///
    /// Needs the cargo feature `parse`.
    #[cfg(feature = "parse")]
    #[error("not an LLTP problem: {message}")]
    #[non_exhaustive]
    Lltp {
        /// What is wrong with it.
        message: String,
    },
    /// The input is not a coverability problem in Mist's `.spec` format,
    /// for the reason given.
    ///
    /// Needs the cargo feature `parse`.
    #[cfg(feature = "parse")]
    #[error("not a .spec problem: {message}")]
    #[non_exhaustive]
    Spec {
        /// What is wrong with it.
        message: String,
    },
    /// The input is not a TPTP problem of propositional logic, for the
    /// reason given.
    ///
    /// Needs the cargo feature `parse`.
    #[cfg(feature = "parse")]
    #[error("not a TPTP problem: {message}")]
    #[non_exhaustive]
    Tptp {
        /// What is wrong with it.
        message: String,
    },
    /// An LLTP or TPTP file has more than one conjecture. A file holds one
    /// sequent, so it has at most one.
    ///
    /// Needs the cargo feature `parse`.
    #[cfg(feature = "parse")]
    #[error("the file has a second conjecture, `{second}`; a file holds one conjecture only")]
    #[non_exhaustive]
    SeveralConjectures {
        /// The name of the second clause with the role `conjecture`.
        second: String,
    },
    /// A name that is none of the names of its kind, such as a mode or a
    /// fragment read from text.
    #[error("unknown {what} `{name}`: {}", or_list(.known))]
    #[non_exhaustive]
    UnknownName {
        /// What the name was to name: `mode`, `fragment`.
        what: &'static str,
        /// The name read.
        name: Box<str>,
        /// Every name of that kind.
        known: &'static [&'static str],
    },
    /// A generated family has no instance of the size asked for.
    #[error(
        "the family {family} has no instance of size {size}: its sizes are {}at least {least}",
        if *.powers_of_two { "the powers of two " } else { "" }
    )]
    #[non_exhaustive]
    FamilySize {
        /// The family's name.
        family: &'static str,
        /// The size asked for.
        size: u32,
        /// The least size it has.
        least: u32,
        /// Whether its sizes are the powers of two.
        powers_of_two: bool,
    },
    /// A generated family has no instance of the index asked for.
    #[error(
        "the family {family} has no instance {index}: it has {instances} per size, numbered from 0"
    )]
    #[non_exhaustive]
    FamilyIndex {
        /// The family's name.
        family: &'static str,
        /// The index asked for.
        index: u32,
        /// How many instances each size has.
        instances: u32,
    },
    /// An option's value is not one the output can take, such as a Rocq
    /// lemma name that is no identifier.
    #[error("{key}: {message}")]
    #[non_exhaustive]
    InvalidOption {
        /// The option, as the settings name it: `rocq.lemma`.
        key: &'static str,
        /// What is wrong with the value.
        message: String,
    },
    /// A document is not of the form it was read as: it is not JSON, or a
    /// key is missing or has another type.
    #[error("not {} {form} of deduxit's wire form: {message}", article(form))]
    #[non_exhaustive]
    Json {
        /// The form read: `sequent`, `proof`, …
        form: &'static str,
        /// What was wrong, as the reader says it.
        message: String,
    },
    /// A document is of a wire level above the ones this build reads.
    #[error("the {form} is of wire level {found}; this build reads levels up to {supported}")]
    #[non_exhaustive]
    UnsupportedVersion {
        /// The form read.
        form: &'static str,
        /// The document's `version`.
        found: u64,
        /// The highest level this build reads, [`wire::LEVEL`](crate::wire::LEVEL).
        supported: u32,
    },
    /// An index in a value read names nothing: it is not below the length
    /// of what it indexes.
    #[error("{}", out_of_bounds(*.space, *.index, *.len))]
    #[non_exhaustive]
    IndexOutOfBounds {
        /// What the index names.
        space: Space,
        /// The index.
        index: usize,
        /// How many there are.
        len: usize,
    },
    /// A term or a proof node names a part that does not come before it.
    /// Every part must come before what uses it.
    #[error("{}", not_topological(*.space, *.index, *.parent))]
    #[non_exhaustive]
    NotTopological {
        /// What the indices name.
        space: Space,
        /// The part named.
        index: usize,
        /// The one that names it.
        parent: usize,
    },
    /// A sequent says that more root formulas stand left of `⊢`
    /// (`antecedents`) than it has (`roots`).
    #[error(
        "the sequent has {} left of ⊢ but {} in all",
        counted(*.antecedents, "formula", "formulas"),
        counted(*.roots, "formula", "formulas")
    )]
    #[non_exhaustive]
    Antecedents {
        /// How many root formulas the sequent says stand left of `⊢`.
        antecedents: usize,
        /// How many root formulas it has.
        roots: usize,
    },
    /// A cut formula was given as a sequent of `formulas` root formulas,
    /// or with cut formulas of its own. A cut takes one formula.
    #[error(
        "a cut formula is one formula, not {}",
        counted(*.formulas, "formula", "formulas")
    )]
    #[non_exhaustive]
    CutFormula {
        /// How many root formulas the sequent given has.
        formulas: usize,
    },
    /// An atom name read from a file or given to a constructor is no
    /// identifier of the text syntax, or is one of its keywords. The
    /// sequent written as text would not read back as itself.
    #[error("the atom name {name:?} {}", crate::name::fault(name))]
    #[non_exhaustive]
    AtomName {
        /// The name.
        name: String,
    },
    /// A symbol of a sequent's first-order tables is not valid, as the
    /// fault says: it is listed twice, used with another number of
    /// arguments than its arity, or both a predicate and a function
    /// symbol.
    #[error("the symbol {name:?} {fault}")]
    #[non_exhaustive]
    Symbol {
        /// The symbol's name.
        name: String,
        /// What is wrong with it.
        fault: SymbolFault,
    },
    /// A root or a cut formula of a sequent, a formula of an ordinary
    /// derivation, or a term put for a bound variable has a bound variable
    /// that no binder of it binds. Every formula of a sequent is closed.
    #[error("term {term} has a bound variable that no binder of it binds")]
    #[non_exhaustive]
    LooseVariable {
        /// The arena index of the root or cut formula.
        term: usize,
    },
    /// The table of predicates of a sequent read from JSON has another
    /// length than its table of atoms. The two tables go in parallel.
    #[error("{predicates} predicates for {atoms} atoms: every atom has its predicate, or none has")]
    #[non_exhaustive]
    Predicates {
        /// The number of predicate entries.
        predicates: usize,
        /// The number of atoms.
        atoms: usize,
    },
    /// The parts of an interactive proof read from a document do not fit
    /// together, as the reason says.
    ///
    /// Needs the cargo feature `interactive`.
    #[cfg(feature = "interactive")]
    #[error("not a proof in progress: {reason}")]
    #[non_exhaustive]
    InconsistentSession {
        /// What does not fit.
        reason: &'static str,
    },
    /// A proof does not prove its conclusion, or its check was refused.
    #[error("{}", check_message(.0))]
    Check(CheckError),
    /// A disproof's refutation does not hold, or rests on the search and
    /// has no check ([`Disproof::check`](crate::linear::Disproof::check)).
    #[error("{0}")]
    Refutation(crate::linear::search::RefutationFault),
    /// A list of links is not a proof structure, or a structure is not a
    /// proof net.
    #[error("not a proof net: {0}")]
    Net(Box<NetError>),
    /// A step of a proof by hand does not apply as asked, in any session:
    /// a linear or an ordinary one, one in a calculus given as data, or a
    /// refutation of clauses by hand. The reason is the session's own.
    #[error("{0}")]
    Step(RefusedStep),
    /// An interactive proof still has this many open goals, so it makes
    /// no proof term.
    ///
    /// Needs the cargo feature `interactive`.
    #[cfg(feature = "interactive")]
    #[error(
        "the proof is not finished: {}",
        if *.count == 1 { "1 goal is open".to_owned() } else { format!("{} goals are open", .count) }
    )]
    #[non_exhaustive]
    OpenGoals {
        /// How many goals are open.
        count: usize,
    },
    /// A proof given to close a goal of an interactive proof is of another
    /// sequent than the session's. The goals name occurrences of the
    /// session's own sequent.
    ///
    /// Needs the cargo feature `interactive`.
    #[cfg(feature = "interactive")]
    #[error("the proof is of another sequent than the session's")]
    ForeignProof,
    /// A proof given to close a goal of a session concludes another goal.
    ///
    /// Needs the cargo feature `interactive`.
    #[cfg(feature = "interactive")]
    #[error("the proof concludes another goal than the one it is to close")]
    GoalMismatch,
    /// A proof of a goal was given where a proof of the sequent is needed.
    /// A proof of a goal is checked against the goal, so it is not wrong,
    /// only not a proof of the sequent.
    #[error("the proof concludes a goal, not the sequent")]
    GoalProof,
    /// A proof carried over to a goal ([`Proof::onto`](crate::linear::proofs::Proof::onto))
    /// concludes other formulas than the goal holds, in any order.
    #[error(
        "the proof's conclusions are not the goal's formulas: {} only in the proof, {} only in the goal",
        listed(proof),
        listed(goal)
    )]
    #[non_exhaustive]
    SequentMismatch {
        /// The formulas the proof concludes that no formula of the goal
        /// matches, as the sequent writes them.
        proof: Vec<String>,
        /// The goal's formulas that no conclusion of the proof matches.
        goal: Vec<String>,
    },
    /// The mode is intuitionistic and the sequent has no intuitionistic
    /// reading. The message names occurrences by number;
    /// [`ShapeError::describe`] names them by formula.
    #[error("not an intuitionistic sequent: {0}")]
    NotIntuitionistic(ShapeError),
    /// Mix was asked for in intuitionistic mode, where it has no form: one
    /// premise of a Mix would have no formula right of `⊢`.
    #[error("Mix has no intuitionistic form: one premise of a Mix would have nothing right of ⊢")]
    IntuitionisticMix,
    /// An ordered mode was asked for with weakening or Mix. No calculus
    /// here has both, since they would let a formula, or a whole premise,
    /// stand anywhere in the order.
    #[error("{mode} mode has no calculus: an ordered mode takes neither weakening nor Mix")]
    #[non_exhaustive]
    OrderedMode {
        /// The mode asked for.
        mode: Mode,
    },
    /// A sequent searched in an ordered mode lies beyond unit-free MLL,
    /// the only fragment decided in the ordered modes.
    #[error("{mode} mode decides unit-free MLL, and the sequent lies in {fragment}")]
    #[non_exhaustive]
    OrderedFragment {
        /// The sequent's fragment.
        fragment: Fragment,
        /// The ordered mode.
        mode: Mode,
    },
    /// A member of a goal lies below a quantifier. A goal is a sequent of
    /// closed formulas, and a subformula below a quantifier may hold the
    /// quantifier's variable, which the goal would leave unbound: a proof
    /// names such a subformula by an instance, with the terms put in. A
    /// member that does not use the variable is refused all the same.
    #[error(
        "member {member} of the goal lies below a quantifier, and a goal takes closed formulas only"
    )]
    #[non_exhaustive]
    GoalBelowQuantifier {
        /// The member's index.
        member: usize,
    },
    /// An intuitionistic goal has this many formulas right of `⊢`. A goal
    /// of intuitionistic linear logic has exactly one.
    #[error("an intuitionistic goal has exactly one formula right of ⊢, not {count}")]
    #[non_exhaustive]
    GoalOutputs {
        /// How many formulas stand right of `⊢`.
        count: usize,
    },
    /// An intuitionistic or minimal sequent has more than one formula
    /// right of `⊢`.
    #[error("an intuitionistic sequent has at most one formula right of ⊢, not {count}")]
    #[non_exhaustive]
    Succedents {
        /// How many formulas stand right of `⊢`.
        count: usize,
    },
    /// The sequent uses connectives outside the fragment that the search
    /// options name.
    #[error("the sequent lies in {detected}, outside {asserted}, the fragment asked for")]
    #[non_exhaustive]
    FragmentMismatch {
        /// The fragment the options name.
        asserted: Fragment,
        /// The fragment the sequent lies in.
        detected: Fragment,
    },
    /// The translation does not decide the logic: the affine one decides
    /// classical logic, the others intuitionistic and minimal logic.
    #[error("the {translation} translation does not decide {logic} logic")]
    #[non_exhaustive]
    Translation {
        /// The translation.
        translation: crate::ordinary::Translation,
        /// The logic.
        logic: crate::ordinary::Logic,
    },
    /// A method of ordinary logic was asked to decide a logic it does not
    /// decide: LJT classical logic, a truth table or a tableau another
    /// logic than classical logic.
    #[error("{} decides {}, not {logic} logic", .method.title(), .method.logics())]
    #[non_exhaustive]
    Logic {
        /// The logic asked for.
        logic: crate::ordinary::Logic,
        /// The method asked.
        method: crate::ordinary::Method,
    },
    /// A method that decides or transforms propositional sequents was given
    /// a first-order one: a formula with a quantifier or a predicate with
    /// arguments. The embedding decides such a sequent.
    #[error("{method} takes propositional sequents only, and this one is first-order")]
    #[non_exhaustive]
    FirstOrder {
        /// The method: `the SAT solver`, `LJT`, `the truth table`, …
        method: &'static str,
    },
    /// A negative translation was asked to carry classical logic into a
    /// logic where its claim does not hold: Kuroda's translation and
    /// Glivenko's into minimal logic, or any into classical logic.
    #[error("{} does not carry classical logic into {logic} logic", .translation.title())]
    #[non_exhaustive]
    NegativeTarget {
        /// The translation.
        translation: crate::ordinary::negative::Translation,
        /// The logic asked for.
        logic: crate::ordinary::Logic,
    },
    /// Glivenko's translation was given a first-order sequent. Glivenko's
    /// theorem fails at first order: `⊢ ∀x. (p(x) ∨ ¬p(x))` is valid
    /// classically, and its double negation is not valid
    /// intuitionistically. Its countermodel is infinite, a world for each
    /// number with a domain that grows, and Rocq proves it
    /// (`chain_excluded_middle` in rocq-deduxit's
    /// `Deduxit.Intuitionistic.FirstOrderKripke`).
    #[error(
        "Glivenko's translation takes propositional sequents only: its theorem fails at first order, \
         where ⊢ ∀x. (p(x) ∨ ¬p(x)) is valid classically and ⊢ ¬¬∀x. (p(x) ∨ ¬p(x)) is not valid \
         intuitionistically, nor is the double-negation shift ⊢ (∀x. ¬¬p(x)) → ¬¬(∀x. p(x)). No \
         finite Kripke model refutes them, since each world of one sees a last world, where every \
         classical theorem holds; the model that does has a world n for each number, with the \
         elements 0 to n, and p(k) true from world k + 1 on. deduxit's Rocq library proves that \
         this model refutes both (chain_excluded_middle and chain_double_negation_shift in \
         Deduxit.Intuitionistic.FirstOrderKripke). Kuroda's translation, which adds ¬¬ after each \
         ∀, carries first-order sequents into intuitionistic logic"
    )]
    GlivenkoFirstOrder,
    /// A partition of a sequent into two halves for an interpolant names
    /// a position outside the sequent or twice, or puts the formula right
    /// of `⊢` into the first half in intuitionistic or minimal logic.
    #[error("not a partition of the sequent: {reason}")]
    #[non_exhaustive]
    Partition {
        /// What is wrong.
        reason: String,
    },
    /// An interpolant was asked of a derivation with a cut. Maehara's
    /// method reads it off a derivation without one, and the derivations
    /// of LJT and of the SAT solver have cuts.
    #[error(
        "the derivation has a cut, and an interpolant is read off a derivation without one; \
         decide the sequent through the embedding, or in classical logic by a tableau"
    )]
    NotCutFree,
    /// An operation does not take the value it was given, or an edit of a
    /// workspace does not apply to the node named.
    #[error("{operation} does not apply: {reason}")]
    #[non_exhaustive]
    NotApplicable {
        /// The operation or the edit: `ordinary.decide`, `detach`.
        operation: Box<str>,
        /// Why not.
        reason: String,
    },
    /// An edit gives a value of its own to a node that a recipe makes.
    #[error(
        "node {node} is made by its recipe and takes no value of its own; change what it is made \
         from, or detach it first"
    )]
    #[non_exhaustive]
    NotGiven {
        /// The node.
        node: u32,
    },
    /// What a transformation claims did not hold where it was computed:
    /// a negative translation changed a verdict, or an interpolant failed
    /// its check. This is a defect of this crate.
    #[error("{claim} does not hold here: {reason}")]
    #[non_exhaustive]
    ClaimFails {
        /// The claim, such as Kolmogorov's translation.
        claim: String,
        /// What was found.
        reason: String,
    },
    /// No engine of this crate decides the fragment in the mode.
    #[error("no engine decides {fragment} in {mode} mode")]
    #[non_exhaustive]
    NoEngine {
        /// The fragment the search was asked for.
        fragment: Fragment,
        /// The mode the search was asked for.
        mode: Mode,
    },
    /// The engine the options force, or the one
    /// [`prove_with`](crate::linear::search::prove_with) runs, does not
    /// take the goal, for the reason given: the goal is beyond its
    /// fragment, outside its modes, not the whole sequent, or not of its
    /// shape.
    #[error("{}", .because.explained(.engine))]
    #[non_exhaustive]
    EngineRefused {
        /// The engine the options force, or the outside engine.
        engine: Decider,
        /// Why it does not take the goal.
        because: NotTaken,
    },
    /// The output has no form for the derivation. Nothing was written.
    ///
    /// Needs the cargo feature `rocq`.
    #[cfg(feature = "rocq")]
    #[error(transparent)]
    NoCertificate(#[from] crate::export::rocq::Unsupported),
    /// A bound, set or default, or the caller's stop ended the call before
    /// it had an answer. With the bound lifted, the call may answer.
    #[error("{0}")]
    Refused(Refusal),
    /// The threads of a parallel search could not be started.
    ///
    /// Needs the cargo feature `parallel`.
    #[cfg(feature = "parallel")]
    #[error("cannot start {threads} search threads: {message}")]
    #[non_exhaustive]
    ThreadPool {
        /// How many threads were asked for.
        threads: usize,
        /// Why they could not be started.
        message: String,
    },
    /// The writer an output went to failed.
    #[error("the writer failed")]
    WriteFailed,
    /// The text given to a renderer is not an SVG document it reads.
    ///
    /// Needs one of the cargo features `png` or `pdf`.
    #[cfg(any(feature = "png", feature = "pdf"))]
    #[error("not an SVG document the renderer reads: {message}")]
    #[non_exhaustive]
    NotSvg {
        /// What the reader of SVG said.
        message: String,
    },
    /// The renderer failed on a document it read, or the document does
    /// not conform to the standard asked for.
    ///
    /// Needs one of the cargo features `png` or `pdf`.
    #[cfg(any(feature = "png", feature = "pdf"))]
    #[error("the renderer failed: {message}")]
    #[non_exhaustive]
    RenderFailed {
        /// What the renderer said.
        message: String,
    },
    /// A PDF/A document needs the date it was made, and none was given.
    ///
    /// Needs the cargo feature `pdf`.
    #[cfg(feature = "pdf")]
    #[error("a PDF/A document needs the date it was made: give pdf::Options::date")]
    NoDate,
    /// A step of cut elimination was asked of a node that is no cut, or of
    /// a proof without a cut.
    #[error("{}", match .node {
        Some(node) => format!("node {node} is no cut"),
        None => "the proof has no cut".to_owned(),
    })]
    #[non_exhaustive]
    NoCut {
        /// The node named, or `None` where the strategy found no cut.
        node: Option<u32>,
    },
    /// The checker rejected the proof that a step of cut elimination made.
    /// This is a defect of this crate, which never returns such a proof.
    #[error("a step of cut elimination made a proof the checker refuses: {0}")]
    ReductionRejected(Box<CheckError>),
    /// The checker rejected the proof that a search found. This is a
    /// defect of the engine that found it, and no verdict on the sequent.
    #[error("{}{}", describe::REJECTED, .0)]
    Rejected(Box<CheckError>),
    /// A proof or a derivation has no lambda-term, for the reason given:
    /// it is classical, or has Mix, an ordered calculus, quantifiers or
    /// open goals ([`Derivation::term`](crate::linear::Derivation::term)).
    #[error("the proof has no lambda-term: {reason}")]
    #[non_exhaustive]
    NoTerm {
        /// Why.
        reason: crate::lambda::NoTerm,
    },
    /// A lambda-term is not well typed in its calculus
    /// ([`Term::check`](crate::lambda::Term::check)), or a text's term is
    /// not ([`Term::parse`](crate::lambda::Term::parse)).
    #[error("the term is not well typed: {reason}")]
    #[non_exhaustive]
    IllTyped {
        /// Why, with the types written out.
        reason: String,
        /// The node of the term that is ill typed, where a term was
        /// checked.
        node: Option<u32>,
        /// The byte range of the text that is ill typed, where a text
        /// was read.
        span: Option<std::ops::Range<u32>>,
    },
    /// A type's terms cannot be counted up to βη-equality as long normal
    /// forms: it has `∨`, `⊥` or `¬`, under which βη-equality identifies
    /// terms that long normal forms tell apart
    /// ([`lambda::enumerate`](crate::lambda::enumerate)).
    #[error(
        "the terms of a type with {connective} are not counted: deduxit counts them for types \
         built from atoms, →, ∧, ↔ and ⊤"
    )]
    #[non_exhaustive]
    NotEnumerable {
        /// The connective, `∨`, `⊥` (with `¬`, which is `A → ⊥`) or a
        /// linear one.
        connective: &'static str,
    },
    /// A sequent is valid by a clausal proof or its truth table, where a
    /// derivation is needed: to draw or export it, or to read it as a
    /// lambda-term
    /// ([`Evidence::derivation`](crate::ordinary::Evidence::derivation)).
    #[error(
        "the sequent is valid by {evidence}, which is no derivation; the method embedding gives \
         the derivation of LK"
    )]
    #[non_exhaustive]
    NoDerivation {
        /// What the sequent is valid by: `a checked clausal proof`, `its
        /// truth table`.
        evidence: &'static str,
    },
    /// A sequent is valid by the checked proof of its image, whose
    /// derivation of LK or LJ was not built (a bound or the stop refused
    /// it), where a derivation is needed
    /// ([`Evidence::derivation`](crate::ordinary::Evidence::derivation)).
    #[error(
        "the sequent is valid by the checked proof of its image, whose derivation was not built; \
         raise the derivation limit or the time limit to build it"
    )]
    NotBuilt,
    /// A derivation read back from a linear proof is not one of LK or LJ,
    /// for the reason given. This is a defect of this crate.
    #[error("the proof read back is not a derivation of {calculus}: {reason}")]
    #[non_exhaustive]
    ReadBack {
        /// LK or LJ.
        calculus: &'static str,
        /// What is wrong, and at which inference.
        reason: String,
    },
    /// A Kripke model an engine found does not refute the sequent it was
    /// found for, for the reason given. This is a defect of the engine.
    #[error("the Kripke model does not refute the sequent: {reason}")]
    #[non_exhaustive]
    Countermodel {
        /// What fails, and at which world.
        reason: String,
        /// The world at fault, where one is.
        world: Option<u32>,
    },
    /// A Kripke model fails its check: it is no model of the logic, or it
    /// does not refute the sequent it is said to refute.
    #[error("the Kripke model is wrong: {reason}")]
    #[non_exhaustive]
    InvalidModel {
        /// What fails, and at which world.
        reason: String,
        /// The world at fault, where one is: the world that breaks a
        /// condition of the logic or of the frame, or the model's world
        /// where the sequent is not refuted there.
        world: Option<u32>,
    },
    /// A rule file is no calculus: a name it uses is not declared, a
    /// pattern is ill sorted, or a rule cannot be matched without a
    /// search.
    #[error("the rule file is no calculus: {reason}")]
    #[non_exhaustive]
    InvalidCalculus {
        /// What is wrong, and in which rule.
        reason: String,
        /// The rule at fault, by name, where one is.
        rule: Option<Box<str>>,
    },
    /// A derivation is none of the calculus it was checked against. The
    /// verdict is about that calculus alone.
    #[error("not a derivation in the calculus {calculus}: {reason}")]
    #[non_exhaustive]
    InvalidDerivation {
        /// The calculus's name.
        calculus: Box<str>,
        /// What fails, and at which node.
        reason: String,
        /// The node at fault, counted from 0 in the derivation's order,
        /// where one is: a rule file's node, an inference of LK or LJ.
        node: Option<u32>,
    },
    /// A refutation of clauses is wrong: a resolvent that is not one, an
    /// addition that does not follow by unit propagation, or no empty
    /// clause.
    #[error("the refutation is wrong{}: {reason}", step.map_or(String::new(), |s| format!(" at step {s}")))]
    #[non_exhaustive]
    InvalidClauseRefutation {
        /// The step, counted from 1, where one is at fault.
        step: Option<u64>,
        /// What is wrong.
        reason: String,
    },
    /// A file of clauses or of a clausal proof (DIMACS, DRAT, LRAT) is not
    /// of its format.
    #[error("line {at}: {reason}")]
    #[non_exhaustive]
    ClauseFile {
        /// The line, counted from 1, or for a binary proof the byte.
        at: u64,
        /// What is wrong.
        reason: String,
    },
    /// An instance table given to a proof
    /// ([`Proof::with_instances`](crate::linear::Proof::with_instances))
    /// is not well formed, or was made for another sequent. A table read
    /// from a proof's JSON is that document's error ([`Error::Json`]).
    #[error("not an instance table of the proof's sequent: {message}")]
    #[non_exhaustive]
    InstanceTable {
        /// What is wrong.
        message: String,
    },
    /// A step of a proof in progress in a calculus given as data needs
    /// values the goal leaves open: the variables and contexts named.
    #[error("the step needs {} given: what the goal leaves open", .needs.join(", "))]
    #[non_exhaustive]
    StepNeeds {
        /// The variables and contexts, by name.
        needs: Vec<String>,
    },
    /// A derivation cannot be written as a Fitch proof: no order of its
    /// lines keeps every subproof together under its hypotheses with the
    /// line it concludes last, for the reason given. It may still be drawn
    /// as a tree.
    #[error("no Fitch proof: {reason}")]
    #[non_exhaustive]
    NotFitch {
        /// Why.
        reason: String,
    },
    /// A node's sequent has another number of zones than its
    /// derivation's sequents.
    #[error("the sequent has {found} zones; the derivation's sequents have {zones}")]
    #[non_exhaustive]
    Zones {
        /// The zones of the node's sequent.
        found: usize,
        /// The zones of the derivation's sequents.
        zones: usize,
    },
    /// A finite structure cannot interpret the sequent it is said to
    /// refute, or does not refute it.
    #[error("the finite structure is wrong: {reason}")]
    #[non_exhaustive]
    InvalidStructure {
        /// What fails.
        reason: String,
        /// The world at fault in a Kripke model with growing domains,
        /// where one is.
        world: Option<u32>,
        /// The constant, function symbol or predicate whose
        /// interpretation is at fault, by name, where one is.
        symbol: Option<Box<str>>,
    },
    /// The parts given to build a lambda-term
    /// ([`Term::from_parts`](crate::lambda::Term::from_parts)) are no
    /// term, for the reason given: an index names nothing, a node names
    /// one after it, or a typed term lacks a type. A document of those
    /// parts is that document's error ([`Error::Json`]).
    #[error("not a lambda-term: {reason}")]
    #[non_exhaustive]
    MalformedTerm {
        /// What is wrong.
        reason: String,
    },
}

/// What sort of failure an [`Error`](enum@Error) is.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize),
    serde(rename_all = "snake_case")
)]
pub enum ErrorKind {
    /// The input is not what it claims to be: no sequent, or indices that
    /// do not fit.
    Malformed,
    /// A verdict: the proof, net, step or session is not what it claims.
    Invalid,
    /// No verdict: the call asks for more than this build, engine, kernel
    /// or reader does.
    Unsupported,
    /// No verdict: a bound, set or default, refused the call. With the
    /// bound lifted, the call may answer.
    Limit,
    /// No verdict: the caller's stop ended the call.
    Stopped,
    /// The environment failed: threads, the writer, the renderer.
    Failed,
    /// A check of the library's own result failed: a defect to report.
    Defect,
}

impl ErrorKind {
    /// Returns whether the call was refused without a verdict: neither the
    /// input nor a claim about it is at fault.
    pub const fn is_refusal(self) -> bool {
        matches!(self, Self::Unsupported | Self::Limit | Self::Stopped)
    }

    /// Returns the kind's name, as the wire form writes it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Malformed => "malformed",
            Self::Invalid => "invalid",
            Self::Unsupported => "unsupported",
            Self::Limit => "limit",
            Self::Stopped => "stopped",
            Self::Failed => "failed",
            Self::Defect => "defect",
        }
    }
}

impl std::fmt::Display for ErrorKind {
    /// Writes the kind's name.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// Returns formulas joined by commas, or "nothing" for none: one side of
/// an [`Error::SequentMismatch`].
fn listed(formulas: &[String]) -> String {
    if formulas.is_empty() {
        "nothing".to_owned()
    } else {
        formulas.join(", ")
    }
}

impl Error {
    /// Every code an error of this crate may have.
    pub const CODES: &'static [&'static str] = &[
        "parse",
        "lltp",
        "spec",
        "tptp",
        "several_conjectures",
        "unknown_name",
        "family_size",
        "family_index",
        "invalid_option",
        "json",
        "unsupported_version",
        "index_out_of_bounds",
        "not_topological",
        "antecedents",
        "cut_formula",
        "atom_name",
        "inconsistent_session",
        "invalid_proof",
        "invalid_refutation",
        "uncertified",
        "invalid_net",
        "no_nets",
        "step",
        "open_goals",
        "foreign_proof",
        "goal_mismatch",
        "goal_proof",
        "sequent_mismatch",
        "not_intuitionistic",
        "intuitionistic_mix",
        "ordered_mode",
        "symbol",
        "loose_variable",
        "predicates",
        "ordered_fragment",
        "goal_below_quantifier",
        "goal_outputs",
        "succedents",
        "fragment_mismatch",
        "translation",
        "logic",
        "first_order",
        "negative_target",
        "glivenko_first_order",
        "partition",
        "not_cut_free",
        "not_applicable",
        "not_given",
        "claim_fails",
        "no_engine",
        "engine_refused",
        "no_certificate",
        "stopped",
        "memory_limit",
        "too_many_occurrences",
        "too_many_terms",
        "output_too_large",
        "work_limit",
        "too_many_pixels",
        "too_many_atoms",
        "workspace_limit",
        "elimination_limit",
        "index_limit",
        "form_too_large",
        "thread_pool",
        "write_failed",
        "not_svg",
        "render_failed",
        "no_date",
        "rejected",
        "read_back",
        "countermodel",
        "invalid_model",
        "invalid_calculus",
        "invalid_derivation",
        "zones",
        "invalid_clause_refutation",
        "clause_file",
        "instance_table",
        "step_needs",
        "not_fitch",
        "no_term",
        "ill_typed",
        "not_enumerable",
        "no_derivation",
        "not_built",
        "no_cut",
        "reduction_rejected",
        "invalid_structure",
        "malformed_term",
    ];

    /// Returns what sort of failure this is. A wrapped error answers with
    /// its own kind, so a refused check is a refusal.
    pub fn kind(&self) -> ErrorKind {
        use ErrorKind::*;
        match self {
            #[cfg(feature = "parse")]
            Self::Parse(_)
            | Self::Lltp { .. }
            | Self::Spec { .. }
            | Self::Tptp { .. }
            | Self::SeveralConjectures { .. } => Malformed,
            Self::UnknownName { .. } | Self::InvalidOption { .. } | Self::Json { .. } => Malformed,
            Self::FamilySize { .. } | Self::FamilyIndex { .. } => Malformed,
            Self::UnsupportedVersion { .. } => Unsupported,
            Self::IndexOutOfBounds { .. }
            | Self::NotTopological { .. }
            | Self::Antecedents { .. }
            | Self::CutFormula { .. }
            | Self::AtomName { .. }
            | Self::Symbol { .. }
            | Self::LooseVariable { .. }
            | Self::Predicates { .. } => Malformed,
            #[cfg(feature = "interactive")]
            Self::InconsistentSession { .. } => Malformed,
            Self::Check(CheckError::Invalid(_)) => Invalid,
            Self::Check(CheckError::Refused(refused)) => refusal_kind(&refused.refusal),
            Self::Refutation(crate::linear::search::RefutationFault::Uncertified { .. }) => {
                Unsupported
            }
            Self::Refutation(_) => Invalid,
            Self::Net(error) => error.kind(),
            Self::Step(_) => Invalid,
            #[cfg(feature = "interactive")]
            Self::OpenGoals { .. } | Self::ForeignProof | Self::GoalMismatch => Invalid,
            Self::GoalProof => Unsupported,
            Self::SequentMismatch { .. }
            | Self::InvalidModel { .. }
            | Self::InvalidStructure { .. }
            | Self::InvalidDerivation { .. } => Invalid,
            Self::InvalidCalculus { .. } | Self::Zones { .. } | Self::StepNeeds { .. } => Malformed,
            Self::InvalidClauseRefutation { .. } => Invalid,
            Self::ClauseFile { .. } | Self::InstanceTable { .. } | Self::MalformedTerm { .. } => {
                Malformed
            }
            Self::NotFitch { .. } => Unsupported,
            Self::NotIntuitionistic(_)
            | Self::IntuitionisticMix
            | Self::OrderedMode { .. }
            | Self::OrderedFragment { .. }
            | Self::GoalBelowQuantifier { .. }
            | Self::GoalOutputs { .. }
            | Self::Succedents { .. }
            | Self::FragmentMismatch { .. }
            | Self::Translation { .. }
            | Self::Logic { .. }
            | Self::FirstOrder { .. }
            | Self::NegativeTarget { .. }
            | Self::GlivenkoFirstOrder
            | Self::NotCutFree
            | Self::NoEngine { .. }
            | Self::EngineRefused { .. } => Unsupported,
            Self::NotApplicable { .. } | Self::NotGiven { .. } => Malformed,
            Self::Partition { .. } => Malformed,
            Self::ClaimFails { .. } => Defect,
            #[cfg(feature = "rocq")]
            Self::NoCertificate(_) => Unsupported,
            Self::Refused(refusal) => refusal_kind(refusal),
            #[cfg(feature = "parallel")]
            Self::ThreadPool { .. } => Failed,
            Self::WriteFailed => Failed,
            #[cfg(any(feature = "png", feature = "pdf"))]
            Self::NotSvg { .. } => Malformed,
            #[cfg(any(feature = "png", feature = "pdf"))]
            Self::RenderFailed { .. } => Failed,
            #[cfg(feature = "pdf")]
            Self::NoDate => Malformed,
            Self::Rejected(_)
            | Self::ReadBack { .. }
            | Self::Countermodel { .. }
            | Self::ReductionRejected(_) => Defect,
            Self::NoCut { .. } => Unsupported,
            Self::NoTerm { .. } | Self::NoDerivation { .. } => Unsupported,
            Self::IllTyped { .. } => Invalid,
            Self::NotEnumerable { .. } => Unsupported,
            Self::NotBuilt => Limit,
        }
    }

    /// Returns the stable name of the error that a program branches on, in
    /// place of the English text: one of [`CODES`](Self::CODES).
    pub fn code(&self) -> &'static str {
        match self {
            #[cfg(feature = "parse")]
            Self::Parse(_) => "parse",
            #[cfg(feature = "parse")]
            Self::Lltp { .. } => "lltp",
            #[cfg(feature = "parse")]
            Self::Spec { .. } => "spec",
            #[cfg(feature = "parse")]
            Self::Tptp { .. } => "tptp",
            #[cfg(feature = "parse")]
            Self::SeveralConjectures { .. } => "several_conjectures",
            Self::UnknownName { .. } => "unknown_name",
            Self::FamilySize { .. } => "family_size",
            Self::FamilyIndex { .. } => "family_index",
            Self::InvalidOption { .. } => "invalid_option",
            Self::Json { .. } => "json",
            Self::UnsupportedVersion { .. } => "unsupported_version",
            Self::IndexOutOfBounds { .. } => "index_out_of_bounds",
            Self::NotTopological { .. } => "not_topological",
            Self::Antecedents { .. } => "antecedents",
            Self::CutFormula { .. } => "cut_formula",
            Self::AtomName { .. } => "atom_name",
            Self::Symbol { .. } => "symbol",
            Self::LooseVariable { .. } => "loose_variable",
            Self::Predicates { .. } => "predicates",
            #[cfg(feature = "interactive")]
            Self::InconsistentSession { .. } => "inconsistent_session",
            Self::Check(CheckError::Invalid(_)) => "invalid_proof",
            Self::Check(CheckError::Refused(refused)) => refused.refusal.code(),
            Self::Refutation(crate::linear::search::RefutationFault::Uncertified { .. }) => {
                "uncertified"
            }
            Self::Refutation(_) => "invalid_refutation",
            Self::Net(error) => error.code(),
            Self::Step(_) => "step",
            #[cfg(feature = "interactive")]
            Self::OpenGoals { .. } => "open_goals",
            #[cfg(feature = "interactive")]
            Self::ForeignProof => "foreign_proof",
            #[cfg(feature = "interactive")]
            Self::GoalMismatch => "goal_mismatch",
            Self::GoalProof => "goal_proof",
            Self::SequentMismatch { .. } => "sequent_mismatch",
            Self::NotIntuitionistic(_) => "not_intuitionistic",
            Self::IntuitionisticMix => "intuitionistic_mix",
            Self::OrderedMode { .. } => "ordered_mode",
            Self::OrderedFragment { .. } => "ordered_fragment",
            Self::GoalBelowQuantifier { .. } => "goal_below_quantifier",
            Self::GoalOutputs { .. } => "goal_outputs",
            Self::Succedents { .. } => "succedents",
            Self::FragmentMismatch { .. } => "fragment_mismatch",
            Self::Translation { .. } => "translation",
            Self::Logic { .. } => "logic",
            Self::FirstOrder { .. } => "first_order",
            Self::NegativeTarget { .. } => "negative_target",
            Self::GlivenkoFirstOrder => "glivenko_first_order",
            Self::Partition { .. } => "partition",
            Self::NotCutFree => "not_cut_free",
            Self::NotApplicable { .. } => "not_applicable",
            Self::NotGiven { .. } => "not_given",
            Self::ClaimFails { .. } => "claim_fails",
            Self::NoEngine { .. } => "no_engine",
            Self::EngineRefused { .. } => "engine_refused",
            #[cfg(feature = "rocq")]
            Self::NoCertificate(_) => "no_certificate",
            Self::Refused(refusal) => refusal.code(),
            #[cfg(feature = "parallel")]
            Self::ThreadPool { .. } => "thread_pool",
            Self::WriteFailed => "write_failed",
            #[cfg(any(feature = "png", feature = "pdf"))]
            Self::NotSvg { .. } => "not_svg",
            #[cfg(any(feature = "png", feature = "pdf"))]
            Self::RenderFailed { .. } => "render_failed",
            #[cfg(feature = "pdf")]
            Self::NoDate => "no_date",
            Self::Rejected(_) => "rejected",
            Self::ReadBack { .. } => "read_back",
            Self::Countermodel { .. } => "countermodel",
            Self::InvalidModel { .. } => "invalid_model",
            Self::InvalidStructure { .. } => "invalid_structure",
            Self::InvalidCalculus { .. } => "invalid_calculus",
            Self::InvalidDerivation { .. } => "invalid_derivation",
            Self::Zones { .. } => "zones",
            Self::InvalidClauseRefutation { .. } => "invalid_clause_refutation",
            Self::ClauseFile { .. } => "clause_file",
            Self::InstanceTable { .. } => "instance_table",
            Self::StepNeeds { .. } => "step_needs",
            Self::NotFitch { .. } => "not_fitch",
            Self::NoCut { .. } => "no_cut",
            Self::NoTerm { .. } => "no_term",
            Self::IllTyped { .. } => "ill_typed",
            Self::NotEnumerable { .. } => "not_enumerable",
            Self::NoDerivation { .. } => "no_derivation",
            Self::NotBuilt => "not_built",
            Self::ReductionRejected(_) => "reduction_rejected",
            Self::MalformedTerm { .. } => "malformed_term",
        }
    }

    /// Returns the settings key whose bound refused the call, which a front
    /// end maps to its flag. `None` for every error that a bound did not
    /// cause.
    pub fn setting(&self) -> Option<&'static str> {
        match self {
            Self::Refused(refusal) => refusal.setting(),
            Self::Check(CheckError::Refused(refused)) => refused.refusal.setting(),
            Self::Net(error) => match error.as_ref() {
                NetError::Refused { refusal } => refusal.setting(),
                _ => None,
            },
            _ => None,
        }
    }

    /// Returns whether the call was refused without a verdict, as
    /// [`ErrorKind::is_refusal`] says of the error's kind.
    pub fn is_refusal(&self) -> bool {
        self.kind().is_refusal()
    }
    /// Returns the error of `name`, which is none of the names `known` of
    /// its kind `what` (`format`, `mode`): what a front end answers for a
    /// word it reads itself, in the library's form, code `unknown_name`
    /// with the names known in its `details`.
    pub fn unknown_name(
        what: &'static str,
        name: impl Into<Box<str>>,
        known: &'static [&'static str],
    ) -> Self {
        Self::UnknownName {
            what,
            name: name.into(),
            known,
        }
    }

    /// Returns the error of a document a front end reads itself that is
    /// not of the form `form` it was read as, for the reason `message`:
    /// code `json`, as the library's readers answer.
    pub fn json(form: &'static str, message: impl Into<String>) -> Self {
        Self::Json {
            form,
            message: message.into(),
        }
    }

    /// Returns the error of an option or argument `key` whose value a call
    /// does not take, for the reason `message`: code `invalid_option`.
    pub fn invalid_option(key: &'static str, message: impl Into<String>) -> Self {
        Self::InvalidOption {
            key,
            message: message.into(),
        }
    }
}

/// The kind of an error that a refusal makes.
pub(crate) const fn refusal_kind(refusal: &Refusal) -> ErrorKind {
    match refusal {
        Refusal::Stopped { .. } => ErrorKind::Stopped,
        _ => ErrorKind::Limit,
    }
}

/// Returns the indefinite article of a form's name: `an` before a
/// vowel (`an ordinary outcome`, `an intuitionistic sequent`), `a`
/// otherwise. Every form's name starts with a letter sounded as written.
fn article(form: &str) -> &'static str {
    match form.chars().next() {
        Some('a' | 'e' | 'i' | 'o' | 'u' | 'A' | 'E' | 'I' | 'O' | 'U') => "an",
        _ => "a",
    }
}

/// Lists names as prose: `a, b or c`.
fn or_list(names: &[&str]) -> String {
    match names.split_last() {
        None => String::new(),
        Some((last, [])) => (*last).to_owned(),
        Some((last, rest)) => format!("{} or {last}", rest.join(", ")),
    }
}

/// The message of an index that names nothing.
fn out_of_bounds(space: Space, index: usize, len: usize) -> String {
    match space {
        Space::Atom => format!(
            "a term refers to atom {index}, but the atom list has {}",
            counted(len, "name", "names")
        ),
        Space::Term => format!(
            "index {index} names no term: there {} {}",
            if len == 1 { "is" } else { "are" },
            counted(len, "term", "terms")
        ),
        Space::Node => format!(
            "index {index} names no node: there {} {}",
            if len == 1 { "is" } else { "are" },
            counted(len, "node", "nodes")
        ),
        Space::Occurrence => format!(
            "a proof node refers to occurrence {index}, but the sequent has {}",
            counted(len, "occurrence", "occurrences")
        ),
        _ => format!(
            "an index names {index}, but there {} {}",
            if len == 1 { "is" } else { "are" },
            counted(len, space.singular(), space.plural())
        ),
    }
}

/// Writes a count with the noun that agrees with it: `1 goal`, `2 goals`.
pub(crate) fn counted<N>(count: N, one: &str, many: &str) -> String
where
    N: Copy + std::fmt::Display + TryInto<u64>,
{
    let noun = if count.try_into().ok() == Some(1) {
        one
    } else {
        many
    };
    format!("{count} {noun}")
}

/// The message of a part that names a part after it.
fn not_topological(space: Space, index: usize, parent: usize) -> String {
    match space {
        Space::Node => format!(
            "proof node {parent} has premise {index}, but a premise must come before the nodes \
             that use it"
        ),
        _ => format!(
            "term {parent} refers to term {index}, but a subterm must come before the terms that \
             use it"
        ),
    }
}

/// The message of a checker's error. A fault of the proof starts with
/// "invalid proof: "; a refusal's message is its own.
fn check_message(error: &CheckError) -> String {
    match error {
        CheckError::Invalid(_) => format!("{INVALID_PROOF}{error}"),
        CheckError::Refused(_) => error.to_string(),
    }
}

impl From<CheckError> for Error {
    /// Wraps the checker's error, a fault and a refusal alike.
    fn from(error: CheckError) -> Self {
        Self::Check(error)
    }
}

impl From<NetError> for Error {
    /// Wraps the structure's error.
    fn from(error: NetError) -> Self {
        Self::Net(Box::new(error))
    }
}

impl From<ShapeError> for Error {
    /// Wraps why the sequent has no intuitionistic reading.
    fn from(error: ShapeError) -> Self {
        Self::NotIntuitionistic(error)
    }
}

#[cfg(feature = "interactive")]
impl From<crate::linear::proofs::StepError> for Error {
    /// Wraps the linear session's refusal of a step.
    fn from(error: crate::linear::proofs::StepError) -> Self {
        Self::Step(RefusedStep::Linear(error))
    }
}

#[cfg(feature = "interactive")]
impl From<crate::ordinary::StepError> for Error {
    /// Wraps the ordinary session's refusal of a step.
    fn from(error: crate::ordinary::StepError) -> Self {
        Self::Step(RefusedStep::Ordinary(error))
    }
}

impl From<StepFault> for Error {
    /// Wraps why a calculus given as data, or a refutation by hand,
    /// refuses a step.
    fn from(fault: StepFault) -> Self {
        Self::Step(RefusedStep::Calculus(Box::new(fault)))
    }
}

impl From<Refusal> for Error {
    /// Wraps the refusal.
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

impl From<std::fmt::Error> for Error {
    /// The writer failed.
    fn from(_: std::fmt::Error) -> Self {
        Self::WriteFailed
    }
}

#[cfg(feature = "parse")]
impl From<ParseError> for Error {
    /// Wraps where and why the text is not a sequent.
    fn from(error: ParseError) -> Self {
        Self::Parse(Box::new(error))
    }
}

/// What [`Error::Check`] says before the checker's fault.
const INVALID_PROOF: &str = "invalid proof: ";

/// Errors stay small enough to pass by value in a `Result`.
const _: () = assert!(size_of::<Error>() <= 64);

/// Errors cross threads and outlive the call that made them.
const _: fn() = || {
    /// Compiles only for a type that is `Send`, `Sync` and `'static`.
    const fn shared<T: Send + Sync + 'static>() {}
    shared::<Error>();
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// One error of every variant, and of every code a wrapped type
    /// gives.
    fn samples() -> Vec<Error> {
        use crate::limits::Phase;
        use crate::linear::occurrences::{Member, OccId};
        use crate::linear::proofs::{Fault, Invalid, ProofNode, ProofNodeId, Refused};
        let refusals = [
            Refusal::stopped(Phase::Search),
            Refusal::memory(Phase::Search, 1, None),
            Refusal::Occurrences {
                occurrences: 2,
                limit: 1,
            },
            Refusal::Terms { terms: 2, limit: 1 },
            Refusal::Output {
                what: "derivation",
                estimate_bytes: 2,
                limit_bytes: 1,
                least_bytes: None,
            },
            Refusal::work(1),
            Refusal::Pixels {
                pixels: 2,
                limit: 1,
            },
            Refusal::Elimination {
                what: crate::limits::Bound::Steps,
                limit: 1,
            },
            Refusal::Atoms { atoms: 2, limit: 1 },
            Refusal::Form {
                occurrences: 2,
                limit: 1,
            },
            Refusal::Workspace {
                what: crate::limits::Held::Nodes,
                count: 2,
                limit: 1,
            },
            Refusal::Index {
                what: Space::Node,
                count: 2,
                most: 1,
            },
        ];
        let invalid = CheckError::Invalid(Box::new(Invalid {
            node: ProofNodeId::new(0),
            rule: ProofNode::One(Member::from(OccId::new(0))),
            premises: Vec::new(),
            fault: Fault::NotDual,
        }));
        let message = String::new;
        let mut samples = vec![
            Error::UnknownName {
                what: "mode",
                name: "x".into(),
                known: &[],
            },
            Error::InvalidOption {
                key: "typst",
                message: message(),
            },
            Error::Json {
                form: "sequent",
                message: message(),
            },
            Error::UnsupportedVersion {
                form: "sequent",
                found: 2,
                supported: 1,
            },
            Error::IndexOutOfBounds {
                space: Space::Term,
                index: 1,
                len: 1,
            },
            Error::NotTopological {
                space: Space::Term,
                index: 1,
                parent: 0,
            },
            Error::Antecedents {
                antecedents: 2,
                roots: 1,
            },
            Error::CutFormula { formulas: 2 },
            Error::AtomName { name: "par".into() },
            Error::Symbol {
                name: "p".into(),
                fault: SymbolFault::Role,
            },
            Error::Predicates {
                predicates: 1,
                atoms: 2,
            },
            Error::LooseVariable { term: 3 },
            Error::Check(invalid.clone()),
            Error::Check(CheckError::Refused(Refused {
                node: ProofNodeId::new(0),
                refusal: refusals[0].clone(),
            })),
            Error::Refutation(crate::linear::search::RefutationFault::Satisfied),
            Error::Refutation(crate::linear::search::RefutationFault::Uncertified {
                kind: "exhausted",
            }),
            Error::GoalProof,
            Error::SequentMismatch {
                proof: vec!["A ⊗ B".into()],
                goal: Vec::new(),
            },
            Error::NotIntuitionistic(ShapeError::NoGoal),
            Error::IntuitionisticMix,
            Error::OrderedMode {
                mode: Mode::CYCLIC.with_mix(),
            },
            Error::OrderedFragment {
                fragment: Fragment::MALL,
                mode: Mode::CYCLIC,
            },
            Error::GoalBelowQuantifier { member: 2 },
            Error::GoalOutputs { count: 2 },
            Error::Succedents { count: 2 },
            Error::FragmentMismatch {
                asserted: Fragment::MLL,
                detected: Fragment::LL,
            },
            Error::Translation {
                translation: crate::ordinary::Translation::Affine,
                logic: crate::ordinary::Logic::Intuitionistic,
            },
            Error::Logic {
                logic: crate::ordinary::Logic::Classical,
                method: crate::ordinary::Method::Ljt,
            },
            Error::FirstOrder {
                method: "the SAT solver",
            },
            Error::NegativeTarget {
                translation: crate::ordinary::negative::Translation::Kuroda,
                logic: crate::ordinary::Logic::Minimal,
            },
            Error::GlivenkoFirstOrder,
            Error::Partition { reason: message() },
            Error::NotCutFree,
            Error::NotApplicable {
                operation: "detach".into(),
                reason: message(),
            },
            Error::NotGiven { node: 1 },
            Error::ClaimFails {
                claim: "Kolmogorov's translation".into(),
                reason: message(),
            },
            Error::NoEngine {
                fragment: Fragment::LL,
                mode: Mode::CLASSICAL,
            },
            Error::EngineRefused {
                engine: Engine::Net.into(),
                because: NotTaken::Goal,
            },
            Error::WriteFailed,
            Error::Rejected(Box::new(invalid.clone())),
            Error::ReductionRejected(Box::new(invalid)),
            Error::NoCut { node: Some(3) },
            Error::NoTerm {
                reason: crate::lambda::NoTerm::Classical,
            },
            Error::NoDerivation { evidence: "x" },
            Error::NotEnumerable { connective: "∨" },
            Error::IllTyped {
                reason: message(),
                node: Some(0),
                span: None,
            },
            Error::NotBuilt,
            Error::ReadBack {
                calculus: "LK",
                reason: message(),
            },
            Error::Countermodel {
                reason: message(),
                world: Some(0),
            },
            Error::InvalidModel {
                reason: message(),
                world: Some(0),
            },
            Error::InvalidStructure {
                reason: message(),
                world: None,
                symbol: Some("f".into()),
            },
            Error::InvalidCalculus {
                reason: message(),
                rule: Some("∧I".into()),
            },
            Error::InvalidDerivation {
                calculus: "LK".into(),
                reason: message(),
                node: Some(0),
            },
            Error::Zones { found: 1, zones: 2 },
            Error::Step(RefusedStep::Calculus(Box::new(StepFault::Check {
                reason: message(),
            }))),
            Error::InvalidClauseRefutation {
                step: Some(1),
                reason: message(),
            },
            Error::ClauseFile {
                at: 1,
                reason: message(),
            },
            Error::InstanceTable { message: message() },
            Error::StepNeeds {
                needs: vec!["C".to_owned()],
            },
            Error::NotFitch { reason: message() },
            Error::MalformedTerm { reason: message() },
        ];
        let vertex = crate::linear::nets::VertexId::new(0);
        let nets = [
            NetError::NoVertex {
                vertex: 1,
                vertices: 1,
            },
            NetError::NotLiteral { vertex },
            NetError::NotDual {
                x: vertex,
                y: vertex,
            },
            NetError::LinkedTwice { vertex },
            NetError::Unlinked { vertex },
            NetError::Empty,
            NetError::SwitchingCycle {
                cycle: vec![vertex],
            },
            NetError::Disconnected {
                parts: vec![vec![vertex]],
            },
            NetError::DirectedCycle {
                cycle: vec![vertex],
            },
            NetError::NoDominator {
                implication: vertex,
                path: vec![vertex],
            },
            NetError::Crossing {
                links: [(vertex, vertex), (vertex, vertex)],
            },
            NetError::NotIntuitionistic {
                shape: ShapeError::NoGoal,
            },
            NetError::Fragment {
                fragment: Fragment::LL,
            },
            NetError::Mode {
                mode: Mode::CLASSICAL.with_affine(),
            },
            NetError::Rule {
                node: ProofNodeId::new(0),
                rule: "wk",
            },
            NetError::Placement {
                vertex,
                fault: crate::linear::nets::Placement::Premise,
            },
            NetError::Unattached { vertex },
            NetError::InBox {
                door: vertex,
                error: Box::new(NetError::Empty),
            },
            NetError::NotMell {
                fragment: Fragment::LL,
                mode: Mode::INTUITIONISTIC,
            },
            NetError::NoCut {
                vertex: Some(vertex),
            },
            NetError::Reduction {
                error: Box::new(NetError::Empty),
            },
            NetError::Refused {
                refusal: refusals[1].clone(),
            },
        ];
        samples.extend(nets.into_iter().map(|error| Error::Net(Box::new(error))));
        samples.extend(refusals.into_iter().map(Error::Refused));
        #[cfg(feature = "parse")]
        samples.extend([
            Error::Parse(Box::new(ParseError::spanning("(", 1..1, &["a formula"]))),
            Error::Lltp { message: message() },
            Error::Spec { message: message() },
            Error::Tptp { message: message() },
            Error::SeveralConjectures { second: message() },
        ]);
        samples.extend([
            Error::FamilySize {
                family: "chain",
                size: 0,
                least: 1,
                powers_of_two: false,
            },
            Error::FamilyIndex {
                family: "contraction",
                index: 2,
                instances: 2,
            },
        ]);
        #[cfg(feature = "interactive")]
        samples.extend([
            Error::InconsistentSession { reason: "" },
            Error::Step(RefusedStep::Linear(
                crate::linear::proofs::StepError::NoGoal {
                    goal: crate::session::GoalId::new(0),
                },
            )),
            Error::OpenGoals { count: 1 },
            Error::ForeignProof,
            Error::GoalMismatch,
        ]);
        #[cfg(feature = "rocq")]
        samples.push(Error::NoCertificate(crate::export::rocq::Unsupported::Mix));
        #[cfg(feature = "parallel")]
        samples.push(Error::ThreadPool {
            threads: 2,
            message: message(),
        });
        #[cfg(any(feature = "png", feature = "pdf"))]
        samples.extend([
            Error::NotSvg { message: message() },
            Error::RenderFailed { message: message() },
        ]);
        #[cfg(feature = "pdf")]
        samples.push(Error::NoDate);
        samples
    }

    /// Names every variant without a wildcard, and those of the wrapped
    /// refusals and net errors, so that a variant added later fails to
    /// compile here, next to the samples where it needs one.
    fn variant(error: &Error) {
        match error {
            Error::Net(net) => match net.as_ref() {
                NetError::Refused { refusal } => refused(refusal),
                NetError::NoVertex { .. }
                | NetError::NotLiteral { .. }
                | NetError::NotDual { .. }
                | NetError::LinkedTwice { .. }
                | NetError::Unlinked { .. }
                | NetError::Empty
                | NetError::SwitchingCycle { .. }
                | NetError::Disconnected { .. }
                | NetError::DirectedCycle { .. }
                | NetError::NoDominator { .. }
                | NetError::Crossing { .. }
                | NetError::NotIntuitionistic { .. }
                | NetError::Fragment { .. }
                | NetError::Mode { .. }
                | NetError::Rule { .. }
                | NetError::Placement { .. }
                | NetError::Unattached { .. }
                | NetError::InBox { .. }
                | NetError::NotMell { .. }
                | NetError::NoCut { .. }
                | NetError::Reduction { .. } => {}
            },
            Error::Refused(refusal) => refused(refusal),
            #[cfg(feature = "parse")]
            Error::Parse(_)
            | Error::Lltp { .. }
            | Error::Spec { .. }
            | Error::Tptp { .. }
            | Error::SeveralConjectures { .. } => {}
            Error::FamilySize { .. } | Error::FamilyIndex { .. } => {}
            #[cfg(feature = "interactive")]
            Error::InconsistentSession { .. }
            | Error::OpenGoals { .. }
            | Error::ForeignProof
            | Error::GoalMismatch => {}
            #[cfg(feature = "rocq")]
            Error::NoCertificate(_) => {}
            #[cfg(feature = "parallel")]
            Error::ThreadPool { .. } => {}
            #[cfg(any(feature = "png", feature = "pdf"))]
            Error::NotSvg { .. } | Error::RenderFailed { .. } => {}
            #[cfg(feature = "pdf")]
            Error::NoDate => {}
            Error::UnknownName { .. }
            | Error::InvalidOption { .. }
            | Error::Json { .. }
            | Error::UnsupportedVersion { .. }
            | Error::IndexOutOfBounds { .. }
            | Error::NotTopological { .. }
            | Error::Antecedents { .. }
            | Error::CutFormula { .. }
            | Error::AtomName { .. }
            | Error::Symbol { .. }
            | Error::LooseVariable { .. }
            | Error::Predicates { .. }
            | Error::Check(_)
            | Error::Refutation(_)
            | Error::GoalProof
            | Error::SequentMismatch { .. }
            | Error::NotIntuitionistic(_)
            | Error::IntuitionisticMix
            | Error::OrderedMode { .. }
            | Error::OrderedFragment { .. }
            | Error::GoalBelowQuantifier { .. }
            | Error::GoalOutputs { .. }
            | Error::Succedents { .. }
            | Error::FragmentMismatch { .. }
            | Error::Translation { .. }
            | Error::Logic { .. }
            | Error::FirstOrder { .. }
            | Error::NegativeTarget { .. }
            | Error::GlivenkoFirstOrder
            | Error::Partition { .. }
            | Error::NotCutFree
            | Error::NotApplicable { .. }
            | Error::NotGiven { .. }
            | Error::ClaimFails { .. }
            | Error::NoEngine { .. }
            | Error::EngineRefused { .. }
            | Error::WriteFailed
            | Error::Rejected(_)
            | Error::ReadBack { .. }
            | Error::Countermodel { .. }
            | Error::InvalidModel { .. }
            | Error::InvalidStructure { .. }
            | Error::InvalidCalculus { .. }
            | Error::InvalidDerivation { .. }
            | Error::Zones { .. }
            | Error::Step(_)
            | Error::InvalidClauseRefutation { .. }
            | Error::ClauseFile { .. }
            | Error::InstanceTable { .. }
            | Error::StepNeeds { .. }
            | Error::NotFitch { .. }
            | Error::MalformedTerm { .. }
            | Error::NoCut { .. }
            | Error::NoTerm { .. }
            | Error::IllTyped { .. }
            | Error::NotEnumerable { .. }
            | Error::NoDerivation { .. }
            | Error::NotBuilt
            | Error::ReductionRejected(_) => {}
        }
    }

    /// Names every refusal without a wildcard, as [`variant`] names the
    /// errors.
    fn refused(refusal: &Refusal) {
        match refusal {
            Refusal::Stopped { .. }
            | Refusal::Memory { .. }
            | Refusal::Occurrences { .. }
            | Refusal::Terms { .. }
            | Refusal::Output { .. }
            | Refusal::Work { .. }
            | Refusal::Pixels { .. }
            | Refusal::Elimination { .. }
            | Refusal::Atoms { .. }
            | Refusal::Workspace { .. }
            | Refusal::Index { .. }
            | Refusal::Form { .. } => {}
        }
    }

    /// A document read as a form whose name starts with a vowel is "not
    /// an …", and the others "not a …".
    #[test]
    fn a_wire_error_takes_its_article() {
        let error = |form| Error::Json {
            form,
            message: "missing field `verdict`".to_owned(),
        };
        assert_eq!(
            error("ordinary outcome").to_string(),
            "not an ordinary outcome of deduxit's wire form: missing field `verdict`"
        );
        assert_eq!(
            error("proof").to_string(),
            "not a proof of deduxit's wire form: missing field `verdict`"
        );
    }

    /// `CODES` lists exactly the codes the errors give, once each; a code
    /// of a feature this build lacks is listed without a sample.
    #[test]
    fn the_codes_are_listed() {
        let listed: BTreeSet<&str> = Error::CODES.iter().copied().collect();
        assert_eq!(listed.len(), Error::CODES.len(), "a code listed twice");
        let mut given = BTreeSet::new();
        for error in samples() {
            variant(&error);
            assert!(
                listed.contains(error.code()),
                "{} is not listed",
                error.code()
            );
            given.insert(error.code());
        }
        let parse = ["parse", "lltp", "spec", "tptp", "several_conjectures"];
        let interactive = [
            "inconsistent_session",
            "open_goals",
            "foreign_proof",
            "goal_mismatch",
        ];
        let gated = |code: &str| {
            let render = cfg!(any(feature = "png", feature = "pdf"));
            parse.contains(&code) && !cfg!(feature = "parse")
                || interactive.contains(&code) && !cfg!(feature = "interactive")
                || code == "no_certificate" && !cfg!(feature = "rocq")
                || code == "thread_pool" && !cfg!(feature = "parallel")
                || (code == "not_svg" || code == "render_failed") && !render
                || code == "no_date" && !cfg!(feature = "pdf")
        };
        for code in listed.difference(&given) {
            assert!(gated(code), "no error gives {code}");
        }
    }
}
