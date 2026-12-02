// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Sequentialization: from a proof net with boxes to a proof term of the
//! dyadic calculus, by the splitting tensor lemma at every box depth.
//!
//! A sub-net is given by its conclusions, all at one depth. A stage first
//! opens what needs no choice:
//! - a `⅋` conclusion is replaced by its premises, and a `⅋` rule goes
//!   below the rest;
//! - a `?` vertex conclusion gets a `?` rule, which moves its subformula
//!   into the unrestricted zone. Its copies at its depth become
//!   conclusions, each brought into the linear zone by a copy rule above
//!   the `?` rule. The subformula stays in the unrestricted zone, so the
//!   copies inside boxes are in reach when their box is proved;
//! - inside a box, the doors are such conclusions from the start, with
//!   their `?` rules below the promotion.
//!
//! Then the stage proves what is left. With Mix allowed, a sub-net in
//! several parts is proved part by part. Two literals alone are an axiom,
//! and a `!` vertex alone is the promotion of its box's contents.
//! Otherwise some `⊗` conclusion or cut link is splitting: taking it away
//! leaves its two premises in two separate parts. A cut link counts as a
//! `⊗` without a conclusion, whose rule is the cut. As in the
//! multiplicative case, its premise edge is a bridge of the plain graph,
//! the graph with every edge. For this the depth's graph is a
//! multiplicative structure: a `?` vertex or a door is a `⅋` of any arity,
//! a `!` vertex with its box is a hypothesis whose conclusions are the `!`
//! formula and its wires, and a link with the weakenings that hang on it
//! is an axiom with more conclusions.

use super::{MellStructure, SCRATCH_BYTES, VERTEX_BYTES};
use crate::Error;
use crate::limits::{Limits, Phase, Progress};
use crate::linear::fragment::Mode;
use crate::linear::nets::assemble::{Assemble, Assembly, Open, Parts, Rule};
use crate::linear::nets::kernel::Scratch;
use crate::linear::nets::{NONE, STOPPED, VertexId, afford};
use crate::linear::occurrences::Member;
use crate::linear::proofs::{Proof, ProofNode};
use crate::linear::sequents::Kind;

impl MellStructure {
    /// Turns a proof net with boxes into a proof term of its sequent.
    ///
    /// The checker accepts the term in classical mode, with Mix where the
    /// criterion allows it, and that is the mode the proof records.
    /// Without Mix, where the sequent has an intuitionistic reading, the
    /// checker accepts it in intuitionistic mode too: every sequent of the
    /// term then holds one formula in output position, as every sequent of
    /// a classical proof of such a sequent does.
    ///
    /// The term's nodes are `⅋`, `⊗`, axiom, promotion, `?`, copy, a cut
    /// for each cut link, and Mix where the structure falls apart. A
    /// weakening is a `?` rule without copies.
    ///
    /// It takes time at most quadratic in the graph. It holds within
    /// `limits.memory_bytes`, estimated before anything is made, and asks
    /// `stop` as [`is_correct`](Self::is_correct) does and once per stage.
    ///
    /// # Errors
    ///
    /// The criterion's [`NetError`](crate::linear::nets::NetError) if the structure is
    /// not a proof net; [`NetError::Refused`](crate::linear::nets::NetError::Refused)
    /// when the bound or the stop ended it.
    pub fn sequentialize(
        &self,
        limits: &Limits,
        mut stop: impl FnMut(Progress) -> bool,
    ) -> Result<Proof, Error> {
        self.sequentialized(limits, &mut stop)
    }

    /// [`sequentialize`](Self::sequentialize) with the stop as a trait
    /// object, so that its body is compiled once, not once per caller's
    /// closure.
    fn sequentialized(
        &self,
        limits: &Limits,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<Proof, Error> {
        let vertices = self.graph.vertex_count() as u64;
        let bytes = vertices.saturating_mul(VERTEX_BYTES + SCRATCH_BYTES + 8);
        afford(bytes, limits)?;
        self.correctness(&mut |progress| {
            stop(Progress {
                held_bytes: bytes,
                ..progress
            })
        })?;
        let mut run = Sequentialization {
            net: self,
            scratch: Scratch::of(&self.graph),
            proof: Assembly::with_capacity(self.len()),
        };
        let mut stages = 0;
        let mut stop = |stage: u64| {
            stages += stage;
            stop(Progress {
                held_bytes: bytes,
                ..Progress::new(Phase::Net, stage, stages)
            })
        };
        let mut roots: Vec<u32> = (0..self.forest.roots().len() as u32).collect();
        roots.extend(self.graph.cuts_in(NONE));
        let Some(root) = run.run(roots, &mut stop) else {
            return Err(STOPPED.into());
        };
        let mode = if self.criterion.mix {
            Mode::CLASSICAL.with_mix()
        } else {
            Mode::CLASSICAL
        };
        let proof = Proof::new(self.forest.clone(), run.proof.nodes, root)
            .expect("premises precede conclusions and every occurrence is the forest's")
            .with_mode(mode);
        debug_assert_eq!(proof.check(mode), Ok(()));
        debug_assert!(
            self.criterion.mix
                || self.reading().is_err()
                || proof.check(Mode::INTUITIONISTIC).is_ok()
        );
        Ok(proof)
    }
}

/// A sequentialization in progress.
struct Sequentialization<'a> {
    /// The proof net.
    net: &'a MellStructure,
    /// Working memory for the searches. The conclusions handled are
    /// deleted in it, so a sub-net is what its conclusions reach.
    scratch: Scratch,
    /// The proof so far: a sub-net to prove is named by its conclusions,
    /// graph vertices of one depth.
    proof: Assembly<Vec<u32>>,
}

impl Sequentialization<'_> {
    /// Returns the occurrence of a structure vertex as a member.
    fn member(&self, v: u32) -> Member {
        Member::from(self.net.occurrence[v as usize])
    }

    /// Opens the copies of a `?` vertex or door at its depth: each becomes
    /// a conclusion, brought into the linear zone by a copy rule.
    fn copies(&self, source: u32, gamma: &mut Vec<u32>, rules: &mut Vec<Open>) {
        let graph = &self.net.graph;
        for w in graph.wires(source) {
            if w < graph.vertex_offset() && graph.parent_edge(w) == source {
                rules.push(Open::Copy(self.net.occurrence[w as usize]));
                gamma.push(w);
            }
        }
    }
}

impl Sequentialization<'_> {
    /// Opens the `⅋` and `?` conclusions of a sub-net and its doors, in
    /// place in `gamma`, and leaves their rules to apply below the rest.
    fn open(&mut self, gamma: &mut Vec<u32>) {
        let net = self.net;
        let graph = &net.graph;
        let n = graph.vertex_offset();
        let first_cut = graph.first_cut();
        let mut rules = Vec::new();
        // A conclusion opened without a premise to take its place is
        // marked `NONE` and dropped at the end, so that each costs constant
        // time.
        let mut i = 0;
        while i < gamma.len() {
            let c = gamma[i];
            if c >= first_cut {
                i += 1;
                continue;
            }
            if c >= n {
                gamma[i] = NONE;
                i += 1;
                self.scratch.delete(c);
                self.copies(c, gamma, &mut rules);
                continue;
            }
            match net.kind(c) {
                Kind::Par => {
                    let mut premises = net.premises(VertexId::new(c));
                    let (l, r) = (premises.next().unwrap(), premises.next().unwrap());
                    self.scratch.delete(c);
                    rules.push(Open::Par(net.occurrence[c as usize]));
                    gamma[i] = l.get();
                    gamma.push(r.get());
                }
                Kind::Quest => {
                    gamma[i] = NONE;
                    i += 1;
                    self.scratch.delete(c);
                    rules.push(Open::Quest(net.occurrence[c as usize]));
                    self.copies(c, gamma, &mut rules);
                }
                Kind::Atom
                | Kind::DualAtom
                | Kind::Tensor
                | Kind::Bang
                | Kind::One
                | Kind::Bot
                | Kind::Top
                | Kind::Zero
                | Kind::With
                | Kind::Plus
                | Kind::Forall
                | Kind::Exists => i += 1,
            }
        }
        gamma.retain(|&c| c != NONE);
        if !rules.is_empty() {
            self.proof.apply(Rule::Opened(rules));
        }
    }

    /// Leaves the steps that prove a connected sub-net by its splitting
    /// `⊗` conclusion or cut link: the two sides and the rule after them.
    fn split(&mut self, gamma: Vec<u32>) {
        let net = self.net;
        let graph = &net.graph;
        let n = graph.vertex_offset();
        let first_cut = graph.first_cut();
        // The splitting ⊗ conclusion with the smallest id: one whose
        // premise edge is a bridge. Else the splitting cut vertex with
        // the smallest id: one whose edge to its end in a cut formula's
        // tree is a bridge.
        let tensor = gamma
            .iter()
            .copied()
            .filter(|&c| c < n && net.kind(c) == Kind::Tensor)
            .filter(|&c| {
                let l = net.premises(VertexId::new(c)).next().unwrap().get();
                self.scratch.is_bridge(c, l)
            })
            .min();
        let cut = || {
            gamma
                .iter()
                .copied()
                .filter(|&c| c >= first_cut)
                .filter(|&c| self.scratch.is_bridge(c, graph.cut_ends(c).0))
                .min()
        };
        let (split, l, r) = match tensor {
            Some(t) => {
                let mut premises = net.premises(VertexId::new(t));
                let (l, r) = (
                    premises.next().unwrap().get(),
                    premises.next().unwrap().get(),
                );
                (t, l, r)
            }
            None => {
                let c = cut().expect(
                    "a connected proof net that is no link and no box has a splitting ⊗ or \
                     cut link",
                );
                let (a, d) = graph.cut_ends(c);
                (c, a, d)
            }
        };
        self.scratch.delete(split);
        graph.search(&mut self.scratch, [l]);
        let (mut left, mut right) = (vec![l], vec![r]);
        for &c in &gamma {
            if c == split {
                continue;
            }
            if self.scratch.reached(c) {
                left.push(c);
            } else {
                right.push(c);
            }
        }
        let occurrence = net.occurrence[l as usize];
        self.proof.apply(if split < n {
            Rule::Tensor(net.occurrence[split as usize])
        } else {
            Rule::Cut(occurrence)
        });
        self.proof.prove(right);
        self.proof.prove(left);
    }
}

impl Assemble for Sequentialization<'_> {
    type Goal = Vec<u32>;

    fn assembly(&mut self) -> &mut Assembly<Self::Goal> {
        &mut self.proof
    }

    /// Runs one stage on the sub-net with the given conclusions. It opens
    /// the `⅋` and `?` conclusions and the doors. Then it proves the
    /// sub-net by an axiom, or pushes the steps that prove it: its parts
    /// with a Mix after each but the first; the contents of its box and the
    /// promotion; or the two sides of its splitting `⊗` or cut link, and
    /// the rule after them.
    fn stage(&mut self, mut gamma: Self::Goal) {
        self.open(&mut gamma);
        let net = self.net;
        let graph = &net.graph;
        let n = graph.vertex_offset();
        let parts = graph.search(&mut self.scratch, gamma.iter().copied());
        if parts > 1 {
            debug_assert!(net.criterion.mix, "a proof net without Mix is connected");
            // The parts in the order of their first conclusion.
            let parts = Parts::of(gamma.iter().map(|&c| self.scratch.component(c)));
            let mut goals: Vec<Vec<u32>> = vec![Vec::new(); parts.len()];
            for &c in &gamma {
                goals[parts.index(self.scratch.component(c))].push(c);
            }
            parts.leave(&mut self.proof, goals);
        } else if gamma
            .iter()
            .all(|&c| c < n && net.forest.is_literal(net.occurrence[c as usize]))
        {
            debug_assert!(
                gamma.len() == 2 && net.partner[gamma[0] as usize] == gamma[1],
                "a connected sub-net of literals is one link"
            );
            let (x, y) = (self.member(gamma[0]), self.member(gamma[1]));
            self.proof.proved_by(ProofNode::Ax(x.min(y), x.max(y)));
        } else if let [bang] = gamma[..]
            && bang < n
            && net.kind(bang) == Kind::Bang
        {
            self.scratch.delete(bang);
            let premise = net.premises(VertexId::new(bang)).next().unwrap().get();
            let mut contents = vec![premise];
            contents.extend(graph.doors_in(bang));
            contents.extend(graph.cuts_in(bang));
            self.proof.apply(Rule::Bang(net.occurrence[bang as usize]));
            self.proof.prove(contents);
        } else {
            self.split(gamma);
        }
    }
}
