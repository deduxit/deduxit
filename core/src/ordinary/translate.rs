// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The translations into linear logic. Each is a table of patterns. Per
//! connective and per translation function (the side for the classical
//! translation, `t₀` or `t₁` for the 0/1 one), a pattern gives how many
//! `!` stand on top of the image, the linear connective under them, and
//! each operand with its function and the `!` added above it. The image
//! of a sequent is built from the table bottom-up over the arena. The
//! read-back walks the forest of the image with the same table, so it
//! knows every occurrence as the image of an ordinary formula.

use super::{Formulas, Logic, Node, NodeId, Sequent, Side, Translation};
use crate::hash::HashMap;
use crate::linear::sequents::{Node as Linear, NodeId as LinearId, antecedents};
use crate::{Error, linear::Mode};

/// The linear connective at the top of an image, under its `!`s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Core {
    /// An atom; false in minimal logic is the atom [`FALSE`].
    Atom,
    /// A unit, as it stands right of `⊢`.
    Unit(Linear),
    /// `⊗`
    Tensor,
    /// `⅋`
    Par,
    /// `&`
    With,
    /// `⊕`
    Plus,
    /// `⊸`, whose antecedent stands on the other side.
    Lollipop,
    /// `∀`, its one operand the body.
    Forall,
    /// `∃`, its one operand the body.
    Exists,
    /// No connective: the image is that of the operand, whose function is
    /// given (the classical negation).
    Pass,
}

/// An operand of a pattern: the subformula, its translation function and
/// the `!`s put above its image.
pub(super) type Operand = (NodeId, u8, u8);

/// The image of a formula under one translation function.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pattern {
    /// The `!`s on top.
    pub(super) bangs: u8,
    /// The connective under them.
    pub(super) core: Core,
    /// Its operands, in order.
    pub(super) operands: [Option<Operand>; 2],
}

/// The name of the atom that false becomes in minimal logic. No atom of
/// an ordinary sequent can have it, since `false` is a keyword of the
/// ordinary syntax.
pub const FALSE: &str = "false";

/// The classical translation's function for a formula right of `⊢`.
const RIGHT: u8 = 0;
/// The classical translation's function for a formula left of `⊢`.
const LEFT: u8 = 1;
/// The 0/1 translation's negative function `t₀`.
const T0: u8 = 0;
/// The 0/1 translation's positive function `t₁`.
const T1: u8 = 1;

/// The extra nodes a translation refers to: the two implications of every
/// equivalence, and false, since the translations into ILL take `¬A` as
/// `A → false`.
#[derive(Clone, Debug)]
pub(super) struct Extra {
    /// Per node, the implications `A → B` and `B → A` of an equivalence.
    pub(super) iff: HashMap<NodeId, (NodeId, NodeId)>,
    /// The node of false.
    pub(super) falsity: NodeId,
}

impl Extra {
    /// Adds the extra nodes of every formula of the arena to it.
    pub(super) fn add(formulas: &mut Formulas) -> Result<Self, Error> {
        let mut iff = HashMap::default();
        for n in 0..formulas.len() {
            let id = NodeId(n as u32);
            if let Node::Iff(a, b) = formulas.node(id) {
                let pair = (
                    formulas.add(Node::Implies(a, b))?,
                    formulas.add(Node::Implies(b, a))?,
                );
                iff.insert(id, pair);
            }
        }
        let falsity = formulas.add(Node::False)?;
        Ok(Self { iff, falsity })
    }
}

/// Returns the pattern of the formula `id` under `function` of the
/// translation, in `logic`.
pub(super) fn pattern(
    formulas: &Formulas,
    extra: &Extra,
    translation: Translation,
    logic: Logic,
    id: NodeId,
    function: u8,
) -> Pattern {
    use Core::*;
    let node = formulas.node(id);
    let make = |bangs, core, a: Option<Operand>, b: Option<Operand>| Pattern {
        bangs,
        core,
        operands: [a, b],
    };
    let falsity = extra.falsity;
    // An equivalence's implications, read as a conjunction.
    let (forward, backward) = match node {
        Node::Iff(..) => extra.iff[&id],
        Node::Atom(_)
        | Node::True
        | Node::False
        | Node::Not(_)
        | Node::And(..)
        | Node::Or(..)
        | Node::Implies(..)
        | Node::Forall(_)
        | Node::Exists(_) => (id, id),
    };
    let minimal_false = logic == Logic::Minimal && node == Node::False;
    match translation {
        Translation::Affine => {
            let (f, flip) = (function, 1 - function);
            let right = function == RIGHT;
            match node {
                Node::Atom(_) => make(0, Atom, None, None),
                Node::True => make(
                    0,
                    Unit(if right { Linear::Top } else { Linear::Bot }),
                    None,
                    None,
                ),
                Node::False => make(
                    0,
                    Unit(if right { Linear::Bot } else { Linear::Top }),
                    None,
                    None,
                ),
                Node::Not(a) => make(0, Pass, Some((a, flip, 0)), None),
                Node::And(a, b) => make(
                    0,
                    if right { With } else { Par },
                    Some((a, f, 0)),
                    Some((b, f, 0)),
                ),
                Node::Or(a, b) => make(
                    0,
                    if right { Par } else { With },
                    Some((a, f, 0)),
                    Some((b, f, 0)),
                ),
                Node::Implies(a, b) => make(
                    0,
                    if right { Par } else { With },
                    Some((a, flip, 0)),
                    Some((b, f, 0)),
                ),
                Node::Iff(..) => make(
                    0,
                    if right { With } else { Par },
                    Some((forward, f, 0)),
                    Some((backward, f, 0)),
                ),
                // A quantifier takes the row of the connective of its
                // polarity, `∀` that of `∧` and `∃` that of `∨`.
                Node::Forall(a) => make(
                    0,
                    if right { Forall } else { Exists },
                    Some((a, f, 0)),
                    None,
                ),
                Node::Exists(a) => make(
                    0,
                    if right { Exists } else { Forall },
                    Some((a, f, 0)),
                    None,
                ),
            }
        }
        // Minimal logic's false is an atom, with an atom's `!`s.
        _ if minimal_false => make(
            u8::from(translation == Translation::CallByValue),
            Atom,
            None,
            None,
        ),
        Translation::CallByName => match node {
            Node::Atom(_) => make(0, Atom, None, None),
            Node::True => make(0, Unit(Linear::Top), None, None),
            Node::False => make(0, Unit(Linear::Zero), None, None),
            Node::Not(a) => make(0, Lollipop, Some((a, 0, 1)), Some((falsity, 0, 0))),
            Node::And(a, b) => make(0, With, Some((a, 0, 0)), Some((b, 0, 0))),
            Node::Or(a, b) => make(0, Plus, Some((a, 0, 1)), Some((b, 0, 1))),
            Node::Implies(a, b) => make(0, Lollipop, Some((a, 0, 1)), Some((b, 0, 0))),
            Node::Iff(..) => make(0, With, Some((forward, 0, 0)), Some((backward, 0, 0))),
            // Girard's `(∃x. A)* = ∃x. !A*`.
            Node::Forall(a) => make(0, Forall, Some((a, 0, 0)), None),
            Node::Exists(a) => make(0, Exists, Some((a, 0, 1)), None),
        },
        Translation::CallByValue => match node {
            Node::Atom(_) => make(1, Atom, None, None),
            Node::True => make(0, Unit(Linear::One), None, None),
            Node::False => make(0, Unit(Linear::Zero), None, None),
            Node::Not(a) => make(1, Lollipop, Some((a, 0, 0)), Some((falsity, 0, 0))),
            Node::And(a, b) => make(0, Tensor, Some((a, 0, 0)), Some((b, 0, 0))),
            Node::Or(a, b) => make(0, Plus, Some((a, 0, 0)), Some((b, 0, 0))),
            Node::Implies(a, b) => make(1, Lollipop, Some((a, 0, 0)), Some((b, 0, 0))),
            Node::Iff(..) => make(0, Tensor, Some((forward, 0, 0)), Some((backward, 0, 0))),
            // A negative formula's image is under `!`, as an implication's.
            Node::Forall(a) => make(1, Forall, Some((a, 0, 0)), None),
            Node::Exists(a) => make(0, Exists, Some((a, 0, 0)), None),
        },
        Translation::ZeroOne if function == T0 => match node {
            Node::Atom(_) => make(0, Atom, None, None),
            Node::True => make(0, Unit(Linear::Top), None, None),
            Node::False => make(0, Unit(Linear::Zero), None, None),
            Node::Not(a) => make(0, Lollipop, Some((a, T1, 1)), Some((falsity, T0, 1))),
            Node::And(a, b) => make(0, With, Some((a, T0, 1)), Some((b, T0, 1))),
            Node::Or(a, b) => make(0, Plus, Some((a, T0, 1)), Some((b, T0, 1))),
            Node::Implies(a, b) => make(0, Lollipop, Some((a, T1, 1)), Some((b, T0, 1))),
            Node::Iff(..) => make(0, With, Some((forward, T0, 1)), Some((backward, T0, 1))),
            Node::Forall(a) => make(0, Forall, Some((a, T0, 1)), None),
            Node::Exists(a) => make(0, Exists, Some((a, T0, 1)), None),
        },
        Translation::ZeroOne => match node {
            Node::Atom(_) => make(0, Atom, None, None),
            Node::True => make(0, Unit(Linear::One), None, None),
            Node::False => make(0, Unit(Linear::Zero), None, None),
            Node::Not(a) => make(1, Lollipop, Some((a, T0, 1)), Some((falsity, T1, 0))),
            Node::And(a, b) => make(1, With, Some((a, T1, 0)), Some((b, T1, 0))),
            Node::Or(a, b) => make(0, Plus, Some((a, T1, 1)), Some((b, T1, 1))),
            Node::Implies(a, b) => make(1, Lollipop, Some((a, T0, 1)), Some((b, T1, 0))),
            Node::Iff(..) => make(1, With, Some((forward, T1, 0)), Some((backward, T1, 0))),
            Node::Forall(a) => make(1, Forall, Some((a, T1, 0)), None),
            Node::Exists(a) => make(0, Exists, Some((a, T1, 1)), None),
        },
    }
}

/// What a root formula of the image is: the ordinary formula, its
/// translation function, the `!`s above its pattern's, and its side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Root {
    /// The ordinary formula.
    pub(super) node: NodeId,
    /// Its translation function.
    pub(super) function: u8,
    /// The `!`s on top of its image, its pattern's included.
    pub(super) bangs: u8,
    /// The side of `⊢` it stands on.
    pub(super) side: Side,
}

/// The image of an ordinary sequent under a translation: the linear
/// sequent, stored one-sided as every [`Sequent`](crate::linear::Sequent)
/// is, the mode it is decided in, and what the read-back needs to map a
/// proof of it back to the ordinary formulas.
#[derive(Clone, Debug)]
pub struct Image {
    /// The linear sequent.
    pub(super) sequent: crate::linear::Sequent,
    /// Its mode: affine classical, or intuitionistic.
    pub(super) mode: Mode,
    /// The logic.
    pub(super) logic: Logic,
    /// The translation.
    pub(super) translation: Translation,
    /// The ordinary sequent decided: the one given, with false as the goal
    /// of an intuitionistic or minimal sequent that has none.
    pub(super) ordinary: Sequent,
    /// The extra nodes, which the arena of `ordinary` holds.
    pub(super) extra: Extra,
    /// Per root of the linear sequent, in its order, what it is.
    pub(super) roots: Vec<Root>,
}

impl Image {
    /// Returns the linear sequent.
    pub fn sequent(&self) -> &crate::linear::Sequent {
        &self.sequent
    }

    /// Returns the mode the image is decided in: classical and affine for
    /// the affine translation, intuitionistic for the others.
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// Returns the logic.
    pub fn logic(&self) -> Logic {
        self.logic
    }

    /// Returns the translation.
    pub fn translation(&self) -> Translation {
        self.translation
    }

    /// Returns the ordinary sequent the image is of: the one translated,
    /// with false right of `⊢` where an intuitionistic or minimal sequent
    /// has nothing there.
    pub fn ordinary(&self) -> &Sequent {
        &self.ordinary
    }
}

/// Returns the image of an ordinary sequent under a translation, for
/// deciding it in `logic`. A propositional sequent is valid exactly when
/// the image is provable in the image's [`mode`](Image::mode). A
/// first-order sequent is valid where its image is provable, but its
/// image may be unprovable though it is valid: a quantifier takes the row
/// of `∧` or `∨`, and the classical image has no contraction to use a
/// hypothesis twice.
///
/// # Errors
///
/// [`Error::Translation`] when the translation does not decide the logic
/// ([`Translation::decides`]), [`Error::Succedents`] for an intuitionistic
/// or minimal sequent with more than one formula right of `⊢`, and
/// [`Refusal::Occurrences`](crate::Refusal::Occurrences) for an image that
/// unfolds to more occurrences than `limits.occurrences` or than an arena
/// holds, before a forest of it is laid out, or
/// [`Refusal::Index`](crate::Refusal::Index) for more than `u32::MAX`
/// hypotheses.
#[expect(
    clippy::missing_panics_doc,
    reason = "the expects state facts of the pattern table the translation builds from"
)]
pub fn translate(
    sequent: &Sequent,
    logic: Logic,
    translation: Translation,
    limits: &crate::Limits,
) -> Result<Image, Error> {
    if !translation.decides(logic) {
        return Err(Error::Translation { translation, logic });
    }
    let mut ordinary = sequent.clone();
    let classical = logic == Logic::Classical;
    if !classical && ordinary.right.len() > 1 {
        return Err(Error::Succedents {
            count: ordinary.right.len(),
        });
    }
    let extra = Extra::add(&mut ordinary.formulas)?;
    if !classical && ordinary.right.is_empty() {
        ordinary.right.push(extra.falsity);
    }
    let formulas = &ordinary.formulas;
    let functions: u8 = match translation {
        Translation::Affine | Translation::ZeroOne => 2,
        Translation::CallByName | Translation::CallByValue => 1,
    };

    // Every node's image under every function, right of `⊢` and dual, in
    // index order, so that each operand's image is made before its
    // formula's. The extra nodes may stand after the formulas that use
    // them, so they are made earlier: an equivalence's implications just
    // before it, since their operands precede both.
    let mut builder = crate::linear::Formulas::default();
    // A first-order image has the ordinary tables: the symbols, terms and
    // lists at the same indices, every atom's predicate by its ordinary
    // atom (minimal logic's false a nullary predicate of its own), and
    // every binder's name.
    let tables = formulas.first_order();
    let first_order = formulas.is_first_order();
    let mut fo = crate::linear::sequents::fo::FirstOrder::new();
    if first_order {
        fo.symbols.clone_from(&tables.symbols);
        fo.terms.clone_from(&tables.terms);
        fo.args.clone_from(&tables.args);
        fo.lists.clone_from(&tables.lists);
    }
    // An eigenvariable or open witness of the arena, which a sequent made
    // over a derivation's or a session's arena holds, is a free parameter:
    // the image reads it as a constant of its own.
    let parameters = first_order && constants(&mut fo, tables);
    let mut predicates = Vec::new();
    let mut binders = Vec::new();
    let mut images: Vec<Option<(LinearId, LinearId)>> =
        vec![None; formulas.len() * functions as usize];
    let slot = |id: NodeId, function: u8| id.index() * functions as usize + function as usize;
    // False first, which a negation refers to wherever it stands.
    let mut order = Vec::with_capacity(formulas.len() + 1);
    order.push(extra.falsity);
    for n in 0..formulas.len() {
        let id = NodeId(n as u32);
        if let Some(&(forward, backward)) = extra.iff.get(&id) {
            order.extend([forward, backward]);
        }
        order.push(id);
    }
    for id in order {
        for function in 0..functions {
            if images[slot(id, function)].is_some() {
                continue;
            }
            let pattern = pattern(formulas, &extra, translation, logic, id, function);
            let operand = |(k, f, bangs): Operand,
                           b: &mut crate::linear::Formulas|
             -> Result<(LinearId, LinearId), Error> {
                let (mut positive, mut negative) =
                    images[slot(k, f)].expect("an operand precedes its formula");
                for _ in 0..bangs {
                    positive = b.add_node(Linear::Bang(positive))?;
                    negative = b.add_node(Linear::Quest(negative))?;
                }
                Ok((positive, negative))
            };
            let a = pattern.operands[0]
                .map(|o| operand(o, &mut builder))
                .transpose()?;
            let b = pattern.operands[1]
                .map(|o| operand(o, &mut builder))
                .transpose()?;
            let mut image = match pattern.core {
                Core::Atom => {
                    let name = match formulas.node(id) {
                        Node::Atom(a) => formulas.atom_name(a),
                        Node::True
                        | Node::False
                        | Node::Not(_)
                        | Node::And(..)
                        | Node::Or(..)
                        | Node::Implies(..)
                        | Node::Iff(..) => FALSE,
                        Node::Forall(_) | Node::Exists(_) => {
                            unreachable!("a binder's image is a binder")
                        }
                    };
                    let atom = builder.keyed(name);
                    if first_order && atom.index() == predicates.len() {
                        let entry = match formulas.node(id) {
                            Node::Atom(a) => tables.atoms[a as usize],
                            Node::True
                            | Node::False
                            | Node::Not(_)
                            | Node::And(..)
                            | Node::Or(..)
                            | Node::Implies(..)
                            | Node::Iff(..)
                            | Node::Forall(_)
                            | Node::Exists(_) => falsity_predicate(&mut fo),
                        };
                        predicates.push(entry);
                    }
                    let (var, dual) = (
                        builder.add_node(Linear::Atom(atom))?,
                        builder.add_node(Linear::DualAtom(atom))?,
                    );
                    // The classical translation reads an atom left of `⊢`
                    // as its negation.
                    if classical && function == LEFT {
                        (dual, var)
                    } else {
                        (var, dual)
                    }
                }
                Core::Unit(unit) => (builder.add_node(unit)?, builder.add_node(unit.dual())?),
                Core::Pass => a.expect("a negation has an operand"),
                core @ (Core::Forall | Core::Exists) => {
                    let (body, dual) = a.expect("a binder has an operand");
                    let (positive, negative) = if core == Core::Forall {
                        (Linear::Forall(body), Linear::Exists(dual))
                    } else {
                        (Linear::Exists(body), Linear::Forall(dual))
                    };
                    let image = (builder.add_node(positive)?, builder.add_node(negative)?);
                    let name = tables.binder_name(id).unwrap_or("x");
                    binders.extend([(image.0, name.to_owned()), (image.1, name.to_owned())]);
                    image
                }
                core @ Core::Tensor
                | core @ Core::Par
                | core @ Core::With
                | core @ Core::Plus
                | core @ Core::Lollipop => {
                    let ((pa, na), (pb, nb)) = (a.expect("binary"), b.expect("binary"));
                    let (positive, negative) = match core {
                        Core::Tensor => (Linear::Tensor(pa, pb), Linear::Par(na, nb)),
                        Core::Par => (Linear::Par(pa, pb), Linear::Tensor(na, nb)),
                        Core::With => (Linear::With(pa, pb), Linear::Plus(na, nb)),
                        Core::Plus => (Linear::Plus(pa, pb), Linear::With(na, nb)),
                        Core::Atom
                        | Core::Unit(_)
                        | Core::Lollipop
                        | Core::Pass
                        | Core::Forall
                        | Core::Exists => (Linear::Par(na, pb), Linear::Tensor(pa, nb)),
                    };
                    (builder.add_node(positive)?, builder.add_node(negative)?)
                }
            };
            for _ in 0..pattern.bangs {
                image = (
                    builder.add_node(Linear::Bang(image.0))?,
                    builder.add_node(Linear::Quest(image.1))?,
                );
            }
            images[slot(id, function)] = Some(image);
        }
    }

    // The roots. Classically every formula stands right of the one-sided
    // sequent's `⊢`, a hypothesis under the function for the left side; in
    // ILL a hypothesis stands as its dual.
    let mut roots = Vec::with_capacity(ordinary.left.len() + ordinary.right.len());
    let mut terms = Vec::with_capacity(roots.capacity());
    for (side, list) in [(Side::Left, &ordinary.left), (Side::Right, &ordinary.right)] {
        for &node in list {
            let (function, extra_bang) = match (translation, side) {
                (Translation::Affine, Side::Left) => (LEFT, 0),
                (Translation::Affine, Side::Right) => (RIGHT, 0),
                (Translation::CallByName, Side::Left) => (0, 1),
                (Translation::ZeroOne, Side::Left) => (T0, 1),
                (Translation::ZeroOne, Side::Right) => (T1, 0),
                _ => (0, 0),
            };
            let pattern = pattern(formulas, &extra, translation, logic, node, function);
            let (mut positive, mut negative) =
                images[slot(node, function)].expect("every image is made");
            for _ in 0..extra_bang {
                positive = builder.add_node(Linear::Bang(positive))?;
                negative = builder.add_node(Linear::Quest(negative))?;
            }
            let dual = side == Side::Left && !classical;
            terms.push(if dual { negative } else { positive });
            roots.push(Root {
                node,
                function,
                bangs: pattern.bangs + extra_bang,
                side,
            });
        }
    }

    // Classically every image stands right of `⊢`; in ILL the hypotheses'
    // duals, the first roots, stand left of it.
    let antecedents = if classical {
        0
    } else {
        antecedents(ordinary.left.len())?
    };
    // The atoms' names are their keys over the image's symbols, which name
    // the parameters anew.
    if parameters {
        let keys = predicates
            .iter()
            .map(|&(symbol, args)| fo.atom_key(symbol, args));
        builder.rekey(keys.collect());
    }
    fo.atoms = predicates;
    binders.sort_by_key(|&(t, _)| t);
    binders.dedup_by_key(|&mut (t, _)| t);
    fo.binders = binders;
    let linear = crate::linear::Sequent::laid_out(builder, terms, Some(antecedents), fo);
    let mode = if classical {
        Mode::CLASSICAL.with_affine()
    } else {
        Mode::INTUITIONISTIC
    };
    let occurrences = linear.occurrences();
    if let Some(limit) = limits.occurrences
        && occurrences > limit
    {
        return Err(Error::Refused(crate::Refusal::Occurrences {
            occurrences,
            limit,
        }));
    }
    Ok(Image {
        sequent: linear,
        mode,
        logic,
        translation,
        ordinary,
        extra,
        roots,
    })
}

/// Makes every eigenvariable and open witness among the image's terms a
/// constant of a symbol of its own, named as eigenvariables are and apart
/// from the ordinary symbols, and returns whether there was one. The
/// term keeps its index, so the read-back takes it back as the
/// ordinary term at that index.
#[cold]
fn constants(
    fo: &mut crate::linear::sequents::fo::FirstOrder,
    tables: &crate::terms::FirstOrder<NodeId>,
) -> bool {
    use crate::terms::{Args, FoTerm, Symbol};
    let open: Vec<usize> = (0..fo.terms.len())
        .filter(|&n| matches!(fo.terms[n], FoTerm::Eigen(_) | FoTerm::Meta(_)))
        .collect();
    if open.is_empty() {
        return false;
    }
    let empty = match fo.lists.iter().position(|&(_, len)| len == 0) {
        Some(at) => Args::new(at as u32),
        None => {
            fo.lists.push((fo.args.len() as u32, 0));
            Args::new(fo.lists.len() as u32 - 1)
        }
    };
    let names = super::instance::eigen_names(tables, open.len());
    for (n, name) in open.into_iter().zip(names) {
        fo.symbols.push((name, 0));
        fo.terms[n] = FoTerm::App(Symbol::new(fo.symbols.len() as u32 - 1), empty);
    }
    true
}

/// Returns the predicate of minimal logic's false in the image's tables,
/// the nullary symbol [`FALSE`], adding it where the tables lack it. No
/// ordinary symbol has the name, a keyword of the ordinary syntax.
fn falsity_predicate(
    fo: &mut crate::linear::sequents::fo::FirstOrder,
) -> (crate::terms::Symbol, crate::terms::Args) {
    use crate::terms::{Args, Symbol};
    let symbol = match fo.symbols.iter().position(|(name, _)| name == FALSE) {
        Some(at) => Symbol::new(at as u32),
        None => {
            fo.symbols.push((FALSE.to_owned(), 0));
            Symbol::new(fo.symbols.len() as u32 - 1)
        }
    };
    let args = match fo.lists.iter().position(|&(_, len)| len == 0) {
        Some(at) => Args::new(at as u32),
        None => {
            fo.lists.push((fo.args.len() as u32, 0));
            Args::new(fo.lists.len() as u32 - 1)
        }
    };
    (symbol, args)
}
