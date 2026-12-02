// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Proving step by step over JSON: the trait [`Session`], which each suite
//! with step-by-step proving offers ([`Suite::session`](super::Suite::session),
//! [`Registry::session`](super::Registry::session)), and the forms its
//! calls take and give.
//!
//! A session is a document the caller keeps and sends with every call:
//! nothing is kept between calls. Every call that changes the session
//! answers `{"session", "view", …}`, the new session, what a front end
//! shows of it, and what the call says beyond it. The views share their
//! keys where they mean the same: `layout` (the host a front end draws
//! the session into: `tree`, or `list` for a Fitch proof), `finished`
//! (whether no goal is open), `steps` (the steps taken), `goals` (the open
//! goals, each with `goal`, its number) and `inferences` (for each
//! inference `i<n>` of the session's drawing, its goal). How a goal's
//! formulas are named differs by suite: by position (linear logic), by
//! side and position (ordinary logic), by member numbers (a calculus given
//! as a rule file).

mod linear;
mod ordinary;
mod rules;

pub use linear::LinearSession;
pub use ordinary::OrdinarySession;
pub use rules::RulesSession;

use crate::session::{GoalId, Inverted};
use crate::{Error, Limits, Owner, Progress, Refusal, Settings};
use serde::Serialize;
use std::fmt::{self, Display, Formatter};

/// Proving step by step in one suite, over JSON documents: a session is
/// started from a statement, viewed, stepped, taken back, and a goal
/// closed or hinted by the suite's search.
///
/// Every method takes the caller's [`Settings`] (its limits bound every
/// call; `interactive.invertible` has `start` and `apply` take every
/// invertible step after theirs) and answers JSON text. The suites with a
/// session are ordinary logic ([`OrdinarySession`]), linear logic
/// ([`LinearSession`]) and a calculus given as a rule file
/// ([`RulesSession`]); each type's docs give its forms.
///
/// # Examples
///
/// ```
/// use deduxit::{Settings, protocol::Registry, session::GoalId};
///
/// let session = Registry::all().session("linear")?;
/// let settings = Settings::default();
/// let started: serde_json::Value =
///     serde_json::from_str(&session.start("A |- A", "classical", &settings, &mut |_| false)?)?;
/// let goal = GoalId::new(started["view"]["goals"][0]["goal"].as_u64().unwrap() as u32);
/// let step = r#"{"position": 0, "rule": "ax"}"#;
/// let applied: serde_json::Value = serde_json::from_str(&session.apply(
///     &started["session"].to_string(), goal, step, &settings, &mut |_| false,
/// )?)?;
/// assert_eq!(applied["view"]["finished"], true);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// Needs the cargo feature `protocol` (on by default).
pub trait Session: Sync + std::panic::RefUnwindSafe {
    /// The suite's name, as [`Suite::name`](super::Suite::name) gives it.
    fn suite(&self) -> &'static str;

    /// Starts a session of `statement` under `parameter`, the suite's
    /// logic, mode or calculus, and answers `{"session", "view"}`.
    ///
    /// # Errors
    ///
    /// A statement that does not read, an unknown parameter, and the
    /// refusals of the settings' bounds.
    fn start(
        &self,
        statement: &str,
        parameter: &str,
        settings: &Settings,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<String, SessionError>;

    /// Answers what a front end shows of a session: the `view` every call
    /// that changes the session answers too.
    ///
    /// # Errors
    ///
    /// As the session's reader.
    fn view(&self, session: &str, settings: &Settings) -> Result<String, SessionError>;

    /// Answers every rule that acts at `place` of an open goal, each with
    /// whether a step of it is legal on the goal as it stands: `[{"rule",
    /// "status", "needs", "refusal"}]`, `status` `applies`, `needs_input`
    /// with `needs`, what the step takes, or `refused` with `refusal`, the
    /// error [`apply`](Self::apply) answers for the step without that
    /// input. Whether the goals a step opens can be closed is not judged.
    ///
    /// # Errors
    ///
    /// A place that does not read, and a goal that is not open.
    fn candidates(
        &self,
        session: &str,
        goal: GoalId,
        place: &str,
        settings: &Settings,
    ) -> Result<String, SessionError>;

    /// Applies a step to an open goal and answers the session with
    /// `opened`, the goals the step opened.
    ///
    /// # Errors
    ///
    /// A step that does not read, and the step's refusal (`code` `step`);
    /// the session is unchanged.
    fn apply(
        &self,
        session: &str,
        goal: GoalId,
        step: &str,
        settings: &Settings,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<String, SessionError>;

    /// Takes back the session's last step and answers the session with
    /// `reopened`, the goal the step had closed, `null` when no step was
    /// left.
    ///
    /// # Errors
    ///
    /// As the session's reader.
    fn undo(&self, session: &str, settings: &Settings) -> Result<String, SessionError>;

    /// Runs the suite's search on an open goal, takes the proof it finds
    /// into the session, and answers the session with `outcome`, the
    /// search's outcome, and `refused`, the refusal of a proof too large
    /// to take, `null` otherwise.
    ///
    /// # Errors
    ///
    /// A goal that is not open, a suite or calculus without a search, and
    /// the search's errors.
    fn close(
        &self,
        session: &str,
        goal: GoalId,
        settings: &Settings,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<String, SessionError>;

    /// Runs the suite's search on an open goal and answers `{"outcome",
    /// "steps"}`, the first steps of the proof it found, each a step
    /// [`apply`](Self::apply) takes. The session does not change.
    ///
    /// # Errors
    ///
    /// As [`close`](Self::close).
    fn hint(
        &self,
        session: &str,
        goal: GoalId,
        settings: &Settings,
        stop: &mut dyn FnMut(Progress) -> bool,
    ) -> Result<String, SessionError>;
}

/// Why a call of a [`Session`] failed: the error, and the JSON a front end
/// shows of it, `{"code", "kind", "message", "setting", "details"}`, its
/// message naming the session's formulas where the error numbers them
/// ([`Error::describe`]).
///
/// Needs the cargo feature `protocol` (on by default).
#[derive(Debug)]
pub struct SessionError {
    /// The error.
    error: Error,
    /// Its written form.
    written: String,
}

impl SessionError {
    /// Returns the error.
    pub const fn error(&self) -> &Error {
        &self.error
    }

    /// Returns the error's JSON, its message in the session's formulas.
    pub fn written(&self) -> &str {
        &self.written
    }

    /// Returns the error, without the session's formulas.
    pub fn into_error(self) -> Error {
        self.error
    }

    /// Returns `error` written with the formulas of `owner`.
    pub(crate) fn described(error: Error, owner: &impl Owner) -> Self {
        match serde_json::to_string(&error.describe(owner)) {
            Ok(written) => Self { error, written },
            Err(_) => Self::from(error),
        }
    }
}

impl From<Error> for SessionError {
    fn from(error: Error) -> Self {
        let written = serde_json::to_string(&error).unwrap_or_else(|_| {
            serde_json::json!({"code": error.code(), "message": error.to_string()}).to_string()
        });
        Self { error, written }
    }
}

impl From<SessionError> for Error {
    fn from(error: SessionError) -> Self {
        error.error
    }
}

impl Display for SessionError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.error, f)
    }
}

impl std::error::Error for SessionError {}

/// A session after a call that changed it, with its view and what the
/// call says beyond it.
#[derive(Serialize)]
struct Changed<'a, S: Serialize, V: Serialize, T: Serialize> {
    /// The session, which the caller keeps for the next call.
    session: &'a S,
    /// What a front end shows of it.
    view: V,
    /// What the call says beyond the session.
    #[serde(flatten)]
    said: T,
}

/// A candidate rule's form: `{"rule", "at", "status", "needs",
/// "refusal"}`, the same in every suite (`at` the rule file's alone).
#[derive(Serialize)]
struct Judged<R: Serialize, N: Serialize> {
    /// The rule's name.
    rule: R,
    /// The members the step acts on, by their numbers: a rule file's
    /// alone.
    #[serde(skip_serializing_if = "Option::is_none")]
    at: Option<Vec<u32>>,
    /// `applies`, `needs_input` or `refused`.
    status: &'static str,
    /// What the step takes, for `needs_input`.
    #[serde(skip_serializing_if = "Option::is_none")]
    needs: Option<N>,
    /// The refusal, for `refused`: the error `apply` answers for the step.
    #[serde(skip_serializing_if = "Option::is_none")]
    refusal: Option<serde_json::Value>,
}

impl<R: Serialize, N: Serialize> Judged<R, N> {
    /// Returns a rule that applies.
    const fn applies(rule: R) -> Self {
        Self {
            rule,
            at: None,
            status: "applies",
            needs: None,
            refusal: None,
        }
    }

    /// Returns a rule whose step takes `needs`.
    const fn needs(rule: R, needs: N) -> Self {
        Self {
            rule,
            at: None,
            status: "needs_input",
            needs: Some(needs),
            refusal: None,
        }
    }

    /// Returns a rule refused, with the error's written form. It is written
    /// as text and read back: the serializer of text is the one every
    /// error goes through, where one into a `Value` would link a second
    /// copy of every error's form.
    fn refused(rule: R, refusal: &impl Serialize) -> Self {
        Self {
            rule,
            at: None,
            status: "refused",
            needs: None,
            refusal: serde_json::to_string(refusal)
                .ok()
                .and_then(|text| serde_json::from_str(&text).ok()),
        }
    }
}

/// What the invertible rules did when a call applied them itself:
/// `inverted`, how many steps they took, and `inverted_refused`, the
/// refusal of the bound that stopped them, left out where none did. The
/// steps taken before it stand.
#[derive(Default, Serialize)]
struct Automatic {
    /// How many invertible steps were taken.
    inverted: usize,
    /// The refusal of the bound that stopped the invertible steps.
    #[serde(skip_serializing_if = "Option::is_none")]
    inverted_refused: Option<serde_json::Value>,
}

impl Automatic {
    /// Counts a run of invertible steps and returns the goals it left open.
    fn add(&mut self, inverted: Inverted) -> Vec<GoalId> {
        self.inverted += inverted.steps;
        if let Err(refused) = inverted.finished {
            self.inverted_refused.get_or_insert(refusal(refused));
        }
        inverted.open
    }
}

/// Returns the bounds of a run of invertible steps: the smaller of the
/// memory bound and the bound on a derivation's size, so that the steps
/// never make a session too large to draw.
fn inverting(limits: &Limits) -> Limits {
    let bound = match (limits.memory_bytes, limits.derivation_bytes) {
        (Some(memory), Some(derivation)) => Some(memory.min(derivation)),
        (memory, derivation) => memory.or(derivation),
    };
    limits.with_memory_bytes(bound)
}

/// Returns a refusal in its written form, as an error.
fn refusal(refusal: Refusal) -> serde_json::Value {
    serde_json::to_value(Error::Refused(refusal)).unwrap_or_default()
}

/// Writes a value as JSON.
fn written(value: &impl Serialize) -> Result<String, SessionError> {
    serde_json::to_string(value).map_err(|e| Error::json("answer", e.to_string()).into())
}

/// Reads a document a call takes beside the session (a step, a place),
/// of the form `form`.
fn form<T: serde::de::DeserializeOwned>(text: &str, form: &'static str) -> Result<T, SessionError> {
    serde_json::from_str(text).map_err(|e| Error::json(form, e.to_string()).into())
}
