// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

use super::{NodeId, Sequent};
use crate::notation::{TEXT, Walk};
use std::fmt::{Display, Formatter, Result as FmtResult};

/// A formula of a sequent, as a value that `Display` prints in one-sided
/// notation. [`Sequent::formula`] returns one.
#[derive(Clone, Copy, Debug)]
pub struct Formula<'a> {
    /// The sequent whose arena and atom names the formula lives in.
    sequent: &'a Sequent,
    /// The formula's root term.
    id: NodeId,
}

impl Sequent {
    /// Returns the walk over the formula rooted at `id`, which must belong
    /// to this sequent: the stops a printer of the formula in another
    /// syntax follows. Each stop names a node that [`Sequent::node`]
    /// returns.
    ///
    /// # Examples
    ///
    #[cfg_attr(feature = "parse", doc = "```")]
    #[cfg_attr(not(feature = "parse"), doc = "```ignore")]
    /// use deduxit::notation::Visit;
    /// use deduxit::linear::{Sequent, Node};
    ///
    /// let sequent: Sequent = "⊢ a ⊗ !b".parse().unwrap();
    /// let mut out = String::new();
    /// for visit in sequent.walk(sequent.roots()[0]) {
    ///     match visit {
    ///         Visit::Enter(id) => match sequent.node(id) {
    ///             Node::Atom(a) => out += sequent.atom_name(a),
    ///             Node::Tensor(..) => out += "(",
    ///             Node::Bang(_) => out += "!",
    ///             _ => unreachable!(),
    ///         },
    ///         Visit::Between(..) => out += " * ",
    ///         Visit::Exit(id) if sequent.node(id).kind().arity() == 2 => out += ")",
    ///         Visit::Exit(_) => {}
    ///     }
    /// }
    /// assert_eq!(out, "(a * !b)");
    /// ```
    ///
    /// # Panics
    ///
    /// The walk panics if `id` is past the end of the arena, as an id of
    /// another sequent can be.
    pub fn walk(&self, id: NodeId) -> Walk<'_, NodeId> {
        debug_assert!(id.index() < self.terms.len());
        Walk::new(id, |k| self.node(k).operand_pair())
    }

    /// Returns the formula rooted at `id`, which must belong to this
    /// sequent, as a value that prints it.
    ///
    /// # Panics
    ///
    /// Printing it panics if `id` is past the end of the arena, as an id
    /// of another sequent can be.
    pub fn formula(&self, id: NodeId) -> Formula<'_> {
        debug_assert!(id.index() < self.terms.len());
        Formula { sequent: self, id }
    }
}

impl Display for Formula<'_> {
    /// Writes the formula with brackets around every binary subformula and
    /// every quantifier inside another formula.
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        TEXT.term(f, self.sequent, self.id, false)
    }
}

impl Display for Sequent {
    /// Writes the sequent one-sided: `⊢` followed by its formulas,
    /// separated by commas.
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        TEXT.one_sided(f, self)
    }
}
