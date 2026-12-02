# Write your own engine

deduxit's front door runs a search you write as it runs its own: your
engine's proof is checked by the crate's checker, its refutation by the
refutations' checks, its work is counted against the limits, and where it
finds no refutation the front door looks for one. The outcome it answers
means what the crate's own outcomes mean, so the printers, the exports and
the JSON forms take it as they are. A logic of your own needs no engine
at all: write its rules as a rule file, and the crate checks and draws
every derivation in them.

This page is for the library ([Use the library](library.md)). Both
examples are tests of the crate.

## A search for linear logic

An engine implements the trait `linear::search::Decide`:
- `name` is what the outcome calls it;
- `counters` lists the fields of `Statistics` it fills, each with its
  label (`Counter::new`; by default `work` alone, which the front door
  fills);
- `admits` says why it does not take a goal (`NotTaken::fragment`,
  `NotTaken::mode`, `NotTaken::Goal` or `NotTaken::Shape`; by default it
  takes every goal);
- `decide` searches, and answers `Found::Proved` with a proof,
  `Found::Unprovable` with a refutation or none, or `Found::Unknown` with
  the reason it gave up.

`linear::search::prove_with(&engine, goal, mode, &options, &limits, stop)`
runs it. The goal is `Goal::conclusion(&forest)` for the whole sequent,
or `Goal::new(&forest, &members)` for a part of it. The engine reads the
goal's occurrences with `goal.occurrences()` and their subformulas in the
forest (`kind`, `left`, `right`, `atom`). It pairs two literals for an
axiom with `forest.dual_literals(a, b)`, and builds its proof over a
clone of the goal's forest with `Proof::build`. It asks `stop` with the
units of work it did since it last asked. Once `stop` answers true, it
answers `Found::Unknown(Reason::Stopped)`, which the front door turns
into the work bound's reason where the bound ended it.

This engine searches MLL backwards. Its sequents are built with
`linear::Formulas`, without the parser:

```rust
use deduxit::linear::proofs::{Proof, ProofNode, ProofNodeId};
use deduxit::linear::search::{Counter, Decide, Found, Goal, NotTaken, Refutation};
use deduxit::linear::search::{Options, Statistics, Verdict, prove_with};
use deduxit::linear::{Forest, Formulas, Fragment, Kind, Member, Mode, Node, OccId, Sequent};
use deduxit::{Error, Limits, Reason};

/// A backward search for MLL in classical mode: a `⅋` first, then an
/// axiom, then every way to share the rest between the two sides of a `⊗`.
struct Mll;

/// The caller's stop fired, or the work passed its bound.
struct Stopped;

/// The search of one goal: the proof's nodes so far, and the stop.
struct Search<'a> {
    forest: &'a Forest,
    nodes: Vec<ProofNode>,
    tried: u64,
    stop: &'a mut dyn FnMut(u64) -> bool,
}

impl Search<'_> {
    /// Returns the node that proves `goal`, `None` where it has no proof.
    fn prove(&mut self, goal: &[OccId]) -> Result<Option<ProofNodeId>, Stopped> {
        self.tried += 1;
        // One unit of work a goal, which the limits count.
        if (self.stop)(1) {
            return Err(Stopped);
        }
        let forest = self.forest;
        let without = |i: usize| {
            let mut rest = goal.to_vec();
            rest.remove(i);
            rest
        };
        if let Some(i) = goal.iter().position(|&o| forest.kind(o) == Kind::Par) {
            let mut premise = without(i);
            premise.extend(forest.left(goal[i]).into_iter().chain(forest.right(goal[i])));
            let found = self.prove(&premise)?;
            return Ok(found.map(|p| self.push(ProofNode::Par(Member::from(goal[i]), p))));
        }
        if let [a, b] = *goal
            && forest.dual_literals(a, b)
        {
            return Ok(Some(self.push(ProofNode::Ax(Member::from(a), Member::from(b)))));
        }
        for (i, &tensor) in goal.iter().enumerate() {
            let (Kind::Tensor, Some(left), Some(right)) =
                (forest.kind(tensor), forest.left(tensor), forest.right(tensor))
            else {
                continue;
            };
            let rest = without(i);
            for mask in 0..1_u32 << rest.len() {
                let (mut first, mut second) = (vec![left], vec![right]);
                for (j, &o) in rest.iter().enumerate() {
                    if mask >> j & 1 == 1 { first.push(o) } else { second.push(o) }
                }
                let (Some(l), Some(r)) = (self.prove(&first)?, self.prove(&second)?) else {
                    continue;
                };
                return Ok(Some(self.push(ProofNode::Tensor(Member::from(tensor), l, r))));
            }
        }
        Ok(None)
    }

    /// Adds a node, after its premises, and returns its id.
    fn push(&mut self, node: ProofNode) -> ProofNodeId {
        self.nodes.push(node);
        ProofNodeId::new(u32::try_from(self.nodes.len() - 1).expect("a small proof"))
    }
}

impl Decide for Mll {
    fn name(&self) -> &'static str {
        "mll"
    }

    fn counters(&self) -> &'static [Counter] {
        const COUNTERS: &[Counter] =
            &[Counter::new("nodes", "goals tried", "the goals the search tried"), Counter::WORK];
        COUNTERS
    }

    fn admits(&self, goal: Goal<'_>, mode: Mode) -> Result<(), NotTaken> {
        let forest = goal.forest();
        let fragment = forest.sequent().fragment();
        if !Fragment::MLL.contains(fragment) {
            return Err(NotTaken::fragment(Fragment::MLL, fragment));
        }
        if mode != Mode::CLASSICAL {
            return Err(NotTaken::mode(mode));
        }
        // The masks of a split hold 16 formulas at most.
        if forest.ids().filter(|&o| forest.atom(o).is_some()).count() > 16 {
            return Err(NotTaken::Shape);
        }
        Ok(())
    }

    fn decide(
        &self,
        goal: Goal<'_>,
        _: Mode,
        _: &Options,
        limits: &Limits,
        statistics: &mut Statistics,
        stop: &mut dyn FnMut(u64) -> bool,
    ) -> Result<Found, Error> {
        let forest = goal.forest();
        let mut search = Search { forest, nodes: Vec::new(), tried: 0, stop };
        let found = search.prove(&goal.occurrences());
        statistics.nodes = search.tried;
        match found {
            Err(Stopped) => Ok(Found::Unknown(Reason::Stopped)),
            // The search tried every rule: the goal has no proof.
            Ok(None) => Ok(Found::Unprovable(None)),
            Ok(Some(root)) => {
                let proof = Proof::build(forest.clone(), search.nodes, root, limits, |_| false)?;
                Ok(Found::Proved(Box::new(proof)))
            }
        }
    }
}

// A ⊗ B ⊢ B ⊗ A and A ⊗ B ⊢ A.
let sequent = |swapped: bool| {
    let mut formulas = Formulas::default();
    let (a, b) = (formulas.atom("A")?, formulas.atom("B")?);
    let both = formulas.add(Node::Tensor(a, b))?;
    let right = if swapped { formulas.add(Node::Tensor(b, a))? } else { a };
    Sequent::new(formulas, vec![both], vec![right])
};
let (options, limits) = (Options::default(), Limits::default());

let forest = Forest::new(&sequent(true)?)?;
let goal = Goal::conclusion(&forest);
let outcome = prove_with(&Mll, goal, Mode::CLASSICAL, &options, &limits, |_| false)?;
assert!(matches!(outcome.verdict(), Verdict::Proved(_)));
assert!(outcome.is_checked());
assert_eq!(outcome.engine().name(), "mll");

// The search finds no proof, and the front door says why: B is left over.
let forest = Forest::new(&sequent(false)?)?;
let goal = Goal::conclusion(&forest);
let outcome = prove_with(&Mll, goal, Mode::CLASSICAL, &options, &limits, |_| false)?;
let Verdict::Unprovable(disproof) = outcome.verdict() else {
    panic!("A ⊗ B ⊢ A has no proof");
};
assert!(matches!(disproof.refutation(), Refutation::Unbalanced(_)));

// The engine does not take an intuitionistic goal.
let refused = prove_with(&Mll, goal, Mode::INTUITIONISTIC, &options, &limits, |_| false);
assert_eq!(refused.unwrap_err().code(), "engine_refused");
```

What the front door adds:
- **The proof is checked.** A proof the checker refuses is an error
  (`Error::Rejected`), never a verdict. `outcome.is_checked()` says the
  proof passed. A proof over another forest of the same formulas is
  carried to the goal's.
- **The refutation is checked.** Every refutation but
  `Refutation::Exhausted` must pass the checks of `Disproof::check`, or
  the call answers `Error::Refutation`. Each kind has a constructor:
  `Unbalanced::new`, `Classical::new`, `StateEquation::new` and the
  others.
- **The front door refutes where the engine cannot.** After
  `Found::Unprovable(None)` it tries the counts of the goal's literals and
  a classical assignment; here the count finds `B` left over. After
  `Found::Unknown` it tries a classical assignment.
- **The work is counted.** The units the engine tells `stop` count against
  `limits.work`, and the caller's stop sees them as the search's
  progress. The memory the engine holds is its own to bound.

`options.with_check(false)` switches the checks off. The proof and the
refutation are then the engine's word, and `is_checked()` is false.

## A logic of your own

A calculus given as a rule file needs no search. Build a derivation in
it, and `rules::Derivation::check` says whether every node is an
instance of the rule it names. The exports draw it as they draw any
derivation. Here is Hilbert's calculus of implication, with the axioms K
and S and modus ponens, and its proof of `a → a`:

```rust
use deduxit::rules::{Calculus, Derivation, Drawing, Node, Step};
use deduxit::{Limits, export::latex, wire};

// The axioms K and S, and modus ponens.
const HILBERT: &str = r#"{"version": 15, "name": "Hilbert",
  "connectives": [{"name": "→", "arity": 2, "associativity": "right"}],
  "sequent": [{"name": "formula", "discipline": "multiset", "least": 1, "most": 1}],
  "variables": {"formula": ["A", "B", "C"]},
  "rules": [
    {"name": "K", "conclusion": {"formula": [["→", "A", ["→", "B", "A"]]]}},
    {"name": "S", "conclusion": {"formula": [["→", ["→", "A", ["→", "B", "C"]],
                                              ["→", ["→", "A", "B"], ["→", "A", "C"]]]]}},
    {"name": "MP", "premises": [{"formula": [["→", "A", "B"]]}, {"formula": ["A"]}],
     "conclusion": {"formula": ["B"]}}]}"#;

let limits = Limits::default();
let mut file = serde_json::Deserializer::from_str(HILBERT);
let hilbert: Calculus = wire::upgrade(&mut file, &limits)?;

// ⊢ a → a from S, K and K.
let mut derivation = Derivation::of(&hilbert);
let terms = derivation.terms_mut();
let a = terms.atom("a", "formula")?;
let a_a = terms.apply("→", &[a, a])?;
let a_aa = terms.apply("→", &[a, a_a])?;
let aa_a = terms.apply("→", &[a_a, a])?;
let a_aa_a = terms.apply("→", &[a, aa_a])?;
let then = terms.apply("→", &[a_aa, a_a])?;
let s = terms.apply("→", &[a_aa_a, then])?;
let s = derivation.push(Node::new(&[vec![s]], Step::Rule("S")))?;
let k = derivation.push(Node::new(&[vec![a_aa_a]], Step::Rule("K")))?;
let first = derivation.push(Node::new(&[vec![then]], Step::Rule("MP")).premises(&[s, k]))?;
let k = derivation.push(Node::new(&[vec![a_aa]], Step::Rule("K")))?;
derivation.push(Node::new(&[vec![a_a]], Step::Rule("MP")).premises(&[first, k]))?;
derivation.check(&hilbert, &limits, |_| false)?;

// `a` alone is no instance of K.
let mut wrong = Derivation::of(&hilbert);
let a = wrong.terms_mut().atom("a", "formula")?;
wrong.push(Node::new(&[vec![a]], Step::Rule("K")))?;
let error = wrong.check(&hilbert, &limits, |_| false).unwrap_err();
assert_eq!(error.code(), "invalid_derivation");

let drawing = Drawing::new(&hilbert, &derivation, &limits)?;
let tex = latex::to_string(&drawing, &latex::Options::default())?;
assert!(tex.starts_with(r"\begin{prooftree}"));
```

A node is a sequent, one list of terms per zone of the calculus, and the
rule it names; `premises` takes the ids that `push` returned for earlier
nodes. [Check a derivation in your own rules](rules.md) says how to
write a rule file, and which members of a rule need a position.

## A search for ordinary logic

A search of your own for classical, intuitionistic or minimal logic
answers with `ordinary::Outcome::of_derivation` (a derivation of LK or LJ,
checked first), `Outcome::of_countermodel` (a countermodel, checked
first), or `Outcome::unknown` where it gives up. The outcome is written,
read back and drawn as the crate's own are; its search is
`Search::Given`.
