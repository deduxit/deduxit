// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Building a linear sequent without text: the formulas as a hash-consed
//! arena, then the sequent over them, laid out as the parser lays out the
//! sequent it reads.

use super::{Atom, Sequent, Term, TermId, fo};
use crate::Error;
use crate::arena::Arena;
use crate::hash::HashMap;
use crate::limits::{Refusal, Space};
use crate::terms::{Args, FoTerm, FoTermId, Symbol};
use std::fmt::{Debug, Formatter, Result as FmtResult};

/// The formulas of a linear sequent under construction, as an arena in
/// which every subformula precedes the formulas built from it and equal
/// formulas are one term, so that two formulas are equal exactly when
/// their ids are.
///
/// Build the formulas with [`atom`](Self::atom), [`add`](Self::add) and
/// [`dual`](Self::dual), then the sequent with
/// [`Sequent::new`](Sequent::new). A first-order formula takes its atoms
/// from [`predicate`](Self::predicate) or [`equality`](Self::equality)
/// over terms made by [`function`](Self::function) and
/// [`variable`](Self::variable), and its quantifiers from
/// [`forall`](Self::forall) and [`exists`](Self::exists).
///
/// # Examples
///
#[cfg_attr(feature = "parse", doc = "```")]
#[cfg_attr(not(feature = "parse"), doc = "```ignore")]
/// use deduxit::linear::{Formulas, Sequent, Term};
///
/// // A, A -o B |- B
/// let mut formulas = Formulas::default();
/// let a = formulas.atom("A")?;
/// let b = formulas.atom("B")?;
/// let not_a = formulas.dual(a)?;
/// let implication = formulas.add(Term::Par(not_a, b))?;
/// let sequent = Sequent::new(formulas, vec![a, implication], vec![b])?;
///
/// assert_eq!(sequent, "A, A -o B |- B".parse()?);
/// assert_eq!(sequent.to_string(), "⊢ ~A, A ⊗ ~B, B");
/// # Ok::<(), deduxit::Error>(())
/// ```
#[derive(Clone, Default)]
pub struct Formulas {
    /// The terms and the atom names. The name of an atom with arguments is
    /// its canonical text, `p(f(a), #0)`.
    arena: Arena<Term>,
    /// The first-order tables and their lookup maps: the symbols, the
    /// terms, each atom's predicate and arguments, and every quantifier's
    /// variable name. Made at the first quantifier, predicate with
    /// arguments or term; until then every atom is nullary and has no
    /// entry. A propositional arena pays a pointer for it.
    fo: Option<Box<fo::Interner>>,
    /// Per first-order term, the terms and the bytes it unfolds to written
    /// out as an atom's key writes it, saturating: for the terms the
    /// arena had when an atom with arguments was last made.
    unfolded: Vec<(u64, u64)>,
}

impl Debug for Formulas {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let mut out = f.debug_struct("Formulas");
        self.arena.fields(&mut out);
        out.field("fo", &self.fo)
            .field("unfolded", &self.unfolded)
            .finish()
    }
}

impl crate::arena::Id for TermId {
    fn at(index: u32) -> Self {
        Self::new(index)
    }

    fn place(self) -> usize {
        self.index()
    }
}

impl crate::arena::Shape for Term {
    type Id = TermId;

    fn operands(self) -> (Option<TermId>, Option<TermId>) {
        Self::operands(self)
    }

    fn atom(self) -> Option<u32> {
        Self::atom(self).map(Atom::get)
    }
}

/// The tables of an arena that has none.
static NO_TABLES: fo::FirstOrder = fo::FirstOrder::new();

impl Formulas {
    /// Returns the term with the id given, which must belong to this
    /// arena.
    ///
    /// # Panics
    ///
    /// If the id is past the arena's end, as an id of another arena may
    /// be.
    pub fn term(&self, id: TermId) -> Term {
        self.arena.node(id)
    }

    /// Returns the terms, each after its subterms.
    pub fn terms(&self) -> &[Term] {
        self.arena.nodes()
    }

    /// Returns the number of terms.
    pub fn len(&self) -> usize {
        self.arena.len()
    }

    /// Returns whether the arena has no term.
    pub fn is_empty(&self) -> bool {
        self.arena.len() == 0
    }

    /// Returns the name of `atom`, which must belong to this arena.
    ///
    /// # Panics
    ///
    /// If `atom` is past the end of the atom table.
    pub fn atom_name(&self, atom: Atom) -> &str {
        self.arena.atom_name(atom.get())
    }

    /// Returns the atom names, in the order `Atom` indexes them.
    pub fn atom_names(&self) -> &[String] {
        self.arena.atom_names()
    }

    /// Returns whether the arena is first-order: it has a quantifier, a
    /// first-order term or an atom with arguments.
    pub fn is_first_order(&self) -> bool {
        self.fo.is_some()
    }

    /// Returns the id of `term`, adding it unless the arena has it. A
    /// quantifier added here prints its variable as `x`;
    /// [`forall`](Self::forall) and [`exists`](Self::exists) name it.
    ///
    /// # Errors
    ///
    /// [`Error::IndexOutOfBounds`] for a subterm that is no term of this
    /// arena (an id of another one) or an atom that is not one of its
    /// names, and [`Refusal::Occurrences`] when the arena holds as many
    /// terms as a [`Forest`](crate::linear::Forest) has room for.
    pub fn add(&mut self, term: Term) -> Result<TermId, Error> {
        self.named(term, "x")
    }

    /// Returns the id of `term`, adding it unless the arena has it; a
    /// quantifier added here names its variable `name`.
    fn named(&mut self, term: Term, name: &str) -> Result<TermId, Error> {
        if let Some(id) = self.arena.find(term) {
            return Ok(id);
        }
        for id in term.subterms() {
            self.holds(id)?;
        }
        if term.kind().is_binder() {
            self.enter_first_order();
        }
        let id = self.add_term(term)?;
        if term.kind().is_binder() {
            // The term is new, so its name is the last.
            self.interner().tables.binders.push((id, name.to_owned()));
        }
        Ok(id)
    }

    /// Returns the id of `term`, adding it unless the arena has it, with
    /// no first-order bookkeeping: the embedding of ordinary logic keeps
    /// the tables of its own. The subterms must be terms of the arena.
    ///
    /// # Errors
    ///
    /// [`Error::IndexOutOfBounds`] for an atom that is not one of the
    /// arena's names, and [`Refusal::Occurrences`] when the arena is
    /// full.
    pub(crate) fn add_term(&mut self, term: Term) -> Result<TermId, Error> {
        if let Some(id) = self.arena.find(term) {
            return Ok(id);
        }
        let most = crate::linear::Forest::MOST;
        if self.arena.len() as u64 >= most {
            return Err(Error::Refused(Refusal::Occurrences {
                occurrences: most.saturating_add(1),
                limit: most,
            }));
        }
        self.arena.admit(term)?;
        Ok(self.arena.push(term))
    }

    /// Returns the atom keyed `key`, which the caller has checked, adding
    /// it unless the arena has it.
    pub(crate) fn keyed(&mut self, key: &str) -> Atom {
        match self.arena.keyed_index(key) {
            Some(index) => Atom::new(index),
            None => Atom::new(self.arena.keyed(key.to_owned()).0),
        }
    }

    /// Replaces every atom's name by the one of `keys` at its index, as
    /// many keys as atoms, each distinct and checked by the caller.
    pub(crate) fn rekey(&mut self, keys: Vec<String>) {
        self.arena.rekey(keys);
    }

    /// Fails unless `id` is a term of this arena.
    fn holds(&self, id: TermId) -> Result<(), Error> {
        if id.index() < self.arena.len() {
            Ok(())
        } else {
            Err(Error::IndexOutOfBounds {
                space: Space::Term,
                index: id.index(),
                len: self.arena.len(),
            })
        }
    }

    /// Returns the atom named `name`, adding it unless the arena has it.
    /// The name is kept in Unicode normal form NFC, so one name is one
    /// atom however its accents are encoded. It must be an identifier of
    /// the text syntax and no keyword (`par`, `top`, `bot`, `forall`,
    /// `exists`), so that a formula written as text reads back as itself.
    ///
    /// In a first-order arena the atom is the predicate `name` without
    /// arguments.
    ///
    /// # Errors
    ///
    /// [`Error::AtomName`] for a name that is no identifier or a keyword,
    /// [`Error::Symbol`] in a first-order arena where the name is a
    /// function symbol's, and [`Refusal::Occurrences`] when the arena is
    /// full.
    pub fn atom(&mut self, name: &str) -> Result<TermId, Error> {
        let name = crate::name::normalized(name);
        let atom = match self.arena.keyed_index(&name) {
            Some(index) => index,
            None => {
                crate::name::check(&name)?;
                if self.fo.is_some() {
                    nullary(self.interner(), &name)?;
                }
                self.arena.keyed(name.into_owned()).0
            }
        };
        self.add_term(Term::Atom(Atom::new(atom)))
    }

    /// Returns the dual of the formula `id`: its negation, pushed down to
    /// the atoms. `⊗` and `⅋`, `&` and `⊕`, `1` and `⊥`, `⊤` and `0`, `!`
    /// and `?`, `∀` and `∃` change places, and an atom and its negation.
    /// A dual quantifier names its variable as the quantifier does.
    ///
    /// # Errors
    ///
    /// [`Error::IndexOutOfBounds`] for an id that is no term of this
    /// arena, and [`Refusal::Occurrences`] when the arena is full.
    pub fn dual(&mut self, id: TermId) -> Result<TermId, Error> {
        self.holds(id)?;
        let mut dual = HashMap::<TermId, TermId>::default();
        // A term waits until its subterms have their duals; a subterm
        // precedes its parent, so no term waits on itself.
        let mut waiting = vec![(id, false)];
        while let Some((t, ready)) = waiting.pop() {
            if dual.contains_key(&t) {
                continue;
            }
            let term = self.term(t);
            if !ready {
                waiting.push((t, true));
                waiting.extend(
                    term.subterms()
                        .filter(|k| !dual.contains_key(k))
                        .map(|k| (k, false)),
                );
                continue;
            }
            let image = term.dual().map_subterms(|k| dual[&k]);
            let name = self.binder_name(t).unwrap_or("x").to_owned();
            let image = self.named(image, &name)?;
            dual.insert(t, image);
        }
        Ok(dual[&id])
    }

    /// Returns the name of the variable that the quantifier `term` binds,
    /// or `None` where `term` is no quantifier of this arena.
    pub fn binder_name(&self, term: TermId) -> Option<&str> {
        self.tables().binder_name(term)
    }

    /// Returns the term made by the function symbol `name` applied to
    /// `args`: a constant where `args` is empty. Makes the arena
    /// first-order.
    ///
    /// # Errors
    ///
    /// [`Error::AtomName`] for a name that is no identifier or a keyword,
    /// [`Error::Symbol`] where the name is a predicate or has another
    /// arity, and [`Error::IndexOutOfBounds`] for an argument that is no
    /// term of this arena.
    pub fn function(&mut self, name: &str, args: &[FoTermId]) -> Result<FoTermId, Error> {
        let name = crate::name::normalized(name);
        crate::name::check(&name)?;
        self.arguments(args)?;
        let arity = arity(args.len())?;
        self.enter_first_order();
        let symbol = symbol(self.interner(), &name, arity, false)?;
        let args = self.interner().list(args);
        Ok(self.interner().term(FoTerm::App(symbol, args)))
    }

    /// Returns the variable of the quantifier `index` quantifiers out, as
    /// a term: `0` is the innermost quantifier's variable. Makes the arena
    /// first-order.
    ///
    /// A formula must be closed where it stands in a sequent: every
    /// variable of it bound by a quantifier above it.
    /// [`Sequent::new`](Sequent::new) refuses a formula with one that no
    /// quantifier binds with [`Error::LooseVariable`].
    ///
    /// # Examples
    ///
    /// `∀x. p(x)`: the `x` of `p(x)` is the variable of the quantifier
    /// right above it, index 0.
    ///
    /// ```
    /// use deduxit::linear::{Formulas, Sequent};
    ///
    /// let mut formulas = Formulas::default();
    /// let x = formulas.variable(0);
    /// let p = formulas.predicate("p", &[x])?;
    /// let all = formulas.forall("x", p)?;
    /// let sequent = Sequent::new(formulas, vec![], vec![all])?;
    /// assert_eq!(sequent.to_string(), "⊢ ∀x. p(x)");
    /// # Ok::<(), deduxit::Error>(())
    /// ```
    ///
    pub fn variable(&mut self, index: u32) -> FoTermId {
        self.enter_first_order();
        self.interner().term(FoTerm::Bound(index))
    }

    /// Returns the atom of the predicate `name` applied to `args`, adding
    /// it unless the arena has it. Makes the arena first-order; without
    /// arguments the atom is [`atom`](Self::atom)'s.
    ///
    /// # Errors
    ///
    /// [`Error::AtomName`] for a name that is no identifier or a keyword,
    /// [`Error::Symbol`] where the name is a function symbol or has another
    /// arity, [`Error::IndexOutOfBounds`] for an argument that is no term
    /// of this arena, and [`Refusal::Occurrences`] when the arena is full.
    /// [`Refusal::Terms`] or [`Refusal::Memory`] for an atom whose
    /// arguments, written out, pass the default
    /// [`Limits::terms`](crate::Limits::terms) or
    /// [`Limits::memory_bytes`](crate::Limits::memory_bytes): an atom is
    /// named by its text, and terms built from shared terms can unfold
    /// past any memory.
    pub fn predicate(&mut self, name: &str, args: &[FoTermId]) -> Result<TermId, Error> {
        let name = crate::name::normalized(name);
        crate::name::check(&name)?;
        self.arguments(args)?;
        let arity = arity(args.len())?;
        self.enter_first_order();
        let symbol = symbol(self.interner(), &name, arity, true)?;
        let args = self.interner().list(args);
        self.predicate_atom(symbol, args)
    }

    /// Returns the atom `left = right`, adding it unless the arena has it.
    /// Equality is a predicate like any other: linear logic gives it no
    /// axioms. Its dual is written `left != right`. Makes the arena
    /// first-order.
    ///
    /// # Errors
    ///
    /// [`Error::IndexOutOfBounds`] for an argument that is no term of this
    /// arena, [`Error::Symbol`] where an atom's name is a function
    /// symbol's, [`Refusal::Occurrences`] when the arena is full, and as
    /// [`predicate`](Self::predicate) for terms that unfold too far.
    pub fn equality(&mut self, left: FoTermId, right: FoTermId) -> Result<TermId, Error> {
        self.arguments(&[left, right])?;
        self.enter_first_order();
        let symbol = symbol(self.interner(), crate::terms::EQUALS, 2, true)?;
        let args = self.interner().list(&[left, right]);
        self.predicate_atom(symbol, args)
    }

    /// Returns `∀name. body`, adding it unless the arena has it, the
    /// name first as the text writes it. `body` names the variable as
    /// [`variable`](Self::variable)`(0)`, and `name` is how it prints. A
    /// quantifier the arena had keeps the name it was first given, since
    /// two quantifiers that differ only in their variable's name are one
    /// term.
    ///
    /// # Errors
    ///
    /// [`Error::AtomName`] for a name that is no identifier or a keyword,
    /// [`Error::IndexOutOfBounds`] for a body that is no term of this
    /// arena, and [`Refusal::Occurrences`] when the arena is full.
    pub fn forall(&mut self, name: &str, body: TermId) -> Result<TermId, Error> {
        self.binder(Term::Forall(body), name)
    }

    /// Returns `∃name. body`, adding it unless the arena has it, as
    /// [`forall`](Self::forall) does.
    ///
    /// # Errors
    ///
    /// As [`forall`](Self::forall).
    pub fn exists(&mut self, name: &str, body: TermId) -> Result<TermId, Error> {
        self.binder(Term::Exists(body), name)
    }

    /// Returns the quantifier `term`, its variable named `name` where it is
    /// new.
    fn binder(&mut self, term: Term, name: &str) -> Result<TermId, Error> {
        let name = crate::name::normalized(name);
        crate::name::check(&name)?;
        self.named(term, &name)
    }

    /// Fails unless every one of `args` is a first-order term of this
    /// arena.
    fn arguments(&self, args: &[FoTermId]) -> Result<(), Error> {
        let len = self.tables().terms.len();
        match args.iter().find(|t| t.index() >= len) {
            Some(t) => Err(Error::IndexOutOfBounds {
                space: Space::Term,
                index: t.index(),
                len,
            }),
            None => Ok(()),
        }
    }

    /// Returns the atom of `symbol` applied to `args`, both of the tables,
    /// adding it unless the arena has it. The arena must be first-order.
    fn predicate_atom(&mut self, symbol: Symbol, args: Args) -> Result<TermId, Error> {
        self.key_within(symbol, args)?;
        let key = self.tables().atom_key(symbol, args);
        let (index, new) = self.arena.keyed(key);
        if new {
            self.interner().tables.atoms.push((symbol, args));
        }
        self.add_term(Term::Atom(Atom::new(index)))
    }

    /// Fails unless the key of `symbol` applied to `args` unfolds within
    /// the default limits, as the JSON reader bounds the keys it reads.
    /// Each term's size is computed once, from its arguments', as the
    /// terms come.
    fn key_within(&mut self, symbol: Symbol, args: Args) -> Result<(), Error> {
        let Self { fo, unfolded, .. } = self;
        let tables = fo.as_deref().map_or(&NO_TABLES, |fo| &fo.tables);
        for term in &tables.terms[unfolded.len()..] {
            let size = match *term {
                FoTerm::App(f, args) => {
                    let name = tables.symbols[f.index()].0.len() as u64;
                    let (terms, bytes) = applied(tables.list(args), name, unfolded);
                    // The application itself, beside its arguments.
                    (terms.saturating_add(1), bytes)
                }
                // `#n`, a bound variable as a key writes it. No builder
                // makes an eigenvariable or a metavariable, which the
                // crate's own tables number alike.
                FoTerm::Bound(n) | FoTerm::Meta(n) => digits(n),
                FoTerm::Eigen(a) => digits(a.get()),
            };
            unfolded.push(size);
        }
        let name = tables.symbols[symbol.index()].0.len() as u64;
        let (terms, bytes) = applied(tables.list(args), name, unfolded);
        let limits = crate::Limits::default();
        if let Some(limit) = limits.terms.filter(|&limit| terms > limit) {
            return Err(Error::Refused(Refusal::Terms { terms, limit }));
        }
        if let Some(limit) = limits.memory_bytes.filter(|&limit| bytes > limit) {
            return Err(Error::Refused(Refusal::memory(
                crate::Phase::Read,
                limit,
                Some(bytes),
            )));
        }
        Ok(())
    }

    /// Makes the arena first-order, if it is not yet: every atom gets its
    /// predicate, the nullary symbol of its name. Until then the arena has
    /// no symbol, and its atoms have distinct names, so no symbol clashes.
    #[cold]
    #[inline(never)]
    fn enter_first_order(&mut self) {
        if self.fo.is_some() {
            return;
        }
        let mut interner = fo::Interner::new();
        for name in self.arena.atom_names() {
            nullary(&mut interner, name).expect("distinct names are distinct symbols");
        }
        self.fo = Some(Box::new(interner));
    }

    /// Returns the first-order tables, empty where the arena has none.
    pub(super) fn tables(&self) -> &fo::FirstOrder {
        self.fo.as_deref().map_or(&NO_TABLES, |fo| &fo.tables)
    }

    /// Returns the first-order tables and their maps, made empty where the
    /// arena has none yet.
    fn interner(&mut self) -> &mut fo::Interner {
        self.fo.get_or_insert_with(Box::default)
    }

    /// Returns per term how many quantifiers it needs above it: one more
    /// than the largest index of a variable that no quantifier inside it
    /// binds, `0` for a closed formula.
    fn loose(&self) -> Vec<u32> {
        let tables = self.tables();
        let terms = tables.loose();
        let mut loose: Vec<u32> = Vec::with_capacity(self.len());
        for &term in self.terms() {
            loose.push(match term {
                Term::Atom(a) | Term::DualAtom(a) => {
                    tables.atoms.get(a.index()).map_or(0, |&(_, args)| {
                        tables
                            .list(args)
                            .iter()
                            .map(|t| terms[t.index()])
                            .max()
                            .unwrap_or(0)
                    })
                }
                Term::Forall(k) | Term::Exists(k) => loose[k.index()].saturating_sub(1),
                Term::One
                | Term::Bot
                | Term::Top
                | Term::Zero
                | Term::Tensor(..)
                | Term::Par(..)
                | Term::With(..)
                | Term::Plus(..)
                | Term::Bang(_)
                | Term::Quest(_) => term.subterms().map(|k| loose[k.index()]).max().unwrap_or(0),
            });
        }
        loose
    }
}

/// Returns the terms and the bytes of a symbol named in `name` bytes
/// applied to `args` written out, given each term's (`unfolded`),
/// saturating: the name, and for arguments their brackets and the
/// separators between them, two bytes an argument. The terms count the
/// arguments' alone, as `Limits::terms` does.
fn applied(args: &[FoTermId], name: u64, unfolded: &[(u64, u64)]) -> (u64, u64) {
    args.iter().fold((0, name), |(terms, bytes), t| {
        let (t, b) = unfolded[t.index()];
        (
            terms.saturating_add(t),
            bytes.saturating_add(b).saturating_add(2),
        )
    })
}

/// Returns the size of a variable numbered `n` written out: one term, a
/// sign and the digits.
fn digits(n: u32) -> (u64, u64) {
    (1, 2 + u64::from(n.checked_ilog10().unwrap_or(0)))
}

/// Gives the next atom, named `name`, its predicate: the nullary symbol
/// of its name.
///
/// # Errors
///
/// [`Error::Symbol`] where the name is a function symbol's.
fn nullary(interner: &mut fo::Interner, name: &str) -> Result<(), Error> {
    let symbol = symbol(interner, name, 0, true)?;
    let args = interner.list(&[]);
    interner.tables.atoms.push((symbol, args));
    Ok(())
}

/// Returns the symbol `name` of `arity`, a predicate or a function symbol
/// as `predicate` says, interned.
///
/// # Errors
///
/// [`Error::Symbol`] where the name is known with another arity or in the
/// other role.
fn symbol(
    interner: &mut fo::Interner,
    name: &str,
    arity: u32,
    predicate: bool,
) -> Result<Symbol, Error> {
    interner
        .symbol(name, arity, predicate)
        .map_err(|fault| Error::Symbol {
            name: name.to_owned(),
            fault,
        })
}

/// Returns the arity of an argument list of `len` terms.
///
/// # Errors
///
/// [`Refusal::Index`] for a list longer than a `u32` counts.
fn arity(len: usize) -> Result<u32, Error> {
    u32::try_from(len).map_err(|_| {
        Error::Refused(Refusal::Index {
            what: Space::Term,
            count: len as u64,
            most: u64::from(u32::MAX),
        })
    })
}

impl Sequent {
    /// Returns the sequent `left ⊢ right` over the formulas given, in its
    /// one-sided form: the formulas of `left` negated, then those of
    /// `right`, with [`antecedents`](Self::antecedents) the length of
    /// `left`.
    ///
    /// The arena is laid out as the parser lays out the text of the same
    /// formulas: a sequent built here equals the one read from that text
    /// (`==`, and the same occurrence ids), whatever order the formulas
    /// were built in. Terms that no formula of the sequent reaches are
    /// left out. One thing can differ: two quantifiers that differ only in
    /// their variable's name are one term of the arena, which prints its
    /// variable with the name it was given first, where the text keeps
    /// the name it reads first.
    ///
    /// # Errors
    ///
    /// [`Error::IndexOutOfBounds`] for an id of the two lists that is no
    /// term of `formulas`, [`Error::LooseVariable`] for a formula with a
    /// variable that no quantifier of it binds,
    /// [`Refusal::Occurrences`] when the negated formulas do not fit the
    /// arena, and [`Refusal::Index`] for more formulas left of `⊢` than a
    /// `u32` counts.
    pub fn new(
        mut formulas: Formulas,
        left: Vec<TermId>,
        right: Vec<TermId>,
    ) -> Result<Self, Error> {
        for &id in left.iter().chain(&right) {
            formulas.holds(id)?;
        }
        if formulas.is_first_order() {
            let loose = formulas.loose();
            if let Some(id) = left.iter().chain(&right).find(|id| loose[id.index()] > 0) {
                return Err(Error::LooseVariable { term: id.index() });
            }
        }
        let antecedents = antecedents(left.len())?;
        let mut roots = Vec::with_capacity(left.len() + right.len());
        for id in left {
            roots.push(formulas.dual(id)?);
        }
        roots.extend(right);
        let sequent = Layout::new(&formulas).sequent(&roots, Some(antecedents))?;
        #[cfg(any(test, feature = "parse", feature = "serialize"))]
        debug_assert!(sequent.check().is_ok(), "{:?}", sequent.check());
        Ok(sequent)
    }

    /// Returns the sequent of the formulas `roots` of `formulas`, already
    /// one-sided, its arena laid out as `formulas` holds it and then
    /// optimized, and its first-order tables `fo`, which are the caller's:
    /// the embedding of ordinary logic, which keeps the indices of the
    /// ordinary tables, which its read-back relies on. `fo` must be valid
    /// for the arena, and `antecedents` at most the number of roots.
    pub(crate) fn laid_out(
        formulas: Formulas,
        roots: Vec<TermId>,
        antecedents: Option<u32>,
        fo: fo::FirstOrder,
    ) -> Self {
        let (terms, atoms) = formulas.arena.into_parts();
        let mut sequent = Self::from_parts(terms, roots, atoms, antecedents, fo);
        #[cfg(any(test, feature = "parse", feature = "serialize"))]
        debug_assert!(sequent.check().is_ok(), "{:?}", sequent.check());
        sequent.optimize();
        sequent
    }
}

/// Returns `count`, the number of a sequent's formulas left of `⊢`, as
/// [`Sequent::antecedents`] holds it.
///
/// # Errors
///
/// [`Refusal::Index`] for more than `u32::MAX`.
pub(crate) fn antecedents(count: usize) -> Result<u32, Error> {
    u32::try_from(count).map_err(|_| {
        Error::Refused(Refusal::Index {
            what: Space::Member,
            count: u64::try_from(count).unwrap_or(u64::MAX),
            most: u64::from(u32::MAX),
        })
    })
}

/// A sequent's arena being laid out from a [`Formulas`]: its terms in
/// postorder from the roots in order, the left operand first, each once
/// at its first place, which is what the parser and `optimize` give a
/// text; its atoms numbered by their first place; and its first-order
/// tables interned anew in the order the parser interns them.
struct Layout<'a> {
    /// The formulas laid out.
    formulas: &'a Formulas,
    /// Per term of `formulas`, its id in the sequent, once laid out.
    placed: Vec<Option<TermId>>,
    /// The sequent's terms.
    terms: Vec<Term>,
    /// Per atom of `formulas`, its atom in the sequent, once named.
    atoms: Vec<Option<Atom>>,
    /// The sequent's atom names.
    names: Vec<String>,
    /// The sequent's quantifiers' variable names, by term.
    binders: Vec<(TermId, String)>,
    /// The first-order tables being interned, where `formulas` has any.
    tables: Option<Tables>,
}

/// The first-order tables of a sequent being laid out.
struct Tables {
    /// The tables, interned in the parser's order.
    interner: fo::Interner,
    /// Whether the sequent has turned first-order: the parser turns at
    /// the first quantifier or atom with arguments.
    entered: bool,
    /// Each atom's predicate and arguments, once the sequent has turned.
    predicates: Vec<(Symbol, Args)>,
    /// Per first-order term of `formulas`, its id in the sequent.
    placed: Vec<Option<FoTermId>>,
}

impl<'a> Layout<'a> {
    /// Returns the layout of nothing yet over `formulas`.
    fn new(formulas: &'a Formulas) -> Self {
        Self {
            formulas,
            placed: vec![None; formulas.len()],
            terms: Vec::new(),
            atoms: vec![None; formulas.atom_names().len()],
            names: Vec::new(),
            binders: Vec::new(),
            tables: formulas.fo.as_ref().map(|fo| Tables {
                interner: fo::Interner::new(),
                entered: false,
                predicates: Vec::new(),
                placed: vec![None; fo.tables.terms.len()],
            }),
        }
    }

    /// Lays out the formulas `roots` and returns their sequent.
    ///
    /// The walk visits each term once, so it costs the terms the roots
    /// reach, not the occurrences they unfold to. A term's first place in
    /// that walk is its first place in the text: a term reached again
    /// has its subterms laid out already.
    fn sequent(mut self, roots: &[TermId], antecedents: Option<u32>) -> Result<Sequent, Error> {
        let mut stack: Vec<(TermId, bool)> = Vec::new();
        for &root in roots {
            stack.push((root, false));
            while let Some((t, after)) = stack.pop() {
                if self.placed[t.index()].is_some() {
                    continue;
                }
                let term = self.formulas.term(t);
                if after {
                    self.place(t, term);
                    continue;
                }
                // Where the text writes the term's first character.
                match term {
                    Term::Atom(a) | Term::DualAtom(a) => self.atom(a)?,
                    Term::Forall(_) | Term::Exists(_) => self.enter()?,
                    Term::One
                    | Term::Bot
                    | Term::Top
                    | Term::Zero
                    | Term::Tensor(..)
                    | Term::Par(..)
                    | Term::With(..)
                    | Term::Plus(..)
                    | Term::Bang(_)
                    | Term::Quest(_) => {}
                }
                stack.push((t, true));
                let (left, right) = term.operands();
                for k in [right, left].into_iter().flatten() {
                    if self.placed[k.index()].is_none() {
                        stack.push((k, false));
                    }
                }
            }
        }
        let roots = roots
            .iter()
            .map(|r| self.placed[r.index()].expect("every root is laid out"))
            .collect();
        let fo = match self.tables {
            Some(tables) if tables.entered => {
                let mut fo = tables.interner.tables;
                fo.atoms = tables.predicates;
                fo.binders = self.binders;
                fo
            }
            // A quantifier turns the sequent first-order, so there is none.
            Some(_) | None => fo::FirstOrder::new(),
        };
        Ok(Sequent::from_parts(
            self.terms,
            roots,
            self.names,
            antecedents,
            fo,
        ))
    }

    /// Lays out the term `t` of `formulas`, whose subterms are laid out.
    fn place(&mut self, t: TermId, term: Term) {
        let id = TermId::new(self.terms.len() as u32);
        let placed = |k: TermId| self.placed[k.index()].expect("a subterm is laid out first");
        let term = match term.map_subterms(placed) {
            Term::Atom(a) => Term::Atom(self.atoms[a.index()].expect("an atom is named first")),
            Term::DualAtom(a) => {
                Term::DualAtom(self.atoms[a.index()].expect("an atom is named first"))
            }
            other @ (Term::One
            | Term::Bot
            | Term::Top
            | Term::Zero
            | Term::Tensor(..)
            | Term::Par(..)
            | Term::With(..)
            | Term::Plus(..)
            | Term::Bang(_)
            | Term::Quest(_)
            | Term::Forall(_)
            | Term::Exists(_)) => other,
        };
        if term.kind().is_binder() {
            let name = self.formulas.binder_name(t).unwrap_or("x");
            self.binders.push((id, name.to_owned()));
        }
        self.terms.push(term);
        self.placed[t.index()] = Some(id);
    }

    /// Names the atom `a` of `formulas` where the text first writes it,
    /// and interns what the parser interns there: an atom with arguments
    /// turns the sequent first-order, then its arguments, its list and its
    /// symbol; an equality its two terms, its symbol and its list; a
    /// nullary atom of a first-order sequent its symbol and the empty
    /// list.
    fn atom(&mut self, a: Atom) -> Result<(), Error> {
        if self.atoms[a.index()].is_some() {
            return Ok(());
        }
        let formulas = self.formulas;
        let name = formulas.atom_name(a).to_owned();
        let old = formulas.tables();
        let entry = old
            .atoms
            .get(a.index())
            .copied()
            .filter(|&(_, args)| !old.list(args).is_empty());
        if let Some((p, args)) = entry {
            self.enter()?;
            let items: Vec<FoTermId> = old
                .list(args)
                .iter()
                .map(|&t| self.term(t))
                .collect::<Result<_, _>>()?;
            let (symbol_name, arity) = &old.symbols[p.index()];
            let tables = self.tables.as_mut().expect("the sequent is first-order");
            let predicate = if symbol_name == crate::terms::EQUALS && items.len() == 2 {
                let symbol = symbol(&mut tables.interner, symbol_name, 2, true)?;
                (symbol, tables.interner.list(&items))
            } else {
                let args = tables.interner.list(&items);
                (
                    symbol(&mut tables.interner, symbol_name, *arity, true)?,
                    args,
                )
            };
            tables.predicates.push(predicate);
        } else if let Some(tables) = self.tables.as_mut().filter(|tables| tables.entered) {
            let symbol = symbol(&mut tables.interner, &name, 0, true)?;
            let args = tables.interner.list(&[]);
            tables.predicates.push((symbol, args));
        }
        self.atoms[a.index()] = Some(Atom::new(self.names.len() as u32));
        self.names.push(name);
        Ok(())
    }

    /// Turns the sequent first-order, as the parser does at its first
    /// quantifier or atom with arguments: every atom named so far gets
    /// its predicate, the nullary symbol of its name.
    fn enter(&mut self) -> Result<(), Error> {
        let Some(tables) = self.tables.as_mut() else {
            return Ok(());
        };
        if std::mem::replace(&mut tables.entered, true) || self.names.is_empty() {
            return Ok(());
        }
        let empty = tables.interner.list(&[]);
        for name in &self.names {
            let symbol = symbol(&mut tables.interner, name, 0, true)?;
            tables.predicates.push((symbol, empty));
        }
        Ok(())
    }

    /// Returns the first-order term `t` of `formulas` interned in the
    /// sequent's tables, its subterms first, left to right, as the parser
    /// reads them. It does not recurse.
    fn term(&mut self, t: FoTermId) -> Result<FoTermId, Error> {
        let formulas = self.formulas;
        let old = formulas.tables();
        let tables = self.tables.as_mut().expect("the sequent is first-order");
        let mut stack = vec![(t, false)];
        while let Some((t, after)) = stack.pop() {
            if tables.placed[t.index()].is_some() {
                continue;
            }
            let term = old.terms[t.index()];
            if !after {
                stack.push((t, true));
                if let FoTerm::App(_, args) = term {
                    stack.extend(
                        old.list(args)
                            .iter()
                            .rev()
                            .filter(|k| tables.placed[k.index()].is_none())
                            .map(|&k| (k, false)),
                    );
                }
                continue;
            }
            let interned = match term {
                FoTerm::App(f, args) => {
                    let items: Vec<FoTermId> = old
                        .list(args)
                        .iter()
                        .map(|k| tables.placed[k.index()].expect("an argument is interned first"))
                        .collect();
                    let (name, arity) = &old.symbols[f.index()];
                    // A constant's symbol before its empty list, an
                    // application's list before its symbol: the parser's
                    // order.
                    let (symbol, args) = if items.is_empty() {
                        let symbol = symbol(&mut tables.interner, name, 0, false)?;
                        (symbol, tables.interner.list(&[]))
                    } else {
                        let args = tables.interner.list(&items);
                        (symbol(&mut tables.interner, name, *arity, false)?, args)
                    };
                    tables.interner.term(FoTerm::App(symbol, args))
                }
                FoTerm::Bound(_) | FoTerm::Eigen(_) | FoTerm::Meta(_) => tables.interner.term(term),
            };
            tables.placed[t.index()] = Some(interned);
        }
        Ok(tables.placed[t.index()].expect("the term is interned"))
    }
}

#[cfg(all(test, feature = "parse"))]
mod tests {
    use super::{Formulas, Sequent, Term, TermId};
    use crate::Error;
    use crate::terms::FoTermId;

    /// A small generator of random numbers, seeded per test.
    struct Rng(u64);

    impl Rng {
        /// Returns a number below `n`.
        fn below(&mut self, n: u32) -> u32 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 % u64::from(n)) as u32
        }
    }

    /// A first-order term as a test writes it.
    enum Fo {
        /// A variable of an enclosing quantifier, by name.
        Variable(&'static str),
        /// A function symbol applied to terms, a constant without.
        Apply(&'static str, Vec<Fo>),
    }

    /// A formula as a test writes it, two-sided connectives and all.
    enum F {
        /// An atom without arguments.
        Atom(&'static str),
        /// A predicate applied to terms.
        Predicate(&'static str, Vec<Fo>),
        /// `s = t`.
        Equal(Fo, Fo),
        /// A unit, by its text.
        Unit(&'static str),
        /// A binary connective, by its text.
        Binary(&'static str, Box<F>, Box<F>),
        /// `A -o B`.
        Lollipop(Box<F>, Box<F>),
        /// A prefix operator, `~`, `!` or `?`.
        Prefix(&'static str, Box<F>),
        /// A quantifier, its variable and its body.
        Quantifier(bool, &'static str, Box<F>),
    }

    /// Returns a random term over the variables of `scope`.
    fn term(rng: &mut Rng, scope: &[&'static str], depth: u32) -> Fo {
        match rng.below(if depth == 0 { 2 } else { 4 }) {
            0 if !scope.is_empty() => Fo::Variable(scope[rng.below(scope.len() as u32) as usize]),
            0 | 1 => Fo::Apply(["c", "d"][rng.below(2) as usize], vec![]),
            2 => Fo::Apply("f", vec![term(rng, scope, depth - 1)]),
            _ => Fo::Apply(
                "g",
                vec![term(rng, scope, depth - 1), term(rng, scope, depth - 1)],
            ),
        }
    }

    /// Returns a random formula, first-order where `fo`.
    fn formula(rng: &mut Rng, fo: bool, scope: &mut Vec<&'static str>, depth: u32) -> F {
        let leaves = if fo { 4 } else { 2 };
        let pick = if depth == 0 {
            rng.below(leaves)
        } else {
            rng.below(leaves + if fo { 6 } else { 5 })
        };
        match (pick, fo) {
            (0, _) => F::Atom(["A", "B", "C"][rng.below(3) as usize]),
            (1, _) => F::Unit(["1", "bot", "top", "0"][rng.below(4) as usize]),
            (2, true) => {
                if rng.below(2) == 0 {
                    F::Predicate("p", vec![term(rng, scope, 2)])
                } else {
                    F::Predicate("q", vec![term(rng, scope, 1), term(rng, scope, 1)])
                }
            }
            (3, true) => F::Equal(term(rng, scope, 1), term(rng, scope, 1)),
            (n, _) => match n - leaves {
                0 => F::Binary(
                    ["*", "|", "&", "+"][rng.below(4) as usize],
                    Box::new(formula(rng, fo, scope, depth - 1)),
                    Box::new(formula(rng, fo, scope, depth - 1)),
                ),
                1 => F::Lollipop(
                    Box::new(formula(rng, fo, scope, depth - 1)),
                    Box::new(formula(rng, fo, scope, depth - 1)),
                ),
                2 | 3 => F::Prefix(
                    ["~", "!", "?"][rng.below(3) as usize],
                    Box::new(formula(rng, fo, scope, depth - 1)),
                ),
                4 => F::Binary(
                    "*",
                    Box::new(formula(rng, fo, scope, depth - 1)),
                    Box::new(F::Atom("A")),
                ),
                _ => {
                    let name = ["x", "y"][rng.below(2) as usize];
                    scope.push(name);
                    let body = formula(rng, fo, scope, depth - 1);
                    scope.pop();
                    F::Quantifier(rng.below(2) == 0, name, Box::new(body))
                }
            },
        }
    }

    /// Writes a term as text.
    fn write_term(t: &Fo) -> String {
        match t {
            Fo::Variable(name) => (*name).to_owned(),
            Fo::Apply(name, args) if args.is_empty() => (*name).to_owned(),
            Fo::Apply(name, args) => {
                let args: Vec<String> = args.iter().map(write_term).collect();
                format!("{name}({})", args.join(", "))
            }
        }
    }

    /// Writes a formula as text, every compound formula in parentheses.
    fn write(f: &F) -> String {
        match f {
            F::Atom(name) | F::Unit(name) => (*name).to_owned(),
            F::Predicate(name, args) => {
                let args: Vec<String> = args.iter().map(write_term).collect();
                format!("{name}({})", args.join(", "))
            }
            F::Equal(s, t) => format!("({} = {})", write_term(s), write_term(t)),
            F::Binary(c, a, b) => format!("({} {c} {})", write(a), write(b)),
            F::Lollipop(a, b) => format!("({} -o {})", write(a), write(b)),
            F::Prefix(p, a) => format!("{p}({})", write(a)),
            F::Quantifier(all, x, body) => format!(
                "({} {x}. {})",
                if *all { "forall" } else { "exists" },
                write(body)
            ),
        }
    }

    /// Builds a term, its arguments in the order `rng` picks.
    fn build_term(
        rng: &mut Rng,
        formulas: &mut Formulas,
        scope: &[&'static str],
        t: &Fo,
    ) -> Result<FoTermId, Error> {
        match t {
            Fo::Variable(name) => {
                let index = scope.iter().rev().position(|v| v == name).unwrap();
                Ok(formulas.variable(index as u32))
            }
            Fo::Apply(name, args) => {
                let ids = build_terms(rng, formulas, scope, args)?;
                formulas.function(name, &ids)
            }
        }
    }

    /// Builds the terms `args`, the last first where `rng` says so.
    fn build_terms(
        rng: &mut Rng,
        formulas: &mut Formulas,
        scope: &[&'static str],
        args: &[Fo],
    ) -> Result<Vec<FoTermId>, Error> {
        let mut ids = vec![FoTermId::new(0); args.len()];
        let backwards = rng.below(2) == 0;
        for i in 0..args.len() {
            let i = if backwards { args.len() - 1 - i } else { i };
            ids[i] = build_term(rng, formulas, scope, &args[i])?;
        }
        Ok(ids)
    }

    /// Builds a formula, its operands in the order `rng` picks.
    fn build(
        rng: &mut Rng,
        formulas: &mut Formulas,
        scope: &mut Vec<&'static str>,
        f: &F,
    ) -> Result<TermId, Error> {
        let mut pair = |rng: &mut Rng, formulas: &mut Formulas, a: &F, b: &F| {
            if rng.below(2) == 0 {
                let a = build(rng, formulas, scope, a)?;
                Ok::<_, Error>((a, build(rng, formulas, scope, b)?))
            } else {
                let b = build(rng, formulas, scope, b)?;
                Ok((build(rng, formulas, scope, a)?, b))
            }
        };
        match f {
            F::Atom(name) => formulas.atom(name),
            F::Unit(unit) => formulas.add(match *unit {
                "1" => Term::One,
                "bot" => Term::Bot,
                "top" => Term::Top,
                _ => Term::Zero,
            }),
            F::Predicate(name, args) => {
                let ids = build_terms(rng, formulas, scope, args)?;
                formulas.predicate(name, &ids)
            }
            F::Equal(s, t) => {
                let ids = build_terms(rng, formulas, scope, &[s, t].map(clone_term))?;
                formulas.equality(ids[0], ids[1])
            }
            F::Binary(c, a, b) => {
                let (a, b) = pair(rng, formulas, a, b)?;
                formulas.add(match *c {
                    "*" => Term::Tensor(a, b),
                    "|" => Term::Par(a, b),
                    "&" => Term::With(a, b),
                    _ => Term::Plus(a, b),
                })
            }
            F::Lollipop(a, b) => {
                let (a, b) = pair(rng, formulas, a, b)?;
                let a = formulas.dual(a)?;
                formulas.add(Term::Par(a, b))
            }
            F::Prefix(p, a) => {
                let a = build(rng, formulas, scope, a)?;
                match *p {
                    "~" => formulas.dual(a),
                    "!" => formulas.add(Term::Bang(a)),
                    _ => formulas.add(Term::Quest(a)),
                }
            }
            F::Quantifier(all, x, body) => {
                scope.push(x);
                let body = build(rng, formulas, scope, body)?;
                scope.pop();
                if *all {
                    formulas.forall(x, body)
                } else {
                    formulas.exists(x, body)
                }
            }
        }
    }

    /// Returns a copy of a term.
    fn clone_term(t: &Fo) -> Fo {
        match t {
            Fo::Variable(name) => Fo::Variable(name),
            Fo::Apply(name, args) => Fo::Apply(name, args.iter().map(clone_term).collect()),
        }
    }

    /// Returns a random sequent as its sides, first-order where `fo`.
    fn sides(rng: &mut Rng, fo: bool) -> (Vec<F>, Vec<F>) {
        let side = |rng: &mut Rng| {
            (0..rng.below(4))
                .map(|_| formula(rng, fo, &mut Vec::new(), 4))
                .collect::<Vec<_>>()
        };
        (side(rng), side(rng))
    }

    /// Asserts that the sequent of `left` and `right` built in a random
    /// order equals the one read from its text.
    fn agrees(rng: &mut Rng, left: &[F], right: &[F]) {
        let text = |side: &[F]| side.iter().map(write).collect::<Vec<_>>().join(", ");
        let text = format!("{} |- {}", text(left), text(right));
        let parsed = Sequent::parse_within(&text, &crate::Limits::default());
        let mut formulas = Formulas::default();
        let ids = |rng: &mut Rng, formulas: &mut Formulas, side: &[F]| {
            side.iter()
                .map(|f| build(rng, formulas, &mut Vec::new(), f))
                .collect::<Result<Vec<_>, _>>()
        };
        let built = if rng.below(2) == 0 {
            ids(rng, &mut formulas, left).and_then(|l| Ok((l, ids(rng, &mut formulas, right)?)))
        } else {
            ids(rng, &mut formulas, right).and_then(|r| Ok((ids(rng, &mut formulas, left)?, r)))
        }
        .and_then(|(l, r)| Sequent::new(formulas, l, r));
        match (parsed, built) {
            (Ok(mut parsed), Ok(mut built)) => {
                if built != parsed {
                    // A quantifier two formulas share under two names
                    // keeps the name the arena gave it first, the text
                    // the name it reads first: the one difference.
                    for (_, name) in parsed.fo.binders.iter_mut().chain(&mut built.fo.binders) {
                        name.clear();
                    }
                }
                assert_eq!(built, parsed, "{text}");
                let mut optimized = built.clone();
                optimized.optimize();
                assert_eq!(optimized, built, "{text}: optimize changes nothing");
            }
            // A symbol both a predicate and a function, or of two arities,
            // is refused either way.
            (Err(_), Err(Error::Symbol { .. })) => {}
            (parsed, built) => panic!("{text}: parsed {parsed:?}, built {built:?}"),
        }
    }

    /// A propositional sequent built in any order equals the one read
    /// from its text: the same arena, atoms and sides.
    #[test]
    fn a_built_sequent_is_the_parsed_one() {
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
        for _ in 0..4000 {
            let (left, right) = sides(&mut rng, false);
            agrees(&mut rng, &left, &right);
        }
    }

    /// A first-order sequent built in any order equals the one read from
    /// its text, its symbols, terms, lists and quantifiers' names too.
    #[test]
    fn a_built_first_order_sequent_is_the_parsed_one() {
        let mut rng = Rng(0x2545_f491_4f6c_dd1d);
        for _ in 0..4000 {
            let (left, right) = sides(&mut rng, true);
            agrees(&mut rng, &left, &right);
        }
    }

    /// The builder refuses what no text reads: an id of another arena, a
    /// formula with a free variable, a keyword for a name, a name in two
    /// roles. The empty sequent is the parsed `|-`.
    #[test]
    fn the_builder_refuses_what_no_text_reads() {
        let mut formulas = Formulas::default();
        let a = formulas.atom("a").unwrap();
        let foreign = TermId::new(7);
        assert!(matches!(
            formulas.add(Term::Tensor(a, foreign)),
            Err(Error::IndexOutOfBounds { index: 7, .. })
        ));
        assert!(matches!(
            Sequent::new(formulas.clone(), vec![], vec![foreign]),
            Err(Error::IndexOutOfBounds { index: 7, .. })
        ));
        assert!(matches!(formulas.atom("par"), Err(Error::AtomName { .. })));
        assert!(matches!(
            formulas.forall("exists", a),
            Err(Error::AtomName { .. })
        ));
        let x = formulas.variable(0);
        let open = formulas.predicate("p", &[x]).unwrap();
        assert!(matches!(
            Sequent::new(formulas.clone(), vec![open], vec![]),
            Err(Error::LooseVariable { .. })
        ));
        let closed = formulas.forall("x", open).unwrap();
        assert!(Sequent::new(formulas.clone(), vec![closed], vec![]).is_ok());
        // `a` is a predicate of the first-order arena, so no function.
        assert!(matches!(
            formulas.function("a", &[]),
            Err(Error::Symbol { .. })
        ));
        assert!(matches!(
            formulas.predicate("p", &[x, x]),
            Err(Error::Symbol { .. })
        ));
        // Forty calls share a term into one that unfolds to 2⁴¹ terms: its
        // atom would be named by a text of terabytes.
        let mut doubled = formulas.function("c", &[]).unwrap();
        for _ in 0..40 {
            doubled = formulas.function("g", &[doubled, doubled]).unwrap();
        }
        assert!(matches!(
            formulas.predicate("q", &[doubled]),
            Err(Error::Refused(crate::Refusal::Terms { .. }))
        ));
        assert!(matches!(
            formulas.equality(doubled, doubled),
            Err(Error::Refused(crate::Refusal::Terms { .. }))
        ));
        let empty = Sequent::new(Formulas::default(), vec![], vec![]).unwrap();
        assert_eq!(empty, "|-".parse().unwrap());
        assert_eq!(empty.antecedents(), Some(0));
    }

    /// More formulas left of `⊢` than a sequent counts are refused, never
    /// cut to 32 bits.
    #[test]
    #[cfg(target_pointer_width = "64")]
    fn the_antecedents_fit_32_bits() {
        use crate::limits::{Refusal, Space};
        let most = usize::try_from(u32::MAX).unwrap();
        assert_eq!(super::antecedents(most), Ok(u32::MAX));
        assert_eq!(
            super::antecedents(most + 1),
            Err(Error::Refused(Refusal::Index {
                what: Space::Member,
                count: u64::from(u32::MAX) + 1,
                most: u64::from(u32::MAX),
            }))
        );
    }
}
