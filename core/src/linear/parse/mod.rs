// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The text parser of sequents.
//!
//! It is a precedence parser with a stack of its own. It writes each term
//! into the arena as soon as the term is complete, so neither deep nesting
//! nor a long formula uses the caller's stack.
//!
//! [`Sequent`] documents the syntax it reads.
//!
//! The arena holds the formulas one-sided, in negation normal form: the
//! formulas left of the turnstile are negated, `A ⊸ B` is `A^⊥ ⅋ B`, and
//! every negation is pushed down to the atoms. The parser writes each term
//! as the text has it and notes where a negation applies. At the end, one
//! pass from the last term to the first dualises every term under an odd
//! number of negations.

// A new variant must get its own arm in every match, not fall into an
// existing one.
#![deny(clippy::wildcard_enum_match_arm)]

use crate::Error;
use crate::errors::ParseError;
use crate::hash::HashMap;
use crate::limits::{Limits, Refusal, Space};
use crate::linear::fragment::Order;
use crate::linear::occurrences::Forest;
use crate::linear::occurrences::reading::Side;
use crate::linear::occurrences::written::Written;
use crate::linear::sequents::fo::Interner;
use crate::linear::sequents::{Atom, Sequent, Term, TermId};
use crate::name::{
    KEYWORDS, RESERVED, continuation_len, continues_identifier, normalized, starts_identifier,
};
use crate::terms::{Args, FoTerm, FoTermId, Symbol, SymbolFault};
use std::borrow::Cow;

/// The hint for a symbol used with another number of arguments than at
/// its first use.
const ARITY: &str = "a symbol takes the same number of arguments everywhere: \
                     this use differs from the first";
/// The hint for a name used both as a predicate and as a function symbol.
const ROLE: &str = "a name is a predicate or a function symbol, not both";
/// The hint for a keyword where a variable, constant or function symbol
/// should stand.
const KEYWORD: &str = "a keyword names no variable, constant or function symbol";
/// The hint for `->`, the arrow of ordinary logic, in a linear sequent.
const ARROW: &str = "-> is ordinary logic's arrow: write -o";

/// A binary connective as it is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Binary {
    /// `*` or `⊗`
    Tensor,
    /// `|`, `par` or `⅋`
    Par,
    /// `&`
    With,
    /// `+` or `⊕`
    Plus,
    /// `-o` or `⊸`
    Lollipop,
    /// `\`, the left division, read only by an ordered parse: `A \ B` is
    /// `A⊥ ⅋ B`, like `A ⊸ B`.
    Under,
    /// `/`, the right division, read only by an ordered parse: `B / A` is
    /// `B ⅋ A⊥`.
    Over,
}

impl Binary {
    /// Returns how tightly the connective binds: of two connectives on
    /// either side of an operand, the one with the larger number takes it.
    const fn strength(self) -> u8 {
        match self {
            Binary::Tensor => 5,
            Binary::Par => 4,
            Binary::With => 3,
            Binary::Plus => 2,
            Binary::Lollipop | Binary::Under | Binary::Over => 1,
        }
    }

    /// Returns whether an operand between this connective (on its left)
    /// and `next` (on its right) belongs to this one. It does when this one
    /// binds tighter, or when both are the same connective and it
    /// associates to the left, as every connective but `⊸` and `\` does.
    fn takes_before(self, next: Binary) -> bool {
        self.strength() > next.strength()
            || (self == next && !matches!(self, Binary::Lollipop | Binary::Under))
    }
}

/// Something read that waits for the operand on its right to be complete.
#[derive(Clone, Copy, Debug)]
enum Pending {
    /// `(`, which waits for its `)`.
    Open,
    /// `~`
    Dual,
    /// `!`
    Bang,
    /// `?`
    Quest,
    /// `∀x.` (`true`) or `∃x.` (`false`). Its variable's name is the last
    /// one in the parser's `scope`.
    Binder(bool),
    /// A binary connective with its left operand.
    Binary(Binary, TermId),
}

/// What the parser reads next.
enum State {
    /// Something a formula starts with.
    Operand,
    /// What follows an operand, the term given.
    Operator(TermId),
    /// Nothing: the sequent is complete.
    End,
}

/// The state of reading one sequent: the text and the place in it, the
/// arena so far, and what waits for its right operand.
struct Parser<'a> {
    /// The text of the sequent.
    input: &'a str,
    /// The byte offset of the next character to read.
    at: usize,
    /// Whether the formulas being read stand left of the turnstile.
    left: bool,
    /// Whether nothing on this side of the turnstile has been read yet, so
    /// that the side may still be empty.
    empty: bool,
    /// The terms read so far, each as it stands in the text.
    terms: Vec<Term>,
    /// Per term, whether the text negates it an odd number of times. A
    /// negation is a `~` or `^` on the term, the term being the antecedent
    /// of a `⊸` or `\` or the right operand of a `/`, or the term being a
    /// formula left of the turnstile. The negations of the terms above it
    /// are not counted until `dualise`, after which the flag says whether
    /// the term was dualised.
    negated: Vec<bool>,
    /// The formulas of the sequent, in the order of the text.
    roots: Vec<TermId>,
    /// How many formulas stand left of the turnstile, once it is passed.
    antecedents: u32,
    /// The names of the atoms, in the order they first occur.
    atoms: Vec<String>,
    /// The atom of every name read so far, keyed by the name in NFC
    /// (Unicode's composed form).
    names: HashMap<Cow<'a, str>, Atom>,
    /// The prefix operators, parentheses and binary connectives whose
    /// right operand is being read, the innermost last.
    pending: Vec<Pending>,
    /// How many parentheses are open.
    open: usize,
    /// How many `!`, `?` and binders wait in `pending`. Each will become a
    /// term, so it counts against the bound as soon as it is read, and a
    /// long run of them is refused before it is reduced.
    owed: u64,
    /// How many `(` and `~` wait in `pending`. They make no term, but more
    /// of them than the bound are refused all the same, so that a run of
    /// them cannot pile up.
    marks: u64,
    /// The most terms the arena may hold: the caller's bound, capped at
    /// what a forest can index.
    most: u64,
    /// The bound on occurrences the caller set, if any.
    limit: Option<u64>,
    /// The order of the calculus the sequent is read for, which decides
    /// what a negation does to a product and to the antecedents.
    order: Order,
    /// Whether to record how every term was written.
    recording: bool,
    /// Whether a name may be quoted (`"alpha"`): the text syntax's, not
    /// the LLTP library's, whose quotes mean something else.
    quotes: bool,
    /// While recording, the terms written as `⊸` or `\`, in ascending
    /// order.
    implications: Vec<TermId>,
    /// The names of the binders whose body is being read, the innermost
    /// last: what an identifier in term position is resolved against.
    scope: Vec<&'a str>,
    /// The symbols, terms and argument lists read so far, interned; empty
    /// until the text is first-order.
    interner: Interner,
    /// Whether the text is first-order so far: whether an atom with
    /// arguments or a binder has been read.
    first_order: bool,
    /// Per atom, its predicate symbol and arguments, once the text is
    /// first-order; empty before, so that a propositional text pays
    /// nothing.
    predicates: Vec<(Symbol, Args)>,
    /// The binders read, each with its variable's name, in the order of
    /// their terms.
    binders: Vec<(TermId, String)>,
}

/// Reads `text` as a sequent for a calculus of `order`. The text is
/// refused past `limit` terms, or past `terms` first-order terms in its
/// atoms ([`Sequent::fo_size`]). Where `written` is given, it is filled
/// with how every occurrence of the sequent's forest was written.
///
/// Every reader calls this function, the only place a parser is made and
/// run. So the parser's loop, and all the loop calls, has one caller and
/// is inlined. A copy of the loop in each reader costs the commutative
/// reader 1.5 % to 7 % more instructions, because a callee the copies
/// share loses its inlining.
fn read(
    text: &str,
    limit: Option<u64>,
    terms: Option<u64>,
    order: Order,
    written: Option<&mut Vec<Written>>,
    quotes: bool,
) -> Result<Sequent, Error> {
    let mut parser = Parser::new(text, limit, order);
    parser.recording = written.is_some();
    parser.quotes = quotes;
    let sequent = parser.sequent(written)?;
    if sequent.fo.atoms.is_empty() {
        return Ok(sequent);
    }
    first_order_within(sequent, terms)
}

/// Returns a first-order `sequent`, or its refusal when its atoms unfold
/// to more than `terms` terms. Text spells out every term it holds, so
/// here the bound limits no more than the text's length does; the parser
/// applies it because every reader does.
#[cold]
#[inline(never)]
fn first_order_within(sequent: Sequent, terms: Option<u64>) -> Result<Sequent, Error> {
    match terms {
        Some(limit) if sequent.fo_size() > limit => Err(Error::Refused(Refusal::Terms {
            terms: sequent.fo_size(),
            limit,
        })),
        _ => Ok(sequent),
    }
}

/// Reads `text` as a sequent of the commutative calculus within `limits`,
/// as [`Sequent::parse_within`] does, and returns it with how every
/// occurrence of its forest was written, by occurrence id.
pub(crate) fn written(text: &str, limits: &Limits) -> Result<(Sequent, Vec<Written>), Error> {
    let mut writing = Vec::new();
    let sequent = read(
        text,
        limits.occurrences,
        limits.terms,
        Order::Commutative,
        Some(&mut writing),
        true,
    )?;
    Ok((sequent, writing))
}

/// Reads `text` as [`Sequent::parse_within`] does, but with no quoted
/// name: the LLTP reader's sequent, whose library writes no such name and
/// whose TPTP syntax gives quotes another meaning.
pub(crate) fn unquoted(text: &str, limits: &Limits) -> Result<Sequent, Error> {
    read(
        text,
        limits.occurrences,
        limits.terms,
        Order::Commutative,
        None,
        false,
    )
}

impl<'a> Parser<'a> {
    /// Returns a parser at the start of `input`, for a sequent of at most
    /// `limit` terms and never more than a forest can index.
    fn new(input: &'a str, limit: Option<u64>, order: Order) -> Self {
        let most = limit.unwrap_or(Forest::MOST).min(Forest::MOST);
        Self {
            input,
            at: 0,
            left: true,
            empty: true,
            terms: Vec::new(),
            negated: Vec::new(),
            roots: Vec::new(),
            antecedents: 0,
            atoms: Vec::new(),
            names: HashMap::default(),
            pending: Vec::new(),
            open: 0,
            owed: 0,
            marks: 0,
            most,
            limit,
            order,
            recording: false,
            quotes: true,
            implications: Vec::new(),
            scope: Vec::new(),
            interner: Interner::new(),
            first_order: false,
            predicates: Vec::new(),
            binders: Vec::new(),
        }
    }

    /// Returns the next character, or `None` at the end of the input.
    fn peek(&self) -> Option<char> {
        self.input[self.at..].chars().next()
    }

    /// Returns the error for the character at byte `at`, or for the end of
    /// the input there, where `expected` could have stood.
    fn unexpected(&self, at: usize, expected: &'static [&'static str]) -> Error {
        Error::from(ParseError::new(self.input, at, expected))
    }

    /// Returns what can stand here where a formula starts: a formula, and
    /// on an empty left side the turnstile too.
    const fn operands(&self) -> &'static [&'static str] {
        if self.empty && self.left {
            &["a formula", "`|-`"]
        } else {
            &["a formula"]
        }
    }

    /// Returns what can follow an operand here: a connective, and then
    /// inside a parenthesis its `)`; outside every parenthesis a comma, and
    /// the turnstile on the left side or the end on the right side.
    const fn operators(&self) -> &'static [&'static str] {
        if self.open > 0 {
            &["a connective", "`)`"]
        } else if self.left {
            &["a connective", "`,`", "`|-`"]
        } else {
            &["a connective", "`,`", "the end"]
        }
    }

    /// Appends a term to the arena and returns its index, or the refusal
    /// when the arena, with the terms still owed, is full.
    fn push(&mut self, term: Term) -> Result<TermId, Error> {
        let index = self.terms.len() as u64;
        if index.saturating_add(self.owed) >= self.most {
            return Err(self.past_bound());
        }
        self.terms.push(term);
        self.negated.push(false);
        Ok(TermId::new(index as u32))
    }

    /// Notes one more negation of a term.
    fn negate(&mut self, term: TermId) {
        self.negated[term.index()] ^= true;
    }

    /// Reads the rest of the identifier that starts at byte `start` and
    /// whose first character has been read, and returns it whole.
    fn identifier(&mut self, start: usize) -> &'a str {
        self.at += continuation_len(&self.input[self.at..]);
        &self.input[start..self.at]
    }

    /// Reads the name that starts at byte `at`, the next character: an
    /// identifier, or a quoted name where quotes are read. Fails with
    /// `expected` where neither starts.
    fn name_at(&mut self, at: usize, expected: &'static [&'static str]) -> Result<&'a str, Error> {
        match self.peek() {
            Some(c) if starts_identifier(c) => {
                self.at += c.len_utf8();
                Ok(self.identifier(at))
            }
            Some('"') if self.quotes => self.quoted(at),
            _ => Err(self.unexpected(at, expected)),
        }
    }

    /// Reads the quoted name whose `"` stands at byte `at`, and returns
    /// the name without its quotes. A keyword is refused, quoted or not:
    /// a printed atom must read back as itself.
    #[cold]
    #[inline(never)]
    fn quoted(&mut self, at: usize) -> Result<&'a str, Error> {
        let (name, end) = crate::name::quoted(self.input, at, |name| {
            KEYWORDS.contains(&name) || RESERVED.contains(&name)
        })?;
        self.at = end;
        Ok(name)
    }

    /// Reads a quoted name where a formula starts, its `"` at byte
    /// `start`: an atom, a predicate with its arguments or the left side
    /// of an equality, as the name unquoted would be.
    #[cold]
    #[inline(never)]
    fn quoted_operand(&mut self, start: usize) -> Result<State, Error> {
        let name = self.quoted(start)?;
        if self.input.as_bytes().get(self.at) == Some(&b'(') {
            self.at += 1;
            let read = self.predicate(name, start)?;
            return self.literal(read);
        }
        if self.equality_follows() {
            let read = self.equality_after(name, start)?;
            return self.literal(read);
        }
        let atom = self.atom(name);
        if self.first_order {
            self.nullary(atom, start)?;
        }
        self.empty = false;
        let id = self.push(Term::Atom(atom))?;
        Ok(State::Operator(id))
    }

    /// Returns the atom of `name`, compared in NFC, and makes a new atom
    /// for a new name, in one map lookup.
    fn atom(&mut self, name: &'a str) -> Atom {
        use std::collections::hash_map::Entry;
        let next = Atom::new(self.atoms.len() as u32);
        match self.names.entry(normalized(name)) {
            Entry::Occupied(known) => *known.get(),
            Entry::Vacant(new) => {
                self.atoms.push(new.key().clone().into_owned());
                new.insert(next);
                next
            }
        }
    }

    /// In a first-order text, gives `atom`, its name read from byte
    /// `start`, its predicate if the atom is new: the nullary symbol of
    /// its name.
    #[cold]
    #[inline(never)]
    fn nullary(&mut self, atom: Atom, start: usize) -> Result<(), Error> {
        if atom.index() < self.predicates.len() {
            return Ok(());
        }
        let key = self.atoms[atom.index()].clone();
        let symbol = self.symbol(&key, 0, true, start..self.at)?;
        let empty = self.interner.list(&[]);
        self.predicates.push((symbol, empty));
        Ok(())
    }

    /// Marks the text as first-order, if it is not yet: every atom read so
    /// far gets its predicate, the nullary symbol of its name.
    #[cold]
    #[inline(never)]
    fn enter_first_order(&mut self, span: std::ops::Range<usize>) -> Result<(), Error> {
        if std::mem::replace(&mut self.first_order, true) || self.atoms.is_empty() {
            return Ok(());
        }
        let empty = self.interner.list(&[]);
        for a in 0..self.atoms.len() {
            let name = std::mem::take(&mut self.atoms[a]);
            let symbol = self.symbol(&name, 0, true, span.clone());
            self.atoms[a] = name;
            self.predicates.push((symbol?, empty));
        }
        Ok(())
    }

    /// Returns the interned symbol `name` of `arity`, a predicate or a
    /// function symbol as `predicate` says. Fails with an error at `span`
    /// when the name is known with another arity or in the other role.
    #[cold]
    #[inline(never)]
    fn symbol(
        &mut self,
        name: &str,
        arity: u32,
        predicate: bool,
        span: std::ops::Range<usize>,
    ) -> Result<Symbol, Error> {
        self.interner
            .symbol(name, arity, predicate)
            .map_err(|fault| {
                let hint = match fault {
                    SymbolFault::Arity { .. } => ARITY,
                    SymbolFault::Role | SymbolFault::Repeated => ROLE,
                };
                ParseError::spanning(self.input, span, &[])
                    .with_hint(hint)
                    .into()
            })
    }

    /// Reads the variables and the dot after a binder's keyword (`x y.`
    /// of `forall x y.`), and opens one binder per variable, the first
    /// outermost.
    #[cold]
    #[inline(never)]
    fn binder(&mut self, universal: bool) -> Result<State, Error> {
        let keyword = self.at;
        // The text turns first-order here: every atom read so far gets its
        // predicate before any variable is in scope.
        self.enter_first_order(keyword..self.at)?;
        let mut names = 0;
        loop {
            self.skip_blank();
            let start = self.at;
            let Some(c) = self.peek() else {
                return Err(self.unexpected(start, &["a variable name"]));
            };
            if c == '.' && names > 0 {
                self.at += 1;
                break;
            }
            let expected: &'static [&'static str] = if names > 0 {
                &["a variable name", "`.`"]
            } else {
                &["a variable name"]
            };
            let name = self.name_at(start, expected)?;
            if KEYWORDS.contains(&name) || RESERVED.contains(&name) {
                let error = ParseError::spanning(self.input, start..self.at, &["a variable name"]);
                return Err(error.with_hint(KEYWORD).into());
            }
            self.scope.push(name);
            names += 1;
        }
        for _ in 0..names {
            self.prefix(Pending::Binder(universal))?;
        }
        Ok(State::Operand)
    }

    /// Skips the whitespace at the current place.
    fn skip_blank(&mut self) {
        let blank = &self.input[self.at..];
        self.at += blank.len() - blank.trim_start().len();
    }

    /// Reads the argument list of the predicate `name`, whose `(` has been
    /// read, up to its `)`, and returns the predicate's atom.
    ///
    /// An identifier before a `(` is a function symbol. Any other
    /// identifier is the variable of the innermost open binder of that
    /// name, or else a constant. Nested applications go on an explicit
    /// stack, so no term uses the caller's stack.
    #[cold]
    #[inline(never)]
    fn predicate(&mut self, name: &'a str, start: usize) -> Result<(Atom, bool), Error> {
        self.enter_first_order(start..self.at)?;
        let (symbol, from, items) = self.application(name, start)?;
        // `f(a) = b`: the application was a term.
        if self.equality_follows() {
            let left = self.applied(&symbol, from, &items)?;
            return self.equality(left);
        }
        let arity = u32::try_from(items.len()).map_err(|_| self.past_bound())?;
        let args = self.interner.list(&items);
        let symbol = self.symbol(&symbol, arity, true, from..self.at)?;
        Ok((self.predicate_atom(symbol, args), false))
    }

    /// Returns the atom of `symbol` applied to `args`, making it where the
    /// text has none of that key.
    fn predicate_atom(&mut self, symbol: Symbol, args: Args) -> Atom {
        let key = self.interner.tables.atom_key(symbol, args);
        match self.names.get(key.as_str()) {
            Some(&atom) => atom,
            None => {
                let atom = Atom::new(self.atoms.len() as u32);
                self.atoms.push(key.clone());
                self.names.insert(Cow::Owned(key), atom);
                self.predicates.push((symbol, args));
                atom
            }
        }
    }

    /// Reads the argument list of `name`, whose `(` has been read, up to its
    /// `)`, and returns the name, where it starts and its arguments, every
    /// inner application made a term. Nested applications go on an explicit
    /// stack, so no term uses the caller's stack.
    fn application(
        &mut self,
        name: &'a str,
        start: usize,
    ) -> Result<(Cow<'a, str>, usize, Vec<FoTermId>), Error> {
        // The applications being read: each one's symbol, where it starts
        // and its arguments so far. The outermost is the first.
        let mut open: Vec<(Cow<'a, str>, usize, Vec<FoTermId>)> =
            vec![(normalized(name), start, Vec::new())];
        loop {
            // One term.
            self.skip_blank();
            let at = self.at;
            let word = self.name_at(at, &["a term"])?;
            let span = at..self.at;
            self.skip_blank();
            if self.peek() == Some('(') {
                self.keyword_term(word, span)?;
                self.at += 1;
                open.push((normalized(word), at, Vec::new()));
                continue;
            }
            let mut id = self.bare_term(word, span)?;
            // The term closes every application whose last argument it is.
            loop {
                let list = &mut open.last_mut().expect("an application is open").2;
                list.push(id);
                self.skip_blank();
                let at = self.at;
                match self.peek() {
                    Some(',') => {
                        self.at += 1;
                        break;
                    }
                    Some(')') => self.at += 1,
                    _ => return Err(self.unexpected(at, &["`,`", "`)`"])),
                }
                let (symbol, from, items) = open.pop().expect("an application was open");
                if open.is_empty() {
                    return Ok((symbol, from, items));
                }
                id = self.applied(&symbol, from, &items)?;
            }
        }
    }

    /// Returns the term of the function symbol `name`, which starts at byte
    /// `from`, applied to `items`, its application read up to here.
    #[cold]
    #[inline(never)]
    fn applied(&mut self, name: &str, from: usize, items: &[FoTermId]) -> Result<FoTermId, Error> {
        let arity = u32::try_from(items.len()).map_err(|_| self.past_bound())?;
        let args = self.interner.list(items);
        let symbol = self.symbol(name, arity, false, from..self.at)?;
        Ok(self.interner.term(FoTerm::App(symbol, args)))
    }

    /// Refuses a keyword read where a term stands, written at `span`.
    fn keyword_term(&self, word: &str, span: std::ops::Range<usize>) -> Result<(), Error> {
        if KEYWORDS.contains(&word) || RESERVED.contains(&word) {
            let error = ParseError::spanning(self.input, span, &["a term"]);
            return Err(error.with_hint(KEYWORD).into());
        }
        Ok(())
    }

    /// Returns the term a word without arguments is, written at `span`:
    /// the variable of the innermost open binder of that name, or else a
    /// constant.
    #[cold]
    #[inline(never)]
    fn bare_term(
        &mut self,
        word: &'a str,
        span: std::ops::Range<usize>,
    ) -> Result<FoTermId, Error> {
        self.keyword_term(word, span.clone())?;
        let word = normalized(word);
        let term = match self.scope.iter().rev().position(|&v| *v == *word) {
            Some(index) => FoTerm::Bound(index as u32),
            None => {
                let symbol = self.symbol(&word, 0, false, span)?;
                FoTerm::App(symbol, self.interner.list(&[]))
            }
        };
        Ok(self.interner.term(term))
    }

    /// Returns whether `=`, `!=` or `≠` follows, skipping white space: the
    /// operand just read is then a term. Every atom asks, so the common
    /// case is a few compares inline: past one space, a byte that starts no
    /// sign and no more white space answers no; `≠`'s second byte is
    /// compared too, since `⊗`, `⅋` and `⊸` share its first.
    #[inline(always)]
    fn equality_follows(&self) -> bool {
        let bytes = self.input.as_bytes();
        let mut at = self.at;
        if bytes.get(at) == Some(&b' ') {
            at += 1;
        }
        match bytes.get(at) {
            Some(b'=' | b'!' | b'\t' | b'\n' | b'\r' | b' ' | 0x0C) => self.equality_sign(at),
            Some(0xE2) if bytes.get(at + 1) == Some(&0x89) => self.equality_sign(at),
            _ => false,
        }
    }

    /// Returns whether an equality's sign follows the white space from
    /// byte `at`.
    #[cold]
    #[inline(never)]
    fn equality_sign(&self, at: usize) -> bool {
        let rest = self.input[at..].trim_start();
        rest.starts_with('=') || rest.starts_with("!=") || rest.starts_with('≠')
    }

    /// Returns the atom `name = t`, `name` the word read at `start` and the
    /// sign next, and whether the sign negates it (`!=`, `≠`).
    #[cold]
    #[inline(never)]
    fn equality_after(&mut self, name: &'a str, start: usize) -> Result<(Atom, bool), Error> {
        self.enter_first_order(start..self.at)?;
        let left = self.bare_term(name, start..self.at)?;
        self.equality(left)
    }

    /// Reads the sign after the term `left` and the term after it, and
    /// returns the atom `left = right` and whether the sign negates it.
    #[cold]
    #[inline(never)]
    fn equality(&mut self, left: FoTermId) -> Result<(Atom, bool), Error> {
        self.skip_blank();
        let sign = self.at;
        let rest = &self.input[self.at..];
        let negated = if rest.starts_with("!=") {
            self.at += 2;
            true
        } else if rest.starts_with('≠') {
            self.at += '≠'.len_utf8();
            true
        } else {
            self.at += 1;
            false
        };
        self.skip_blank();
        let at = self.at;
        let word = self.name_at(at, &["a term"])?;
        let span = at..self.at;
        let right = if self.peek() == Some('(') {
            self.keyword_term(word, span)?;
            self.at += 1;
            let (symbol, from, items) = self.application(word, at)?;
            self.applied(&symbol, from, &items)?
        } else {
            self.bare_term(word, span)?
        };
        let symbol = self.symbol(crate::terms::EQUALS, 2, true, sign..self.at)?;
        let args = self.interner.list(&[left, right]);
        Ok((self.predicate_atom(symbol, args), negated))
    }

    /// Applies to `operand` the pending operators that take it before the
    /// connective `next` does, the innermost first, and returns the term
    /// they make. For `None` it applies every one of them up to the
    /// innermost open parenthesis.
    fn reduce(&mut self, mut operand: TermId, next: Option<Binary>) -> Result<TermId, Error> {
        while let Some(&top) = self.pending.last() {
            let term = match top {
                Pending::Open => break,
                Pending::Dual => {
                    self.negate(operand);
                    self.pending.pop();
                    self.marks -= 1;
                    continue;
                }
                // Each becomes the term `owed` counted it as.
                Pending::Bang => {
                    self.owed -= 1;
                    Term::Bang(operand)
                }
                Pending::Quest => {
                    self.owed -= 1;
                    Term::Quest(operand)
                }
                Pending::Binder(universal) => {
                    // A binder binds loosest: a connective to its right is
                    // inside its scope.
                    if next.is_some() {
                        break;
                    }
                    self.close_binder(universal, operand)
                }
                Pending::Binary(connective, left) => {
                    if next.is_some_and(|next| !connective.takes_before(next)) {
                        break;
                    }
                    match connective {
                        Binary::Tensor => Term::Tensor(left, operand),
                        Binary::Par => Term::Par(left, operand),
                        Binary::With => Term::With(left, operand),
                        Binary::Plus => Term::Plus(left, operand),
                        Binary::Lollipop | Binary::Under => {
                            self.negate(left);
                            if self.recording {
                                // The index the term is pushed at below.
                                self.implications.push(TermId::new(self.terms.len() as u32));
                            }
                            Term::Par(left, operand)
                        }
                        Binary::Over => {
                            self.negate(operand);
                            Term::Par(left, operand)
                        }
                    }
                }
            };
            self.pending.pop();
            operand = self.push(term)?;
        }
        Ok(operand)
    }

    /// Closes the innermost binder over `operand` and returns its term,
    /// recording the variable's name for the term about to be pushed.
    #[cold]
    #[inline(never)]
    fn close_binder(&mut self, universal: bool, operand: TermId) -> Term {
        self.owed -= 1;
        let name = self.scope.pop().expect("a binder has its variable");
        self.binders
            .push((TermId::new(self.terms.len() as u32), name.to_owned()));
        if universal {
            Term::Forall(operand)
        } else {
            Term::Exists(operand)
        }
    }

    /// Completes a formula of the sequent with its last operand, outside
    /// every parenthesis, and negates it on the left side.
    fn root(&mut self, operand: TermId) -> Result<(), Error> {
        let root = self.reduce(operand, None)?;
        if self.left {
            self.negate(root);
        }
        self.roots.push(root);
        Ok(())
    }

    /// Passes the turnstile: what follows is the right side, of which
    /// nothing has been read.
    fn turnstile(&mut self) -> State {
        // Every formula is a term, of which there are fewer than `u32::MAX`.
        self.antecedents = self.roots.len() as u32;
        self.left = false;
        self.empty = true;
        State::Operand
    }

    /// Returns the refusal of a text with more terms than the bound:
    /// [`Refusal::Occurrences`] for the caller's bound, [`Refusal::Index`]
    /// where the bound is what a forest can index. Every term of a text is
    /// an occurrence of its own, so the text is refused at the first term
    /// past the bound.
    fn past_bound(&self) -> Error {
        Error::Refused(match self.limit {
            Some(limit) if limit < Forest::MOST => Refusal::Occurrences {
                occurrences: limit.saturating_add(1),
                limit,
            },
            _ => Refusal::Index {
                what: Space::Occurrence,
                count: Forest::MOST.saturating_add(1),
                most: Forest::MOST,
            },
        })
    }

    /// Notes an operator that stands before its operand, or an open
    /// parenthesis. Two `~` in a row cancel, so a run of them waits as one
    /// at most. A `!`, `?` or binder counts as the term it will become, and
    /// a `(` or `~` as a mark; more of either than the bound is refused.
    fn prefix(&mut self, operator: Pending) -> Result<State, Error> {
        self.empty = false;
        match operator {
            Pending::Dual if matches!(self.pending.last(), Some(Pending::Dual)) => {
                self.pending.pop();
                self.marks -= 1;
                return Ok(State::Operand);
            }
            Pending::Bang | Pending::Quest | Pending::Binder(_) => {
                self.owed += 1;
                if (self.terms.len() as u64).saturating_add(self.owed) > self.most {
                    return Err(self.past_bound());
                }
            }
            Pending::Open | Pending::Dual => {
                self.marks += 1;
                if self.marks > self.most {
                    return Err(self.past_bound());
                }
            }
            Pending::Binary(..) => {}
        }
        self.pending.push(operator);
        Ok(State::Operand)
    }

    /// Reads what a formula starts with: a prefix operator, an open
    /// parenthesis, a constant, an atom or a binder. On an empty left side
    /// the turnstile may stand there, and on an empty right side the end
    /// of the input.
    fn operand(&mut self) -> Result<State, Error> {
        let start = self.at;
        let Some(c) = self.peek() else {
            return if self.empty && !self.left {
                Ok(State::End)
            } else {
                Err(self.unexpected(start, self.operands()))
            };
        };
        self.at += c.len_utf8();
        let term = match c {
            '~' => return self.prefix(Pending::Dual),
            '!' => return self.prefix(Pending::Bang),
            '?' => return self.prefix(Pending::Quest),
            '(' => {
                self.open += 1;
                return self.prefix(Pending::Open);
            }
            '0' => Term::Zero,
            '1' => Term::One,
            '⊥' => Term::Bot,
            '⊤' => Term::Top,
            '∀' => return self.binder(true),
            '∃' => return self.binder(false),
            '⊢' if self.empty && self.left => return Ok(self.turnstile()),
            '|' if self.empty && self.left => {
                // Only `|-` can start a sequent with `|`, so what is wrong
                // is the character after it.
                if self.peek() != Some('-') {
                    return Err(self.unexpected(self.at, &["the `-` of `|-`"]));
                }
                self.at += 1;
                return Ok(self.turnstile());
            }
            _ if starts_identifier(c) => match self.identifier(start) {
                "bot" => Term::Bot,
                "top" => Term::Top,
                // `par` is a connective, and only a formula can stand here.
                "par" => {
                    let error = ParseError::spanning(self.input, start..self.at, self.operands());
                    return Err(error.into());
                }
                "forall" => return self.binder(true),
                "exists" => return self.binder(false),
                name if self.input.as_bytes().get(self.at) == Some(&b'(') => {
                    self.at += 1;
                    let read = self.predicate(name, start)?;
                    return self.literal(read);
                }
                name => {
                    if self.equality_follows() {
                        let read = self.equality_after(name, start)?;
                        return self.literal(read);
                    }
                    let atom = self.atom(name);
                    if self.first_order {
                        self.nullary(atom, start)?;
                    }
                    Term::Atom(atom)
                }
            },
            // After the identifier's guard, so that a name pays nothing.
            '"' if self.quotes => return self.quoted_operand(start),
            _ => return Err(self.unexpected(start, self.operands())),
        };
        self.empty = false;
        let id = self.push(term)?;
        Ok(State::Operator(id))
    }

    /// Pushes the atom of a predicate or an equality just read, as its dual
    /// where the sign negates it (`!=`, `≠`), and returns the state after
    /// it.
    #[cold]
    #[inline(never)]
    fn literal(&mut self, (atom, negated): (Atom, bool)) -> Result<State, Error> {
        self.empty = false;
        let id = self.push(Term::Atom(atom))?;
        if negated {
            self.negate(id);
        }
        Ok(State::Operator(id))
    }

    /// Reads what follows the operand just read: a postfix `^`, a binary
    /// connective, a closing parenthesis, or outside every parenthesis a
    /// comma, the turnstile on the left side and the end of the input on
    /// the right side.
    fn operator(&mut self, operand: TermId) -> Result<State, Error> {
        let start = self.at;
        let outermost = self.open == 0;
        let Some(c) = self.peek() else {
            if self.left || !outermost {
                return Err(self.unexpected(start, self.operators()));
            }
            self.root(operand)?;
            return Ok(State::End);
        };
        self.at += c.len_utf8();
        let connective = match c {
            '^' => {
                self.negate(operand);
                return Ok(State::Operator(operand));
            }
            '*' | '⊗' => Binary::Tensor,
            '⅋' => Binary::Par,
            '&' => Binary::With,
            '+' | '⊕' => Binary::Plus,
            '⊸' => Binary::Lollipop,
            '-' => {
                // Only `-o` starts with `-`, so what is wrong is the
                // character after it.
                if self.peek() == Some('>') {
                    return Err(ParseError::new(self.input, self.at, &["the `o` of `-o`"])
                        .with_hint(ARROW)
                        .into());
                }
                if self.peek() != Some('o') {
                    return Err(self.unexpected(self.at, &["the `o` of `-o`"]));
                }
                self.at += 1;
                Binary::Lollipop
            }
            // The divisions of the Lambek calculus, only in an ordered parse.
            '\\' if self.order != Order::Commutative => Binary::Under,
            '/' if self.order != Order::Commutative => Binary::Over,
            '|' if self.left && outermost && self.peek() == Some('-') => {
                self.at += 1;
                self.root(operand)?;
                return Ok(self.turnstile());
            }
            // Where no turnstile can stand, `|-` is a par `|` before a `-`.
            // The `-` starts no formula, so the error is reported there.
            '|' => Binary::Par,
            '⊢' if self.left && outermost => {
                self.root(operand)?;
                return Ok(self.turnstile());
            }
            ',' if outermost => {
                self.root(operand)?;
                return Ok(State::Operand);
            }
            ')' if !outermost => {
                let inner = self.reduce(operand, None)?;
                // What stopped the reduction is the open parenthesis.
                self.pending.pop();
                self.open -= 1;
                self.marks -= 1;
                return Ok(State::Operator(inner));
            }
            _ if starts_identifier(c) && self.identifier(start) == "par" => Binary::Par,
            _ => return Err(self.unexpected(start, self.operators())),
        };
        let left = self.reduce(operand, Some(connective))?;
        self.pending.push(Pending::Binary(connective, left));
        Ok(State::Operand)
    }

    /// Reads the whole input as a sequent. Where `written` is given, it
    /// records there how every occurrence was written.
    fn sequent(mut self, written: Option<&mut Vec<Written>>) -> Result<Sequent, Error> {
        let mut state = State::Operand;
        loop {
            let blank = &self.input[self.at..];
            self.at += blank.len() - blank.trim_start().len();
            state = match state {
                State::Operand => self.operand()?,
                State::Operator(operand) => self.operator(operand)?,
                State::End => return self.finish(written),
            };
        }
    }

    /// Dualises every term that stands under an odd number of negations,
    /// reversing the operands of a product when `ORDERED`.
    fn dualise<const ORDERED: bool>(&mut self) {
        // A term comes after its subterms, so one pass from the last term
        // passes every negation down to a term before it reaches it.
        for n in (0..self.terms.len()).rev() {
            if self.negated[n] {
                let mut term = self.terms[n].dual();
                if ORDERED {
                    term = match term {
                        Term::Tensor(l, r) => Term::Tensor(r, l),
                        Term::Par(l, r) => Term::Par(r, l),
                        // Only a product's operands follow the order.
                        Term::Atom(_)
                        | Term::DualAtom(_)
                        | Term::One
                        | Term::Bot
                        | Term::Top
                        | Term::Zero
                        | Term::With(..)
                        | Term::Plus(..)
                        | Term::Bang(_)
                        | Term::Quest(_)
                        | Term::Forall(_)
                        | Term::Exists(_) => term,
                    };
                }
                self.terms[n] = term;
                for k in term.subterms() {
                    self.negated[k.index()] ^= true;
                }
            }
        }
    }

    /// Returns how every occurrence of the sequent's forest was written,
    /// by occurrence id. It runs after `dualise`: a term the negations
    /// dualised stands on the input side, and `negated` then says which
    /// terms those are. Before `optimize` every term has one parent, so
    /// the terms in preorder from the roots, in order, are the forest's
    /// occurrences in its numbering.
    fn written(&self) -> Vec<Written> {
        let mut implication = vec![false; self.terms.len()];
        for &term in &self.implications {
            implication[term.index()] = true;
        }
        let mut writing = Vec::with_capacity(self.terms.len());
        let mut stack = Vec::new();
        for &root in &self.roots {
            stack.push(root);
            while let Some(term) = stack.pop() {
                let side = if self.negated[term.index()] {
                    Side::Input
                } else {
                    Side::Output
                };
                writing.push(Written::new(side, implication[term.index()]));
                let (left, right) = self.terms[term.index()].operands();
                stack.extend(right);
                stack.extend(left);
            }
        }
        writing
    }

    /// Applies the negations noted and returns the sequent, optimized.
    /// Where `written` is given, it records there how every occurrence was
    /// written.
    ///
    /// In the cyclic order the dual of a product reverses it, `(A ⊗ B)⊥ =
    /// B⊥ ⅋ A⊥`, and the antecedents `A₁, …, Aₙ ⊢` become `Aₙ⊥, …, A₁⊥`,
    /// the dual of their product.
    fn finish(mut self, written: Option<&mut Vec<Written>>) -> Result<Sequent, Error> {
        if self.order == Order::Commutative {
            self.dualise::<false>();
        } else {
            self.dualise::<true>();
            self.roots[..self.antecedents as usize].reverse();
        }
        if let Some(written) = written {
            *written = self.written();
        }
        let mut fo = self.interner.tables;
        fo.atoms = self.predicates;
        fo.binders = self.binders;
        let mut sequent = Sequent {
            terms: self.terms,
            roots: self.roots,
            atoms: self.atoms,
            antecedents: Some(self.antecedents),
            cuts: vec![],
            fo,
        };
        debug_assert!(sequent.check().is_ok(), "{:?}", sequent.check());
        sequent.optimize();
        Ok(sequent)
    }
}

impl Sequent {
    /// Parses a sequent such as `A, B |- A * B` into its one-sided form,
    /// within `limits`.
    ///
    /// The text is refused at the first term past `limits.occurrences`,
    /// before anything of that size is built. Formulas may nest to any
    /// depth.
    ///
    /// Needs the cargo feature `parse` (on by default).
    ///
    /// # Errors
    ///
    /// - [`Error::Parse`] for text that is no sequent;
    /// - [`Refusal::Occurrences`] past `limits.occurrences`;
    /// - [`Refusal::Index`] for more terms than a forest can index,
    ///   whatever the bound;
    /// - [`Refusal::Terms`] when the atoms' arguments unfold to more than
    ///   `limits.terms` terms.
    ///
    /// # Examples
    ///
    /// ```
    /// use deduxit::{Limits, linear::Sequent};
    ///
    /// let sequent = Sequent::parse_within("A, A -o B |- B", &Limits::default())?;
    /// assert_eq!(sequent.to_string(), "⊢ ~A, A ⊗ ~B, B");
    ///
    /// // The text has five terms, more than this bound allows.
    /// let small = Limits::default().with_occurrences(Some(3));
    /// assert!(Sequent::parse_within("A, A -o B |- B", &small).is_err());
    /// # Ok::<(), deduxit::Error>(())
    /// ```
    pub fn parse_within(text: &str, limits: &Limits) -> Result<Self, Error> {
        read(
            text,
            limits.occurrences,
            limits.terms,
            Order::Commutative,
            None,
            true,
        )
    }

    /// Parses a sequent as [`parse_within`](Self::parse_within) does, for
    /// a calculus that keeps the order `order`.
    ///
    /// In [`Order::Cyclic`]:
    /// - the dual of a product reverses it: `~(A * B)` reads as
    ///   `~B par ~A`;
    /// - the formulas left of the turnstile come in reverse order, each
    ///   negated: `A, B |- C` is `|- ~B, ~A, C`, the cyclic sequent with
    ///   the same proofs as the two-sided one;
    /// - the two divisions of the Lambek calculus are read: `A \ B` as
    ///   `A -o B` (associating to the right) and `B / A` as `B par ~A`
    ///   (to the left), both binding as loosely as `-o`.
    ///
    /// The formulas then stand in the order the cyclic calculus reads,
    /// which is the occurrence forest's. In [`Order::Commutative`] this is
    /// [`parse_within`](Self::parse_within).
    ///
    /// Needs the cargo feature `parse` (on by default).
    ///
    /// # Errors
    ///
    /// Those of [`parse_within`](Self::parse_within).
    ///
    /// # Examples
    ///
    /// ```
    /// use deduxit::{Limits, linear::{Order, Sequent}};
    ///
    /// let cyclic = Sequent::parse_ordered("a * b |- a * b", Order::Cyclic, &Limits::default())?;
    /// assert_eq!(cyclic.to_string(), "⊢ ~b ⅋ ~a, a ⊗ b");
    /// let commutative: Sequent = "a * b |- a * b".parse()?;
    /// assert_eq!(commutative.to_string(), "⊢ ~a ⅋ ~b, a ⊗ b");
    /// # Ok::<(), deduxit::Error>(())
    /// ```
    pub fn parse_ordered(text: &str, order: Order, limits: &Limits) -> Result<Self, Error> {
        read(text, limits.occurrences, limits.terms, order, None, true)
    }
}

/// The hint for a negation in intuitionistic text: what to write instead.
const NEGATION: &str = "intuitionistic linear logic has no negation: write a negated formula \
                        on the other side of |- (A |- B, not |- ~A, B), and ~A par B as A -o B";
/// The hint for a par in intuitionistic text.
const PAR: &str = "intuitionistic linear logic has no par: write ~A par B as A -o B";
/// The hint for a `?` in intuitionistic text.
const QUEST: &str = "intuitionistic linear logic has no ?: write ?~A right of |- as !A left of it";
/// The hint for a bottom in intuitionistic text.
const BOT: &str = "intuitionistic linear logic has no bot: write bot right of |- as 1 left of it";

/// Returns the error, with its hint, for the first symbol of `text` that
/// classical linear logic has and intuitionistic linear logic lacks (`~`,
/// `^`, `⅋`, `par`, `|` as a connective, `?`, `⊥`, `bot`), if one starts
/// before byte `before`; else `None`.
///
/// None of these symbols is intuitionistic syntax wherever it stands, so a
/// scan finds them without the parser's state. The scan must cut the text
/// into tokens where the parser does:
/// - `|-` (the turnstile) and `-o` (the implication) are one token each;
/// - an identifier is read whole from where one starts.
///
/// So `bottom` is an atom, `A -obot` is `-o` and then the constant `bot`,
/// and `A |-obot` is the turnstile and then the atom `obot`. The scan runs
/// over the whole text, not a prefix cut at `before`, so that a token
/// across `before`, such as `|-`, is read as the parser reads it.
pub(crate) fn classical(text: &str, before: usize) -> Option<ParseError> {
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if at >= before {
            return None;
        }
        let mut end = at + c.len_utf8();
        let mut next_is = |d: char| {
            let is = chars.peek().is_some_and(|&(_, next)| next == d);
            if is {
                chars.next();
            }
            is
        };
        let hint = match c {
            '~' | '^' => NEGATION,
            '⅋' => PAR,
            // The turnstile and the implication, each one token.
            '|' if next_is('-') => continue,
            '-' if next_is('o') => continue,
            '|' => PAR,
            '?' => QUEST,
            '⊥' => BOT,
            _ if starts_identifier(c) => {
                while let Some(&(next, d)) = chars.peek() {
                    if !continues_identifier(d) {
                        break;
                    }
                    end = next + d.len_utf8();
                    chars.next();
                }
                match &text[at..end] {
                    "par" => PAR,
                    "bot" => BOT,
                    _ => continue,
                }
            }
            _ => continue,
        };
        return Some(ParseError::spanning(text, at..end, &[]).with_hint(hint));
    }
    None
}

impl std::str::FromStr for Sequent {
    type Err = Error;

    /// Parses a sequent as [`Sequent::parse_within`] does, within the
    /// default [`Limits`].
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse_within(s, &Limits::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sequent of more terms than the arena may hold is refused, and one
    /// that fills it is read.
    #[test]
    fn refuses_more_terms_than_the_arena_holds() {
        let input = "A |- !A * B";
        assert_eq!(
            Parser::new(input, Some(5), Order::Commutative)
                .sequent(None)
                .unwrap()
                .terms()
                .len(),
            5
        );
        assert!(matches!(
            Parser::new(input, Some(4), Order::Commutative).sequent(None),
            Err(Error::Refused(Refusal::Occurrences {
                occurrences: 5,
                limit: 4
            }))
        ));
    }
}
