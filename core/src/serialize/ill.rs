// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

use super::sequents::{Atoms, FoExpression, Tables};
use crate::hash::HashMap;
use crate::limits::{Limits, Refusal};
use crate::linear::occurrences::{IllConnective, IllSequent, Position};
use crate::linear::sequents::{Atom, Node, NodeId, Sequent};
use crate::notation::Visit;
use crate::wire::{self, Readable};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The serialized form of an intuitionistic formula. It has the
/// connectives of intuitionistic linear logic alone, so a classical tag is
/// refused as an unknown variant. Its tags are part of the interchange
/// format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename = "I")]
enum Expression {
    /// An atom, by its index among the names.
    #[serde(rename = "V")]
    Atom(u32),
    /// `1`
    #[serde(rename = "1")]
    One,
    /// `0`
    #[serde(rename = "0")]
    Zero,
    /// `⊤`
    #[serde(rename = "⊤")]
    Top,
    /// `A ⊗ B`
    #[serde(rename = "⊗")]
    Tensor(u32, u32),
    /// `A ⊸ B`, the antecedent first.
    #[serde(rename = "⊸")]
    Lollipop(u32, u32),
    /// `A & B`
    #[serde(rename = "&")]
    With(u32, u32),
    /// `A ⊕ B`
    #[serde(rename = "⊕")]
    Plus(u32, u32),
    /// `!A`
    #[serde(rename = "!")]
    Bang(u32),
    /// `∀x.A`, by its body. The variable's name is in `binders`.
    #[serde(rename = "∀")]
    Forall(u32),
    /// `∃x.A`, by its body. The variable's name is in `binders`.
    #[serde(rename = "∃")]
    Exists(u32),
}

impl Expression {
    /// Returns a one-sided term with the expression's operands and atom,
    /// for the check of their bounds and order.
    fn shape(self) -> Node {
        let t = NodeId::new;
        match self {
            Expression::Atom(a) => Node::Atom(Atom::new(a)),
            Expression::One => Node::One,
            Expression::Zero => Node::Zero,
            Expression::Top => Node::Top,
            Expression::Tensor(k, l) | Expression::Lollipop(k, l) => Node::Tensor(t(k), t(l)),
            Expression::With(k, l) | Expression::Plus(k, l) => Node::With(t(k), t(l)),
            Expression::Bang(k) => Node::Bang(t(k)),
            Expression::Forall(k) => Node::Forall(t(k)),
            Expression::Exists(k) => Node::Exists(t(k)),
        }
    }

    /// Returns whether the expression is a binder.
    fn is_binder(self) -> bool {
        matches!(self, Expression::Forall(_) | Expression::Exists(_))
    }

    /// Returns the operands, each with the side it stands on when the
    /// expression stands on `side`. The antecedent of `⊸` stands on the
    /// other side.
    fn operands(self, side: Position) -> [Option<(u32, Position)>; 2] {
        match self {
            Expression::Atom(_) | Expression::One | Expression::Zero | Expression::Top => {
                [None, None]
            }
            Expression::Bang(k) | Expression::Forall(k) | Expression::Exists(k) => {
                [Some((k, side)), None]
            }
            Expression::Lollipop(k, l) => [Some((k, !side)), Some((l, side))],
            Expression::Tensor(k, l) | Expression::With(k, l) | Expression::Plus(k, l) => {
                [Some((k, side)), Some((l, side))]
            }
        }
    }

    /// Returns the one-sided term of the expression on `side`, its
    /// operands lowered to `left` and `right`.
    fn lowered(self, side: Position, left: NodeId, right: NodeId) -> Node {
        let output = side == Position::Output;
        match self {
            Expression::Atom(a) if output => Node::Atom(Atom::new(a)),
            Expression::Atom(a) => Node::DualAtom(Atom::new(a)),
            Expression::One if output => Node::One,
            Expression::One => Node::Bot,
            Expression::Zero if output => Node::Zero,
            Expression::Zero => Node::Top,
            Expression::Top if output => Node::Top,
            Expression::Top => Node::Zero,
            Expression::Tensor(..) if output => Node::Tensor(left, right),
            Expression::Tensor(..) => Node::Par(left, right),
            Expression::Lollipop(..) if output => Node::Par(left, right),
            Expression::Lollipop(..) => Node::Tensor(left, right),
            Expression::With(..) if output => Node::With(left, right),
            Expression::With(..) => Node::Plus(left, right),
            Expression::Plus(..) if output => Node::Plus(left, right),
            Expression::Plus(..) => Node::With(left, right),
            Expression::Bang(_) if output => Node::Bang(left),
            Expression::Bang(_) => Node::Quest(left),
            Expression::Forall(..) if output => Node::Forall(left),
            Expression::Forall(..) => Node::Exists(left),
            Expression::Exists(..) if output => Node::Exists(left),
            Expression::Exists(..) => Node::Forall(left),
        }
    }
}

/// The serialized form of an intuitionistic sequent.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Ill {
    /// The wire level.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "wire::version"
    )]
    version: Option<u32>,
    /// The arena, every operand before the term that names it.
    terms: Vec<Expression>,
    /// The atoms: names, or predicates in a first-order sequent.
    atoms: Atoms,
    /// The symbols of a first-order sequent, each a name with its arity.
    /// Absent in a propositional one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    symbols: Vec<(String, u32)>,
    /// The first-order terms. Absent in a propositional sequent.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    fo: Vec<FoExpression>,
    /// The names of the binders' variables, one per `∀` or `∃` term in
    /// the order of the terms. Absent without binders.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    binders: Vec<String>,
    /// The hypotheses, as arena indices, in the order written.
    hypotheses: Vec<u32>,
    /// The goal, as an arena index.
    goal: u32,
}

impl From<&IllSequent> for Ill {
    /// Writes the sequent's formulas as its intuitionistic reading reads
    /// them. A one-sided term is written once per side it stands on, and
    /// equal formulas are written once.
    fn from(sequent: &IllSequent) -> Self {
        let reading = sequent.reading();
        let forest = sequent.forest();
        let mut terms = Vec::new();
        let mut binders = Vec::new();
        let mut index = HashMap::<(NodeId, Position), u32>::default();
        // Each formula once, however many one-sided terms read as it.
        let mut written = HashMap::<Expression, u32>::default();
        // Each formula after its operands, in the order written.
        for &root in forest.roots() {
            for visit in reading.walk(root) {
                // A formula without operands is entered and never left.
                let o = match visit {
                    Visit::Exit(o) => o,
                    Visit::Enter(o) if forest.left(o).is_none() => o,
                    Visit::Enter(_) | Visit::Between(..) => continue,
                };
                let key = (forest.node(o), reading.position(o));
                if index.contains_key(&key) {
                    continue;
                }
                let at = |k: Option<_>| {
                    let k = k.expect("a connective has its operands");
                    index[&(forest.node(k), reading.position(k))]
                };
                let (l, r) = reading.operands(o);
                use IllConnective as C;
                let expression = match reading.connective(o) {
                    C::Atom => Expression::Atom(forest.atom(o).expect("an atom").get()),
                    C::One => Expression::One,
                    C::Zero => Expression::Zero,
                    C::Top => Expression::Top,
                    C::Bang => Expression::Bang(at(l)),
                    C::Tensor => Expression::Tensor(at(l), at(r)),
                    C::With => Expression::With(at(l), at(r)),
                    C::Plus => Expression::Plus(at(l), at(r)),
                    C::Lollipop | C::Under | C::Over => Expression::Lollipop(at(l), at(r)),
                    C::Forall => Expression::Forall(at(l)),
                    C::Exists => Expression::Exists(at(l)),
                };
                // Fewer terms than the forest has occurrences, which fit a `u32`.
                let n = *written.entry(expression).or_insert_with(|| {
                    if expression.is_binder() {
                        let name = forest.sequent().binder_name(forest.node(o));
                        binders.push(name.unwrap_or("x").to_owned());
                    }
                    terms.push(expression);
                    terms.len() as u32 - 1
                });
                index.insert(key, n);
            }
        }
        let at = |o| index[&(forest.node(o), reading.position(o))];
        let tables = Tables::of(forest.sequent());
        Self {
            version: None,
            terms,
            atoms: tables.atoms,
            symbols: tables.symbols,
            fo: tables.fo,
            binders,
            hypotheses: reading.hypotheses().map(at).collect(),
            goal: at(reading.goal()),
        }
    }
}

impl Ill {
    /// Returns the sequent the form holds, lowered to one-sided terms
    /// within the limits. Each term is lowered once for each side it is
    /// needed on.
    fn within(self, limits: &Limits) -> Result<IllSequent, crate::Error> {
        let (mut fo, atoms) = Tables {
            symbols: self.symbols,
            fo: self.fo,
            atoms: self.atoms,
        }
        .read(limits, super::sequents::Extension::Sequent)?;
        let len = self.terms.len();
        // Each term lowers to at most two terms, and a `u32` numbers them.
        let most = u64::from(u32::MAX / 2);
        if len as u64 > most {
            return Err(crate::Error::Refused(Refusal::Index {
                what: crate::limits::Space::Term,
                count: len as u64,
                most,
            }));
        }
        for (n, e) in self.terms.iter().enumerate() {
            e.shape().check_bounds(atoms.len() as u32, n as u32)?;
        }
        let roots = self.hypotheses.iter().chain([&self.goal]);
        if let Some(&n) = roots.clone().find(|&&n| n as usize >= len) {
            return Err(crate::Error::IndexOutOfBounds {
                space: crate::limits::Space::Term,
                index: n as usize,
                len,
            });
        }
        // Which sides each term is needed on, parents before operands.
        let bit = |side: Position| if side == Position::Input { 1u8 } else { 2 };
        let mut needed = vec![0u8; len];
        for &h in &self.hypotheses {
            needed[h as usize] |= bit(Position::Input);
        }
        needed[self.goal as usize] |= bit(Position::Output);
        for n in (0..len).rev() {
            for side in [Position::Input, Position::Output] {
                if needed[n] & bit(side) != 0 {
                    for (k, s) in self.terms[n].operands(side).into_iter().flatten() {
                        needed[k as usize] |= bit(s);
                    }
                }
            }
        }
        // The one-sided terms, operands first; at most two per term.
        let mut lowered = vec![[NodeId::new(0); 2]; len];
        let mut terms = Vec::new();
        // Per binder term its name, in the order of the terms.
        let mut names = vec![None; len];
        let mut given = self.binders.into_iter();
        for (n, e) in self.terms.iter().enumerate() {
            if e.is_binder() {
                names[n] = Some(given.next().unwrap_or_else(|| "x".to_owned()));
            }
        }
        // At most two terms each, fewer than `u32::MAX` in all (above).
        for n in 0..len {
            for side in [Position::Input, Position::Output] {
                if needed[n] & bit(side) == 0 {
                    continue;
                }
                let [l, r] = self.terms[n]
                    .operands(side)
                    .map(|k| k.map_or(NodeId::new(0), |(k, s)| lowered[k as usize][s as usize]));
                lowered[n][side as usize] = NodeId::new(terms.len() as u32);
                if let Some(name) = &names[n] {
                    fo.binders
                        .push((NodeId::new(terms.len() as u32), name.clone()));
                }
                terms.push(self.terms[n].lowered(side, l, r));
            }
        }
        let mut roots: Vec<NodeId> = self
            .hypotheses
            .iter()
            .map(|&h| lowered[h as usize][Position::Input as usize])
            .collect();
        roots.push(lowered[self.goal as usize][Position::Output as usize]);
        // Fewer hypotheses than `u32::MAX`: each is a lowered term.
        let antecedents = Some(self.hypotheses.len() as u32);
        let mut sequent = Sequent::from_parts(terms, roots, atoms, antecedents, fo);
        sequent.check()?;
        sequent.merge_atoms();
        let occurrences = sequent.occurrences();
        match limits.occurrences {
            Some(limit) if occurrences > limit => {
                return Err(crate::Error::Refused(Refusal::Occurrences {
                    occurrences,
                    limit,
                }));
            }
            _ => {}
        }
        IllSequent::lowered(sequent, limits)
    }
}

impl Serialize for IllSequent {
    /// Serializes the sequent as a document: its level, its arena of
    /// intuitionistic formulas, the atoms, the hypotheses and the goal.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut proxy = Ill::from(self);
        proxy.version = Some(wire::ILL.max(wire::level_of_sequent(self.sequent())));
        proxy.serialize(serializer)
    }
}

impl<'a> Deserialize<'a> for IllSequent {
    /// Deserializes a sequent within the default limits, as
    /// [`wire::upgrade`] does.
    fn deserialize<D: Deserializer<'a>>(deserializer: D) -> Result<Self, D::Error> {
        Self::read(deserializer, &Limits::default())
    }
}

impl crate::sealed::Readable for IllSequent {}

impl Readable for IllSequent {
    const FORM: &'static str = "intuitionistic sequent";

    /// Reads a sequent, checks the atom names and the bounds and order of
    /// its arena, and lowers it within the limits.
    fn read<'de, D: Deserializer<'de>>(deserializer: D, limits: &Limits) -> Result<Self, D::Error> {
        let proxy = Ill::deserialize(deserializer)?;
        proxy.within(limits).map_err(wire::fail)
    }
}
