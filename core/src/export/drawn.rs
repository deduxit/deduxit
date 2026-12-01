// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! What the outputs read from a derivation of any suite to draw it.

#[cfg(any(feature = "latex", feature = "typst"))]
use crate::view::RUN;
use crate::view::{InfId, Labels};
#[cfg(any(feature = "latex", feature = "typst"))]
use std::borrow::Cow;
use std::fmt::Write;

/// What an output needs from a derivation to draw it: the tree, each
/// inference's rule and label, and each inference's sequent, as text or
/// in a target's notation. Five derivations implement it, so every output
/// draws each: the linear derivation, its two-sided classical view
/// (`TwoSided`), a derivation of LK or LJ, a lambda-term's typing
/// derivation and the drawing of a derivation in a calculus given as
/// data.
pub(crate) trait Drawn {
    /// Returns how many rules the calculus has: a rule is a number below
    /// it.
    fn rules(&self) -> usize;

    /// Returns the rule of an open goal, if the calculus has one.
    fn open(&self) -> Option<usize>;

    /// Returns the label of a rule under `labels`, in the label markup, or
    /// `None` where it has none: an open goal, or every rule when labels
    /// are off.
    fn markup<'a>(&'a self, rule: usize, labels: &'a Labels) -> Option<&'a str>;

    /// Returns the number of inferences.
    fn len(&self) -> usize;

    /// Returns the root, the last inference.
    fn root(&self) -> InfId;

    /// Returns the premises of an inference, in the rule's order; each
    /// precedes it.
    fn premises(&self, id: InfId) -> &[InfId];

    /// Returns the rule of an inference, a number below [`rules`](Self::rules).
    fn rule(&self, id: InfId) -> usize;

    /// Returns the name of an inference's rule, as the numbered list of
    /// steps writes it.
    fn name(&self, id: InfId) -> &str;

    /// Returns how many applications of its rule an inference stands for.
    fn times(&self, id: InfId) -> u32;

    /// Writes the sequent an inference concludes in Unicode, as the text
    /// tree shows it.
    fn write_sequent(&self, out: &mut impl Write, id: InfId) -> std::fmt::Result;

    /// Writes the sequent an inference concludes in a target's notation,
    /// as [`Notation::sequent`](crate::notation::Notation::sequent)
    /// does with `aligned` and `marks`.
    #[cfg(any(feature = "latex", feature = "typst", feature = "svg"))]
    fn sequent(
        &self,
        out: &mut String,
        notation: &crate::notation::Notation,
        id: InfId,
        aligned: bool,
        marks: bool,
    );

    /// Returns the positions of the formulas of an inference's sequent in
    /// the order [`sequent`](Self::sequent) writes them, hypotheses first.
    #[cfg(feature = "svg")]
    fn positions(&self, id: InfId) -> Vec<usize>;

    /// Returns whether an inference is an open goal.
    fn is_open(&self, id: InfId) -> bool {
        self.open() == Some(self.rule(id))
    }

    /// Returns the rule whose inferences are drawn as their sequent alone,
    /// with no line and no label, if the calculus has one: a hypothesis of
    /// natural deduction, which stands at a leaf as a formula, as
    /// textbooks draw it.
    fn bare(&self) -> Option<usize> {
        None
    }

    /// Returns whether an inference is drawn as its sequent alone
    /// ([`bare`](Self::bare)).
    #[cfg(any(feature = "latex", feature = "typst", feature = "svg"))]
    fn is_bare(&self, id: InfId) -> bool {
        self.bare() == Some(self.rule(id))
    }

    /// Returns the label of an inference as [`markup`](Self::markup) does,
    /// followed by [`RUN`] when the inference stands for a run of its rule.
    #[cfg(any(feature = "latex", feature = "typst"))]
    fn label<'l>(&'l self, id: InfId, labels: &'l Labels) -> Option<Cow<'l, str>> {
        let markup = self.markup(self.rule(id), labels)?;
        Some(match self.times(id) {
            1 => Cow::Borrowed(markup),
            _ => Cow::Owned(format!("{markup}{RUN}")),
        })
    }
}
