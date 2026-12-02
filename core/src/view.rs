// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! How a derivation is drawn, in every suite: the options of the view
//! ([`ViewOptions`]) and of the text tree ([`TextOptions`]), the labels
//! of the rules ([`Labels`]), the shape of an open goal ([`OpenGoal`])
//! and the number of an inference ([`InfId`]).
//!
//! A label is written in a small markup that each output typesets its
//! own way:
//!
//! - the connective and unit characters `⊗ ⅋ & ⊕ ⊸ \ / ! ? ⊤ ⊥ 0 1`, the
//!   quantifiers `∀ ∃`, the connectives of ordinary logic `∧ ∨ → ¬ ↔`
//!   and the modalities `□ ◇` are symbols;
//! - `*` is a symbol too, set as a superscript where the output can: it
//!   marks a run of one rule (`?w*`);
//! - `_x` or `_{xy}` is a subscript;
//! - every other character is upright text.
//!
//! So `⊸L` is `⊸` followed by an upright `L`, and `&L_1` has the
//! subscript `1`.
//!
//! Every output draws the derivations of every suite the same way: a
//! proof of linear logic, one-sided or two-sided, a derivation of LK or
//! LJ, a lambda-term's typing derivation and a derivation in a calculus
//! given as data.

use crate::linear::proofs::{ClassicalSides, Compact, Sides};
use std::collections::BTreeMap;

/// The index of an inference in a derivation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
pub struct InfId(u32);

impl InfId {
    /// Wraps a raw index.
    pub const fn new(index: u32) -> Self {
        Self(index)
    }

    /// Returns the raw index.
    pub const fn get(self) -> u32 {
        self.0
    }

    /// Returns the index as a `usize`, for indexing the inferences.
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// The settings of a derivation's text tree.
///
/// Start from `TextOptions::default()` and change the fields you need with
/// the `with_` methods. The type is non-exhaustive, so a field added later
/// breaks no caller.
///
/// # JSON
///
/// With the feature `serialize`, an object of the fields:
/// `{"labels": "upright", "open": "bare", "bar": "─", "gap": 3}`
/// ([`Labels`] and [`OpenGoal`] give their own forms). A key left out
/// keeps its default, and an unknown key is refused, as for every options
/// value.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serialize", serde(default, deny_unknown_fields))]
pub struct TextOptions {
    /// The labels of the rules.
    pub labels: Labels,
    /// How an open goal is drawn; a dashed line is a bar of `╌`.
    pub open: OpenGoal,
    /// The character of an inference's bar.
    pub bar: char,
    /// The columns between two premises. A `u16` caps it at 65 535,
    /// because the gaps are written as spaces, which the bound on a
    /// derivation's size does not count.
    pub gap: u16,
}

impl TextOptions {
    /// The default bar character.
    pub const BAR: char = '─';
    /// The default gap between premises, in columns.
    pub const GAP: u16 = 3;
}

impl Default for TextOptions {
    /// Returns upright labels, an open goal as its bare sequent, bars of
    /// [`BAR`](Self::BAR) and premises [`GAP`](Self::GAP) columns apart.
    fn default() -> Self {
        Self {
            labels: Labels::Upright,
            open: OpenGoal::Bare,
            bar: Self::BAR,
            gap: Self::GAP,
        }
    }
}

impl TextOptions {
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

    /// Returns the options with another [`bar`](Self::bar).
    #[must_use]
    pub fn with_bar(self, bar: char) -> Self {
        Self { bar, ..self }
    }

    /// Returns the options with another [`gap`](Self::gap).
    #[must_use]
    pub fn with_gap(self, gap: u16) -> Self {
        Self { gap, ..self }
    }
}

/// How the rules of a derivation are labelled.
///
/// In JSON (feature `serialize`) it is `"upright"`, `"subscript"`,
/// `"off"`, or `{"table": {"⊗": "\\otimes", "→R": "R_→", …}}` keyed by
/// the rules' names.
#[non_exhaustive]
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serialize", serde(rename_all = "lowercase"))]
pub enum Labels {
    /// The connective with an upright `L` or `R` and the subscripts `1`
    /// and `2`: `⊸L`, `&L₁`, `?d`, as [`Named::name`](crate::linear::Named::name) spells
    /// them.
    #[default]
    Upright,
    /// The side, and the letter of an exponential rule, as a subscript:
    /// `⊸_L`, `&_{L1}`, `?_d`.
    Subscript,
    /// No labels.
    Off,
    /// Your own labels, in the [label markup](crate::view), keyed by a
    /// rule's name as the derivation's steps write it: a linear rule's
    /// ([`Named::name`](crate::linear::Named::name), or an ASCII spelling
    /// that [`Named`](crate::linear::Named)'s `from_str` reads, such as
    /// `-oL`), a rule of LK or LJ ([`ordinary::Rule::name`](crate::ordinary::Rule::name)),
    /// a lambda-term's typing rule (`→I`, `⊗E`) or a rule of a rule
    /// file. A rule the table leaves out keeps its upright label, and a
    /// name no rule of the derivation has is not used. The two-sided view
    /// of a classical derivation ([`TwoSided`](crate::linear::TwoSided))
    /// takes its rules' names (`⊗L`, `⅋R`, `~L`) and the linear spellings
    /// of the names it shares.
    Table(BTreeMap<String, String>),
}

impl Labels {
    /// Returns the label a [`Table`](Self::Table) gives the rule named
    /// `name`, if it has one.
    pub(crate) fn given(&self, name: &str) -> Option<&str> {
        match self {
            Self::Table(table) => table.get(name).map(String::as_str),
            Self::Upright | Self::Subscript | Self::Off => None,
        }
    }
}

/// How an open goal of a proof in progress is drawn.
///
/// In JSON (feature `serialize`) it is `"dots"`, `"bare"`, `"dashed"`, or
/// `{"mark": "?"}`.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serialize", serde(rename_all = "lowercase"))]
pub enum OpenGoal {
    /// Its sequent under vertical dots.
    Dots,
    /// Its sequent alone.
    Bare,
    /// Its sequent under an inference line labelled with this text, in the
    /// [label markup](crate::view): `?`, or a name.
    Mark(String),
    /// Its sequent under a dashed line where the output can draw one, else
    /// under vertical dots.
    Dashed,
}

/// How a derivation is drawn: compact or not, one-sided or two-sided.
///
/// Every call that builds a derivation takes these options, whatever it
/// then draws or writes. The default draws every rule as its own
/// inference, one-sided for classical linear logic and two-sided for a
/// proof found in intuitionistic mode.
///
/// The [`Limits`](crate::Limits) passed beside the options keep a call from building
/// more than the machine can hold:
/// - `derivation_bytes` is the most bytes a derivation may be estimated
///   to take ([`Size::bytes`](crate::linear::Size::bytes)) and still be
///   built. A derivation can be larger than its proof by any factor: the
///   proof stores a shared subproof once and the derivation repeats it,
///   and every inference holds its whole sequent.
/// - `memory_bytes` is the most the building may hold at once. It bounds
///   each pass of the checker on the way, and the derivation itself by
///   the same estimate.
///
/// # Examples
///
/// A proof found in intuitionistic mode is drawn two-sided by default.
/// [`Sides::One`] draws it one-sided instead:
///
#[cfg_attr(feature = "parse", doc = "```")]
#[cfg_attr(not(feature = "parse"), doc = "```ignore")]
/// use deduxit::Limits;
/// use deduxit::linear::proofs::Sides;
/// use deduxit::linear::{IllSequent, Mode, Options, Verdict, prove};
/// use deduxit::view::ViewOptions;
///
/// let sequent: IllSequent = "A, A -o B |- B".parse()?;
/// let outcome = prove(sequent.sequent(), Mode::INTUITIONISTIC, &Options::default())?;
/// let Verdict::Proved(proof) = outcome.verdict() else {
///     panic!("provable");
/// };
/// let view = ViewOptions::default().with_sides(Sides::One);
/// // The closure `|_| false` never stops the building.
/// let derivation = proof.derivation_within(&view, &Limits::default(), |_| false)?;
/// let lines = [
///     "─────── ax   ─────── ax",
///     "⊢ ~A, A      ⊢ ~B, B",
///     "──────────────────── ⊗",
///     "  ⊢ ~A, A ⊗ ~B, B",
/// ];
/// assert_eq!(derivation.to_string(), lines.join("\n"));
/// # Ok::<(), deduxit::Error>(())
/// ```
///
/// [`Compact::Always`] draws a run of one structural rule as one
/// inference, its label marked with a star:
///
#[cfg_attr(feature = "parse", doc = "```")]
#[cfg_attr(not(feature = "parse"), doc = "```ignore")]
/// use deduxit::Limits;
/// use deduxit::linear::proofs::Compact;
/// use deduxit::linear::{Mode, Options, Sequent, Verdict, prove};
/// use deduxit::view::ViewOptions;
///
/// let sequent: Sequent = "|- 1, ?A, ?B".parse()?;
/// let outcome = prove(&sequent, Mode::CLASSICAL, &Options::default())?;
/// let Verdict::Proved(proof) = outcome.verdict() else {
///     panic!("provable");
/// };
/// let full = [
///     "    ─── 1",
///     "    ⊢ 1",
///     "  ─────── ?w",
///     "  ⊢ 1, ?A",
///     "─────────── ?w",
///     "⊢ 1, ?A, ?B",
/// ];
/// assert_eq!(proof.derivation()?.to_string(), full.join("\n"));
///
/// let view = ViewOptions::default().with_compact(Compact::Always);
/// let derivation = proof.derivation_within(&view, &Limits::default(), |_| false)?;
/// let compact = ["    ─── 1", "    ⊢ 1", "─────────── ?w*", "⊢ 1, ?A, ?B"];
/// assert_eq!(derivation.to_string(), compact.join("\n"));
/// assert_eq!(derivation.inference(derivation.root()).times(), 2);
/// # Ok::<(), deduxit::Error>(())
/// ```
///
/// # JSON
///
/// With the feature `serialize` an object `{"compact": "auto", "sides":
/// "auto", "classical": "one", "structural": "admissible", "layout":
/// "tree"}`, `compact` one of `"auto"`, `"always"` and `"never"`, `sides`
/// one of `"auto"`, `"one"` and `"two"`, `classical` one of `"one"` and
/// `"two"`, `structural` one of `"explicit"` and `"admissible"`, `layout`
/// one of `"tree"` and `"fitch"`; a key left out keeps its default,
/// and an unknown one is refused, as for every options value.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serialize", serde(default, deny_unknown_fields))]
pub struct ViewOptions {
    /// Whether a run of one structural rule, such as several weakenings in
    /// a row, is drawn as one inference. [`Compact::Auto`] by default.
    pub compact: Compact,
    /// Whether the derivation is one-sided (`⊢ Γ`) or two-sided
    /// (`Γ ⊢ A`). [`Sides::Auto`] by default: two-sided for a proof found
    /// in intuitionistic mode.
    pub sides: Sides,
    /// Whether a front end draws the derivation of a classical sequent
    /// one-sided or with each formula on the side it was written on
    /// ([`TwoSided`](crate::linear::TwoSided)). One-sided by default
    /// ([`DEFAULT_CLASSICAL`](Self::DEFAULT_CLASSICAL)).
    ///
    /// The library's own derivations are one-sided whatever this says. A
    /// front end that holds the sequent as written
    /// ([`ClassicalSequent`](crate::linear::ClassicalSequent)) reads this
    /// switch and makes the two-sided view from the one-sided derivation.
    pub classical: ClassicalSides,
    /// Whether a derivation of LK or LJ shows its weakenings and
    /// contractions. Left out where admissible by default
    /// ([`DEFAULT_STRUCTURAL`](Self::DEFAULT_STRUCTURAL)). A linear
    /// derivation ignores it: [`compact`](Self::compact) decides how its
    /// structural rules are drawn.
    pub structural: Structural,
    /// Whether a front end writes a derivation in a calculus given as data
    /// as a proof tree or as a Fitch proof, numbered lines with its
    /// subproofs together. A tree by default
    /// ([`DEFAULT_LAYOUT`](Self::DEFAULT_LAYOUT)). The other suites'
    /// derivations are trees whatever this says.
    pub layout: Layout,
}

/// Whether a derivation in a calculus given as data is written as a proof
/// tree ([`rules::Drawing`](crate::rules::Drawing)) or as a Fitch proof
/// ([`rules::Fitch`](crate::rules::Fitch)).
///
/// # JSON
///
/// With the feature `serialize`, `"tree"` or `"fitch"`.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serialize", serde(rename_all = "lowercase"))]
pub enum Layout {
    /// A proof tree, the conclusion at the root and every hypothesis at a
    /// leaf, as Gentzen drew natural deduction.
    #[default]
    Tree,
    /// Numbered lines, each with its justification, a subproof's lines
    /// together under its hypotheses, as Fitch wrote natural deduction.
    Fitch,
}

impl Layout {
    /// Every value, in the order of [`NAMES`](Self::NAMES).
    pub const ALL: &'static [Self] = &[Self::Tree, Self::Fitch];

    /// The names, in the order of [`ALL`](Self::ALL), as the JSON form
    /// and the command write them and [`FromStr`](std::str::FromStr)
    /// reads them.
    pub const NAMES: &'static [&'static str] = &["tree", "fitch"];

    /// Returns the name: `tree` or `fitch`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Tree => "tree",
            Self::Fitch => "fitch",
        }
    }
}

impl std::str::FromStr for Layout {
    type Err = crate::Error;

    /// Reads a layout by its name, one of [`NAMES`](Self::NAMES).
    fn from_str(name: &str) -> Result<Self, crate::Error> {
        crate::name::named(Self::ALL, Self::name, name, "layout", Self::NAMES)
    }
}

/// Whether a derivation of LK or LJ shows its structural rules.
///
/// [`Explicit`](Self::Explicit) draws every weakening and contraction as
/// an inference, as the calculus and its checker have them.
/// [`Admissible`](Self::Admissible) leaves each out where it is
/// admissible and shows its conclusion as that of the rule above it. The
/// derivation then reads as in the calculus whose axiom takes a context
/// and whose rules contract what they use twice. Only the drawing
/// differs: the derivation is the same.
///
/// # JSON
///
/// With the feature `serialize`, `"explicit"` or `"admissible"`.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serialize", serde(rename_all = "lowercase"))]
pub enum Structural {
    /// Every weakening and contraction drawn as an inference.
    Explicit,
    /// Every weakening or contraction left out where the rules above it
    /// close their branch.
    #[default]
    Admissible,
}

impl Structural {
    /// Every value, in the order of [`NAMES`](Self::NAMES).
    pub const ALL: &'static [Self] = &[Self::Explicit, Self::Admissible];

    /// The names, in the order of [`ALL`](Self::ALL), as the JSON form
    /// and the command write them and [`FromStr`](std::str::FromStr)
    /// reads them.
    pub const NAMES: &'static [&'static str] = &["explicit", "admissible"];

    /// Returns the name: `explicit` or `admissible`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Explicit => "explicit",
            Self::Admissible => "admissible",
        }
    }
}

impl std::str::FromStr for Structural {
    type Err = crate::Error;

    /// Reads a drawing of structural rules by its name, one of [`NAMES`](Self::NAMES).
    fn from_str(name: &str) -> Result<Self, crate::Error> {
        crate::name::named(
            Self::ALL,
            Self::name,
            name,
            "drawing of structural rules",
            Self::NAMES,
        )
    }
}

impl ViewOptions {
    /// The default of [`classical`](Self::classical): one-sided, as the
    /// calculus is.
    pub const DEFAULT_CLASSICAL: ClassicalSides = ClassicalSides::One;

    /// The default of [`structural`](Self::structural): structural rules
    /// left out where admissible. This is how a first course writes LK and
    /// LJ: the axiom takes a context, and both premises share the context.
    pub const DEFAULT_STRUCTURAL: Structural = Structural::Admissible;

    /// The default of [`layout`](Self::layout): a proof tree, which every
    /// suite draws.
    pub const DEFAULT_LAYOUT: Layout = Layout::Tree;

    /// Returns the options with another [`layout`](Self::layout).
    #[must_use]
    pub const fn with_layout(self, layout: Layout) -> Self {
        Self { layout, ..self }
    }

    /// Returns the options with another [`structural`](Self::structural).
    #[must_use]
    pub const fn with_structural(self, structural: Structural) -> Self {
        Self { structural, ..self }
    }

    /// Returns the options with another [`classical`](Self::classical).
    #[must_use]
    pub const fn with_classical(self, classical: ClassicalSides) -> Self {
        Self { classical, ..self }
    }

    /// Returns whether a derivation of the linear suite in `mode` is drawn
    /// two-sided as its sequent was written
    /// ([`TwoSided`](crate::linear::TwoSided)): [`classical`](Self::classical)
    /// is two-sided and the mode is classical and commutative. Every other
    /// mode draws as the derivation is.
    pub fn draws_as_written(&self, mode: crate::linear::Mode) -> bool {
        self.classical == ClassicalSides::Two
            && !mode.is_intuitionistic()
            && mode.order() == crate::linear::Order::Commutative
    }

    /// Returns the options with another [`compact`](Self::compact).
    #[must_use]
    pub const fn with_compact(self, compact: Compact) -> Self {
        Self { compact, ..self }
    }

    /// Returns the options with another [`sides`](Self::sides).
    #[must_use]
    pub const fn with_sides(self, sides: Sides) -> Self {
        Self { sides, ..self }
    }
}

/// The mark at the end of the label of an inference that stands for a run
/// of a structural rule, as in `?w*`.
pub(crate) const RUN: &str = "*";

/// One part of a label's markup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part<'a> {
    /// A symbol: a connective, unit or quantifier character, or `*`.
    Symbol(char),
    /// Text set upright.
    Text(&'a str),
    /// A subscript, its text set upright.
    Sub(&'a str),
    /// A superscript, its text set upright: the marks of the hypotheses a
    /// rule of natural deduction discharges.
    Sup(&'a str),
}

/// The mark before a character of a label that is text, whatever the
/// markup makes of it otherwise: a rule file's rule named `and_intro`
/// writes its `_` so. No label typed by hand holds it, being a control
/// character.
pub(crate) const LITERAL: char = '\u{7}';

/// The mark before a `{…}` group of a label set as a superscript: the
/// marks of the hypotheses a rule discharges, `→I¹`. A control character,
/// so no label typed by hand holds it.
pub(crate) const RAISED: char = '\u{8}';

/// Returns whether a character of a label is a symbol.
fn symbol(c: char) -> bool {
    matches!(
        c,
        '⊗' | '⅋'
            | '&'
            | '⊕'
            | '⊸'
            | '\\'
            | '/'
            | '!'
            | '?'
            | '⊤'
            | '⊥'
            | '0'
            | '1'
            | '*'
            | '∧'
            | '∨'
            | '→'
            | '¬'
            | '↔'
            | '∀'
            | '∃'
            | '□'
            | '◇'
    )
}

/// Returns the parts of a label's markup in order. A `_` at the end
/// gives an empty subscript, and a `{` that is never closed makes the
/// rest of the label its subscript.
pub(crate) fn parts(markup: &str) -> Vec<Part<'_>> {
    let mut parts = Vec::new();
    let mut rest = markup;
    while let Some(c) = rest.chars().next() {
        if c == RAISED {
            let after = &rest[c.len_utf8()..];
            let (group, next) = match after.strip_prefix('{') {
                Some(group) => group.split_once('}').unwrap_or((group, "")),
                None => ("", after),
            };
            parts.push(Part::Sup(group));
            rest = next;
        } else if c == LITERAL {
            let after = &rest[c.len_utf8()..];
            let next = after.chars().next().map_or(0, char::len_utf8);
            if next > 0 {
                parts.push(Part::Text(&after[..next]));
            }
            rest = &after[next..];
        } else if c == '_' {
            let after = &rest[1..];
            let (sub, next) = match after.strip_prefix('{') {
                Some(group) => group.split_once('}').unwrap_or((group, "")),
                None => after.split_at(after.chars().next().map_or(0, char::len_utf8)),
            };
            parts.push(Part::Sub(sub));
            rest = next;
        } else if symbol(c) {
            parts.push(Part::Symbol(c));
            rest = &rest[c.len_utf8()..];
        } else {
            let end = rest
                .find(|c: char| c == '_' || c == LITERAL || c == RAISED || symbol(c))
                .unwrap_or(rest.len());
            parts.push(Part::Text(&rest[..end]));
            rest = &rest[end..];
        }
    }
    parts
}

/// Returns a character raised as Unicode writes it: a digit as its
/// superscript character, anything else as it is.
pub(crate) fn superscript(c: char) -> char {
    match c {
        '1' => '¹',
        '2' => '²',
        '3' => '³',
        '0' | '4'..='9' => c
            .to_digit(10)
            .and_then(|d| char::from_u32(0x2070 + d))
            .unwrap_or(c),
        c => c,
    }
}

/// Returns a label's markup as plain Unicode text: subscript digits
/// become subscript characters, and everything else stays as it is.
pub(crate) fn plain(markup: &str) -> String {
    let mut out = String::new();
    for part in parts(markup) {
        match part {
            Part::Symbol(c) => out.push(c),
            Part::Text(text) => out.push_str(text),
            Part::Sub(text) => out.extend(text.chars().map(|c| match c.to_digit(10) {
                Some(d) => char::from_u32(0x2080 + d).unwrap(),
                None => c,
            })),
            Part::Sup(text) => out.extend(text.chars().map(superscript)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Markup splits into symbols, upright text and subscripts.
    #[test]
    fn markup_parts() {
        use Part::*;
        assert_eq!(
            parts("&L_1"),
            [Symbol('&'), Text("L"), Sub("1")],
            "a subscript of one character"
        );
        assert_eq!(parts("⊕_{R2}x"), [Symbol('⊕'), Sub("R2"), Text("x")]);
        assert_eq!(parts("ax"), [Text("ax")]);
        assert_eq!(parts("a_"), [Text("a"), Sub("")]);
    }
}
