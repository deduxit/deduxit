// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The countermodels of ordinary logic: a Kripke model with the sequent
//! it refutes (its check is
//! [`Model::refutes`](crate::kripke::Model::refutes), in
//! [`kripke`](crate::kripke)), and the countermodels of first-order
//! sequents and their checks:
//! the finite structure (`finite`) and the Kripke model with growing
//! domains (`kripke`). The searches that find them are elsewhere
//! (`ordinary::models`, `ordinary::sat`, grounding); these checks are what
//! a "not valid" rests on.

/// Finite structures, the countermodels of first-order sequents.
mod finite;
/// Kripke models of first-order sequents with growing domains.
mod kripke;
/// One world's reading of a first-order sequent, which the two checks
/// share.
mod semantics;

pub use finite::{Evaluation, FiniteCountermodel, Structure};
pub use kripke::{KripkeCountermodel, KripkeStructure, KripkeWorld};

use super::{Logic, Sequent};
use crate::Error;
use crate::kripke::Model;
#[cfg(feature = "search")]
use crate::limits::Refusal;
use crate::limits::{Limits, Progress};
use std::fmt::{self, Display, Formatter};

/// A Kripke model said to refute an ordinary sequent, with the sequent: the
/// evidence of a "not valid".
///
/// Inside a verdict a search of this crate returned, it passed
/// [`check`](Self::check) before the verdict was given. Built with `new`,
/// or read from JSON, it has passed no check: it is a claim until `check`
/// accepts it.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub struct Countermodel {
    /// The sequent refuted.
    pub sequent: Sequent,
    /// The model said to force, at its world, every formula left of the
    /// sequent's `⊢` and none right of it, which [`check`](Self::check)
    /// checks.
    pub model: Model,
}

impl Countermodel {
    /// Returns the countermodel of this sequent and model, unchecked.
    pub const fn new(sequent: Sequent, model: Model) -> Self {
        Self { sequent, model }
    }

    /// Checks that the model refutes the sequent in `logic`, as
    /// [`Model::refutes`] does.
    ///
    /// # Errors
    ///
    /// As [`Model::refutes`].
    pub fn check(
        &self,
        logic: Logic,
        limits: &Limits,
        stop: impl FnMut(Progress) -> bool,
    ) -> Result<(), Error> {
        self.model.refutes(&self.sequent, logic, limits, stop)
    }

    #[cfg(feature = "search")]
    /// Returns the countermodel an engine found, checked: `None` where it
    /// is too large to check (past [`MODEL_CELLS`](crate::kripke::MODEL_CELLS) or
    /// `limits.memory_bytes`).
    ///
    /// # Errors
    ///
    /// [`Error::Countermodel`] where the model does not refute the
    /// sequent, a defect of the engine; [`Refusal::Stopped`] when the stop
    /// fired.
    pub(crate) fn found(
        sequent: Sequent,
        model: Model,
        logic: Logic,
        limits: &Limits,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<Option<Self>, Error> {
        match model.refutes(&sequent, logic, limits, stop) {
            Ok(()) => Ok(Some(Self::new(sequent, model))),
            Err(Error::Refused(Refusal::Memory { .. })) => Ok(None),
            Err(Error::InvalidModel { reason, world }) => {
                Err(Error::Countermodel { reason, world })
            }
            Err(error) => Err(error),
        }
    }
}

impl Display for Countermodel {
    /// Writes the model a line per world, in ordinary logic's reading:
    /// `world 1 (the model's world): forces a; below 0`, what each world
    /// forces and the worlds directly above it.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.model.order().fmt(f)
    }
}

#[cfg(all(feature = "search", test, feature = "parse"))]
mod tests {
    use super::super::{Countermodel, Logic, Sequent};
    use crate::kripke::{Model, World};
    use crate::{Error, Limits, Refusal};

    /// Returns a world of these atoms with arrows to these worlds.
    fn world(atoms: &[&str], arrows: &[u32]) -> World {
        World::new(
            atoms.iter().map(|&a| a.to_owned()).collect(),
            false,
            arrows.to_vec(),
        )
    }

    /// The excluded middle fails at the root of two worlds and holds at
    /// the world above, whichever order the worlds are given in; minimal
    /// logic reads `⊥` as an atom some worlds force, monotone; a model of
    /// another logic is refused, naming why; the model reads back.
    #[test]
    fn forcing_says_where_a_sequent_holds_and_fails() {
        let limits = Limits::default();
        let sequent: Sequent = "|- a \\/ ~a".parse().unwrap();
        let logic = Logic::Intuitionistic;
        // The world above first: the order is the arrows', not the indices'.
        let model = Model::new(vec![world(&["a"], &[]), world(&[], &[0])], 1);
        let forcing = model.forcing(&sequent, logic, &limits, |_| false).unwrap();
        assert!(!forcing.holds(1) && forcing.holds(0));
        assert_eq!(forcing.failing(1), Some(1));
        assert_eq!(forcing.failing(0), None);
        assert_eq!(model.refutes(&sequent, logic, &limits, |_| false), Ok(()));
        assert_eq!(
            model.order().to_string(),
            "world 0: forces a\nworld 1 (the model's world): forces nothing; below 0"
        );

        // `¬a` holds in minimal logic where no world above forces `a`,
        // even where a world forces `⊥`, and falsity must grow upward.
        let negation: Sequent = "~a".parse().unwrap();
        let mut minimal = Model::new(vec![world(&[], &[1]), world(&[], &[])], 0);
        minimal.worlds[1].falsity = true;
        let forcing = minimal
            .forcing(&negation, Logic::Minimal, &limits, |_| false)
            .unwrap();
        assert!(forcing.holds(0));
        minimal.worlds[0].falsity = true;
        minimal.worlds[1].falsity = false;
        // The fault names its world as data: the world above that lacks
        // ⊥, then the world that forces it.
        let Err(Error::InvalidModel { reason, world }) =
            minimal.forcing(&negation, Logic::Minimal, &limits, |_| false)
        else {
            panic!("falsity that shrinks upward accepted");
        };
        assert!(reason.contains("does not force all it forces"), "{reason}");
        assert_eq!(world, Some(1));
        let Err(Error::InvalidModel { reason, world }) =
            minimal.forcing(&negation, logic, &limits, |_| false)
        else {
            panic!("⊥ forced in intuitionistic logic");
        };
        assert!(reason.contains("forces ⊥"), "{reason}");
        assert_eq!(world, Some(0));

        #[cfg(feature = "serde")]
        {
            let json = serde_json::to_string(&model).unwrap();
            assert_eq!(
                json,
                r#"{"version":13,"worlds":[{"atoms":["a"]},{"atoms":[],"arrows":[0]}],"world":1}"#
            );
            let read: Model = serde_json::from_str(&json).unwrap();
            assert_eq!(read, model);
            let keyword = r#"{"worlds":[{"atoms":["par"]}]}"#;
            assert!(serde_json::from_str::<Model>(keyword).is_err());
            // A misspelt key is refused by name, not read as no arrows.
            let misspelt = r#"{"worlds":[{"atoms":[],"arrow":[1]},{"atoms":["a"]}]}"#;
            let error = serde_json::from_str::<Model>(misspelt).unwrap_err();
            assert!(
                error.to_string().contains("unknown field `arrow`"),
                "{error}"
            );
        }
    }

    /// The check asks the stop before its first pass over the atoms, reads
    /// an arrow written twice as one, finds a failing world without a
    /// search per world, and refuses past the memory bound, where an
    /// engine's model is dropped and its verdict kept.
    #[test]
    fn the_check_asks_the_stop_and_keeps_to_its_memory() {
        let sequent: Sequent = "a |- b".parse().unwrap();
        let logic = Logic::Intuitionistic;
        let model = Model::new(vec![world(&["a"], &[1, 1]), world(&["a"], &[])], 0);
        let limits = Limits::default();
        assert_eq!(
            model.forcing(&sequent, logic, &limits, |_| true).err(),
            Some(Error::Refused(Refusal::stopped(crate::Phase::Check)))
        );
        let forcing = model.forcing(&sequent, logic, &limits, |_| false).unwrap();
        assert_eq!(forcing.failing_anywhere(), Some(0));
        let small = limits.with_memory_bytes(Some(16));
        let Err(Error::Refused(Refusal::Memory { .. })) =
            model.forcing(&sequent, logic, &small, |_| false)
        else {
            panic!("a check past the memory bound ran");
        };
        let found = Countermodel::found(sequent.clone(), model.clone(), logic, &small, &mut |_| {
            false
        });
        assert!(matches!(found, Ok(None)), "{found:?}");
        let wrong = Model::new(vec![world(&["b"], &[])], 0);
        let found = Countermodel::found(sequent, wrong, logic, &limits, &mut |_| false);
        assert!(
            matches!(found, Err(Error::Countermodel { .. })),
            "{found:?}"
        );
    }
}
