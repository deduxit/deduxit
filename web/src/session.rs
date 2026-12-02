// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The session calls, one set for every suite that proves step by step:
//! the library's [`Session`] of the suite named by the first argument
//! (`ordinary`, `linear`, `rules`: `about`'s suites whose `session` is
//! `true`), run under the tab's settings.
//!
//! A goal is a number from JavaScript, which [`calls::index`] takes. The
//! forms each suite's session takes and gives are the library's:
//! [`deduxit::protocol::OrdinarySession`],
//! [`deduxit::protocol::LinearSession`] and
//! [`deduxit::protocol::RulesSession`].
//!
//! [`calls::index`]: crate::calls::index

use crate::{Failure, tab, thrown, unstopped};
use deduxit::protocol::Session;
use deduxit::session::GoalId;

/// Returns the session of the suite named `suite`.
fn of(suite: &str) -> Result<&'static dyn Session, Failure> {
    crate::shared::registry()
        .session(suite)
        .map_err(Failure::from)
}

/// Starts a session of `statement` under `parameter` (the suite's logic,
/// mode or calculus) and returns `{"session", "view"}`
/// ([`Session::start`]).
///
/// # Errors
///
/// An unknown suite or one without sessions, and the session's errors.
pub fn start(
    suite: &str,
    statement: &str,
    parameter: &str,
    settings: &str,
) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    (of(suite)?.start(statement, parameter, &settings, unstopped())).map_err(thrown)
}

/// Returns what the page shows of a session ([`Session::view`]).
///
/// # Errors
///
/// As [`start`] for the suite, and the session's reader.
pub fn view(suite: &str, session: &str, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    (of(suite)?.view(session, &settings)).map_err(thrown)
}

/// Returns every rule that acts at `place` of a goal with its status
/// ([`Session::candidates`]).
///
/// # Errors
///
/// As [`start`] for the suite, a place that does not read and a goal that
/// is not open.
pub fn candidates(
    suite: &str,
    session: &str,
    goal: u32,
    place: &str,
    settings: &str,
) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    (of(suite)?.candidates(session, GoalId::new(goal), place, &settings)).map_err(thrown)
}

/// Applies a step to a goal ([`Session::apply`]).
///
/// # Errors
///
/// As [`start`] for the suite, and the step's refusal.
pub fn apply(
    suite: &str,
    session: &str,
    goal: u32,
    step: &str,
    settings: &str,
) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    (of(suite)?.apply(session, GoalId::new(goal), step, &settings, unstopped())).map_err(thrown)
}

/// Takes back a session's last step ([`Session::undo`]).
///
/// # Errors
///
/// As [`start`] for the suite, and the session's reader.
pub fn undo(suite: &str, session: &str, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    (of(suite)?.undo(session, &settings)).map_err(thrown)
}

/// Closes a goal by the suite's search ([`Session::close`]).
///
/// # Errors
///
/// As [`start`] for the suite, and the search's errors.
pub fn close(suite: &str, session: &str, goal: u32, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    (of(suite)?.close(session, GoalId::new(goal), &settings, unstopped())).map_err(thrown)
}

/// Returns the first steps of a proof of a goal ([`Session::hint`]).
///
/// # Errors
///
/// As [`close`].
pub fn hint(suite: &str, session: &str, goal: u32, settings: &str) -> Result<String, Failure> {
    let settings = tab::read(settings)?;
    (of(suite)?.hint(session, GoalId::new(goal), &settings, unstopped())).map_err(thrown)
}
