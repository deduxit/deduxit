// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! What a front end holds: every value that configures a call, in one
//! [`Settings`]. With the feature `serialize` it reads and writes JSON. Its
//! [`Clock`] holds the time limits, which the front end applies through
//! its stop: the library reads no clock.

use crate::export::Styles;
use crate::linear::proofs::cut;
use crate::linear::search::{Jobs, Options, Schedule, batch};
#[cfg(feature = "interactive")]
use crate::session;
use crate::{Limits, Phase, Progress, linear::InputOptions, ordinary, view::ViewOptions};
use std::time::Duration;

/// The time limits a front end with a clock applies through its stop, in
/// milliseconds from the front end's start. `None` is no limit. The
/// library reads no clock; [`Settings::stop`] makes the stop from these.
///
/// # JSON
///
/// With the feature `serialize`, an object of the fields, each a number or
/// `null`. A missing field takes its default, and a misspelt one is
/// refused.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(default, deny_unknown_fields)
)]
pub struct Clock {
    /// How long a search may run, or a call that runs one.
    #[cfg_attr(feature = "serialize", serde(with = "crate::serialize::exact"))]
    pub time_limit_ms: Option<u64>,
    /// How long a race searches on one thread before a pool of the other
    /// threads searches beside it. `None` for no pool.
    #[cfg_attr(feature = "serialize", serde(with = "crate::serialize::exact"))]
    pub pool_after_ms: Option<u64>,
    /// How long a whole batch may run.
    #[cfg_attr(feature = "serialize", serde(with = "crate::serialize::exact"))]
    pub batch_time_limit_ms: Option<u64>,
}

impl Clock {
    /// The default time limit: two seconds.
    pub const DEFAULT_TIME_LIMIT_MS: u64 = 2000;
    /// The default time a race searches alone: a tenth of a second.
    pub const DEFAULT_POOL_AFTER_MS: u64 = 100;

    /// Returns the clock with another [`time_limit_ms`](Self::time_limit_ms).
    #[must_use]
    pub const fn with_time_limit_ms(self, time_limit_ms: Option<u64>) -> Self {
        Self {
            time_limit_ms,
            ..self
        }
    }

    /// Returns the clock with another [`pool_after_ms`](Self::pool_after_ms).
    #[must_use]
    pub const fn with_pool_after_ms(self, pool_after_ms: Option<u64>) -> Self {
        Self {
            pool_after_ms,
            ..self
        }
    }

    /// Returns the clock with another
    /// [`batch_time_limit_ms`](Self::batch_time_limit_ms).
    #[must_use]
    pub const fn with_batch_time_limit_ms(self, batch_time_limit_ms: Option<u64>) -> Self {
        Self {
            batch_time_limit_ms,
            ..self
        }
    }
}

impl Default for Clock {
    /// [`DEFAULT_TIME_LIMIT_MS`](Self::DEFAULT_TIME_LIMIT_MS),
    /// [`DEFAULT_POOL_AFTER_MS`](Self::DEFAULT_POOL_AFTER_MS), and no limit
    /// on a batch.
    fn default() -> Self {
        Self {
            time_limit_ms: Some(Self::DEFAULT_TIME_LIMIT_MS),
            pool_after_ms: Some(Self::DEFAULT_POOL_AFTER_MS),
            batch_time_limit_ms: None,
        }
    }
}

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
    /// ([`ordinary::Options::method`]).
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

/// Everything that configures a front end's calls, in one value: the
/// clock, the limits, the search's options, how a derivation is shown,
/// the options of every output format, and the options of the batch, of
/// ordinary logic, of an interactive session, of cut elimination and of
/// printing a lambda-term.
///
/// `Settings::default()` is the `deduxit` command's behaviour:
/// - no copy bound, no bound on the connection prover's active path and
///   none on the finite model search: a front end with a clock deepens
///   until its time limit;
/// - every thread the machine runs;
/// - a time limit of two seconds, with the pool added after a tenth of a
///   second;
/// - the default limits.
///
/// It differs from [`search::Options::default()`](Options), which keeps a
/// copy bound of three, and from [`ordinary::Options::new`], which keeps a
/// bound of eight on the active path and bounds on the finite model
/// search, because a library call without a stop must end. The settings
/// name no logic and no default mode of a batch: a front end names those.
/// [`stop`](Self::stop) gives the command's stop.
///
/// # JSON
///
/// With the feature `serialize`, an object with a key per field, each the
/// JSON of that value. A missing key, or a missing field of one, takes
/// its default, and a misspelt one is refused.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(default, deny_unknown_fields)
)]
pub struct Settings {
    /// The time limits the front end applies through its stop.
    pub clock: Clock,
    /// The resources a call may use.
    pub limits: Limits,
    /// The search's options.
    pub search: Options,
    /// How a derivation is shown.
    pub view: ViewOptions,
    /// The options of every output format.
    pub styles: Styles,
    /// How a batch shares the machine.
    pub batch: batch::Options,
    /// How an ordinary sequent is decided, the logic aside.
    pub ordinary: Ordinary,
    /// How an interactive session takes steps of its own.
    #[cfg(feature = "interactive")]
    pub interactive: session::Options,
    /// How the input is read.
    pub input: InputOptions,
    /// How cut elimination proceeds and when it stops.
    pub cut: cut::Options,
    /// How a proof's lambda-term is printed where the front end shows it.
    pub lambda: crate::lambda::Options,
}

impl Default for Settings {
    /// The command's behaviour: see [`Settings`].
    fn default() -> Self {
        Self {
            clock: Clock::default(),
            limits: Limits::default(),
            search: Options::default().with_copies(None).with_jobs(Jobs::Auto),
            view: ViewOptions::default(),
            styles: Styles::default(),
            batch: batch::Options::default(),
            ordinary: Ordinary::default(),
            #[cfg(feature = "interactive")]
            interactive: session::Options::default(),
            input: InputOptions::default(),
            cut: cut::Options::default(),
            lambda: crate::lambda::Options::default(),
        }
    }
}

impl Settings {
    /// Returns the settings with another [`clock`](Self::clock).
    #[must_use]
    pub fn with_clock(self, clock: Clock) -> Self {
        Self { clock, ..self }
    }

    /// Returns the settings with another [`limits`](Self::limits).
    #[must_use]
    pub fn with_limits(self, limits: Limits) -> Self {
        Self { limits, ..self }
    }

    /// Returns the settings with another [`search`](Self::search).
    #[must_use]
    pub fn with_search(self, search: Options) -> Self {
        Self { search, ..self }
    }

    /// Returns the settings with another [`input`](Self::input).
    #[must_use]
    pub fn with_input(self, input: InputOptions) -> Self {
        Self { input, ..self }
    }

    /// Returns the settings with another [`view`](Self::view).
    #[must_use]
    pub fn with_view(self, view: ViewOptions) -> Self {
        Self { view, ..self }
    }

    /// Returns the settings with another [`styles`](Self::styles).
    #[must_use]
    pub fn with_styles(self, styles: Styles) -> Self {
        Self { styles, ..self }
    }

    /// Returns the settings with another [`batch`](Self::batch).
    #[must_use]
    pub fn with_batch(self, batch: batch::Options) -> Self {
        Self { batch, ..self }
    }

    /// Returns the settings with another [`ordinary`](Self::ordinary).
    #[must_use]
    pub fn with_ordinary(self, ordinary: Ordinary) -> Self {
        Self { ordinary, ..self }
    }

    /// Returns the options of a call that decides an ordinary sequent in
    /// `logic`: the translation, the method and the bounds of
    /// [`ordinary`](Self::ordinary), and [`search`](Self::search) for the
    /// search the embedding runs.
    pub fn ordinary_options(&self, logic: ordinary::Logic) -> ordinary::Options {
        let Ordinary {
            translation,
            method,
            path_length,
            restricted_backtracking,
            model_size,
            model_worlds,
        } = self.ordinary;
        ordinary::Options::new(logic)
            .with_translation(translation)
            .with_method(method)
            .with_path_length(path_length)
            .with_restricted_backtracking(restricted_backtracking)
            .with_model_size(model_size)
            .with_model_worlds(model_worlds)
            .with_embedding(self.search.clone())
    }

    /// Returns the settings with another [`cut`](Self::cut).
    #[must_use]
    pub fn with_cut(self, cut: cut::Options) -> Self {
        Self { cut, ..self }
    }

    /// Returns the settings with another [`interactive`](Self::interactive).
    #[cfg(feature = "interactive")]
    #[must_use]
    pub fn with_interactive(self, interactive: session::Options) -> Self {
        Self {
            interactive,
            ..self
        }
    }

    /// Returns the stop the command applies. It fires once `elapsed()`
    /// reaches the clock's [`time_limit_ms`](Clock::time_limit_ms), in
    /// every phase but [`Phase::Refute`]. Without a time limit it never
    /// fires.
    ///
    /// The refutation after a search is bounded by its work, so it may run
    /// past the time limit: a search the limit ended can still be refuted,
    /// as the command's is. The crate reads no clock, so `elapsed` gives
    /// the time since the caller started. It is not called while refuting,
    /// nor without a limit. A stop shared by threads (a race, a pool)
    /// needs an `elapsed` that is `Sync`, and is then `Sync` itself.
    ///
    /// # Examples
    ///
    #[cfg_attr(feature = "parse", doc = "```")]
    #[cfg_attr(not(feature = "parse"), doc = "```ignore")]
    /// use deduxit::{Settings, linear::{Mode, Verdict, prove_within}};
    /// use std::time::Instant;
    ///
    /// let settings = Settings::default();
    /// let sequent = "!A |- !A * !A".parse()?;
    /// let start = Instant::now();
    /// let stop = settings.stop(|| start.elapsed());
    /// let outcome = prove_within(&sequent, Mode::CLASSICAL, &settings.search, &settings.limits, stop)?;
    /// assert!(matches!(outcome.verdict(), Verdict::Proved(_)));
    /// # Ok::<(), deduxit::Error>(())
    /// ```
    pub fn stop<E: Fn() -> Duration>(&self, elapsed: E) -> impl Fn(Progress) -> bool + use<E> {
        let limit = self.clock.time_limit_ms.map(Duration::from_millis);
        move |progress: Progress| {
            !matches!(progress.phase, Phase::Refute)
                && limit.is_some_and(|limit| elapsed() >= limit)
        }
    }

    /// Returns the settings that search on one thread throughout, as the
    /// command's `--deterministic` does: one job, the two searches of the
    /// default bias taking turns, and no pool added later. Under a stop
    /// that a time limit does not end, the verdict, the proof and the
    /// statistics are then the same on every run.
    ///
    /// # Examples
    ///
    #[cfg_attr(feature = "parse", doc = "```")]
    #[cfg_attr(not(feature = "parse"), doc = "```ignore")]
    /// use deduxit::{Settings, linear::{Mode, Verdict, prove_within}};
    /// use std::time::Instant;
    ///
    /// let settings = Settings::default().deterministic();
    /// let sequent = "!A |- !A * !A".parse()?;
    /// let start = Instant::now();
    /// let stop = settings.stop(|| start.elapsed());
    /// let outcome = prove_within(&sequent, Mode::CLASSICAL, &settings.search, &settings.limits, stop)?;
    /// assert!(matches!(outcome.verdict(), Verdict::Proved(_)));
    /// # Ok::<(), deduxit::Error>(())
    /// ```
    #[must_use]
    pub fn deterministic(self) -> Self {
        Self {
            search: self
                .search
                .with_jobs(Jobs::Count(1))
                .with_schedule(Schedule::Turns),
            clock: Clock {
                pool_after_ms: None,
                ..self.clock
            },
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    /// `deterministic` sets one job, turns and no pool, and keeps the rest.
    #[test]
    fn deterministic_keeps_one_thread() {
        let settings = Settings::default();
        let one = settings.clone().deterministic();
        assert_eq!(one.search.jobs, Jobs::Count(1));
        assert_eq!(one.search.schedule, Schedule::Turns);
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
