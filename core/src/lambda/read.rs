// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! A term made from the parts a document holds, once its shape is
//! checked: every index names what it should, and what a node names
//! comes before it. Whether the term is well typed is
//! [`Term::check`]'s to say.

use super::{
    AtomId, Calculus, Node, Term, TermId, Type, TypeId, TypeVarId, Types, VarId, Variable,
    names_variable, poly,
};
use crate::Error;
use crate::hash::HashMap;
use crate::limits::{Limits, Refusal};
use crate::name;

/// The form's name, as an error names it.
#[cfg(feature = "serialize")]
pub(crate) const FORM: &str = "lambda-term";

/// The parts of a lambda-term, to build one without text or JSON:
/// [`Term::from_parts`] checks their shape and makes the term, and
/// [`Term::check`] then says whether it is well typed.
///
/// Each list is indexed by its id ([`AtomId`], [`TypeId`], [`VarId`],
/// [`TypeVarId`], [`TermId`]), and a type or a node names only those
/// before it. [`atom`](Self::atom), [`ty`](Self::ty),
/// [`variable`](Self::variable), [`type_variable`](Self::type_variable)
/// and [`node`](Self::node) add one and return its id; `node` also makes
/// the node added the whole term.
///
#[cfg_attr(feature = "parse", doc = "```")]
#[cfg_attr(not(feature = "parse"), doc = "```ignore")]
/// use deduxit::Limits;
/// use deduxit::lambda::{Calculus, Node, Parts, Term, Type};
///
/// // λx:a. x, of type a → a
/// let mut parts = Parts::new(Calculus::Simple);
/// let a = parts.atom("a");
/// let a = parts.ty(Type::Atom { atom: a });
/// parts.goal = Some(parts.ty(Type::Lollipop { from: a, to: a }));
/// let x = parts.variable("x", Some(a));
/// let body = parts.node(Node::Var { variable: x });
/// parts.node(Node::Lambda { variable: x, body });
/// let term = Term::from_parts(parts, &Limits::default())?;
/// term.check(&Limits::default(), |_| false)?;
/// assert_eq!(term, Term::parse("λx:a. x", Calculus::Simple, &Limits::default())?);
/// # Ok::<(), deduxit::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Parts {
    /// The calculus.
    pub calculus: Calculus,
    /// The atoms' names. Two of one name are one atom of the term.
    pub atoms: Vec<String>,
    /// The types, operands first, none in an untyped term. Two equal
    /// types are one type of the term.
    pub types: Vec<Type>,
    /// Each variable's type, none in an untyped term, and name.
    pub variables: Vec<(Option<TypeId>, String)>,
    /// The type variables' names, none outside System F.
    pub type_variables: Vec<String>,
    /// The variables of the hypotheses, in the order written.
    pub context: Vec<VarId>,
    /// The term's type, none in an untyped term.
    pub goal: Option<TypeId>,
    /// The nodes, operands first.
    pub nodes: Vec<Node>,
    /// The whole term.
    pub root: TermId,
}

/// Returns the next id of a list of `len` parts. A list of 2³² parts or
/// more gets the last id, and [`Term::from_parts`] refuses it.
fn next(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

impl Parts {
    /// Returns the parts of a term of `calculus` with nothing in it yet.
    pub const fn new(calculus: Calculus) -> Self {
        Self {
            calculus,
            atoms: Vec::new(),
            types: Vec::new(),
            variables: Vec::new(),
            type_variables: Vec::new(),
            context: Vec::new(),
            goal: None,
            nodes: Vec::new(),
            root: TermId(0),
        }
    }

    /// Adds an atom named `name` and returns it.
    pub fn atom(&mut self, name: &str) -> AtomId {
        self.atoms.push(name.to_owned());
        AtomId(next(self.atoms.len() - 1))
    }

    /// Adds a type and returns it.
    pub fn ty(&mut self, ty: Type) -> TypeId {
        self.types.push(ty);
        TypeId(next(self.types.len() - 1))
    }

    /// Adds a variable of type `ty` (`None` in an untyped term) named
    /// `name` and returns it.
    pub fn variable(&mut self, name: &str, ty: Option<TypeId>) -> VarId {
        self.variables.push((ty, name.to_owned()));
        VarId(next(self.variables.len() - 1))
    }

    /// Adds a type variable named `name` and returns it.
    pub fn type_variable(&mut self, name: &str) -> TypeVarId {
        self.type_variables.push(name.to_owned());
        TypeVarId(next(self.type_variables.len() - 1))
    }

    /// Adds a node, makes it the whole term, and returns it.
    pub fn node(&mut self, node: Node) -> TermId {
        self.nodes.push(node);
        self.root = TermId(next(self.nodes.len() - 1));
        self.root
    }
}

/// Returns the error for parts that are no term.
fn malformed(reason: String) -> Error {
    Error::MalformedTerm { reason }
}

impl Term {
    /// Returns the term the parts hold, or why they are no term. The JSON
    /// reader reads a document's parts through it. It checks the shape: every index
    /// names what it should, a type or a node names only those before
    /// it, a typed term has every type and an untyped one none, every
    /// name is one the text syntax reads, and no type has a loose bound
    /// variable. Equal types become one id and atoms of one name one
    /// atom, as the term's other makers keep them. Whether the term is
    /// well typed is [`check`](Self::check)'s to say.
    ///
    /// # Errors
    ///
    /// [`Error::MalformedTerm`] naming what is wrong (a document with
    /// these parts gets [`Error::Json`] with the same words),
    /// [`Error::AtomName`] for a name that is no
    /// identifier or a keyword, and [`Refusal::Occurrences`] for parts
    /// past `limits.occurrences` together.
    pub fn from_parts(parts: Parts, limits: &Limits) -> Result<Self, Error> {
        let Parts {
            calculus,
            atoms,
            types,
            variables,
            type_variables,
            context,
            goal,
            mut nodes,
            root,
        } = parts;
        let count = [
            atoms.len(),
            types.len(),
            variables.len(),
            type_variables.len(),
            context.len(),
            nodes.len(),
        ]
        .iter()
        .fold(0u64, |sum, &n| sum.saturating_add(n as u64));
        if let Some(limit) = limits.occurrences.filter(|&limit| count > limit) {
            return Err(Error::Refused(Refusal::Occurrences {
                occurrences: count,
                limit,
            }));
        }
        // Every index is a `u32`, so every list is shorter than 2³².
        if count >= u64::from(u32::MAX) {
            return Err(malformed("it has 2³² parts or more".to_owned()));
        }
        // A typed term has every type, an untyped one none.
        let typed = calculus.is_typed();
        if !typed && (!atoms.is_empty() || !types.is_empty()) {
            return Err(malformed(
                "an untyped term has no atoms and no types".to_owned(),
            ));
        }
        if goal.is_some() != typed || variables.iter().any(|(ty, _)| ty.is_some() != typed) {
            return Err(malformed(if typed {
                "a typed term gives its `goal` and every variable's `type`".to_owned()
            } else {
                "an untyped term gives no `goal` and no variable's `type`".to_owned()
            }));
        }
        if !calculus.is_polymorphic() && !type_variables.is_empty() {
            return Err(malformed(
                "only a term of System F has type variables".to_owned(),
            ));
        }
        // A type variable is named as an atom may be, and a name's
        // spellings are one.
        let type_variables = type_variables
            .iter()
            .map(|name| {
                if calculus.is_ordinary() {
                    name::check_ordinary(name)?;
                } else {
                    name::check(name)?;
                }
                indexed_name(calculus, name)?;
                Ok(name::normalized(name).into())
            })
            .collect::<Result<Vec<Box<str>>, Error>>()?;
        let named = |v: TypeVarId| v.index() < type_variables.len();
        // The atoms, one index per name: `merged` maps the document's
        // index. A name is composed as the parsers compose it, so that
        // two spellings of one name are one atom.
        let mut indices: HashMap<Box<str>, u32> = HashMap::default();
        let mut merged: Vec<u32> = Vec::with_capacity(atoms.len());
        let mut names: Vec<Box<str>> = Vec::new();
        for atom in &atoms {
            if calculus.is_ordinary() {
                name::check_ordinary(atom)?;
            } else {
                name::check(atom)?;
            }
            indexed_name(calculus, atom)?;
            let composed: Box<str> = name::normalized(atom).into();
            let index = *indices.entry(composed.clone()).or_insert_with(|| {
                names.push(composed);
                // Fewer names than the parts counted above.
                (names.len() - 1) as u32
            });
            merged.push(index);
        }
        // The types, one id per type: `ids` maps the document's index.
        let mut interned = Types::default();
        let mut ids: Vec<TypeId> = Vec::with_capacity(types.len());
        for (i, &ty) in types.iter().enumerate() {
            let mut fits = true;
            fits &= ty.operands().all(|operand| operand.index() < i);
            let ty = match ty {
                Type::Atom { atom } => match merged.get(atom.index()) {
                    Some(&atom) => Type::Atom {
                        atom: super::AtomId(atom),
                    },
                    None => {
                        fits = false;
                        ty
                    }
                },
                Type::Forall { variable, .. } | Type::Variable { variable } => {
                    fits &= named(variable);
                    ty
                }
                Type::One
                | Type::Top
                | Type::Zero
                | Type::Tensor { .. }
                | Type::With { .. }
                | Type::Plus { .. }
                | Type::Lollipop { .. }
                | Type::Bang { .. }
                | Type::Bound { .. } => ty,
            };
            if !fits {
                return Err(malformed(format!(
                    "type {i} names a type that does not come before it, or an atom or a type variable past the list"
                )));
            }
            ids.push(interned.add(ty.map_operands(|operand| ids[operand.index()])));
        }
        // A type a term writes is closed: every `bound` index names a
        // `forall` inside it.
        let needs = poly::needs(&interned.list);
        let known = |ty: TypeId, what: &str| {
            let id = ids
                .get(ty.index())
                .copied()
                .ok_or_else(|| malformed(format!("{what} names a type past the list")))?;
            if needs[id.index()] > 0 {
                return Err(malformed(format!(
                    "{what} names a type with a `bound` index that no `forall` around it binds"
                )));
            }
            Ok(id)
        };
        let variables = variables
            .into_iter()
            .enumerate()
            .map(|(i, (ty, name))| {
                if !names_variable(&name) {
                    return Err(malformed(format!(
                        "variable {i} is named {name:?}, which is a keyword or no identifier"
                    )));
                }
                Ok(Variable {
                    ty: ty.map(|ty| known(ty, "a variable")).transpose()?,
                    name: name::normalized(&name).into(),
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;
        for (i, node) in nodes.iter_mut().enumerate() {
            let mut fits = true;
            node.operands()
                .for_each(|operand| fits &= operand.index() < i);
            fits &= node
                .variables()
                .all(|variable| variable.index() < variables.len());
            if !fits {
                return Err(malformed(format!(
                    "node {i} names a node that does not come before it, or a variable past the list"
                )));
            }
            match node {
                Node::Left { sum: ty, .. }
                | Node::Right { sum: ty, .. }
                | Node::False { goal: ty, .. }
                | Node::TypeApply { argument: ty, .. } => *ty = known(*ty, "a node")?,
                Node::TypeLambda { variable, .. } => {
                    if !named(*variable) {
                        return Err(malformed(format!(
                            "node {i} names a type variable past the list"
                        )));
                    }
                }
                Node::Var { .. }
                | Node::Lambda { .. }
                | Node::Apply { .. }
                | Node::Tensor { .. }
                | Node::LetTensor { .. }
                | Node::Unit
                | Node::LetUnit { .. }
                | Node::Pair { .. }
                | Node::First { .. }
                | Node::Second { .. }
                | Node::Case { .. }
                | Node::True { .. }
                | Node::Promote { .. }
                | Node::Derelict { .. }
                | Node::Discard { .. }
                | Node::Copy { .. } => {}
            }
        }
        if root.index() >= nodes.len() {
            return Err(malformed("`root` names a node past the list".to_owned()));
        }
        let mut declared = vec![false; variables.len()];
        for &variable in &context {
            match declared.get_mut(variable.index()) {
                Some(seen) if !*seen => *seen = true,
                _ => {
                    return Err(malformed(
                        "`context` names a variable twice, or one past the list".to_owned(),
                    ));
                }
            }
        }
        Ok(Self {
            calculus,
            atoms: names,
            goal: goal.map(|goal| known(goal, "`goal`")).transpose()?,
            types: interned.list,
            variables,
            type_variables,
            context,
            nodes,
            root,
        })
    }
}

/// Refuses a type's name that holds a subscript digit in System F, whose
/// text reads one as the digit (`a₁` is `a1`): such a name would print as
/// another's.
fn indexed_name(calculus: Calculus, name: &str) -> Result<(), Error> {
    if calculus.is_polymorphic() && name.contains(super::is_subscript_digit) {
        return Err(malformed(format!(
            "a type's name in System F holds no subscript digit, which its text reads as a \
             digit: {name:?}"
        )));
    }
    Ok(())
}
