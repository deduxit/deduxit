// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Walking a formula in the order it is written, to print it in a syntax
//! of your own.
//!
//! [`Sequent::walk`](crate::linear::Sequent::walk) and
//! [`Reading::walk`](crate::linear::Reading::walk) return a [`Walk`]: the
//! stops of a formula as [`Visit`]s, entering each subformula, between
//! its operands, and leaving it. The walk keeps its own stack, so a
//! printer that follows it handles a formula of any depth.

// A new variant must get its own arm in every match, not fall into an
// existing one.
#![deny(clippy::wildcard_enum_match_arm)]

// The crate's own printers follow the same walk with the flags that place
// brackets (`Stop`, `Stops`). A `Notation` is the table of spellings of
// one target: `TEXT` for `Display`, and one per export. Its walks write a
// formula, a sequent one-sided or two-sided under a reading, and a
// sequent of ordinary logic. A new connective is an arm here and a
// spelling in each table, never a printer of its own.

/// The walk over a formula, public and with the printers' flags.
mod walk;

pub(crate) use walk::{Stop, Stops};
pub use walk::{Visit, Walk};

use crate::hash::HashMap;
use crate::linear::occurrences::instances::Framing;
use crate::linear::occurrences::written::{self, Written};
use crate::linear::occurrences::{Forest, IllConnective, Member, OccId, Position, Reading};
use crate::linear::sequents::{Atom, Kind, Node as Linear, NodeId as LinearId, Sequent};
use crate::ordinary::{Formulas, NodeId, Symbols};
use std::borrow::Cow;
use std::fmt::{Result as FmtResult, Write};

/// How a target writes formulas and sequents: the spelling of every
/// connective, unit and the turnstile, and how an atom's name is
/// escaped. Binary connectives are written between spaces, `!` and `?`
/// directly before their operand.
pub(crate) struct Notation {
    /// `⊗`
    pub(crate) tensor: &'static str,
    /// `⅋`
    pub(crate) par: &'static str,
    /// `&`
    pub(crate) with: &'static str,
    /// `⊕`
    pub(crate) plus: &'static str,
    /// `⊸`, which only a two-sided sequent shows.
    pub(crate) lollipop: &'static str,
    /// `\`, the left division, which only a two-sided sequent of the
    /// Lambek calculus shows.
    pub(crate) under: &'static str,
    /// `/`, the right division, which only a two-sided sequent of the
    /// Lambek calculus shows.
    pub(crate) over: &'static str,
    /// `!`
    pub(crate) bang: &'static str,
    /// `?`
    pub(crate) quest: &'static str,
    /// `1`
    pub(crate) one: &'static str,
    /// `⊥`
    pub(crate) bot: &'static str,
    /// `⊤`
    pub(crate) top: &'static str,
    /// `0`
    pub(crate) zero: &'static str,
    /// The mark before a negated atom's name.
    pub(crate) dual_prefix: &'static str,
    /// The mark after a negated atom's name.
    pub(crate) dual: &'static str,
    /// `⊢`
    pub(crate) turnstile: &'static str,
    /// What goes before the turnstile of a two-sided sequent in a proof
    /// tree so that the turnstiles of a unary inference line up; empty
    /// where the target cannot align them.
    pub(crate) align: &'static str,
    /// How an atom's name is written.
    pub(crate) atom: Atoms,
    /// `∀`, with what stands between it and the variable's name.
    pub(crate) forall: &'static str,
    /// `∃`, with what stands between it and the variable's name.
    pub(crate) exists: &'static str,
    /// What stands between a binder's variable and its body: the dot and
    /// a space.
    pub(crate) dot: &'static str,
    /// `□`, necessity, written directly before its operand as `¬` is.
    #[cfg_attr(
        not(feature = "serialize"),
        expect(dead_code, reason = "a calculus given as data writes it")
    )]
    pub(crate) necessary: &'static str,
    /// `◇`, possibility, written directly before its operand.
    #[cfg_attr(
        not(feature = "serialize"),
        expect(dead_code, reason = "a calculus given as data writes it")
    )]
    pub(crate) possible: &'static str,
    /// The connectives and constants of ordinary formulas.
    pub(crate) ordinary: Symbols,
}

/// The spellings `Display` writes: the Unicode symbols, a negated atom as
/// `~a`, a name as it is.
pub(crate) const TEXT: Notation = Notation {
    tensor: "⊗",
    par: "⅋",
    with: "&",
    plus: "⊕",
    lollipop: "⊸",
    under: "\\",
    over: "/",
    bang: "!",
    quest: "?",
    one: "1",
    bot: "⊥",
    top: "⊤",
    zero: "0",
    dual_prefix: "~",
    dual: "",
    turnstile: "⊢",
    align: "",
    atom: Atoms::Plain,
    forall: "∀",
    exists: "∃",
    dot: ". ",
    necessary: "□",
    possible: "◇",
    ordinary: Symbols::UNICODE,
};

/// How a target writes an atom's name.
///
/// It is an enum, not a function pointer, so each writer is compiled for
/// the output it writes into. Through `dyn Write`, one call per character
/// made the Typst export a fifth slower.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Atoms {
    /// As it is.
    Plain,
    /// In LaTeX's math mode.
    #[cfg(feature = "latex")]
    Latex,
    /// In Typst's math mode.
    #[cfg(feature = "typst")]
    Typst,
    /// With its Latin letters as mathematical italic characters.
    #[cfg(feature = "svg")]
    Italic,
}

impl Atoms {
    /// Writes an atom's name into `out`.
    pub(crate) fn write<W: Write + ?Sized>(self, out: &mut W, name: &str) -> FmtResult {
        match self {
            Self::Plain => out.write_str(name),
            #[cfg(feature = "latex")]
            Self::Latex => crate::export::latex::atom(out, name),
            #[cfg(feature = "typst")]
            Self::Typst => crate::export::typst::atom(out, name),
            #[cfg(feature = "svg")]
            Self::Italic => crate::export::svg::italic(out, name),
        }
    }

    /// Writes a symbol the notation has no spelling of, set upright: a
    /// connective of a calculus given as data.
    #[cfg(feature = "serialize")]
    pub(crate) fn upright<W: Write + ?Sized>(self, out: &mut W, text: &str) -> FmtResult {
        match self {
            Self::Plain => out.write_str(text),
            #[cfg(feature = "latex")]
            Self::Latex => crate::export::latex::upright(out, text),
            #[cfg(feature = "typst")]
            Self::Typst => crate::export::typst::upright(out, text),
            #[cfg(feature = "svg")]
            Self::Italic => out.write_str(text),
        }
    }

    /// Writes text raised as a superscript: the marks of a discharged
    /// hypothesis in a tree of natural deduction, `[A]¹`.
    #[cfg(all(
        feature = "serialize",
        any(feature = "latex", feature = "typst", feature = "svg")
    ))]
    pub(crate) fn superscript<W: Write + ?Sized>(self, out: &mut W, text: &str) -> FmtResult {
        match self {
            Self::Plain => text
                .chars()
                .try_for_each(|c| out.write_char(crate::view::superscript(c))),
            #[cfg(feature = "latex")]
            Self::Latex => write!(out, "^{{{text}}}"),
            #[cfg(feature = "typst")]
            Self::Typst => write!(out, "^({text})"),
            #[cfg(feature = "svg")]
            Self::Italic => {
                let (open, close) = crate::export::svg::SUPERSCRIPT;
                write!(out, "{open}{text}{close}")
            }
        }
    }

    /// Returns what opens a function's arguments: in Typst a space keeps
    /// the bracket from reading as a call of the name before it.
    #[cfg(feature = "serialize")]
    pub(crate) const fn call(self) -> &'static str {
        match self {
            Self::Plain => "(",
            #[cfg(feature = "latex")]
            Self::Latex => "(",
            #[cfg(feature = "typst")]
            Self::Typst => " (",
            #[cfg(feature = "svg")]
            Self::Italic => "(",
        }
    }

    /// Returns the mark of a text cut short.
    #[cfg(feature = "serialize")]
    pub(crate) const fn cut(self) -> &'static str {
        match self {
            Self::Plain => "…",
            #[cfg(feature = "latex")]
            Self::Latex => r"\dots",
            #[cfg(feature = "typst")]
            Self::Typst => " dots",
            #[cfg(feature = "svg")]
            Self::Italic => "…",
        }
    }
}

/// The binders a printer's walk is inside of: their variables' names as
/// written, innermost last, and how many binders of each name are open.
///
/// With it, a bound variable is written as its binder's name, and a new
/// binder's name is checked in constant time. It stays empty, and
/// allocates nothing, while the walk meets no binder.
#[derive(Default)]
pub(crate) struct Scope<'a> {
    /// The names, innermost last.
    names: Vec<Cow<'a, str>>,
    /// How many open binders have each name.
    open: HashMap<Cow<'a, str>, u32>,
    /// The sequent's symbol names, filled at the first binder.
    symbols: Option<crate::hash::HashSet<&'a str>>,
    /// The terms of an instance's frame as written, its innermost
    /// binder's first: what the bound variables the names do not reach
    /// stand for. Empty but for an instance.
    frame: Vec<String>,
}

/// What a sequent of a proof with instances is written with: the reading
/// of a two-sided one, the proof's instances, and the marks around every
/// formula.
struct Sides<'r, 'f> {
    /// The reading, of a two-sided sequent.
    reading: Option<&'r Reading<'r>>,
    /// The instances.
    framing: &'f Framing<'f>,
    /// What stands before and after every formula.
    marks: (&'static str, &'static str),
}

/// A string that takes `left` more characters and then refuses, so a
/// term written into it stops at the cap.
struct Capped {
    /// What was written.
    text: String,
    /// How many characters it takes still.
    left: usize,
}

impl Write for Capped {
    fn write_str(&mut self, s: &str) -> FmtResult {
        let n = s.chars().count();
        if n <= self.left {
            self.left -= n;
            self.text.push_str(s);
            return Ok(());
        }
        self.text.extend(s.chars().take(self.left));
        self.left = 0;
        Err(std::fmt::Error)
    }
}

/// A writer that passes everything on to the one it holds. Its own type
/// keeps the walks of an instance apart from those of a propositional
/// print.
struct Apart<'w, W: ?Sized>(&'w mut W);

impl<W: Write + ?Sized> Write for Apart<'_, W> {
    fn write_str(&mut self, s: &str) -> FmtResult {
        self.0.write_str(s)
    }

    fn write_char(&mut self, c: char) -> FmtResult {
        self.0.write_char(c)
    }
}

/// What a bound variable is written as.
enum Bound<'s> {
    /// The name of a binder of the formula.
    Name(&'s str),
    /// A term of an instance's frame, written in the target's markup.
    Term(&'s str),
}

impl<'a> Scope<'a> {
    /// Opens a binder whose variable is called `name`, and returns the
    /// name it is written with.
    ///
    /// That is `name` itself, or `name` with `_` and a number after it
    /// where a symbol of `sequent` or an enclosing binder has the name. So
    /// the text reads back as the formula it writes: `∀x. p(x, x)` with a
    /// constant `x` would not.
    #[cold]
    #[inline(never)]
    fn enter(&mut self, sequent: &'a Sequent, name: &'a str) -> &str {
        let symbols = self
            .symbols
            .get_or_insert_with(|| sequent.fo.symbols.iter().map(|(s, _)| s.as_str()).collect());
        let clashes = |open: &HashMap<Cow<'a, str>, u32>, candidate: &str| {
            symbols.contains(candidate) || open.contains_key(candidate)
        };
        let mut written = Cow::Borrowed(name);
        let mut n = 0u32;
        while clashes(&self.open, &written) {
            n += 1;
            written = Cow::Owned(format!("{name}_{n}"));
        }
        *self.open.entry(written.clone()).or_insert(0) += 1;
        self.names.push(written);
        self.names.last().expect("just pushed")
    }

    /// Closes the innermost binder.
    #[cold]
    #[inline(never)]
    fn exit(&mut self) {
        if let Some(name) = self.names.pop()
            && let Some(count) = self.open.get_mut(&name)
        {
            *count -= 1;
            if *count == 0 {
                self.open.remove(&name);
            }
        }
    }

    /// Returns what the bound variable `index` binders up is written as,
    /// if the scope or the frame reaches it.
    fn name(&self, index: u32) -> Option<Bound<'_>> {
        match self.names.len().checked_sub(index as usize + 1) {
            Some(at) => Some(Bound::Name(self.names[at].as_ref())),
            None => self
                .frame
                .get(index as usize - self.names.len())
                .map(|t| Bound::Term(t)),
        }
    }

    /// Returns the scope of an instance whose frame's terms are written as
    /// `frame`, the innermost binder's first. The names in `taken` (the
    /// eigenvariables') count as open, so no binder of the formula is
    /// written with one of them.
    pub(crate) fn framed(frame: Vec<String>, taken: impl Iterator<Item = &'a str>) -> Self {
        let mut open = HashMap::default();
        for name in taken {
            open.insert(Cow::Borrowed(name), 1);
        }
        Self {
            names: Vec::new(),
            open,
            symbols: None,
            frame,
        }
    }
}

/// Returns whether a formula of `kind` is written in brackets where it
/// stands inside another: a binary one, and a binder, whose scope would
/// otherwise run on to the right.
fn bracketed(kind: Kind) -> bool {
    kind.arity() == 2 || kind.is_binder()
}

/// The place a walk keeps its scope. The scope is made at the first
/// binder and dropped by [`close`] at the walk's end, so a walk without a
/// binder, as every propositional one is, pays no drop.
type Slot<'a> = std::mem::ManuallyDrop<Option<Box<Scope<'a>>>>;

/// Drops the scope of `slot`, if one was made.
#[inline(always)]
fn close(slot: Slot<'_>) {
    if let Some(scope) = std::mem::ManuallyDrop::into_inner(slot) {
        drop(scope);
    }
}

impl Notation {
    /// Writes the atom `atom` of `sequent`: its name, or with `predicates`
    /// its predicate and arguments. A bound variable is written as the
    /// name of its binder in `scope`, or as `#` and its index where the
    /// scope does not reach it (an occurrence written without its binder).
    #[inline(always)]
    pub(crate) fn write_atom<W: Write + ?Sized>(
        &self,
        out: &mut W,
        sequent: &Sequent,
        atom: Atom,
        predicates: bool,
        scope: Option<&Scope<'_>>,
    ) -> FmtResult {
        if predicates {
            self.write_predicate(out, sequent, atom, scope)
        } else {
            self.atom.write(out, sequent.atom_name(atom))
        }
    }

    /// Writes the atom `atom` of a first-order `sequent` as
    /// [`write_atom`](Self::write_atom) does.
    #[cold]
    #[inline(never)]
    fn write_predicate<W: Write + ?Sized>(
        &self,
        out: &mut W,
        sequent: &Sequent,
        atom: Atom,
        scope: Option<&Scope<'_>>,
    ) -> FmtResult {
        let (symbol, args) = sequent.fo.atoms[atom.index()];
        let fo = &sequent.fo;
        let list = fo.list(args);
        let term = |out: &mut W, t| {
            fo.write(
                out,
                t,
                &mut |out, name| self.atom.write(out, name),
                &mut |out, index| match scope.and_then(|scope| scope.name(index)) {
                    Some(Bound::Name(name)) => self.atom.write(out, name),
                    Some(Bound::Term(term)) => out.write_str(term),
                    None => write!(out, "#{index}"),
                },
            )
        };
        // Equality, an image's `=`, is written between its terms.
        if let [left, right] = *list
            && fo.symbols[symbol.index()].0 == crate::terms::EQUALS
        {
            term(out, left)?;
            out.write_str(" = ")?;
            return term(out, right);
        }
        self.atom.write(out, &fo.symbols[symbol.index()].0)?;
        if list.is_empty() {
            return Ok(());
        }
        out.write_char('(')?;
        for (i, &t) in list.iter().enumerate() {
            if i > 0 {
                out.write_str(", ")?;
            }
            term(out, t)?;
        }
        out.write_char(')')
    }

    /// Returns the atom `atom` of `sequent` as the text printer writes it:
    /// its name, or an equality between its terms, `a = b`, where the
    /// name is `=(a, b)`.
    pub(crate) fn atom_text(sequent: &Sequent, atom: Atom) -> String {
        let name = sequent.atom_name(atom);
        if Self::is_equality(sequent, atom) {
            let mut text = String::new();
            if TEXT.write_predicate(&mut text, sequent, atom, None).is_ok() {
                return text;
            }
        }
        name.to_owned()
    }

    /// Writes the dual of the atom `atom` of a first-order `sequent`, after
    /// its prefix: an equality in brackets before a postfix dual,
    /// `(a = b)^⊥`.
    #[cold]
    #[inline(never)]
    fn write_dual_predicate<W: Write + ?Sized>(
        &self,
        out: &mut W,
        sequent: &Sequent,
        atom: Atom,
        scope: Option<&Scope<'_>>,
    ) -> FmtResult {
        let bracket = !self.dual.is_empty() && Self::is_equality(sequent, atom);
        if bracket {
            out.write_char('(')?;
        }
        self.write_predicate(out, sequent, atom, scope)?;
        if bracket {
            out.write_char(')')?;
        }
        out.write_str(self.dual)
    }

    /// Returns whether the atom `atom` of `sequent` is an equality, which
    /// a postfix dual writes in brackets: `(a = b)^⊥`.
    #[cold]
    #[inline(never)]
    fn is_equality(sequent: &Sequent, atom: Atom) -> bool {
        sequent
            .fo
            .atoms
            .get(atom.index())
            .is_some_and(|&(symbol, _)| {
                sequent.fo.symbols[symbol.index()].0 == crate::terms::EQUALS
            })
    }

    /// Opens the binder `term` of `sequent` in `scope` and writes it up to
    /// where its body starts, as `∀x. `. The variable is written by the
    /// name the scope gives it, from its recorded name or `x` where none
    /// is recorded.
    #[cold]
    #[inline(never)]
    fn binder<'a, W: Write + ?Sized>(
        &self,
        out: &mut W,
        sequent: &'a Sequent,
        term: LinearId,
        kind: Kind,
        scope: &mut Option<Box<Scope<'a>>>,
    ) -> FmtResult {
        out.write_str(if kind == Kind::Forall {
            self.forall
        } else {
            self.exists
        })?;
        let scope = scope.get_or_insert_with(Box::default);
        let name = scope.enter(sequent, sequent.binder_name(term).unwrap_or("x"));
        self.atom.write(out, name)?;
        out.write_str(self.dot)
    }

    /// Writes the formula rooted at `id` of `sequent` one-sided. With
    /// `brackets`, a binary formula or a binder is put in brackets.
    pub(crate) fn term<W: Write>(
        &self,
        out: &mut W,
        sequent: &Sequent,
        id: LinearId,
        brackets: bool,
    ) -> FmtResult {
        let mut slot: Slot<'_> = std::mem::ManuallyDrop::new(None);
        let written = self.term_in(out, sequent, id, brackets, &mut slot);
        close(slot);
        written
    }

    /// Writes the formula of the instance `member` of a proof's `framing`
    /// as [`term`](Self::term) writes an occurrence's, or under a reading
    /// as [`ill`](Self::ill) does.
    ///
    /// A bound variable that no binder of the formula binds is written as
    /// the term of its frame. With `cap`, each such term is cut after
    /// `cap` characters with `…`: a term of shared subterms can be
    /// exponentially longer than the proof that names it.
    #[cold]
    #[inline(never)]
    pub(crate) fn instance<W: Write>(
        &self,
        out: &mut W,
        forest: &Forest,
        reading: Option<&Reading>,
        framing: &Framing<'_>,
        member: Member,
        cap: Option<usize>,
    ) -> FmtResult {
        let (o, mut slot) = self.framed_scope(framing, member, cap)?;
        // A writer of its own type, so the walks of a propositional print
        // stay one instantiation, with the iterator inside.
        let mut out = Apart(out);
        let written = match reading {
            Some(reading) => self.ill_in(&mut out, reading, o, false, &mut slot),
            None => self.term_in(&mut out, forest.sequent(), forest.node(o), false, &mut slot),
        };
        close(slot);
        written
    }

    /// Writes the formula of the instance `member` of a proof's `framing`
    /// as its author wrote it, as [`written`](Self::written) writes an
    /// occurrence. A bound variable that no binder of the formula binds is
    /// written as the term of its frame.
    #[cold]
    #[inline(never)]
    fn written_instance<W: Write>(
        &self,
        out: &mut W,
        forest: &Forest,
        writing: &[Written],
        framing: &Framing<'_>,
        member: Member,
        negated: bool,
    ) -> FmtResult {
        let (o, mut slot) = self.framed_scope(framing, member, None)?;
        let written = self.written_in(&mut Apart(out), forest, writing, o, negated, &mut slot);
        close(slot);
        written
    }

    /// Returns the occurrence the instance `member` of `framing` stands
    /// for, and the scope it is written in. The scope holds the frame's
    /// terms, each cut after `cap` characters with `…` where `cap` is
    /// given, and the eigenvariables' names as open.
    fn framed_scope<'f>(
        &self,
        framing: &'f Framing<'_>,
        member: Member,
        cap: Option<usize>,
    ) -> Result<(OccId, Slot<'f>), std::fmt::Error> {
        let (o, frame) = framing
            .table
            .instance(member)
            .expect("a member of the proof's table");
        let frame = framing
            .table
            .frame_terms(frame)
            .into_iter()
            .map(|t| {
                let mut text = Capped {
                    text: String::new(),
                    left: cap.unwrap_or(usize::MAX),
                };
                match framing.write_term(&mut text, t, &mut |out, name| self.atom.write(out, name))
                {
                    Ok(()) => Ok(text.text),
                    // Past the cap: what was written, and `…`.
                    Err(_) if text.left == 0 => Ok(text.text + "…"),
                    Err(e) => Err(e),
                }
            })
            .collect::<Result<Vec<String>, _>>()?;
        let scope = Scope::framed(frame, framing.names());
        Ok((o, std::mem::ManuallyDrop::new(Some(Box::new(scope)))))
    }

    /// Writes the formula as [`term`](Self::term) does, its scope in
    /// `scope`.
    #[inline(always)]
    fn term_in<'a, W: Write>(
        &self,
        out: &mut W,
        sequent: &'a Sequent,
        id: LinearId,
        brackets: bool,
        scope: &mut Option<Box<Scope<'a>>>,
    ) -> FmtResult {
        use Linear::*;
        debug_assert!(id.index() < sequent.terms.len());
        let predicates = !sequent.fo.atoms.is_empty();
        for visit in Stops::new(id, brackets, |k| sequent.node(k).operand_pair()) {
            match visit {
                Stop::Enter(k, nested) => {
                    let term = sequent.node(k);
                    debug_assert!(term.operands().all(|sub| sub < k));
                    match term {
                        Atom(a) => {
                            self.write_atom(out, sequent, a, predicates, scope.as_deref())?
                        }
                        DualAtom(a) => {
                            if !self.dual_prefix.is_empty() {
                                out.write_str(self.dual_prefix)?;
                            }
                            if predicates {
                                self.write_dual_predicate(out, sequent, a, scope.as_deref())?;
                            } else {
                                self.atom.write(out, sequent.atom_name(a))?;
                                out.write_str(self.dual)?;
                            }
                        }
                        One => out.write_str(self.one)?,
                        Bot => out.write_str(self.bot)?,
                        Top => out.write_str(self.top)?,
                        Zero => out.write_str(self.zero)?,
                        Tensor(..) | Par(..) | With(..) | Plus(..) if nested => {
                            out.write_char('(')?;
                        }
                        Tensor(..) | Par(..) | With(..) | Plus(..) => {}
                        Bang(_) => out.write_str(self.bang)?,
                        Quest(_) => out.write_str(self.quest)?,
                        Forall(_) | Exists(_) => {
                            if nested {
                                out.write_char('(')?;
                            }
                            self.binder(out, sequent, k, term.kind(), scope)?;
                        }
                    }
                }
                Stop::Between(k) => {
                    out.write_char(' ')?;
                    out.write_str(match sequent.node(k) {
                        Tensor(..) => self.tensor,
                        Par(..) => self.par,
                        With(..) => self.with,
                        Atom(_) | DualAtom(_) | One | Bot | Top | Zero | Plus(..) | Bang(_)
                        | Quest(_) | Forall(_) | Exists(_) => self.plus,
                    })?;
                    out.write_char(' ')?;
                }
                Stop::Exit(k, nested) => {
                    let kind = sequent.node(k).kind();
                    if kind.is_binder()
                        && let Some(scope) = scope
                    {
                        scope.exit();
                    }
                    if nested && bracketed(kind) {
                        out.write_char(')')?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Writes the intuitionistic formula at `o` as the reading reads it
    /// (`⊸`, `1` for `⊥`, `⊤` for an input `0`, and so on). With
    /// `brackets`, a binary formula or a binder is put in brackets.
    pub(crate) fn ill<W: Write>(
        &self,
        out: &mut W,
        reading: &Reading,
        o: OccId,
        brackets: bool,
    ) -> FmtResult {
        let mut slot: Slot<'_> = std::mem::ManuallyDrop::new(None);
        let written = self.ill_in(out, reading, o, brackets, &mut slot);
        close(slot);
        written
    }

    /// Writes the intuitionistic formula as [`ill`](Self::ill) does, its
    /// scope in `scope`.
    #[inline(always)]
    fn ill_in<'a, W: Write>(
        &self,
        out: &mut W,
        reading: &'a Reading,
        o: OccId,
        brackets: bool,
        scope: &mut Option<Box<Scope<'a>>>,
    ) -> FmtResult {
        use IllConnective as C;
        let forest = reading.forest();
        let sequent = forest.sequent();
        let predicates = !sequent.fo.atoms.is_empty();
        for visit in Stops::new(o, brackets, |o| reading.operands(o)) {
            match visit {
                Stop::Enter(o, nested) => match reading.connective(o) {
                    C::Atom => {
                        let atom = forest.atom(o).expect("a literal has an atom");
                        self.write_atom(out, sequent, atom, predicates, scope.as_deref())?;
                    }
                    C::One => out.write_str(self.one)?,
                    C::Top => out.write_str(self.top)?,
                    C::Zero => out.write_str(self.zero)?,
                    C::Tensor | C::With | C::Plus | C::Lollipop | C::Under | C::Over if nested => {
                        out.write_char('(')?;
                    }
                    C::Tensor | C::With | C::Plus | C::Lollipop | C::Under | C::Over => {}
                    C::Bang => out.write_str(self.bang)?,
                    connective @ (C::Forall | C::Exists) => {
                        if nested {
                            out.write_char('(')?;
                        }
                        let kind = if connective == C::Forall {
                            Kind::Forall
                        } else {
                            Kind::Exists
                        };
                        self.binder(out, sequent, forest.node(o), kind, scope)?;
                    }
                },
                Stop::Between(o) => {
                    out.write_char(' ')?;
                    out.write_str(match reading.connective(o) {
                        C::Tensor => self.tensor,
                        C::Lollipop => self.lollipop,
                        C::Under => self.under,
                        C::Over => self.over,
                        C::With => self.with,
                        C::Atom
                        | C::One
                        | C::Top
                        | C::Zero
                        | C::Bang
                        | C::Plus
                        | C::Forall
                        | C::Exists => self.plus,
                    })?;
                    out.write_char(' ')?;
                }
                Stop::Exit(o, nested) => {
                    let kind = forest.kind(o);
                    if kind.is_binder()
                        && let Some(scope) = scope
                    {
                        scope.exit();
                    }
                    if nested && bracketed(kind) {
                        out.write_char(')')?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Writes the formula at `o` as its author wrote it (`writing`).
    ///
    /// - Each connective is written for the side it stands on, and `⊸`
    ///   where an implication was written.
    /// - A negation stands before every subformula written with one, and
    ///   before `o` itself where `negated` says.
    /// - A binary formula is in brackets when it is negated or inside
    ///   another, and so is a binder. Where the negation follows its
    ///   operand, a negated `!` or `?` is too.
    pub(crate) fn written<W: Write>(
        &self,
        out: &mut W,
        forest: &Forest,
        writing: &[Written],
        o: OccId,
        negated: bool,
    ) -> FmtResult {
        let mut slot: Slot<'_> = std::mem::ManuallyDrop::new(None);
        let written = self.written_in(out, forest, writing, o, negated, &mut slot);
        close(slot);
        written
    }

    /// Writes the formula as [`written`](Self::written) does, its scope
    /// in `scope`.
    #[inline(always)]
    fn written_in<'a, W: Write>(
        &self,
        out: &mut W,
        forest: &'a Forest,
        writing: &[Written],
        o: OccId,
        negated: bool,
        scope: &mut Option<Box<Scope<'a>>>,
    ) -> FmtResult {
        let top = o;
        let negation = |k: OccId| {
            if k == top {
                negated
            } else {
                written::negated(forest, writing, k)
            }
        };
        // The connective as written: on the input side the dual of the
        // one-sided one.
        let core = |k: OccId| match writing[k.index()].side() {
            Position::Output => forest.kind(k),
            Position::Input => forest.kind(k).dual(),
        };
        // Where the negation follows its operand, a prefix operator under
        // it needs brackets to stay under it.
        let postfix = !self.dual.is_empty();
        let operands = |k: OccId| (forest.left(k), forest.right(k));
        let sequent = forest.sequent();
        let predicates = !sequent.fo.atoms.is_empty();
        for visit in Stops::new(o, false, operands) {
            match visit {
                Stop::Enter(k, nested) => {
                    let negated = negation(k);
                    if negated {
                        out.write_str(self.dual_prefix)?;
                    }
                    match core(k) {
                        Kind::Atom => {
                            let atom = forest.atom(k).expect("a literal has an atom");
                            self.write_atom(out, sequent, atom, predicates, scope.as_deref())?;
                        }
                        Kind::DualAtom => {
                            let atom = forest.atom(k).expect("a literal has an atom");
                            out.write_str(self.dual_prefix)?;
                            self.write_atom(out, sequent, atom, predicates, scope.as_deref())?;
                            out.write_str(self.dual)?;
                        }
                        Kind::One => out.write_str(self.one)?,
                        Kind::Bot => out.write_str(self.bot)?,
                        Kind::Top => out.write_str(self.top)?,
                        Kind::Zero => out.write_str(self.zero)?,
                        Kind::Tensor | Kind::Par | Kind::With | Kind::Plus => {
                            if nested || negated {
                                out.write_char('(')?;
                            }
                        }
                        kind @ (Kind::Bang | Kind::Quest) => {
                            if negated && postfix {
                                out.write_char('(')?;
                            }
                            out.write_str(if kind == Kind::Bang {
                                self.bang
                            } else {
                                self.quest
                            })?;
                        }
                        kind @ (Kind::Forall | Kind::Exists) => {
                            if nested || negated {
                                out.write_char('(')?;
                            }
                            self.binder(out, sequent, forest.node(k), kind, scope)?;
                        }
                    }
                    if negated && forest.kind(k).arity() == 0 {
                        out.write_str(self.dual)?;
                    }
                }
                Stop::Between(k) => {
                    out.write_char(' ')?;
                    out.write_str(if writing[k.index()].is_implication() {
                        self.lollipop
                    } else {
                        match core(k) {
                            Kind::Tensor => self.tensor,
                            Kind::Par => self.par,
                            Kind::With => self.with,
                            Kind::Plus
                            | Kind::Atom
                            | Kind::DualAtom
                            | Kind::One
                            | Kind::Bot
                            | Kind::Top
                            | Kind::Zero
                            | Kind::Bang
                            | Kind::Quest
                            | Kind::Forall
                            | Kind::Exists => self.plus,
                        }
                    })?;
                    out.write_char(' ')?;
                }
                Stop::Exit(k, nested) => {
                    let negated = negation(k);
                    let kind = forest.kind(k);
                    if kind.is_binder()
                        && let Some(scope) = scope
                    {
                        scope.exit();
                    }
                    let arity = kind.arity();
                    if (bracketed(kind) && (nested || negated))
                        || (arity == 1 && !kind.is_binder() && negated && postfix)
                    {
                        out.write_char(')')?;
                    }
                    if negated {
                        out.write_str(self.dual)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Writes a classical sequent two-sided, `left ⊢ right`.
    ///
    /// - Each formula is a member as its author wrote it, with or without
    ///   a negation before it ([`written`](Self::written)).
    /// - A member past the forest is an instance of the proof's `framing`.
    /// - With `aligned`, the turnstile is lined up as
    ///   [`sequent`](Self::sequent) does.
    /// - With `marks`, every formula stands between `'\u{2}'` and
    ///   `'\u{3}'`.
    #[expect(
        clippy::too_many_arguments,
        reason = "the sides, the instances and the two switches are what every target passes"
    )]
    pub(crate) fn classical<W: Write>(
        &self,
        out: &mut W,
        forest: &Forest,
        writing: &[Written],
        framing: Option<&Framing<'_>>,
        left: impl Iterator<Item = (Member, bool)>,
        right: impl Iterator<Item = (Member, bool)>,
        aligned: bool,
        marks: bool,
    ) -> FmtResult {
        let (open, close) = if marks { ("\u{2}", "\u{3}") } else { ("", "") };
        let formula = |out: &mut W, m: Member, negated: bool| {
            out.write_str(open)?;
            match framing {
                Some(framing) if m.index() >= forest.len() => {
                    self.written_instance(out, forest, writing, framing, m, negated)?;
                }
                _ => self.written(out, forest, writing, m.occ(), negated)?,
            }
            out.write_str(close)
        };
        let mut any = false;
        for (m, negated) in left {
            if any {
                out.write_str(", ")?;
            }
            formula(out, m, negated)?;
            any = true;
        }
        if any {
            out.write_char(' ')?;
        }
        if aligned {
            out.write_str(self.align)?;
        }
        out.write_str(self.turnstile)?;
        for (i, (m, negated)) in right.enumerate() {
            out.write_str(if i == 0 { " " } else { ", " })?;
            formula(out, m, negated)?;
        }
        Ok(())
    }

    /// Writes a sequent one-sided: the turnstile, then its root formulas,
    /// separated by commas.
    pub(crate) fn one_sided<W: Write>(&self, out: &mut W, sequent: &Sequent) -> FmtResult {
        out.write_str(self.turnstile)?;
        for (i, &id) in sequent.roots().iter().enumerate() {
            out.write_str(if i == 0 { " " } else { ", " })?;
            self.term(out, sequent, id, false)?;
        }
        Ok(())
    }

    /// Writes a sequent of a derivation, its occurrences in ascending order.
    ///
    /// - Without a reading it is one-sided. Under a reading it is
    ///   two-sided: the hypotheses, in the order the reading writes them,
    ///   then the turnstile and the goal.
    /// - With `aligned`, the turnstile lines up with those above and below.
    /// - With `marks`, every formula stands between the two characters
    ///   `'\u{2}'` and `'\u{3}'`.
    /// - A member past the forest is an instance of the proof's `framing`.
    #[expect(
        clippy::too_many_arguments,
        reason = "the sides, the instances and the two switches are what every target passes"
    )]
    pub(crate) fn sequent<W: Write>(
        &self,
        out: &mut W,
        forest: &Forest,
        reading: Option<&Reading>,
        framing: Option<&Framing<'_>>,
        sequent: &[Member],
        aligned: bool,
        marks: bool,
    ) -> FmtResult {
        let (open, close) = if marks { ("\u{2}", "\u{3}") } else { ("", "") };
        if let Some(framing) = framing {
            let sides = Sides {
                reading,
                framing,
                marks: (open, close),
            };
            return self.framed(out, forest, &sides, sequent, aligned);
        }
        let Some(reading) = reading else {
            out.write_str(self.turnstile)?;
            for (i, o) in sequent.iter().map(|m| m.occ()).enumerate() {
                out.write_str(if i == 0 { " " } else { ", " })?;
                out.write_str(open)?;
                self.term(out, forest.sequent(), forest.node(o), false)?;
                out.write_str(close)?;
            }
            return Ok(());
        };
        let output = |o: OccId| reading.position(o) == Position::Output;
        let goal = sequent.iter().map(|m| m.occ()).rfind(|&o| output(o));
        let hypotheses = reading
            .written(sequent)
            .map(|p| sequent[p].occ())
            .filter(|&o| !output(o));
        self.two_sided(out, reading, hypotheses, goal, aligned, (open, close))
    }

    /// Writes a sequent of a derivation as [`sequent`](Self::sequent) does,
    /// its members past the forest instances of `sides.framing`. It is out
    /// of line, so a sequent of occurrences alone pays nothing for it.
    #[cold]
    #[inline(never)]
    fn framed<W: Write>(
        &self,
        out: &mut W,
        forest: &Forest,
        sides: &Sides<'_, '_>,
        sequent: &[Member],
        aligned: bool,
    ) -> FmtResult {
        let (open, close) = sides.marks;
        let framing = sides.framing;
        let Some(reading) = sides.reading else {
            out.write_str(self.turnstile)?;
            for (i, &m) in sequent.iter().enumerate() {
                out.write_str(if i == 0 { " " } else { ", " })?;
                out.write_str(open)?;
                self.member(out, forest, None, framing, m)?;
                out.write_str(close)?;
            }
            return Ok(());
        };
        let occ = |m: Member| framing.occurrence(m);
        let output = |m: Member| reading.position(occ(m)) == Position::Output;
        let goal = sequent.iter().copied().rfind(|&m| output(m));
        let mut any = false;
        for m in reading
            .written_by(sequent, occ)
            .map(|p| sequent[p])
            .filter(|&m| !output(m))
        {
            if any {
                out.write_str(", ")?;
            }
            out.write_str(open)?;
            self.member(out, forest, Some(reading), framing, m)?;
            out.write_str(close)?;
            any = true;
        }
        if any {
            out.write_char(' ')?;
        }
        if aligned {
            out.write_str(self.align)?;
        }
        out.write_str(self.turnstile)?;
        if let Some(goal) = goal {
            out.write_char(' ')?;
            out.write_str(open)?;
            self.member(out, forest, Some(reading), framing, goal)?;
            out.write_str(close)?;
        }
        Ok(())
    }

    /// Writes the member `m` of a proof with instances: an occurrence as
    /// [`term`](Self::term) or [`ill`](Self::ill) writes it, an instance as
    /// [`instance`](Self::instance) does.
    fn member<W: Write>(
        &self,
        out: &mut W,
        forest: &Forest,
        reading: Option<&Reading>,
        framing: &Framing<'_>,
        m: Member,
    ) -> FmtResult {
        if m.index() >= forest.len() {
            return self.instance(out, forest, reading, framing, m, None);
        }
        match reading {
            Some(reading) => self.ill(out, reading, m.occ(), false),
            None => self.term(out, forest.sequent(), forest.node(m.occ()), false),
        }
    }

    /// Writes the sequent a reading reads two-sided: its hypotheses in the
    /// order written, `⊢` and its goal.
    pub(crate) fn reading<W: Write>(&self, out: &mut W, reading: &Reading) -> FmtResult {
        let goal = Some(reading.goal());
        self.two_sided(out, reading, reading.hypotheses(), goal, false, ("", ""))
    }

    /// Writes `hypotheses ⊢ goal` under a reading, the turnstile lined up
    /// where `aligned`, every formula between the `marks`.
    fn two_sided<W: Write>(
        &self,
        out: &mut W,
        reading: &Reading,
        hypotheses: impl Iterator<Item = OccId>,
        goal: Option<OccId>,
        aligned: bool,
        marks: (&str, &str),
    ) -> FmtResult {
        let (open, close) = marks;
        let mut any = false;
        for o in hypotheses {
            if any {
                out.write_str(", ")?;
            }
            out.write_str(open)?;
            self.ill(out, reading, o, false)?;
            out.write_str(close)?;
            any = true;
        }
        if any {
            out.write_char(' ')?;
        }
        if aligned {
            out.write_str(self.align)?;
        }
        out.write_str(self.turnstile)?;
        if let Some(goal) = goal {
            out.write_char(' ')?;
            out.write_str(open)?;
            self.ill(out, reading, goal, false)?;
            out.write_str(close)?;
        }
        Ok(())
    }

    /// Writes a sequent of ordinary formulas two-sided, `left ⊢ right`, in
    /// the order given. With `aligned`, the turnstile is lined up as
    /// [`sequent`](Self::sequent) does. With `marks`, every formula stands
    /// between `'\u{2}'` and `'\u{3}'`.
    pub(crate) fn ordinary<W: Write>(
        &self,
        out: &mut W,
        formulas: &Formulas,
        sides: (&[NodeId], &[NodeId]),
        aligned: bool,
        marks: bool,
    ) -> FmtResult {
        let (open, close) = if marks { ("\u{2}", "\u{3}") } else { ("", "") };
        let formula = |out: &mut W, id: NodeId| {
            out.write_str(open)?;
            formulas.write(
                out,
                id,
                false,
                &self.ordinary,
                |o, a| self.atom.write(o, formulas.atom_name(a)),
                |o, name| self.atom.write(o, name),
            )?;
            out.write_str(close)
        };
        let (left, right) = sides;
        for (i, &id) in left.iter().enumerate() {
            if i > 0 {
                out.write_str(", ")?;
            }
            formula(out, id)?;
        }
        if !left.is_empty() {
            out.write_char(' ')?;
        }
        if aligned {
            out.write_str(self.align)?;
        }
        out.write_str(self.turnstile)?;
        for (i, &id) in right.iter().enumerate() {
            out.write_str(if i == 0 { " " } else { ", " })?;
            formula(out, id)?;
        }
        Ok(())
    }
}
