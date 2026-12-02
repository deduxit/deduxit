// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The countermodel of modal logic: a Kripke model with the sequent and
//! the system it refutes, and the frame conditions a model's relation is
//! checked against. The check itself is
//! [`Model::frame_fault`](crate::kripke::Model::frame_fault) and
//! [`Model::truth`](crate::kripke::Model::truth), in
//! [`kripke`](crate::kripke).
//!
//! In modal logic a world's arrows are the accessibility relation itself:
//! `w.arrows` lists exactly the worlds `w` sees. Nothing is closed when a
//! model is checked, so a model of S4 lists its reflexive arrows, and a
//! missing one is named.

use super::{Condition, Sequent, System};
use crate::Error;
#[cfg(feature = "serialize")]
use crate::Refusal;
use crate::kripke::Model;
use crate::limits::{Limits, Progress};
use std::fmt::{self, Display, Formatter};

/// A frame condition a model's relation does not meet, with the worlds
/// that show it: one world for a serial or a reflexive relation, two for
/// a symmetric one, three for a transitive or a euclidean one, in the
/// order [`Display`] names them.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    /// The condition the relation does not meet.
    pub condition: Condition,
    /// The worlds that show it.
    pub worlds: Vec<u32>,
}

impl Display for Frame {
    /// Writes what fails: `not transitive: world 0 sees world 1 and world
    /// 1 sees world 2, but world 0 does not see world 2`.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let w = |i: usize| self.worlds.get(i).copied().unwrap_or_default();
        match self.condition {
            Condition::Serial => write!(f, "not serial: world {} sees no world", w(0)),
            Condition::Reflexive => {
                write!(f, "not reflexive: world {} does not see itself", w(0))
            }
            Condition::Symmetric => write!(
                f,
                "not symmetric: world {} sees world {}, but world {1} does not see world {0}",
                w(0),
                w(1)
            ),
            Condition::Transitive => write!(
                f,
                "not transitive: world {} sees world {} and world {1} sees world {}, \
                 but world {0} does not see world {2}",
                w(0),
                w(1),
                w(2)
            ),
            Condition::Euclidean => write!(
                f,
                "not euclidean: world {} sees worlds {} and {}, but world {1} does not see \
                 world {2}",
                w(0),
                w(1),
                w(2)
            ),
        }
    }
}

/// The order the frame conditions are checked in: reflexive before
/// serial, since a world without arrows is better told that it does not
/// see itself where the system asks it to.
pub const CHECKED: &[Condition] = &[
    Condition::Reflexive,
    Condition::Serial,
    Condition::Symmetric,
    Condition::Transitive,
    Condition::Euclidean,
];

/// A Kripke model said to refute a modal sequent in a system, with the
/// sequent and the system: the evidence of a "not valid".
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
    /// The system the model is one of.
    pub system: System,
    /// The model said to be one of the system, its relation meeting the
    /// system's frame conditions, with every formula left of the
    /// sequent's `⊢` true at its world and every one right of it false,
    /// which [`check`](Self::check) checks.
    pub model: Model,
}

impl Countermodel {
    /// Returns the countermodel of this sequent, system and model,
    /// unchecked.
    pub const fn new(sequent: Sequent, system: System, model: Model) -> Self {
        Self {
            sequent,
            system,
            model,
        }
    }

    /// Checks that the model is one of the system and that the sequent
    /// fails at the model's world.
    ///
    /// # Errors
    ///
    /// As [`Model::truth`], and [`Error::InvalidModel`] naming the formula left of
    /// `⊢` that is false at the model's world or the formula right of it
    /// that is true.
    pub fn check(&self, limits: &Limits, stop: impl FnMut(Progress) -> bool) -> Result<(), Error> {
        let truth = self.model.truth(&self.sequent, self.system, limits, stop)?;
        let world = self.model.world;
        let formulas = self.sequent.formulas();
        if let Some(&h) = self
            .sequent
            .left()
            .iter()
            .find(|&&h| !truth.holds(world, h))
        {
            return Err(Error::InvalidModel {
                reason: format!("{} is false at world {world}", formulas.formula(h)),
                world: Some(world),
            });
        }
        if let Some(&c) = self
            .sequent
            .right()
            .iter()
            .find(|&&c| truth.holds(world, c))
        {
            return Err(Error::InvalidModel {
                reason: format!("{} is true at world {world}", formulas.formula(c)),
                world: Some(world),
            });
        }
        Ok(())
    }

    /// Returns the countermodel a search found, checked: `None` where it
    /// is too large to check (past [`MODEL_CELLS`](crate::kripke::MODEL_CELLS) or
    /// `limits.memory_bytes`).
    ///
    /// # Errors
    ///
    /// [`Error::Countermodel`] where the model does not refute the
    /// sequent, a defect of the search; [`Refusal::Stopped`] and
    /// [`Refusal::Work`] as [`check`](Self::check) answers them.
    #[cfg(feature = "serialize")]
    pub(crate) fn found(
        sequent: Sequent,
        system: System,
        model: Model,
        limits: &Limits,
        stop: impl FnMut(Progress) -> bool,
    ) -> Result<Option<Self>, Error> {
        let countermodel = Self::new(sequent, system, model);
        match countermodel.check(limits, stop) {
            Ok(()) => Ok(Some(countermodel)),
            Err(Error::Refused(Refusal::Memory { .. })) => Ok(None),
            Err(Error::InvalidModel { reason, world }) => {
                Err(Error::Countermodel { reason, world })
            }
            Err(error) => Err(error),
        }
    }
}

impl Display for Countermodel {
    /// Writes the model a line per world, in modal logic's reading:
    /// `world 0 (where the sequent fails): forces p; sees 1, 2`, what each
    /// world forces and the worlds it sees, each once in order.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.model.relation(self.model.world).fmt(f)
    }
}

#[cfg(all(test, feature = "parse"))]
mod tests {
    use super::*;
    use crate::Refusal;
    use crate::kripke::World;

    /// Returns a model of worlds with these atoms and arrows, about world
    /// 0.
    fn model(worlds: &[(&[&str], &[u32])]) -> Model {
        let worlds = worlds
            .iter()
            .map(|(atoms, arrows)| {
                World::new(
                    atoms.iter().map(|&a| a.to_owned()).collect(),
                    false,
                    arrows.to_vec(),
                )
            })
            .collect();
        Model::new(worlds, 0)
    }

    /// Returns the frame fault of a model in a system, within the default
    /// limits.
    fn fault(model: &Model, system: System) -> Option<Frame> {
        model
            .frame_fault(system, &Limits::default(), |_| false)
            .unwrap()
    }

    /// Each condition that fails is named with the worlds that show it,
    /// first in the order of the conditions; a model meets the conditions
    /// of a system it is one of, whatever condition it was made of.
    #[test]
    fn a_frame_condition_that_fails_is_named() {
        let chain = model(&[(&[], &[1]), (&[], &[2]), (&[], &[])]);
        assert_eq!(fault(&chain, System::K), None);
        let f = |condition, worlds: &[u32]| {
            Some(Frame {
                condition,
                worlds: worlds.to_vec(),
            })
        };
        assert_eq!(fault(&chain, System::D), f(Condition::Serial, &[2]));
        assert_eq!(fault(&chain, System::KB), f(Condition::Symmetric, &[0, 1]));
        assert_eq!(
            fault(&chain, System::K4),
            f(Condition::Transitive, &[0, 1, 2])
        );
        let fork = model(&[(&[], &[1, 2]), (&[], &[]), (&[], &[])]);
        assert_eq!(
            fault(&fork, System::K5),
            f(Condition::Euclidean, &[0, 1, 1])
        );
        let loops = model(&[(&[], &[0, 1]), (&[], &[1])]);
        assert_eq!(fault(&loops, System::S4), None);
        assert_eq!(fault(&loops, System::B), f(Condition::Symmetric, &[0, 1]));
        let missing = model(&[(&[], &[1]), (&[], &[1])]);
        assert_eq!(fault(&missing, System::T), f(Condition::Reflexive, &[0]));
        assert_eq!(
            f(Condition::Transitive, &[0, 1, 2]).unwrap().to_string(),
            "not transitive: world 0 sees world 1 and world 1 sees world 2, but world 0 \
             does not see world 2"
        );
        let cluster = model(&[(&[], &[0, 1]), (&[], &[0, 1])]);
        for &system in System::ALL {
            assert_eq!(fault(&cluster, system), None, "{system}");
        }
    }

    /// A model of no world, an arrow to a world it lacks, a world that
    /// forces `⊥` and a world of its own it lacks are refused.
    #[test]
    fn a_model_of_another_shape_is_refused() {
        let mut bad = model(&[(&[], &[3])]);
        let refused = |m: &Model| {
            matches!(
                m.frame_fault(System::K, &Limits::default(), |_| false),
                Err(Error::InvalidModel { .. })
            )
        };
        assert!(refused(&bad));
        bad.worlds[0].arrows.clear();
        bad.worlds[0].falsity = true;
        assert!(refused(&bad));
        assert!(refused(&Model::new(Vec::new(), 0)));
        assert!(refused(&model(&[(&[], &[])]).with_world(1)));
    }

    impl Model {
        /// Returns the model about another world.
        fn with_world(mut self, world: u32) -> Self {
            self.world = world;
            self
        }
    }

    /// `□` and `◇` read the worlds a world sees; the sequent fails where
    /// its left is true and its right false; a witness is a world seen
    /// that shows a false `□A` or a true `◇A`.
    #[test]
    fn truth_reads_the_worlds_seen() {
        let sequent: Sequent = "[]p, <>q |- []q, p".parse().unwrap();
        let m = model(&[(&[], &[1, 2]), (&["p", "q"], &[]), (&["p"], &[])]);
        let truth = m
            .truth(&sequent, System::K, &Limits::default(), |_| false)
            .unwrap();
        assert!(!truth.sequent_holds(0));
        assert_eq!(truth.failing(), Some(0));
        let boxed_q = sequent.right()[0];
        assert_eq!(truth.witness(&sequent, 0, boxed_q), Some(2));
        let diamond_q = sequent.left()[1];
        assert_eq!(truth.witness(&sequent, 0, diamond_q), Some(1));
        // At a world that sees nothing every `□` is true and every `◇`
        // false.
        assert!(truth.sequent_holds(1));
        let countermodel = Countermodel::new(sequent.clone(), System::K, m.clone());
        assert!(countermodel.check(&Limits::default(), |_| false).is_ok());
        // Not a model of T: the check names the condition.
        let refused = m.truth(&sequent, System::T, &Limits::default(), |_| false);
        assert!(
            matches!(refused, Err(Error::InvalidModel { reason, world: Some(_) }) if reason.starts_with("not reflexive"))
        );
        let holds = Countermodel::new(sequent, System::K, m.with_world(1));
        assert!(matches!(
            holds.check(&Limits::default(), |_| false),
            Err(Error::InvalidModel { .. })
        ));
    }

    /// The check refuses past its cells, its memory and its work, and
    /// stops when asked.
    #[test]
    fn the_check_keeps_to_its_bounds() {
        let sequent: Sequent = "[]p -> p".parse().unwrap();
        let worlds: Vec<(&[&str], &[u32])> = (0..64).map(|_| (&[][..], &[0][..])).collect();
        let m = model(&worlds);
        let tight = Limits::default().with_memory_bytes(Some(64));
        assert!(matches!(
            m.truth(&sequent, System::K, &tight, |_| false),
            Err(Error::Refused(Refusal::Memory { .. }))
        ));
        let work = Limits::default().with_work(Some(10));
        assert!(matches!(
            m.frame_fault(System::D, &work, |_| false),
            Err(Error::Refused(Refusal::Work { .. }))
        ));
        assert!(matches!(
            m.frame_fault(System::D, &Limits::default(), |_| true),
            Err(Error::Refused(Refusal::Stopped { .. }))
        ));
    }
}
