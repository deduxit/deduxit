// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Writes sequents and proofs as LaTeX: formulas in math mode, and proofs
//! as proof trees of the `ebproof` package.
//!
//! | to get | call |
//! |---|---|
//! | a proof tree | [`to_string`] |
//! | a proof tree, written into your own buffer with a stop | [`write()`] |
//! | a sequent alone | [`sequent`] |
//! | a finite structure that refutes a first-order sequent, as a table | [`structure`] |
//! | a Kripke model with growing domains that refutes one, as a table | [`kripke_structure`] |
//! | a Kripke countermodel of a propositional sequent, as a table | [`countermodel`] |
//! | a Kripke countermodel of a modal sequent, as a table | [`modal_countermodel`] |
//!
//! [`Options`] holds the choices: a fragment or a whole document, the rule
//! labels, how an open goal looks, and the preamble.
//!
//! Needs the cargo feature `export` (on by default).
//!
//! # Examples
//!
#![cfg_attr(all(feature = "parse", feature = "search"), doc = "```")]
#![cfg_attr(not(all(feature = "parse", feature = "search")), doc = "```ignore")]
//! use deduxit::export::latex;
//! use deduxit::{Limits, linear::{Mode, Options, Sequent, Verdict, prove}, ordinary};
//!
//! // A derivation of LJ, from ordinary logic.
//! let premises: ordinary::Sequent = "a, a -> b |- b".parse()?;
//! let logic = ordinary::Options::new(ordinary::Logic::Intuitionistic);
//! let outcome = ordinary::decide(&premises, &logic)?;
//! let ordinary::Verdict::Valid(evidence) = outcome.verdict() else {
//!     panic!("valid");
//! };
//! let lj = latex::to_string(evidence.derivation()?, &latex::Options::default())?;
//! assert_eq!(
//!     lj,
//!     r"\begin{prooftree}
//! \infer0[$\mathrm{ax}$]{a &\vdash a}
//! \infer0[$\mathrm{ax}$]{b &\vdash b}
//! \infer1[$\mathrm{WL}$]{b, a &\vdash b}
//! \infer2[$\to\mathrm{L}$]{a, a, a \to b &\vdash b}
//! \infer1[$\mathrm{CL}$]{a, a \to b &\vdash b}
//! \end{prooftree}"
//! );
//!
//! // A proof of linear logic.
//! let sequent: Sequent = "A, A -o B |- B".parse()?;
//! let outcome = prove(&sequent, Mode::INTUITIONISTIC, &Options::default())?;
//! let Verdict::Proved(proof) = outcome.verdict() else {
//!     panic!("provable");
//! };
//! let options = latex::Options::default();
//! let tree = latex::to_string(&proof.derivation()?, &options)?;
//! assert_eq!(
//!     tree,
//!     r"\begin{prooftree}
//! \infer0[$\mathrm{ax}$]{A &\vdash A}
//! \infer0[$\mathrm{ax}$]{B &\vdash B}
//! \infer2[$\multimap\mathrm{L}$]{A, A \multimap B &\vdash B}
//! \end{prooftree}"
//! );
//!
//! // The sequent alone, one-sided as classical linear logic writes it.
//! let printed = latex::sequent(&sequent, Mode::CLASSICAL, &options, &Limits::default())?;
//! assert_eq!(printed, r"$\vdash A^\bot, A \otimes B^\bot, B$");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! A modal derivation, any other in a calculus given as data, and a
//! lambda-term's typing derivation go to `to_string` the same way, as a
//! [`rules::Drawing`](crate::rules::Drawing) and a
//! [`lambda::Drawing`](crate::lambda::Drawing) ([`export`](super) shows
//! one of each).
//!
//! # What the output needs
//!
//! By default the output is a fragment: a sequent between `$`s, or a
//! `prooftree` environment. Paste it into a document that loads the
//! packages `amssymb`, `cmll` and `ebproof`. With [`Form::Standalone`] it
//! is a document of the `standalone` class, which crops the page to its
//! content. It compiles with pdfLaTeX.
//!
//! The output chooses no font. It takes the fonts of the document it goes
//! into.
//!
//! # How it is written
//!
//! - The connectives are those of `cmll` and `amssymb`: `\otimes`,
//!   `\parr`, `\with`, `\oplus`, `\multimap`, `\oc`, `\wn`, `\mathbf{1}`,
//!   `\bot`, `\top`, `0`, `A^\bot` and `\vdash`.
//! - A proof tree has one ebproof statement per inference, each premise
//!   before its conclusion.
//! - In a two-sided sequent the turnstiles line up down the tree, with
//!   ebproof's `&`, unless [`Options::align`] is off. A one-sided sequent
//!   would line up at its left edge, so it is centred instead.
//!
//! # Atom names
//!
//! - A name of one ASCII letter is written as it is, in math italic.
//! - A name of one Greek letter is its command, such as `\alpha` or
//!   `\Gamma`. A Greek letter that LaTeX has no command for, such as a
//!   capital alpha, is the Latin letter it looks like.
//! - Any other name goes into `\mathit{…}`. There `{ } $ # % & _` take a
//!   backslash, `^`, `~` and `\` are written as text, and a space is kept.
//!   A Greek letter is its command in braces. The marks `‿` and `·`, which
//!   `lltp::read` puts into the names of the LLTP library's problems, are
//!   `\smallsmile` and `\cdotp`.
//!
//! - A name's sub- and superscripts are LaTeX's: `p₁₂` is `p_{12}`, `A²`
//!   is `A^{2}{}`. The `{}` after a superscript lets the dual's `^\bot`
//!   follow it, and one starts a third script (`x₁²₃` is
//!   `x_{1}^{2}{}_{3}`).
//!
//! So names of ASCII letters, of Greek letters, of the LLTP library and
//! with sub- and superscripts after their first character compile with
//! pdfLaTeX. Any other character is written as it is: a script that
//! starts a name (`ⁿx`), and `ₔ`, which has no ASCII letter. It needs a Unicode engine, such as LuaLaTeX with
//! `unicode-math`, or a declaration of the character for pdfLaTeX.

use super::notation::{Step, flush, walk};
use super::scripts::{self, Marks};
use super::{Drawable, Form};
use crate::Error;
use crate::export::Drawn;
use crate::linear::sequents::Sequent;
use crate::notation::{Atoms, Notation};
use crate::ordinary::Symbols;
use crate::view::{Labels, OpenGoal, Part, parts};
use std::fmt::Write;

/// The LaTeX spelling of formulas and sequents.
const NOTATION: Notation = Notation {
    tensor: r"\otimes",
    par: r"\parr",
    with: r"\with",
    plus: r"\oplus",
    lollipop: r"\multimap",
    under: r"\mathbin{\backslash}",
    over: r"\mathbin{/}",
    bang: r"\oc ",
    quest: r"\wn ",
    one: r"\mathbf{1}",
    bot: r"\bot",
    top: r"\top",
    zero: "0",
    dual_prefix: "",
    dual: r"^\bot",
    turnstile: r"\vdash",
    align: "&",
    atom: Atoms::Latex,
    forall: r"\forall ",
    exists: r"\exists ",
    dot: r".\,",
    necessary: r"\Box ",
    possible: r"\Diamond ",
    ordinary: Symbols {
        not: r"\lnot ",
        and: r"\land",
        or: r"\lor",
        implies: r"\to",
        iff: r"\leftrightarrow",
        truth: r"\top",
        falsity: r"\bot",
        forall: r"\forall ",
        exists: r"\exists ",
        dot: r".\,",
    },
};

/// The preamble of a standalone document. It loads `amssymb` for
/// `\multimap`, and `cmll` for `\parr`, `\with`, `\oc` and `\wn`.
const PREAMBLE: &str = r"\documentclass[border=5pt]{standalone}
\usepackage{amssymb}
\usepackage{cmll}
";

/// Returns the math-mode spelling of a Greek letter: its command, or, for
/// a letter LaTeX has no command for (omicron, and the capitals shaped like
/// Latin letters), the Latin letter it looks like. Anything else is
/// `None`.
fn greek(c: char) -> Option<&'static str> {
    Some(match c {
        'α' => r"\alpha",
        'β' => r"\beta",
        'γ' => r"\gamma",
        'δ' => r"\delta",
        'ε' => r"\varepsilon",
        'ϵ' => r"\epsilon",
        'ζ' => r"\zeta",
        'η' => r"\eta",
        'θ' => r"\theta",
        'ϑ' => r"\vartheta",
        'ι' => r"\iota",
        'κ' => r"\kappa",
        'λ' => r"\lambda",
        'μ' => r"\mu",
        'ν' => r"\nu",
        'ξ' => r"\xi",
        'ο' => "o",
        'π' => r"\pi",
        'ϖ' => r"\varpi",
        'ρ' => r"\rho",
        'ϱ' => r"\varrho",
        'σ' => r"\sigma",
        'ς' => r"\varsigma",
        'τ' => r"\tau",
        'υ' => r"\upsilon",
        'φ' => r"\varphi",
        'ϕ' => r"\phi",
        'χ' => r"\chi",
        'ψ' => r"\psi",
        'ω' => r"\omega",
        'Γ' => r"\Gamma",
        'Δ' => r"\Delta",
        'Θ' => r"\Theta",
        'Λ' => r"\Lambda",
        'Ξ' => r"\Xi",
        'Π' => r"\Pi",
        'Σ' => r"\Sigma",
        'Υ' => r"\Upsilon",
        'Φ' => r"\Phi",
        'Ψ' => r"\Psi",
        'Ω' => r"\Omega",
        'Α' => "A",
        'Β' => "B",
        'Ε' => "E",
        'Ζ' => "Z",
        'Η' => "H",
        'Ι' => "I",
        'Κ' => "K",
        'Μ' => "M",
        'Ν' => "N",
        'Ο' => "O",
        'Ρ' => "P",
        'Τ' => "T",
        'Χ' => "X",
        _ => return None,
    })
}

/// How LaTeX's math writes a name's scripts: `p_{12}`, `A^{2}`, and `{}`
/// for a base of nothing.
const SCRIPTS: Marks = Marks {
    sub: "_{",
    sup: "^{",
    close: "}",
    empty: "{}",
    between: |_, _| false,
};

/// Writes an atom's name in math mode: one ASCII letter as it is, one
/// Greek letter as [`greek`] spells it, and any other name in
/// `\mathit{…}`, escaped, its sub- and superscripts as LaTeX's
/// (`p_{12}`, `\mathit{foo}_{1}`).
pub(crate) fn atom<W: Write + ?Sized>(out: &mut W, name: &str) -> std::fmt::Result {
    let mut chars = name.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => {
            if c.is_ascii_alphabetic() {
                return out.write_char(c);
            }
            if let Some(letter) = greek(c) {
                return out.write_str(letter);
            }
        }
        // A base of one character: written as such, not in `\mathit`.
        (Some(_), Some(c)) if scripts::starts(c) => {
            return scripts::write(out, name, true, &SCRIPTS, base);
        }
        _ => {}
    }
    out.write_str(r"\mathit{")?;
    // The name is read a byte at a time and written in runs of letters and
    // digits, each character that needs more where it starts: so the test
    // for a script, a character outside ASCII, costs a compare that the
    // run's test makes anyway, and the run is one copy where a character at
    // a time was one call each.
    let mut run = 0;
    for (i, b) in name.bytes().enumerate() {
        if b.is_ascii_alphanumeric() || !name.is_char_boundary(i) {
            continue;
        }
        let Some(c) = name[i..].chars().next() else {
            break;
        };
        out.write_str(&name[run..i])?;
        if i > 0 && scripts::starts(c) {
            out.write_char('}')?;
            return scripts::write(out, &name[i..], false, &SCRIPTS, base);
        }
        escape(out, c)?;
        run = i + c.len_utf8();
    }
    out.write_str(&name[run..])?;
    out.write_char('}')
}

/// Writes a piece of a name without scripts in math mode, as [`atom`]
/// writes a name.
fn base<W: Write + ?Sized>(out: &mut W, name: &str) -> std::fmt::Result {
    let mut chars = name.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        if c.is_ascii_alphabetic() {
            return out.write_char(c);
        }
        if let Some(letter) = greek(c) {
            return out.write_str(letter);
        }
    }
    out.write_str(r"\mathit{")?;
    for c in name.chars() {
        escape(out, c)?;
    }
    out.write_char('}')
}

/// Writes a symbol of a calculus given as data, or a label's text, in
/// math mode, upright and escaped.
pub(crate) fn upright<W: Write + ?Sized>(out: &mut W, text: &str) -> std::fmt::Result {
    out.write_str(r"\mathrm{")?;
    for c in text.chars() {
        escape(out, c)?;
    }
    out.write_char('}')
}

/// Writes a character of text in math mode: a character TeX treats
/// specially escaped or as text, a Greek letter as its command, and any
/// other character as it is.
fn escape(out: &mut (impl Write + ?Sized), c: char) -> std::fmt::Result {
    match c {
        '\\' => out.write_str(r"\mbox{\textbackslash}"),
        '{' | '}' | '$' | '#' | '%' | '&' | '_' => {
            out.write_char('\\')?;
            out.write_char(c)
        }
        '^' => out.write_str(r"\mbox{\textasciicircum}"),
        '~' => out.write_str(r"\mbox{\textasciitilde}"),
        ' ' => out.write_str(r"\ "),
        // `tptp::HYPHEN` and `tptp::DOT`, spelt out because `tptp` needs
        // the `parse` feature.
        '‿' => out.write_str(r"{\smallsmile}"),
        // The closing rule of a tableau's rule file.
        '×' => out.write_str(r"{\times}"),
        '·' => out.write_str(r"{\cdotp}"),
        // Braces keep a letter that follows from joining the command's
        // name.
        c => match greek(c) {
            Some(letter) if letter.starts_with('\\') => write!(out, "{{{letter}}}"),
            Some(letter) => out.write_str(letter),
            None => out.write_char(c),
        },
    }
}

/// The choices of the LaTeX output.
///
/// Start from `Options::default()` and change the fields you want, by
/// assignment or with the `with_*` methods. The struct is
/// `#[non_exhaustive]`, so a field added later breaks no caller.
///
/// # Examples
///
/// A sequent as a document that compiles on its own:
///
#[cfg_attr(feature = "parse", doc = "```")]
#[cfg_attr(not(feature = "parse"), doc = "```ignore")]
/// use deduxit::export::{Form, latex};
/// use deduxit::{Limits, linear::{Mode, Sequent}};
///
/// let sequent: Sequent = "A |- A".parse()?;
/// let options = latex::Options::default().with_form(Form::Standalone);
/// let document = latex::sequent(&sequent, Mode::CLASSICAL, &options, &Limits::default())?;
/// assert_eq!(
///     document,
///     r"\documentclass[border=5pt]{standalone}
/// \usepackage{amssymb}
/// \usepackage{cmll}
/// \begin{document}
/// $\vdash A^\bot, A$
/// \end{document}"
/// );
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default, deny_unknown_fields))]
pub struct Options {
    /// A fragment to paste, or a document that compiles on its own.
    pub form: Form,
    /// The labels of the rules.
    pub labels: Labels,
    /// How an open goal is drawn: under `\vdots`, bare (`\hypo`), under a
    /// line labelled with a mark, or under ebproof's dashed line.
    pub open: OpenGoal,
    /// Whether the turnstiles of a two-sided tree line up (ebproof's `&`).
    pub align: bool,
    /// The options of every `prooftree` environment, as ebproof reads
    /// them between brackets. Empty for none.
    pub ebproof: String,
    /// What a standalone document starts with, before
    /// `\begin{document}`.
    ///
    /// `None` gives the `standalone` class, cropped to the content, with
    /// `amssymb`, `cmll` and, for a tree, `ebproof`. A preamble of your
    /// own must load those packages itself.
    pub preamble: Option<String>,
    /// The derivation's lambda-term, written under its conclusion as its
    /// typing judgement ([`lambda`](crate::lambda)), with these options.
    /// `None`, the default, writes no term.
    ///
    /// The term is in LaTeX's notation, whatever
    /// [`notation`](crate::lambda::Options::notation) says. Before anything
    /// is written, [`write()`] refuses a derivation that has no term
    /// ([`Error::NoTerm`]), and a term whose text would pass the default
    /// output bound
    /// ([`Limits::DEFAULT_DERIVATION_BYTES`](crate::Limits::DEFAULT_DERIVATION_BYTES)).
    pub lambda: Option<crate::lambda::Options>,
}

impl Default for Options {
    /// Returns the options of a fragment with upright labels, an open goal
    /// under vertical dots, aligned turnstiles, no ebproof options, the
    /// `standalone` preamble and no lambda-term.
    fn default() -> Self {
        Self {
            form: Form::Fragment,
            labels: Labels::Upright,
            open: OpenGoal::Dots,
            align: true,
            ebproof: String::new(),
            preamble: None,
            lambda: None,
        }
    }
}

impl Options {
    /// Returns the options with another [`form`](Self::form).
    #[must_use]
    pub fn with_form(self, form: Form) -> Self {
        Self { form, ..self }
    }

    /// Returns the options with another [`labels`](Self::labels).
    #[must_use]
    pub fn with_labels(self, labels: Labels) -> Self {
        Self { labels, ..self }
    }

    /// Returns the options with another [`open`](Self::open).
    #[must_use]
    pub fn with_open(self, open: OpenGoal) -> Self {
        Self { open, ..self }
    }

    /// Returns the options with another [`align`](Self::align).
    #[must_use]
    pub fn with_align(self, align: bool) -> Self {
        Self { align, ..self }
    }

    /// Returns the options with another [`ebproof`](Self::ebproof).
    #[must_use]
    pub fn with_ebproof(self, ebproof: String) -> Self {
        Self { ebproof, ..self }
    }

    /// Returns the options with another [`preamble`](Self::preamble).
    #[must_use]
    pub fn with_preamble(self, preamble: Option<String>) -> Self {
        Self { preamble, ..self }
    }

    /// Returns the options with another [`lambda`](Self::lambda).
    #[must_use]
    pub fn with_lambda(self, lambda: Option<crate::lambda::Options>) -> Self {
        Self { lambda, ..self }
    }
}

/// Writes a rule label's markup in math mode: symbols as the
/// connectives, text in `\mathrm`, subscripts after `_`.
fn label(out: &mut String, markup: &str) {
    let text = |out: &mut String, text: &str| {
        upright(out, text).expect("a string takes the text");
    };
    for part in parts(markup) {
        match part {
            Part::Symbol(c) => out.push_str(match c {
                '⊗' => NOTATION.tensor,
                '⅋' => NOTATION.par,
                '&' => NOTATION.with,
                '⊕' => NOTATION.plus,
                '⊸' => NOTATION.lollipop,
                '\\' => r"\backslash",
                '/' => "/",
                '!' => r"\oc",
                '?' => r"\wn",
                '⊤' => NOTATION.top,
                '⊥' => NOTATION.bot,
                '1' => NOTATION.one,
                '*' => "^{*}",
                '∧' => NOTATION.ordinary.and,
                '∨' => NOTATION.ordinary.or,
                '→' => NOTATION.ordinary.implies,
                '¬' => r"\lnot",
                '↔' => NOTATION.ordinary.iff,
                '∀' => r"\forall",
                '∃' => r"\exists",
                '□' => r"\Box",
                '◇' => r"\Diamond",
                _ => NOTATION.zero,
            }),
            Part::Text(t) => text(out, t),
            Part::Sub(t) if t.len() == 1 && t.chars().all(|c| c.is_ascii_digit()) => {
                out.push('_');
                out.push_str(t);
            }
            Part::Sup(t) => {
                out.push_str("^{");
                for c in t.chars() {
                    escape(out, c).unwrap();
                }
                out.push('}');
            }
            Part::Sub(t) => {
                out.push_str("_{");
                text(out, t);
                out.push('}');
            }
        }
    }
}

/// Writes the start of a standalone document, loading `package` where
/// one is given (`ebproof` for a tree, `fitch` for a Fitch proof).
fn begin(out: &mut impl Write, options: &Options, package: Option<&str>) -> std::fmt::Result {
    match &options.preamble {
        Some(preamble) => writeln!(out, "{}", preamble.trim_end())?,
        None => {
            out.write_str(PREAMBLE)?;
            if let Some(package) = package {
                writeln!(out, "\\usepackage{{{package}}}")?;
            }
        }
    }
    out.write_str("\\begin{document}\n")
}

/// Returns `math` in the options' form: as it is for a fragment, or in a
/// standalone document.
fn formed(math: String, options: &Options) -> String {
    match options.form {
        Form::Fragment => math,
        Form::Standalone => {
            let mut out = String::new();
            begin(&mut out, options, None).expect("a string takes any text");
            out.push_str(&math);
            out.push_str("\n\\end{document}");
            out
        }
    }
}

/// Returns a sequent as LaTeX math between `$`s, or a standalone document
/// that holds it, as [`Options::form`] says.
///
/// In an intuitionistic mode the sequent is two-sided, as its
/// intuitionistic reading has it. In any other mode it is one-sided.
///
/// # Errors
///
/// - [`Refusal::Output`](crate::Refusal::Output) for a sequent whose text
///   is estimated past `limits.derivation_bytes`, before anything is laid
///   out. The estimate is 32 bytes plus the longest atom name for each
///   occurrence of a subformula.
/// - In an intuitionistic mode, [`Error::NotIntuitionistic`] for a
///   sequent that has no intuitionistic reading, and the refusal of
///   [`Forest::within`](crate::linear::Forest::within).
pub fn sequent(
    sequent: &Sequent,
    mode: crate::linear::Mode,
    options: &Options,
    limits: &crate::Limits,
) -> Result<String, Error> {
    super::text_sequent::<Latex>(sequent, mode, options, limits)
}

/// Returns a finite structure that refutes a first-order sequent as a
/// LaTeX table, after checking it in `logic` under `limits`: one row with
/// the structure's domain, the values of its constants and function
/// symbols, and its true facts. At most 16 values and 16 facts are shown,
/// and the rest counted. The output is a fragment or a document, as
/// [`Options::form`] says.
///
/// # Errors
///
/// - The errors of [`FiniteCountermodel::check`](crate::ordinary::FiniteCountermodel::check):
///   a structure that does not refute the sequent in `logic`, a refusal by
///   `limits` or `stop`.
/// - [`Refusal::Output`](crate::Refusal::Output) for a table estimated
///   past `limits.derivation_bytes`, before anything is written.
pub fn structure(
    countermodel: &crate::ordinary::FiniteCountermodel,
    logic: crate::ordinary::Logic,
    options: &Options,
    limits: &crate::Limits,
    stop: impl FnMut(crate::limits::Progress) -> bool,
) -> Result<String, Error> {
    super::text_structure::<Latex>(countermodel, logic, options, limits, stop)
}

/// Returns a Kripke model with growing domains that refutes a
/// first-order sequent as a LaTeX table, after checking it in `logic`
/// under `limits`: a row per world with the worlds directly above it, its
/// domain, the values of its constants and function symbols, and its true
/// facts (`⊥` where it forces it), the model's world in bold. At most 16
/// values and 16 facts are shown per world, and the rest counted. The
/// output is a fragment or a document, as [`Options::form`] says.
///
/// # Errors
///
/// - The errors of [`KripkeCountermodel::check`](crate::ordinary::KripkeCountermodel::check):
///   a model that does not refute the sequent in `logic`, a refusal by
///   `limits` or `stop`.
/// - [`Refusal::Output`](crate::Refusal::Output) for a table estimated
///   past `limits.derivation_bytes`, before anything is written.
pub fn kripke_structure(
    countermodel: &crate::ordinary::KripkeCountermodel,
    logic: crate::ordinary::Logic,
    options: &Options,
    limits: &crate::Limits,
    stop: impl FnMut(crate::limits::Progress) -> bool,
) -> Result<String, Error> {
    super::text_kripke_structure::<Latex>(countermodel, logic, options, limits, stop)
}

/// Returns a Kripke countermodel of a propositional sequent of ordinary
/// logic as a LaTeX table, after checking it in `logic` under `limits`: a
/// row per world with the worlds directly above it and the atoms it
/// forces (`⊥` where it forces it), the model's world in bold. In
/// classical logic the model is one world, its atoms the true ones. The
/// output is a fragment or a document, as [`Options::form`] says.
///
/// # Examples
///
#[cfg_attr(all(feature = "parse", feature = "sat"), doc = "```")]
#[cfg_attr(not(all(feature = "parse", feature = "sat")), doc = "```ignore")]
/// use deduxit::Limits;
/// use deduxit::export::latex::{self, Options};
/// use deduxit::ordinary::{Counterexample, Logic, Options as Decide, Sequent, decide};
///
/// let sequent: Sequent = "|- a \\/ ~a".parse()?;
/// let outcome = decide(&sequent, &Decide::new(Logic::Intuitionistic))?;
/// let countermodel = outcome
///     .verdict()
///     .counterexample()
///     .and_then(Counterexample::kripke)
///     .expect("a countermodel");
/// let table = latex::countermodel(
///     &countermodel,
///     Logic::Intuitionistic,
///     &Options::default(),
///     &Limits::default(),
///     |_| false,
/// )?;
/// assert!(table.starts_with("\\begin{tabular}{lll}\nworld & above & forces \\\\"));
/// # Ok::<(), deduxit::Error>(())
/// ```
///
/// # Errors
///
/// - The errors of [`Countermodel::check`](crate::ordinary::Countermodel::check):
///   a model that does not refute the sequent in `logic`, a refusal by
///   `limits` or `stop`.
/// - [`Refusal::Output`](crate::Refusal::Output) for a table estimated
///   past `limits.derivation_bytes`, before anything is written.
/// - [`Refusal::Stopped`](crate::Refusal::Stopped) where `stop` asked,
///   once per world.
pub fn countermodel(
    countermodel: &crate::ordinary::Countermodel,
    logic: crate::ordinary::Logic,
    options: &Options,
    limits: &crate::Limits,
    stop: impl FnMut(crate::limits::Progress) -> bool,
) -> Result<String, Error> {
    super::text_countermodel::<Latex>(countermodel, logic, options, limits, stop)
}

/// Returns a Kripke countermodel of a modal sequent as a LaTeX table,
/// after checking it in its system under `limits`: a row per world with
/// the worlds it sees and the atoms true there, the world where the
/// sequent fails in bold. The output is a fragment or a document, as
/// [`Options::form`] says.
///
/// # Examples
///
#[cfg_attr(all(feature = "parse", feature = "search"), doc = "```")]
#[cfg_attr(not(all(feature = "parse", feature = "search")), doc = "```ignore")]
/// use deduxit::Limits;
/// use deduxit::export::latex::{self, Options};
/// use deduxit::modal::{Counterexample, Options as Decide, Sequent, System, decide};
///
/// let sequent: Sequent = "[]p |- p".parse()?;
/// let outcome = decide(&sequent, &Decide::new(System::K))?;
/// let countermodel = outcome
///     .verdict()
///     .counterexample()
///     .and_then(Counterexample::kripke)
///     .expect("a countermodel");
/// let table = latex::modal_countermodel(&countermodel, &Options::default(), &Limits::default(), |_| false)?;
/// assert!(table.contains("world & sees & forces"));
/// # Ok::<(), deduxit::Error>(())
/// ```
///
/// # Errors
///
/// - The errors of [`Countermodel::check`](crate::modal::Countermodel::check):
///   a model that is none of its system or does not refute the sequent,
///   a refusal by `limits` or `stop`.
/// - [`Refusal::Output`](crate::Refusal::Output) for a table estimated
///   past `limits.derivation_bytes`, before anything is written.
/// - [`Refusal::Stopped`](crate::Refusal::Stopped) where `stop` asked,
///   once per world.
pub fn modal_countermodel(
    countermodel: &crate::modal::Countermodel,
    options: &Options,
    limits: &crate::Limits,
    stop: impl FnMut(crate::limits::Progress) -> bool,
) -> Result<String, Error> {
    super::text_modal_countermodel::<Latex>(countermodel, options, limits, stop)
}

/// Writes a first-order model laid out as a `tabular`.
fn model_table(laid: &super::models::Laid) -> String {
    use super::models::{domain, numbers};
    let applied = |out: &mut String, name: &str, args: &[u32]| {
        out.push('$');
        atom(out, name).expect("a string takes any text");
        if !args.is_empty() {
            out.push('(');
            out.push_str(&numbers(args));
            out.push(')');
        }
    };
    let mut out = String::new();
    if laid.kripke {
        out.push_str(
            "\\begin{tabular}{lllll}\nworld & above & domain & functions & facts \\\\\n\\hline\n",
        );
    } else {
        out.push_str("\\begin{tabular}{lll}\ndomain & functions & facts \\\\\n\\hline\n");
    }
    for (w, world) in laid.worlds.iter().enumerate() {
        if laid.kripke {
            if w == laid.world as usize {
                write!(out, "$\\mathbf{{w_{{{w}}}}}$ & ").expect("a string takes any text");
            } else {
                write!(out, "$w_{{{w}}}$ & ").expect("a string takes any text");
            }
            let above: Vec<String> = world
                .arrows
                .iter()
                .map(|v| format!("$w_{{{v}}}$"))
                .collect();
            out.push_str(&above.join(", "));
            out.push_str(" & ");
        }
        let set = domain(world.size)
            .replace('{', "\\{")
            .replace('}', "\\}")
            .replace("...", "\\dots");
        write!(out, "${set}$ & ").expect("a string takes any text");
        let mut cells: Vec<String> = Vec::new();
        for (name, args, value) in &world.values {
            let mut cell = String::new();
            applied(&mut cell, name, args);
            write!(cell, " = {value}$").expect("a string takes any text");
            cells.push(cell);
        }
        if world.more_values > 0 {
            cells.push(format!("and {} more", world.more_values));
        }
        out.push_str(&cells.join(", "));
        out.push_str(" & ");
        let mut cells: Vec<String> = Vec::new();
        for (name, args) in &world.facts {
            let mut cell = String::new();
            applied(&mut cell, name, args);
            cell.push('$');
            cells.push(cell);
        }
        if world.more_facts > 0 {
            cells.push(format!("and {} more", world.more_facts));
        }
        if world.falsity {
            cells.push("$\\bot$".to_owned());
        }
        out.push_str(&cells.join(", "));
        out.push_str(" \\\\\n");
    }
    out.push_str("\\end{tabular}");
    out
}

/// Writes a derivation as an ebproof `prooftree` environment into `out`,
/// one inference at a time, and asks `stop` after each.
///
/// For the whole text at once, use [`to_string`]. This function is for
/// writing into your own buffer, or for stopping a large export.
///
/// The output is a fragment or a document, as [`Options::form`] says. A
/// linear derivation is one- or two-sided, as it is. A derivation of LK or
/// LJ is two-sided, with the turnstiles lined up unless [`Options::align`]
/// is off. Its connectives are `\lnot`, `\land`, `\lor`, `\to` and
/// `\leftrightarrow`, its constants `\top` and `\bot`, and its labels
/// those of [`ordinary::Rule`](crate::ordinary::Rule), or a
/// [`Labels::Table`]'s by their names.
///
/// # Errors
///
/// - [`Refusal::Stopped`](crate::Refusal::Stopped) when `stop` fired.
/// - [`Error::WriteFailed`] when `out` refused the text.
/// - With [`Options::lambda`] set, before anything is written:
///   [`Error::NoTerm`] for a derivation that has no lambda-term,
///   [`Error::InvalidDerivation`] for a derivation of LJ read from JSON that its
///   [`check`](crate::ordinary::Derivation::check) refuses, and
///   [`Refusal::Output`](crate::Refusal::Output) for a term whose text is
///   estimated past the default bound.
///
/// # Examples
///
/// A derivation of LJ, written into a `String` with a stop that counts how often it is asked:
///
#[cfg_attr(
    all(feature = "parse", feature = "search", feature = "export"),
    doc = "```"
)]
#[cfg_attr(
    not(all(feature = "parse", feature = "search", feature = "export")),
    doc = "```ignore"
)]
/// use deduxit::export::latex;
/// use deduxit::ordinary::{Logic, Options, Sequent, Verdict, decide};
///
/// let sequent: Sequent = "a |- a \\/ b".parse()?;
/// let outcome = decide(&sequent, &Options::new(Logic::Intuitionistic))?;
/// let Verdict::Valid(evidence) = outcome.verdict() else {
///     panic!("valid");
/// };
/// let mut out = String::new();
/// let mut asked = 0;
/// latex::write(evidence.derivation()?, &latex::Options::default(), &mut out, |_| {
///     asked += 1;
///     false
/// })?;
/// assert!(asked > 0);
/// assert!(out.trim_end().ends_with(r"\end{prooftree}"));
/// # Ok::<(), deduxit::Error>(())
/// ```
pub fn write<'a>(
    derivation: impl Into<Drawable<'a>>,
    options: &Options,
    out: &mut impl Write,
    mut stop: impl FnMut(crate::limits::Progress) -> bool,
) -> Result<(), Error> {
    super::write_drawable::<Latex>(derivation.into(), options, out, &mut stop)
}

/// The target Latex for the writers every format shares.
pub(crate) struct Latex;

impl super::Target for Latex {
    type Options = Options;
    const SPELLING: &'static crate::lambda::print::Spelling = &crate::lambda::print::LATEX;

    fn lambda(options: &Options) -> Option<&crate::lambda::Options> {
        options.lambda.as_ref()
    }

    fn tree<T: Drawn>(
        derivation: &T,
        options: &Options,
        judgement: Option<&str>,
        out: &mut impl Write,
        stop: impl FnMut() -> bool,
    ) -> Result<(), Error> {
        tree(derivation, options, judgement, out, stop)
    }

    fn fitch(
        proof: &crate::rules::Fitch<'_>,
        options: &Options,
        out: &mut impl Write,
        stop: impl FnMut() -> bool,
    ) -> Result<(), Error> {
        fitch(proof, options, out, stop)
    }
}

impl super::Text for Latex {
    const NOTATION: Notation = NOTATION;

    fn formed(math: String, options: &Options) -> String {
        formed(math, options)
    }

    fn model_table(laid: &super::models::Laid) -> String {
        model_table(laid)
    }

    fn kripke_head(relation: bool) -> &'static str {
        if relation {
            "\\begin{tabular}{lll}\nworld & sees & forces \\\\\n\\hline\n"
        } else {
            "\\begin{tabular}{lll}\nworld & above & forces \\\\\n\\hline\n"
        }
    }

    fn kripke_row(
        out: &mut String,
        w: usize,
        marked: bool,
        arrows: &[u32],
        world: &crate::kripke::World,
    ) {
        if marked {
            write!(out, "$\\mathbf{{w_{{{w}}}}}$ & ").expect("a string takes any text");
        } else {
            write!(out, "$w_{{{w}}}$ & ").expect("a string takes any text");
        }
        let seen: Vec<String> = arrows.iter().map(|v| format!("$w_{{{v}}}$")).collect();
        out.push_str(&seen.join(", "));
        out.push_str(" & ");
        let mut cells: Vec<String> = Vec::with_capacity(world.atoms.len() + 1);
        for name in &world.atoms {
            let mut cell = String::from("$");
            atom(&mut cell, name).expect("a string takes any text");
            cell.push('$');
            cells.push(cell);
        }
        if world.falsity {
            cells.push("$\\bot$".to_owned());
        }
        out.push_str(&cells.join(", "));
        out.push_str(" \\\\\n");
    }

    const KRIPKE_TAIL: &'static str = "\\end{tabular}";
}

/// Returns a derivation as LaTeX, whole, as [`write()`] writes it.
///
/// It takes no stop. The text grows linearly with the derivation, which
/// was made within its own limits
/// ([`Proof::derivation`](crate::linear::Proof::derivation) uses the
/// default ones). A lambda-term written under it is bounded by the default
/// [`Limits`](crate::Limits).
///
/// # Errors
///
/// As [`write()`], but never [`Refusal::Stopped`](crate::Refusal::Stopped)
/// or [`Error::WriteFailed`]: there is no stop, and a `String` takes any
/// text.
pub fn to_string<'a>(
    derivation: impl Into<Drawable<'a>>,
    options: &Options,
) -> Result<String, Error> {
    let mut out = String::new();
    write(derivation, options, &mut out, |_| false)?;
    Ok(out)
}

/// Writes any derivation as [`write()`] does, with the judgement given,
/// if any, under its conclusion.
fn tree<T: Drawn>(
    derivation: &T,
    options: &Options,
    judgement: Option<&str>,
    out: &mut impl Write,
    mut stop: impl FnMut() -> bool,
) -> Result<(), Error> {
    let standalone = options.form == Form::Standalone;
    if standalone {
        begin(out, options, Some("ebproof"))?;
    }
    out.write_str("\\begin{prooftree}")?;
    if !options.ebproof.is_empty() {
        write!(out, "[{}]", options.ebproof)?;
    }
    out.write_char('\n')?;
    let mut buffer = String::new();
    walk(derivation, |step| {
        let Step::Exit(id, _) = step else {
            return Ok(());
        };
        let markup = derivation.label(id, &options.labels);
        let markup = markup.as_deref();
        match (derivation.is_open(id), &options.open) {
            _ if derivation.is_bare(id) => buffer.push_str("\\hypo"),
            (true, OpenGoal::Dots) => buffer.push_str("\\hypo{\\vdots}\n\\infer[no rule]1"),
            (true, OpenGoal::Bare) => buffer.push_str("\\hypo"),
            (true, OpenGoal::Dashed) => buffer.push_str("\\infer[dashed]0"),
            (true, OpenGoal::Mark(mark)) => {
                buffer.push_str("\\infer0[$");
                label(&mut buffer, mark);
                buffer.push_str("$]");
            }
            _ => {
                buffer.push_str("\\infer");
                buffer.push_str(&derivation.premises(id).len().to_string());
                if let Some(markup) = markup {
                    buffer.push_str("[$");
                    label(&mut buffer, markup);
                    buffer.push_str("$]");
                }
            }
        }
        buffer.push('{');
        derivation.sequent(&mut buffer, &NOTATION, id, options.align, false);
        buffer.push_str("}\n");
        flush(out, &mut buffer, &mut stop)
    })?;
    if let Some(judgement) = judgement {
        writeln!(out, "\\infer[no rule]1{{{judgement}}}")?;
    }
    out.write_str("\\end{prooftree}")?;
    if standalone {
        out.write_str("\n\\end{document}")?;
    }
    Ok(())
}

/// Writes a Fitch proof with the package `fitch` (Selinger's, kept by the
/// Open Logic Project) into `out`, one line at a time, and asks `stop`
/// after each: the `nd` environment in math mode, a `\\hypo` per
/// hypothesis, a `\\have` per other line with its rule and citations in
/// `\\by`, and `\\open` and `\\close` around each subproof. A line's
/// number is its label, which the citations name.
fn fitch(
    fitch: &crate::rules::Fitch<'_>,
    options: &Options,
    out: &mut impl Write,
    mut stop: impl FnMut() -> bool,
) -> Result<(), Error> {
    let standalone = options.form == Form::Standalone;
    if standalone {
        begin(out, options, Some("fitch"))?;
    }
    out.write_str("$\\begin{nd}\n")?;
    let mut buffer = String::new();
    for (index, line) in fitch.lines().iter().enumerate() {
        for _ in 0..line.opens {
            buffer.push_str("\\open\n");
        }
        let kind = if fitch.is_hypothesis(line) {
            "hypo"
        } else {
            "have"
        };
        write!(buffer, "\\{kind}{{{}}}{{", index + 1)?;
        fitch.formula(line, &NOTATION, &mut buffer);
        buffer.push('}');
        match fitch.rule(line) {
            Some(rule) => {
                buffer.push_str(" \\by{$");
                label(&mut buffer, &rule);
                buffer.push_str("$}{");
                // The package reads `-` as a range and `,` as a list.
                crate::rules::Fitch::write_cites(line, "-", &mut buffer)?;
                buffer.push('}');
            }
            None if fitch.note(line).is_empty() => {}
            None => {
                buffer.push_str(" \\by{$");
                upright(&mut buffer, fitch.note(line))?;
                buffer.push_str("$}{}");
            }
        }
        buffer.push('\n');
        for _ in 0..line.closes {
            buffer.push_str("\\close\n");
        }
        flush(out, &mut buffer, &mut stop)?;
    }
    out.write_str("\\end{nd}$")?;
    if standalone {
        out.write_str("\n\\end{document}")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Returns an atom's name as the LaTeX export writes it.
    fn escaped(name: &str) -> String {
        let mut out = String::new();
        atom(&mut out, name).unwrap();
        out
    }

    /// One ASCII letter stays as it is, and one Greek letter is its
    /// command. Every other name is set in `\mathit`, with the special
    /// characters escaped, and Greek letters and `lltp`'s marks as
    /// commands in braces.
    #[test]
    fn names_are_escaped() {
        for (name, expected) in [
            ("A", "A"),
            ("p", "p"),
            ("foo", r"\mathit{foo}"),
            ("x_1", r"\mathit{x\_1}"),
            ("α", r"\alpha"),
            ("Γ", r"\Gamma"),
            ("Α", "A"),
            ("αβ", r"\mathit{{\alpha}{\beta}}"),
            ("Οx", r"\mathit{Ox}"),
            ("P‿a·b", r"\mathit{P{\smallsmile}a{\cdotp}b}"),
            ("é", r"\mathit{é}"),
            // Scripts as LaTeX's, and `{}` for a base of nothing: before a
            // third script, and after a superscript, so that the dual's
            // `^\bot` attaches.
            ("p₁₂", "p_{12}"),
            ("xᵢ", "x_{i}"),
            ("α₁", r"\alpha_{1}"),
            ("foo₁bar", r"\mathit{foo}_{1}\mathit{bar}"),
            ("A²", "A^{2}{}"),
            ("x₁²₃", "x_{1}^{2}{}_{3}"),
            (
                r"a{b}$#%&^~\ c",
                r"\mathit{a\{b\}\$\#\%\&\mbox{\textasciicircum}\mbox{\textasciitilde}\mbox{\textbackslash}\ c}",
            ),
        ] {
            assert_eq!(escaped(name), expected, "{name:?}");
        }
    }
}
