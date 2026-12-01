// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The first-order tables of a linear sequent: its symbols, its terms,
//! their argument lists, each atom as a predicate applied to arguments,
//! and the names of its bound variables. A propositional sequent has empty
//! tables and pays nothing for them.

use super::TermId;

/// The first-order tables of a linear sequent, its binders named by term.
pub(crate) type FirstOrder = crate::terms::FirstOrder<TermId>;

/// The builder of a linear sequent's first-order tables.
pub(crate) type Interner = crate::terms::Interner<TermId>;
