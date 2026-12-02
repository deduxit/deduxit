// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Ordinary logic's check of a model: the arrows order the worlds, the
//! atoms forced grow along them, and forcing is read intuitionistically
//! (or classically, on one world).

use super::{MODEL_CELLS, Model};
use crate::Error;
use crate::limits::{Limits, Phase, Progress, Refusal};
use crate::ordinary::{Logic, Node, NodeId, Sequent};

/// The bytes the check holds per world besides the table: its atoms' and
/// arrows' vectors, the arrows into it, its place in the order, its
/// pending count and two flags.
const WORLD_BYTES: u64 = 4 * 24 + 4 + 8 + 2;

/// The bytes the check holds per atom a world forces: its index, and at
/// most one entry of the map of names (a name and an index, with the
/// map's own share).
const ATOM_BYTES: u64 = 4 + 32;

/// What each world of a model forces, for every formula of a sequent's
/// arena, as [`Model::forcing`] computes it.
#[derive(Clone, Debug)]
pub struct Forcing {
    /// The number of formulas in the sequent's arena: the bits per world.
    width: usize,
    /// A bit per world and formula.
    table: Vec<u64>,
    /// Per world, whether the sequent holds there: at every world at or
    /// above it that forces every hypothesis, the conclusion is forced.
    holds: Vec<bool>,
    /// Per world, whether it forces every hypothesis and not the
    /// conclusion.
    fails: Vec<bool>,
    /// The arrows of each world, for the search of a failing world above.
    arrows: Vec<Vec<u32>>,
}

impl Forcing {
    /// Returns whether `world` forces the formula `id` of the sequent's
    /// arena.
    ///
    /// # Panics
    ///
    /// For a world or a formula outside the model or the arena.
    pub fn forces(&self, world: u32, id: NodeId) -> bool {
        assert!(id.index() < self.width, "a formula of the sequent's arena");
        assert!((world as usize) < self.holds.len(), "a world of the model");
        let cell = world as usize * self.width + id.index();
        self.table[cell / 64] >> (cell % 64) & 1 == 1
    }

    /// Returns what `world` forces of every formula of the sequent's
    /// arena, each operand before its formula.
    ///
    /// # Panics
    ///
    /// For a world outside the model.
    pub fn at(&self, world: u32) -> impl Iterator<Item = (NodeId, bool)> + '_ {
        (0..self.width).map(move |id| {
            let id = NodeId(id as u32);
            (id, self.forces(world, id))
        })
    }

    /// Returns whether the sequent holds at `world`: every world at or
    /// above it that forces every formula left of `⊢` forces the formula
    /// right of it (`⊥` where there is none; classically, one of them).
    ///
    /// # Panics
    ///
    /// For a world outside the model.
    pub fn holds(&self, world: u32) -> bool {
        self.holds[world as usize]
    }

    /// Returns a world where the sequent fails, one that forces every
    /// formula left of `⊢` and not the formula right of it, or `None` where
    /// it holds at every world.
    pub fn failing_anywhere(&self) -> Option<u32> {
        self.fails.iter().position(|&fails| fails).map(|w| w as u32)
    }

    /// Returns a world at or above `world` where the sequent fails, one
    /// that forces every formula left of `⊢` and not the formula right of
    /// it, or `None` where the sequent holds at `world`.
    ///
    /// # Panics
    ///
    /// For a world outside the model.
    pub fn failing(&self, world: u32) -> Option<u32> {
        let mut seen = vec![false; self.fails.len()];
        let mut stack = vec![world];
        while let Some(w) = stack.pop() {
            if std::mem::replace(&mut seen[w as usize], true) {
                continue;
            }
            if self.fails[w as usize] {
                return Some(w);
            }
            stack.extend(&self.arrows[w as usize]);
        }
        None
    }
}

impl Model {
    /// Checks that the model is one of `logic` and computes what each of
    /// its worlds forces, for every formula of the sequent's arena.
    ///
    /// A model of the logic has:
    /// - at least one world, the model's world among them;
    /// - every arrow to a world of the model, and no cycle of arrows (the
    ///   order is a partial order: two worlds each above the other would
    ///   be one world);
    /// - every world forcing the atoms, and `⊥`, of every world below it;
    /// - `⊥` forced only in minimal logic;
    /// - one world in classical logic.
    ///
    /// An atom the sequent does not name changes nothing the sequent's
    /// formulas force, though it must grow along the arrows as the others
    /// do. An arrow written twice is one arrow.
    ///
    /// Forcing is computed world by world, the worlds above first. An atom
    /// is forced where the world forces it, and `⊥` where the world forces
    /// it (minimal logic). `∧` and `∨` follow from their parts there. An
    /// implication, a negation (`¬A` read as `A → ⊥`) or an equivalence is
    /// forced where it holds there and is forced at every world directly
    /// above, which then forces it at every world above. The stop is asked
    /// once per world in each pass over the worlds. Besides the table
    /// ([`MODEL_CELLS`]) the check holds a few words per world, arrow and
    /// atom, which `limits.memory_bytes` bounds.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidModel`] for a model that is not one of the logic, naming
    /// what fails; [`Error::Succedents`] for more than one formula right
    /// of `⊢` outside classical logic; [`Refusal::Memory`] where the check
    /// would compute more than [`MODEL_CELLS`] cells or hold more than
    /// `limits.memory_bytes`, and [`Refusal::Stopped`] when the stop
    /// fired, neither a verdict on the model.
    pub fn forcing(
        &self,
        sequent: &Sequent,
        logic: Logic,
        limits: &Limits,
        mut stop: impl FnMut(Progress) -> bool,
    ) -> Result<Forcing, Error> {
        self.forcing_with(sequent, logic, limits, &mut stop)
    }

    /// [`forcing`](Self::forcing) with the stop as a trait object, so that
    /// the check is compiled once, not once per caller's closure.
    fn forcing_with(
        &self,
        sequent: &Sequent,
        logic: Logic,
        limits: &Limits,
        mut stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<Forcing, Error> {
        sequent.formulas().propositional("a Kripke model's check")?;
        if logic != Logic::Classical && sequent.right().len() > 1 {
            return Err(Error::Succedents {
                count: sequent.right().len(),
            });
        }
        let flaw = |world: Option<usize>, reason: String| Error::InvalidModel {
            reason,
            world: world.and_then(|w| u32::try_from(w).ok()),
        };
        let worlds = self.worlds.len();
        if worlds == 0 {
            return Err(flaw(None, "no world".to_owned()));
        }
        if self.world as usize >= worlds {
            return Err(flaw(
                None,
                format!(
                    "the model's world {} is not one of its {worlds} worlds",
                    self.world
                ),
            ));
        }
        if logic == Logic::Classical && worlds > 1 {
            return Err(flaw(
                None,
                format!("{worlds} worlds where classical logic has one"),
            ));
        }
        let formulas = sequent.formulas();
        let width = formulas.len();
        let (arrows, atoms) = self.worlds.iter().fold((0u64, 0u64), |(r, a), w| {
            (
                r.saturating_add(w.arrows.len() as u64),
                a.saturating_add(w.atoms.len() as u64),
            )
        });
        // Each count is below 2^64 saturating, so the product saturates.
        let cells = (worlds as u64)
            .saturating_add(arrows)
            .saturating_mul(width as u64);
        let refused = |limit_bytes: u64, needed: u64| {
            Err(Error::Refused(Refusal::memory(
                Phase::Check,
                limit_bytes,
                Some(needed),
            )))
        };
        if cells > MODEL_CELLS {
            return refused(MODEL_CELLS / 8, cells / 8);
        }
        // What the passes below hold besides the table: `WORLD_BYTES` per
        // world, two indices per arrow and `ATOM_BYTES` per atom.
        let held = (worlds as u64)
            .saturating_mul(WORLD_BYTES)
            .saturating_add(arrows.saturating_mul(8))
            .saturating_add(atoms.saturating_mul(ATOM_BYTES))
            .saturating_add(cells / 8);
        if let Some(limit) = limits.memory_bytes
            && held > limit
        {
            return refused(limit, held);
        }
        let mut polls = 0u64;
        let mut poll = |stop: &mut dyn FnMut(Progress) -> bool| {
            polls += 1;
            if stop(Progress::new(Phase::Check, 1, polls)) {
                Err(Error::Refused(Refusal::stopped(Phase::Check)))
            } else {
                Ok(())
            }
        };
        // Each world's atoms as sorted indices: the sequent's atoms keep
        // their own, below `named`, and the other names follow.
        let named = formulas.atom_names().len();
        let mut index: crate::hash::HashMap<&str, u32> = formulas
            .atom_names()
            .iter()
            .enumerate()
            .map(|(i, name)| (name.as_str(), i as u32))
            .collect();
        let mut forced: Vec<Vec<u32>> = Vec::with_capacity(worlds);
        for world in &self.worlds {
            poll(&mut stop)?;
            let mut ids: Vec<u32> = world
                .atoms
                .iter()
                .map(|name| {
                    let next = u32::try_from(index.len()).unwrap_or(u32::MAX);
                    *index.entry(name.as_str()).or_insert(next)
                })
                .collect();
            ids.sort_unstable();
            ids.dedup();
            forced.push(ids);
        }
        // Each world's arrows, each once, checked: to a world of the
        // model that forces all this one forces. A world's atoms are
        // looked up in each world directly above it, between two polls.
        let mut above: Vec<Vec<u32>> = Vec::with_capacity(worlds);
        for (n, world) in self.worlds.iter().enumerate() {
            poll(&mut stop)?;
            if world.falsity && logic != Logic::Minimal {
                return Err(flaw(
                    Some(n),
                    format!("world {n} forces ⊥ in {logic} logic"),
                ));
            }
            let mut ups = world.arrows.clone();
            ups.sort_unstable();
            ups.dedup();
            for &up in &ups {
                let Some(higher) = self.worlds.get(up as usize) else {
                    return Err(flaw(
                        Some(n),
                        format!(
                            "world {n} has an arrow to world {up}, which the model does not \
                             have"
                        ),
                    ));
                };
                let superset = &forced[up as usize];
                if forced[n].iter().any(|a| superset.binary_search(a).is_err())
                    || (world.falsity && !higher.falsity)
                {
                    return Err(flaw(
                        Some(up as usize),
                        format!("world {up} above world {n} does not force all it forces"),
                    ));
                }
            }
            above.push(ups);
        }
        // The worlds in an order where each comes after every world above
        // it (Kahn's algorithm on the arrows reversed); a world left out
        // lies on arrows that go round.
        let mut pending: Vec<usize> = above.iter().map(Vec::len).collect();
        let mut into: Vec<Vec<u32>> = vec![Vec::new(); worlds];
        for (n, ups) in above.iter().enumerate() {
            for &up in ups {
                into[up as usize].push(n as u32);
            }
        }
        let mut ready: Vec<u32> = (0..worlds as u32)
            .filter(|&n| pending[n as usize] == 0)
            .collect();
        let mut order = Vec::with_capacity(worlds);
        while let Some(n) = ready.pop() {
            order.push(n);
            for &low in &into[n as usize] {
                pending[low as usize] -= 1;
                if pending[low as usize] == 0 {
                    ready.push(low);
                }
            }
        }
        drop(into);
        if order.len() < worlds {
            let round = (0..worlds).find(|&n| pending[n] > 0).unwrap_or(0);
            return Err(flaw(
                Some(round),
                format!(
                    "the arrows go round through world {round}: worlds above each other are \
                     one world"
                ),
            ));
        }
        // A bit per world and formula; below `MODEL_CELLS` the index fits.
        let mut table = vec![0u64; (worlds * width).div_ceil(64)];
        let get = |table: &[u64], cell: usize| table[cell / 64] >> (cell % 64) & 1 == 1;
        for &n in &order {
            poll(&mut stop)?;
            let n = n as usize;
            let falsity = self.worlds[n].falsity;
            // The sequent's atoms the world forces: a prefix of its own.
            let known = &forced[n][..forced[n].partition_point(|&a| (a as usize) < named)];
            for id in 0..width {
                let at = |table: &[u64], k: NodeId| get(table, n * width + k.index());
                // An implication holds where it holds locally and at every
                // world directly above, which holds it at every world above.
                let higher = |table: &[u64]| {
                    above[n]
                        .iter()
                        .all(|&up| get(table, up as usize * width + id))
                };
                let t = &table[..];
                let value = match formulas.node(NodeId(id as u32)) {
                    Node::Atom(a) => known.binary_search(&a).is_ok(),
                    Node::True => true,
                    Node::False => falsity,
                    Node::And(a, b) => at(t, a) && at(t, b),
                    Node::Or(a, b) => at(t, a) || at(t, b),
                    Node::Not(a) => (!at(t, a) || falsity) && higher(t),
                    Node::Implies(a, b) => (!at(t, a) || at(t, b)) && higher(t),
                    Node::Iff(a, b) => at(t, a) == at(t, b) && higher(t),
                    Node::Forall(_) | Node::Exists(_) => {
                        unreachable!("{}", crate::ordinary::REFUSED)
                    }
                };
                let cell = n * width + id;
                table[cell / 64] |= u64::from(value) << (cell % 64);
            }
        }
        let is = |n: usize, k: NodeId| get(&table, n * width + k.index());
        let fails: Vec<bool> = (0..worlds)
            .map(|n| {
                sequent.left().iter().all(|&h| is(n, h))
                    && match sequent.right() {
                        [] => !self.worlds[n].falsity,
                        right => right.iter().all(|&c| !is(n, c)),
                    }
            })
            .collect();
        let mut holds = vec![true; worlds];
        for &n in &order {
            let n = n as usize;
            holds[n] = !fails[n] && above[n].iter().all(|&up| holds[up as usize]);
        }
        Ok(Forcing {
            width,
            table,
            holds,
            fails,
            arrows: above,
        })
    }

    /// Checks that the model refutes the sequent in `logic`: it is a model
    /// of the logic ([`forcing`](Self::forcing)), and its world forces
    /// every formula left of `⊢` and not the formula right of it (`⊥`
    /// where there is none; classically, none of them).
    ///
    /// # Errors
    ///
    /// As [`forcing`](Self::forcing), and [`Error::InvalidModel`] naming the
    /// hypothesis the model's world does not force or the conclusion it
    /// forces.
    pub fn refutes(
        &self,
        sequent: &Sequent,
        logic: Logic,
        limits: &Limits,
        stop: impl FnMut(Progress) -> bool,
    ) -> Result<(), Error> {
        let forcing = self.forcing(sequent, logic, limits, stop)?;
        let formulas = sequent.formulas();
        let world = self.world;
        let flaw = |reason: String| Error::InvalidModel {
            reason,
            world: Some(world),
        };
        if let Some(&h) = sequent.left().iter().find(|&&h| !forcing.forces(world, h)) {
            return Err(flaw(format!(
                "world {world} does not force the hypothesis {}",
                formulas.formula(h)
            )));
        }
        if let Some(&c) = sequent.right().iter().find(|&&c| forcing.forces(world, c)) {
            return Err(flaw(format!(
                "world {world} forces the conclusion {}",
                formulas.formula(c)
            )));
        }
        if sequent.right().is_empty() && self.worlds[world as usize].falsity {
            return Err(flaw(format!("world {world} forces ⊥")));
        }
        Ok(())
    }
}
