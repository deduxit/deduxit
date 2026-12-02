// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

#[cfg(any(test, feature = "parse", feature = "serialize"))]
use crate::Error;

/// The index of a node in a sequent's arena of formulas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
pub struct NodeId(u32);

impl NodeId {
    /// Wraps a raw arena index.
    pub const fn new(index: u32) -> Self {
        Self(index)
    }

    /// Returns the raw arena index.
    pub const fn get(self) -> u32 {
        self.0
    }

    /// Returns the index as a `usize`, for indexing the arena.
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// An atomic formula, by its index in a sequent's table of atoms.
///
/// An atom is a predicate symbol applied to its arguments. The table holds
/// each atom once, so two literals of one atom are two occurrences of one
/// atomic formula. Every atom of a propositional sequent is nullary. A
/// ground atom such as `p(a)` behaves as a propositional one: only an atom
/// under a quantifier has a bound variable among its arguments
/// ([`Sequent::atom_is_open`](super::Sequent::atom_is_open)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
pub struct Atom(u32);

impl Atom {
    /// Wraps a raw index into the atom table.
    pub const fn new(index: u32) -> Self {
        Self(index)
    }

    /// Returns the raw index into the atom table.
    pub const fn get(self) -> u32 {
        self.0
    }

    /// Returns the index as a `usize`, for indexing the atom table.
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// A node of a formula in negation normal form, which refers to its
/// operands by arena index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Node {
    /// An atom `a`.
    Atom(Atom),
    /// The negation `~a` of an atom.
    DualAtom(Atom),
    /// `1`, the unit of `⊗`.
    One,
    /// `⊥`, the unit of `⅋`.
    Bot,
    /// `⊤`, the unit of `&`.
    Top,
    /// `0`, the unit of `⊕`.
    Zero,
    /// `A ⊗ B`
    Tensor(NodeId, NodeId),
    /// `A ⅋ B`
    Par(NodeId, NodeId),
    /// `A & B`
    With(NodeId, NodeId),
    /// `A ⊕ B`
    Plus(NodeId, NodeId),
    /// `!A`
    Bang(NodeId),
    /// `?A`
    Quest(NodeId),
    /// `∀x.A`: a quantifier and its body.
    ///
    /// In the body, the variable it binds is the bound variable of index
    /// 0, and the variables of the quantifiers above it are shifted up by
    /// one. Variables have no names in the node, so two quantifiers that
    /// differ only in their variable's name are one node. The name is kept
    /// beside the arena, for printing.
    Forall(NodeId),
    /// `∃x.A`: a quantifier and its body, as for [`Forall`](Self::Forall).
    Exists(NodeId),
}

/// A node is a tag and at most two arena indices. Every arena, and every
/// table keyed by nodes, grows with its size.
const _: () = assert!(size_of::<Node>() == 12);

impl std::hash::Hash for Node {
    /// Hashes the term as one word: its two indices (the second zero where
    /// there is none), with its kind in the top byte.
    ///
    /// The kind is XORed over the second index's top bits, which only an
    /// arena past 2²⁴ terms fills. That costs one write for every variant,
    /// where the derived hash writes the discriminant and each field.
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        use Node::*;
        let (a, b) = match *self {
            Atom(a) | DualAtom(a) => (a.0, 0),
            One | Bot | Top | Zero => (0, 0),
            Tensor(k, l) | Par(k, l) | With(k, l) | Plus(k, l) => (k.0, l.0),
            Bang(k) | Quest(k) | Forall(k) | Exists(k) => (k.0, 0),
        };
        let kind = u64::from(self.kind() as u8) << 56;
        state.write_u64(u64::from(a) | (u64::from(b) << 32) ^ kind);
    }
}

/// The kind of a node: its connective, or which literal it is.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    /// An atom `a`.
    Atom,
    /// The negation `~a` of an atom.
    DualAtom,
    /// `1`
    One,
    /// `⊥`
    Bot,
    /// `⊤`
    Top,
    /// `0`
    Zero,
    /// `⊗`
    Tensor,
    /// `⅋`
    Par,
    /// `&`
    With,
    /// `⊕`
    Plus,
    /// `!`
    Bang,
    /// `?`
    Quest,
    /// `∀`
    Forall,
    /// `∃`
    Exists,
}

impl Kind {
    /// Returns the kind of the dual node: `⊗` for `⅋`, `Atom` for `DualAtom`, …
    #[must_use]
    pub const fn dual(self) -> Self {
        use Kind::*;
        match self {
            Atom => DualAtom,
            DualAtom => Atom,
            One => Bot,
            Bot => One,
            Top => Zero,
            Zero => Top,
            Tensor => Par,
            Par => Tensor,
            With => Plus,
            Plus => With,
            Bang => Quest,
            Quest => Bang,
            Forall => Exists,
            Exists => Forall,
        }
    }

    /// Returns how many operands a node of this kind has: 0, 1 or 2.
    pub const fn arity(self) -> u8 {
        use Kind::*;
        match self {
            Atom | DualAtom | One | Bot | Top | Zero => 0,
            Bang | Quest | Forall | Exists => 1,
            Tensor | Par | With | Plus => 2,
        }
    }

    /// Returns whether this is a literal, `a` or `~a`.
    pub const fn is_literal(self) -> bool {
        matches!(self, Kind::Atom | Kind::DualAtom)
    }

    /// Returns whether this is a binder, `∀` or `∃`.
    pub const fn is_binder(self) -> bool {
        matches!(self, Kind::Forall | Kind::Exists)
    }
}

impl Node {
    /// Returns the kind of this node.
    pub const fn kind(self) -> Kind {
        use Node::*;
        match self {
            Atom(_) => Kind::Atom,
            DualAtom(_) => Kind::DualAtom,
            One => Kind::One,
            Bot => Kind::Bot,
            Top => Kind::Top,
            Zero => Kind::Zero,
            Tensor(..) => Kind::Tensor,
            Par(..) => Kind::Par,
            With(..) => Kind::With,
            Plus(..) => Kind::Plus,
            Bang(_) => Kind::Bang,
            Quest(_) => Kind::Quest,
            Forall(_) => Kind::Forall,
            Exists(_) => Kind::Exists,
        }
    }

    /// Returns the atom of a literal, or `None` for any other node.
    pub const fn atom(self) -> Option<Atom> {
        match self {
            Node::Atom(a) | Node::DualAtom(a) => Some(a),
            Node::One
            | Node::Bot
            | Node::Top
            | Node::Zero
            | Node::Tensor(..)
            | Node::Par(..)
            | Node::With(..)
            | Node::Plus(..)
            | Node::Bang(_)
            | Node::Quest(_)
            | Node::Forall(_)
            | Node::Exists(_) => None,
        }
    }

    /// Returns the node dualised (`⊗` to `⅋`, `a` to
    /// `~a`, …) with the same operands. To dualise a whole formula,
    /// dualise every node, as the parser does when it pushes a negation
    /// down to the atoms.
    #[must_use]
    pub const fn dual(self) -> Self {
        use Node::*;
        match self {
            Atom(a) => DualAtom(a),
            DualAtom(a) => Atom(a),
            One => Bot,
            Bot => One,
            Top => Zero,
            Zero => Top,
            Tensor(k, l) => Par(k, l),
            Par(k, l) => Tensor(k, l),
            With(k, l) => Plus(k, l),
            Plus(k, l) => With(k, l),
            Bang(k) => Quest(k),
            Quest(k) => Bang(k),
            Forall(k) => Exists(k),
            Exists(k) => Forall(k),
        }
    }

    /// Returns the operands in order: none for a literal or a unit, one for
    /// `!`, `?` and a quantifier (its body), and the left one then the
    /// right one for a binary connective.
    pub fn operands(self) -> impl Iterator<Item = NodeId> {
        let (first, second) = self.operand_pair();
        first.into_iter().chain(second)
    }

    /// Returns the first and the second operand, each if there is one.
    pub(crate) const fn operand_pair(self) -> (Option<NodeId>, Option<NodeId>) {
        use Node::*;
        match self {
            Tensor(k, l) | Par(k, l) | With(k, l) | Plus(k, l) => (Some(k), Some(l)),
            Bang(k) | Quest(k) | Forall(k) | Exists(k) => (Some(k), None),
            Atom(_) | DualAtom(_) | One | Bot | Top | Zero => (None, None),
        }
    }

    /// Returns the node with every operand's index replaced by what `f` maps
    /// it to.
    pub(crate) fn map_operands(self, mut f: impl FnMut(NodeId) -> NodeId) -> Self {
        use Node::*;
        match self {
            Tensor(k, l) => Tensor(f(k), f(l)),
            Par(k, l) => Par(f(k), f(l)),
            With(k, l) => With(f(k), f(l)),
            Plus(k, l) => Plus(f(k), f(l)),
            Bang(k) => Bang(f(k)),
            Quest(k) => Quest(f(k)),
            Forall(k) => Forall(f(k)),
            Exists(k) => Exists(f(k)),
            leaf @ Atom(_)
            | leaf @ DualAtom(_)
            | leaf @ One
            | leaf @ Bot
            | leaf @ Top
            | leaf @ Zero => leaf,
        }
    }

    /// Shifts the atom and subterm indices by the given offsets.
    pub(crate) fn offset(self, atoms: u32, terms: u32) -> Self {
        use Node::*;
        match self {
            Atom(a) => Atom(self::Atom(a.0 + atoms)),
            DualAtom(a) => DualAtom(self::Atom(a.0 + atoms)),
            other @ One
            | other @ Bot
            | other @ Top
            | other @ Zero
            | other @ Tensor(..)
            | other @ Par(..)
            | other @ With(..)
            | other @ Plus(..)
            | other @ Bang(_)
            | other @ Quest(_)
            | other @ Forall(_)
            | other @ Exists(_) => other.map_operands(|k| NodeId(k.0 + terms)),
        }
    }

    /// Checks that the node refers only to atoms below `atom_bound` and to
    /// subterms below `term_bound`.
    #[cfg(any(test, feature = "parse", feature = "serialize"))]
    pub(crate) fn check_bounds(self, atom_bound: u32, term_bound: u32) -> Result<(), Error> {
        if let Some(a) = self.atom()
            && a.0 >= atom_bound
        {
            return Err(Error::IndexOutOfBounds {
                space: crate::limits::Space::Atom,
                index: a.index(),
                len: atom_bound as usize,
            });
        }
        for k in self.operands() {
            if k.0 >= term_bound {
                return Err(Error::NotTopological {
                    space: crate::limits::Space::Term,
                    index: k.index(),
                    parent: term_bound as usize,
                });
            }
        }
        Ok(())
    }
}
