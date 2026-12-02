// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The classical refuter: it looks for an assignment of truth values to
//! the atoms under which a goal's classical reading is false.
//!
//! The reading erases `!` and `?`, reads `⊗` and `&` as "and", `⅋` and
//! `⊕` as "or", `1` and `⊤` as true, `⊥` and `0` as false and `~a` as
//! "not a", and a sequent as the disjunction of its formulas. Every rule
//! of linear logic, in every mode, derives a tautology from tautologies:
//! Mix and weakening add a disjunct, and contraction repeats one. An
//! intuitionistic sequent's one-sided form reads as its implication. So
//! an assignment that falsifies a goal's reading proves it unprovable.
//!
//! The refuter runs after a search that did not prove the goal. It
//! backtracks over the goal's atoms in the order of their indices, trying
//! false before true. At every step it evaluates the reading in three
//! values, and it backs off where the reading is already true. Where the
//! reading is still open it propagates what falsity needs: every member
//! false, both sides of an "or", the open side of an "and" whose other
//! side is true, and so the value of a literal so needed; each such value
//! holds in every falsifying extension of the step. It decides only atoms
//! that an open term still holds, the others ending false. So the first
//! assignment found is the one the backtracking alone would find, the
//! least in that order. Its work is bounded, one unit per term evaluated
//! or visited by the propagation, and so is its memory, by the account.

use super::refutation::Classical;
use crate::limits::{Phase, Progress};
use crate::linear::occurrences::{Forest, OccId};
use crate::linear::sequents::{Node, NodeId};
use crate::memory::{Account, Charged};

/// A truth value of three: the reading under a partial assignment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Value {
    /// False under every extension of the assignment.
    False,
    /// True under every extension.
    True,
    /// Not yet decided.
    Open,
}

impl Value {
    /// Returns the value of a conjunction.
    const fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::False, _) | (_, Self::False) => Self::False,
            (Self::True, Self::True) => Self::True,
            _ => Self::Open,
        }
    }

    /// Returns the value of a disjunction.
    const fn or(self, other: Self) -> Self {
        match (self, other) {
            (Self::True, _) | (_, Self::True) => Self::True,
            (Self::False, Self::False) => Self::False,
            _ => Self::Open,
        }
    }
}

/// The terms a goal reaches, and what the refuter keeps of them.
struct Reached {
    /// The goal's terms.
    members: Vec<NodeId>,
    /// The terms reached, in the arena's order: every term names only
    /// terms before it, so this order evaluates operands first.
    order: Vec<u32>,
    /// The atoms that occur, by index.
    decided: Vec<usize>,
    /// One past the largest term index reached.
    width: usize,
}

impl Reached {
    /// Returns the terms the goal (`goal`'s occurrences of `forest`)
    /// reaches.
    fn of(forest: &Forest, goal: &[OccId]) -> Self {
        let terms = forest.sequent().nodes();
        let members: Vec<NodeId> = goal.iter().map(|&o| forest.node(o)).collect();
        let width = members.iter().map(|t| t.index() + 1).max().unwrap_or(0);
        let atoms = forest.sequent().atom_names().len();
        let mut reached = vec![false; width];
        for t in &members {
            reached[t.index()] = true;
        }
        // At most every term below the goal, charged so: no growth past it.
        let mut order = Vec::with_capacity(width);
        let mut occurs = vec![false; atoms];
        for i in (0..width).rev() {
            if !reached[i] {
                continue;
            }
            let term = terms[i];
            for sub in term.operands() {
                reached[sub.index()] = true;
            }
            if let Some(atom) = term.atom() {
                occurs[atom.index()] = true;
            }
            order.push(i as u32);
        }
        order.reverse();
        let mut decided = Vec::with_capacity(atoms);
        decided.extend((0..atoms).filter(|&a| occurs[a]));
        Self {
            members,
            order,
            decided,
            width,
        }
    }
}

/// Returns an assignment under which the classical reading of the goal
/// (`goal`'s occurrences of `forest`) is false, one value per atom of the
/// sequent by index: the least such in the order the backtracking tries
/// them (the atoms by index, false before true).
///
/// Returns `None` when the reading is a tautology, when the search would
/// pass `work` units (one per term evaluated or visited by the
/// propagation, so zero switches it off), when its buffers do not fit
/// `account`, when `stop` says so, or for a forest with a quantifier.
/// `stop` is asked at each pass with that pass's units and the units done
/// before it: before an evaluation, after a propagation (whose units are
/// known once it has run).
pub(crate) fn refute(
    forest: &Forest,
    goal: &[OccId],
    work: u64,
    account: &Account,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> Option<Classical> {
    search(forest, goal, work, account, stop).0
}

/// What [`refute`] answers, and the units it did.
fn search(
    forest: &Forest,
    goal: &[OccId],
    work: u64,
    account: &Account,
    stop: &mut dyn FnMut(Progress) -> bool,
) -> (Option<Classical>, u64) {
    // A first-order countermodel needs a domain, which an assignment of
    // truth values to atoms is not.
    if forest.has_binders() {
        return (None, 0);
    }
    let sequent = forest.sequent();
    let terms = sequent.nodes();
    let atoms = sequent.atom_names().len();
    let width = goal
        .iter()
        .map(|&o| forest.node(o).index() + 1)
        .max()
        .unwrap_or(0);
    // The bytes held, each buffer made at its full size so that none grows
    // past what is charged: per term of the arena below the goal, one for
    // its mark, one for its value, one for what the propagation marked of
    // it, four for the order of the terms reached, four for the list of
    // the terms the propagation marked and sixteen for two entries of its
    // stack; per member of the goal four for its term and eight for an
    // entry of the stack; per atom two for its value and whether it occurs,
    // eight for the atoms that do, and an entry of the trail (eight) and of
    // the decisions (twenty-four).
    let bytes = width * 27 + goal.len() * 12 + atoms * 42;
    if !account.fits(bytes) {
        return (None, 0);
    }
    let mut held = Charged::new(account);
    held.charge(bytes);
    let Reached {
        members,
        order,
        decided,
        width,
    } = Reached::of(forest, goal);
    // An evaluation visits every term reached and every member, which may
    // name one term many times; a propagation visits each open term at
    // most twice and every member.
    let cost = ((order.len() + members.len()) as u64).max(1);
    let most = (order.len() as u64 * 2 + members.len() as u64).max(1);
    let mut assigned: Vec<Option<bool>> = vec![None; atoms];
    let mut values = vec![Value::Open; width];
    let mut marks = Marks {
        mark: vec![Mark::Unseen; width],
        touched: Vec::with_capacity(width),
        stack: Vec::with_capacity(width * 2 + members.len()),
    };
    // The atoms the propagation gave a value, in the order it did, and per
    // decision its atom, whether it was tried true too, and the trail's
    // length when it was made.
    let mut trail: Vec<usize> = Vec::with_capacity(decided.len());
    let mut decisions: Vec<(usize, bool, usize)> = Vec::with_capacity(decided.len());
    let mut done: u64 = 0;
    // Whether a pass of at most `units` keeps `done` within `work`,
    // `u64::MAX` included.
    let fits = |done: u64, units: u64| done.checked_add(units).is_some_and(|after| after <= work);
    loop {
        let (value, candidate) = loop {
            // The stop is told each pass's own units: an evaluation's
            // before it, a propagation's (known only once it has run, its
            // most checked against the bound before) after it.
            if !fits(done, cost) || stop(Progress::new(Phase::Refute, cost, done)) {
                return (None, done);
            }
            done += cost;
            let value = evaluate(terms, &order, &members, &assigned, &mut values);
            if value != Value::Open {
                break (value, None);
            }
            if !fits(done, most) {
                return (None, done);
            }
            let (forced, units, candidate) = propagate(
                terms,
                &members,
                &values,
                &mut marks,
                &mut assigned,
                &mut trail,
            );
            if stop(Progress::new(Phase::Refute, units, done)) {
                return (None, done + units);
            }
            done += units;
            match forced {
                Forced::Nothing => break (Value::Open, candidate),
                Forced::Values => {}
                Forced::Conflict => break (Value::True, None),
            }
        };
        match value {
            Value::False => {
                let assignment = assigned.iter().map(|v| v.unwrap_or(false)).collect();
                return (Some(Classical { assignment }), done);
            }
            Value::Open => {
                // An open reading has an open literal below an open member.
                let Some(atom) = candidate else {
                    return (None, done);
                };
                decisions.push((atom, false, trail.len()));
                assigned[atom] = Some(false);
            }
            Value::True => loop {
                let Some(decision) = decisions.last_mut() else {
                    return (None, done);
                };
                for atom in trail.drain(decision.2..) {
                    assigned[atom] = None;
                }
                if decision.1 {
                    assigned[decision.0] = None;
                    decisions.pop();
                } else {
                    decision.1 = true;
                    assigned[decision.0] = Some(true);
                    break;
                }
            },
        }
    }
}

/// What a propagation did.
enum Forced {
    /// It gave no atom a value.
    Nothing,
    /// It gave atoms the values falsity needs of them.
    Values,
    /// Falsity needs an atom both false and true: the reading is true
    /// under every extension.
    Conflict,
}

/// How far a propagation has seen a term.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    /// Not reached.
    Unseen,
    /// Reached as open, needed by no parent seen so far.
    Open,
    /// Needed false.
    Needed,
}

/// The propagation's buffers, kept between passes: a mark per term, the
/// terms it marked (to clear them), and its stack of terms to visit with
/// whether they are needed false.
struct Marks {
    /// The mark of each term.
    mark: Vec<Mark>,
    /// The terms marked by the last pass.
    touched: Vec<u32>,
    /// The terms to visit.
    stack: Vec<(u32, bool)>,
}

/// Walks the open terms below the open members and gives every atom
/// without a value the value the reading's falsity needs of it, pushing
/// it on `trail`: every member is needed false, both operands of a
/// needed "or", the operand of a needed "and" whose other operand is true
/// (in `values`, the evaluation before the pass: a value only grows more
/// defined, so a true operand stays true), and a needed literal is false.
/// A term is marked when it is pushed and pushed again only when it
/// becomes needed, so each is visited at most twice. Returns what it did,
/// the terms it visited, and the least atom of an open literal it saw not
/// needed: the atom to decide next where it forced nothing. An atom no
/// open term holds cannot change the reading under any extension, so
/// leaving it out of the decisions (it ends false) keeps the answer the
/// least.
fn propagate(
    terms: &[Node],
    members: &[NodeId],
    values: &[Value],
    marks: &mut Marks,
    assigned: &mut [Option<bool>],
    trail: &mut Vec<usize>,
) -> (Forced, u64, Option<usize>) {
    let Marks {
        mark,
        touched,
        stack,
    } = marks;
    for &i in touched.iter() {
        mark[i as usize] = Mark::Unseen;
    }
    touched.clear();
    stack.clear();
    // Pushes an open term, needed or not, where that marks it further.
    let mut push = |t: NodeId, needed: bool, mark: &mut [Mark], stack: &mut Vec<(u32, bool)>| {
        let i = t.index();
        if values[i] != Value::Open {
            return;
        }
        let to = if needed { Mark::Needed } else { Mark::Open };
        match (mark[i], to) {
            (Mark::Unseen, _) | (Mark::Open, Mark::Needed) => {
                if mark[i] == Mark::Unseen {
                    touched.push(i as u32);
                }
                mark[i] = to;
                stack.push((i as u32, needed));
            }
            _ => {}
        }
    };
    for &t in members {
        push(t, true, mark, stack);
    }
    let (mut forced, mut units, mut candidate) = (false, 0u64, None::<usize>);
    while let Some((i, needed)) = stack.pop() {
        units += 1;
        let i = i as usize;
        let literal = match terms[i] {
            Node::Atom(a) => Some((a.index(), false)),
            Node::DualAtom(a) => Some((a.index(), true)),
            Node::Par(k, l) | Node::Plus(k, l) => {
                push(k, needed, mark, stack);
                push(l, needed, mark, stack);
                None
            }
            Node::Tensor(k, l) | Node::With(k, l) => {
                let (vk, vl) = (values[k.index()], values[l.index()]);
                push(k, needed && vl == Value::True, mark, stack);
                push(l, needed && vk == Value::True, mark, stack);
                None
            }
            Node::Bang(k) | Node::Quest(k) => {
                push(k, needed, mark, stack);
                None
            }
            // A unit is never open, so never pushed.
            Node::One | Node::Top | Node::Bot | Node::Zero => None,
            Node::Forall(_) | Node::Exists(_) => {
                unreachable!("the classical refuter refuses a sequent with a binder")
            }
        };
        let Some((atom, dual)) = literal else {
            continue;
        };
        // A needed literal is false: its atom false, a dual atom's true.
        match (needed, assigned[atom]) {
            (true, None) => {
                assigned[atom] = Some(dual);
                trail.push(atom);
                forced = true;
            }
            (true, Some(had)) if had != dual => return (Forced::Conflict, units, None),
            (true, Some(_)) => {}
            (false, None) => candidate = Some(candidate.map_or(atom, |c| c.min(atom))),
            (false, Some(_)) => {}
        }
    }
    let forced = if forced {
        Forced::Values
    } else {
        Forced::Nothing
    };
    (forced, units, candidate)
}

/// The refuter before the propagation, kept for the tests to hold the
/// propagation to: the least falsifying assignment in the same order, by
/// backtracking alone, and the units it did.
#[cfg(all(feature = "search", test, feature = "parse"))]
fn plain(forest: &Forest, goal: &[OccId], work: u64) -> (Option<Classical>, u64) {
    let terms = forest.sequent().nodes();
    let atoms = forest.sequent().atom_names().len();
    let Reached {
        members,
        order,
        decided,
        width,
    } = Reached::of(forest, goal);
    let cost = ((order.len() + members.len()) as u64).max(1);
    let mut assigned: Vec<Option<bool>> = vec![None; atoms];
    let mut values = vec![Value::Open; width];
    let mut depth = 0;
    let mut both = vec![false; decided.len()];
    let mut done: u64 = 0;
    loop {
        if done.saturating_add(cost) > work {
            return (None, done);
        }
        done += cost;
        match evaluate(terms, &order, &members, &assigned, &mut values) {
            Value::False => {
                let assignment = assigned.iter().map(|v| v.unwrap_or(false)).collect();
                return (Some(Classical { assignment }), done);
            }
            Value::Open => {
                assigned[decided[depth]] = Some(false);
                both[depth] = false;
                depth += 1;
                continue;
            }
            Value::True => {}
        }
        loop {
            if depth == 0 {
                return (None, done);
            }
            depth -= 1;
            if both[depth] {
                assigned[decided[depth]] = None;
            } else {
                assigned[decided[depth]] = Some(true);
                both[depth] = true;
                depth += 1;
                break;
            }
        }
    }
}

/// Returns the reading of the goal whose terms are `members` under the
/// partial assignment `assigned`, evaluating the terms of `order` (the
/// terms the goal reaches, operands first) into `values`.
fn evaluate(
    terms: &[Node],
    order: &[u32],
    members: &[NodeId],
    assigned: &[Option<bool>],
    values: &mut [Value],
) -> Value {
    let of = |v: Option<bool>| match v {
        Some(true) => Value::True,
        Some(false) => Value::False,
        None => Value::Open,
    };
    for &i in order {
        let i = i as usize;
        values[i] = match terms[i] {
            Node::Atom(a) => of(assigned[a.index()]),
            Node::DualAtom(a) => of(assigned[a.index()].map(|v| !v)),
            Node::One | Node::Top => Value::True,
            Node::Bot | Node::Zero => Value::False,
            Node::Tensor(k, l) | Node::With(k, l) => values[k.index()].and(values[l.index()]),
            Node::Par(k, l) | Node::Plus(k, l) => values[k.index()].or(values[l.index()]),
            Node::Bang(k) | Node::Quest(k) => values[k.index()],
            Node::Forall(_) | Node::Exists(_) => {
                unreachable!("the classical refuter refuses a sequent with a binder")
            }
        };
    }
    members
        .iter()
        .fold(Value::False, |reading, t| reading.or(values[t.index()]))
}

#[cfg(all(feature = "search", test, feature = "parse"))]
mod tests {
    use super::*;
    use crate::linear::Sequent;

    /// Returns what the refuter finds for the roots of `input`.
    fn refuted(input: &str, work: u64) -> Option<Vec<bool>> {
        let sequent: Sequent = input.parse().unwrap();
        let forest = Forest::new(&sequent).unwrap();
        let account = Account::new(None);
        refute(&forest, forest.roots(), work, &account, &mut |_| false).map(|c| c.assignment)
    }

    /// A falsifying assignment is found where one exists, false tried
    /// first, a tautology is answered with none, and the bound and the
    /// stop give up.
    #[test]
    fn finds_an_assignment_within_its_bound() {
        assert_eq!(refuted("a |- b", 100), Some(vec![true, false]));
        assert_eq!(refuted("|- a, ~a", 100), None);
        assert_eq!(refuted("|- !(a -o b) -o ?a -o b", 100), None);
        assert_eq!(refuted("|- a * b, bot", 100), Some(vec![false, false]));
        assert_eq!(refuted("|- a * b, bot", 0), None);
        let sequent: Sequent = "a |- b".parse().unwrap();
        let forest = Forest::new(&sequent).unwrap();
        let account = Account::new(None);
        assert!(refute(&forest, forest.roots(), 100, &account, &mut |_| true).is_none());
        // The largest bound, and buffers that do not fit the account.
        assert_eq!(refuted("a |- b", u64::MAX), Some(vec![true, false]));
        let small = Account::new(Some(1));
        assert!(refute(&forest, forest.roots(), 100, &small, &mut |_| false).is_none());
        assert_eq!(small.used(), 0);
    }

    /// The propagation finds what the backtracking alone finds, the least
    /// falsifying assignment or none, on random sequents of every
    /// connective and unit, and on the shape where it pays, a falsity
    /// needing a false literal in each of many triples, in fewer units.
    #[test]
    fn propagation_finds_what_backtracking_finds() {
        let mut state: u64 = 0x5eed_c1a5_51ca_1d0e;
        let mut next = move |n: u64| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) % n
        };
        let (mut same, mut refuted, mut fewer) = (0, 0, 0);
        for round in 0..400 {
            // Random sequents of every connective, written fully bracketed.
            let members = 1 + next(3);
            let text = format!(
                "|- {}",
                (0..members)
                    .map(|_| random_formula(3, &mut next))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            let sequent: Sequent = text.parse().unwrap_or_else(|e| panic!("{text}: {e}"));
            let forest = Forest::new(&sequent).unwrap();
            let account = Account::new(None);
            let (found, _) = search(&forest, forest.roots(), u64::MAX, &account, &mut |_| false);
            let (expected, _) = plain(&forest, forest.roots(), u64::MAX);
            assert_eq!(
                found.as_ref().map(|c| &c.assignment),
                expected.as_ref().map(|c| &c.assignment),
                "round {round}: {text}"
            );
            same += 1;
            refuted += usize::from(found.is_some());
        }
        // Triples of literals, each needing one false: random 3-SAT.
        for round in 0..40 {
            let text = format!(
                "|- {}",
                (0..48)
                    .map(|_| {
                        let lit = |next: &mut dyn FnMut(u64) -> u64| {
                            let neg = if next(2) == 0 { "~" } else { "" };
                            format!("{neg}a{}", next(14))
                        };
                        format!(
                            "?({} * {} * {})",
                            lit(&mut next),
                            lit(&mut next),
                            lit(&mut next)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            let sequent: Sequent = text.parse().unwrap();
            let forest = Forest::new(&sequent).unwrap();
            let account = Account::new(None);
            let (found, units) =
                search(&forest, forest.roots(), u64::MAX, &account, &mut |_| false);
            let (expected, plain_units) = plain(&forest, forest.roots(), u64::MAX);
            assert_eq!(
                found.as_ref().map(|c| &c.assignment),
                expected.as_ref().map(|c| &c.assignment),
                "triples {round}: {text}"
            );
            fewer += usize::from(units < plain_units);
        }
        assert!(same == 400 && refuted > 50, "{refuted} refuted");
        assert!(fewer >= 30, "{fewer} of 40 in fewer units");
    }

    /// Returns a random formula of at most `depth` levels in the text
    /// syntax, every binary connective bracketed.
    fn random_formula(depth: u32, next: &mut dyn FnMut(u64) -> u64) -> String {
        // A stack of what is still to write: a formula of a depth, or a
        // piece of text.
        enum Due {
            Formula(u32),
            Text(&'static str),
        }
        let mut out = String::new();
        let mut due = vec![Due::Formula(depth)];
        while let Some(item) = due.pop() {
            let d = match item {
                Due::Text(text) => {
                    out.push_str(text);
                    continue;
                }
                Due::Formula(d) => d,
            };
            match if d == 0 { next(5) } else { next(12) } {
                0..=3 => {
                    let neg = if next(2) == 0 { "~" } else { "" };
                    out.push_str(&format!("{neg}a{}", next(6)));
                }
                4 => out.push_str(["1", "bot", "top", "0"][next(4) as usize]),
                5 => {
                    out.push_str("?(");
                    due.push(Due::Text(")"));
                    due.push(Due::Formula(d - 1));
                }
                6 => {
                    out.push_str("!(");
                    due.push(Due::Text(")"));
                    due.push(Due::Formula(d - 1));
                }
                _ => {
                    let op = [" * ", " par ", " + ", " & "][next(4) as usize];
                    out.push('(');
                    due.push(Due::Text(")"));
                    due.push(Due::Formula(d - 1));
                    due.push(Due::Text(op));
                    due.push(Due::Formula(d - 1));
                }
            }
        }
        out
    }

    /// The reading against checked proofs: every generated sequent the
    /// search proves, its proof checked, in every rule set and mode,
    /// classical, with Mix, affine and intuitionistic, reads as a
    /// tautology, so the refuter finds no assignment; and of the mutants,
    /// every one it refutes passes [`Disproof::check`] and none has a
    /// proof.
    #[test]
    fn checked_proofs_read_as_tautologies() {
        use crate::linear::Mode;
        use crate::linear::search::generate::{self, IllRules, Rng, Rules};
        use crate::linear::search::{Options, Refutation, Verdict, prove};
        let (mut proved, mut refuted) = (0, 0);
        let mut judge = |text: &str, mode: Mode, provable: bool| {
            let sequent: Sequent = text.parse().unwrap();
            let outcome = prove(&sequent, mode, &Options::default()).unwrap();
            let forest = Forest::new(&sequent).unwrap();
            let found = refute(
                &forest,
                forest.roots(),
                1 << 20,
                &Account::new(None),
                &mut |_| false,
            );
            match outcome.verdict {
                Verdict::Proved(_) => {
                    assert!(outcome.checked, "{text}");
                    assert_eq!(found, None, "{text} in {mode}: a checked proof");
                    proved += 1;
                }
                Verdict::Unprovable(disproof) => {
                    assert!(!provable, "{text} in {mode}: built from a proof");
                    if let Refutation::Classical(_) = disproof.refutation() {
                        assert_eq!(disproof.check(), Ok(()), "{text} in {mode}");
                        refuted += 1;
                    }
                }
                Verdict::Unknown(_) => assert_eq!(found, None, "{text} in {mode}"),
            }
        };
        for (i, rules) in Rules::ALL.into_iter().enumerate() {
            let mut rng = Rng::new(3100 + i as u64);
            for _ in 0..12 {
                let budget = 2 + rng.below(10);
                let mut formulas = generate::provable(&mut rng, rules, 3, budget).formulas;
                let base = if rules.mix {
                    Mode::CLASSICAL.with_mix()
                } else {
                    Mode::CLASSICAL
                };
                for mode in [base, base.with_affine()] {
                    judge(&generate::sequent(&formulas), mode, true);
                }
                if generate::mutate(&mut rng, &mut formulas, 3) {
                    judge(&generate::sequent(&formulas), base, false);
                }
            }
        }
        for (i, rules) in IllRules::ALL.into_iter().enumerate() {
            let mut rng = Rng::new(3200 + i as u64);
            for _ in 0..12 {
                let budget = 2 + rng.below(10);
                let ill = generate::ill(&mut rng, rules, 3, budget);
                let text = generate::two_sided(&ill.hypotheses, &ill.goal);
                for mode in [Mode::INTUITIONISTIC, Mode::INTUITIONISTIC.with_affine()] {
                    judge(&text, mode, true);
                }
            }
        }
        assert!(
            proved >= 400 && refuted > 0,
            "{proved} proved, {refuted} refuted"
        );
    }
}
