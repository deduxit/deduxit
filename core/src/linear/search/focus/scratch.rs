// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The engine's pools of scratch buffers. A step takes the buffers it
//! needs from a pool and gives them back, so that once the pools are warm
//! no step allocates them.
//!
//! Among the buffers are the two zones of a sequent: the linear zone,
//! whose formulas a proof uses exactly once, and the unrestricted zone
//! (a set), whose formulas under a `?` it may copy any number of times.

use super::Run;
use super::split::Frame;
use super::zone::{Cursors, Linear as _, Unrestricted as _, Zone};
use crate::linear::occurrences::OccId;
use crate::linear::proofs::{Branch, ProofNodeId};
use crate::linear::search::counts::{Split, Tally};
use crate::memory::{Charged, bytes_of};

impl<Z: Zone> Run<'_, Z> {
    /// Takes an empty unrestricted zone from the pool.
    pub(super) fn take_set(&mut self) -> Z::Unrestricted {
        match self.pools.sets.pop() {
            Some(mut set) => {
                set.clear();
                set
            }
            None => {
                self.scratch.charge(self.set_bytes());
                Z::Unrestricted::empty(self.problem.forest)
            }
        }
    }

    /// Returns an unrestricted zone to the pool.
    pub(super) fn give_set(&mut self, set: Z::Unrestricted) {
        self.pools.sets.push(set);
    }

    /// Takes an empty linear zone from the pool.
    pub(super) fn take_context(&mut self) -> Z::Linear {
        match self.pools.contexts.pop() {
            Some(mut context) => {
                context.clear();
                context
            }
            None => {
                self.scratch.charge(self.set_bytes());
                Z::Linear::empty(self.problem.forest)
            }
        }
    }

    /// Takes a linear zone from the pool with any contents, for a caller
    /// that overwrites it whole. Clearing it first would write the
    /// forest's width once more.
    pub(super) fn take_context_any(&mut self) -> Z::Linear {
        self.pools.contexts.pop().unwrap_or_else(|| {
            self.scratch.charge(self.set_bytes());
            Z::Linear::empty(self.problem.forest)
        })
    }

    /// Takes a linear zone from the pool that is a copy of `gamma`.
    pub(super) fn take_context_from(&mut self, gamma: &Z::Linear) -> Z::Linear {
        let mut context = self.take_context_any();
        context.copy_from(gamma);
        context
    }

    /// Returns a linear zone to the pool.
    pub(super) fn give_context(&mut self, context: Z::Linear) {
        self.pools.contexts.push(context);
    }

    /// Takes an empty list from the pool.
    pub(super) fn take_list(&mut self) -> Pooled<Z::Member> {
        take_pooled(&mut self.pools.lists)
    }

    /// Returns a list to the pool.
    pub(super) fn give_list(&mut self, list: Pooled<Z::Member>) {
        give_pooled(&mut self.pools.lists, &mut self.scratch, list);
    }

    /// Takes an empty list of the words of a memo's key from the pool. The
    /// memo is the table of sequents already decided.
    pub(super) fn take_words(&mut self) -> Pooled<OccId> {
        take_pooled(Z::word_lists(&mut self.pools))
    }

    /// Returns a list of words to the pool.
    pub(super) fn give_words(&mut self, words: Pooled<OccId>) {
        give_pooled(Z::word_lists(&mut self.pools), &mut self.scratch, words);
    }

    /// Takes an empty tally from the pool.
    pub(super) fn take_tally(&mut self) -> Tally {
        match self.pools.tallies.pop() {
            Some(mut tally) => {
                tally.clear();
                tally
            }
            None => {
                self.scratch.charge(self.problem.counts.tally_bytes());
                self.problem.counts.tally()
            }
        }
    }

    /// Returns a tally to the pool.
    pub(super) fn give_tally(&mut self, tally: Tally) {
        self.pools.tallies.push(tally);
    }

    /// Takes the counts of a split with no member from the pool.
    #[expect(
        clippy::unnecessary_box_returns,
        reason = "a split search's frame holds its counts, and the box keeps that frame a pointer wide on every level of the recursion"
    )]
    pub(super) fn take_split(&mut self) -> Box<Split> {
        match self.pools.splits.pop() {
            Some(mut split) => {
                split.clear();
                split
            }
            None => {
                self.scratch.charge(self.problem.counts.split_bytes());
                Box::new(self.problem.counts.split())
            }
        }
    }

    /// Returns the counts of a split to the pool.
    pub(super) fn give_split(&mut self, split: Box<Split>) {
        self.pools.splits.push(split);
    }

    /// Takes an empty trail from the pool.
    pub(super) fn take_trail(&mut self) -> Pooled<Branch> {
        take_pooled(&mut self.pools.trails)
    }

    /// Returns a trail to the pool.
    pub(super) fn give_trail(&mut self, trail: Pooled<Branch>) {
        give_pooled(&mut self.pools.trails, &mut self.scratch, trail);
    }

    /// Takes an empty list of links from the pool.
    pub(super) fn take_links(&mut self) -> Pooled<(Z::Member, ProofNodeId, Branch)> {
        take_pooled(&mut self.pools.links)
    }

    /// Returns a list of links to the pool.
    pub(super) fn give_links(&mut self, links: Pooled<(Z::Member, ProofNodeId, Branch)>) {
        give_pooled(&mut self.pools.links, &mut self.scratch, links);
    }

    /// Takes an empty list of the frames of a chain of free splits from
    /// the pool.
    pub(super) fn take_frames(&mut self) -> Vec<Frame<Z>> {
        self.pools.frames.pop().unwrap_or_default()
    }

    /// Returns a list of frames to the pool, emptied.
    pub(super) fn give_frames(&mut self, frames: Vec<Frame<Z>>) {
        debug_assert!(frames.is_empty(), "the frames are closed");
        self.pools.frames.push(frames);
    }

    /// Takes cursors at the head of every list from the pool.
    pub(super) fn take_cursors(&mut self) -> Cursors {
        self.pools.cursors.pop().unwrap_or_else(|| {
            let lists = self.problem.forest.lists();
            self.scratch.charge(lists * size_of::<u32>());
            Cursors {
                passed: vec![0; lists],
                moved: Vec::new(),
            }
        })
    }

    /// Returns cursors to the pool, back at the head of every list.
    pub(super) fn give_cursors(&mut self, mut cursors: Cursors) {
        for list in cursors.moved.drain(..) {
            cursors.passed[list as usize] = 0;
        }
        self.pools.cursors.push(cursors);
    }
}

/// The spare buffers of an engine, one pool of each kind.
pub(super) struct Pools<Z: Zone> {
    /// Spare unrestricted zones of the forest's width.
    sets: Vec<Z::Unrestricted>,
    /// Spare linear zones of the forest's width.
    contexts: Vec<Z::Linear>,
    /// Spare lists of members.
    pub(super) lists: Vec<Pooled<Z::Member>>,
    /// Spare tallies, a column per atom that has rows.
    tallies: Vec<Tally>,
    /// Spare counts of splits. They are boxed so that a split search
    /// holds a pointer on the stack, not the counts: with the counts in
    /// the frame, a level of recursion through a searched split takes
    /// 1.5 KiB.
    #[expect(
        clippy::vec_box,
        reason = "a split search holds the counts it takes from here by their box, which keeps its frame a pointer wide on every level of the recursion"
    )]
    splits: Vec<Box<Split>>,
    /// Spare trails of split searches.
    trails: Vec<Pooled<Branch>>,
    /// Spare lists of the links of a chain of forced splits.
    links: Vec<Pooled<(Z::Member, ProofNodeId, Branch)>>,
    /// Spare cursors of a chain of forced splits.
    cursors: Vec<Cursors>,
    /// Spare lists of the frames of a chain of free splits.
    frames: Vec<Vec<Frame<Z>>>,
    /// Spare lists of the words of keys, where they are not lists of
    /// members ([`Zone::word_lists`]).
    pub(super) words: Vec<Pooled<OccId>>,
}

impl<Z: Zone> Default for Pools<Z> {
    fn default() -> Self {
        Self {
            sets: Vec::new(),
            contexts: Vec::new(),
            lists: Vec::new(),
            tallies: Vec::new(),
            splits: Vec::new(),
            trails: Vec::new(),
            links: Vec::new(),
            cursors: Vec::new(),
            frames: Vec::new(),
            words: Vec::new(),
        }
    }
}

/// A list from one of the engine's pools, which knows how much of its
/// allocation the search's account was charged.
///
/// A list grows while a rule uses it, and the growth is charged when the
/// rule gives it back. So the lists a branch has taken count at the size
/// they had when they were last given back.
#[derive(Debug)]
pub(super) struct Pooled<T> {
    /// The list.
    items: Vec<T>,
    /// The bytes of its allocation that were charged.
    charged: usize,
}

/// Takes an empty list from `pool`, a new one where it has none: a list
/// is charged when it is given back.
fn take_pooled<T>(pool: &mut Vec<Pooled<T>>) -> Pooled<T> {
    let mut list = pool.pop().unwrap_or_default();
    list.clear();
    list
}

/// Gives a list back to `pool`, its growth charged to `scratch`.
fn give_pooled<T>(pool: &mut Vec<Pooled<T>>, scratch: &mut Charged<'_>, mut list: Pooled<T>) {
    list.settle(scratch);
    pool.push(list);
}

impl<T> Default for Pooled<T> {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            charged: 0,
        }
    }
}

impl<T> Pooled<T> {
    /// Charges the account what the list's allocation grew by since it
    /// was last charged.
    pub(super) fn settle(&mut self, account: &mut Charged<'_>) {
        let bytes = bytes_of(&self.items);
        if bytes != self.charged {
            account.resize(self.charged, bytes);
            self.charged = bytes;
        }
    }

    /// Returns the bytes of its allocation that were charged.
    pub(super) fn charged(&self) -> usize {
        self.charged
    }
}

impl<T> std::ops::Deref for Pooled<T> {
    type Target = Vec<T>;

    fn deref(&self) -> &Vec<T> {
        &self.items
    }
}

impl<T> std::ops::DerefMut for Pooled<T> {
    fn deref_mut(&mut self) -> &mut Vec<T> {
        &mut self.items
    }
}
