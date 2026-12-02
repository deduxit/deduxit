// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The certificates for deduxit's own Rocq library.
//!
//! A certificate is a lemma that states the sequent over the library's
//! calculus. Its proof applies the library's soundness theorem to the
//! derivation written as a proof term, and the library's checker accepts
//! that term by computation.
//!
//! A one-sided derivation becomes a term of the library's `proof`, the
//! dyadic calculus its checker runs: a sequent there has its linear
//! formulas and, apart, an unrestricted zone of `?` formulas. Every rule
//! is its constructor, except the exponentials:
//! - a `Quest` moves a `?` formula into the zone where it first appears:
//!   at the root, as a subformula of the rule below, or as a cut formula
//!   or its dual in a cut's premise;
//! - a dereliction is then a `Copy` from the zone;
//! - a contraction, the weakening of a `?` formula and the affine
//!   weakening of one write nothing, since the zone holds the formula
//!   already;
//! - a promotion finds its `?` context in the zone, as the checker's
//!   `Bang` requires.
//!
//! A two-sided derivation becomes a term of the library's `iproof`, one
//! constructor per two-sided rule. The context of a `⊤` on the right and
//! of a `0` on the left is written out.
//!
//! The library names its calculi without cut. A derivation with a cut
//! states its calculus as a record literal with `cut := true`, proved by
//! the general one-sided theorem or by the two-sided one.
//!
//! Atoms are Rocq strings, which take any name, so no atom is renamed.
//!
//! A derivation of a sequent with a quantifier is written for the
//! library's first-order development, with the same terms over
//! first-order formulas:
//! - a predicate has its arguments as terms;
//! - a bound variable is a de Bruijn index (`bound i`);
//! - an eigenvariable is written by its number;
//! - every instance has the terms of its frame put in for its loose
//!   bound variables;
//! - a `∀` step names its body and its eigenvariable, an `∃` step its
//!   body and its witness.

use super::library::{self, string};
use super::shared::Shared;
use super::{
    DEDUXIT_FIRST_ORDER_PRELUDE, DEDUXIT_FIRST_ORDER_REFUTATION_PRELUDE,
    DEDUXIT_FIRST_ORDER_TWO_SIDED_PRELUDE, DEDUXIT_PRELUDE, DEDUXIT_REFUTATION_PRELUDE,
    DEDUXIT_TWO_SIDED_PRELUDE, Options, Unsupported,
};
use crate::Error;
use crate::export::Form;
use crate::export::notation::{Step, flush, walk};
use crate::hash::HashMap;
use crate::linear::occurrences::instances::Framing;
use crate::linear::occurrences::{Forest, FrameId, Member, OccId, Position, Reading, Sign};
use crate::linear::proofs::{Derivation, Rule};
use crate::linear::search::{Classical, Disproof, OneSidedSymbol, Refutation, UnbalancedSymbol};
use crate::linear::sequents::{Atom, Node};
use crate::notation::{Stop, Stops};
use crate::terms::{Args, FoTerm, FoTermId, Symbol};
use crate::view::InfId;
use std::fmt::Write;

/// The optional rules of the one-sided calculus a certificate states, and
/// the weakening and the cut of the two-sided one.
#[derive(Clone, Copy, Debug)]
pub(super) struct Calculus {
    /// Binary Mix.
    pub(super) mix: bool,
    /// The weakening of any formula.
    pub(super) weakening: bool,
    /// The cut rule.
    pub(super) cut: bool,
}

/// Returns the library's one-sided calculus with these optional rules as
/// a record literal, which a reader checks against `Calculus.v` alone.
fn literal(mix: bool, weakening: bool, cut: bool) -> String {
    format!("{{| mix := {mix}; weakening := {weakening}; cut := {cut} |}}")
}

/// Returns the record literal of [`literal`] with its fields named by
/// their module, as the first-order development, which does not import
/// `Calculus`, writes it.
fn qualified(mix: bool, weakening: bool, cut: bool) -> String {
    format!(
        "{{| Calculus.mix := {mix}; Calculus.weakening := {weakening}; Calculus.cut := {cut} |}}"
    )
}

/// Writes the certificate of a derivation for deduxit's library, one
/// inference at a time, asking `stop` after each; an open goal or a
/// compact run is refused before anything is written.
pub(super) fn write(
    derivation: &Derivation,
    options: &Options,
    calculus: Calculus,
    out: &mut impl Write,
    mut stop: impl FnMut() -> bool,
) -> Result<(), Error> {
    for inference in derivation.inferences() {
        if inference.times > 1 {
            return Err(Unsupported::Compact.into());
        }
        if inference.rule.rule == Rule::Open {
            return Err(Unsupported::Open.into());
        }
    }
    let mut term = Writer::new(derivation);
    let reading = derivation.reading();
    // The first-order development names the propositional calculi's
    // optional rules by their modules.
    let first_order = term.fo.is_some();
    let (atom, ill_module) = if first_order {
        ("symbol", "Intuitionistic.")
    } else {
        ("atom", "")
    };
    if options.form == Form::Standalone {
        let own = match (reading, first_order) {
            (Some(_), false) => DEDUXIT_TWO_SIDED_PRELUDE,
            (None, false) => DEDUXIT_PRELUDE,
            (Some(_), true) => DEDUXIT_FIRST_ORDER_TWO_SIDED_PRELUDE,
            (None, true) => DEDUXIT_FIRST_ORDER_PRELUDE,
        };
        let prelude = options.prelude.as_deref().unwrap_or(own);
        write!(out, "{}\n\n", prelude.trim_end())?;
    }
    let root = derivation.inference(derivation.root());
    write!(term.out, "Lemma {} : ", options.lemma)?;
    let theorem = if let Some(reading) = reading {
        // The library names the calculi without cut; one with cut is a
        // record literal.
        let rules = match (calculus.weakening, calculus.cut) {
            (true, false) => format!("{ill_module}affine"),
            (false, false) => format!("{ill_module}intuitionistic"),
            (weakening, true) => {
                format!("{{| {ill_module}iweakening := {weakening}; {ill_module}icut := true |}}")
            }
        };
        write!(term.out, "ill ({atom} := string) {rules} [")?;
        // The root's members are the sequent's occurrences.
        let hypotheses = root
            .sequent
            .iter()
            .map(|m| m.occ())
            .filter(|&o| reading.position(o) == Position::Input);
        for (i, o) in hypotheses.enumerate() {
            if i > 0 {
                term.out.push_str("; ");
            }
            term.iformula((o, None), 0, false);
        }
        term.out.push_str("] ");
        let goal = goal(derivation, reading, &root.sequent);
        term.iformula(term.parts(goal), 0, true);
        format!("soundness_ill String.eqb String.eqb_spec {rules}")
    } else {
        let Calculus {
            mix,
            weakening,
            cut,
        } = calculus;
        let record = if first_order { qualified } else { literal };
        let (rules, theorem) = match (mix, weakening, cut) {
            (false, false, false) if first_order => {
                ("Calculus.classical".to_owned(), "soundness_classical")
            }
            (false, false, false) => ("classical".to_owned(), "soundness_classical"),
            (true, false, false) => (record(mix, weakening, cut), "soundness_mix"),
            (false, true, false) => (record(mix, weakening, cut), "soundness_affine"),
            _ => (record(mix, weakening, cut), "soundness"),
        };
        write!(term.out, "ll ({atom} := string) {rules} [")?;
        for (i, m) in root.sequent.iter().enumerate() {
            if i > 0 {
                term.out.push_str("; ");
            }
            term.formula((m.occ(), None), 0, false);
        }
        term.out.push(']');
        // The general theorem takes the calculus, its instances name it.
        if theorem == "soundness" {
            format!("{theorem} String.eqb String.eqb_spec {rules}")
        } else {
            format!("{theorem} String.eqb String.eqb_spec")
        }
    };
    write!(term.out, ".\nProof.\n  apply ({theorem}\n    ")?;
    // A first walk records the formulas the term names, which decides the
    // ones it binds; the second writes the term.
    let mut collector = Writer::new(derivation);
    collector.shared = Some(Shared::default());
    collector.collect = true;
    walk(derivation, |step| {
        if let Step::Enter(id, _) = step {
            collector.enter(id);
        }
        collector.out.clear();
        if stop() {
            Err(Error::Refused(crate::limits::Refusal::stopped(
                crate::limits::Phase::Write,
            )))
        } else {
            Ok(())
        }
    })?;
    let mut shared = collector.shared.take().unwrap_or_default();
    shared.bind();
    let binds = shared.binds();
    term.pieces = std::mem::take(&mut collector.pieces);
    term.shared = Some(shared);
    if let Some(shared) = &term.shared {
        for (n, (k, id)) in shared.lets().enumerate() {
            term.out.push_str(if n == 0 { "(let " } else { "let " });
            write!(term.out, "f'{k} := ")?;
            shared.write(&mut term.out, id, false, true);
            term.out.push_str(" in\n     ");
            flush(out, &mut term.out, &mut stop)?;
        }
    }
    walk(derivation, |step| {
        match step {
            Step::Enter(id, _) => term.enter(id),
            Step::Exit(id, _) => {
                for _ in 0..term.closes[id.index()] {
                    term.out.push(')');
                }
            }
        }
        flush(out, &mut term.out, &mut stop)
    })?;
    if binds {
        out.write_char(')')?;
    }
    out.write_str(").\n  vm_compute. reflexivity.\nQed.")?;
    Ok(())
}

/// Returns the goal of a two-sided sequent: its one member in output
/// position.
fn goal(derivation: &Derivation, reading: &Reading, sequent: &[Member]) -> Member {
    *sequent
        .iter()
        .find(|&&m| reading.position(derivation.occurrence(m)) == Position::Output)
        .expect("a two-sided sequent has its goal")
}

/// A formula a node names: an occurrence and the frame its loose bound
/// variables take their terms from, `None` for an occurrence under no
/// binder.
type Instance = (OccId, Option<FrameId>);

/// What writing a first-order formula needs: the forest, whose sequent
/// holds the symbols, the atoms' arguments and the terms, and the proof's
/// instances, where it has them.
#[derive(Clone, Copy)]
struct Fo<'a> {
    /// The forest the occurrences index.
    forest: &'a Forest,
    /// The proof's table and its extension of the terms.
    framing: Option<&'a Framing<'a>>,
}

impl Fo<'_> {
    /// Returns the instance a member stands for.
    fn parts(self, m: Member) -> Instance {
        match self.framing {
            Some(framing) if m.index() >= self.forest.len() => {
                let (o, frame) = framing
                    .table
                    .instance(m)
                    .expect("a member of the proof's table");
                (o, Some(frame))
            }
            _ => (m.occ(), None),
        }
    }

    /// Returns the terms of a frame, the innermost binder's first.
    fn frame(self, frame: Option<FrameId>) -> Vec<FoTermId> {
        match (frame, self.framing) {
            (Some(frame), Some(framing)) => framing.table.frame_terms(frame),
            _ => Vec::new(),
        }
    }

    /// Returns the term at `id` of the sequent's arena or the proof's.
    fn term(self, id: FoTermId) -> FoTerm {
        match self.framing {
            Some(framing) => framing.terms().term(id),
            None => self.forest.sequent().fo.terms[id.index()],
        }
    }

    /// Returns the terms of the argument list `args`.
    fn list(&self, args: Args) -> &[FoTermId] {
        match self.framing {
            Some(framing) => framing.list(args),
            None => self.forest.sequent().fo.list(args),
        }
    }

    /// Returns the term an `∀` or `∃` step's body is opened with: the
    /// innermost term of its instance's frame.
    fn opened_with(self, body: Instance) -> FoTermId {
        let framing = self.framing.expect("a quantifier step has instances");
        let frame = body.1.expect("a body's instance has a frame");
        framing.table.frame_parts(frame).1
    }

    /// Writes the term `id`, its bound variables from `depth` on taken from
    /// `frame`, in brackets if `argument` is set and it is an application;
    /// on an explicit stack, since a witness may be nested as deep as the
    /// search's bindings went.
    fn write_term(
        self,
        out: &mut String,
        id: FoTermId,
        depth: u32,
        frame: &[FoTermId],
        argument: bool,
    ) {
        /// What the walk has yet to write.
        enum Item {
            /// A term, and whether it is an argument of a constructor.
            Term(FoTermId, bool),
            /// Text closing an application.
            Text(&'static str),
        }
        let mut stack = vec![Item::Term(id, argument)];
        while let Some(item) = stack.pop() {
            let (t, argument) = match item {
                Item::Text(text) => {
                    out.push_str(text);
                    continue;
                }
                Item::Term(t, argument) => (t, argument),
            };
            let (open, close) = if argument { ("(", ")") } else { ("", "") };
            match self.term(t) {
                FoTerm::Bound(i) if i < depth => {
                    write!(out, "{open}{} {i}{close}", library::BOUND)
                        .expect("a string takes the text");
                }
                // A frame holds closed terms.
                FoTerm::Bound(i) => stack.push(Item::Term(frame[(i - depth) as usize], argument)),
                FoTerm::Eigen(a) => {
                    write!(out, "{open}{} {}{close}", library::EIGEN, a.get())
                        .expect("a string takes the text");
                }
                FoTerm::App(f, args) => {
                    let name = &self.forest.sequent().fo.symbols[f.index()].0;
                    write!(out, "{open}{} {} [", library::TAPP, string(name))
                        .expect("a string takes the text");
                    stack.push(Item::Text(if argument { "])" } else { "]" }));
                    let list = self.list(args);
                    for (k, &u) in list.iter().enumerate().rev() {
                        stack.push(Item::Term(u, false));
                        if k > 0 {
                            stack.push(Item::Text("; "));
                        }
                    }
                }
                FoTerm::Meta(_) => unreachable!("a proof's table holds no metavariable"),
            }
        }
    }

    /// Writes the formula of `instance`, read one-sided or, with a
    /// reading, on the side of `⊢` its position gives, under `depth`
    /// binders of its own already open, in brackets if `argument` is set
    /// and it is an application.
    fn write_formula(
        self,
        out: &mut String,
        reading: Option<&Reading>,
        instance: Instance,
        depth: u32,
        argument: bool,
    ) {
        let forest = self.forest;
        let frame = self.frame(instance.1);
        let mut depth = depth;
        for visit in Stops::new(instance.0, argument, |k| (forest.left(k), forest.right(k))) {
            match visit {
                Stop::Enter(k, argument) => {
                    let t = forest.sequent().node(forest.node(k));
                    let nullary = matches!(t, Node::One | Node::Bot | Node::Top | Node::Zero);
                    if argument && !nullary {
                        out.push('(');
                    }
                    out.push_str(match reading {
                        None => library::formula(t),
                        Some(reading) => {
                            library::iformula(t, reading.position(k) == Position::Output)
                        }
                    });
                    if !nullary {
                        out.push(' ');
                    }
                    match t {
                        Node::Atom(a) | Node::DualAtom(a) => {
                            let (symbol, args) = forest.sequent().fo.atoms[a.index()];
                            let name = &forest.sequent().fo.symbols[symbol.index()].0;
                            write!(out, "{} [", string(name)).expect("a string takes the text");
                            for (i, &t) in self.list(args).iter().enumerate() {
                                if i > 0 {
                                    out.push_str("; ");
                                }
                                self.write_term(out, t, depth, &frame, false);
                            }
                            out.push(']');
                            if argument {
                                out.push(')');
                            }
                        }
                        Node::Forall(_) | Node::Exists(_) => depth += 1,
                        Node::One
                        | Node::Bot
                        | Node::Top
                        | Node::Zero
                        | Node::Tensor(..)
                        | Node::Par(..)
                        | Node::With(..)
                        | Node::Plus(..)
                        | Node::Bang(_)
                        | Node::Quest(_) => {}
                    }
                }
                Stop::Between(_) => out.push(' '),
                Stop::Exit(k, argument) => {
                    let t = forest.sequent().node(forest.node(k));
                    if matches!(t, Node::Forall(_) | Node::Exists(_)) {
                        depth -= 1;
                    }
                    if argument {
                        out.push(')');
                    }
                }
            }
        }
    }
}

/// The proof term in progress.
struct Writer<'a> {
    /// The derivation being written.
    derivation: &'a Derivation<'a>,
    /// The forest its occurrences index.
    forest: &'a Forest,
    /// For a derivation of a sequent with a quantifier, what its
    /// first-order formulas are written with.
    fo: Option<Fo<'a>>,
    /// The text not yet handed on.
    out: String,
    /// Per inference, the `?` formulas of its sequent that first appear
    /// there, at the root, as a subformula of the rule below or as a cut
    /// formula or its dual, which the one-sided term moves into the
    /// unrestricted zone.
    quests: Vec<Vec<Instance>>,
    /// Per inference, the brackets its term leaves open for its premises.
    closes: Vec<u32>,
    /// Whether the next subterm follows text it needs a space after.
    spaced: bool,
    /// The formulas the term names, from the term's first walk on; `None`
    /// while the statement is written out.
    shared: Option<Shared>,
    /// Whether the term's formulas are recorded rather than written.
    collect: bool,
    /// The piece of each instance, keyed with the binders of its own
    /// already open and whether it is read two-sided.
    pieces: HashMap<(Instance, u32, bool), u32>,
}

impl<'a> Writer<'a> {
    /// Returns the term of a derivation, nothing written yet.
    fn new(derivation: &'a Derivation<'a>) -> Self {
        let forest = derivation.forest();
        let fo = forest.has_binders().then(|| Fo {
            forest,
            framing: derivation.framing(),
        });
        let parts = |m: Member| fo.map_or((m.occ(), None), |fo| fo.parts(m));
        let count = derivation.inferences().len();
        let mut quests = vec![Vec::new(); count];
        if derivation.reading().is_none() {
            let is_quest =
                |o: OccId| matches!(forest.sequent().node(forest.node(o)), Node::Quest(_));
            let root = derivation.root();
            quests[root.index()] = derivation
                .inference(root)
                .sequent
                .iter()
                .map(|&m| parts(m))
                .filter(|&(o, _)| is_quest(o))
                .collect();
            for (i, inference) in derivation.inferences().iter().enumerate() {
                // A cut formula and its dual first appear in the premises.
                if let Some(a) = inference.cut {
                    let (a, frame) = parts(a);
                    let dual = forest.dual(a).expect("a cut formula has its dual");
                    for (&premise, o) in inference.premises.iter().zip([a, dual]) {
                        let sequent = &derivation.inference(premise).sequent;
                        if is_quest(o) && sequent.iter().any(|&m| parts(m) == (o, frame)) {
                            quests[premise.index()].push((o, frame));
                        }
                    }
                }
                let Some(principal) = inference.principal else {
                    continue;
                };
                let (o, frame) = parts(inference.sequent[principal]);
                // A quantifier's body is an instance of its own, opened
                // with the step's term.
                let children: Vec<Instance> =
                    if matches!(inference.rule.rule, Rule::Forall | Rule::Exists) {
                        vec![parts(body(derivation, InfId::new(i as u32)))]
                    } else {
                        [forest.left(o), forest.right(o)]
                            .into_iter()
                            .flatten()
                            .map(|child| (child, frame))
                            .collect()
                    };
                for &premise in &inference.premises {
                    let sequent = &derivation.inference(premise).sequent;
                    for &child in &children {
                        if is_quest(child.0) && sequent.iter().any(|&m| parts(m) == child) {
                            quests[premise.index()].push(child);
                        }
                    }
                }
            }
        }
        Self {
            derivation,
            forest,
            fo,
            out: String::new(),
            quests,
            closes: vec![0; count],
            spaced: false,
            shared: None,
            collect: false,
            pieces: HashMap::default(),
        }
    }

    /// Returns the instance a member of the derivation stands for.
    fn parts(&self, m: Member) -> Instance {
        self.fo.map_or((m.occ(), None), |fo| fo.parts(m))
    }

    /// Writes a space unless the text so far ends where a subterm may
    /// start without one.
    fn separate(&mut self) {
        if self.spaced {
            self.out.push(' ');
            self.spaced = false;
        }
    }

    /// Writes the one-sided formula of `instance` under `depth` binders of
    /// its own already open, in brackets if `argument` is set and it is an
    /// application.
    fn formula(&mut self, instance: Instance, depth: u32, argument: bool) {
        if self.shared.is_some() {
            self.named(instance, depth, argument, false);
            return;
        }
        match self.fo {
            Some(fo) => fo.write_formula(&mut self.out, None, instance, depth, argument),
            None => formula(self.forest, None, &mut self.out, instance.0, argument),
        }
    }

    /// Writes the intuitionistic formula of `instance` under `depth`
    /// binders of its own already open, in brackets if `argument` is set
    /// and it is an application.
    fn iformula(&mut self, instance: Instance, depth: u32, argument: bool) {
        if self.shared.is_some() {
            self.named(instance, depth, argument, true);
            return;
        }
        let reading = self.derivation.reading().expect("a two-sided derivation");
        match self.fo {
            Some(fo) => fo.write_formula(&mut self.out, Some(reading), instance, depth, argument),
            None => formula(
                self.forest,
                Some(reading),
                &mut self.out,
                instance.0,
                argument,
            ),
        }
    }

    /// Records a formula the term names, on its first walk, or writes it,
    /// a bound formula by its name, on its second.
    fn named(&mut self, instance: Instance, depth: u32, argument: bool, two_sided: bool) {
        let id = self.piece(instance, depth, two_sided);
        if let Some(shared) = &mut self.shared {
            if self.collect {
                shared.name(id);
            } else {
                shared.write(&mut self.out, id, argument, false);
            }
        }
    }

    /// Returns the piece of `instance` under `depth` binders of its own
    /// already open, read two-sided or not, adding the pieces of its
    /// subformulas first; on a stack of its own.
    fn piece(&mut self, (o, frame): Instance, depth: u32, two_sided: bool) -> u32 {
        let reading = if two_sided {
            self.derivation.reading()
        } else {
            None
        };
        let forest = self.forest;
        let mut stack = vec![(o, depth, false)];
        while let Some((k, d, operands_done)) = stack.pop() {
            if self.pieces.contains_key(&((k, frame), d, two_sided)) {
                continue;
            }
            let t = forest.sequent().node(forest.node(k));
            let inner = if matches!(t, Node::Forall(_) | Node::Exists(_)) {
                d + 1
            } else {
                d
            };
            let (left, right) = (forest.left(k), forest.right(k));
            if !operands_done {
                stack.push((k, d, true));
                stack.extend(
                    [right, left]
                        .into_iter()
                        .flatten()
                        .map(|c| (c, inner, false)),
                );
                continue;
            }
            let id = if let Some(left) = left {
                let name = match reading {
                    None => library::formula(t),
                    Some(reading) => library::iformula(t, reading.position(k) == Position::Output),
                };
                let first = self.pieces[&((left, frame), inner, two_sided)];
                let second = right.map(|r| self.pieces[&((r, frame), inner, two_sided)]);
                let shared = self.shared.as_mut().expect("the term's formulas");
                shared.node(name, first, second)
            } else {
                let mut text = String::new();
                match self.fo {
                    Some(fo) => fo.write_formula(&mut text, reading, (k, frame), d, false),
                    None => formula(forest, reading, &mut text, k, false),
                }
                let application = !matches!(t, Node::One | Node::Bot | Node::Top | Node::Zero);
                let shared = self.shared.as_mut().expect("the term's formulas");
                shared.leaf(text, application)
            };
            self.pieces.insert(((k, frame), d, two_sided), id);
        }
        self.pieces[&((o, frame), depth, two_sided)]
    }

    /// Writes the literal of an axiom: its atom's name, and for a
    /// first-order one its arguments.
    fn literal(&mut self, m: Member) {
        let instance = self.parts(m);
        match self.fo {
            None => atom(self.forest, &mut self.out, instance.0),
            Some(fo) => {
                // The literal written as a formula is its constructor, a
                // space and `"p" [ts]`; the axiom names what follows the
                // constructor.
                let mut text = String::new();
                fo.write_formula(&mut text, None, instance, 0, false);
                let (_, args) = text.split_once(' ').expect("a literal");
                self.out.push_str(args);
            }
        }
    }

    /// Writes a node's constructor and the formulas it names, opening a
    /// bracket that its premises fill, or the whole node for a leaf.
    fn node(&mut self, id: InfId, constructor: &str, formulas: &[Instance], two_sided: bool) {
        self.separate();
        let leaf = self.derivation.inference(id).premises.is_empty();
        if !leaf || !formulas.is_empty() {
            self.out.push('(');
        }
        self.out.push_str(constructor);
        for &f in formulas {
            self.out.push(' ');
            if two_sided {
                self.iformula(f, 0, true);
            } else {
                self.formula(f, 0, true);
            }
        }
        if leaf {
            if !formulas.is_empty() {
                self.out.push(')');
            }
        } else {
            self.closes[id.index()] += 1;
        }
        self.spaced = true;
    }

    /// Writes the start of a quantifier step's node: its constructor, the
    /// body of its principal formula (its bound variable `0`) and the
    /// eigenvariable or the witness its body is opened with, opening a
    /// bracket that its premise fills.
    fn quantifier(&mut self, id: InfId, constructor: &str, principal: Instance, two_sided: bool) {
        let fo = self.fo.expect("a quantifier step is first-order");
        let opened = fo.parts(body(self.derivation, id));
        let term = fo.opened_with(opened);
        self.separate();
        self.out.push('(');
        self.out.push_str(constructor);
        self.out.push(' ');
        let body = (
            self.forest.left(principal.0).expect("a binder's body"),
            principal.1,
        );
        if two_sided {
            self.iformula(body, 1, true);
        } else {
            self.formula(body, 1, true);
        }
        self.out.push(' ');
        if constructor_introduces(constructor) {
            // The eigenvariable, by its number.
            let FoTerm::Eigen(a) = fo.term(term) else {
                unreachable!("a ∀ step's body is opened with its eigenvariable")
            };
            write!(self.out, "{}", a.get()).expect("a string takes the text");
        } else {
            fo.write_term(&mut self.out, term, 0, &[], true);
        }
        self.closes[id.index()] += 1;
        self.spaced = true;
    }

    /// Writes the start of the term of the inference `id`: the moves of
    /// its new `?` formulas and its constructor.
    fn enter(&mut self, id: InfId) {
        let derivation = self.derivation;
        let forest = self.forest;
        let inference = derivation.inference(id);
        for i in 0..self.quests[id.index()].len() {
            let (q, frame) = self.quests[id.index()][i];
            self.separate();
            self.out.push('(');
            self.out.push_str(library::QUEST);
            self.out.push(' ');
            self.formula((forest.left(q).expect("a ? formula"), frame), 0, true);
            self.closes[id.index()] += 1;
            self.spaced = true;
        }
        let principal = inference
            .principal
            .map(|p| self.parts(inference.sequent[p]));
        let children: Vec<Instance> = principal
            .into_iter()
            .flat_map(|(o, frame)| {
                [forest.left(o), forest.right(o)]
                    .into_iter()
                    .flatten()
                    .map(move |child| (child, frame))
            })
            .collect();
        if let Some(reading) = derivation.reading() {
            self.two_sided(id, reading, principal, &children);
            return;
        }
        let is_quest = |o: OccId| matches!(forest.sequent().node(forest.node(o)), Node::Quest(_));
        match inference.rule.rule {
            Rule::Forall => {
                let principal = principal.expect("a principal formula");
                self.quantifier(id, constructor(Rule::Forall), principal, false);
            }
            Rule::Exists => {
                let principal = principal.expect("a principal formula");
                self.quantifier(id, constructor(Rule::Exists), principal, false);
            }
            Rule::Ax => {
                let literal = inference.sequent[0];
                self.separate();
                self.out.push('(');
                self.out.push_str(constructor(Rule::Ax));
                self.out.push(' ');
                self.literal(literal);
                self.out.push(')');
                self.spaced = true;
            }
            Rule::Tensor => self.node(id, constructor(Rule::Tensor), &children, false),
            Rule::Par => self.node(id, constructor(Rule::Par), &children, false),
            Rule::One => self.node(id, constructor(Rule::One), &[], false),
            Rule::Bot => self.node(id, constructor(Rule::Bot), &[], false),
            Rule::With => self.node(id, constructor(Rule::With), &children, false),
            Rule::PlusLeft | Rule::PlusRight => {
                let side = if inference.rule.rule == Rule::PlusLeft {
                    library::LEFT
                } else {
                    library::RIGHT
                };
                self.separate();
                self.out.push('(');
                self.out.push_str(constructor(inference.rule.rule));
                for &f in &children {
                    self.out.push(' ');
                    self.formula(f, 0, true);
                }
                self.out.push(' ');
                self.out.push_str(side);
                self.closes[id.index()] += 1;
                self.spaced = true;
            }
            Rule::Top => self.node(id, constructor(Rule::Top), &[], false),
            Rule::Promotion => self.node(id, constructor(Rule::Promotion), &children, false),
            Rule::Dereliction => self.node(id, constructor(Rule::Dereliction), &children, false),
            Rule::Mix => self.node(id, constructor(Rule::Mix), &[], false),
            Rule::AffineWeakening => {
                let principal = principal.expect("a principal formula");
                // A `?` formula weakened is one the zone has already.
                if !is_quest(principal.0) {
                    self.node(id, constructor(Rule::AffineWeakening), &[principal], false);
                }
            }
            // Implicit in the unrestricted zone.
            Rule::Contraction | Rule::Weakening => {}
            Rule::Cut => {
                let a = self.parts(inference.cut.expect("a cut names its formula"));
                self.node(id, constructor(Rule::Cut), &[a], false);
            }
            Rule::Open => unreachable!("refused before anything is written"),
        }
    }

    /// Writes the constructor of the two-sided inference `id`.
    fn two_sided(
        &mut self,
        id: InfId,
        reading: &Reading,
        principal: Option<Instance>,
        children: &[Instance],
    ) {
        let derivation = self.derivation;
        let inference = derivation.inference(id);
        let side = inference.rule.side;
        let constructor = match (inference.rule.rule, side) {
            (Rule::Forall, Some(Position::Output)) => {
                self.quantifier(
                    id,
                    iconstructor(Rule::Forall, true),
                    principal.expect("a principal formula"),
                    true,
                );
                return;
            }
            (Rule::Forall, _) => {
                self.quantifier(
                    id,
                    iconstructor(Rule::Forall, false),
                    principal.expect("a principal formula"),
                    true,
                );
                return;
            }
            (Rule::Exists, Some(Position::Output)) => {
                self.quantifier(
                    id,
                    iconstructor(Rule::Exists, true),
                    principal.expect("a principal formula"),
                    true,
                );
                return;
            }
            (Rule::Exists, _) => {
                self.quantifier(
                    id,
                    iconstructor(Rule::Exists, false),
                    principal.expect("a principal formula"),
                    true,
                );
                return;
            }
            (Rule::Ax, _) => {
                let literal = inference.sequent[0];
                self.separate();
                self.out.push('(');
                self.out.push_str(iconstructor(Rule::Ax, true));
                self.out.push(' ');
                self.literal(literal);
                self.out.push(')');
                self.spaced = true;
                return;
            }
            (Rule::Top, _) => {
                let at = inference.principal.expect("a principal formula");
                let others: Vec<Member> = inference
                    .sequent
                    .iter()
                    .copied()
                    .filter(|&m| m != inference.sequent[at])
                    .collect();
                let right = side == Some(Position::Output);
                let goal = goal(derivation, reading, &inference.sequent);
                let context: Vec<Member> = if right {
                    others
                } else {
                    others.into_iter().filter(|&m| m != goal).collect()
                };
                self.separate();
                self.out.push('(');
                self.out.push_str(iconstructor(Rule::Top, right));
                self.out.push_str(" [");
                for (i, &m) in context.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str("; ");
                    }
                    self.iformula(self.parts(m), 0, false);
                }
                self.out.push(']');
                if !right {
                    self.out.push(' ');
                    self.iformula(self.parts(goal), 0, true);
                }
                self.out.push(')');
                self.spaced = true;
                return;
            }
            (
                rule @ (Rule::One
                | Rule::Bot
                | Rule::Tensor
                | Rule::Par
                | Rule::With
                | Rule::PlusLeft
                | Rule::PlusRight
                | Rule::Promotion
                | Rule::Dereliction
                | Rule::Contraction
                | Rule::Weakening),
                side,
            ) => iconstructor(rule, side == Some(Position::Output)),
            (Rule::AffineWeakening, _) => {
                let principal = principal.expect("a principal formula");
                self.node(
                    id,
                    iconstructor(Rule::AffineWeakening, true),
                    &[principal],
                    true,
                );
                return;
            }
            (Rule::Cut, _) => {
                // The cut formula as the premise that proves it has it:
                // the occurrence in output position, `A` or its dual.
                let (a, frame) = self.parts(inference.cut.expect("a cut names its formula"));
                let dual = self.forest.dual(a).expect("a cut formula has its dual");
                let proved = if reading.position(a) == Position::Output {
                    a
                } else {
                    dual
                };
                self.node(id, iconstructor(Rule::Cut, true), &[(proved, frame)], true);
                return;
            }
            (Rule::Mix | Rule::Open, _) => {
                unreachable!("no two-sided rule, or refused before anything is written")
            }
        };
        self.node(id, constructor, children, true);
    }
}

/// Returns whether a quantifier step's constructor names the eigenvariable
/// it introduces, rather than a witness.
fn constructor_introduces(name: &str) -> bool {
    name == constructor(Rule::Forall)
        || name == iconstructor(Rule::Forall, true)
        || name == iconstructor(Rule::Forall, false)
}

/// Returns the constructor of the one-sided term's node for `rule`, one
/// the term has.
fn constructor(rule: Rule) -> &'static str {
    library::proof(rule).expect("a rule the one-sided term has a node for")
}

/// Returns the constructor of the two-sided term's node for `rule` with
/// its principal formula on the right (`output`) or the left, one the
/// term has.
fn iconstructor(rule: Rule, output: bool) -> &'static str {
    library::iproof(rule, output).expect("a rule the two-sided term has a node for")
}

/// Returns the member of the body a quantifier step's premise holds in
/// place of its principal formula: the one member of the premise's
/// sequent that its conclusion's lacks, where both are in ascending
/// order.
fn body(derivation: &Derivation, id: InfId) -> Member {
    let inference = derivation.inference(id);
    let premise = &derivation.inference(inference.premises[0]).sequent;
    let conclusion = &inference.sequent;
    let mut j = 0;
    for &m in premise {
        // The principal formula is the one member of the conclusion the
        // premise lacks.
        while j < conclusion.len() && conclusion[j] < m {
            j += 1;
        }
        if conclusion.get(j) == Some(&m) {
            j += 1;
        } else {
            return m;
        }
    }
    unreachable!("a quantifier step's premise holds its body")
}

/// Writes an atom's name as a Rocq string, `"` doubled.
fn atom(forest: &Forest, out: &mut String, o: OccId) {
    let sequent = forest.sequent();
    let (Node::Atom(a) | Node::DualAtom(a)) = sequent.node(forest.node(o)) else {
        unreachable!("a literal")
    };
    out.push_str(&string(&sequent.atom_names()[a.index()]));
}

/// Writes the formula at `o` in the library's constructors: one-sided,
/// or with a reading the intuitionistic formula read on the side of `⊢`
/// its position gives; in brackets if `argument` is set and it is an
/// application.
fn formula(forest: &Forest, reading: Option<&Reading>, out: &mut String, o: OccId, argument: bool) {
    for visit in Stops::new(o, argument, |k| (forest.left(k), forest.right(k))) {
        match visit {
            Stop::Enter(k, argument) => {
                let t = forest.sequent().node(forest.node(k));
                assert!(
                    !matches!(t, Node::Forall(_) | Node::Exists(_)),
                    "a sequent with a binder is written by `Fo`"
                );
                let nullary = matches!(t, Node::One | Node::Bot | Node::Top | Node::Zero);
                if argument && !nullary {
                    out.push('(');
                }
                out.push_str(match reading {
                    None => library::formula(t),
                    Some(reading) => library::iformula(t, reading.position(k) == Position::Output),
                });
                if !nullary {
                    out.push(' ');
                }
                if matches!(t, Node::Atom(_) | Node::DualAtom(_)) {
                    atom(forest, out, k);
                    if argument {
                        out.push(')');
                    }
                }
            }
            Stop::Between(_) => out.push(' '),
            Stop::Exit(_, argument) => {
                if argument {
                    out.push(')');
                }
            }
        }
    }
}

/// Writes the certificate of a disproof for deduxit's library: the lemma
/// that the calculus of the disproof's mode does not derive its goal.
///
/// The lemma is one-sided over `ll`, or in intuitionistic mode two-sided
/// over `ill`. Its proof applies the theorem of the refutation's
/// invariant to the atom, the assignment or the weights, and the
/// library's test of the invariant accepts them by computation.
///
/// A one-sided count and a state equation are weighted counts
/// (`Weights.v`):
/// - a one-sided count puts the weight `±1` on its atom;
/// - a state equation writes its own weights, and declares dead, in the
///   bodies' sign, the atoms no firing reaches. In affine mode its
///   theorem is `affine_refutation`: the formulas hold one output in
///   all, and the count is positive whether or not a weakening drops the
///   formulas without an output.
///
/// A sequent with a quantifier is stated over the first-order calculus,
/// and its counts are the first-order weighted count
/// (`FirstOrderWeights.v`): a predicate is weighed whole where one of its
/// atoms has a bound variable, and its closed atoms one by one otherwise.
///
/// The disproof is checked first, so only a refutation that holds is
/// written.
pub(super) fn disproof(
    disproof: &Disproof,
    options: &Options,
    out: &mut impl Write,
) -> Result<(), Error> {
    disproof.check()?;
    let forest = Forest::new(disproof.sequent())?;
    let first_order = forest.has_binders();
    // The library's count equation is of propositional sequents; the
    // check refuses an assignment, a saturated set and a state equation
    // of a sequent with a quantifier.
    if first_order && matches!(disproof.refutation(), Refutation::Equation(_)) {
        return Err(super::Unsupported::Quantifiers.into());
    }
    let goal: Vec<OccId> = match disproof.goal() {
        None => forest.roots().to_vec(),
        // The check found every member in the forest.
        Some(members) => members
            .iter()
            .filter_map(|m| m.occurrence(&forest))
            .collect(),
    };
    let mode = disproof.mode();
    let reading = if mode.is_intuitionistic() {
        Some(Reading::new(&forest).map_err(Error::NotIntuitionistic)?)
    } else {
        None
    };
    // A two-sided statement has one conclusion, which a search's goal has
    // and a disproof read from a file may lack.
    if let Some(reading) = &reading {
        let count = goal
            .iter()
            .filter(|&&o| reading.position(o) == Position::Output)
            .count();
        if count != 1 {
            return Err(Error::GoalOutputs { count });
        }
    }
    if options.form == Form::Standalone {
        let own = if first_order {
            DEDUXIT_FIRST_ORDER_REFUTATION_PRELUDE
        } else {
            DEDUXIT_REFUTATION_PRELUDE
        };
        let prelude = options.prelude.as_deref().unwrap_or(own);
        write!(out, "{}\n\n", prelude.trim_end())?;
    }
    let fo = Fo {
        forest: &forest,
        framing: None,
    };
    // A formula of the goal, one-sided or on its side of `⊢`.
    let formula = |text: &mut String, o: OccId, argument: bool| match (&reading, first_order) {
        (_, true) => fo.write_formula(text, reading.as_ref(), (o, None), 0, argument),
        (Some(reading), false) => self::formula(&forest, Some(reading), text, o, argument),
        (None, false) => self::formula(&forest, None, text, o, argument),
    };
    let (atom, module) = if first_order {
        ("symbol", "Intuitionistic.")
    } else {
        ("atom", "")
    };
    let mut text = format!("Lemma {} : ~ ", options.lemma);
    let side = if let Some(reading) = &reading {
        let rules = if mode.is_affine() {
            "affine"
        } else {
            "intuitionistic"
        };
        write!(text, "ill ({atom} := string) {module}{rules} [").expect("a string takes the text");
        let hypotheses = goal
            .iter()
            .copied()
            .filter(|&o| reading.position(o) == Position::Input);
        for (i, o) in hypotheses.enumerate() {
            if i > 0 {
                text.push_str("; ");
            }
            formula(&mut text, o, false);
        }
        text.push_str("] ");
        let conclusion = goal
            .iter()
            .copied()
            .find(|&o| reading.position(o) == Position::Output)
            .expect("the goal has one conclusion");
        formula(&mut text, conclusion, true);
        "i"
    } else {
        // The refutations hold of the calculi without cut.
        let rules = match (mode.has_mix(), mode.is_affine(), first_order) {
            (false, false, false) => "classical".to_owned(),
            (false, false, true) => "Calculus.classical".to_owned(),
            (mix, weakening, false) => literal(mix, weakening, false),
            (mix, weakening, true) => qualified(mix, weakening, false),
        };
        write!(text, "ll ({atom} := string) {rules} [").expect("a string takes the text");
        for (i, &o) in goal.iter().enumerate() {
            if i > 0 {
                text.push_str("; ");
            }
            formula(&mut text, o, false);
        }
        text.push(']');
        ""
    };
    let sequent = forest.sequent();
    let names = sequent.atom_names();
    // The weight `±1` a count puts on its atom: `1` where the positive
    // literal outnumbers.
    let unit = |positive: bool| if positive { "1%Z" } else { "(-1)%Z" };
    let theorem = match disproof.refutation() {
        Refutation::Classical(Classical { assignment }) => {
            let truths: Vec<String> = (0..names.len())
                .filter(|&a| assignment[a])
                .map(|a| string(&names[a]))
                .collect();
            format!(
                "{side}classical_refutation _ (fun a => existsb (String.eqb a) [{}])",
                truths.join("; ")
            )
        }
        Refutation::Unbalanced(unbalanced) if first_order => {
            fo.weighted_atom(side, unbalanced.atom, unit(unbalanced.least > 0))
        }
        Refutation::Unbalanced(unbalanced) => format!(
            "{side}unbalanced_refutation String.eqb {} _",
            string(&names[unbalanced.atom.index()])
        ),
        Refutation::OneSided(one_sided) if first_order => {
            fo.weighted_atom(side, one_sided.atom, unit(one_sided.copied == Sign::Atom))
        }
        Refutation::OneSided(one_sided) => weighted(
            side,
            &[(
                &names[one_sided.atom.index()],
                unit(one_sided.copied == Sign::Atom),
            )],
        ),
        Refutation::UnbalancedSymbol(UnbalancedSymbol { symbol, least, .. })
        | Refutation::OneSidedSymbol(OneSidedSymbol { symbol, least, .. }) => {
            // The literal that outnumbers is the copied one's, where copies
            // add literals.
            let positive = if let Refutation::OneSidedSymbol(one_sided) = disproof.refutation() {
                one_sided.copied == Sign::Atom
            } else {
                *least > 0
            };
            if first_order {
                fo.weighted_symbol(side, *symbol, unit(positive))
            } else {
                // Without a binder every atom is counted alone: the
                // predicate's atoms each weigh the unit.
                let atoms: Vec<(&str, &str)> = (0..names.len())
                    .filter(|&a| {
                        sequent
                            .atom_predicate(Atom::new(a as u32))
                            .is_some_and(|(s, _)| s == *symbol)
                    })
                    .map(|a| (names[a].as_str(), unit(positive)))
                    .collect();
                weighted(side, &atoms)
            }
        }
        Refutation::Equation(_) => format!("{side}equation_refutation _"),
        Refutation::StateEquation(equation) => {
            let deaths =
                crate::linear::search::weighted::state_equation(&forest, &goal, mode, equation)
                    .expect("the check accepted the weights");
            let negated = deaths.body == Sign::Dual;
            let weights: Vec<String> = equation
                .atoms
                .iter()
                .map(|&(a, w)| {
                    let w = if negated {
                        -i128::from(w)
                    } else {
                        i128::from(w)
                    };
                    format!("({}, {})", string(&names[a.index()]), integer(w))
                })
                .collect();
            let dead: Vec<String> = (0..names.len())
                .filter(|&a| deaths.dead[a])
                .map(|a| string(&names[a]))
                .collect();
            let theorem = if mode.is_affine() {
                "affine_refutation"
            } else {
                "weighted_refutation"
            };
            format!(
                "{side}{theorem} (weight_of String.eqb [{}])\n    (fun a => existsb (String.eqb a) [{}]) {} _",
                weights.join("; "),
                dead.join("; "),
                !negated
            )
        }
        Refutation::Exhausted => unreachable!("the check certifies no exhausted search"),
        Refutation::Saturated(_) => unreachable!("the writer refuses a saturated set first"),
        Refutation::Basis(_) => unreachable!("the writer refuses a basis first"),
    };
    write!(
        text,
        ".\nProof.\n  apply ({theorem}).\n  vm_compute. reflexivity.\nQed."
    )
    .expect("a string takes the text");
    out.write_str(&text)?;
    Ok(())
}

/// Returns the propositional weighted theorem's application for a count:
/// the atoms named with their weights, nothing dead, the positive sign.
fn weighted(side: &str, atoms: &[(&str, &str)]) -> String {
    let table: Vec<String> = atoms
        .iter()
        .map(|&(name, w)| format!("({}, {w})", string(name)))
        .collect();
    format!(
        "{side}weighted_refutation (weight_of String.eqb [{}])\n    (fun a => existsb (String.eqb a) []) true _",
        table.join("; ")
    )
}

/// Writes an integer as a Rocq `Z`, in brackets where it is below zero.
fn integer(z: i128) -> String {
    if z < 0 {
        format!("({z})%Z")
    } else {
        format!("{z}%Z")
    }
}

impl Fo<'_> {
    /// Returns the predicates of the sequent none of whose atoms has a
    /// bound variable, as the first-order weighted theorem's `fixed`, a
    /// function of a predicate's name.
    fn fixed(self) -> String {
        let sequent = self.forest.sequent();
        let atoms = sequent.atom_names().len();
        let mut open = vec![false; sequent.symbols().len()];
        let mut predicate = vec![false; sequent.symbols().len()];
        for a in (0..atoms).map(|a| Atom::new(a as u32)) {
            if let Some((symbol, _)) = sequent.atom_predicate(a) {
                predicate[symbol.index()] = true;
                open[symbol.index()] |= sequent.atom_is_open(a);
            }
        }
        let fixed: Vec<String> = (0..open.len())
            .filter(|&s| predicate[s] && !open[s])
            .map(|s| string(&sequent.symbols()[s].0))
            .collect();
        format!("(fun p => existsb (String.eqb p) [{}])", fixed.join("; "))
    }

    /// Returns the first-order weighted theorem's application for a count
    /// of one closed atom of a predicate none of whose atoms has a bound
    /// variable: the unit `w` on that atom alone.
    fn weighted_atom(self, side: &str, atom: Atom, w: &str) -> String {
        let sequent = self.forest.sequent();
        let (symbol, args) = sequent
            .atom_predicate(atom)
            .expect("an atom of a predicate");
        let mut terms = String::new();
        for (i, &t) in self.list(args).iter().enumerate() {
            if i > 0 {
                terms.push_str("; ");
            }
            // The atom is closed: no term of it is bound.
            self.write_term(&mut terms, t, 0, &[], false);
        }
        format!(
            "FirstOrderWeights.{side}weighted_refutation {}\n    (fun p ts => if String.eqb p {} && TermsCheck.terms_eqb String.eqb ts [{terms}] then {w} else 0%Z)\n    (fun _ => 0%Z) _",
            self.fixed(),
            string(&sequent.symbols()[symbol.index()].0),
        )
    }

    /// Returns the first-order weighted theorem's application for a count
    /// over every atom of a predicate: the unit `w` on the predicate,
    /// whether it is weighed whole or atom by atom.
    fn weighted_symbol(self, side: &str, symbol: Symbol, w: &str) -> String {
        let name = string(&self.forest.sequent().symbols()[symbol.index()].0);
        format!(
            "FirstOrderWeights.{side}weighted_refutation {}\n    (fun p _ => if String.eqb p {name} then {w} else 0%Z)\n    (fun p => if String.eqb p {name} then {w} else 0%Z) _",
            self.fixed(),
        )
    }
}
