// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Finite Kripke models, the countermodels of ordinary and modal logic:
//! worlds, arrows between them, and the atoms each world forces.
//!
//! A [`Model`] is data: each world's arrows, which each suite reads as
//! its own relation. Its checks are here, one per suite, each by that
//! suite's rules:
//!
//! - Ordinary logic reads the arrows as the steps of an order: each world
//!   is below the worlds its arrows reach. [`Model::forcing`] and
//!   [`Model::refutes`] check a model against an `ordinary::Sequent`: the
//!   arrows form no cycle, and the atoms forced grow along them. A model
//!   of one world is an assignment of classical logic: the atoms it
//!   forces are true, the others false.
//! - Modal logic reads the arrows as the accessibility relation: each
//!   world sees exactly the worlds its arrows reach, nothing added.
//!   [`Model::frame_fault`] and [`Model::truth`] check a model against a
//!   `modal::Sequent` in a `modal::System`: the relation must meet the
//!   system's frame conditions.
//!
//! A model built or read has passed no check. Each suite's
//! `Countermodel` holds a model with the sequent it refutes, and its
//! `check` is the check a "not valid" rests on; an outcome of this crate's
//! search holds a countermodel that passed it.
//!
//! # JSON
//!
//! With the cargo feature `serde` a model is written and read as
//! `{"version": 13, "worlds": [{"atoms": [], "arrows": [1]}, {"atoms":
//! ["a"]}], "world": 0}`: each world's atoms by name, `"falsity": true`
//! where it forces `⊥` (minimal logic only), and its arrows by index;
//! `world` the world the model is about, the one where the sequent fails
//! for a countermodel. A key the document does not know is refused by
//! name, so that a misspelt key of a model written by hand is not read as
//! a missing one. Nested in an outcome it has no `version`, and unknown
//! keys are ignored there, as in every form a program writes.

/// Ordinary logic's check of a model.
mod forcing;
/// Modal logic's check of a model.
mod truth;

pub use forcing::Forcing;
pub use truth::Truth;

use crate::Error;
use crate::limits::Space;
use std::fmt::{self, Display, Formatter};

/// The most cells a check of a model computes: a cell is a world, or an
/// arrow, times a formula of the sequent's arena. The check holds a bit
/// per world and formula, so at most 16 MiB of them. A model past the
/// bound is not checked, and a search drops a countermodel past it as too
/// large to show, keeping its verdict.
pub const MODEL_CELLS: u64 = 1 << 27;

/// A finite Kripke model: worlds, each world's arrows to other worlds, and
/// the atoms each world forces. It names one world, the one it is about:
/// for a countermodel, the world where the sequent fails. Ordinary logic
/// reads the arrows as the steps of an order, modal logic as the
/// accessibility relation (the [module's docs](self)).
///
/// # Examples
///
#[cfg_attr(feature = "parse", doc = "```")]
#[cfg_attr(not(feature = "parse"), doc = "```ignore")]
/// use deduxit::Limits;
/// use deduxit::kripke::{Model, World};
/// use deduxit::modal::{Sequent, System};
///
/// // World 0 sees world 1, which forces p.
/// let mut first = World::default();
/// first.arrows.push(1);
/// let mut second = World::default();
/// second.atoms.push("p".into());
/// let model = Model::new(vec![first, second], 0);
///
/// let sequent: Sequent = "[]p |- p".parse()?;
/// let truth = model.truth(&sequent, System::K, &Limits::default(), |_| false)?;
/// // □p is true at world 0 and p false: the model refutes the sequent there.
/// assert_eq!(truth.failing(), Some(0));
/// // It is no model of T, whose worlds see themselves.
/// assert!(model.frame_fault(System::T, &Limits::default(), |_| false)?.is_some());
/// # Ok::<(), deduxit::Error>(())
/// ```
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
    /// The worlds, by index.
    pub worlds: Vec<World>,
    /// The world the model is about, by index.
    pub world: u32,
}

/// A world of a [`Model`].
#[non_exhaustive]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct World {
    /// The atoms the world forces, by name.
    pub atoms: Vec<String>,
    /// Whether the world forces `⊥`, which minimal logic alone allows.
    pub falsity: bool,
    /// The worlds this one's arrows reach, by index: in ordinary logic the
    /// worlds directly above it, in modal logic the worlds it sees.
    pub arrows: Vec<u32>,
}

impl Model {
    /// Returns a model of these worlds about the world `world`.
    pub const fn new(worlds: Vec<World>, world: u32) -> Self {
        Self { worlds, world }
    }

    /// Checks that the model has the world `world`.
    ///
    /// # Errors
    ///
    /// [`Error::IndexOutOfBounds`] in the space of worlds otherwise.
    pub fn check_world(&self, world: u32) -> Result<(), Error> {
        if (world as usize) < self.worlds.len() {
            Ok(())
        } else {
            Err(Error::IndexOutOfBounds {
                space: Space::World,
                index: world as usize,
                len: self.worlds.len(),
            })
        }
    }
}

impl World {
    /// Returns a world that forces these atoms, `⊥` where `falsity` is
    /// set, with arrows to these worlds.
    pub const fn new(atoms: Vec<String>, falsity: bool, arrows: Vec<u32>) -> Self {
        Self {
            atoms,
            falsity,
            arrows,
        }
    }
}

/// A model written a line per world, in one suite's reading of its arrows
/// (`Model::order` and `Model::relation`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lines<'a> {
    /// The model.
    model: &'a Model,
    /// The world named, and the words it is named with.
    marked: (u32, &'static str),
    /// Whether the arrows are a relation (`sees`), else an order (`below`).
    relation: bool,
}

impl Model {
    /// Returns the model written in ordinary logic's reading: a line per
    /// world, what it forces and the worlds directly above it, the model's
    /// world named.
    pub(crate) const fn order(&self) -> Lines<'_> {
        Lines {
            model: self,
            marked: (self.world, "the model's world"),
            relation: false,
        }
    }

    /// Returns the model written in modal logic's reading: a line per
    /// world, what it forces and the worlds it sees, each once in order,
    /// `failing` named as where the sequent fails.
    pub(crate) const fn relation(&self, failing: u32) -> Lines<'_> {
        Lines {
            model: self,
            marked: (failing, "where the sequent fails"),
            relation: true,
        }
    }
}

impl Display for Lines<'_> {
    /// Writes a line per world: `world 1 (the model's world): forces a;
    /// below 0`, or in modal logic's reading `world 0 (where the sequent
    /// fails): forces p; sees 1, 2` (`sees no world` where it has no
    /// arrow).
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let (marked, words) = self.marked;
        for (n, world) in self.model.worlds.iter().enumerate() {
            if n > 0 {
                writeln!(f)?;
            }
            write!(f, "world {n}")?;
            if n == marked as usize {
                write!(f, " ({words})")?;
            }
            let mut forced: Vec<&str> = world.atoms.iter().map(String::as_str).collect();
            if world.falsity {
                forced.push("⊥");
            }
            if forced.is_empty() {
                write!(f, ": forces nothing")?;
            } else {
                write!(f, ": forces {}", forced.join(", "))?;
            }
            if self.relation {
                let mut seen = world.arrows.clone();
                seen.sort_unstable();
                seen.dedup();
                if seen.is_empty() {
                    write!(f, "; sees no world")?;
                } else {
                    let seen: Vec<String> = seen.iter().map(u32::to_string).collect();
                    write!(f, "; sees {}", seen.join(", "))?;
                }
            } else if !world.arrows.is_empty() {
                let above: Vec<String> = world.arrows.iter().map(u32::to_string).collect();
                write!(f, "; below {}", above.join(", "))?;
            }
        }
        Ok(())
    }
}
