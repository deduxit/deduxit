// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

// A new variant of an enum matched here must not fall into an existing
// arm unnoticed.
#![deny(clippy::wildcard_enum_match_arm)]

pub(crate) mod ill;
pub(crate) mod instances;
pub(crate) mod reading;
/// Bitsets over occurrence ids.
pub(crate) mod set;
pub(crate) mod written;

pub use ill::{IllSequent, IllSyntax, InputOptions};
pub use instances::{FrameId, Instances};
pub use reading::{IllConnective, IllFormula, Position, Reading, ShapeError};
pub(crate) use set::OccSet;
pub use written::{ClassicalSequent, Written};

use crate::Error;
use crate::limits::{Limits, Refusal, Space};
use crate::linear::sequents::{Atom, Formula, Kind, NodeId, Sequent};
use std::ops::Not;

/// The index of a subformula occurrence in a [`Forest`]: the position of the
/// occurrence in a depth-first preorder walk over the root formulas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
pub struct OccId(u32);

impl OccId {
    /// Wraps a raw occurrence index.
    pub const fn new(index: u32) -> Self {
        Self(index)
    }

    /// Returns the raw occurrence index.
    pub const fn get(self) -> u32 {
        self.0
    }

    /// Returns the index as a `usize`, for indexing per-occurrence arrays.
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// A member of a sequent held by a proof, a derivation, a session or a
/// goal.
///
/// A member below the forest's length is the occurrence with that id, so
/// it is the same number in every owner. The public API lists the members
/// of a sequent as `Member`s; [`Forest`] and [`Reading`] take
/// [`OccId`]s.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
pub struct Member(u32);

impl Member {
    /// Wraps a raw member index.
    pub const fn new(raw: u32) -> Self {
        Self(raw)
    }

    /// Returns the raw member index.
    pub const fn get(self) -> u32 {
        self.0
    }

    /// Returns the index as a `usize`.
    pub const fn index(self) -> usize {
        self.0 as usize
    }

    /// Returns the occurrence this member is, or `None` when it is no
    /// occurrence of `forest`.
    pub fn occurrence(self, forest: &Forest) -> Option<OccId> {
        (self.index() < forest.len()).then_some(OccId(self.0))
    }

    /// Returns the occurrence with this member's number, unchecked: right
    /// for an owner without an instance table, whose members are all
    /// occurrences.
    pub(crate) const fn occ(self) -> OccId {
        OccId(self.0)
    }
}

impl From<OccId> for Member {
    /// The member that is the occurrence.
    fn from(o: OccId) -> Self {
        Self(o.0)
    }
}

const _: () = assert!(size_of::<Member>() == 4);

/// The raw index that stands for "no occurrence" in the forest's arrays.
const NONE: u32 = u32::MAX;

/// Which literal of an atom `a` an occurrence is: `a` itself or its negation
/// `~a`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sign {
    /// The atom `a`, an `Atom` term.
    Atom,
    /// The negation `~a`, a `DualAtom` term.
    Dual,
}

impl Not for Sign {
    type Output = Self;

    /// The other literal of the same atom.
    fn not(self) -> Self {
        match self {
            Sign::Atom => Sign::Dual,
            Sign::Dual => Sign::Atom,
        }
    }
}

/// The polarity of a formula in focused proof search.
///
/// A rule is invertible when its premises are provable whenever its
/// conclusion is. The rules of the negative connectives (`⅋ ⊥ & ⊤ ? ∀`)
/// are invertible, so the search decomposes them at once. Those of the
/// positive connectives (`⊗ 1 ⊕ 0 ! ∃`) are not, so the search decomposes
/// them under focus. The search chooses a literal's polarity per atom, by
/// its [`Bias`](crate::linear::search::Bias).
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Polarity {
    /// `⊗ 1 ⊕ 0 ! ∃`, and the literals the bias makes positive.
    Positive,
    /// `⅋ ⊥ & ⊤ ? ∀`, and the literals the bias makes negative.
    Negative,
}

impl Not for Polarity {
    type Output = Self;

    /// The other polarity.
    fn not(self) -> Self {
        match self {
            Polarity::Positive => Polarity::Negative,
            Polarity::Negative => Polarity::Positive,
        }
    }
}

impl Kind {
    /// Returns the sign of a literal kind, or `None` for a connective.
    pub const fn sign(self) -> Option<Sign> {
        match self {
            Kind::Atom => Some(Sign::Atom),
            Kind::DualAtom => Some(Sign::Dual),
            Kind::One
            | Kind::Bot
            | Kind::Top
            | Kind::Zero
            | Kind::Tensor
            | Kind::Par
            | Kind::With
            | Kind::Plus
            | Kind::Bang
            | Kind::Quest
            | Kind::Forall
            | Kind::Exists => None,
        }
    }

    /// Returns the polarity of a connective, or `None` for a literal, whose
    /// polarity is a per-atom choice. `∃` is positive (its witness is a
    /// choice) and `∀` negative (its eigenvariable is fresh, so the rule
    /// is invertible).
    pub const fn polarity(self) -> Option<Polarity> {
        use Kind::*;
        match self {
            Atom | DualAtom => None,
            Tensor | One | Plus | Zero | Bang | Exists => Some(Polarity::Positive),
            Par | Bot | With | Top | Quest | Forall => Some(Polarity::Negative),
        }
    }
}

/// The subformula occurrences of a sequent, numbered so that every subtree
/// is a contiguous range of ids, with what proof search asks of each
/// occurrence and of each atom.
///
/// The numbering is a depth-first preorder walk: the roots in the order
/// [`Sequent::roots`] lists them, and below a connective its left subterm
/// before its right one. So:
/// - a root comes before everything below it;
/// - the left child of `o` is `o + 1`, and the right child follows the
///   left child's subtree;
/// - the subtree of `o` is exactly the ids `o .. o + size(o)`.
///
/// Two occurrences of one arena term are distinct ids that share a
/// [`NodeId`].
///
/// A sequent with cut formulas ([`Sequent::cuts`]) has a tree for each
/// cut formula `A` and one for its dual `A⊥` after the roots' trees, in
/// the same preorder, `A` then `A⊥` per pair. [`roots`](Self::roots) is
/// still the conclusion, and [`ids`](Self::ids) is every occurrence.
/// [`cut_pairs`](Self::cut_pairs), [`dual`](Self::dual) and
/// [`is_conclusion`](Self::is_conclusion) tell the trees apart. The two
/// trees of a pair have one shape, so the occurrence of `A⊥` dual to `x`
/// in `A` is `x + size(A)`.
///
/// A forest owns a copy of its sequent, so it can print an occurrence as a
/// formula. Everything else it holds per occurrence is an array of `u32`
/// or smaller.
///
/// Every accessor that takes an [`OccId`] panics for an id past the
/// forest's end, such as one of another forest. [`Member::occurrence`] and
/// [`len`](Self::len) check an id first.
///
/// # Examples
///
#[cfg_attr(feature = "parse", doc = "```")]
#[cfg_attr(not(feature = "parse"), doc = "```ignore")]
/// use deduxit::linear::{Forest, Kind, Sequent, Sign};
///
/// // ⊢ ~A, A ⊗ ~B, B
/// let sequent: Sequent = "A, A -o B |- B".parse()?;
/// let forest = Forest::new(&sequent)?;
/// assert_eq!(forest.len(), 5);
///
/// let tensor = forest.roots()[1];
/// assert_eq!(forest.kind(tensor), Kind::Tensor);
/// assert_eq!(forest.size(tensor), 3);
/// let (left, right) = (forest.left(tensor).unwrap(), forest.right(tensor).unwrap());
/// assert_eq!(forest.formula(left).to_string(), "A");
/// assert_eq!(forest.formula(right).to_string(), "~B");
/// assert_eq!(forest.parent(right), Some(tensor));
/// assert_eq!(forest.lca(left, right), Some(tensor));
///
/// // Every literal of an atom, by sign, in id order.
/// let a = sequent.find_atom("A").unwrap();
/// assert_eq!(forest.literals(a, Sign::Atom), [left]);
/// assert_eq!(forest.literals(a, Sign::Dual), [forest.roots()[0]]);
/// # Ok::<(), deduxit::Error>(())
/// ```
///
/// Two forests are equal when their sequents are, cut formulas included:
/// everything else a forest holds is computed from those.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Forest {
    /// The sequent the occurrences are of.
    sequent: Sequent,
    /// The occurrence of each root formula, in the sequent's order.
    roots: Box<[OccId]>,
    /// The occurrence of each cut formula `A`, in the sequent's order;
    /// its dual's tree follows its own, so `A⊥` is at `a + size(a)`.
    cuts: Box<[OccId]>,
    /// Per occurrence, its arena term.
    term: Box<[NodeId]>,
    /// Per occurrence, the kind of its term.
    kind: Box<[Kind]>,
    /// Per occurrence, its parent, or `NONE` for a root.
    parent: Box<[u32]>,
    /// Per occurrence, the root it lies below (itself for a root).
    root: Box<[OccId]>,
    /// Per occurrence, the number of occurrences in its subtree, itself
    /// included.
    size: Box<[u32]>,
    /// Per occurrence, the number of ancestors it has.
    depth: Box<[u32]>,
    /// Every literal occurrence, grouped by atom, then by sign (`Atom` first),
    /// in ascending id order within a group.
    literals: Box<[OccId]>,
    /// Where each group of `literals` starts: group `2a` holds the `Atom`
    /// literals of atom `a`, group `2a + 1` its `DualAtom` literals, and the
    /// last entry is the total.
    literal_start: Box<[u32]>,
}

impl Forest {
    /// The most occurrences a forest can hold: the ids are `u32`, and the
    /// last one stands for "no occurrence".
    pub(crate) const MOST: u64 = NONE as u64 - 1;

    /// Returns the bytes the forest's allocations take, the sequent's
    /// included: what a search over it holds besides its own structures.
    pub(crate) fn held_bytes(&self) -> usize {
        let sequent = &self.sequent;
        size_of_val(&*self.roots)
            + size_of_val(&*self.cuts)
            + size_of_val(&*self.term)
            + size_of_val(&*self.kind)
            + size_of_val(&*self.parent)
            + size_of_val(&*self.root)
            + size_of_val(&*self.size)
            + size_of_val(&*self.depth)
            + size_of_val(&*self.literals)
            + size_of_val(&*self.literal_start)
            + sequent.terms.capacity() * size_of::<crate::linear::sequents::Node>()
            + sequent.roots.capacity() * size_of::<NodeId>()
            + sequent
                .atoms
                .iter()
                .map(|name| size_of::<String>() + name.capacity())
                .sum::<usize>()
    }

    /// Builds the forest of a sequent within the default
    /// [`Limits::occurrences`], keeping a copy of the sequent.
    ///
    /// A forest takes about 25 bytes per occurrence. An arena that shares
    /// its subterms can unfold to exponentially more occurrences than it
    /// has terms, so a sequent of a few hundred bytes can ask for
    /// gigabytes. The bound refuses such a sequent before anything of that
    /// size is built.
    ///
    /// # Errors
    ///
    /// [`Refusal::Occurrences`] past the bound, and [`Refusal::Index`] for
    /// more occurrences than a forest indexes (2³² − 2), whatever the
    /// bound.
    pub fn new(sequent: &Sequent) -> Result<Self, Error> {
        Self::within(sequent, &Limits::default())
    }

    /// Builds the forest of a sequent of at most `limits.occurrences`
    /// subformula occurrences ([`Sequent::occurrences`] counts them),
    /// keeping a copy of the sequent, as [`new`](Self::new) does.
    ///
    /// # Errors
    ///
    /// As [`new`](Self::new)'s, under `limits`.
    pub fn within(sequent: &Sequent, limits: &Limits) -> Result<Self, Error> {
        let sizes = Self::measure(sequent, limits)?;
        Ok(Self::build(sequent.clone(), &sizes))
    }

    /// Builds the forest of a sequent as [`within`](Self::within) does,
    /// taking the sequent instead of copying it, which saves memory on a
    /// sequent of millions of terms.
    ///
    /// # Errors
    ///
    /// As [`within`](Self::within)'s.
    pub fn from_owned(sequent: Sequent, limits: &Limits) -> Result<Self, Error> {
        let sizes = Self::measure(&sequent, limits)?;
        Ok(Self::build(sequent, &sizes))
    }

    /// Returns the number of occurrences below every arena term of a
    /// sequent, the term's own included, or the refusal when the sequent
    /// has more occurrences than the limits or a forest allow.
    fn measure(sequent: &Sequent, limits: &Limits) -> Result<Vec<u64>, Error> {
        let sizes = sequent.sizes();
        let occurrences = sequent.occurrences_of(&sizes);
        if let Some(limit) = limits.occurrences
            && occurrences > limit
        {
            return Err(Error::Refused(Refusal::Occurrences { occurrences, limit }));
        }
        if occurrences > Self::MOST {
            return Err(Error::Refused(Refusal::Index {
                what: Space::Occurrence,
                count: occurrences,
                most: Self::MOST,
            }));
        }
        Ok(sizes)
    }

    /// Returns the sequent the occurrences are of, giving the forest up.
    pub(crate) fn into_sequent(self) -> Sequent {
        self.sequent
    }

    /// Returns the sequent the forest was built from.
    pub fn sequent(&self) -> &Sequent {
        &self.sequent
    }

    /// Returns the number of occurrences, which is the width of an
    /// occurrence set of this forest.
    pub fn len(&self) -> usize {
        self.term.len()
    }

    /// Returns whether the forest has no occurrence: the sequent has no
    /// formula and no cut formula.
    pub fn is_empty(&self) -> bool {
        self.term.is_empty()
    }

    /// Returns every occurrence id in ascending order.
    pub fn ids(&self) -> impl DoubleEndedIterator<Item = OccId> + ExactSizeIterator {
        (0..self.term.len() as u32).map(OccId::new)
    }

    /// Returns the roots as members, in the order the sequent lists them.
    #[cfg(any(feature = "latex", feature = "typst", feature = "svg"))]
    pub(crate) fn root_members(&self) -> Vec<Member> {
        self.roots().iter().copied().map(Member::from).collect()
    }

    /// Returns the occurrence of each root formula, in the order the sequent
    /// lists them.
    pub fn roots(&self) -> &[OccId] {
        &self.roots
    }

    /// Returns the cut pairs, in the order the sequent lists its cut
    /// formulas ([`Sequent::cuts`]): per pair the root occurrence of the
    /// formula `A` and that of its dual `A⊥`, numbered after the roots'
    /// trees, `A` then `A⊥`. Empty for a sequent without cuts.
    pub fn cut_pairs(&self) -> impl ExactSizeIterator<Item = (OccId, OccId)> + '_ {
        self.cuts
            .iter()
            .map(|&a| (a, OccId::new(a.get() + self.size(a))))
    }

    /// Returns whether any occurrence, cut formulas included, is a
    /// quantifier, `∀` or `∃`.
    pub fn has_binders(&self) -> bool {
        self.kind.iter().any(|k| k.is_binder())
    }

    /// Returns whether the sequent has cut formulas.
    pub fn has_cuts(&self) -> bool {
        !self.cuts.is_empty()
    }

    /// Returns whether an occurrence lies in a formula of the conclusion
    /// (below a root), not in a cut formula or its dual.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    pub fn is_conclusion(&self, o: OccId) -> bool {
        self.cuts.first().is_none_or(|&first| self.root(o) < first)
    }

    /// Returns the occurrence dual to `o` across a cut pair: for an
    /// occurrence of a cut formula `A`, the one at the same place in `A⊥`,
    /// and the other way round. Returns `None` for an occurrence of the
    /// conclusion.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    pub fn dual(&self, o: OccId) -> Option<OccId> {
        let root = self.root(o);
        // `cuts` ascends and holds only the `A` roots, so the last entry
        // at or before `root` is the pair's `A`, if `root` is in a pair.
        let at = self.cuts.partition_point(|&a| a <= root).checked_sub(1)?;
        let a = self.cuts[at];
        let size = self.size(a);
        if root == a {
            Some(OccId::new(o.get() + size))
        } else if root.get() == a.get() + size {
            Some(OccId::new(o.get() - size))
        } else {
            None
        }
    }

    /// Returns whether `o` lies in a cut formula `A`, not in its dual.
    /// A [`ProofNode::Cut`](crate::linear::ProofNode::Cut) names its cut there.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    pub fn is_cut_formula(&self, o: OccId) -> bool {
        self.dual(o).is_some_and(|d| o < d)
    }

    /// Returns whether `goal` is the roots in any order, that is the
    /// sequent itself.
    pub(crate) fn is_roots(&self, goal: &[OccId]) -> bool {
        if goal.len() != self.roots.len() {
            return false;
        }
        if *goal == *self.roots {
            return true;
        }
        let mut sorted = goal.to_vec();
        sorted.sort_unstable();
        let mut roots = self.roots.to_vec();
        roots.sort_unstable();
        sorted == roots
    }

    /// Returns the arena node of an occurrence.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    pub fn node(&self, o: OccId) -> NodeId {
        self.term[o.index()]
    }

    /// Returns the kind of an occurrence's term.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    pub fn kind(&self, o: OccId) -> Kind {
        self.kind[o.index()]
    }

    /// Returns the occurrence as a value that prints its formula.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    pub fn formula(&self, o: OccId) -> Formula<'_> {
        self.sequent.formula(self.node(o))
    }

    /// Returns the parent of an occurrence, or `None` for a root.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    pub fn parent(&self, o: OccId) -> Option<OccId> {
        match self.parent[o.index()] {
            NONE => None,
            p => Some(OccId::new(p)),
        }
    }

    /// Returns the root formula an occurrence lies below, or itself if it is
    /// a root.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    pub fn root(&self, o: OccId) -> OccId {
        self.root[o.index()]
    }

    /// Returns whether two occurrences lie below the same root formula.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    pub fn same_root(&self, x: OccId, y: OccId) -> bool {
        self.root(x) == self.root(y)
    }

    /// Returns the number of occurrences in the subtree of `o`, itself
    /// included.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    pub fn size(&self, o: OccId) -> u32 {
        self.size[o.index()]
    }

    /// Returns the number of ancestors of an occurrence: 0 for a root.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    pub fn depth(&self, o: OccId) -> u32 {
        self.depth[o.index()]
    }

    /// Returns whether the occurrence is a literal, `a` or `~a`.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    pub fn is_literal(&self, o: OccId) -> bool {
        self.kind(o).is_literal()
    }

    /// Returns the atom of a literal occurrence, or `None` for a connective.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    pub fn atom(&self, o: OccId) -> Option<Atom> {
        self.sequent.node(self.node(o)).atom()
    }

    /// Returns the sign of a literal occurrence, or `None` for a connective.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    pub fn sign(&self, o: OccId) -> Option<Sign> {
        self.kind(o).sign()
    }

    /// Returns whether `x` and `y` are an atom and its negation, the two
    /// literals an axiom pairs, in either order. Every test of axiom
    /// partners in the crate asks this function, so an engine that asks it
    /// too pairs literals as the checker does.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    ///
    /// # Examples
    ///
    #[cfg_attr(feature = "parse", doc = "```")]
    #[cfg_attr(not(feature = "parse"), doc = "```ignore")]
    /// use deduxit::linear::{Forest, OccId, Sequent};
    ///
    /// let sequent: Sequent = "|- ~A, A, B".parse()?;
    /// let forest = Forest::new(&sequent)?;
    /// let [not_a, a, b] = [0, 1, 2].map(OccId::new);
    /// assert!(forest.dual_literals(not_a, a));
    /// assert!(forest.dual_literals(a, not_a));
    /// assert!(!forest.dual_literals(a, b));
    /// assert!(!forest.dual_literals(a, a));
    /// # Ok::<(), deduxit::Error>(())
    /// ```
    pub fn dual_literals(&self, x: OccId, y: OccId) -> bool {
        self.is_literal(x) && self.atom(x) == self.atom(y) && self.sign(x) != self.sign(y)
    }

    /// Returns the first child: the only subformula of `!` and `?`, the left
    /// one of a binary connective, and `None` for a literal or a unit.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    pub fn left(&self, o: OccId) -> Option<OccId> {
        (self.kind(o).arity() >= 1).then(|| OccId::new(o.0 + 1))
    }

    /// Returns the right child of a binary connective, and `None` otherwise.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    pub fn right(&self, o: OccId) -> Option<OccId> {
        (self.kind(o).arity() == 2).then(|| {
            let left = o.0 + 1;
            OccId::new(left + self.size[left as usize])
        })
    }

    /// Returns the children of an occurrence in order, left before right.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    pub fn children(&self, o: OccId) -> impl Iterator<Item = OccId> {
        self.left(o).into_iter().chain(self.right(o))
    }

    /// Returns the subtree of `o` in preorder: `o` itself first, then every
    /// occurrence below it, which are the ids `o .. o + size(o)`.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    pub fn subtree(&self, o: OccId) -> impl DoubleEndedIterator<Item = OccId> + ExactSizeIterator {
        (o.0..o.0 + self.size(o)).map(OccId::new)
    }

    /// Returns whether `o` is `ancestor` itself or lies below it.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    pub fn is_below(&self, o: OccId, ancestor: OccId) -> bool {
        ancestor.0 <= o.0 && o.0 < ancestor.0 + self.size(ancestor)
    }

    /// Returns the lowest common ancestor of two occurrences, or `None` if
    /// they lie below different roots. Walks up from `x`, so it costs the
    /// depth of `x` at most.
    ///
    /// # Panics
    ///
    /// For an id of another forest, past this one's end.
    #[inline]
    pub fn lca(&self, x: OccId, y: OccId) -> Option<OccId> {
        if !self.same_root(x, y) {
            return None;
        }
        let mut a = x;
        while !self.is_below(y, a) {
            a = self.parent(a)?;
        }
        Some(a)
    }

    /// Returns the occurrences of one literal of an atom, `a` or `~a`, in
    /// ascending id order: the candidate axiom partners of a literal of
    /// the other sign.
    pub fn literals(&self, atom: Atom, sign: Sign) -> &[OccId] {
        let group = Self::list(atom, sign);
        let (start, end) = (self.literal_start[group], self.literal_start[group + 1]);
        &self.literals[start as usize..end as usize]
    }

    /// Returns the number of the list of the literals of `atom` with
    /// `sign`, in `0..lists()`: the atom's two lists side by side, `a`
    /// before `~a`.
    pub(crate) const fn list(atom: Atom, sign: Sign) -> usize {
        2 * atom.index() + sign as usize
    }

    /// Returns how many lists of literals the forest has: two per atom.
    pub(crate) fn lists(&self) -> usize {
        2 * self.sequent.atom_names().len()
    }

    /// Returns every literal occurrence, grouped by atom, `a` before `~a`
    /// within an atom, and in ascending id order within a group.
    pub fn all_literals(&self) -> &[OccId] {
        &self.literals
    }
}

impl Forest {
    /// Builds the forest of a sequent from the number of occurrences below
    /// each of its arena terms, the term's own included. The sizes must
    /// add up to no more than a forest can hold.
    fn build(sequent: Sequent, term_size: &[u64]) -> Self {
        let terms = sequent.nodes();
        let n = sequent.occurrences_of(term_size) as usize;

        let mut roots = Vec::with_capacity(sequent.roots().len());
        let mut cuts = Vec::with_capacity(sequent.cuts().len());
        let mut term = Vec::with_capacity(n);
        let mut kind = Vec::with_capacity(n);
        let mut parent = Vec::with_capacity(n);
        let mut root = Vec::with_capacity(n);
        let mut size = Vec::with_capacity(n);
        let mut depth = Vec::with_capacity(n);

        // Preorder: the right child is pushed first so the left one is
        // visited, with its whole subtree, before it.
        let mut stack: Vec<(NodeId, u32, u32)> = Vec::new();
        let conclusion = sequent.roots().len();
        let trees = sequent
            .roots()
            .iter()
            .chain(sequent.cuts().iter().flatten());
        for (i, &r) in trees.enumerate() {
            let root_id = OccId::new(term.len() as u32);
            if i < conclusion {
                roots.push(root_id);
            } else if (i - conclusion).is_multiple_of(2) {
                cuts.push(root_id);
            }
            stack.push((r, NONE, 0));
            while let Some((t, p, d)) = stack.pop() {
                let o = term.len() as u32;
                let node = terms[t.index()];
                term.push(t);
                kind.push(node.kind());
                parent.push(p);
                root.push(root_id);
                size.push(term_size[t.index()] as u32);
                depth.push(d);
                let (first, second) = node.operand_pair();
                for k in second.into_iter().chain(first) {
                    stack.push((k, o, d + 1));
                }
            }
        }
        debug_assert_eq!(term.len(), n);

        // Literals: count per atom and sign, then lay the groups out by a
        // counting sort.
        let num_atoms = sequent.atom_names().len();
        let mut literal_start = vec![0u32; 2 * num_atoms + 1];
        for (o, k) in kind.iter().enumerate() {
            if let Some(s) = k.sign() {
                let a = terms[term[o].index()].atom().unwrap();
                literal_start[Self::list(a, s) + 1] += 1;
            }
        }
        for g in 1..literal_start.len() {
            literal_start[g] += literal_start[g - 1];
        }
        let mut next = literal_start.clone();
        let mut literals = vec![OccId::new(NONE); literal_start[2 * num_atoms] as usize];
        for (o, k) in kind.iter().enumerate() {
            if let Some(s) = k.sign() {
                let a = terms[term[o].index()].atom().unwrap();
                let group = Self::list(a, s);
                literals[next[group] as usize] = OccId::new(o as u32);
                next[group] += 1;
            }
        }

        Self {
            sequent,
            roots: roots.into_boxed_slice(),
            cuts: cuts.into_boxed_slice(),
            term: term.into_boxed_slice(),
            kind: kind.into_boxed_slice(),
            parent: parent.into_boxed_slice(),
            root: root.into_boxed_slice(),
            size: size.into_boxed_slice(),
            depth: depth.into_boxed_slice(),
            literals: literals.into_boxed_slice(),
            literal_start: literal_start.into_boxed_slice(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linear::sequents::Node;

    /// Wraps a raw id.
    const fn o(id: u32) -> OccId {
        OccId::new(id)
    }

    /// Builds the forest of `input`, or panics with the parse error.
    #[cfg(feature = "parse")]
    fn forest(input: &str) -> Forest {
        let s: Sequent = input.parse().unwrap_or_else(|e| panic!("{input:?}: {e}"));
        Forest::new(&s).unwrap()
    }

    /// Checks the invariants that hold in every forest: preorder ranges,
    /// parents against children, depths, roots, sizes, and the literal
    /// tables against the occurrences.
    fn check_invariants(f: &Forest) {
        let n = f.len() as u32;
        assert_eq!(f.ids().count(), n as usize);
        assert_eq!(
            f.roots().iter().map(|&r| f.size(r)).sum::<u32>(),
            n,
            "the roots' subtrees partition the ids"
        );
        for (i, &r) in f.roots().iter().enumerate() {
            let expected = f.roots()[..i].iter().map(|&q| f.size(q)).sum::<u32>();
            assert_eq!(r, o(expected), "root {i} starts after the roots before it");
            assert_eq!(f.parent(r), None);
            assert_eq!(f.depth(r), 0);
            assert_eq!(f.root(r), r);
            assert_eq!(f.node(r), f.sequent().roots()[i]);
        }
        for x in f.ids() {
            let node = f.sequent().node(f.node(x));
            assert_eq!(f.kind(x), node.kind());
            let children: Vec<OccId> = f.children(x).collect();
            assert_eq!(children.len(), node.kind().arity() as usize);
            assert_eq!(children.first().copied(), f.left(x));
            assert_eq!(children.get(1).copied(), f.right(x));
            let subterms: Vec<NodeId> = node.operands().collect();
            for (&c, &t) in children.iter().zip(&subterms) {
                assert_eq!(f.parent(c), Some(x), "the child's parent is the node");
                assert_eq!(f.depth(c), f.depth(x) + 1);
                assert_eq!(f.root(c), f.root(x));
                assert_eq!(f.node(c), t, "children come in the term's order");
                assert!(f.is_below(c, x));
            }
            assert_eq!(
                f.size(x),
                1 + children.iter().map(|&c| f.size(c)).sum::<u32>()
            );
            if let Some(l) = f.left(x) {
                assert_eq!(l, o(x.get() + 1), "the left child follows its parent");
            }
            if let (Some(l), Some(r)) = (f.left(x), f.right(x)) {
                assert_eq!(
                    r,
                    o(l.get() + f.size(l)),
                    "the right child follows the left subtree"
                );
            }
            // Every id in the range descends from x through parents, and no
            // id outside does.
            for y in f.ids() {
                let mut a = Some(y);
                while let Some(b) = a
                    && b != x
                {
                    a = f.parent(b);
                }
                assert_eq!(a == Some(x), f.is_below(y, x), "{y:?} below {x:?}");
                assert_eq!(f.subtree(x).any(|z| z == y), f.is_below(y, x));
            }
            match f.parent(x) {
                Some(p) => assert_eq!(f.depth(x), f.depth(p) + 1),
                None => assert!(f.roots().contains(&x)),
            }
            // Atom and sign agree with the term.
            assert_eq!(f.atom(x), node.atom());
            assert_eq!(f.sign(x), node.kind().sign());
            assert_eq!(f.is_literal(x), node.kind().is_literal());
        }
        // The literal tables list exactly the literal occurrences, sorted.
        let mut all: Vec<OccId> = Vec::new();
        for a in 0..f.sequent().atom_names().len() {
            let atom = Atom::new(a as u32);
            for sign in [Sign::Atom, Sign::Dual] {
                let list = f.literals(atom, sign);
                assert!(list.windows(2).all(|w| w[0] < w[1]), "sorted");
                for &l in list {
                    assert_eq!(f.atom(l), Some(atom));
                    assert_eq!(f.sign(l), Some(sign));
                }
                all.extend_from_slice(list);
            }
        }
        assert_eq!(all, f.all_literals());
        let mut literal_ids: Vec<OccId> = f.ids().filter(|&x| f.is_literal(x)).collect();
        all.sort();
        literal_ids.sort();
        assert_eq!(all, literal_ids);
    }

    /// The forest of the empty sequent has nothing in it.
    #[test]
    fn empty() {
        let f = Forest::new(&Sequent::default()).unwrap();
        assert!(f.is_empty());
        assert_eq!(f.len(), 0);
        assert_eq!(f.roots(), []);
        assert_eq!(f.all_literals(), []);
        check_invariants(&f);
    }

    /// The numbering of `⊢ ~A, A ⊗ ~B, B` is preorder with the left subterm
    /// first, and the queries return what the layout says.
    #[cfg(feature = "parse")]
    #[test]
    fn layout() {
        let f = forest("A, A -o B |- B");
        check_invariants(&f);
        assert_eq!(f.len(), 5);
        assert_eq!(f.roots(), [o(0), o(1), o(4)]);
        let kinds: Vec<Kind> = f.ids().map(|x| f.kind(x)).collect();
        use Kind::*;
        assert_eq!(kinds, [DualAtom, Tensor, Atom, DualAtom, Atom]);
        assert_eq!(f.formula(o(1)).to_string(), "A ⊗ ~B");
        assert_eq!(f.left(o(1)), Some(o(2)));
        assert_eq!(f.right(o(1)), Some(o(3)));
        assert_eq!(f.subtree(o(1)).collect::<Vec<_>>(), [o(1), o(2), o(3)]);
        assert_eq!(f.size(o(1)), 3);
        assert_eq!(f.depth(o(3)), 1);
        assert_eq!(f.root(o(3)), o(1));
        assert!(f.same_root(o(2), o(3)));
        assert!(!f.same_root(o(0), o(2)));
    }

    /// Nested and repeated formulas keep every invariant, including shared
    /// subterms and repeated roots.
    #[cfg(feature = "parse")]
    #[test]
    fn invariants_on_a_table() {
        for input in [
            "|- A",
            "|- A, A",
            "|- A * A",
            "|- (A * B), (A * B)",
            "|- !(A & B) + ?(A * B), 1, bot, top, 0",
            "A -o B -o C, (A -o B) -o C |- (A * B) + (0 & top)",
            "!A, ?B, A * B, C par D |- ~A, B^, A & B, C + D",
            "|- ((A * B) * (A * B)) * ((A * B) * (A * B))",
        ] {
            check_invariants(&forest(input));
        }
    }

    /// The lowest common ancestor is the deepest node above both, and
    /// nothing across roots.
    #[cfg(feature = "parse")]
    #[test]
    fn lowest_common_ancestor() {
        // ⊢ (A ⊗ B) ⅋ (C ⊗ D), E
        let f = forest("|- (A * B) par (C * D), E");
        check_invariants(&f);
        assert_eq!(f.lca(o(2), o(3)), Some(o(1)));
        assert_eq!(f.lca(o(2), o(5)), Some(o(0)));
        assert_eq!(f.lca(o(3), o(6)), Some(o(0)));
        assert_eq!(f.lca(o(1), o(4)), Some(o(0)));
        assert_eq!(f.lca(o(0), o(6)), Some(o(0)));
        assert_eq!(f.lca(o(6), o(0)), Some(o(0)));
        assert_eq!(f.lca(o(5), o(5)), Some(o(5)));
        assert_eq!(f.lca(o(2), o(7)), None);
        assert_eq!(f.lca(o(7), o(7)), Some(o(7)));
    }

    /// Every literal occurrence is listed once, by atom and sign.
    #[cfg(feature = "parse")]
    #[test]
    fn literals() {
        // ⊢ ~A, ~A, A, B, ~C ⅋ C, ~C ⅋ C
        let f = forest("A, A |- A, B, C -o C, C -o C");
        check_invariants(&f);
        let s = f.sequent();
        let (a, b, c) = (
            s.find_atom("A").unwrap(),
            s.find_atom("B").unwrap(),
            s.find_atom("C").unwrap(),
        );
        assert_eq!(f.literals(a, Sign::Atom), [o(2)]);
        assert_eq!(f.literals(a, Sign::Dual), [o(0), o(1)]);
        assert_eq!(f.literals(b, Sign::Atom), [o(3)]);
        assert_eq!(f.literals(b, Sign::Dual), []);
        assert_eq!(f.literals(c, Sign::Atom), [o(6), o(9)]);
        assert_eq!(f.literals(c, Sign::Dual), [o(5), o(8)]);
    }

    /// Connectives have their fixed polarities.
    #[cfg(feature = "parse")]
    #[test]
    fn connective_polarities() {
        let f = forest("|- (A * B) par (A & B) + (!A par ?B), 1, bot, top, 0");
        check_invariants(&f);
        let by_kind = |k: Kind| {
            f.ids()
                .filter(|&x| f.kind(x) == k)
                .map(|x| f.kind(x).polarity().unwrap())
                .collect::<Vec<_>>()
        };
        use Kind::*;
        use Polarity::*;
        for (k, p) in [
            (Tensor, Positive),
            (Plus, Positive),
            (One, Positive),
            (Zero, Positive),
            (Bang, Positive),
            (Par, Negative),
            (With, Negative),
            (Bot, Negative),
            (Top, Negative),
            (Quest, Negative),
        ] {
            assert!(!by_kind(k).is_empty(), "{k:?} occurs");
            assert!(by_kind(k).iter().all(|&q| q == p), "{k:?} is {p:?}");
        }
    }

    /// A shared subterm is walked once per occurrence, and a deeply shared
    /// arena is refused rather than mis-numbered.
    #[test]
    fn sharing() {
        // Atom(0) shared by two roots and inside a tensor of itself.
        let s = Sequent {
            terms: vec![
                Node::Atom(Atom::new(0)),
                Node::Tensor(NodeId::new(0), NodeId::new(0)),
            ],
            roots: vec![NodeId::new(1), NodeId::new(0), NodeId::new(1)],
            atoms: vec!["A".into()],
            antecedents: None,
            cuts: vec![],
            fo: Default::default(),
        };
        let f = Forest::new(&s).unwrap();
        check_invariants(&f);
        assert_eq!(f.len(), 7);
        assert_eq!(f.roots(), [o(0), o(3), o(4)]);
        assert_eq!(
            f.literals(Atom::new(0), Sign::Atom),
            [o(1), o(2), o(3), o(5), o(6)]
        );

        // A limit admits a sequent of exactly that many occurrences.
        assert_eq!(s.occurrences(), 7);
        let limit = |n| Limits::default().with_occurrences(n);
        assert_eq!(Forest::within(&s, &limit(Some(7))).unwrap().len(), 7);
        assert!(matches!(
            Forest::within(&s, &limit(Some(6))),
            Err(Error::Refused(Refusal::Occurrences {
                occurrences: 7,
                limit: 6
            }))
        ));

        // No limit admits more occurrences than a `u32` numbers.
        let s = doubling(40);
        assert_eq!(s.occurrences(), (1 << 41) - 1);
        assert!(matches!(
            Forest::within(&s, &limit(None)),
            Err(Error::Refused(Refusal::Index { what: Space::Occurrence, count, most }))
                if count == (1 << 41) - 1 && most == (1 << 32) - 2
        ));
        assert_eq!(doubling(100).occurrences(), u64::MAX, "the count saturates");
    }

    /// Returns `⊢ 1` under `levels` tensors, each of the term below with
    /// itself: `levels + 1` terms that unfold to `2^(levels + 1) − 1`
    /// occurrences.
    fn doubling(levels: u32) -> Sequent {
        let mut terms = vec![Node::One];
        for k in 0..levels {
            terms.push(Node::Tensor(NodeId::new(k), NodeId::new(k)));
        }
        Sequent {
            terms,
            roots: vec![NodeId::new(levels)],
            atoms: vec![],
            antecedents: None,
            cuts: vec![],
            fo: Default::default(),
        }
    }

    /// A small arena that unfolds past the default limit is refused before
    /// anything of the unfolding's size is built, borrowed or owned: the
    /// forest of this one would take gigabytes and seconds.
    #[test]
    fn refuses_an_unfolding_past_the_default_limit() {
        let s = doubling(26);
        let refused = |result: Result<Forest, Error>| {
            matches!(
                result,
                Err(Error::Refused(crate::limits::Refusal::Occurrences { occurrences, limit }))
                    if occurrences == (1 << 27) - 1 && limit == Limits::DEFAULT_OCCURRENCES
            )
        };
        let start = std::time::Instant::now();
        assert!(refused(Forest::new(&s)));
        assert!(refused(Forest::from_owned(s, &Limits::default())));
        assert!(start.elapsed() < std::time::Duration::from_secs(1));
    }
}
