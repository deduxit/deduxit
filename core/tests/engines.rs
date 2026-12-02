// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! An engine written outside the crate, run by `prove_with`, gets answers
//! that mean what the crate's own engines' mean: its proof checked, its
//! refutation checked, its work bounded, and a refutation of the front
//! door's own where it has none.

#![cfg(all(feature = "parse", feature = "search"))]

use deduxit::linear::search::{Classical, Decide, Found, Unbalanced, prove_with};
use deduxit::linear::{
    Atom, Counter, Disproof, Forest, Goal, Member, Mode, NotTaken, Options, Proof, ProofNode,
    ProofNodeId, Refutation, Sequent, Statistics, Verdict, prove,
};
use deduxit::{Error, Limits, Phase, Reason};

/// What an engine of these tests answers for a goal: the goal, the limits
/// and the stop in units it is handed.
type Answer = dyn Fn(Goal<'_>, &Limits, &mut dyn FnMut(u64) -> bool) -> Result<Found, Error>;

/// An engine that answers as its closure does, and takes every goal
/// unless `refused` says why not.
struct By {
    /// The answer.
    answer: Box<Answer>,
    /// Why it does not take a goal, if it does not.
    refused: Option<NotTaken>,
}

impl By {
    /// Returns the engine that answers as `answer` does, for every goal.
    fn new(
        answer: impl Fn(Goal<'_>, &Limits, &mut dyn FnMut(u64) -> bool) -> Result<Found, Error>
        + 'static,
    ) -> Self {
        Self {
            answer: Box::new(answer),
            refused: None,
        }
    }
}

impl Decide for By {
    fn name(&self) -> &'static str {
        "by"
    }

    fn admits(&self, _: Goal<'_>, _: Mode) -> Result<(), NotTaken> {
        self.refused.map_or(Ok(()), Err)
    }

    fn decide(
        &self,
        goal: Goal<'_>,
        _: Mode,
        _: &Options,
        limits: &Limits,
        _: &mut Statistics,
        stop: &mut dyn FnMut(u64) -> bool,
    ) -> Result<Found, Error> {
        (self.answer)(goal, limits, stop)
    }
}

/// Returns the sequent of `text`.
fn sequent(text: &str) -> Sequent {
    text.parse().unwrap()
}

/// Runs `engine` on the conclusion of `text` in classical mode, under the
/// options and limits given.
fn run(engine: &By, text: &str, options: &Options, limits: &Limits) -> Result<Verdict, Error> {
    let forest = Forest::new(&sequent(text)).unwrap();
    prove_with(
        engine,
        Goal::conclusion(&forest),
        Mode::CLASSICAL,
        options,
        limits,
        |_| false,
    )
    .map(deduxit::linear::Outcome::into_verdict)
}

/// Returns the engine that proves a goal of two literals by an axiom,
/// built over a clone of the goal's forest.
fn axiom() -> By {
    By::new(|goal, limits, _| {
        let members = goal.occurrences();
        let nodes = vec![ProofNode::Ax(
            Member::from(members[0]),
            Member::from(members[1]),
        )];
        let proof = Proof::build(
            goal.forest().clone(),
            nodes,
            ProofNodeId::new(0),
            limits,
            |_| false,
        )?;
        Ok(Found::Proved(Box::new(proof)))
    })
}

/// An outside engine's proof passes the checker before the outcome says
/// so, and the outcome names the engine with its counters.
#[test]
fn a_proof_is_checked_and_the_engine_named() {
    let forest = Forest::new(&sequent("A |- A")).unwrap();
    let (options, limits) = (Options::default(), Limits::default());
    let outcome = prove_with(
        &axiom(),
        Goal::conclusion(&forest),
        Mode::CLASSICAL,
        &options,
        &limits,
        |_| false,
    )
    .unwrap();
    assert!(matches!(outcome.verdict(), Verdict::Proved(_)));
    assert!(outcome.is_checked());
    assert_eq!(outcome.engine().name(), "by");
    assert_eq!(outcome.engine().built_in(), None);
    assert_eq!(outcome.engine().counters(), Counter::WORK_ONLY);
}

/// A proof the checker refuses is an error, never a verdict; with the
/// check off it is the engine's word, and the outcome says so.
#[test]
fn a_wrong_proof_is_rejected() {
    let (options, limits) = (Options::default(), Limits::default());
    let wrong = run(&axiom(), "|- ~A, B", &options, &limits);
    assert!(matches!(wrong, Err(Error::Rejected(_))), "{wrong:?}");
    let forest = Forest::new(&sequent("|- ~A, B")).unwrap();
    let unchecked = options.with_check(false);
    let outcome = prove_with(
        &axiom(),
        Goal::conclusion(&forest),
        Mode::CLASSICAL,
        &unchecked,
        &limits,
        |_| false,
    )
    .unwrap();
    assert!(matches!(outcome.verdict(), Verdict::Proved(_)));
    assert!(!outcome.is_checked());
}

/// A refutation that does not hold is an error; one that holds is the
/// verdict's.
#[test]
fn a_refutation_is_checked() {
    let (options, limits) = (Options::default(), Limits::default());
    // `A |- A` has a proof, so no assignment falsifies it.
    let false_claim = By::new(|_, _, _| {
        Ok(Found::Unprovable(Some(Refutation::Classical(
            Classical::new(vec![true]),
        ))))
    });
    let wrong = run(&false_claim, "A |- A", &options, &limits);
    assert!(matches!(wrong, Err(Error::Refutation(_))), "{wrong:?}");
    // `~a` has no `a` to meet in an axiom: an excess of -1.
    let unbalanced = Refutation::Unbalanced(Unbalanced::new(Atom::new(0), -1, -1));
    let true_claim = {
        let unbalanced = unbalanced.clone();
        By::new(move |_, _, _| Ok(Found::Unprovable(Some(unbalanced.clone()))))
    };
    let Ok(Verdict::Unprovable(disproof)) = run(&true_claim, "a |- b", &options, &limits) else {
        panic!("a |- b is refuted");
    };
    assert_eq!(*disproof.refutation(), unbalanced);
}

/// Where an engine gives no refutation, the front door looks for one: the
/// counts after an exhausted search, a classical assignment after one
/// that gave up.
#[test]
fn the_front_door_refutes_where_the_engine_does_not() {
    let (options, limits) = (Options::default(), Limits::default());
    let exhausted = By::new(|_, _, _| Ok(Found::Unprovable(None)));
    let Ok(Verdict::Unprovable(disproof)) = run(&exhausted, "|- a, a", &options, &limits) else {
        panic!("|- a, a is refuted");
    };
    assert!(matches!(disproof.refutation(), Refutation::Unbalanced(_)));
    let gave_up = By::new(|_, _, _| Ok(Found::Unknown(Reason::Incomplete)));
    let Ok(Verdict::Unprovable(disproof)) = run(&gave_up, "|- a, a", &options, &limits) else {
        panic!("|- a, a is refuted");
    };
    assert!(matches!(disproof.refutation(), Refutation::Classical(_)));
    // A provable sequent stays as the engine left it.
    let unknown = run(&gave_up, "A |- A", &options, &limits).unwrap();
    assert!(matches!(unknown, Verdict::Unknown(Reason::Incomplete)));
}

/// The units an engine tells its stop are the work the bound counts, and
/// the caller's stop is told each poll as the search's progress.
#[test]
fn the_work_bound_ends_an_engine() {
    let busy = By::new(|_, _, stop| {
        while !stop(1) {}
        Ok(Found::Unknown(Reason::Stopped))
    });
    let forest = Forest::new(&sequent("A |- A")).unwrap();
    let limits = Limits::default().with_work(Some(100));
    let mut polls = 0;
    let outcome = prove_with(
        &busy,
        Goal::conclusion(&forest),
        Mode::CLASSICAL,
        &Options::default(),
        &limits,
        |progress| {
            // The classical refuter asks the stop after the search.
            polls += u32::from(progress.phase == Phase::Search);
            false
        },
    )
    .unwrap();
    assert!(
        matches!(
            outcome.verdict(),
            Verdict::Unknown(Reason::WorkLimit { limit: 100, .. })
        ),
        "{:?}",
        outcome.verdict()
    );
    assert_eq!(outcome.statistics().work, 101);
    assert_eq!(polls, 101);
}

/// Units past `u64::MAX` saturate the count, so the bound still ends the
/// engine (the integers panel's witness wrapped the count to 399 under a
/// bound of 1000, and a debug build panicked).
#[test]
fn units_past_the_count_s_width_still_end_an_engine() {
    let huge = By::new(|_, _, stop| {
        for units in [500, u64::MAX - 100, 1, 1, 1] {
            if stop(units) {
                return Ok(Found::Unknown(Reason::Stopped));
            }
        }
        Ok(Found::Unknown(Reason::Incomplete))
    });
    let limits = Limits::default().with_work(Some(1000));
    let verdict = run(&huge, "A |- A", &Options::default(), &limits).unwrap();
    assert!(
        matches!(
            verdict,
            Verdict::Unknown(Reason::WorkLimit { limit: 1000, .. })
        ),
        "{verdict:?}"
    );
}

/// A goal the engine does not take is refused with its name.
#[test]
fn a_goal_not_taken_is_refused_by_name() {
    let mut refusing = axiom();
    refusing.refused = Some(NotTaken::mode(Mode::CLASSICAL));
    let error = run(&refusing, "A |- A", &Options::default(), &Limits::default()).unwrap_err();
    assert_eq!(error.code(), "engine_refused");
    assert_eq!(
        error.to_string(),
        "the by engine does not search in classical mode"
    );
}

/// A proof over another forest of the same formulas is carried to the
/// goal's; one of other formulas, or of a goal where the sequent is asked
/// for, is refused.
#[test]
fn a_proof_is_of_the_goal_s_formulas() {
    let (options, limits) = (Options::default(), Limits::default());
    // The same formulas in the other order.
    let elsewhere = By::new(|_, limits, _| {
        let forest = Forest::new(&sequent("|- A, ~A")).unwrap();
        let nodes = vec![ProofNode::Ax(Member::new(0), Member::new(1))];
        let proof = Proof::build(forest, nodes, ProofNodeId::new(0), limits, |_| false)?;
        Ok(Found::Proved(Box::new(proof)))
    });
    let carried = run(&elsewhere, "|- ~A, A", &options, &limits).unwrap();
    assert!(matches!(carried, Verdict::Proved(_)));
    let other = run(&elsewhere, "|- ~B, B", &options, &limits);
    assert!(
        matches!(other, Err(Error::SequentMismatch { .. })),
        "{other:?}"
    );
    // A proof of the goal `~A, A` within `|- ~A, A, B`.
    let goal_only = By::new(|goal, _, _| {
        let members = [Member::new(0), Member::new(1)];
        let nodes = vec![ProofNode::Ax(members[0], members[1])];
        let proof =
            Proof::new_of_goal(goal.forest().clone(), &members, nodes, ProofNodeId::new(0))?;
        Ok(Found::Proved(Box::new(proof)))
    });
    let refused = run(&goal_only, "|- ~A, A, B", &options, &limits);
    assert!(matches!(refused, Err(Error::GoalProof)), "{refused:?}");
}

/// The proof of a goal off the roots records the goal it concludes and
/// is checked against it.
#[test]
fn a_goal_off_the_roots_is_proved_as_the_goal() {
    let forest = Forest::new(&sequent("|- ~A, A, B")).unwrap();
    let members = [Member::new(0), Member::new(1)];
    let goal = Goal::new(&forest, &members).unwrap();
    let outcome = prove_with(
        &axiom(),
        goal,
        Mode::CLASSICAL,
        &Options::default(),
        &Limits::default(),
        |_| false,
    )
    .unwrap();
    let Verdict::Proved(proof) = outcome.verdict() else {
        panic!("the goal ~A, A is proved");
    };
    assert_eq!(proof.goal(), Some(&members[..]));
}

/// The refutations an engine states are built by their constructors and
/// mean what the search's mean.
#[test]
fn a_refutation_built_is_the_search_s() {
    let a_b = sequent("a |- b");
    let outcome = prove(&a_b, Mode::CLASSICAL, &Options::default()).unwrap();
    let Verdict::Unprovable(found) = outcome.into_verdict() else {
        panic!("a |- b is refuted");
    };
    let built = Disproof::new(
        a_b.clone(),
        Mode::CLASSICAL,
        Refutation::Unbalanced(Unbalanced::new(Atom::new(0), -1, -1)),
    );
    assert_eq!(*found, built);
    built.check().unwrap();
    let past = built.clone().of_goal(&[Member::new(9)]).unwrap_err();
    assert_eq!(past.code(), "index_out_of_bounds");
    let goal = built.of_goal(&[Member::new(0)]).unwrap();
    assert_eq!(goal.goal(), Some(&[Member::new(0)][..]));
}

/// A derivation of ordinary logic from outside the crate becomes an
/// outcome only once it checks, and a countermodel only once it refutes;
/// such an outcome names no method of the crate's.
#[test]
fn an_ordinary_outcome_holds_what_passed_its_check() {
    use deduxit::ordinary::{
        Counterexample, Derivation, Formulas, Inference, Logic, Outcome, Rule, Search,
        Verdict as Ordinary, decide,
    };
    let limits = Limits::default();
    // a ⊢ a by the axiom, and a ⊢ b by a wrong one.
    let built = |right: &str| {
        let mut formulas = Formulas::default();
        let a = formulas.atom("a").unwrap();
        let goal = formulas.atom(right).unwrap();
        let axiom = Inference::new(vec![a], vec![goal], Rule::Axiom);
        Derivation::new(Logic::Classical, formulas, vec![a], vec![goal], vec![axiom]).unwrap()
    };
    let outcome = Outcome::of_derivation(built("a"), &limits, |_| false).unwrap();
    assert!(matches!(outcome.verdict(), Ordinary::Valid(_)));
    assert!(matches!(outcome.search(), Search::Given));
    assert_eq!(outcome.method(), None);
    let wrong = Outcome::of_derivation(built("b"), &limits, |_| false).unwrap_err();
    assert_eq!(wrong.code(), "invalid_derivation");
    // The crate's own countermodel of a ⊢ b, and one of the valid a ⊢ a.
    let not_valid = |text: &str| {
        let sequent: deduxit::ordinary::Sequent = text.parse().unwrap();
        let options = deduxit::ordinary::Options::new(Logic::Classical);
        match decide(&sequent, &options).unwrap().into_verdict() {
            Ordinary::NotValid(Some(found)) => found,
            other => panic!("{text}: {other:?}"),
        }
    };
    let found = not_valid("a |- b");
    let outcome =
        Outcome::of_countermodel(found.clone(), Logic::Classical, &limits, |_| false).unwrap();
    assert!(matches!(outcome.verdict(), Ordinary::NotValid(Some(_))));
    let Counterexample::Kripke(model) = found else {
        panic!("a Kripke model");
    };
    let of_valid =
        deduxit::ordinary::Countermodel::new("a |- a".parse().unwrap(), model.model.clone());
    let refused = Outcome::of_countermodel(of_valid.into(), Logic::Classical, &limits, |_| false);
    assert!(refused.is_err());
    let unknown = Outcome::unknown(Logic::Minimal, Reason::Incomplete);
    assert!(matches!(
        unknown.verdict(),
        Ordinary::Unknown(Reason::Incomplete)
    ));
}

/// An outcome made of what a caller gave is written at level 32 with the
/// method `given`, and reads back as itself.
#[cfg(feature = "serde")]
#[test]
fn a_given_outcome_reads_back() {
    use deduxit::ordinary::{Logic, Outcome};
    let outcome = Outcome::unknown(Logic::Classical, Reason::Incomplete);
    let written = serde_json::to_string(&outcome).unwrap();
    assert!(written.starts_with(r#"{"version":32,"#), "{written}");
    assert!(
        written.contains(r#""search":{"method":"given"}"#),
        "{written}"
    );
    let read: Outcome = deduxit::wire::upgrade(
        &mut serde_json::Deserializer::from_str(&written),
        &Limits::default(),
    )
    .unwrap();
    assert_eq!(serde_json::to_string(&read).unwrap(), written);
}
