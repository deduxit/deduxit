// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! What a front end reads off a session beyond its goals: the first steps
//! of a proof of a goal (a hint), the steps closed by an invertible rule,
//! and the cuts made.

use super::{Interactive, Step, Witness};
use crate::Error;
use crate::limits::{Limits, Progress};
use crate::linear::occurrences::Member;
use crate::linear::proofs::derivation::Derivation;
use crate::linear::proofs::{Compact, Proof, Rule};
use crate::linear::search::{self, Options, Outcome, Verdict};
use crate::session::GoalId;
use crate::view::{InfId, ViewOptions};

/// What [`Interactive::hint`] found: the search's outcome on a goal, and
/// the first steps of the proof it found, which
/// [`apply`](Interactive::apply) takes in turn.
///
/// Needs the cargo feature `interactive` (on by default).
#[non_exhaustive]
#[derive(Clone, Debug)]
pub struct Hint {
    /// The search's outcome on the goal. A proof in it proves the goal
    /// alone.
    pub outcome: Outcome,
    /// The first steps of the proof found: the structural rules at its
    /// root, then the first rule that is not structural, which ends the
    /// list. The first step acts on the goal asked about, each later one
    /// on the goal the step before it opened. Empty where no proof was
    /// found or the bounds refused its derivation. A contraction at the
    /// root comes with the rule that uses both copies: a search on the
    /// contracted goal alone may weaken the copy again, and hints that
    /// stop at the contraction would contract and weaken in turn for ever.
    pub steps: Vec<Hinted>,
    /// Whether the last of the steps applies a rule invertible on its goal
    /// ([`is_invertible`](Interactive::is_invertible)); `false` without
    /// steps.
    pub invertible: bool,
}

/// A step of a [`Hint`].
///
/// Needs the cargo feature `interactive` (on by default).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hinted {
    /// The step, with the witness the search chose where the session reads
    /// it.
    pub step: Step,
    /// The witness of an `∃R` or `∀L` step (`∃` one-sided) as text, which
    /// [`witness`](Interactive::witness) reads; `None` where the step
    /// leaves it open, the search's witness being a constant the session
    /// does not have.
    pub witness: Option<String>,
}

impl Interactive {
    /// Runs the search on an open goal and returns its outcome with the
    /// first steps of the proof it found ([`Hint::steps`]). The session
    /// does not change.
    ///
    /// A goal of a session with quantifiers is closed in a copy of the
    /// session ([`close`](Self::close)), and the steps are read off the
    /// copy's derivation above the goal, each `∃R` and `∀L` with the
    /// witness the search chose where the session reads it. The steps'
    /// derivation is built within `limits` and `view`, never compacted;
    /// where they refuse it the hint has no steps.
    ///
    /// # Errors
    ///
    /// [`Error::Step`] for a goal that is not open, and the errors of the
    /// search ([`close`](Self::close)).
    pub fn hint(
        &self,
        goal: GoalId,
        options: &Options,
        view: &ViewOptions,
        limits: &Limits,
        mut stop: impl FnMut(Progress) -> bool,
    ) -> Result<Hint, Error> {
        let members = self.goal(goal)?;
        if self.forest.has_binders() {
            return self.first_order_hint(goal, options, view, limits, &mut stop);
        }
        let target = search::Goal::new(&self.forest, members)?;
        let outcome = search::prove_goal(target, self.mode, options, limits, &mut stop)?;
        let first = match outcome.verdict() {
            Verdict::Proved(proof) => self.first_steps(proof, view, limits, &mut stop)?,
            Verdict::Unprovable(_) | Verdict::Unknown(_) => None,
        };
        Ok(hint(outcome, first))
    }

    /// Returns the hint on a goal of a session with quantifiers, as
    /// [`hint`](Self::hint) says: a search cannot take such a goal's
    /// members as they are.
    fn first_order_hint(
        &self,
        goal: GoalId,
        options: &Options,
        view: &ViewOptions,
        limits: &Limits,
        mut stop: impl FnMut(Progress) -> bool,
    ) -> Result<Hint, Error> {
        let mut copy = self.clone();
        let closed = copy.close(goal, options, view, limits, &mut stop)?;
        let first = match (closed.outcome.verdict(), closed.grafted) {
            (Verdict::Proved(_), Ok(())) => {
                match copy.derivation_within(&view.with_compact(Compact::Never), limits, &mut stop)
                {
                    Ok(derivation) => {
                        let ids = copy.derivation_ids();
                        // The session numbers its inferences with a `u32`,
                        // so the index fits one.
                        let at = ids
                            .iter()
                            .position(|&g| g == goal)
                            .map(|i| InfId::new(i as u32));
                        at.and_then(|at| {
                            // A witness that is a constant the search made
                            // does not read in the session, so it stays open.
                            copy.read_steps(&derivation, at, |id| {
                                let text = copy.opened_term(ids[id.index()])?;
                                let witness = self.witness(&text).ok()?;
                                Some((witness, text))
                            })
                        })
                    }
                    Err(error) if error.is_refusal() => None,
                    Err(error) => return Err(error),
                }
            }
            _ => None,
        };
        Ok(hint(closed.outcome, first))
    }

    /// Returns the steps a proof of a goal begins with, as [`Hint::steps`]
    /// says, with whether the last is invertible, or `None` where the
    /// bounds refuse the proof's derivation.
    fn first_steps(
        &self,
        proof: &Proof,
        view: &ViewOptions,
        limits: &Limits,
        stop: impl FnMut(Progress) -> bool,
    ) -> Result<Option<(Vec<Hinted>, bool)>, Error> {
        let view = view.with_compact(Compact::Never);
        let derivation = match proof.derivation_within(&view, limits, stop) {
            Ok(derivation) => derivation,
            Err(error) if error.is_refusal() => return Ok(None),
            Err(error) => return Err(error),
        };
        Ok(self.read_steps(&derivation, derivation.root(), |_| None))
    }

    /// Returns the steps of a derivation from the inference `from` up, as
    /// [`Hint::steps`] says, with whether the last is invertible in the
    /// session. `witness` gives the witness, and its text, that a
    /// quantifier step at an inference opened its formula with. `None` for
    /// a Mix with no formula on its left.
    fn read_steps(
        &self,
        derivation: &Derivation<'_>,
        from: InfId,
        witness: impl Fn(InfId) -> Option<(Witness, String)>,
    ) -> Option<(Vec<Hinted>, bool)> {
        let mut steps = Vec::new();
        let mut at = from;
        loop {
            let inference = derivation.inference(at);
            let members = inference.sequent();
            let rule = inference.rule();
            let premise = |i: usize| derivation.inference(inference.premises()[i]).sequent();
            let step = match (rule.rule, inference.principal()) {
                (Rule::Mix, _) => {
                    let mut taken = vec![false; members.len()];
                    let positions = positions_of(premise(0), members, &mut taken);
                    let (&first, rest) = positions.split_first()?;
                    Step::new(first, rule).left(rest)
                }
                (Rule::Tensor, Some(position)) => {
                    let forest = derivation.forest();
                    let child = forest.left(derivation.occurrence(members[position]));
                    let mut left = premise(0).to_vec();
                    if let Some(i) = left
                        .iter()
                        .position(|&m| Some(derivation.occurrence(m)) == child)
                    {
                        left.remove(i);
                    }
                    let mut taken = vec![false; members.len()];
                    taken[position] = true;
                    Step::new(position, rule).left(&positions_of(&left, members, &mut taken))
                }
                (_, Some(position)) => Step::new(position, rule),
                (_, None) => Step::new(0, rule),
            };
            let invertible = self.is_invertible(members, &step);
            let given = if rule.rule == Rule::Exists {
                witness(at)
            } else {
                None
            };
            let hinted = match given {
                Some((term, text)) => Hinted {
                    step: step.with_witness(term),
                    witness: Some(text),
                },
                None => Hinted {
                    step,
                    witness: None,
                },
            };
            steps.push(hinted);
            match inference.premises() {
                [premise] if rule.is_structural() => at = *premise,
                _ => return Some((steps, invertible)),
            }
        }
    }

    /// Returns the goals the session's steps closed by a rule invertible on
    /// their conclusion ([`is_invertible`](Self::is_invertible)), in
    /// order. The session does not record whether a caller or
    /// [`invert`](Self::invert) took a step: a front end that takes back a
    /// step with the invertible steps after it goes past these.
    pub fn invertible_steps(&self) -> Vec<GoalId> {
        // The session numbers its inferences with a `u32`, so the index
        // fits one.
        (0..self.inferences.len() as u32)
            .filter(|&i| {
                let inference = &self.inferences[i as usize];
                let step = Step::new(inference.principal.unwrap_or(0), inference.rule);
                inference.rule.rule != Rule::Open && self.is_invertible(&inference.sequent, &step)
            })
            .map(GoalId::new)
            .collect()
    }

    /// Returns the session's cuts, each its goal and the member of its cut
    /// formula in the first premise ([`formula`](Self::formula) writes it,
    /// [`formula_as_written`](Self::formula_as_written) as typed), in the
    /// order of the session's [`derivation`](Self::derivation).
    pub fn cuts(&self) -> Vec<(GoalId, Member)> {
        self.postorder()
            .into_iter()
            .filter_map(|id| Some((GoalId::of(id), self.inferences[id.index()].cut?)))
            .collect()
    }
}

/// Returns the hint of an outcome and the steps read off its proof.
fn hint(outcome: Outcome, first: Option<(Vec<Hinted>, bool)>) -> Hint {
    let (steps, invertible) = first.unwrap_or_default();
    Hint {
        outcome,
        steps,
        invertible,
    }
}

/// Returns, for each member of `part`, a position of the goal `members`
/// that holds it and is not `taken`, and takes it.
fn positions_of(part: &[Member], members: &[Member], taken: &mut [bool]) -> Vec<usize> {
    part.iter()
        .filter_map(|member| {
            let at = (0..members.len()).find(|&j| !taken[j] && members[j] == *member)?;
            taken[at] = true;
            Some(at)
        })
        .collect()
}

#[cfg(all(test, feature = "parse"))]
mod tests {
    use super::*;
    use crate::linear::{Mode, Sequent};

    /// Following the hints proves a sequent whose proof contracts at its
    /// root, and the invertible steps the session took are listed.
    #[test]
    fn following_the_hints_proves_a_sequent() {
        let sequent: Sequent = "!A -o B, !A -o C |- !A -o B * C".parse().unwrap();
        let mut state = Interactive::new(&sequent, Mode::CLASSICAL).unwrap();
        let (view, limits) = (ViewOptions::default(), Limits::default());
        let mut rounds = 0;
        loop {
            let Some(goal) = state.goals().next() else {
                break;
            };
            rounds += 1;
            assert!(rounds < 100, "the hints go round");
            let hint = state
                .hint(goal, &Options::default(), &view, &limits, |_| false)
                .unwrap();
            assert!(!hint.steps.is_empty(), "no hint on {goal:?}");
            let mut at = goal;
            for hinted in &hint.steps {
                let opened = state.apply(at, &hinted.step).unwrap();
                at = opened.first().copied().unwrap_or(at);
            }
        }
        assert!(state.finished(&limits, |_| false).is_ok());
        let mut inverted = Interactive::new(&sequent, Mode::CLASSICAL).unwrap();
        let steps = inverted.invert_all(&limits).steps;
        assert_eq!(inverted.invertible_steps().len(), steps);
        assert_eq!(inverted.cuts(), []);
    }
}
