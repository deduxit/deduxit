// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The first-order terms of a sequent, in every suite that has them: the
//! function and predicate symbols ([`Symbol`]), the terms built from them
//! and from bound variables ([`FoTerm`], [`FoTermId`]), their argument
//! lists ([`Args`]) and a proof's eigenvariables ([`Eigen`]).
//!
//! A linear sequent lends them through
//! [`Sequent::fo_terms`](crate::linear::Sequent::fo_terms),
//! [`atom_predicate`](crate::linear::Sequent::atom_predicate) and
//! [`arguments`](crate::linear::Sequent::arguments). An ordinary arena
//! builds them ([`Formulas::function`](crate::ordinary::Formulas::function),
//! [`variable`](crate::ordinary::Formulas::variable),
//! [`predicate`](crate::ordinary::Formulas::predicate)) and lends them by
//! the same names, and an ordinary derivation names a quantifier's
//! witness by a [`FoTermId`]
//! ([`ordinary::Inference::term`](crate::ordinary::Inference::term)).

// The tables know no logic: the linear and the ordinary arenas each hold
// one, keyed by their own binders' ids (`K`). A propositional arena has
// empty tables and pays nothing for them.

#[cfg(any(test, feature = "parse", feature = "serialize"))]
use crate::Error;
use crate::hash::HashMap;
#[cfg(any(test, feature = "parse", feature = "serialize"))]
use crate::name;
use std::fmt::{Result as FmtResult, Write};

/// The name of equality, the binary predicate written `s = t`. No
/// identifier is this name, so it never meets a symbol of a text.
pub(crate) const EQUALS: &str = "=";

/// A predicate or function symbol, by its index in its sequent's symbol
/// table. A symbol is a name with one arity. A constant is a function
/// symbol of arity 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Symbol(u32);

impl Symbol {
    /// Wraps a raw table index.
    pub const fn new(index: u32) -> Self {
        Self(index)
    }

    /// Returns the raw table index.
    pub const fn get(self) -> u32 {
        self.0
    }

    /// Returns the index as a `usize`, for indexing the table.
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// The index of a first-order term in its sequent's term arena.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
pub struct FoTermId(u32);

impl FoTermId {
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

/// An argument list, by its index in its sequent's table of argument
/// lists. A constant has the empty list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Args(u32);

impl Args {
    /// Wraps a raw table index.
    pub const fn new(index: u32) -> Self {
        Self(index)
    }

    /// Returns the raw table index.
    pub const fn get(self) -> u32 {
        self.0
    }

    /// Returns the index as a `usize`, for indexing the table.
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// An eigenvariable of a proof, by its number in the proof: the fresh
/// constant that a `∀` inference introduces.
///
/// No quantifier binds it. The proof's instance table names it wherever a
/// witness or a frame holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
pub struct Eigen(u32);

impl Eigen {
    /// Wraps a raw eigenvariable number.
    pub const fn new(number: u32) -> Self {
        Self(number)
    }

    /// Returns the raw eigenvariable number.
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// A first-order term: a bound variable, or a function symbol applied to
/// arguments, which it refers to by arena index.
///
/// A sequent's own arena holds only terms built from symbols and bound
/// variables. The free variables of a search, the eigenvariables of a
/// proof ([`Eigen`](Self::Eigen)) and the open witnesses of an
/// interactive session ([`Meta`](Self::Meta)) live in their own
/// extensions of the arena.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FoTerm {
    /// A bound variable, as the number of quantifiers between it and the
    /// one that binds it: `0` is the innermost quantifier's variable.
    Bound(u32),
    /// A function symbol applied to its arguments; a constant has none.
    App(Symbol, Args),
    /// An eigenvariable. Only a proof's extension of the arena holds one
    /// ([`Instances`](crate::linear::Instances)).
    Eigen(Eigen),
    /// A metavariable, by its number: a witness of an interactive session
    /// left open, which a later axiom or the search fills in
    /// ([`Interactive`](crate::linear::Interactive)). Only a session's
    /// extension of the arena holds one; a proof never does.
    Meta(u32),
}

/// A term is a tag and at most two indices. Every arena, and every table
/// keyed by terms, grows with its size.
const _: () = assert!(size_of::<FoTerm>() == 12);

/// The first-order tables of a sequent, empty exactly when every atom is
/// nullary and the sequent has no binder. `K` is the id of a binder in the
/// arena that holds the tables.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FirstOrder<K> {
    /// The symbols, each a name with its arity, in the order they were
    /// first used.
    pub(crate) symbols: Vec<(String, u32)>,
    /// The term arena; a term refers only to terms at lower indices.
    pub(crate) terms: Vec<FoTerm>,
    /// The arguments of every list, one after the other.
    pub(crate) args: Vec<FoTermId>,
    /// The argument lists, each a start and a length into `args`.
    pub(crate) lists: Vec<(u32, u32)>,
    /// Per atom of the sequent's table, its predicate symbol and its
    /// argument list; as long as the atom table, or empty where every
    /// atom is nullary and there is no binder.
    pub(crate) atoms: Vec<(Symbol, Args)>,
    /// The name of every binder's variable, by the binder's term, in
    /// ascending order of terms: for printing only.
    pub(crate) binders: Vec<(K, String)>,
}

/// Writes an eigenvariable or an open witness as an atom's key holds it:
/// `@k` for the eigenvariable `k`, `?k` for the open witness `k`. No name
/// of the text syntax starts with either sign, so no key of a sequent's
/// atom is one of these.
fn canonical<W: Write + ?Sized>(out: &mut W, term: FoTerm) -> FmtResult {
    match term {
        FoTerm::Eigen(a) => write!(out, "@{}", a.get()),
        FoTerm::Meta(k) => write!(out, "?{k}"),
        FoTerm::Bound(index) => write!(out, "#{index}"),
        FoTerm::App(..) => Ok(()),
    }
}

impl<K> Default for FirstOrder<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K> FirstOrder<K> {
    /// Returns the empty tables.
    pub(crate) const fn new() -> Self {
        Self {
            symbols: Vec::new(),
            terms: Vec::new(),
            args: Vec::new(),
            lists: Vec::new(),
            atoms: Vec::new(),
            binders: Vec::new(),
        }
    }

    /// Returns whether the tables are empty: every atom nullary and no
    /// binder.
    pub(crate) fn is_empty(&self) -> bool {
        self.atoms.is_empty() && self.binders.is_empty()
    }

    /// Drops what nothing reaches, once the atoms and the binders are cut
    /// back to a sequent's kept formulas.
    ///
    /// - Where no binder is left and every atom left is nullary, every
    ///   table goes, as the tables' invariant asks.
    /// - Otherwise the terms past the last that a kept atom reaches go,
    ///   but the first `keep` stay. A cut formula joined to a sequent
    ///   brings its terms after the sequent's.
    /// - The lists past the last that a kept term or atom names go.
    /// - The symbols past the last that those name go, unless
    ///   `all_symbols` is set and a binder is left.
    #[cfg(feature = "interactive")]
    pub(crate) fn trim(&mut self, keep: usize, all_symbols: bool) {
        let nullary = self
            .atoms
            .iter()
            .all(|&(_, args)| self.list(args).is_empty());
        if nullary && self.binders.is_empty() {
            *self = Self::new();
            return;
        }
        let (mut terms, mut lists, mut symbols) = (keep.min(self.terms.len()), 0, 0);
        for &(p, args) in &self.atoms {
            symbols = symbols.max(p.index() + 1);
            lists = lists.max(args.index() + 1);
            for &t in self.list(args) {
                terms = terms.max(t.index() + 1);
            }
        }
        // A term's arguments come before it, so the terms kept are a
        // prefix.
        for term in &self.terms[..terms] {
            if let FoTerm::App(f, args) = *term {
                symbols = symbols.max(f.index() + 1);
                lists = lists.max(args.index() + 1);
            }
        }
        self.terms.truncate(terms);
        self.lists.truncate(lists);
        let args = self
            .lists
            .iter()
            .map(|&(start, len)| (start + len) as usize);
        let args = args.max().unwrap_or(0);
        self.args.truncate(args);
        // Tables without a binder left belong to no session's table, so
        // their unused symbols go even with `all_symbols`.
        if !all_symbols || self.binders.is_empty() {
            self.symbols.truncate(symbols);
        }
    }

    /// Returns the terms of the argument list `args`.
    pub(crate) fn list(&self, args: Args) -> &[FoTermId] {
        let (start, len) = self.lists[args.index()];
        &self.args[start as usize..(start + len) as usize]
    }

    /// Returns the name of the binder `term`'s variable, if `term` is a
    /// binder with a recorded name.
    pub(crate) fn binder_name(&self, term: K) -> Option<&str>
    where
        K: Copy + Ord,
    {
        self.binders
            .binary_search_by_key(&term, |&(t, _)| t)
            .ok()
            .map(|i| self.binders[i].1.as_str())
    }

    /// Writes the term `term` as `f(t, …)`, with `, ` between the
    /// arguments. `symbol` writes a symbol's name and `bound` a bound
    /// variable. It works on an explicit stack, so no term costs the
    /// caller's stack.
    pub(crate) fn write<W: Write + ?Sized>(
        &self,
        out: &mut W,
        term: FoTermId,
        symbol: &mut impl FnMut(&mut W, &str) -> FmtResult,
        bound: &mut impl FnMut(&mut W, u32) -> FmtResult,
    ) -> FmtResult {
        self.write_with(out, term, symbol, bound, &mut canonical)
    }

    /// Writes the term `term` as [`write`](Self::write) does, an
    /// eigenvariable or an open witness by `other`.
    pub(crate) fn write_with<W: Write + ?Sized>(
        &self,
        out: &mut W,
        term: FoTermId,
        symbol: &mut impl FnMut(&mut W, &str) -> FmtResult,
        bound: &mut impl FnMut(&mut W, u32) -> FmtResult,
        other_writer: &mut impl FnMut(&mut W, FoTerm) -> FmtResult,
    ) -> FmtResult {
        // The argument lists being written, each with the next argument.
        let mut open: Vec<(Args, u32)> = Vec::new();
        let mut next = Some(term);
        loop {
            if let Some(t) = next.take() {
                match self.terms[t.index()] {
                    FoTerm::Bound(index) => bound(out, index)?,
                    FoTerm::App(f, args) => {
                        symbol(out, &self.symbols[f.index()].0)?;
                        if self.lists[args.index()].1 > 0 {
                            out.write_char('(')?;
                            open.push((args, 0));
                        }
                    }
                    other @ (FoTerm::Eigen(_) | FoTerm::Meta(_)) => other_writer(out, other)?,
                }
            }
            let Some(&mut (args, ref mut i)) = open.last_mut() else {
                return Ok(());
            };
            let list = self.list(args);
            if (*i as usize) < list.len() {
                if *i > 0 {
                    out.write_str(", ")?;
                }
                next = Some(list[*i as usize]);
                *i += 1;
            } else {
                out.write_char(')')?;
                open.pop();
            }
        }
    }

    /// Writes the atom of `symbol` applied to `args` as its canonical
    /// text, its name in the atom table: `p` for a nullary atom, else
    /// `p(t, …)`, with a bound variable as `#n`.
    pub(crate) fn write_atom<W: Write + ?Sized>(
        &self,
        out: &mut W,
        symbol: Symbol,
        args: Args,
    ) -> FmtResult {
        out.write_str(&self.symbols[symbol.index()].0)?;
        if self.lists[args.index()].1 == 0 {
            return Ok(());
        }
        out.write_char('(')?;
        for (i, &t) in self.list(args).iter().enumerate() {
            if i > 0 {
                out.write_str(", ")?;
            }
            self.write(
                out,
                t,
                &mut |out, name| out.write_str(name),
                &mut |out, index| write!(out, "#{index}"),
            )?;
        }
        out.write_char(')')
    }

    /// Returns the canonical text of the atom of `symbol` applied to
    /// `args` ([`write_atom`](Self::write_atom)).
    pub(crate) fn atom_key(&self, symbol: Symbol, args: Args) -> String {
        let mut key = String::new();
        self.write_atom(&mut key, symbol, args)
            .expect("writing into a string cannot fail");
        key
    }

    /// Returns, per term of the arena, how many terms it unfolds to when
    /// written out as a tree, itself included, saturating. A term that
    /// several terms share counts once for each.
    pub(crate) fn unfolded(&self) -> Vec<u64> {
        let mut unfolded = vec![0u64; self.terms.len()];
        for (n, term) in self.terms.iter().enumerate() {
            unfolded[n] = match *term {
                FoTerm::Bound(_) | FoTerm::Eigen(_) | FoTerm::Meta(_) => 1,
                FoTerm::App(_, args) => self
                    .list(args)
                    .iter()
                    .fold(1u64, |sum, t| sum.saturating_add(unfolded[t.index()])),
            };
        }
        unfolded
    }

    /// Returns, per term of the arena, the bytes of its text written out
    /// as a tree, as an atom's key writes it, saturating.
    #[cfg(feature = "serialize")]
    pub(crate) fn unfolded_bytes(&self) -> Vec<u64> {
        let mut bytes = vec![0u64; self.terms.len()];
        for (n, term) in self.terms.iter().enumerate() {
            bytes[n] = match *term {
                FoTerm::App(f, args) => self.applied_bytes(f, args, &bytes),
                variable => {
                    let mut text = String::new();
                    canonical(&mut text, variable).expect("a string takes any text");
                    text.len() as u64
                }
            };
        }
        bytes
    }

    /// Returns the bytes of `symbol` applied to `args` written out, given
    /// each term's bytes ([`unfolded_bytes`](Self::unfolded_bytes)),
    /// saturating: the name, and for arguments their brackets and the
    /// separators between them.
    #[cfg(feature = "serialize")]
    pub(crate) fn applied_bytes(&self, symbol: Symbol, args: Args, bytes: &[u64]) -> u64 {
        let list = self.list(args);
        let name = self.symbols[symbol.index()].0.len() as u64;
        if list.is_empty() {
            return name;
        }
        // Two brackets and a separator between each two arguments: two
        // bytes per argument.
        list.iter().fold(name, |sum, t| {
            sum.saturating_add(bytes[t.index()]).saturating_add(2)
        })
    }

    /// Returns, per term of the arena, how many binders it needs above it:
    /// one more than its largest bound index, and `0` for a ground term.
    pub(crate) fn loose(&self) -> Vec<u32> {
        let mut loose = vec![0u32; self.terms.len()];
        for (n, term) in self.terms.iter().enumerate() {
            loose[n] = match *term {
                FoTerm::Bound(index) => index.saturating_add(1),
                FoTerm::Eigen(_) | FoTerm::Meta(_) => 0,
                FoTerm::App(_, args) => self
                    .list(args)
                    .iter()
                    .map(|t| loose[t.index()])
                    .max()
                    .unwrap_or(0),
            };
        }
        loose
    }

    /// Checks the tables' invariants, which every public way to a sequent
    /// keeps:
    /// - `atoms` is empty or as long as the sequent's table of
    ///   `atom_count` atoms;
    /// - every index names an entry;
    /// - a term refers only to terms before it;
    /// - every application and every atom has as many arguments as its
    ///   symbol's arity;
    /// - no symbol is both a predicate and a function symbol;
    /// - every symbol's name is an atom name of the text syntax, and no
    ///   name is listed twice;
    /// - the binders' terms ascend, and their names are atom names of the
    ///   text syntax.
    #[cfg(any(test, feature = "parse", feature = "serialize"))]
    pub(crate) fn check(&self, atom_count: usize) -> Result<(), Error>
    where
        K: Ord,
    {
        use crate::limits::Space;
        if !self.atoms.is_empty() && self.atoms.len() != atom_count {
            return Err(Error::Predicates {
                predicates: self.atoms.len(),
                atoms: atom_count,
            });
        }
        for (name, arity) in &self.symbols {
            // Equality is the one symbol no identifier names, and it is
            // binary; that it is a predicate the roles below check.
            if name == EQUALS {
                if *arity != 2 {
                    return Err(Error::Symbol {
                        name: name.clone(),
                        fault: SymbolFault::Arity {
                            declared: 2,
                            found: *arity,
                        },
                    });
                }
            } else {
                name::check(name)?;
            }
        }
        let mut names = std::collections::BTreeSet::<&str>::new();
        for (name, _) in &self.symbols {
            if !names.insert(name.as_str()) {
                return Err(Error::Symbol {
                    name: name.clone(),
                    fault: SymbolFault::Repeated,
                });
            }
        }
        let symbols = self.symbols.len();
        if let Some(t) = self.args.iter().find(|t| t.index() >= self.terms.len()) {
            return Err(Error::IndexOutOfBounds {
                space: Space::Term,
                index: t.index(),
                len: self.terms.len(),
            });
        }
        for (n, &(start, len)) in self.lists.iter().enumerate() {
            let end = (start as usize).saturating_add(len as usize);
            if end > self.args.len() {
                return Err(Error::IndexOutOfBounds {
                    space: Space::Term,
                    index: n,
                    len: self.args.len(),
                });
            }
        }
        // Which role each symbol has, where a term or an atom gives it one.
        let mut role = vec![None; symbols];
        let mut arity = |symbol: Symbol, args: Args, predicate: bool| -> Result<(), Error> {
            if symbol.index() >= symbols {
                return Err(Error::IndexOutOfBounds {
                    space: Space::Symbol,
                    index: symbol.index(),
                    len: symbols,
                });
            }
            if args.index() >= self.lists.len() {
                return Err(Error::IndexOutOfBounds {
                    space: Space::Term,
                    index: args.index(),
                    len: self.lists.len(),
                });
            }
            let (name, declared) = &self.symbols[symbol.index()];
            if self.lists[args.index()].1 != *declared {
                return Err(Error::Symbol {
                    name: name.clone(),
                    fault: SymbolFault::Arity {
                        declared: *declared,
                        found: self.lists[args.index()].1,
                    },
                });
            }
            let slot = &mut role[symbol.index()];
            if slot.is_some_and(|p| p != predicate) {
                return Err(Error::Symbol {
                    name: name.clone(),
                    fault: SymbolFault::Role,
                });
            }
            *slot = Some(predicate);
            Ok(())
        };
        for (n, term) in self.terms.iter().enumerate() {
            if let FoTerm::App(f, args) = *term {
                arity(f, args, false)?;
                for t in self.list(args) {
                    if t.index() >= n {
                        return Err(Error::NotTopological {
                            space: Space::Term,
                            index: t.index(),
                            parent: n,
                        });
                    }
                }
            }
        }
        for &(p, args) in &self.atoms {
            arity(p, args, true)?;
        }
        if let Some(at) = self.symbols.iter().position(|(name, _)| name == EQUALS)
            && role[at] == Some(false)
        {
            return Err(Error::Symbol {
                name: EQUALS.to_owned(),
                fault: SymbolFault::Role,
            });
        }
        if self.binders.windows(2).any(|w| w[0].0 >= w[1].0) {
            return Err(Error::NotTopological {
                space: Space::Term,
                index: 0,
                parent: 0,
            });
        }
        for (_, name) in &self.binders {
            name::check(name)?;
        }
        Ok(())
    }
}

/// What is wrong with a symbol of a sequent's table.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize),
    serde(rename_all = "snake_case")
)]
pub enum SymbolFault {
    /// The name has two entries in the table.
    #[error("is listed twice")]
    Repeated,
    /// A use has another number of arguments than the symbol's arity.
    #[error("takes {declared} arguments, not {found}")]
    Arity {
        /// The arity the table declares.
        declared: u32,
        /// The number of arguments the use has.
        found: u32,
    },
    /// The name is used as a predicate and as a function symbol.
    #[error("is a predicate and a function symbol at once")]
    Role,
}

/// Builds the first-order tables of a sequent. It interns every symbol,
/// term and argument list, so equal ones are one entry.
#[derive(Clone, Debug)]
pub(crate) struct Interner<K> {
    /// The tables built.
    pub(crate) tables: FirstOrder<K>,
    /// Every symbol by its name.
    symbols: HashMap<String, Symbol>,
    /// Whether each symbol is a predicate, once a use has said.
    predicate: Vec<Option<bool>>,
    /// Every term by its value.
    terms: HashMap<FoTerm, FoTermId>,
    /// Every argument list by its terms.
    lists: HashMap<Box<[FoTermId]>, Args>,
    /// The eigenvariables' names an ordinary arena prints, computed at
    /// its first print and dropped whenever it lends the tables out to be
    /// changed: the printer asks per formula, and computing them reads
    /// every term.
    pub(crate) eigens: std::sync::OnceLock<Box<EigenNames>>,
    /// Per term, from the first on, the terms and the bytes it unfolds to
    /// written out as an atom's key writes it, saturating: for the terms
    /// the tables had when a key was last bounded
    /// ([`key_within`](Self::key_within)). Terms are only ever added to an
    /// interner, so an entry stays true.
    unfolded: Vec<(u64, u64)>,
}

/// The eigenvariables' names of an arena by number, ascending, and the
/// same names as a set.
pub(crate) type EigenNames = (Vec<(u32, String)>, crate::hash::HashSet<String>);

impl<K> Default for Interner<K> {
    fn default() -> Self {
        Self {
            tables: FirstOrder::new(),
            symbols: HashMap::default(),
            predicate: Vec::new(),
            terms: HashMap::default(),
            lists: HashMap::default(),
            eigens: std::sync::OnceLock::new(),
            unfolded: Vec::new(),
        }
    }
}

impl<K> Interner<K> {
    /// Fails unless the key of `symbol` applied to `args`, its arguments
    /// written out, is within the default limits: `Limits::terms` terms
    /// and `Limits::memory_bytes` bytes, as the JSON reader bounds the
    /// keys it reads. Terms share their parts, so a few calls of a
    /// builder can name a term of 2⁴⁰ bytes written out. Each term's size
    /// is computed once, from its arguments', as the terms come.
    ///
    /// # Errors
    ///
    /// [`Refusal::Terms`](crate::Refusal::Terms) and
    /// [`Refusal::Memory`](crate::Refusal::Memory) in `Phase::Read`.
    pub(crate) fn key_within(&mut self, symbol: Symbol, args: Args) -> Result<(), crate::Error> {
        self.measure();
        let name = self.tables.symbols[symbol.index()].0.len() as u64;
        within(applied(self.tables.list(args), name, &self.unfolded))
    }

    /// Fails unless the term `term`, written out, is within the default
    /// limits, as [`key_within`](Self::key_within) holds a key: the JSON
    /// reader holds every term of a document so, and a quantifier's
    /// witness is written out in full in its instance's key.
    ///
    /// # Errors
    ///
    /// As [`key_within`](Self::key_within).
    pub(crate) fn term_within(&mut self, term: FoTermId) -> Result<(), crate::Error> {
        self.measure();
        within(self.unfolded[term.index()])
    }

    /// Computes the size of every term the sizes do not cover yet.
    fn measure(&mut self) {
        let Self {
            tables, unfolded, ..
        } = self;
        for term in &tables.terms[unfolded.len()..] {
            let size = match *term {
                FoTerm::App(f, args) => {
                    let name = tables.symbols[f.index()].0.len() as u64;
                    let (terms, bytes) = applied(tables.list(args), name, unfolded);
                    // The application itself, beside its arguments.
                    (terms.saturating_add(1), bytes)
                }
                // `#n`, `@n` or `?n`, as a key writes it.
                FoTerm::Bound(n) | FoTerm::Meta(n) => digits(n),
                FoTerm::Eigen(a) => digits(a.get()),
            };
            unfolded.push(size);
        }
    }

    /// Returns the interner of empty tables.
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Returns the symbol called `name`, of `arity` and of the role
    /// `predicate` says, interned. `name` must be in NFC.
    ///
    /// # Errors
    ///
    /// [`SymbolFault::Arity`] where the name is known with another arity,
    /// [`SymbolFault::Role`] where it is known in the other role.
    pub(crate) fn symbol(
        &mut self,
        name: &str,
        arity: u32,
        predicate: bool,
    ) -> Result<Symbol, SymbolFault> {
        let symbol = match self.symbols.get(name) {
            Some(&symbol) => symbol,
            None => {
                let symbol = Symbol::new(self.tables.symbols.len() as u32);
                self.tables.symbols.push((name.to_owned(), arity));
                self.symbols.insert(name.to_owned(), symbol);
                self.predicate.push(None);
                symbol
            }
        };
        let declared = self.tables.symbols[symbol.index()].1;
        if declared != arity {
            return Err(SymbolFault::Arity {
                declared,
                found: arity,
            });
        }
        let slot = &mut self.predicate[symbol.index()];
        if slot.is_some_and(|p| p != predicate) {
            return Err(SymbolFault::Role);
        }
        *slot = Some(predicate);
        Ok(symbol)
    }

    /// Returns the symbol called `name`, if the tables have one.
    pub(crate) fn find_symbol(&self, name: &str) -> Option<Symbol> {
        self.symbols.get(name).copied()
    }

    /// Returns the term `term`, interned.
    pub(crate) fn term(&mut self, term: FoTerm) -> FoTermId {
        if let Some(&id) = self.terms.get(&term) {
            return id;
        }
        let id = FoTermId::new(self.tables.terms.len() as u32);
        self.tables.terms.push(term);
        self.terms.insert(term, id);
        id
    }

    /// Returns the id of `term` if the tables hold it.
    pub(crate) fn find_term(&self, term: FoTerm) -> Option<FoTermId> {
        self.terms.get(&term).copied()
    }

    /// Returns the argument list of `items` if the tables hold it.
    pub(crate) fn find_list(&self, items: &[FoTermId]) -> Option<Args> {
        self.lists.get(items).copied()
    }

    /// Returns the argument list of `items`, interned.
    pub(crate) fn list(&mut self, items: &[FoTermId]) -> Args {
        if let Some(&args) = self.lists.get(items) {
            return args;
        }
        let args = Args::new(self.tables.lists.len() as u32);
        let start = self.tables.args.len() as u32;
        self.tables.args.extend_from_slice(items);
        self.tables.lists.push((start, items.len() as u32));
        self.lists.insert(items.into(), args);
        args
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

/// Fails unless `terms` terms and `bytes` bytes written out are within
/// the default `Limits::terms` and `Limits::memory_bytes`.
fn within((terms, bytes): (u64, u64)) -> Result<(), crate::Error> {
    let limits = crate::Limits::default();
    if let Some(limit) = limits.terms.filter(|&limit| terms > limit) {
        return Err(crate::Error::Refused(crate::Refusal::Terms {
            terms,
            limit,
        }));
    }
    if let Some(limit) = limits.memory_bytes.filter(|&limit| bytes > limit) {
        return Err(crate::Error::Refused(crate::Refusal::memory(
            crate::Phase::Read,
            limit,
            Some(bytes),
        )));
    }
    Ok(())
}
