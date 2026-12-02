// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

use super::{Linear, Ordinary};
use crate::Clock;
use crate::export::Styles;
use crate::linear::search::{Jobs, Schedule};
#[cfg(feature = "interactive")]
use crate::session;
use crate::{Limits, Phase, Progress, ordinary, view::ViewOptions};
use std::time::Duration;

/// Everything that configures a front end's calls, in one value: what
/// every suite shares (the clock, the limits, how a derivation is shown,
/// the options of every output format and of an interactive session),
/// then a table per suite that has options of its own, in the order
/// ordinary logic, linear logic, lambda-terms.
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
/// It differs from [`linear::Options::default()`](crate::linear::Options),
/// which keeps a copy bound of three, and from [`ordinary::Options::new`],
/// which keeps a bound of eight on the active path and bounds on the
/// finite model search, because a library call without a stop must end.
/// The settings name no logic, mode or system and no default mode of a
/// batch: a front end names those. [`stop`](Self::stop) gives the
/// command's stop.
///
/// # JSON
///
/// With the feature `serde`, an object with a key per field, each the
/// JSON of that value: `{"clock", "limits", "view", "export", "session",
/// "ordinary", "linear", "lambda"}`, `linear` holding `search`, `batch`,
/// `input` and `cut`. A missing key, or a missing field of one, takes its
/// default, and a misspelt one is refused.
///
/// # Examples
///
#[cfg_attr(all(feature = "parse", feature = "search"), doc = "```")]
#[cfg_attr(not(all(feature = "parse", feature = "search")), doc = "```ignore")]
/// use deduxit::{Settings, ordinary::{Logic, Sequent, Verdict, decide_within}};
/// use std::time::Instant;
///
/// // What the command decides: its options, its limits and its clock.
/// let settings = Settings::default();
/// let start = Instant::now();
/// let sequent: Sequent = "a -> a".parse()?;
/// let options = settings.ordinary_options(Logic::Intuitionistic);
/// let stop = settings.stop(|| start.elapsed());
/// let outcome = decide_within(&sequent, &options, &settings.limits, stop)?;
/// assert!(matches!(outcome.verdict(), Verdict::Valid(_)));
/// # Ok::<(), deduxit::Error>(())
/// ```
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default, deny_unknown_fields)
)]
pub struct Settings {
    /// The time limits the front end applies through its stop.
    pub clock: Clock,
    /// The resources a call may use.
    pub limits: Limits,
    /// How a derivation is shown.
    pub view: ViewOptions,
    /// The options of every output format.
    pub export: Styles,
    /// How an interactive session takes steps of its own.
    #[cfg(feature = "interactive")]
    pub session: session::Options,
    /// How an ordinary sequent is decided, the logic aside.
    pub ordinary: Ordinary,
    /// How the linear suite searches, runs a batch, reads its input and
    /// eliminates cuts, the mode aside.
    pub linear: Linear,
    /// How a proof's lambda-term is printed where the front end shows it.
    pub lambda: crate::lambda::Options,
}

impl Default for Settings {
    /// The command's behaviour: see [`Settings`].
    fn default() -> Self {
        Self {
            clock: Clock::default(),
            limits: Limits::default(),
            view: ViewOptions::default(),
            export: Styles::default(),
            #[cfg(feature = "interactive")]
            session: session::Options::default(),
            ordinary: Ordinary::default(),
            linear: Linear::default(),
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

    /// Returns the settings with another [`view`](Self::view).
    #[must_use]
    pub fn with_view(self, view: ViewOptions) -> Self {
        Self { view, ..self }
    }

    /// Returns the settings with another [`export`](Self::export).
    #[must_use]
    pub fn with_export(self, export: Styles) -> Self {
        Self { export, ..self }
    }

    /// Returns the settings with another [`session`](Self::session).
    #[cfg(feature = "interactive")]
    #[must_use]
    pub fn with_session(self, session: session::Options) -> Self {
        Self { session, ..self }
    }

    /// Returns the settings with another [`ordinary`](Self::ordinary).
    #[must_use]
    pub fn with_ordinary(self, ordinary: Ordinary) -> Self {
        Self { ordinary, ..self }
    }

    /// Returns the options of a call that decides an ordinary sequent in
    /// `logic`: the translation, the method and the bounds of
    /// [`ordinary`](Self::ordinary), and the linear suite's
    /// [`search`](Linear::search) for the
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
            .with_embedding(self.linear.search.clone())
    }

    /// Returns the settings with another [`linear`](Self::linear).
    #[must_use]
    pub fn with_linear(self, linear: Linear) -> Self {
        Self { linear, ..self }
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
    #[cfg_attr(all(feature = "parse", feature = "search"), doc = "```")]
    #[cfg_attr(not(all(feature = "parse", feature = "search")), doc = "```ignore")]
    /// use deduxit::{Settings, linear::{Mode, Verdict, prove_within}};
    /// use std::time::Instant;
    ///
    /// let settings = Settings::default();
    /// let sequent = "!A |- !A * !A".parse()?;
    /// let start = Instant::now();
    /// let stop = settings.stop(|| start.elapsed());
    /// let outcome = prove_within(&sequent, Mode::CLASSICAL, &settings.linear.search, &settings.limits, stop)?;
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
    #[cfg_attr(all(feature = "parse", feature = "search"), doc = "```")]
    #[cfg_attr(not(all(feature = "parse", feature = "search")), doc = "```ignore")]
    /// use deduxit::{Settings, linear::{Mode, Verdict, prove_within}};
    /// use std::time::Instant;
    ///
    /// let settings = Settings::default().deterministic();
    /// let sequent = "!A |- !A * !A".parse()?;
    /// let start = Instant::now();
    /// let stop = settings.stop(|| start.elapsed());
    /// let outcome = prove_within(&sequent, Mode::CLASSICAL, &settings.linear.search, &settings.limits, stop)?;
    /// assert!(matches!(outcome.verdict(), Verdict::Proved(_)));
    /// # Ok::<(), deduxit::Error>(())
    /// ```
    #[must_use]
    pub fn deterministic(self) -> Self {
        Self {
            linear: Linear {
                search: self
                    .linear
                    .search
                    .with_jobs(Jobs::Count(1))
                    .with_schedule(Schedule::Turns),
                ..self.linear
            },
            clock: Clock {
                pool_after_ms: None,
                ..self.clock
            },
            ..self
        }
    }
}
