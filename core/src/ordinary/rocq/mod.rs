// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The certificate of an ordinary sequent: a lemma over `Prop` whose
//! proof is a term made from a checked derivation of LK or LJ, one
//! construction per rule. An LJ sequent `Γ ⊢ C` is a term of type `C`
//! (`False` when nothing is right of `⊢`) with a variable per hypothesis.
//! An LK sequent `Γ ⊢ Δ` is a term of type `False` with a variable per
//! hypothesis and one of type `~ D` per formula `D` of `Δ`; the rules that
//! move a formula to the right use double-negation elimination (`NNPP`
//! from the standard library's `Classical_Prop`). The terms are written by
//! a walk with a stack of its own, so a derivation of any height is
//! written.

use super::derivation::Side;
use super::{
    Countermodel, Derivation, Formulas, Image, Logic, Node, NodeId, Rule, Sequent, Symbols,
};
use crate::Error;
use crate::export::Form;
use crate::export::rocq::library::{self, stopped, string};
use crate::export::rocq::{
    CLASSICAL_PRELUDE, DEDUXIT_KRIPKE_PRELUDE, Options, Unsupported, identifiers,
};
use crate::hash::HashMap;
use crate::limits::{Limits, Phase, Progress, Refusal};
use crate::linear::search::{Classical, Disproof, Refutation};
use crate::notation::{Stop, Stops};
use crate::view::InfId;
use std::fmt::Write;

/// The certificates of first-order countermodels for deduxit's library.
pub(crate) mod models;

/// The names the terms use. An atom's identifier that is one of them gets
/// `'` appended until it is none.
const USED: &[&str] = &[
    "conj",
    "or_introl",
    "or_intror",
    "proj1",
    "proj2",
    "I",
    "True",
    "False",
    "False_ind",
    "NNPP",
    "iff",
    "and",
    "or",
    "not",
];

/// How Rocq spells the connectives.
const ROCQ: Symbols = Symbols {
    not: "~ ",
    and: "/\\",
    or: "\\/",
    implies: "->",
    iff: "<->",
    truth: "True",
    falsity: "False",
    forall: "forall ",
    exists: "exists ",
    dot: ", ",
};

/// What the walk has yet to do.
enum Task {
    /// Write the term of an inference.
    Enter(InfId),
    /// Write text.
    Text(String),
    /// Give formulas names for the premise that follows.
    Bind(Vec<((NodeId, Side), String)>),
    /// Take back the names these formulas were last given.
    Unbind(Vec<(NodeId, Side)>),
}

/// The writer of one certificate.
struct Certificate<'a> {
    /// The derivation.
    derivation: &'a Derivation,
    /// The Rocq identifier of every atom.
    atoms: Vec<String>,
    /// The variables in scope, per formula and side, the innermost last.
    names: HashMap<(NodeId, Side), Vec<String>>,
    /// How many variables were made.
    fresh: u64,
}

impl Certificate<'_> {
    /// Returns a formula in Rocq's syntax, in brackets if binary or a
    /// negation, so that it stands as an argument.
    fn formula(&self, id: NodeId) -> String {
        let mut out = String::new();
        let formulas: &Formulas = self.derivation.formulas();
        // A negation is an application, which an argument needs in
        // brackets as much as a binary formula.
        let negation = matches!(formulas.node(id), super::Node::Not(_));
        if negation {
            out.push('(');
        }
        formulas
            .write(
                &mut out,
                id,
                true,
                &ROCQ,
                |o, a| o.write_str(&self.atoms[a as usize]),
                |o, name| o.write_str(name),
            )
            .unwrap();
        if negation {
            out.push(')');
        }
        out
    }

    /// Returns a new variable's name, `h'n` or `k'n` with a new number
    /// `n`, which no atom's identifier is.
    fn name(&mut self, letter: char) -> String {
        self.fresh += 1;
        format!("{letter}'{}", self.fresh)
    }

    /// Returns the variable of a formula on a side.
    fn of(&self, node: NodeId, side: Side) -> String {
        self.names
            .get(&(node, side))
            .and_then(|v| v.last())
            .cloned()
            .expect("a checked derivation names only formulas in scope")
    }

    /// Returns the type of an LJ sequent's term: its goal, or `False`.
    fn goal(&self, id: InfId) -> String {
        match self.derivation.inference(id).right.first() {
            Some(&c) => self.formula(c),
            None => "False".to_owned(),
        }
    }

    /// Returns the tasks that write the term of an inference: text and
    /// premises, each premise between the names it binds and their end.
    fn tasks(&mut self, id: InfId) -> Vec<Task> {
        use Rule::*;
        use Side::{Left, Right};
        let d = self.derivation;
        let inference = d.inference(id);
        let classical = d.logic() == Logic::Classical;
        let f = d.formulas();
        let principal = inference
            .principal
            .map(|(side, at)| inference.side(side)[at]);
        let p = principal.unwrap_or(NodeId(0));
        let operands = f.node(p).operands();
        let (a, b) = (operands.0.unwrap_or(p), operands.1.unwrap_or(p));
        let premises = &inference.premises;
        let text = |s: String| Task::Text(s);
        // A premise with the formulas given bound to new names.
        let premise = |n: usize, binds: Vec<((NodeId, Side), String)>| {
            let keys = binds.iter().map(|(k, _)| *k).collect();
            [
                Task::Bind(binds),
                Task::Enter(premises[n]),
                Task::Unbind(keys),
            ]
        };
        let fa = self.formula(a);
        let fb = self.formula(b);
        let mut tasks = Vec::new();
        // The term of a premise whose goal moves to the right, classically:
        // `NNPP A (fun k : ~ A => premise)`.
        let excluded = |this: &mut Self, n: usize, node: NodeId, tasks: &mut Vec<Task>| {
            let k = this.name('k');
            let shown = this.formula(node);
            tasks.push(text(format!("(NNPP {shown} (fun {k} : ~ {shown} => ")));
            tasks.extend(premise(n, vec![((node, Right), k)]));
            tasks.push(text("))".to_owned()));
        };
        match inference.rule {
            // `write` refuses a derivation with an open goal.
            Open => unreachable!("an open goal has no term"),
            ForallLeft | ForallRight | ExistsLeft | ExistsRight => {
                unreachable!("{}", crate::ordinary::REFUSED)
            }
            Axiom => {
                let (x, y) = (inference.left[0], inference.right[0]);
                let h = self.of(x, Left);
                tasks.push(text(if classical {
                    format!("({} {h})", self.of(y, Right))
                } else {
                    h
                }));
            }
            WeakenLeft | ContractLeft | ContractRight | TrueLeft | FalseRight => {
                tasks.extend(premise(0, vec![]));
            }
            WeakenRight if classical => tasks.extend(premise(0, vec![])),
            WeakenRight => {
                tasks.push(text(format!("(False_ind {} ", self.goal(id))));
                tasks.extend(premise(0, vec![]));
                tasks.push(text(")".to_owned()));
            }
            TrueRight if classical => tasks.push(text(format!("({} I)", self.of(p, Right)))),
            TrueRight => tasks.push(text("I".to_owned())),
            FalseLeft if classical => tasks.push(text(self.of(p, Left))),
            FalseLeft => tasks.push(text(format!(
                "(False_ind {} {})",
                self.goal(id),
                self.of(p, Left)
            ))),
            AndLeft | AndLeft1 | AndLeft2 | IffLeft | IffLeft1 | IffLeft2 => {
                let h = self.of(p, Left);
                let iff = matches!(inference.rule, IffLeft | IffLeft1 | IffLeft2);
                let (x, y) = if iff { implications(f, a, b) } else { (a, b) };
                let pair = if iff {
                    format!("({h} : {} /\\ {})", self.formula(x), self.formula(y))
                } else {
                    h
                };
                let mut binds = Vec::new();
                let mut lets = String::from("(");
                for (keep, node, projection) in [
                    (!matches!(inference.rule, AndLeft2 | IffLeft2), x, "proj1"),
                    (!matches!(inference.rule, AndLeft1 | IffLeft1), y, "proj2"),
                ] {
                    if keep {
                        let n = self.name('h');
                        write!(
                            lets,
                            "let {n} : {} := {projection} {pair} in ",
                            self.formula(node)
                        )
                        .unwrap();
                        binds.push(((node, Left), n));
                    }
                }
                tasks.push(text(lets));
                tasks.extend(premise(0, binds));
                tasks.push(text(")".to_owned()));
            }
            AndRight | IffRight => {
                let iff = inference.rule == IffRight;
                let (x, y) = if iff { implications(f, a, b) } else { (a, b) };
                let cast = format!(" : {} /\\ {}", self.formula(x), self.formula(y));
                if classical {
                    tasks.push(text(format!("({} (conj ", self.of(p, Right))));
                    excluded(self, 0, x, &mut tasks);
                    tasks.push(text(" ".to_owned()));
                    excluded(self, 1, y, &mut tasks);
                    tasks.push(text(format!("{cast}))")));
                } else {
                    tasks.push(text("(conj ".to_owned()));
                    tasks.extend(premise(0, vec![]));
                    tasks.push(text(" ".to_owned()));
                    tasks.extend(premise(1, vec![]));
                    tasks.push(text(format!("{cast})")));
                }
            }
            OrLeft => {
                let h = self.of(p, Left);
                let (h1, h2) = (self.name('h'), self.name('h'));
                let goal = if classical {
                    "False".to_owned()
                } else {
                    self.goal(id)
                };
                tasks.push(text(format!(
                    "(match {h} return {goal} with or_introl {h1} => "
                )));
                tasks.extend(premise(0, vec![((a, Left), h1)]));
                tasks.push(text(format!(" | or_intror {h2} => ")));
                tasks.extend(premise(1, vec![((b, Left), h2)]));
                tasks.push(text(" end)".to_owned()));
            }
            OrRight => {
                let k = self.of(p, Right);
                let (k1, k2) = (self.name('k'), self.name('k'));
                tasks.push(text(format!(
                    "(let {k1} : ~ {fa} := fun x' => {k} (or_introl x') in \
                     let {k2} : ~ {fb} := fun x' => {k} (or_intror x') in "
                )));
                tasks.extend(premise(0, vec![((a, Right), k1), ((b, Right), k2)]));
                tasks.push(text(")".to_owned()));
            }
            OrRight1 | OrRight2 => {
                let (constructor, x) = if inference.rule == OrRight1 {
                    ("or_introl", a)
                } else {
                    ("or_intror", b)
                };
                if classical {
                    tasks.push(text(format!("({} ({constructor} ", self.of(p, Right))));
                    excluded(self, 0, x, &mut tasks);
                    tasks.push(text("))".to_owned()));
                } else {
                    tasks.push(text(format!("({constructor} ")));
                    tasks.extend(premise(0, vec![]));
                    tasks.push(text(")".to_owned()));
                }
            }
            ImpliesRight | NotRight => {
                let h = self.name('h');
                if classical {
                    tasks.push(text(format!("({} (fun {h} : {fa} => ", self.of(p, Right))));
                } else {
                    tasks.push(text(format!("(fun {h} : {fa} => ")));
                }
                if classical && inference.rule == ImpliesRight {
                    let k = self.name('k');
                    tasks.push(text(format!("NNPP {fb} (fun {k} : ~ {fb} => ")));
                    tasks.extend(premise(0, vec![((a, Left), h), ((b, Right), k)]));
                    tasks.push(text(")".to_owned()));
                } else {
                    tasks.extend(premise(0, vec![((a, Left), h)]));
                }
                tasks.push(text(if classical { "))" } else { ")" }.to_owned()));
            }
            // LK's `¬L` in LJ: `Γ, ¬A ⊢` from `Γ ⊢ A`, so the premise is
            // a term of `A` and `¬A` applied to it a term of `False`.
            NotLeft if premises.len() == 1 && !classical => {
                tasks.push(text(format!("({} (", self.of(p, Left))));
                tasks.extend(premise(0, vec![]));
                tasks.push(text("))".to_owned()));
            }
            NotLeft if premises.len() == 1 => {
                let k = self.name('k');
                tasks.push(text(format!(
                    "(let {k} : ~ {fa} := {} in ",
                    self.of(p, Left)
                )));
                tasks.extend(premise(0, vec![((a, Right), k)]));
                tasks.push(text(")".to_owned()));
            }
            ImpliesLeft | NotLeft => {
                let h = self.of(p, Left);
                let (consequent, shown) = if inference.rule == NotLeft {
                    let falsity = f.find(super::Node::False);
                    (falsity.expect("a checked ¬L has ⊥"), "False".to_owned())
                } else {
                    (b, fb.clone())
                };
                let h2 = self.name('h');
                tasks.push(text(format!("(let {h2} : {shown} := {h} ")));
                if classical {
                    excluded(self, 0, a, &mut tasks);
                } else {
                    tasks.push(text("(".to_owned()));
                    tasks.extend(premise(0, vec![]));
                    tasks.push(text(")".to_owned()));
                }
                tasks.push(text(" in ".to_owned()));
                tasks.extend(premise(1, vec![((consequent, Left), h2)]));
                tasks.push(text(")".to_owned()));
            }
            // The checker takes a cut in LJ only.
            Cut => {
                let cut = d.inference(premises[0]).right[0];
                let h = self.name('h');
                tasks.push(text(format!("(let {h} : {} := (", self.formula(cut))));
                tasks.extend(premise(0, vec![]));
                tasks.push(text(") in ".to_owned()));
                tasks.extend(premise(1, vec![((cut, Left), h)]));
                tasks.push(text(")".to_owned()));
            }
        }
        tasks
    }
}

/// Returns the implications `A → B` and `B → A` an equivalence of `a` and
/// `b` stands for, which a checked derivation's arena holds.
fn implications(formulas: &Formulas, a: NodeId, b: NodeId) -> (NodeId, NodeId) {
    let id = |node| {
        formulas
            .find(node)
            .expect("a checked derivation holds the implications of its equivalences")
    };
    (
        id(super::Node::Implies(a, b)),
        id(super::Node::Implies(b, a)),
    )
}

/// Writes the certificate of a derivation: the lemma `options.lemma`
/// stating the sequent over `Prop`, with a variable for every atom, and
/// its proof term. The derivation is checked first
/// ([`Derivation::check`]), and one with an open goal is refused before
/// that. A standalone certificate starts with `options.prelude`; by
/// default that is the import of `Classical_Prop` for a classical
/// certificate and nothing for one of LJ. Asks `stop` during the check
/// and after each inference.
pub(crate) fn write(
    derivation: &Derivation,
    options: &Options,
    out: &mut impl Write,
    mut stop: impl FnMut() -> bool,
) -> Result<(), Error> {
    derivation.propositional("a certificate over Prop")?;
    // A proof in progress, or a derivation read from a document, may break
    // the rules of its logic, and the terms are sound only for one that
    // keeps them.
    if derivation
        .inferences()
        .iter()
        .any(|i| i.rule() == Rule::Open)
    {
        return Err(Unsupported::Open.into());
    }
    let unbounded = crate::Limits {
        work: None,
        ..crate::Limits::default()
    };
    derivation.check(&unbounded, |_| stop())?;
    let classical = derivation.logic() == Logic::Classical;
    let formulas = derivation.formulas();
    let mut atoms = identifiers(formulas.atom_names(), options.lemma.as_str());
    for atom in &mut atoms {
        while USED.contains(&atom.as_str()) {
            atom.push('\'');
        }
    }
    let mut certificate = Certificate {
        derivation,
        atoms,
        names: HashMap::default(),
        fresh: 0,
    };
    if options.form == Form::Standalone {
        let prelude = match &options.prelude {
            Some(prelude) => Some(prelude.as_str()),
            None if classical => Some(CLASSICAL_PRELUDE),
            None => None,
        };
        if let Some(prelude) = prelude {
            write!(out, "{}\n\n", prelude.trim_end())?;
        }
    }
    let root = derivation.inference(derivation.root());
    let mut statement = String::new();
    let mut binders = String::new();
    if !certificate.atoms.is_empty() {
        let all = certificate.atoms.join(" ");
        write!(statement, "forall {all} : Prop, ").unwrap();
        write!(binders, "({all} : Prop) ").unwrap();
    }
    for &h in &root.left {
        let name = certificate.name('h');
        let shown = certificate.formula(h);
        write!(statement, "{shown} -> ").unwrap();
        write!(binders, "({name} : {shown}) ").unwrap();
        certificate
            .names
            .entry((h, Side::Left))
            .or_default()
            .push(name);
    }
    let mut body = String::new();
    let mut closing = String::new();
    let right: Vec<String> = root.right.iter().map(|&d| certificate.formula(d)).collect();
    match right.len() {
        0 => statement.push_str("False"),
        _ if !classical => statement.push_str(&right[0]),
        n => {
            let disjunction = right.join(" \\/ ");
            statement.push_str(&disjunction);
            if n == 1 {
                let k = certificate.name('k');
                write!(body, "NNPP {} (fun {k} : ~ {} => ", right[0], right[0]).unwrap();
                certificate
                    .names
                    .entry((root.right[0], Side::Right))
                    .or_default()
                    .push(k);
            } else {
                let k = certificate.name('k');
                write!(
                    body,
                    "NNPP ({disjunction}) (fun {k} : ~ ({disjunction}) => "
                )
                .unwrap();
                for (i, &d) in root.right.iter().enumerate() {
                    let ki = certificate.name('k');
                    let mut injection = "x'".to_owned();
                    if i + 1 < n {
                        injection = format!("(or_introl {injection})");
                    }
                    for _ in 0..i {
                        injection = format!("(or_intror {injection})");
                    }
                    write!(
                        body,
                        "let {ki} : ~ {} := fun x' => {k} {injection} in ",
                        right[i]
                    )
                    .unwrap();
                    certificate
                        .names
                        .entry((d, Side::Right))
                        .or_default()
                        .push(ki);
                }
            }
            closing.push(')');
        }
    }
    // A statement without atoms or hypotheses binds nothing, and `fun =>`
    // is no term.
    let lambda = if binders.is_empty() {
        String::new()
    } else {
        format!("fun {binders}=> ")
    };
    write!(
        out,
        "Lemma {} : {statement}.\nProof.\n  exact ({lambda}{body}",
        options.lemma
    )?;
    let mut stack = vec![Task::Enter(derivation.root())];
    while let Some(task) = stack.pop() {
        match task {
            Task::Enter(id) => {
                let tasks = certificate.tasks(id);
                stack.extend(tasks.into_iter().rev());
                if stop() {
                    return Err(stopped());
                }
            }
            Task::Text(text) => out.write_str(&text)?,
            Task::Bind(binds) => {
                for (key, name) in binds {
                    certificate.names.entry(key).or_default().push(name);
                }
            }
            Task::Unbind(keys) => {
                for key in keys {
                    if let Some(names) = certificate.names.get_mut(&key) {
                        names.pop();
                    }
                }
            }
        }
    }
    write!(out, "{closing}).\nQed.\n")?;
    Ok(())
}

/// Writes the certificate that an ordinary sequent is not valid, from the
/// classical refutation of its image, as [`falsified`] does with the
/// image's assignment (an atom the image lacks false), within the default
/// `derivation_bytes`.
pub(crate) fn not_valid(
    image: &Image,
    disproof: &Disproof,
    options: &Options,
    out: &mut impl Write,
) -> Result<(), Error> {
    let Refutation::Classical(Classical { assignment }) = disproof.refutation() else {
        return Err(Unsupported::NotValid.into());
    };
    disproof.check()?;
    let linear = image.sequent();
    let value = |name: &str| {
        linear
            .find_atom(name)
            .is_some_and(|a| assignment[a.index()])
    };
    // It takes no limits: the default bound holds, as for every printer
    // without them.
    let limit = Limits::default().derivation_bytes;
    falsified(image.ordinary(), value, options, limit, out)
}

/// Writes the certificate that an ordinary sequent is false under the
/// assignment `value` gives its atoms by name: the lemma `options.lemma`
/// stating `~ (forall a b : Prop, Γ -> Δ)`, with `Γ` and `Δ` written as a
/// certificate of validity writes them. The proof instantiates every atom
/// with `True` or `False`, as `value` gives it, and applies the names of
/// a module written before the lemma, `options.lemma` and `'`, which
/// names each subformula once with its proof or refutation ([`refuted`]):
/// no search, and Rocq's time grows with the text. The assignment is checked first: it must make
/// every hypothesis true and every formula right of `⊢` false. A
/// standalone certificate starts with `options.prelude` only where one is
/// given, since it needs no library. With a `limit`, a text estimated past
/// it is refused before anything is written: the statement writes every
/// formula out, and a formula that shares its subformulas doubles its
/// text with each level.
fn falsified(
    sequent: &Sequent,
    value: impl Fn(&str) -> bool,
    options: &Options,
    limit: Option<u64>,
    out: &mut impl Write,
) -> Result<(), Error> {
    let formulas = sequent.formulas();
    // Every subformula precedes the formulas built from it.
    let mut truth: Vec<bool> = Vec::with_capacity(formulas.len());
    for id in 0..formulas.len() {
        let of = |k: NodeId| truth[k.index()];
        let node = formulas.node(NodeId(id as u32));
        let t = match node {
            Node::Atom(a) => value(&formulas.atom_names()[a as usize]),
            Node::True => true,
            Node::False => false,
            Node::Not(a) => !of(a),
            Node::And(a, b) => of(a) && of(b),
            Node::Or(a, b) => of(a) || of(b),
            Node::Implies(a, b) => !of(a) || of(b),
            Node::Iff(a, b) => of(a) == of(b),
            Node::Forall(_) | Node::Exists(_) => unreachable!("{}", crate::ordinary::REFUSED),
        };
        truth.push(t);
    }
    let holds = |id: NodeId| truth[id.index()];
    if !sequent.left().iter().all(|&h| holds(h)) || sequent.right().iter().any(|&d| holds(d)) {
        return Err(Unsupported::NotValid.into());
    }
    let mut atoms = identifiers(formulas.atom_names(), options.lemma.as_str());
    for atom in &mut atoms {
        while USED.contains(&atom.as_str()) {
            atom.push('\'');
        }
    }
    let module = format!("{}'", options.lemma);
    if let Some(limit) = limit {
        let mut counted = Counted(0);
        let last = refuted(sequent, &truth, &module, &mut counted).expect("a count never fails");
        let term = counted.0.saturating_add(last.len() as u64);
        let estimate = falsified_bytes(sequent, &atoms, options, term);
        // No text holds more than `isize::MAX` bytes, so an estimate past
        // it is refused under any limit, `u64::MAX` included.
        if estimate > limit || estimate > isize::MAX as u64 {
            return Err(Refusal::Output {
                what: "certificate",
                estimate_bytes: estimate,
                limit_bytes: limit,
                least_bytes: None,
            }
            .into());
        }
    }
    if options.form == Form::Standalone
        && let Some(prelude) = &options.prelude
    {
        write!(out, "{}\n\n", prelude.trim_end())?;
    }
    let shown = |id: NodeId| {
        let mut text = String::new();
        let negation = matches!(formulas.node(id), Node::Not(_));
        if negation {
            text.push('(');
        }
        formulas
            .write(
                &mut text,
                id,
                true,
                &ROCQ,
                |o, a| o.write_str(&atoms[a as usize]),
                |o, name| o.write_str(name),
            )
            .expect("a string takes the text");
        if negation {
            text.push(')');
        }
        text
    };
    let mut statement = String::new();
    if !atoms.is_empty() {
        write!(statement, "forall {} : Prop, ", atoms.join(" ")).expect("a string");
    }
    for &h in sequent.left() {
        write!(statement, "{} -> ", shown(h)).expect("a string");
    }
    let right: Vec<String> = sequent.right().iter().map(|&d| shown(d)).collect();
    if right.is_empty() {
        statement.push_str("False");
    } else {
        statement.push_str(&right.join(" \\/ "));
    }
    let instances: Vec<&str> = (0..atoms.len())
        .map(|a| {
            if value(&formulas.atom_names()[a]) {
                "True"
            } else {
                "False"
            }
        })
        .collect();
    let specialize = if instances.is_empty() {
        String::new()
    } else {
        format!(" specialize (H {}).", instances.join(" "))
    };
    writeln!(out, "Module {module}.")?;
    let refutation = refuted(sequent, &truth, &module, out)?;
    write!(
        out,
        "End {module}.\n\nLemma {} : ~ ({statement}).\nProof.\n  intro H.{specialize}\n  \
         exact ({refutation}).\nQed.",
        options.lemma
    )?;
    Ok(())
}

/// Writes into `out` the definitions of the module `module`, which name
/// the sequent's formulas with every atom instantiated as `truth` gives
/// it, and returns the term of `False` from `H` that uses them, by their
/// names in the module. Every formula the sequent reaches is named once, in the
/// arena's order, so its operands come first: `p'N` the closed formula,
/// and `t'N : p'N` its proof where it is true, `f'N : ~ p'N` its
/// refutation where it is false, each built from its operands' names with
/// every type given. A right side of several formulas is named the same
/// way, its disjunctions from the last. Each type Rocq checks is then a
/// name or a connective over names, and only the application of `H`
/// compares the statement's text, once. A formula is numbered from the
/// arena's end, so the numbers fall as the definitions come: Rocq took
/// some five times as long over 54 000 names numbered upwards as over the
/// same names numbered downwards. They are definitions of their
/// own, not `let`s of one term: a term of some 44 000 nested `let`s ran
/// Rocq's stack out at `Qed`.
fn refuted(
    sequent: &Sequent,
    truth: &[bool],
    module: &str,
    out: &mut impl Write,
) -> Result<String, std::fmt::Error> {
    let formulas = sequent.formulas();
    let holds = |id: NodeId| truth[id.index()];
    // The formulas the sequent reaches: every operand precedes its
    // formula, so one pass down from the last marks them.
    let mut reached = vec![false; formulas.len()];
    for &root in sequent.left().iter().chain(sequent.right()) {
        reached[root.index()] = true;
    }
    for id in (0..formulas.len()).rev() {
        if !reached[id] {
            continue;
        }
        match formulas.node(NodeId(id as u32)) {
            Node::Not(a) => reached[a.index()] = true,
            Node::And(a, b) | Node::Or(a, b) | Node::Implies(a, b) | Node::Iff(a, b) => {
                reached[a.index()] = true;
                reached[b.index()] = true;
            }
            Node::Atom(_) | Node::True | Node::False => {}
            Node::Forall(_) | Node::Exists(_) => unreachable!("{}", crate::ordinary::REFUSED),
        }
    }
    // A definition of each formula and one of its proof or refutation.
    // An empty arena reaches no formula, so `number` is never called.
    let last_id = formulas.len().saturating_sub(1);
    let number = |k: NodeId| last_id - k.index();
    let p = |k: NodeId| format!("p'{}", number(k));
    let t = |k: NodeId| format!("t'{}", number(k));
    let f = |k: NodeId| format!("f'{}", number(k));
    for id in (0..formulas.len()).filter(|&id| reached[id]) {
        let n = NodeId(id as u32);
        let (p_name, t_name, f_name) = (p(n), t(n), f(n));
        let node = formulas.node(n);
        let formula = match node {
            Node::Atom(_) | Node::True | Node::False => {
                if holds(n) { "True" } else { "False" }.to_owned()
            }
            Node::Not(a) => format!("(~ {})", p(a)),
            Node::And(a, b) => format!("({} /\\ {})", p(a), p(b)),
            Node::Or(a, b) => format!("({} \\/ {})", p(a), p(b)),
            Node::Implies(a, b) => format!("({} -> {})", p(a), p(b)),
            Node::Iff(a, b) => format!("({} <-> {})", p(a), p(b)),
            Node::Forall(_) | Node::Exists(_) => unreachable!("{}", crate::ordinary::REFUSED),
        };
        // Both directions of an equivalence, the type of its halves.
        let halves =
            |a: NodeId, b: NodeId| format!("({} -> {}) ({} -> {})", p(a), p(b), p(b), p(a));
        let proof = if holds(n) {
            let body = match node {
                Node::Atom(_) | Node::True => "I".to_owned(),
                Node::Not(a) => f(a),
                Node::And(a, b) => format!("@conj {} {} {} {}", p(a), p(b), t(a), t(b)),
                Node::Or(a, b) if holds(a) => format!("@or_introl {} {} {}", p(a), p(b), t(a)),
                Node::Or(a, b) => format!("@or_intror {} {} {}", p(a), p(b), t(b)),
                Node::Implies(a, b) if holds(b) => format!("fun _ : {} => {}", p(a), t(b)),
                Node::Implies(a, b) => {
                    format!("fun x : {} => @False_ind {} ({} x)", p(a), p(b), f(a))
                }
                Node::Iff(a, b) if holds(a) => format!(
                    "@conj {} (fun _ : {} => {}) (fun _ : {} => {})",
                    halves(a, b),
                    p(a),
                    t(b),
                    p(b),
                    t(a)
                ),
                Node::Iff(a, b) => format!(
                    "@conj {} (fun x : {} => @False_ind {} ({} x)) (fun x : {} => @False_ind {} \
                     ({} x))",
                    halves(a, b),
                    p(a),
                    p(b),
                    f(a),
                    p(b),
                    p(a),
                    f(b)
                ),
                Node::False => unreachable!("a false formula is refuted, never proved"),
                Node::Forall(_) | Node::Exists(_) => unreachable!("{}", crate::ordinary::REFUSED),
            };
            format!("Definition {t_name} : {p_name} := {body}.")
        } else {
            let body = match node {
                Node::Atom(_) | Node::False => "x".to_owned(),
                Node::Not(a) => format!("x {}", t(a)),
                Node::And(a, b) if holds(a) => format!("{} (@proj2 {} {} x)", f(b), p(a), p(b)),
                Node::And(a, b) => format!("{} (@proj1 {} {} x)", f(a), p(a), p(b)),
                Node::Or(a, b) => format!("@or_ind {} {} False {} {} x", p(a), p(b), f(a), f(b)),
                Node::Implies(a, b) => format!("{} (x {})", f(b), t(a)),
                Node::Iff(a, b) if holds(a) => {
                    format!("{} (@proj1 {} x {})", f(b), halves(a, b), t(a))
                }
                Node::Iff(a, b) => format!("{} (@proj2 {} x {})", f(a), halves(a, b), t(b)),
                Node::True => unreachable!("a true formula is proved, never refuted"),
                Node::Forall(_) | Node::Exists(_) => unreachable!("{}", crate::ordinary::REFUSED),
            };
            format!("Definition {f_name} : ~ {p_name} := fun x : {p_name} => {body}.")
        };
        writeln!(out, "Definition {p_name} : Prop := {formula}.\n{proof}")?;
    }
    // The right side, `d₀ \/ (d₁ \/ … dₘ)`, and its refutation, named
    // from the last disjunction outwards.
    let mut refutation = String::new();
    if let [rest @ .., last] = sequent.right() {
        let (mut disjunction, mut refuting) = (p(*last), f(*last));
        for (j, &d) in rest.iter().enumerate().rev() {
            let (r, g) = (format!("r'{j}"), format!("g'{j}"));
            writeln!(
                out,
                "Definition {r} : Prop := ({} \\/ {disjunction}).\nDefinition {g} : ~ {r} := fun x : \
                 {r} => @or_ind {} {disjunction} False {} {refuting} x.",
                p(d),
                p(d),
                f(d)
            )?;
            (disjunction, refuting) = (r, g);
        }
        refutation = format!("{module}.{refuting} (");
    }
    let mut last = format!("{refutation}H");
    for &h in sequent.left() {
        write!(last, " {module}.{}", t(h)).expect("a string");
    }
    if !refutation.is_empty() {
        last.push(')');
    }
    Ok(last)
}

/// A writer that counts the bytes it is given and keeps none.
struct Counted(u64);

impl Write for Counted {
    /// Counts the text's bytes.
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        self.0 = self.0.saturating_add(text.len() as u64);
        Ok(())
    }
}

/// Returns at least the bytes of [`falsified`]'s text for `sequent`, its
/// atoms named `atoms` and its module's definitions and proof term of
/// `term` bytes, counted by writing them: the statement, each formula
/// counted from its operands' (no formula is written twice the same way,
/// so the count of a shared operand is added at each use) with its
/// symbol, its spaces and two brackets; each atom bound and instantiated;
/// the module's and the lemma's frame.
fn falsified_bytes(sequent: &Sequent, atoms: &[String], options: &Options, term: u64) -> u64 {
    let formulas = sequent.formulas();
    let lemma = options.lemma.as_str().len() as u64;
    let mut bytes: Vec<u64> = Vec::with_capacity(formulas.len());
    for id in 0..formulas.len() {
        let of = |k: NodeId| bytes[k.index()];
        let b = match formulas.node(NodeId(id as u32)) {
            Node::Atom(a) => atoms[a as usize].len() as u64,
            Node::True | Node::False => 5,
            // `(~ A)`.
            Node::Not(a) => of(a).saturating_add(4),
            // `(A <-> B)`, the longest symbol.
            Node::And(a, b) | Node::Or(a, b) | Node::Implies(a, b) | Node::Iff(a, b) => {
                of(a).saturating_add(of(b)).saturating_add(7)
            }
            Node::Forall(_) | Node::Exists(_) => unreachable!("{}", crate::ordinary::REFUSED),
        };
        bytes.push(b);
    }
    // Each formula of the sequent with its separator and the brackets of a
    // negation.
    let sides = sequent
        .left()
        .iter()
        .chain(sequent.right())
        .fold(0u64, |sum, id| {
            sum.saturating_add(bytes[id.index()]).saturating_add(6)
        });
    let names = atoms
        .iter()
        .fold(0u64, |sum, a| sum.saturating_add(a.len() as u64 + 7));
    let prelude = match (&options.form, &options.prelude) {
        (Form::Standalone, Some(prelude)) => prelude.len() as u64 + 2,
        _ => 0,
    };
    sides
        .saturating_add(term)
        .saturating_add(names)
        .saturating_add(prelude)
        .saturating_add(lemma.saturating_mul(3))
        .saturating_add(FRAME)
}

/// The bytes of [`falsified`]'s text that [`falsified_bytes`] counts in no
/// other part, with room: the module's `Module` and `End` lines, `Lemma …
/// : ~ (forall … : Prop, …).`, `Proof.`, `intro H.`, ` specialize (H …).`,
/// `exact (…).`, `Qed.`, and `False` for nothing right of `⊢`, 103 bytes.
const FRAME: u64 = 128;

/// Writes the certificate that an ordinary sequent is not valid, from a
/// countermodel, after checking it in `logic` under `limits`: in
/// intuitionistic and minimal logic the lemma `options.lemma` stating
/// `~ lj (atom := string) R [Γ] C` over deduxit's library (`R`
/// `intuitionistic` or `minimal`, `C` `bot` where nothing is right of
/// `⊢`), proved by `kripke_refutation` applied to the model as data and
/// its world, which the library's `refutes` checks by `vm_compute`; in
/// classical logic, where the model is one world, the certificate over
/// `Prop` of that world's assignment ([`falsified`]). The text is refused
/// past `limits.derivation_bytes` before anything is written, and the
/// order's closure, which it lists, within `limits.work` steps; `stop` is
/// asked once per world and every [`Closure::POLL`] steps of the closure.
pub(crate) fn countermodel(
    countermodel: &Countermodel,
    logic: Logic,
    options: &Options,
    limits: &Limits,
    out: &mut impl Write,
    mut stop: impl FnMut(Progress) -> bool,
) -> Result<(), Error> {
    countermodel.check(logic, limits, &mut stop)?;
    let (sequent, model) = (&countermodel.sequent, &countermodel.model);
    let rules = match logic {
        Logic::Classical => {
            let world = &model.worlds[model.world as usize];
            let value = |name: &str| world.atoms.iter().any(|a| a == name);
            return falsified(sequent, value, options, limits.derivation_bytes, out);
        }
        Logic::Intuitionistic => "intuitionistic",
        Logic::Minimal => "minimal",
    };
    let mut closure = Closure::new(
        model.worlds.iter().map(|w| w.arrows.as_slice()).collect(),
        limits,
    );
    // The bytes of the text, counted before any of it is written.
    let formulas = sequent.formulas();
    let mut bytes: Vec<u64> = Vec::with_capacity(formulas.len());
    for id in 0..formulas.len() {
        let of = |k: NodeId| bytes[k.index()];
        let b = match formulas.node(NodeId(id as u32)) {
            Node::Atom(a) => (formulas.atom_names()[a as usize].len() as u64)
                .saturating_mul(2)
                .saturating_add(9),
            Node::True | Node::False => 5,
            Node::Not(a) => of(a).saturating_add(7),
            Node::And(a, b) | Node::Or(a, b) | Node::Implies(a, b) | Node::Iff(a, b) => {
                of(a).saturating_add(of(b)).saturating_add(10)
            }
            Node::Forall(_) | Node::Exists(_) => unreachable!("{}", crate::ordinary::REFUSED),
        };
        bytes.push(b);
    }
    let mut estimate = sequent
        .left()
        .iter()
        .chain(sequent.right())
        .fold(400u64, |sum, id| {
            sum.saturating_add(bytes[id.index()].saturating_add(2))
        });
    let digits = model.worlds.len().to_string().len() as u64 + 2;
    for (w, world) in model.worlds.iter().enumerate() {
        if stop(Progress::new(Phase::Write, 1, w as u64 + 1)) {
            return Err(stopped());
        }
        let above = closure.above(w, &mut stop)?.len() as u64;
        let atoms = world
            .atoms
            .iter()
            .fold(4u64, |sum, a| sum.saturating_add(a.len() as u64 * 2 + 4));
        estimate = estimate
            .saturating_add(above.saturating_mul(digits))
            .saturating_add(atoms)
            .saturating_add(digits + 4);
        if let Some(limit) = limits.derivation_bytes
            && estimate > limit
        {
            return Err(Refusal::Output {
                what: "certificate",
                estimate_bytes: estimate,
                limit_bytes: limit,
                least_bytes: None,
            }
            .into());
        }
    }
    // The estimate's searches took every step the writing takes again,
    // within the bound: the text is not cut short by it.
    closure.left = closure.limit;
    if options.form == Form::Standalone {
        let prelude = options.prelude.as_deref().unwrap_or(DEDUXIT_KRIPKE_PRELUDE);
        write!(out, "{}\n\n", prelude.trim_end())?;
    }
    let mut text = String::new();
    let hypotheses: Vec<String> = sequent
        .left()
        .iter()
        .map(|&h| {
            text.clear();
            formula(sequent, &mut text, h, false);
            text.clone()
        })
        .collect();
    text.clear();
    match sequent.right().first() {
        Some(&c) => formula(sequent, &mut text, c, true),
        None => text.push_str(library::ordinary(Node::False)),
    }
    write!(
        out,
        "Lemma {} : ~ lj (atom := string) {rules} [{}] {text}.\nProof.\n  apply (kripke_refutation \
         String.eqb String.eqb_spec {rules}\n    {{| later := [",
        options.lemma,
        hypotheses.join("; "),
    )?;
    for w in 0..model.worlds.len() {
        if stop(Progress::new(Phase::Write, 1, w as u64 + 1)) {
            return Err(stopped());
        }
        if w > 0 {
            out.write_str("; ")?;
        }
        out.write_char('[')?;
        for (n, v) in closure.above(w, &mut stop)?.iter().enumerate() {
            if n > 0 {
                out.write_str("; ")?;
            }
            write!(out, "{v}")?;
        }
        out.write_char(']')?;
    }
    out.write_str("];\n       atoms := [")?;
    for (w, world) in model.worlds.iter().enumerate() {
        if w > 0 {
            out.write_str("; ")?;
        }
        out.write_char('[')?;
        for (n, a) in world.atoms.iter().enumerate() {
            if n > 0 {
                out.write_str("; ")?;
            }
            out.write_str(&string(a))?;
        }
        out.write_char(']')?;
    }
    out.write_str("];\n       absurd := [")?;
    let absurd: Vec<String> = (0..model.worlds.len())
        .filter(|&w| model.worlds[w].falsity)
        .map(|w| w.to_string())
        .collect();
    write!(
        out,
        "{}] |}} {}).\n  vm_compute. reflexivity.\nQed.",
        absurd.join("; "),
        model.world
    )?;
    Ok(())
}

/// The worlds above each world of a model, by a search along its arrows
/// from that world, within a bound of steps.
pub(super) struct Closure<'a> {
    /// Each world's arrows.
    arrows: Vec<&'a [u32]>,
    /// The search that last reached each world.
    seen: Vec<u32>,
    /// The current search's mark, never 0.
    mark: u32,
    /// The worlds to search from.
    stack: Vec<u32>,
    /// The worlds above the last world asked, in order.
    above: Vec<u32>,
    /// The steps left, or `None` without a bound.
    pub(super) left: Option<u64>,
    /// The bound of steps.
    pub(super) limit: Option<u64>,
    /// The steps taken.
    steps: u64,
}

impl<'a> Closure<'a> {
    /// The steps between two polls of the stop.
    const POLL: u64 = 1024;

    /// Returns the search over the worlds with these arrows, bounded by
    /// `limits.work`.
    pub(super) fn new(arrows: Vec<&'a [u32]>, limits: &Limits) -> Self {
        Self {
            seen: vec![0; arrows.len()],
            arrows,
            mark: 0,
            stack: Vec::new(),
            above: Vec::new(),
            left: limits.work,
            limit: limits.work,
            steps: 0,
        }
    }

    /// Returns the worlds strictly above `w`, in increasing order; the
    /// model's arrows were checked to go round nowhere. `stop` is asked
    /// every [`Self::POLL`] steps, since one world's search may be long.
    pub(super) fn above(
        &mut self,
        w: usize,
        stop: &mut impl FnMut(Progress) -> bool,
    ) -> Result<&[u32], Error> {
        // Each search has its own mark, so a world reached by an earlier
        // search counts as unreached.
        if self.mark == u32::MAX {
            self.seen.fill(0);
            self.mark = 0;
        }
        self.mark += 1;
        let mark = self.mark;
        self.above.clear();
        self.stack.clear();
        self.stack.push(w as u32);
        while let Some(u) = self.stack.pop() {
            for &v in self.arrows[u as usize] {
                self.steps += 1;
                if self.steps.is_multiple_of(Self::POLL)
                    && stop(Progress::new(Phase::Write, Self::POLL, self.steps))
                {
                    return Err(stopped());
                }
                if let Some(left) = &mut self.left {
                    *left = left
                        .checked_sub(1)
                        .ok_or(Refusal::work(self.limit.unwrap_or(0)))?;
                }
                if self.seen[v as usize] != mark {
                    self.seen[v as usize] = mark;
                    self.above.push(v);
                    self.stack.push(v);
                }
            }
        }
        self.above.sort_unstable();
        Ok(&self.above)
    }
}

/// Writes the formula `id` in the constructors of the library's
/// `Deduxit.Intuitionistic`, in brackets if `argument` is set and it is
/// an application.
fn formula(sequent: &Sequent, out: &mut String, id: NodeId, argument: bool) {
    let formulas = sequent.formulas();
    for visit in Stops::new(id, argument, |k| formulas.node(k).operands()) {
        match visit {
            Stop::Enter(k, argument) => {
                let node = formulas.node(k);
                if argument && !matches!(node, Node::True | Node::False) {
                    out.push('(');
                }
                assert!(
                    !matches!(node, Node::Forall(_) | Node::Exists(_)),
                    "{}",
                    crate::ordinary::REFUSED
                );
                out.push_str(library::ordinary(node));
                match node {
                    // A leaf has no exit, so its bracket closes here.
                    Node::Atom(a) => {
                        out.push(' ');
                        out.push_str(&string(&formulas.atom_names()[a as usize]));
                        if argument {
                            out.push(')');
                        }
                    }
                    Node::True | Node::False => {}
                    Node::Not(_)
                    | Node::And(..)
                    | Node::Or(..)
                    | Node::Implies(..)
                    | Node::Iff(..)
                    | Node::Forall(_)
                    | Node::Exists(_) => out.push(' '),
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

#[cfg(test)]
mod tests {
    use super::{Countermodel, Formulas, Logic, Node, Options, Sequent};
    use crate::kripke::{Model, World};
    use crate::{Error, Limits, Refusal};

    /// The certificate that a sequent is not valid stays within the bytes
    /// estimated for it, on a sequent that proves and refutes every
    /// connective each way the script can.
    #[test]
    fn a_not_valid_certificate_keeps_to_its_estimate() {
        let mut formulas = Formulas::default();
        let (p, q) = (
            formulas.atom("p").expect("an atom"),
            formulas.atom("q").expect("an atom"),
        );
        let mut add = |node| formulas.add(node).expect("a formula");
        let (t, f) = (add(Node::True), add(Node::False));
        let hypotheses = vec![
            p,
            t,
            add(Node::Not(q)),
            add(Node::And(p, t)),
            add(Node::Or(q, p)),
            add(Node::Or(p, q)),
            add(Node::Implies(q, p)),
            add(Node::Implies(q, q)),
            add(Node::Iff(p, p)),
            add(Node::Iff(q, f)),
        ];
        let right = vec![
            q,
            f,
            add(Node::Not(p)),
            add(Node::And(p, q)),
            add(Node::Or(q, f)),
            add(Node::Implies(p, q)),
            add(Node::Iff(p, q)),
            add(Node::Iff(q, p)),
        ];
        let sequent = Sequent::new(formulas, hypotheses, right).expect("a sequent");
        let options = Options::default();
        // The text, and the estimate a limit of no bytes refuses it with.
        let written = |sequent: &Sequent| {
            let mut text = String::new();
            super::falsified(sequent, |name| name == "p", &options, None, &mut text)
                .expect("a certificate");
            let refused = super::falsified(
                sequent,
                |name| name == "p",
                &options,
                Some(0),
                &mut String::new(),
            );
            let Err(Error::Refused(Refusal::Output { estimate_bytes, .. })) = refused else {
                panic!("refused at no bytes: {refused:?}");
            };
            (text.len() as u64, estimate_bytes)
        };
        let (bytes, estimate) = written(&sequent);
        assert!(bytes <= estimate, "{bytes} > {estimate}");

        // The frame with the least room: one hypothesis and nothing right
        // of `⊢`; and the empty sequent, whose arena is empty.
        let mut formulas = Formulas::default();
        let a = formulas.atom("a").expect("an atom");
        let not = formulas.add(Node::Not(a)).expect("a formula");
        for sequent in [
            Sequent::new(formulas, vec![not], vec![]).expect("a sequent"),
            Sequent::new(Formulas::default(), vec![], vec![]).expect("a sequent"),
        ] {
            let (bytes, estimate) = written(&sequent);
            assert!(bytes <= estimate, "{bytes} > {estimate}");
        }

        // The definitions are counted, the statement estimated: on a
        // sequent of every connective proved and refuted beside a
        // hypothesis of 10⁵ negations (so its names have six digits), the
        // estimate holds the text and is less than twice it.
        let mut formulas = Formulas::default();
        let (p, q) = (
            formulas.atom("p").expect("an atom"),
            formulas.atom("q").expect("an atom"),
        );
        let mut add = |node| formulas.add(node).expect("a formula");
        let padding = (0..100_000).fold(p, |below, _| add(Node::Not(below)));
        let (t, f) = (add(Node::True), add(Node::False));
        let both = [p, q, t, f, add(Node::Not(q)), add(Node::Not(p))];
        let mut hypotheses = vec![padding];
        for &a in &both {
            for &b in &both {
                for node in [
                    Node::And(a, b),
                    Node::Or(a, b),
                    Node::Implies(a, b),
                    Node::Iff(a, b),
                ] {
                    let id = add(node);
                    let not = add(Node::Not(id));
                    hypotheses.push(add(Node::Or(id, not)));
                }
            }
        }
        let sequent = Sequent::new(formulas, hypotheses, vec![q, f]).expect("a sequent");
        let (bytes, estimate) = written(&sequent);
        assert!(
            bytes <= estimate && estimate < 2 * bytes,
            "{bytes} against {estimate}"
        );
    }

    /// A classical countermodel's certificate writes its formulas out, and
    /// a formula that shares its subformulas doubles its text with each
    /// level: sixty levels would be a text of exabytes, estimated past
    /// `isize::MAX`, which the bound refuses before anything is written,
    /// even the largest bound.
    #[test]
    fn a_classical_countermodel_keeps_to_the_bound() {
        let mut formulas = Formulas::default();
        let mut formula = formulas.atom("p").expect("an atom");
        for _ in 0..60 {
            formula = formulas
                .add(Node::And(formula, formula))
                .expect("a conjunction");
        }
        let sequent = Sequent::new(formulas, Vec::new(), vec![formula]).expect("a sequent");
        let countermodel = Countermodel {
            sequent,
            model: Model {
                worlds: vec![World::default()],
                world: 0,
            },
        };
        for bound in [1 << 20, u64::MAX] {
            let limits = Limits::default()
                .with_occurrences(None)
                .with_derivation_bytes(Some(bound));
            let mut text = String::new();
            let refused = super::countermodel(
                &countermodel,
                Logic::Classical,
                &Options::default(),
                &limits,
                &mut text,
                |_| false,
            );
            assert!(
                matches!(
                    refused,
                    Err(Error::Refused(Refusal::Output { limit_bytes, .. })) if limit_bytes == bound
                ),
                "{refused:?}"
            );
            assert_eq!(text, "");
        }
    }
}
