// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Modal logic's check of a model: the arrows are the accessibility
//! relation as written, the relation must meet the system's frame
//! conditions, and each world is read classically.

use super::{MODEL_CELLS, Model};
use crate::Error;
use crate::limits::{Limits, Meter, Phase, Progress, Refusal};
use crate::modal::{CHECKED, Condition, Frame, Node, NodeId, Sequent, System};

/// The bytes the check holds per world besides the table: its arrows'
/// vector, its atoms' vector, its place in the failing list and a flag.
const WORLD_BYTES: u64 = 3 * 24 + 2;

/// The bytes the check holds per atom a world forces: its index, and at
/// most one entry of the map of names (a name and an index, with the
/// map's own share).
const ATOM_BYTES: u64 = 4 + 32;

/// The units of work between two asks of the stop in the frame check.
const POLL: u64 = 1 << 12;

/// What each world of a model makes true, for every formula of a modal
/// sequent's arena, as [`Model::truth`] computes it.
#[derive(Clone, Debug)]
pub struct Truth {
    /// The number of formulas in the sequent's arena: the bits per world.
    width: usize,
    /// A bit per world and formula.
    table: Vec<u64>,
    /// The worlds each world sees, sorted, each once.
    sees: Vec<Vec<u32>>,
    /// Per world, whether the sequent fails there: every formula left of
    /// `⊢` true and every one right of it false.
    fails: Vec<bool>,
    /// The model's world.
    world: u32,
}

impl Truth {
    /// Returns whether the formula `id` of the sequent's arena is true at
    /// `world`.
    ///
    /// # Panics
    ///
    /// For a world or a formula outside the model or the arena.
    pub fn holds(&self, world: u32, id: NodeId) -> bool {
        assert!(id.index() < self.width, "a formula of the sequent's arena");
        assert!((world as usize) < self.fails.len(), "a world of the model");
        let cell = world as usize * self.width + id.index();
        self.table[cell / 64] >> (cell % 64) & 1 == 1
    }

    /// Returns what `world` makes true of every formula of the sequent's
    /// arena, each operand before its formula.
    ///
    /// # Panics
    ///
    /// For a world outside the model.
    pub fn at(&self, world: u32) -> impl Iterator<Item = (NodeId, bool)> + '_ {
        (0..self.width).map(move |id| {
            let id = NodeId::new(id);
            (id, self.holds(world, id))
        })
    }

    /// Returns whether the sequent holds at `world`: some formula left of
    /// `⊢` is false there, or some formula right of it true.
    ///
    /// # Panics
    ///
    /// For a world outside the model.
    pub fn sequent_holds(&self, world: u32) -> bool {
        !self.fails[world as usize]
    }

    /// Returns a world where the sequent fails, the model's own world
    /// where it fails there, or `None` where it holds at every world.
    pub fn failing(&self) -> Option<u32> {
        if self.fails[self.world as usize] {
            return Some(self.world);
        }
        self.fails.iter().position(|&fails| fails).map(|w| w as u32)
    }

    /// Returns why a modal formula has its value at `world`: for `□A`
    /// false or `◇A` true there, a world it sees where `A` is false or
    /// true. `None` for every other formula and value, whose reason is
    /// every world it sees, or none.
    ///
    /// # Panics
    ///
    /// For a world or a formula outside the model or the arena.
    pub fn witness(&self, sequent: &Sequent, world: u32, id: NodeId) -> Option<u32> {
        let value = self.holds(world, id);
        let (operand, wanted) = match sequent.formulas().node(id) {
            Node::Box(a) if !value => (a, false),
            Node::Diamond(a) if value => (a, true),
            Node::Atom(_)
            | Node::True
            | Node::False
            | Node::Not(_)
            | Node::And(..)
            | Node::Or(..)
            | Node::Implies(..)
            | Node::Iff(..)
            | Node::Box(_)
            | Node::Diamond(_) => return None,
        };
        self.sees[world as usize]
            .iter()
            .copied()
            .find(|&seen| self.holds(seen, operand) == wanted)
    }
}

impl Model {
    /// Returns the first frame condition of `system` that the model's
    /// relation does not meet, in the order of [`CHECKED`], with
    /// the worlds that show it; `None` where it meets them all, so that
    /// the model is one of the system.
    ///
    /// The relation is the arrows as written: an arrow written twice is
    /// one arrow, and nothing is added to it.
    ///
    /// The stop is asked every few thousand units of work: a world, an
    /// arrow, and for a transitive or a euclidean system every world
    /// looked up among the arrows of another.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidModel`] for a model of no world, whose own world is none
    /// of its worlds, with an arrow to a world it does not have, or with a
    /// world that forces `⊥`, which no modal model does;
    /// [`Refusal::Work`] past `limits.work` and [`Refusal::Stopped`] when
    /// the stop fired, neither a verdict on the model.
    pub fn frame_fault(
        &self,
        system: System,
        limits: &Limits,
        mut stop: impl FnMut(Progress) -> bool,
    ) -> Result<Option<Frame>, Error> {
        let sees = self.shape()?;
        let mut meter = meter(limits);
        frame_fault(&sees, system, &mut meter, &mut stop)
    }

    /// Checks that the model is one of `system` ([`frame_fault`](Self::frame_fault))
    /// and computes what each of its worlds makes true, for every formula
    /// of the sequent's arena.
    ///
    /// An atom is true at a world where the world forces it. `¬`, `∧`,
    /// `∨`, `→` and `↔` are read at the world, classically. `□A` is true
    /// at a world where `A` is true at every world it sees, `◇A` where `A`
    /// is true at some world it sees. An atom the sequent does not name
    /// changes nothing.
    ///
    /// # Errors
    ///
    /// As [`frame_fault`](Self::frame_fault), and [`Error::InvalidModel`] naming
    /// the frame condition the model does not meet, with its worlds;
    /// [`Refusal::Memory`] where the check would compute more than
    /// [`MODEL_CELLS`] cells (a world or an arrow, times a formula of the
    /// arena) or hold more than `limits.memory_bytes`, neither a verdict
    /// on the model.
    pub fn truth(
        &self,
        sequent: &Sequent,
        system: System,
        limits: &Limits,
        mut stop: impl FnMut(Progress) -> bool,
    ) -> Result<Truth, Error> {
        let worlds = self.worlds.len();
        let width = sequent.formulas().len();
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
        let held = (worlds as u64)
            .saturating_mul(WORLD_BYTES)
            .saturating_add(arrows.saturating_mul(4))
            .saturating_add(atoms.saturating_mul(ATOM_BYTES))
            .saturating_add(cells / 8);
        if let Some(limit) = limits.memory_bytes
            && held > limit
        {
            return refused(limit, held);
        }
        let sees = self.shape()?;
        let mut meter = meter(limits);
        if let Some(frame) = frame_fault(&sees, system, &mut meter, &mut stop)? {
            return Err(Error::InvalidModel {
                reason: frame.to_string(),
                world: frame.worlds.first().copied(),
            });
        }
        // Each world's atoms of the sequent, as sorted indices.
        let formulas = sequent.formulas();
        let index: crate::hash::HashMap<&str, u32> = formulas
            .atom_names()
            .iter()
            .enumerate()
            .map(|(i, name)| (name.as_str(), i as u32))
            .collect();
        let mut forced: Vec<Vec<u32>> = Vec::with_capacity(worlds);
        for world in &self.worlds {
            meter.tick(1 + world.atoms.len() as u64, &mut stop)?;
            let mut ids: Vec<u32> = world
                .atoms
                .iter()
                .filter_map(|name| index.get(name.as_str()).copied())
                .collect();
            ids.sort_unstable();
            ids.dedup();
            forced.push(ids);
        }
        // A bit per world and formula; below `MODEL_CELLS` the index fits.
        // Formula by formula, each operand before its formula, so that a
        // modal formula reads its operand at every world already.
        let mut table = vec![0u64; (worlds * width).div_ceil(64)];
        let get = |table: &[u64], cell: usize| table[cell / 64] >> (cell % 64) & 1 == 1;
        for id in 0..width {
            meter.tick((worlds as u64).saturating_add(arrows), &mut stop)?;
            let node = formulas.node(NodeId::new(id));
            for w in 0..worlds {
                let t = &table[..];
                let at = |k: NodeId| get(t, w * width + k.index());
                let seen = |k: NodeId| {
                    sees[w]
                        .iter()
                        .map(move |&s| get(t, s as usize * width + k.index()))
                };
                let value = match node {
                    Node::Atom(a) => forced[w].binary_search(&a).is_ok(),
                    Node::True => true,
                    Node::False => false,
                    Node::Not(a) => !at(a),
                    Node::And(a, b) => at(a) && at(b),
                    Node::Or(a, b) => at(a) || at(b),
                    Node::Implies(a, b) => !at(a) || at(b),
                    Node::Iff(a, b) => at(a) == at(b),
                    Node::Box(a) => seen(a).all(|v| v),
                    Node::Diamond(a) => seen(a).any(|v| v),
                };
                let cell = w * width + id;
                table[cell / 64] |= u64::from(value) << (cell % 64);
            }
        }
        let is = |w: usize, k: NodeId| get(&table, w * width + k.index());
        let fails = (0..worlds)
            .map(|w| {
                sequent.left().iter().all(|&h| is(w, h))
                    && sequent.right().iter().all(|&c| !is(w, c))
            })
            .collect();
        Ok(Truth {
            width,
            table,
            sees,
            fails,
            world: self.world,
        })
    }

    /// Checks the model's shape for modal logic and returns each world's
    /// arrows, sorted, each once.
    fn shape(&self) -> Result<Vec<Vec<u32>>, Error> {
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
        let mut sees = Vec::with_capacity(worlds);
        for (n, world) in self.worlds.iter().enumerate() {
            if world.falsity {
                return Err(flaw(
                    Some(n),
                    format!("world {n} forces ⊥, which no modal model does"),
                ));
            }
            if let Some(&up) = world.arrows.iter().find(|&&up| up as usize >= worlds) {
                return Err(flaw(
                    Some(n),
                    format!("world {n} has an arrow to world {up}, which the model does not have"),
                ));
            }
            let mut arrows = world.arrows.clone();
            arrows.sort_unstable();
            arrows.dedup();
            sees.push(arrows);
        }
        Ok(sees)
    }
}

/// Returns the meter of a check's work against `limits.work`, which asks
/// the stop at its first unit and then every [`POLL`] units.
const fn meter(limits: &Limits) -> Meter {
    Meter::new(Phase::Check, limits.work, POLL).asking_at_once()
}

/// Returns the first condition of `system` the relation `sees` (each
/// world's arrows, sorted, each once) does not meet, with its worlds.
fn frame_fault(
    sees: &[Vec<u32>],
    system: System,
    meter: &mut Meter,
    stop: &mut impl FnMut(Progress) -> bool,
) -> Result<Option<Frame>, Error> {
    let fault = |condition, worlds: &[u32]| {
        Ok(Some(Frame {
            condition,
            worlds: worlds.to_vec(),
        }))
    };
    let has = |x: u32, y: u32| sees[x as usize].binary_search(&y).is_ok();
    for &condition in CHECKED.iter().filter(|&&c| system.has(c)) {
        for (x, seen) in sees.iter().enumerate() {
            let x = x as u32;
            meter.tick(1 + seen.len() as u64, &mut *stop)?;
            match condition {
                Condition::Serial => {
                    if seen.is_empty() {
                        return fault(condition, &[x]);
                    }
                }
                Condition::Reflexive => {
                    if !has(x, x) {
                        return fault(condition, &[x]);
                    }
                }
                Condition::Symmetric => {
                    if let Some(&y) = seen.iter().find(|&&y| !has(y, x)) {
                        return fault(condition, &[x, y]);
                    }
                }
                // For every arrow x → y: what y sees, x sees.
                Condition::Transitive => {
                    for &y in seen {
                        meter.tick(sees[y as usize].len() as u64, &mut *stop)?;
                        if let Some(&z) = sees[y as usize].iter().find(|&&z| !has(x, z)) {
                            return fault(condition, &[x, y, z]);
                        }
                    }
                }
                // For every arrow x → y: what x sees, y sees.
                Condition::Euclidean => {
                    for &y in seen {
                        meter.tick(seen.len() as u64, &mut *stop)?;
                        if let Some(&z) = seen.iter().find(|&&z| !has(y, z)) {
                            return fault(condition, &[x, y, z]);
                        }
                    }
                }
            }
        }
    }
    Ok(None)
}
