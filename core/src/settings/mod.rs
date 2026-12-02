// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! What a front end holds: every value that configures a call, in one
//! [`Settings`]. With the feature `serialize` it reads
//! and writes JSON. Its [`Clock`] holds the time limits, which the front end applies through
//! its stop: the library reads no clock.

#[cfg(doc)]
use crate::{Clock, Settings};
use crate::{linear, ordinary};

/// [`Clock`], the time limits a front end applies.
pub(crate) mod clock;
/// [`Settings`], every value a front end holds.
pub(crate) mod values;

/// What a front end keeps of how an ordinary sequent is decided: the
/// translation and the method, and the bounds of the methods that deepen.
/// The logic is no setting: each call names the logic it decides in.
/// [`Settings::ordinary_options`] makes a call's options from these.
///
/// The default is the `deduxit` command's: no method or translation named
/// (the logic's default), no bound on the connection prover's active path
/// or on the finite model search, which a front end with a clock deepens
/// until its time limit, and full backtracking.
///
/// # JSON
///
/// With the feature `serialize`, an object of the fields:
/// `"translation"` a translation's name or `null`, `"method"` a method's
/// name or `null`, `"path_length"`, `"model_size"` and `"model_worlds"` a
/// number or `null` for no bound, and `"restricted_backtracking"` `true`
/// or `false`. A missing field takes its default, and a misspelt one is
/// refused.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(default, deny_unknown_fields)
)]
pub struct Ordinary {
    /// The translation of the embedding, or `None` for the logic's
    /// default ([`ordinary::Options::translation`]).
    pub translation: Option<ordinary::Translation>,
    /// The method, or `None` for the default
    /// ([`ordinary::Options::method_for`]).
    pub method: Option<ordinary::Method>,
    /// The connection prover's bound on the active path, `None` for none
    /// ([`ordinary::Options::path_length`]).
    pub path_length: Option<u32>,
    /// Whether the connection prover keeps the first solution of a
    /// literal ([`ordinary::Options::restricted_backtracking`]).
    pub restricted_backtracking: bool,
    /// The finite model search's largest domain, `None` for none
    /// ([`ordinary::Options::model_size`]).
    pub model_size: Option<u32>,
    /// The finite model search's most worlds of a Kripke model, `None` for
    /// none ([`ordinary::Options::model_worlds`]).
    pub model_worlds: Option<u32>,
}

impl Ordinary {
    /// Returns the settings with another
    /// [`translation`](Self::translation).
    #[must_use]
    pub const fn with_translation(self, translation: Option<ordinary::Translation>) -> Self {
        Self {
            translation,
            ..self
        }
    }

    /// Returns the settings with another [`method`](Self::method).
    #[must_use]
    pub const fn with_method(self, method: Option<ordinary::Method>) -> Self {
        Self { method, ..self }
    }

    /// Returns the settings with another bound on the active path
    /// ([`path_length`](Self::path_length)), `None` for none.
    #[must_use]
    pub const fn with_path_length(self, path_length: Option<u32>) -> Self {
        Self {
            path_length,
            ..self
        }
    }

    /// Returns the settings with restricted backtracking switched on or
    /// off ([`restricted_backtracking`](Self::restricted_backtracking)).
    #[must_use]
    pub const fn with_restricted_backtracking(self, restricted_backtracking: bool) -> Self {
        Self {
            restricted_backtracking,
            ..self
        }
    }

    /// Returns the settings with another bound on the finite model
    /// search's domain ([`model_size`](Self::model_size)), `None` for none.
    #[must_use]
    pub const fn with_model_size(self, model_size: Option<u32>) -> Self {
        Self { model_size, ..self }
    }

    /// Returns the settings with another bound on a Kripke model's worlds
    /// ([`model_worlds`](Self::model_worlds)), `None` for none.
    #[must_use]
    pub const fn with_model_worlds(self, model_worlds: Option<u32>) -> Self {
        Self {
            model_worlds,
            ..self
        }
    }
}

/// What a front end keeps of the linear suite: how its search runs, how a
/// batch shares the machine, how its input is read and how its cuts are
/// eliminated. The mode is no setting: each call names the mode it
/// proves in.
///
/// The default is the `deduxit` command's: the search with no copy bound,
/// which a front end with a clock deepens until its time limit, on every
/// thread the machine runs ([`linear::Options::default`] keeps a
/// copy bound of three, because a library call without a stop must end).
///
/// # JSON
///
/// With the feature `serialize`, an object of the fields `"search"`,
/// `"batch"`, `"input"` and `"cut"`, each the JSON of its value. A missing
/// field takes its default, and a misspelt one is refused.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(default, deny_unknown_fields)
)]
pub struct Linear {
    /// How the search runs.
    pub search: linear::Options,
    /// How a batch shares the machine.
    pub batch: linear::search::batch::Options,
    /// How the input is read.
    pub input: linear::InputOptions,
    /// How cut elimination proceeds and when it stops.
    pub cut: linear::cut::Options,
}

impl Default for Linear {
    /// The command's: see [`Linear`].
    fn default() -> Self {
        Self {
            search: linear::Options::default()
                .with_copies(None)
                .with_jobs(linear::search::Jobs::Auto),
            batch: linear::search::batch::Options::default(),
            input: linear::InputOptions::default(),
            cut: linear::cut::Options::default(),
        }
    }
}

impl Linear {
    /// Returns the settings with another [`search`](Self::search).
    #[must_use]
    pub fn with_search(self, search: linear::Options) -> Self {
        Self { search, ..self }
    }

    /// Returns the settings with another [`batch`](Self::batch).
    #[must_use]
    pub fn with_batch(self, batch: linear::search::batch::Options) -> Self {
        Self { batch, ..self }
    }

    /// Returns the settings with another [`input`](Self::input).
    #[must_use]
    pub fn with_input(self, input: linear::InputOptions) -> Self {
        Self { input, ..self }
    }

    /// Returns the settings with another [`cut`](Self::cut).
    #[must_use]
    pub fn with_cut(self, cut: linear::cut::Options) -> Self {
        Self { cut, ..self }
    }
}

#[cfg(test)]
mod tests {
    use crate::linear::search::{Jobs, Schedule};
    use crate::{Clock, Phase, Progress, Settings};
    use std::cell::Cell;
    use std::time::Duration;

    /// `deterministic` sets one job, turns and no pool, and keeps the rest.
    #[test]
    fn deterministic_keeps_one_thread() {
        let settings = Settings::default();
        let one = settings.clone().deterministic();
        assert_eq!(one.linear.search.jobs, Jobs::Count(1));
        assert_eq!(one.linear.search.schedule, Schedule::Turns);
        assert_eq!(one.clock.pool_after_ms, None);
        assert_eq!(one.clock.time_limit_ms, settings.clock.time_limit_ms);
        assert_eq!(one.limits, settings.limits);
    }

    /// The stop fires at the time limit in every phase but the refutation.
    /// It asks for the time only where it can fire, and never fires
    /// without a limit.
    #[test]
    fn the_stop_lets_the_refutation_run_past_the_limit() {
        let now = Cell::new(Duration::from_millis(1999));
        let asked = Cell::new(0);
        let elapsed = || {
            asked.set(asked.get() + 1);
            now.get()
        };
        let settings = Settings::default();
        let stop = settings.stop(elapsed);
        let at = |phase| Progress::new(phase, 0, 0);
        assert!(!stop(at(Phase::Search)));
        now.set(Duration::from_millis(2000));
        assert!(stop(at(Phase::Search)));
        assert!(stop(at(Phase::Check)));
        let before = asked.get();
        assert!(!stop(at(Phase::Refute)));
        assert_eq!(asked.get(), before);

        let unlimited = settings.with_clock(Clock::default().with_time_limit_ms(None));
        assert!(!unlimited.stop(|| Duration::MAX)(at(Phase::Search)));
    }
}
