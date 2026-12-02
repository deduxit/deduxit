// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Writes sequents and proofs as LaTeX, Typst, SVG, PNG, PDF and Rocq.
//!
//! Each format is a module with one options value: start from its
//! `default()` and set the fields you want to change. Every suite's
//! derivation goes to the same calls: a derivation of LK or LJ
//! ([`ordinary::Derivation`](crate::ordinary::Derivation)), a proof's
//! ([`Proof::derivation`](crate::linear::Proof::derivation)), a modal
//! derivation or any other in a calculus given as data
//! ([`rules::Drawing`](crate::rules::Drawing)), and a lambda-term's typing
//! derivation ([`lambda::Drawing`](crate::lambda::Drawing)):
//!
//! | to get | call | cargo feature |
//! |---|---|---|
//! | a LaTeX proof tree, for the `ebproof` package | [`latex::to_string`] | `export` |
//! | a Typst proof tree, for the `curryst` package | [`typst::to_string`] | `export` |
//! | an SVG drawing | [`svg::to_string`] | `export` |
//! | a drawing of a proof net | [`svg::net`] | `export` |
//! | a PNG image | [`png::from_svg`] of the SVG text | `png` |
//! | a PDF | [`pdf::from_svg`] of the SVG text | `pdf` |
//! | a Rocq proof script that certifies the proof | [`rocq::to_string`] | `rocq` |
//!
//! LaTeX, Typst and SVG draw all four. Rocq certifies a derivation of LK
//! or LJ and a linear proof by `to_string`, and a modal derivation by
//! [`rocq::write_labelled`]; a typing derivation has no certificate.
//!
//! `export` and `rocq` are on by default; `png` and `pdf` are off and turn
//! `export` on. LaTeX, Typst and SVG also write a sequent alone
//! (`sequent`), and each suite's countermodels have writers of their own
//! in each format's module.
//!
//! # Examples
//!
//! One derivation of each suite as LaTeX, in the page's order:
//!
#![cfg_attr(
    all(feature = "parse", feature = "export", feature = "search"),
    doc = "```"
)]
#![cfg_attr(
    not(all(feature = "parse", feature = "export", feature = "search")),
    doc = "```ignore"
)]
//! use deduxit::export::latex;
//! use deduxit::{Limits, lambda, linear, modal, ordinary, rules};
//!
//! let options = latex::Options::default();
//! let limits = Limits::default();
//!
//! // Ordinary logic: a derivation of LJ.
//! let sequent: ordinary::Sequent = "a, a -> b |- b".parse()?;
//! let logic = ordinary::Options::new(ordinary::Logic::Intuitionistic);
//! let outcome = ordinary::decide(&sequent, &logic)?;
//! let ordinary::Verdict::Valid(evidence) = outcome.verdict() else {
//!     panic!("valid");
//! };
//! let tex = latex::to_string(evidence.derivation()?, &options)?;
//! assert!(tex.starts_with(r"\begin{prooftree}"));
//!
//! // Linear logic: a proof's derivation.
//! let sequent: linear::Sequent = "A, A -o B |- B".parse()?;
//! let outcome = linear::prove(&sequent, linear::Mode::INTUITIONISTIC, &linear::Options::default())?;
//! let linear::Verdict::Proved(proof) = outcome.verdict() else {
//!     panic!("provable");
//! };
//! let tex = latex::to_string(&proof.derivation()?, &options)?;
//! assert!(tex.starts_with(r"\begin{prooftree}"));
//!
//! // Modal logic: a derivation in the system's labelled calculus.
//! let sequent: modal::Sequent = "[]p |- p".parse()?;
//! let outcome = modal::decide(&sequent, &modal::Options::new(modal::System::T))?;
//! let modal::Verdict::Valid(modal::Evidence::Derivation(derivation)) = outcome.verdict() else {
//!     panic!("valid in T");
//! };
//! let calculus = modal::calculus(modal::System::T, &limits)?;
//! let tex = latex::to_string(&rules::Drawing::new(&calculus, derivation, &limits)?, &options)?;
//! assert!(tex.starts_with(r"\begin{prooftree}"));
//!
//! // Lambda-terms: a term's typing derivation.
//! let term = lambda::Term::parse(r"\x:a. x", lambda::Calculus::Simple, &limits)?;
//! let typing = lambda::Drawing::new(&term, &lambda::Options::default(), &limits, |_| false)?;
//! let tex = latex::to_string(&typing, &options)?;
//! assert!(tex.starts_with(r"\begin{prooftree}"));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Writing as you go
//!
//! Each `to_string` has a `write` beside it, with the signature of the
//! text tree's [`Derivation::write_text`](crate::linear::Derivation::write_text).
//! It writes into any [`std::fmt::Write`] one inference at a time, and asks
//! a stop closure between two inferences; the closure returns `true` to
//! stop. Use it to write into your own buffer, or to stop a large export.
//! A closure that never stops is `|_| false`.
//!
//! # What every format shares
//!
//! - The output depends on the input and the options alone, byte for
//!   byte. Every options value has serde behind the cargo feature
//!   `serde`, and [`Styles`] holds the options of every format in one
//!   value.
//! - The formats take anything [`Drawable`]: a derivation of linear logic,
//!   the two-sided view of a classical one, a derivation of LK or LJ, one
//!   in a calculus given as data, or the typing derivation of a
//!   lambda-term. A derivation of a logic of your own is drawn as a
//!   derivation in a calculus given as data: write the calculus's rules as
//!   a rule file ([`rules::Calculus`](crate::rules::Calculus)), build the
//!   derivation as a [`rules::Derivation`](crate::rules::Derivation), check
//!   it, and draw its [`rules::Drawing`](crate::rules::Drawing) (cargo
//!   feature `serde`).
//! - LaTeX, Typst and Rocq write a fragment to paste into your document, or
//!   a document that compiles on its own ([`Form`]). SVG always writes a
//!   whole document.
//! - Formulas are bracketed as `Display` brackets them: every binary
//!   subformula of a formula in brackets. Derivations are drawn as
//!   `Display` draws them: one-sided, or two-sided with the hypotheses in
//!   the order of their ids when the derivation has a reading.
//! - Rules are labelled as [`Labels`](crate::view::Labels) says,
//!   and an open goal is drawn as
//!   [`OpenGoal`](crate::view::OpenGoal) says. In a compact
//!   derivation ([`Compact`](crate::linear::proofs::Compact)), an inference
//!   that stands for a run of a structural rule has its label starred.
//! - The writers keep their own stack, so a derivation of any height fits,
//!   and the text grows with the derivation, not with its width.

// A new variant of an enum of the calculus must be decided at every arm,
// never fall into an existing one.
#![deny(clippy::wildcard_enum_match_arm)]

/// What the outputs read from a derivation to draw it.
mod drawn;
#[cfg(feature = "export")]
pub mod latex;
/// A first-order countermodel laid out for the drawings.
#[cfg(feature = "export")]
pub(crate) mod models;
/// The symbol tables and the printers the targets share.
#[cfg(any(feature = "export", feature = "rocq"))]
pub(crate) mod notation;
#[cfg(feature = "pdf")]
pub mod pdf;
#[cfg(feature = "png")]
pub mod png;
#[cfg(feature = "rocq")]
pub mod rocq;
/// A name's sub- and superscripts, split off for each target's own.
#[cfg(any(feature = "export", feature = "rocq"))]
pub(crate) mod scripts;
/// The options of every format in one value.
mod styles;
#[cfg(feature = "export")]
pub mod svg;
#[cfg(feature = "export")]
pub mod typst;

pub(crate) use drawn::Drawn;
pub use styles::Styles;

/// Returns the forest of a sequent that prints two-sided in `mode`, built
/// within the limits, or `None` for one that prints one-sided.
///
/// It first estimates the text at `per_occurrence` bytes, plus the longest
/// atom name, per occurrence, and refuses an estimate past
/// `limits.derivation_bytes` (`Refusal::Output`) before anything is laid
/// out.
#[cfg(feature = "export")]
pub(crate) fn printed(
    sequent: &crate::linear::Sequent,
    mode: crate::linear::Mode,
    per_occurrence: u64,
    limits: &crate::Limits,
) -> Result<Option<crate::linear::Forest>, crate::Error> {
    let name = sequent
        .atom_names()
        .iter()
        .map(String::len)
        .max()
        .unwrap_or(0);
    let estimate = sequent
        .occurrences()
        .saturating_mul(per_occurrence.saturating_add(name as u64));
    if let Some(limit) = limits.derivation_bytes
        && estimate > limit
    {
        return Err(crate::Error::Refused(crate::limits::Refusal::Output {
            what: "sequent",
            estimate_bytes: estimate,
            limit_bytes: limit,
            least_bytes: None,
        }));
    }
    if !mode.is_intuitionistic() {
        return Ok(None);
    }
    crate::linear::Forest::within(sequent, limits).map(Some)
}

/// Returns a sequent in math mode, between `$`s, in `notation`: one-sided,
/// or in intuitionistic mode two-sided by its reading. It refuses as
/// [`printed`] does.
#[cfg(feature = "export")]
pub(crate) fn math(
    sequent: &crate::linear::Sequent,
    mode: crate::linear::Mode,
    per_occurrence: u64,
    limits: &crate::Limits,
    notation: &crate::notation::Notation,
) -> Result<String, crate::Error> {
    let mut out = String::from("$");
    match printed(sequent, mode, per_occurrence, limits)? {
        None => notation.one_sided(&mut out, sequent),
        Some(forest) => {
            let reading = crate::linear::occurrences::Reading::of_mode(&forest, mode)
                .map_err(crate::Error::NotIntuitionistic)?;
            let roots = forest.root_members();
            notation.sequent(
                &mut out,
                &forest,
                Some(&reading),
                None,
                &roots,
                false,
                false,
            )
        }
    }
    .map_err(|_| crate::Error::WriteFailed)?;
    out.push('$');
    Ok(out)
}

/// A target that draws every kind of [`Drawable`] (LaTeX, Typst, SVG):
/// a derivation as a tree of inferences, a Fitch proof as its own list.
/// [`write_drawable`] matches the drawable once for all of them, so a new
/// kind of derivation is one arm there.
#[cfg(feature = "export")]
pub(crate) trait Target {
    /// The target's options.
    type Options;
    /// The spelling of the lambda-term written under a tree.
    const SPELLING: &'static crate::lambda::print::Spelling;
    /// The lambda-term the options ask under the tree, if any.
    fn lambda(options: &Self::Options) -> Option<&crate::lambda::Options>;
    /// Writes a derivation as a tree, the judgement under its conclusion.
    fn tree<T: crate::export::Drawn>(
        derivation: &T,
        options: &Self::Options,
        judgement: Option<&str>,
        out: &mut impl std::fmt::Write,
        stop: impl FnMut() -> bool,
    ) -> Result<(), crate::Error>;
    /// Writes a Fitch proof.
    fn fitch(
        fitch: &crate::rules::Fitch<'_>,
        options: &Self::Options,
        out: &mut impl std::fmt::Write,
        stop: impl FnMut() -> bool,
    ) -> Result<(), crate::Error>;
}

/// Writes a drawable in the target `F`: the lambda-term's judgement made
/// first (so a refusal leaves `out` empty), then the tree or the list,
/// asking `stop` as it writes.
#[cfg(feature = "export")]
pub(crate) fn write_drawable<F: Target>(
    drawable: Drawable<'_>,
    options: &F::Options,
    out: &mut impl std::fmt::Write,
    stop: &mut dyn FnMut(crate::Progress) -> bool,
) -> Result<(), crate::Error> {
    let judgement = judgement(drawable, F::lambda(options), F::SPELLING, &mut *stop)?;
    let judgement = judgement.as_deref();
    let stop = crate::limits::counting(stop, crate::limits::Phase::Write);
    match drawable {
        Drawable::Linear(derivation) => F::tree(derivation, options, judgement, out, stop),
        Drawable::Ordinary(derivation) => F::tree(derivation, options, judgement, out, stop),
        Drawable::Classical(view) => F::tree(view, options, judgement, out, stop),
        Drawable::Rules(drawing) => F::tree(drawing, options, judgement, out, stop),
        Drawable::Fitch(proof) => F::fitch(proof, options, out, stop),
        Drawable::Lambda(drawing) => F::tree(drawing, options, judgement, out, stop),
    }
}

/// A text target (LaTeX, Typst): a sequent is its math, and a first-order
/// model a table, in a fragment or a document as the options say.
#[cfg(feature = "export")]
pub(crate) trait Text: Target {
    /// The target's symbols.
    const NOTATION: crate::notation::Notation;
    /// Returns `math` as the options' form asks: as it is, or in a
    /// standalone document.
    fn formed(math: String, options: &Self::Options) -> String;
    /// Writes a first-order model laid out as a table.
    fn model_table(laid: &models::Laid) -> String;
    /// Returns the start of a propositional Kripke model's table, its
    /// header row included: the second column is `sees` where the arrows
    /// are a relation, else `above`.
    fn kripke_head(relation: bool) -> &'static str;
    /// Writes the row of world `w`: its number (bold where `marked`), the
    /// worlds `arrows` reach, and the atoms it forces, `⊥` last.
    fn kripke_row(
        out: &mut String,
        w: usize,
        marked: bool,
        arrows: &[u32],
        world: &crate::kripke::World,
    );
    /// The end of a propositional Kripke model's table.
    const KRIPKE_TAIL: &'static str;
}

/// The bytes a text target's sequent is estimated at per occurrence,
/// besides its longest atom name: at least what any connective, its
/// brackets and its separator take.
#[cfg(feature = "export")]
pub(crate) const PER_OCCURRENCE: u64 = 32;

/// Returns a sequent as the text target `F` writes it, refused past
/// `limits.derivation_bytes` by [`PER_OCCURRENCE`].
#[cfg(feature = "export")]
pub(crate) fn text_sequent<F: Text>(
    sequent: &crate::linear::Sequent,
    mode: crate::linear::Mode,
    options: &F::Options,
    limits: &crate::Limits,
) -> Result<String, crate::Error> {
    math(sequent, mode, PER_OCCURRENCE, limits, &F::NOTATION).map(|out| F::formed(out, options))
}

/// Returns a finite structure as the text target `F`'s table, after
/// checking it.
#[cfg(feature = "export")]
pub(crate) fn text_structure<F: Text>(
    countermodel: &crate::ordinary::FiniteCountermodel,
    logic: crate::ordinary::Logic,
    options: &F::Options,
    limits: &crate::Limits,
    mut stop: impl FnMut(crate::limits::Progress) -> bool,
) -> Result<String, crate::Error> {
    let laid = models::structure(countermodel, logic, limits, &mut stop)?;
    Ok(F::formed(F::model_table(&laid), options))
}

/// Returns a Kripke model with growing domains as the text target `F`'s
/// table, after checking it.
#[cfg(feature = "export")]
pub(crate) fn text_kripke_structure<F: Text>(
    countermodel: &crate::ordinary::KripkeCountermodel,
    logic: crate::ordinary::Logic,
    options: &F::Options,
    limits: &crate::Limits,
    mut stop: impl FnMut(crate::limits::Progress) -> bool,
) -> Result<String, crate::Error> {
    let laid = models::kripke(countermodel, logic, limits, &mut stop)?;
    Ok(F::formed(F::model_table(&laid), options))
}

/// Returns a propositional Kripke countermodel of ordinary logic as the
/// text target `F`'s table, after checking it.
#[cfg(feature = "export")]
pub(crate) fn text_countermodel<F: Text>(
    countermodel: &crate::ordinary::Countermodel,
    logic: crate::ordinary::Logic,
    options: &F::Options,
    limits: &crate::Limits,
    mut stop: impl FnMut(crate::limits::Progress) -> bool,
) -> Result<String, crate::Error> {
    countermodel.check(logic, limits, &mut stop)?;
    kripke_table::<F>(&countermodel.model, false, options, limits, &mut stop)
}

/// Returns a Kripke countermodel of a modal sequent as the text target
/// `F`'s table, after checking it.
#[cfg(feature = "export")]
pub(crate) fn text_modal_countermodel<F: Text>(
    countermodel: &crate::modal::Countermodel,
    options: &F::Options,
    limits: &crate::Limits,
    mut stop: impl FnMut(crate::limits::Progress) -> bool,
) -> Result<String, crate::Error> {
    countermodel.check(limits, &mut stop)?;
    kripke_table::<F>(&countermodel.model, true, options, limits, &mut stop)
}

/// Returns a checked propositional Kripke model as the text target `F`'s
/// table, a row per world, its arrows read as a relation or as an order's
/// steps; refused past `limits.derivation_bytes` before anything is
/// written, and the stop asked once per world.
#[cfg(feature = "export")]
fn kripke_table<F: Text>(
    model: &crate::kripke::Model,
    relation: bool,
    options: &F::Options,
    limits: &crate::Limits,
    stop: &mut dyn FnMut(crate::limits::Progress) -> bool,
) -> Result<String, crate::Error> {
    use crate::limits::{Phase, Progress, Refusal};
    // An upper bound on the table: a byte of a name takes at most 24 in
    // either target (LaTeX's `\mbox{\textasciicircum}`), an atom's markup
    // and separator 32, an arrow 32, a world's row 64; and 1 KiB for a
    // document's default preamble. A preamble of the caller's own is
    // written as given, outside the bound, as for every text target.
    let estimate = model.worlds.iter().fold(1024u64, |sum, world| {
        let atoms = world.atoms.iter().fold(0u64, |sum, atom| {
            sum.saturating_add((atom.len() as u64).saturating_mul(24).saturating_add(32))
        });
        sum.saturating_add(64)
            .saturating_add(atoms)
            .saturating_add((world.arrows.len() as u64).saturating_mul(32))
    });
    if let Some(limit) = limits.derivation_bytes
        && estimate > limit
    {
        return Err(Refusal::Output {
            what: "drawing",
            estimate_bytes: estimate,
            limit_bytes: limit,
            least_bytes: None,
        }
        .into());
    }
    let mut out = String::from(F::kripke_head(relation));
    let mut polls = 0u64;
    for (w, world) in model.worlds.iter().enumerate() {
        polls += 1;
        if stop(Progress::new(Phase::Write, 1, polls)) {
            return Err(Refusal::stopped(Phase::Write).into());
        }
        let mut arrows = world.arrows.clone();
        arrows.sort_unstable();
        arrows.dedup();
        F::kripke_row(&mut out, w, w == model.world as usize, &arrows, world);
    }
    out.push_str(F::KRIPKE_TAIL);
    Ok(F::formed(out, options))
}

/// Returns the typing judgement of a derivation's lambda-term in a
/// target's spelling, or `None` where `term` asks for none or the
/// derivation is a typing derivation, whose last judgement is the
/// term's. The term is read back and written within the default limits,
/// asking `stop`.
#[cfg(feature = "export")]
pub(crate) fn judgement(
    drawable: Drawable<'_>,
    term: Option<&crate::lambda::Options>,
    spelling: &crate::lambda::print::Spelling,
    mut stop: &mut dyn FnMut(crate::Progress) -> bool,
) -> Result<Option<String>, crate::Error> {
    let Some(options) = term else {
        return Ok(None);
    };
    let limits = crate::Limits::default();
    let term = match drawable {
        Drawable::Linear(derivation) => derivation.term(&limits, &mut stop)?,
        Drawable::Ordinary(derivation) => derivation.term(&limits, &mut stop)?,
        Drawable::Classical(_) => {
            return Err(crate::Error::NoTerm {
                reason: crate::lambda::NoTerm::Classical,
            });
        }
        Drawable::Rules(_) | Drawable::Fitch(_) => {
            return Err(crate::Error::NoTerm {
                reason: crate::lambda::NoTerm::Calculus,
            });
        }
        Drawable::Lambda(_) => return Ok(None),
    };
    let mut out = String::new();
    term.write_in(spelling, options.types, true, &mut out, &limits, stop)?;
    Ok(Some(out))
}

/// A derivation that every format writes.
///
/// You rarely name it: each format's `write` and `to_string` take
/// `&derivation` and convert it with `From`. It is one of:
/// - a derivation of linear logic, one- or two-sided;
/// - the two-sided view of a classical derivation;
/// - a derivation of LK or LJ, read back from a proof of an ordinary
///   sequent's image;
/// - a derivation in a calculus given as data, as a tree
///   ([`rules::Drawing`](crate::rules::Drawing)) or as a Fitch proof
///   ([`rules::Fitch`](crate::rules::Fitch));
/// - the typing derivation of a lambda-term
///   ([`lambda::Drawing`](crate::lambda::Drawing)).
///
/// The list is closed. A derivation of another logic, such as one your
/// own engine builds, is drawn as a derivation in a calculus given as
/// data: its rules in a rule file, the derivation a
/// [`rules::Derivation`](crate::rules::Derivation), drawn through its
/// [`rules::Drawing`](crate::rules::Drawing).
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub enum Drawable<'a> {
    /// A derivation of linear logic.
    Linear(&'a crate::linear::Derivation<'a>),
    /// A derivation of LK or LJ.
    Ordinary(&'a crate::ordinary::Derivation),
    /// The two-sided view of a classical derivation, as its sequent was
    /// written.
    Classical(&'a crate::linear::TwoSided<'a>),
    /// A derivation in a calculus given as data.
    Rules(&'a crate::rules::Drawing<'a>),
    /// A derivation in a calculus given as data, as a Fitch proof.
    Fitch(&'a crate::rules::Fitch<'a>),
    /// The typing derivation of a lambda-term.
    Lambda(&'a crate::lambda::Drawing),
}

impl<'a> From<&'a crate::lambda::Drawing> for Drawable<'a> {
    /// Draws the typing derivation of a lambda-term.
    fn from(drawing: &'a crate::lambda::Drawing) -> Self {
        Self::Lambda(drawing)
    }
}

impl<'a, 'p: 'a> From<&'a crate::rules::Fitch<'p>> for Drawable<'a> {
    /// Writes a derivation in a calculus given as data as a Fitch proof.
    fn from(proof: &'a crate::rules::Fitch<'p>) -> Self {
        Self::Fitch(proof)
    }
}

impl<'a, 'p: 'a> From<&'a crate::rules::Drawing<'p>> for Drawable<'a> {
    /// Draws a derivation in a calculus given as data.
    fn from(drawing: &'a crate::rules::Drawing<'p>) -> Self {
        Self::Rules(drawing)
    }
}

impl<'a, 'p: 'a> From<&'a crate::linear::Derivation<'p>> for Drawable<'a> {
    /// Draws a derivation of linear logic.
    fn from(derivation: &'a crate::linear::Derivation<'p>) -> Self {
        Self::Linear(derivation)
    }
}

impl<'a, 'p: 'a> From<&'a crate::linear::TwoSided<'p>> for Drawable<'a> {
    /// Draws the two-sided view of a classical derivation.
    fn from(view: &'a crate::linear::TwoSided<'p>) -> Self {
        Self::Classical(view)
    }
}

impl<'a> From<&'a crate::ordinary::Derivation> for Drawable<'a> {
    /// Draws a derivation of LK or LJ.
    fn from(derivation: &'a crate::ordinary::Derivation) -> Self {
        Self::Ordinary(derivation)
    }
}

/// Whether an export is a fragment to paste into your document, or a
/// document of its own.
///
/// Needs one of the cargo features `export` or `rocq`.
#[non_exhaustive]
#[cfg(any(feature = "export", feature = "rocq"))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Form {
    /// The sequent or the proof tree alone, for a document that loads the
    /// packages it needs.
    #[default]
    Fragment,
    /// A complete document that compiles on its own, cropped to its
    /// content; for Rocq, a whole file with its imports.
    Standalone,
}

/// Returns the `<title>` and the `<desc>` of an SVG document of [`svg`],
/// where it has them: its accessible name and the text that reads it.
#[cfg(any(feature = "png", feature = "pdf"))]
fn texts(svg: &str) -> (Option<String>, Option<String>) {
    let Ok(document) = resvg::usvg::roxmltree::Document::parse(svg) else {
        return (None, None);
    };
    let text = |name: &str| {
        let element = document
            .root_element()
            .children()
            .find(|node| node.has_tag_name(name))?;
        Some(element.text().unwrap_or_default().to_owned())
    };
    (text("title"), text("desc"))
}

/// Parses an SVG document with the fonts given and no others, so that the
/// font a text is set in depends on the arguments alone.
#[cfg(any(feature = "png", feature = "pdf"))]
fn parse(svg: &str, fonts: &[&[u8]]) -> Result<resvg::usvg::Tree, crate::Error> {
    let mut options = resvg::usvg::Options::default();
    let database = options.fontdb_mut();
    for font in fonts {
        database.load_font_data(font.to_vec());
    }
    resvg::usvg::Tree::from_str(svg, &options).map_err(|e| crate::Error::NotSvg {
        message: e.to_string(),
    })
}

/// What a render costs, in bytes, per unit of a [`Measure`].
///
/// Each cost is the larger of the memory and the time measured per unit,
/// time counted at [`BYTES_PER_MICROSECOND`], plus a quarter. So a bound
/// on the estimate bounds both memory and time.
///
/// Measured with usvg 0.47 and krilla 0.8, in a release build on one slow
/// core of an x86-64 desktop (peak resident memory and wall time), on:
/// - derivations of `a0 ⊗ … ⊗ aN ⊢ a0 ⊗ … ⊗ aN`, N from 50 to 200, with
///   atom names of 2 to 4 and of 20 characters: 0.9 to 13 MB of SVG, up
///   to 1.2 GB and 5 s as a PDF;
/// - a sequent of 40 000 literals on one line, 160 million units wide;
/// - nets of `a0 ⅋ … ⅋ aN, aN⊥ ⅋ … ⅋ a0⊥` and of crossing links under
///   Mix: 500 to 6 000 links, up to 5.7 MB of SVG and 15 s.
#[cfg(any(feature = "png", feature = "pdf"))]
#[derive(Clone, Copy, Debug)]
struct Costs {
    /// What every render takes, whatever it draws: the fonts and the
    /// renderer's own tables.
    base: u64,
    /// Per byte of the SVG text, which is read and parsed whole.
    byte: u64,
    /// Per element. Measured: 3 750 bytes in usvg's tree, 3 490 in the
    /// PDF.
    element: u64,
    /// Per glyph. usvg sets each glyph as a path. Measured: 795 bytes and
    /// 4.7 µs in usvg; in the PDF, 1 035 bytes and 6.2 µs with text
    /// embedded, 1 600 bytes and 12 µs with text as outlines.
    glyph: u64,
    /// Per pixel of the image. Measured: 6.0 to 6.5 bytes, and 33 to 76 ns
    /// to draw and encode it.
    pixel: u64,
    /// How often the arcs are stroked: once in the parse, to bound them,
    /// and once more where an image is drawn.
    arc_passes: u64,
}

/// The rate at which the renderers fill memory, 128 MiB a second
/// (measured: usvg and krilla filled 167 MB a second on glyphs). A cost
/// that takes time but little memory, such as an arc or a pixel, is
/// charged the bytes they would fill in that time.
#[cfg(any(feature = "png", feature = "pdf"))]
const BYTES_PER_MICROSECOND: u64 = 134;

/// The costs of a PNG: usvg's parse, then the image.
#[cfg(feature = "png")]
const PNG: Costs = Costs {
    base: 32 << 20,
    byte: 2,
    element: 4700,
    glyph: 1000,
    pixel: 14,
    arc_passes: 2,
};

/// The costs of a PDF with its text embedded as text: usvg's parse, then
/// krilla.
#[cfg(feature = "pdf")]
const PDF: Costs = Costs {
    base: 32 << 20,
    byte: 2,
    element: 4400,
    glyph: 1300,
    pixel: 0,
    arc_passes: 1,
};

/// The costs of a PDF with its text as outlines.
#[cfg(feature = "pdf")]
const PDF_OUTLINES: Costs = Costs { glyph: 2000, ..PDF };

/// The least time usvg takes to stroke an arc while bounding it in the
/// parse, in microseconds.
#[cfg(any(feature = "png", feature = "pdf"))]
const ARC_LEAST: u64 = 200;

/// The microseconds an arc takes beyond [`ARC_LEAST`] for each million
/// units its start point lies from the origin ([`arc_micros`]).
#[cfg(any(feature = "png", feature = "pdf"))]
const ARC_PER_MILLION: u64 = 2000;

/// The microseconds a wide arc takes beyond the others, wherever it
/// starts. Measured: 1.4 ms for a half-width of 10 million at the origin.
#[cfg(any(feature = "png", feature = "pdf"))]
const ARC_WIDE: u64 = 1500;

/// The half-width from which an arc is wide.
#[cfg(any(feature = "png", feature = "pdf"))]
const WIDE: f64 = 5e5;

/// The most microseconds an arc may take: the most measured, 35 ms, plus
/// a seventh.
#[cfg(any(feature = "png", feature = "pdf"))]
const ARC_MOST: u64 = 40_000;

/// Returns the microseconds usvg may take to stroke an arc that starts
/// `start` units from the origin and whose larger radius is `radius`.
///
/// usvg computes in single precision, so it strokes an arc that starts
/// millions of units out in many pieces. Measured on arcs of half-width
/// 100 000: 11 ms each starting at 8 million units, 24 ms at 30 million,
/// 29 to 35 ms at 50 to 200 million, almost nothing at a billion; a wide
/// arc near the origin took 1.4 ms. The estimate is a line from
/// `ARC_LEAST` rising `ARC_PER_MILLION` per million units, plus
/// `ARC_WIDE` for a wide arc, capped at `ARC_MOST`. It lies above every
/// point measured on a grid of starts from 0 to 10 billion units and
/// half-widths from 1 000 to 30 million, 50 arcs each.
#[cfg(any(feature = "png", feature = "pdf"))]
fn arc_micros(start: f64, radius: f64) -> u64 {
    if !start.is_finite() || !radius.is_finite() {
        return ARC_MOST;
    }
    let out = (start.abs() / 1e6 * ARC_PER_MILLION as f64) as u64;
    let wide = if radius.abs() >= WIDE { ARC_WIDE } else { 0 };
    ARC_LEAST
        .saturating_add(out)
        .saturating_add(wide)
        .min(ARC_MOST)
}

/// The elements a drawing of [`svg`] has, and the only ones a render
/// reads. The measure knows what these cost. An element that refers to
/// another (`<use>`) or brings a cost of its own (a filter, a pattern, an
/// image) could make a short text cost far more than the measure sees.
#[cfg(any(feature = "png", feature = "pdf"))]
const ELEMENTS: [&str; 8] = [
    "svg", "title", "desc", "g", "text", "path", "rect", "circle",
];

/// What decides the cost of rendering a drawing, read off its SVG text
/// without parsing it. It has to be read before the parse: usvg sets
/// every glyph as a path and strokes every arc inside one call, so
/// nothing can be compared with a bound once it runs.
#[cfg(any(feature = "png", feature = "pdf"))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Measure {
    /// The bytes of the text.
    bytes: u64,
    /// The elements.
    elements: u64,
    /// The glyphs of the drawing: the characters of its text content
    /// outside `<title>` and `<desc>`, white space left out.
    glyphs: u64,
    /// The microseconds stroking the arcs of every path may take
    /// ([`arc_micros`]).
    arcs: u64,
}

#[cfg(any(feature = "png", feature = "pdf"))]
impl Measure {
    /// Returns the measure of an SVG document. Every count saturates, so
    /// that no text, however large, wraps to a small estimate.
    ///
    /// # Errors
    ///
    /// [`Error::NotSvg`](crate::Error::NotSvg) for a document with an
    /// element that no drawing of [`svg`] has ([`ELEMENTS`]), a reference
    /// (`href`) or a document type. The measure cannot see what those
    /// cost: six levels of `<use>` in 1 287 bytes were measured to take
    /// 227 MB and 4.3 s under a bound of 64 MiB.
    fn of(svg: &str) -> Result<Self, crate::Error> {
        let refused = |what: String| {
            Err(crate::Error::NotSvg {
                message: format!("{what}, which no drawing of deduxit has"),
            })
        };
        let count = |text: &str| text.chars().filter(|c| !c.is_whitespace()).count() as u64;
        let mut measure = Self {
            bytes: svg.len() as u64,
            ..Self::default()
        };
        let mut rest = svg;
        while let Some(start) = rest.find('<') {
            measure.glyphs = measure.glyphs.saturating_add(count(&rest[..start]));
            rest = &rest[start..];
            // Where the markup ends: a comment at `-->`; a `<title>` or
            // `<desc>` at its end tag, since its text is no glyph, unless
            // its start tag closes it (`<title/>`); any other tag at its
            // first `>` outside a quoted value.
            let start_tag = &rest[..tag_end(rest)];
            let empty = start_tag.ends_with("/>");
            let text = ["title", "desc"]
                .into_iter()
                .find(|name| rest[1..].starts_with(name) && !empty);
            let plain = !rest.starts_with("<!--") && text.is_none();
            let close = if rest.starts_with("<!--") {
                rest.find("-->").map_or(rest.len(), |i| i + "-->".len())
            } else if let Some(name) = text {
                start_tag.len() + through_end_tag(&rest[start_tag.len()..], name)
            } else {
                start_tag.len()
            };
            let tag = &rest[..close];
            if tag.starts_with("<!") && !tag.starts_with("<!--") {
                return refused("a document type".to_owned());
            }
            if tag.as_bytes().get(1).is_some_and(u8::is_ascii_alphabetic) {
                let name = tag[1..]
                    .split(|c: char| c.is_whitespace() || c == '>' || c == '/')
                    .next()
                    .unwrap_or_default();
                if !ELEMENTS.contains(&name) {
                    return refused(format!("the element <{name}>"));
                }
                if plain && tag.contains("href") {
                    return refused("a reference".to_owned());
                }
                measure.elements = measure.elements.saturating_add(1);
                if plain {
                    measure.arcs = measure.arcs.saturating_add(arcs(tag));
                }
            }
            rest = &rest[close..];
        }
        measure.glyphs = measure.glyphs.saturating_add(count(rest));
        Ok(measure)
    }

    /// Returns the bytes a render of the drawing is estimated to take at
    /// `costs`, with an image of `pixels`. It saturates, so that a huge
    /// drawing is refused, never estimated small.
    fn estimate(&self, costs: &Costs, pixels: u64) -> u64 {
        [
            (self.bytes, costs.byte),
            (self.elements, costs.element),
            (self.glyphs, costs.glyph),
            (pixels, costs.pixel),
            (
                self.arcs,
                BYTES_PER_MICROSECOND.saturating_mul(costs.arc_passes),
            ),
        ]
        .into_iter()
        .fold(costs.base, |sum, (n, cost)| {
            sum.saturating_add(n.saturating_mul(cost))
        })
    }
}

/// Returns the length of the markup that starts `text`, up to and with its
/// first `>` outside a quoted attribute value. Counting a `>` inside a
/// value would end the tag early: `<desc class=">"/>` would hide what
/// follows it from the measure.
#[cfg(any(feature = "png", feature = "pdf"))]
fn tag_end(text: &str) -> usize {
    let mut quote = None;
    for (i, c) in text.char_indices() {
        match (quote, c) {
            (None, '>') => return i + 1,
            (None, '"' | '\'') => quote = Some(c),
            (Some(open), c) if c == open => quote = None,
            _ => {}
        }
    }
    text.len()
}

/// Returns the length of `text` up to and with the end tag `</name>`, or
/// the whole length where it has none. The end tag may hold white space
/// before its `>`; missing that, `</desc >` would hide what follows it
/// from the measure.
#[cfg(any(feature = "png", feature = "pdf"))]
fn through_end_tag(text: &str, name: &str) -> usize {
    let open = format!("</{name}");
    let mut from = 0;
    while let Some(i) = text[from..].find(&open) {
        let after = from + i + open.len();
        let rest = text[after..].trim_start();
        if rest.starts_with('>') {
            return text.len() - rest.len() + 1;
        }
        from = after;
    }
    text.len()
}

/// Returns the microseconds that stroking the arcs of a start tag's path
/// data (its `d` attribute) may take: [`arc_micros`] of each arc's start
/// point and radii, summed with saturation. The start point is followed
/// through absolute moves and lines. An arc after any other command, or
/// in data that does not read, counts [`ARC_MOST`].
#[cfg(any(feature = "png", feature = "pdf"))]
fn arcs(tag: &str) -> u64 {
    let Some((start, quote)) = [" d=\"", " d='"]
        .into_iter()
        .find_map(|key| tag.find(key).map(|i| (i + key.len(), &key[3..])))
    else {
        return 0;
    };
    let data = &tag[start..];
    let data = &data[..data.find(quote).unwrap_or(data.len())];
    let mut point = Some((0.0f64, 0.0f64));
    let mut micros = 0u64;
    let mut rest = data;
    while let Some(letter) = rest.chars().next() {
        let end = rest[letter.len_utf8()..]
            .find(|c: char| c.is_ascii_alphabetic())
            .map_or(rest.len(), |i| i + letter.len_utf8());
        let numbers: Option<Vec<f64>> = rest[letter.len_utf8()..end]
            .split([' ', ','])
            .filter(|n| !n.is_empty())
            .map(|n| n.parse().ok())
            .collect();
        let numbers = numbers.unwrap_or_default();
        point = match (letter, numbers.as_slice(), point) {
            ('M' | 'L', [.., x, y], _) => Some((*x, *y)),
            ('H', [.., x], Some((_, y))) => Some((*x, y)),
            ('V', [.., y], Some((x, _))) => Some((x, *y)),
            ('A', arcs, mut at) if !arcs.is_empty() && arcs.len() % 7 == 0 => {
                for arc in arcs.chunks(7) {
                    micros = micros.saturating_add(match at {
                        Some((x, y)) => {
                            arc_micros(x.abs().max(y.abs()), arc[0].abs().max(arc[1].abs()))
                        }
                        None => ARC_MOST,
                    });
                    at = Some((arc[5], arc[6]));
                }
                at
            }
            ('A' | 'a', ..) => {
                micros = micros.saturating_add(ARC_MOST);
                None
            }
            _ => None,
        };
        rest = &rest[end..];
    }
    micros
}

/// Returns the width and height in pixels that an SVG document's root
/// declares, read off its start tag without parsing the document. It reads
/// plain numbers and numbers in `px`, as every drawing of [`svg`] has
/// them, and answers `None` for anything else.
#[cfg(feature = "png")]
fn declared_size(svg: &str) -> Option<(f64, f64)> {
    let root = &svg[svg.find("<svg")?..];
    let root = &root[..root.find('>')?];
    let attribute = |name: &str| -> Option<f64> {
        let value = &root[root.find(&format!(" {name}=\""))? + name.len() + 3..];
        let value = &value[..value.find('"')?];
        let number: f64 = value.strip_suffix("px").unwrap_or(value).parse().ok()?;
        (number.is_finite() && number > 0.0).then_some(number)
    };
    Some((attribute("width")?, attribute("height")?))
}
