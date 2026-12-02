// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! A finished session's derivation translated into a proof term.

use super::Interactive;
use crate::Error;
use crate::limits::{Limits, Progress};
use crate::linear::occurrences::Member;
use crate::linear::proofs::Rule;
use crate::linear::proofs::{Branch, Proof, ProofNode, ProofNodeId};
use crate::linear::sequents::Kind;
use crate::view::InfId;

impl Interactive {
    /// Returns the session's inferences in postorder, premises before
    /// conclusions: the order of [`derivation`](Self::derivation).
    pub(super) fn postorder(&self) -> Vec<InfId> {
        crate::goal_tree::postorder(self.inferences.len(), |i| {
            &self.inferences[i.index()].premises[..]
        })
    }

    /// Returns the proof of the finished derivation: its proof term, which
    /// the checker has accepted in the session's mode.
    ///
    /// A witness still open becomes a fresh constant: an eigenvariable that
    /// no `∀` step introduces. The checker always runs. It never rejects a
    /// derivation built through this interface, but the session is not
    /// trusted more than a search engine.
    ///
    /// # Errors
    ///
    /// [`Error::OpenGoals`] while goals are open. [`Error::Check`] when the
    /// checker rejects the term, or gives the check up within `limits` or
    /// when `stop` fires (with
    /// [`CheckError::Refused`](crate::linear::CheckError::Refused)).
    pub fn finished(
        &self,
        limits: &Limits,
        stop: impl FnMut(Progress) -> bool,
    ) -> Result<Proof, Error> {
        let open = self.goals().count();
        if open > 0 {
            return Err(Error::OpenGoals { count: open });
        }
        let mut terms = Terms {
            state: self,
            nodes: Vec::with_capacity(self.inferences.len()),
        };
        let mut root = terms.term(InfId::new(0));
        for &r in self.forest.roots() {
            if self.forest.kind(r) == Kind::Quest {
                root = terms.push(ProofNode::Quest(Member::from(r), root));
            }
        }
        let nodes = terms.nodes;
        let proof = match &self.fo {
            Some(q) => Proof::with_instances(self.forest.clone(), &q.closed_table()?, nodes, root)?,
            None => Proof::new(self.forest.clone(), nodes, root)?,
        }
        .with_mode(self.mode);
        proof.check_within(self.mode, limits, stop)?;
        Ok(proof)
    }
}

/// The translation of a finished derivation into a proof term.
///
/// Every rule becomes its node, except for the `?` rules. A dereliction
/// becomes a copy, and a contraction or `?w` becomes nothing. A `?` formula
/// lives in the unrestricted zone from the point where it enters the
/// derivation, and its `?` node goes there: below the rule that introduces
/// it as a subformula, or below the root for a `?` formula of the sequent.
/// So every copy sits above its `?` node, as the checker needs, and the
/// linear zone holds no `?` formula above its entry, as a `!` needs.
pub(super) struct Terms<'a> {
    /// The finished derivation.
    state: &'a Interactive,
    /// The arena being built, premises before conclusions.
    nodes: Vec<ProofNode>,
}

impl Terms<'_> {
    /// Appends a node and returns its id.
    pub(super) fn push(&mut self, node: ProofNode) -> ProofNodeId {
        self.nodes.push(node);
        ProofNodeId::new(self.nodes.len() as u32 - 1)
    }

    /// Builds the term of the subtree at `root`, and returns its root node.
    ///
    /// It uses no recursion: a derivation read from a file can be as high
    /// as its formulas are deep. The steps still to take wait on one stack
    /// and the terms of the finished subtrees on another. They are taken in
    /// the order a recursion would take them: premises left to right, and a
    /// rule after its premises.
    pub(super) fn term(&mut self, root: InfId) -> ProofNodeId {
        use Rule::*;
        /// What is left to do.
        enum Step {
            /// Build the term of the subtree at an inference.
            Visit(InfId),
            /// Put the `?` nodes of the `?` formulas among these, which the
            /// rule below introduced, on top of the term just built.
            Quests([Option<Member>; 2]),
            /// Put an inference's own node on the terms of its premises.
            Build(InfId),
        }
        let state = self.state;
        let f = &state.forest;
        let mut steps = vec![Step::Visit(root)];
        let mut done: Vec<ProofNodeId> = Vec::new();
        while let Some(step) = steps.pop() {
            let id = match step {
                Step::Visit(id) | Step::Build(id) => id,
                Step::Quests(introduced) => {
                    let mut node = done.pop().expect("the premise's term");
                    for x in introduced.into_iter().flatten() {
                        if f.kind(state.occurrence(x)) == Kind::Quest {
                            node = self.push(ProofNode::Quest(x, node));
                        }
                    }
                    done.push(node);
                    continue;
                }
            };
            let inference = &state.inferences[id.index()];
            let sequent = &inference.sequent;
            let premises = &inference.premises;
            let o = || {
                sequent[inference
                    .principal
                    .expect("every rule but ax and mix has one")]
            };
            let principal = || state.occurrence(o());
            // The member of a subformula of the principal formula, under
            // its frame.
            let a = || {
                state.child(
                    o(),
                    f.left(principal()).expect("a connective with a subformula"),
                )
            };
            let b = || state.child(o(), f.right(principal()).expect("a binary connective"));
            let rule = inference.rule.rule;
            if matches!(step, Step::Visit(_)) {
                // The subformulas each premise's sequent gains from the
                // rule.
                let introduced: [[Option<Member>; 2]; 2] = match rule {
                    Forall | Exists => [[state.body(id), None], [None; 2]],
                    Ax | One | Top => {
                        #[expect(
                            clippy::wildcard_enum_match_arm,
                            reason = "the arm holds three rules"
                        )]
                        let leaf = match rule {
                            Ax => ProofNode::Ax(sequent[0], sequent[1]),
                            One => ProofNode::One(o()),
                            _ => ProofNode::Top(o()),
                        };
                        let leaf = self.push(leaf);
                        done.push(leaf);
                        continue;
                    }
                    // Neither is a node: the subtree's term is its
                    // premise's.
                    Contraction | Weakening => {
                        steps.push(Step::Visit(premises[0]));
                        continue;
                    }
                    Par => [[Some(a()), Some(b())], [None; 2]],
                    Bot | AffineWeakening | Mix => [[None; 2]; 2],
                    PlusLeft | Promotion | Dereliction => [[Some(a()), None], [None; 2]],
                    PlusRight => [[Some(b()), None], [None; 2]],
                    With | Tensor => [[Some(a()), None], [Some(b()), None]],
                    Cut => {
                        let (a, dual) = state
                            .cut_pair(inference.cut.expect("a cut names its formula"))
                            .expect("a session's cut is on a cut formula or its instance");
                        [[Some(a), None], [Some(dual), None]]
                    }
                    Open => unreachable!("no goal is open"),
                };
                steps.push(Step::Build(id));
                for (&premise, introduced) in premises.iter().zip(introduced).rev() {
                    steps.push(Step::Quests(introduced));
                    steps.push(Step::Visit(premise));
                }
                continue;
            }
            let mut premise = || done.pop().expect("a premise's term");
            let node = match rule {
                Forall => ProofNode::Forall(
                    o(),
                    state
                        .introduced(id)
                        .expect("a ∀ step introduces an eigenvariable"),
                    premise(),
                ),
                Exists => ProofNode::Exists(
                    o(),
                    state.shown_witness(id).expect("an ∃ step has a witness"),
                    premise(),
                ),
                Par => ProofNode::Par(o(), premise()),
                Bot => ProofNode::Bot(o(), premise()),
                PlusLeft => ProofNode::Plus(o(), Branch::Left, premise()),
                PlusRight => ProofNode::Plus(o(), Branch::Right, premise()),
                Promotion => ProofNode::Bang(o(), premise()),
                Dereliction => ProofNode::Copy(a(), premise()),
                AffineWeakening => ProofNode::Weaken(o(), premise()),
                With => {
                    let (r, l) = (premise(), premise());
                    ProofNode::With(o(), l, r)
                }
                Tensor => {
                    let (r, l) = (premise(), premise());
                    ProofNode::Tensor(o(), l, r)
                }
                Mix => {
                    let (r, l) = (premise(), premise());
                    ProofNode::Mix(l, r)
                }
                Cut => {
                    let (r, l) = (premise(), premise());
                    ProofNode::Cut(inference.cut.expect("a cut names its formula"), l, r)
                }
                Ax | One | Top | Contraction | Weakening | Open => {
                    unreachable!("a rule that is no node over its premises")
                }
            };
            let node = self.push(node);
            done.push(node);
        }
        done.pop().expect("the root's term")
    }
}
